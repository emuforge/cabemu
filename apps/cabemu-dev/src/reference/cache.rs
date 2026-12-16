//! MAME's side of `reference`, kept on disk under a key made of everything that decides it: the
//! MAME image or binary, every ROM file MAME may load for the game, and each start of MAME with
//! its arguments and Lua script. A game run again then runs only cabemu.
//!
//! An entry is one file, `DIR/GAME/KIND-KEY`: the key's text, then MAME's files, each compressed.
//! It is written to a temporary name and renamed, so processes sharing the folder never see half
//! an entry, and two filling the same entry write the same bytes.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

use sha2::{Digest, Sha256};

use super::mame::Mame;

/// Changes when what an entry holds, or how it is stored, changes.
const FORMAT: &str = "cabemu-dev reference mame-cache 1";

/// One start of MAME: its arguments and the Lua script it runs.
pub struct Call {
    pub args: Vec<String>,
    pub script: String,
}

/// What MAME left, by name: the files it wrote (`nvram/...` too), and `stdout`, `stderr` and
/// `exit` of its last start.
pub type Files = BTreeMap<String, Vec<u8>>;

/// One run of MAME to look up: the game, where its ROMs and work folder are, and its calls.
pub struct Job<'a> {
    pub mame: &'a Mame,
    pub game: &'a str,
    pub roms: &'a Path,
    pub work: &'a Path,
    /// `run` or `trace`, the start of the entry's file name.
    pub kind: &'a str,
    pub calls: &'a [Call],
}

/// The cache, as the options chose it.
pub struct Cache {
    /// `None` when off.
    dir: Option<PathBuf>,
    /// Entries are written but not read.
    refresh: bool,
    /// Each lookup's outcome: `hit`, `miss`, `refresh` or `off`.
    looked: Mutex<Vec<&'static str>>,
}

impl Cache {
    /// `dir` from `--mame-cache` (`off` for none), else `CABEMU_MAME_CACHE`, else
    /// `~/emuforge/work/cabemu/mame-cache`.
    pub fn new(dir: Option<String>, refresh: bool) -> Cache {
        let dir = dir
            .or_else(|| std::env::var("CABEMU_MAME_CACHE").ok())
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(|h| PathBuf::from(h).join("emuforge/work/cabemu/mame-cache"))
            })
            .filter(|d| d.as_os_str() != "off");
        Cache { dir, refresh, looked: Mutex::new(Vec::new()) }
    }

    /// The last lookup's outcome, `off` when none was made.
    pub fn outcome(&self) -> &'static str {
        self.looked.lock().ok().and_then(|l| l.last().copied()).unwrap_or("off")
    }

    fn note(&self, what: &'static str) {
        if let Ok(mut l) = self.looked.lock() {
            l.push(what);
        }
    }

    /// MAME's files for `calls`: from the cache, or from `run`, which also says whether they
    /// are MAME's own outcome (and so may be kept).
    pub fn get_or_run(
        &self,
        job: &Job,
        run: impl FnOnce() -> Result<(Files, bool), String>,
    ) -> Result<Files, String> {
        let Some(dir) = &self.dir else {
            self.note("off");
            return run().map(|(f, _)| f);
        };
        let key = match key(dir, job) {
            Ok(k) => k,
            Err(e) => {
                eprintln!("mame-cache: {}: no key ({e}); MAME runs", job.game);
                self.note("off");
                return run().map(|(f, _)| f);
            }
        };
        let path = entry(dir, job, &key);
        if !self.refresh
            && let Some(files) = load(&path, &key)
        {
            self.note("hit");
            return Ok(files);
        }
        self.note(if self.refresh { "refresh" } else { "miss" });
        let (files, keep) = run()?;
        if keep && let Err(e) = store(&path, &key, &files) {
            eprintln!("mame-cache: {}: not kept: {e}", job.game);
        }
        Ok(files)
    }

    /// The entry for `calls` if the cache has it, without running MAME.
    pub fn peek(&self, job: &Job) -> Option<Files> {
        let dir = self.dir.as_ref().filter(|_| !self.refresh)?;
        let key = key(dir, job).ok()?;
        let path = entry(dir, job, &key);
        let files = load(&path, &key)?;
        self.note("hit");
        Some(files)
    }
}

/// `DIR/GAME/KIND-HASH`, HASH the start of the key's SHA-256.
fn entry(dir: &Path, job: &Job, key: &str) -> PathBuf {
    dir.join(job.game).join(format!("{}-{}", job.kind, &hex(&Sha256::digest(key))[..32]))
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn sha256_file(path: &Path) -> std::io::Result<String> {
    let mut f = fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(hex(&h.finalize()))
}

/// The key's text: the format, MAME's identity, each ROM file MAME may open for `game` with its
/// SHA-256 (or `absent`), and each call's arguments and script. The work and ROM folders'
/// paths are written as `@WORK@` and `@ROMS@`, as only their contents matter.
fn key(dir: &Path, job: &Job) -> Result<String, String> {
    let Job { mame, game, roms, work, calls, .. } = *job;
    let ident = identity(mame)?;
    let mut t = format!("{FORMAT}\nmame {ident}\ngame {game}\n");
    for name in rom_names(dir, mame, &ident, game)? {
        for ext in ["zip", "7z"] {
            let p = roms.join(format!("{name}.{ext}"));
            let v = if p.exists() {
                sha256_file(&p).map_err(|e| format!("{}: {e}", p.display()))?
            } else {
                "absent".into()
            };
            t.push_str(&format!("rom {name}.{ext} {v}\n"));
        }
        // A folder of loose ROMs or CHDs.
        let folder = roms.join(&name);
        if folder.is_dir() {
            let mut files = Vec::new();
            walk(&folder, &mut files);
            files.sort();
            for f in files {
                let v = sha256_file(&f).map_err(|e| format!("{}: {e}", f.display()))?;
                let rel = f.strip_prefix(roms).unwrap_or(&f).display().to_string();
                t.push_str(&format!("rom {rel} {v}\n"));
            }
        } else {
            t.push_str(&format!("rom {name}/ absent\n"));
        }
    }
    let (w, r) = (work.display().to_string(), roms.display().to_string());
    let local = |s: &str| match mame {
        Mame::Local(_) => s.replace(&w, "@WORK@").replace(&r, "@ROMS@"),
        Mame::Docker(_) => s.to_string(),
    };
    for c in calls {
        t.push_str(&format!("call {}\n", local(&c.args.join("\u{1f}"))));
        t.push_str(&format!("script {}\n", hex(&Sha256::digest(local(&c.script)))));
    }
    Ok(t)
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else {
            out.push(p);
        }
    }
}

/// The Docker image's ID, or the SHA-256 of a local binary.
fn identity(mame: &Mame) -> Result<String, String> {
    match mame {
        Mame::Docker(image) => {
            let out = std::process::Command::new("docker")
                .args(["image", "inspect", "--format", "{{.Id}}", image])
                .output()
                .map_err(|e| e.to_string())?;
            let id = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !out.status.success() || id.is_empty() {
                return Err(format!("docker image inspect {image} failed"));
            }
            Ok(format!("docker {id}"))
        }
        Mame::Local(bin) => {
            static SEEN: Mutex<Option<(PathBuf, String)>> = Mutex::new(None);
            let mut seen = SEEN.lock().map_err(|e| e.to_string())?;
            if let Some((p, h)) = seen.as_ref()
                && p == bin
            {
                return Ok(h.clone());
            }
            let h = format!("local {}", sha256_file(bin).map_err(|e| e.to_string())?);
            *seen = Some((bin.clone(), h.clone()));
            Ok(h)
        }
    }
}

/// Every name MAME may look for ROMs under when it runs `game` (`device_t::searchpath`): the
/// game and its parents (`romof`), and each of its devices that has ROMs, with that device's
/// ROM parent. From `-listxml`, kept as `DIR/machines/IDENT.tsv`.
fn rom_names(dir: &Path, mame: &Mame, ident: &str, game: &str) -> Result<Vec<String>, String> {
    let table = machines(dir, mame, ident)?;
    let mut names = vec![game.to_string()];
    let chain = |start: &str, names: &mut Vec<String>| {
        let mut at = table.get(start).map(|m| m.0.clone()).unwrap_or_default();
        while !at.is_empty() && !names.contains(&at) {
            names.push(at.clone());
            at = table.get(&at).map(|m| m.0.clone()).unwrap_or_default();
        }
    };
    chain(game, &mut names);
    for d in table.get(game).map(|m| m.1.clone()).unwrap_or_default() {
        if !names.contains(&d) {
            names.push(d.clone());
        }
        chain(&d, &mut names);
    }
    Ok(names)
}

type Table = HashMap<String, (String, Vec<String>)>;

/// A machine in `-listxml`: its `romof`, whether it has ROM or disk entries, its devices.
type Machine = (String, bool, Vec<String>);

/// Each machine's `romof` and its devices that have ROM or disk entries (themselves or through
/// their `romof`).
fn machines(dir: &Path, mame: &Mame, ident: &str) -> Result<Table, String> {
    let id: String = ident.chars().filter(char::is_ascii_alphanumeric).collect();
    let path = dir.join("machines").join(format!("{id}.tsv"));
    if !path.exists() {
        make_machines(mame, &path)?;
    }
    let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    Ok(text
        .lines()
        .filter_map(|l| {
            let mut f = l.split('\t');
            let name = f.next()?.to_string();
            let romof = f.next()?.to_string();
            let devs = f.next().unwrap_or("").split(',').filter(|d| !d.is_empty());
            Some((name, (romof, devs.map(String::from).collect())))
        })
        .collect())
}

/// Writes the machines table from MAME's `-listxml`, once among processes sharing the folder.
fn make_machines(mame: &Mame, path: &Path) -> Result<(), String> {
    let folder = path.parent().ok_or("no folder")?;
    fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let lock = path.with_extension("lock");
    loop {
        if path.exists() {
            return Ok(());
        }
        match fs::OpenOptions::new().write(true).create_new(true).open(&lock) {
            Ok(_) => break,
            Err(_) => {
                // Another process makes it; a lock older than five minutes was left behind.
                let age = fs::metadata(&lock)
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| SystemTime::now().duration_since(t).ok());
                if age.is_some_and(|a| a > Duration::from_secs(300)) {
                    let _ = fs::remove_file(&lock);
                } else {
                    std::thread::sleep(Duration::from_secs(1));
                }
            }
        }
    }
    let made = list_machines(mame, path);
    let _ = fs::remove_file(&lock);
    made
}

fn list_machines(mame: &Mame, path: &Path) -> Result<(), String> {
    let mut child = mame
        .command(None, &["-listxml"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let out = child.stdout.take().ok_or("no output")?;
    // name -> (romof, has files, devices)
    let mut all: BTreeMap<String, Machine> = BTreeMap::new();
    let mut cur: Option<(String, Machine)> = None;
    let attr = |line: &str, name: &str| -> Option<String> {
        let start = line.find(&format!(" {name}=\""))? + name.len() + 3;
        let end = line[start..].find('"')? + start;
        Some(line[start..end].to_string())
    };
    for line in BufReader::new(out).lines() {
        let line = line.map_err(|e| e.to_string())?;
        let l = line.trim_start();
        if l.starts_with("<machine ") {
            let name = attr(l, "name").unwrap_or_default();
            cur = Some((name, (attr(l, "romof").unwrap_or_default(), false, Vec::new())));
        } else if l.starts_with("<rom ") || l.starts_with("<disk ") {
            if let Some((_, m)) = cur.as_mut() {
                m.1 = true;
            }
        } else if l.starts_with("<device_ref ") {
            if let (Some((_, m)), Some(d)) = (cur.as_mut(), attr(l, "name"))
                && !m.2.contains(&d)
            {
                m.2.push(d);
            }
        } else if l.starts_with("</machine>")
            && let Some((name, m)) = cur.take()
        {
            all.insert(name, m);
        }
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    if !status.success() || all.is_empty() {
        return Err(format!("MAME -listxml failed ({status})"));
    }
    let has_files = |name: &str| {
        let mut at = name.to_string();
        for _ in 0..16 {
            match all.get(&at) {
                Some((_, true, _)) => return true,
                Some((romof, false, _)) if !romof.is_empty() => at = romof.clone(),
                _ => return false,
            }
        }
        false
    };
    let mut t = String::new();
    for (name, (romof, _, devs)) in &all {
        let devs: Vec<&str> = devs.iter().map(String::as_str).filter(|d| has_files(d)).collect();
        t.push_str(&format!("{name}\t{romof}\t{}\n", devs.join(",")));
    }
    write_atomic(path, t.as_bytes())
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let folder = path.parent().ok_or("no folder")?;
    fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let nanos = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default();
    let tmp = folder.join(format!(".tmp-{}-{}", std::process::id(), nanos.as_nanos()));
    let written = fs::File::create(&tmp)
        .and_then(|mut f| f.write_all(bytes).and_then(|()| f.sync_all()))
        .and_then(|()| fs::rename(&tmp, path));
    if written.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    written.map_err(|e| e.to_string())
}

const MAGIC: &[u8] = b"cabemu-dev mame-cache\n";

/// How a file is stored, always through zstd: as it is; RAM as each frame's bytes XORed with the
/// frame before's (most bytes keep their value: 3,600 frames of 256 KiB come to about 1 MB);
/// sound as each 16-bit sample less the one two before (the same channel), about a fifth smaller.
const PLAIN: u8 = 1;
const XOR_ROWS: u8 = 2;
const DELTA16: u8 = 3;

fn encode(name: &str, raw: &[u8], files: &Files) -> (u8, u64, Vec<u8>) {
    let z = |d: &[u8], level| zstd::bulk::compress(d, level).unwrap_or_default();
    if name == "ram.bin"
        && let Some(s) = ram_stride(files).filter(|s| *s > 0)
    {
        let mut d = raw.to_vec();
        for (row, before) in d.chunks_exact_mut(s).skip(1).zip(raw.chunks_exact(s)) {
            row.iter_mut().zip(before).for_each(|(a, b)| *a ^= b);
        }
        return (XOR_ROWS, s as u64, z(&d, 3));
    }
    if name.ends_with(".wav") {
        // Samples from the data chunk on; anything before is kept as it is.
        let at = raw.windows(4).take(256).position(|w| w == b"data").map_or(0, |p| p + 8);
        let mut d = raw.to_vec();
        let n = (raw.len().saturating_sub(at)) / 2;
        let sample = |b: &[u8], i: usize| i16::from_le_bytes([b[at + 2 * i], b[at + 2 * i + 1]]);
        for i in 2..n {
            let v = sample(raw, i).wrapping_sub(sample(raw, i - 2));
            d[at + 2 * i..at + 2 * i + 2].copy_from_slice(&v.to_le_bytes());
        }
        return (DELTA16, at as u64, z(&d, 9));
    }
    (PLAIN, 0, z(raw, 9))
}

fn decode(codec: u8, param: u64, raw_len: usize, stored: &[u8]) -> Option<Vec<u8>> {
    let mut d = zstd::bulk::decompress(stored, raw_len).ok()?;
    if d.len() != raw_len {
        return None;
    }
    let param = usize::try_from(param).ok()?;
    match codec {
        PLAIN => {}
        XOR_ROWS if param > 0 => {
            for r in 1..d.len() / param {
                let (before, rest) = d.split_at_mut(r * param);
                let prev = &before[(r - 1) * param..];
                rest[..param].iter_mut().zip(prev).for_each(|(a, b)| *a ^= b);
            }
        }
        DELTA16 if param <= d.len() => {
            let n = (d.len() - param) / 2;
            for i in 2..n {
                let at = param + 2 * i;
                let prev = i16::from_le_bytes([d[at - 4], d[at - 3]]);
                let v = i16::from_le_bytes([d[at], d[at + 1]]).wrapping_add(prev);
                d[at..at + 2].copy_from_slice(&v.to_le_bytes());
            }
        }
        _ => return None,
    }
    Some(d)
}

/// Bytes of RAM a frame, from `ram.txt`.
fn ram_stride(files: &Files) -> Option<usize> {
    let text = String::from_utf8_lossy(files.get("ram.txt")?).to_string();
    let mut per = 0usize;
    for l in text.lines() {
        let mut it = l.split_whitespace();
        let s = u32::from_str_radix(it.next()?, 16).ok()?;
        let e = u32::from_str_radix(it.next()?, 16).ok()?;
        per += (e - s + 1) as usize;
    }
    Some(per)
}

fn store(path: &Path, key: &str, files: &Files) -> Result<(), String> {
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&(key.len() as u64).to_le_bytes());
    out.extend_from_slice(key.as_bytes());
    out.extend_from_slice(&(files.len() as u64).to_le_bytes());
    for (name, raw) in files {
        let (codec, param, stored) = encode(name, raw, files);
        if stored.is_empty() && !raw.is_empty() {
            return Err(format!("{name} not compressed"));
        }
        out.extend_from_slice(&(name.len() as u64).to_le_bytes());
        out.extend_from_slice(name.as_bytes());
        out.push(codec);
        out.extend_from_slice(&param.to_le_bytes());
        out.extend_from_slice(&(raw.len() as u64).to_le_bytes());
        out.extend_from_slice(&(stored.len() as u64).to_le_bytes());
        out.extend_from_slice(&stored);
    }
    write_atomic(path, &out)
}

/// The entry at `path` if it holds `key`; a damaged or different entry is a miss.
fn load(path: &Path, key: &str) -> Option<Files> {
    let data = fs::read(path).ok()?;
    let mut pos = 0usize;
    let mut take = |n: usize| -> Option<&[u8]> {
        let s = data.get(pos..pos.checked_add(n)?)?;
        pos += n;
        Some(s)
    };
    if take(MAGIC.len())? != MAGIC {
        return None;
    }
    let num = |b: &[u8]| -> Option<usize> {
        usize::try_from(u64::from_le_bytes(b.try_into().ok()?)).ok()
    };
    let klen = num(take(8)?)?;
    if take(klen)? != key.as_bytes() {
        return None;
    }
    let count = num(take(8)?)?;
    let mut files = Files::new();
    for _ in 0..count {
        let nlen = num(take(8)?)?;
        let name = String::from_utf8(take(nlen)?.to_vec()).ok()?;
        let codec = take(1)?[0];
        let param = u64::from_le_bytes(take(8)?.try_into().ok()?);
        let raw_len = num(take(8)?)?;
        let stored_len = num(take(8)?)?;
        let stored = take(stored_len)?;
        files.insert(name, decode(codec, param, raw_len, stored)?);
    }
    if pos != data.len() {
        return None;
    }
    // Its time is when it was last used, for pruning.
    let _ =
        fs::File::options().write(true).open(path).and_then(|f| f.set_modified(SystemTime::now()));
    Some(files)
}

/// `cabemu-dev reference cache [--mame-cache DIR] [--prune DAYS]`: the cache's size, and with
/// `--prune`, its entries not used in DAYS days removed.
pub fn info(dir: Option<String>, prune: Option<u64>) -> Result<(), String> {
    let c = Cache::new(dir, false);
    let dir = c.dir.ok_or("the cache is off")?;
    let (mut n, mut bytes, mut gone, mut freed) = (0u64, 0u64, 0u64, 0u64);
    let limit = prune.map(|d| Duration::from_secs(d * 86400));
    for game in fs::read_dir(&dir).map_err(|e| e.to_string())?.flatten() {
        if game.file_name() == "machines" || !game.path().is_dir() {
            continue;
        }
        for e in fs::read_dir(game.path()).into_iter().flatten().flatten() {
            let Ok(m) = e.metadata() else { continue };
            let age = m.modified().ok().and_then(|t| SystemTime::now().duration_since(t).ok());
            if limit.is_some_and(|l| age.is_some_and(|a| a > l)) {
                if fs::remove_file(e.path()).is_ok() {
                    gone += 1;
                    freed += m.len();
                }
                continue;
            }
            n += 1;
            bytes += m.len();
        }
    }
    println!("{}: {n} entries, {:.1} MB", dir.display(), bytes as f64 / 1e6);
    if prune.is_some() {
        println!("pruned {gone} entries, {:.1} MB", freed as f64 / 1e6);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_codec_gives_back_its_bytes() {
        let mut x = 0x1234_5678u32;
        let mut noise = |n: usize| -> Vec<u8> {
            (0..n)
                .map(|_| {
                    x ^= x << 13;
                    x ^= x >> 17;
                    x ^= x << 5;
                    x as u8
                })
                .collect()
        };
        let mut files = Files::new();
        files.insert("ram.txt".into(), b"0 ff -\n200 27f share\n".to_vec());
        let mut wav = b"RIFF\0\0\0\0WAVEfmt ".to_vec();
        wav.extend(noise(20));
        wav.extend(b"data\0\0\0\0");
        wav.extend(noise(1001));
        for (name, raw) in [
            ("ram.bin", noise(384 * 7)),
            ("ram.bin", noise(384 * 7 + 5)),
            ("mame.wav", wav),
            ("mame.wav", noise(3)),
            ("frames.bin", noise(5000)),
            ("stdout", Vec::new()),
        ] {
            let (codec, param, stored) = encode(name, &raw, &files);
            assert_eq!(
                decode(codec, param, raw.len(), &stored).as_deref(),
                Some(&raw[..]),
                "{name}"
            );
        }
    }
}
