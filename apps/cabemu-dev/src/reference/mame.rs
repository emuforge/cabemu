//! Runs MAME, the reference, and reads back what it recorded.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use super::cache::{Cache, Call, Files, Job};
use super::schedule::{self, Span};
use super::sound::Wav;
use super::vector;

/// The MAME version the reference must be.
pub const VERSION: &str = "0.289";

/// How MAME is started: a Docker image (as in `tools/mame-ref.Dockerfile`) or a local binary.
#[derive(Clone, Debug)]
pub enum Mame {
    Docker(String),
    Local(PathBuf),
}

/// A picture: width, height and RGB bytes.
#[derive(Clone, Debug)]
pub struct Frame {
    pub w: usize,
    pub h: usize,
    pub rgb: Vec<u8>,
}

/// What one MAME run recorded.
/// Where a MAME run starts being compared (`start.tsv`).
#[derive(Clone, Copy, Debug)]
pub struct Start {
    /// The first frame after the main CPU's PC is below this...
    pub pc_below: u32,
    /// ...or after this many frames.
    pub max_frames: i64,
}

pub struct Run {
    /// The main CPU's RAM ranges, inclusive.
    pub ranges: Vec<(u32, u32)>,
    /// The memory share of each range, `-` for none.
    pub shares: Vec<String>,
    /// Bytes of RAM a frame (all ranges).
    pub per: usize,
    /// RAM after each frame, `per` bytes each.
    pub ram: Vec<u8>,
    /// Pictures by frame.
    pub frames: BTreeMap<i64, Frame>,
    /// Its sound.
    pub wav: Option<Wav>,
    /// The inputs the script found.
    pub matched: Vec<String>,
    /// Each input port's value with nothing pressed, by tag.
    pub ports: BTreeMap<String, u32>,
    /// Each input field: port tag, bit mask, value with nothing pressed, MAME's token.
    pub fields: Vec<(String, u32, u32, String)>,
    /// The main CPU's stack pointers after each frame.
    pub sp: Vec<Vec<u32>>,
}

impl Run {
    /// MAME's RAM addresses around the main CPU's stack, from frame 60 on: what lies there
    /// depends on where the CPU was when the frame was sampled. The stack pointer's values fall
    /// in clusters (a game may move its stack, or point it at data to copy with PUSH and POP);
    /// around each, 512 bytes below its lowest value and 256 above its highest, or an eighth
    /// and a sixteenth of its RAM range when that is smaller than 4 KiB.
    pub fn stack(&self) -> std::collections::HashSet<u32> {
        let in_ram = |a: u32| self.ranges.iter().any(|(s, e)| (*s..=*e).contains(&a));
        // A mirror of a RAM range: the range's address bits set, the rest within its size; the
        // range with the most such bits when several fit.
        let unmirror = |a: u32| {
            if in_ram(a) {
                return Some(a);
            }
            self.ranges
                .iter()
                .filter(|&&(s, e)| {
                    let n = e - s + 1;
                    n.is_power_of_two() && s % n == 0 && a & s == s
                })
                .max_by_key(|(s, _)| s.count_ones())
                .map(|&(s, e)| s | (a & (e - s)))
        };
        let mut out = std::collections::HashSet::new();
        let regs = self.sp.iter().map(Vec::len).max().unwrap_or(0);
        for r in 0..regs {
            let vals: Vec<u32> =
                self.sp.iter().skip(60).filter_map(|f| f.get(r).copied()).collect();
            // A 6502's stack pointer is the low byte of page 1.
            let page1 = !vals.is_empty() && vals.iter().all(|&v| v < 0x100);
            let vals: Vec<u32> =
                vals.iter().filter_map(|&v| unmirror(if page1 { v | 0x100 } else { v })).collect();
            let mut vals = vals;
            vals.sort_unstable();
            vals.dedup();
            let mut clusters: Vec<(u32, u32)> = Vec::new();
            for v in vals {
                match clusters.last_mut() {
                    Some((_, hi)) if v - *hi <= 0x40 => *hi = v,
                    _ => clusters.push((v, v)),
                }
            }
            for (lo, hi) in clusters {
                if hi - lo > 0x1000 {
                    continue;
                }
                let size = self
                    .ranges
                    .iter()
                    .find(|(s, e)| (*s..=*e).contains(&lo))
                    .map_or(0x1000, |(s, e)| e - s + 1);
                let (below, above) = (512.min(size / 8), 256.min(size / 16));
                out.extend(
                    (lo.saturating_sub(below)..hi.saturating_add(above)).filter(|&a| in_ram(a)),
                );
            }
        }
        // The same bytes where their share is mapped again.
        let alias: Vec<u32> = out
            .iter()
            .flat_map(|&a| {
                let k = self.ranges.iter().position(|(s, e)| (*s..=*e).contains(&a));
                let (s0, sh) = k.map(|k| (self.ranges[k].0, &self.shares[k])).unzip();
                self.ranges
                    .iter()
                    .zip(&self.shares)
                    .filter(move |(_, other)| sh.is_some_and(|sh| sh != "-" && sh == *other))
                    .map(move |((s, _), _)| s + (a - s0.unwrap_or(0)))
                    .collect::<Vec<_>>()
            })
            .collect();
        out.extend(alias);
        out
    }
}

impl Mame {
    /// MAME's version, as `-version` gives it.
    pub fn version(&self) -> Result<String, String> {
        let out = self.command(None, &["-version"]).output().map_err(|e| e.to_string())?;
        let text = String::from_utf8_lossy(&out.stdout);
        Ok(text.split_whitespace().next().unwrap_or("").to_string())
    }

    pub(super) fn command(&self, mounts: Option<(&Path, &Path)>, args: &[&str]) -> Command {
        match self {
            Mame::Docker(image) => {
                let mut c = Command::new("docker");
                c.args(["run", "--rm", "--network=none", "--user", &user_ids()]);
                if let Some((roms, work)) = mounts {
                    c.arg("-v").arg(format!("{}:/roms:ro", roms.display()));
                    c.arg("-v").arg(format!("{}:/work:rw", work.display()));
                }
                c.args([image.as_str(), "mame"]).args(args);
                c
            }
            Mame::Local(bin) => {
                let mut c = Command::new(bin);
                c.args(args);
                c
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    /// Runs `game` once untouched for `warm` frames (so it starts with the NVRAM a first boot
    /// writes), then for `total` frames with `spans`, recording RAM every frame and the
    /// screen at `checkpoints`, into `work`; from `cache` when it has the same run.
    pub fn run(
        &self,
        game: &str,
        roms: &Path,
        work: &Path,
        warm: i64,
        total: i64,
        spans: &[Span],
        checkpoints: &[i64],
        start: Option<Start>,
        cache: &Cache,
    ) -> Result<Run, String> {
        let calls = self.calls(game, roms, work, warm, total, spans, checkpoints, start);
        let job = Job { mame: self, game, roms, work, kind: "run", calls: &calls };
        let files = cache.get_or_run(&job, || {
            fs::create_dir_all(work.join("nvram")).map_err(|e| e.to_string())?;
            fs::create_dir_all(work.join("cfg")).map_err(|e| e.to_string())?;
            self.execute(roms, work, &calls, "driver.lua")
        })?;
        read_run(total, files).map(|r| cut(r, game, roms, checkpoints))
    }

    #[allow(clippy::too_many_arguments)]
    /// The run `run` would give, if `cache` has it; MAME is not started.
    pub fn cached(
        &self,
        game: &str,
        roms: &Path,
        work: &Path,
        warm: i64,
        total: i64,
        spans: &[Span],
        checkpoints: &[i64],
        start: Option<Start>,
        cache: &Cache,
    ) -> Option<Result<Run, String>> {
        let calls = self.calls(game, roms, work, warm, total, spans, checkpoints, start);
        let job = Job { mame: self, game, roms, work, kind: "run", calls: &calls };
        cache.peek(&job).map(|f| read_run(total, f).map(|r| cut(r, game, roms, checkpoints)))
    }

    #[allow(clippy::too_many_arguments)]
    fn calls(
        &self,
        game: &str,
        roms: &Path,
        work: &Path,
        warm: i64,
        total: i64,
        spans: &[Span],
        checkpoints: &[i64],
        start: Option<Start>,
    ) -> Vec<Call> {
        let mut calls = Vec::new();
        if warm > 0 {
            calls.push(self.call(game, roms, work, warm, &[], &[], false, None));
        }
        calls.push(self.call(game, roms, work, total, spans, checkpoints, true, start));
        calls
    }

    /// Runs `game` once from a first power-on with `script` (its `@ROOT@` the work folder), for
    /// at most `total` frames; returns the files it left, from `cache` when it has the same run.
    #[allow(clippy::too_many_arguments)]
    pub fn scripted(
        &self,
        game: &str,
        roms: &Path,
        work: &Path,
        total: i64,
        kind: &str,
        script: &str,
        cache: &Cache,
    ) -> Result<Files, String> {
        let (root, _) = self.roots(roms, work);
        let mut call = self.call(game, roms, work, total, &[], &[], false, None);
        call.script = script.replace("@ROOT@", &root);
        let calls = [call];
        let job = Job { mame: self, game, roms, work, kind, calls: &calls };
        cache.get_or_run(&job, || {
            fs::create_dir_all(work.join("nvram")).map_err(|e| e.to_string())?;
            fs::create_dir_all(work.join("cfg")).map_err(|e| e.to_string())?;
            self.execute(roms, work, &calls, "driver.lua")
        })
    }

    /// Where MAME sees the work and ROM folders.
    fn roots(&self, roms: &Path, work: &Path) -> (String, String) {
        match self {
            Mame::Docker(_) => ("/work".to_string(), "/roms".to_string()),
            Mame::Local(_) => (work.display().to_string(), roms.display().to_string()),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn call(
        &self,
        game: &str,
        roms: &Path,
        work: &Path,
        total: i64,
        spans: &[Span],
        checkpoints: &[i64],
        record: bool,
        start: Option<Start>,
    ) -> Call {
        let (root, rom_path) = self.roots(roms, work);
        // A cap only: the script ends the run at `total` frames. Room for boards down to 20 Hz
        // (Midway MCR draws 30 frames a second).
        let seconds = ((total + start.map_or(0, |s| s.max_frames)) / 20 + 15).max(30).to_string();
        let mut args: Vec<String> = [
            game,
            "-rompath",
            &rom_path,
            "-homepath",
            &root,
            "-noreadconfig",
            "-video",
            "none",
            "-sound",
            "none",
            "-nothrottle",
            "-skip_gameinfo",
            "-nvram_directory",
            &format!("{root}/nvram"),
            "-cfg_directory",
            &format!("{root}/cfg"),
            "-autoboot_delay",
            "0",
            "-autoboot_script",
            &format!("{root}/driver.lua"),
            "-seconds_to_run",
            &seconds,
        ]
        .map(String::from)
        .to_vec();
        if record {
            args.extend(["-wavwrite".to_string(), format!("{root}/mame.wav")]);
        }
        let mut script = lua(total, spans, checkpoints, record, &root, start);
        let zip = roms.join(format!("{game}.zip"));
        if let Some(screen) = vector::screen(&zip, checkpoints.len()).filter(|_| record) {
            args.extend(screen.args());
            script = screen.script(&script);
        }
        if let Some(numbers) = vector::numbers(&zip) {
            script = numbers + &script;
        }
        Call { args, script: with_main_cpu(with_screens(script, game), game) }
    }

    /// Runs `calls` one after another, each with its script as `work/script`; returns what
    /// they left, and whether it is MAME's own outcome: every start ended with one of MAME's
    /// exit codes (not stopped, not a crash, not Docker's) and the script wrote all it meant to.
    fn execute(
        &self,
        roms: &Path,
        work: &Path,
        calls: &[Call],
        script: &str,
    ) -> Result<(Files, bool), String> {
        let mut keep = true;
        let mut files = Files::new();
        for c in calls {
            fs::write(work.join(script), &c.script).map_err(|e| e.to_string())?;
            let args: Vec<&str> = c.args.iter().map(String::as_str).collect();
            let out = self
                .command(Some((roms, work)), &args)
                .output()
                .map_err(|e| format!("cannot start MAME: {e}"))?;
            keep &= out.status.code().is_some_and(|c| (0..=9).contains(&c));
            files.insert("stdout".into(), out.stdout);
            files.insert("stderr".into(), out.stderr);
            files.insert("exit".into(), format!("{:?}", out.status.code()).into_bytes());
        }
        keep &= !String::from_utf8_lossy(&files["stdout"]).contains("MAME_WRITE_FAILED");
        let mut found = Vec::new();
        collect(work, work, &mut found);
        for (name, path) in found {
            if name == script {
                continue;
            }
            files.insert(name, fs::read(&path).map_err(|e| e.to_string())?);
        }
        Ok((files, keep))
    }
}

/// The script for a game with several monitors, which stacks their pictures (`screens.tsv`); any
/// other game's is unchanged, and so are the cache's keys for it.
fn with_screens(script: String, game: &str) -> String {
    let Some(tags) = include_str!("screens.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .find_map(|l| l.split_once('\t').filter(|(g, _)| *g == game).map(|(_, tags)| tags))
    else {
        return script;
    };
    if tags.contains('|') {
        let pixels: Vec<String> = tags
            .split('|')
            .map(|t| format!("{{ manager.machine.screens[\":{t}\"]:pixels() }}"))
            .collect();
        let beside = format!(
            "local px, w, h\n  do\n    local all, lines = {{ {} }}, {{}}\n    \
             w, h = 0, all[1][3]\n    for _, s in ipairs(all) do w = w + s[2] end\n    \
             for y = 0, h - 1 do\n      for _, s in ipairs(all) do\n        \
             lines[#lines + 1] = s[1]:sub(y * s[2] * 4 + 1, (y + 1) * s[2] * 4)\n      end\n    \
             end\n    px = table.concat(lines)\n  end\n",
            pixels.join(", ")
        );
        return script.replace("local px, w, h = screen:pixels()\n", &beside);
    }
    let pixels: Vec<String> =
        tags.split(',').map(|t| format!("manager.machine.screens[\":{t}\"]:pixels()")).collect();
    let stacked = format!(
        "local px, w, h = \"\", 0, 0\n  for _, s in ipairs({{ {{ {} }} }}) do \
         px, w, h = px .. s[1], s[2], h + s[3] end\n",
        pixels.join(" }, { ")
    );
    script.replace("local px, w, h = screen:pixels()\n", &stacked)
}

/// Every file under `dir`, by its path from `root` with `/` between parts.
fn collect(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            collect(root, &p, out);
        } else if let Ok(rel) = p.strip_prefix(root) {
            let name = rel.iter().map(|s| s.to_string_lossy()).collect::<Vec<_>>().join("/");
            out.push((name, p));
        }
    }
}

/// A vector game's pictures cut to what cabemu shows of the screen.
fn cut(mut run: Run, game: &str, roms: &Path, checkpoints: &[i64]) -> Run {
    if let Some(screen) = vector::screen(&roms.join(format!("{game}.zip")), checkpoints.len()) {
        run.frames = run.frames.into_iter().map(|(f, p)| (f, screen.cut(p))).collect();
    }
    run
}

/// What a run recorded, from its files.
fn read_run(total: i64, mut files: Files) -> Result<Run, String> {
    let text =
        |files: &Files, name: &str| files.get(name).map(|b| String::from_utf8_lossy(b).to_string());
    let stdout = text(&files, "stdout").unwrap_or_default();
    let Some(ram_txt) = text(&files, "ram.txt") else {
        let err = text(&files, "stderr").unwrap_or_default();
        let tail: String =
            err.lines().filter(|l| !l.contains("Fontconfig")).collect::<Vec<_>>().join(" ");
        return Err(tail.chars().rev().take(300).collect::<Vec<_>>().into_iter().rev().collect());
    };
    let listed: Vec<(u32, u32, String)> = ram_txt
        .lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            Some((
                u32::from_str_radix(it.next()?, 16).ok()?,
                u32::from_str_radix(it.next()?, 16).ok()?,
                it.next().unwrap_or("-").to_string(),
            ))
        })
        .collect();
    let ranges: Vec<(u32, u32)> = listed.iter().map(|(s, e, _)| (*s, *e)).collect();
    let shares: Vec<String> = listed.into_iter().map(|(.., sh)| sh).collect();
    let per = ranges.iter().map(|(s, e)| (e - s + 1) as usize).sum();
    let ram = files.remove("ram.bin").unwrap_or_default();
    if per > 0 && ram.len() < per * total as usize {
        let why = stdout.lines().find(|l| l.contains("error")).unwrap_or("").trim().to_string();
        return Err(format!("MAME recorded {} of {total} frames {why}", ram.len() / per));
    }
    let frames = read_frames(files.get("frames.bin").map_or(&[][..], Vec::as_slice));
    let mut wav = files.get("mame.wav").and_then(|b| Wav::parse(b));
    // The sound before the compared run starts is left out.
    if let (Some(w), Some(secs)) =
        (wav.as_mut(), text(&files, "start.txt").and_then(|t| t.trim().parse::<f64>().ok()))
    {
        let n = ((secs * f64::from(w.rate)) as usize).min(w.left.len());
        w.left.drain(..n);
        w.right.drain(..n.min(w.right.len()));
    }
    for (mark, why) in [
        ("MAME_NO_FIELD=", "the game has no such input in MAME"),
        ("MAME_SHIFTED_FIELD=", "MAME's Lua cannot set a field that does not start at bit 0"),
    ] {
        if let Some(token) = stdout.lines().find_map(|l| l.strip_prefix(mark)) {
            return Err(format!("{token}: {why}"));
        }
    }
    let matched = stdout
        .lines()
        .find_map(|l| l.strip_prefix("MAME_MATCHED="))
        .map(|s| s.split(',').filter(|x| !x.is_empty()).map(String::from).collect())
        .unwrap_or_default();
    let ports = text(&files, "ports.txt")
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let (tag, v) = l.rsplit_once(' ')?;
            Some((tag.to_string(), u32::from_str_radix(v, 16).ok()?))
        })
        .collect();
    let fields = text(&files, "fields.txt")
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let mut f = l.split(' ');
            let tag = f.next()?.to_string();
            let mask = u32::from_str_radix(f.next()?, 16).ok()?;
            let def = u32::from_str_radix(f.next()?, 16).ok()?;
            Some((tag, mask, def, f.next()?.to_string()))
        })
        .collect();
    let sp = text(&files, "sp.txt")
        .unwrap_or_default()
        .lines()
        .map(|l| l.split(' ').filter_map(|v| u32::from_str_radix(v, 16).ok()).collect())
        .collect();
    Ok(Run { ranges, shares, per, ram, frames, wav, matched, ports, fields, sp })
}

/// The uid:gid of this process, so files MAME writes in Docker belong to the caller.
fn user_ids() -> String {
    let status = fs::read_to_string("/proc/self/status").unwrap_or_default();
    let field = |name: &str| {
        status
            .lines()
            .find_map(|l| l.strip_prefix(name))
            .and_then(|v| v.split_whitespace().next())
            .unwrap_or("0")
            .to_string()
    };
    format!("{}:{}", field("Uid:"), field("Gid:"))
}

/// The inputs `mame.lua` sets in every run, quoted as in its `tracked` list.
const TRACKED: [&str; 9] = [
    "\"COIN1\"",
    "\"START1\"",
    "\"P1_JOYSTICK_UP\"",
    "\"P1_JOYSTICK_DOWN\"",
    "\"P1_JOYSTICK_LEFT\"",
    "\"P1_JOYSTICK_RIGHT\"",
    "\"P1_BUTTON1\"",
    "\"P1_BUTTON2\"",
    "\"P1_BUTTON3\"",
];

/// Microseconds that MAME's processors run at most before they take turns, 0 for as long as MAME
/// likes: set by `--mame-slice`.
static SLICE: AtomicU32 = AtomicU32::new(0);

/// Sets `--mame-slice`.
pub fn set_slice(microseconds: u32) {
    SLICE.store(microseconds, Ordering::Relaxed);
}

/// What a script ends with: a wait that comes again and again, whose timer ends the
/// processors' time slices. MAME crashes when it exits during one, so the last ends before that.
/// Nothing without `--mame-slice`.
fn slices() -> String {
    match SLICE.load(Ordering::Relaxed) {
        0 => String::new(),
        n => format!(
            "\ncoroutine.wrap(function()\n  while not manager.machine.exit_pending do \
             emu.wait({:.6}) end\nend)()\n",
            f64::from(n) / 1e6
        ),
    }
}

/// `script` for a game whose main CPU has another tag than `maincpu` (`main_cpu.tsv`). Every other
/// game's script, and with it the key of its cached runs, stays as it is.
fn with_main_cpu(script: String, game: &str) -> String {
    let tag = include_str!("main_cpu.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once('\t'))
        .find(|(g, _)| *g == game)
        .map(|(_, tag)| tag.trim());
    match tag {
        Some(tag) => script.replace(":maincpu$", &format!(":{tag}$")),
        None => script,
    }
}

fn lua(
    total: i64,
    spans: &[Span],
    checkpoints: &[i64],
    record: bool,
    root: &str,
    start: Option<Start>,
) -> String {
    let cps: Vec<String> = checkpoints.iter().map(|f| format!("[{f}] = true")).collect();
    let mut more = Vec::new();
    let sp: Vec<String> = spans
        .iter()
        .map(|s| {
            let tokens = s
                .buttons
                .iter()
                .filter(|b| !schedule::cabemu_only(b))
                .map(|b| schedule::mame_token(b, s.player))
                .chain(s.keys.iter().cloned());
            let b: Vec<String> = tokens
                .map(|t| {
                    let token = format!("\"{t}\"");
                    if !TRACKED.contains(&token.as_str()) && !more.contains(&token) {
                        more.push(token.clone());
                    }
                    token
                })
                .collect();
            format!("  {{ s = {}, e = {}, b = {{ {} }} }},", s.start, s.end, b.join(", "))
        })
        .collect();
    // Tokens past the script's own list are added to it; without them the script is unchanged.
    let more: String = more.iter().map(|t| format!(", {t}")).collect();
    let analog: String = spans
        .iter()
        .flat_map(|s| s.mame.iter().map(move |(t, v)| (s, t, v)))
        .map(|(s, t, v)| format!("  {{ {}, {}, \"{t}\", {v} }},\n", s.start, s.end))
        .collect();
    let (analog_code, analog_call) = if analog.is_empty() {
        (String::new(), "")
    } else {
        (include_str!("analog.lua").replace("@ANALOG@", &analog), "\n  apply_analog(f)")
    };
    include_str!("mame.lua")
        .replace("@ANALOG_CODE@", &analog_code)
        .replace("@ANALOG_CALL@", analog_call)
        .replace("@TOTAL@", &total.to_string())
        .replace("@CHECKPOINTS@", &cps.join(", "))
        .replace("@SPANS@", &sp.join("\n"))
        .replace("@MORE@", &more)
        .replace("@RECORD@", if record { "true" } else { "false" })
        .replace("@ROOT@", root)
        .replace("@STARTPC@", &start.map_or("nil".into(), |s| s.pc_below.to_string()))
        .replace("@STARTMAX@", &start.map_or(0, |s| s.max_frames).to_string())
        + &slices()
}

/// The raw frames file: a little-endian u32 frame, u16 width and u16 height, then width *
/// height 32-bit pixels (B, G, R, A in memory).
pub fn read_frames(data: &[u8]) -> BTreeMap<i64, Frame> {
    let mut out = BTreeMap::new();
    let mut pos = 0;
    while pos + 8 <= data.len() {
        let frame = u32::from_le_bytes(data[pos..pos + 4].try_into().unwrap_or([0; 4]));
        let w = usize::from(u16::from_le_bytes([data[pos + 4], data[pos + 5]]));
        let h = usize::from(u16::from_le_bytes([data[pos + 6], data[pos + 7]]));
        pos += 8;
        let n = w * h * 4;
        if pos + n > data.len() {
            break;
        }
        let mut rgb = Vec::with_capacity(w * h * 3);
        for px in data[pos..pos + n].as_chunks::<4>().0 {
            rgb.extend_from_slice(&[px[2], px[1], px[0]]);
        }
        out.insert(i64::from(frame), Frame { w, h, rgb });
        pos += n;
    }
    out
}

impl Mame {
    /// Runs `game` from power on with MAME's debugger tracing the CPU tagged `cpu` for frames
    /// `from..=to` (`trace.lua`); returns the trace; from `cache` when it has the same run.
    #[allow(clippy::too_many_arguments)]
    pub fn trace(
        &self,
        game: &str,
        roms: &Path,
        work: &Path,
        cpu: &str,
        from: i64,
        to: i64,
        spans: &[Span],
        cache: &Cache,
    ) -> Result<String, String> {
        let (root, rom_path) = self.roots(roms, work);
        let (nvram, file) = if spans.is_empty() {
            (root.clone(), "trace.lua")
        } else {
            (format!("{root}/nvram"), "driver.lua")
        };
        let script = include_str!("trace.lua")
            .replace("@CPU@", cpu)
            .replace("@FROM@", &from.to_string())
            .replace("@TO@", &to.to_string())
            .replace("@ROOT@", &root);
        let numbers = vector::numbers(&roms.join(format!("{game}.zip")));
        let script = if spans.is_empty() {
            script
        } else {
            // The debugger ends a frame of its own at power on. Without buttons the script, and
            // so its cache key, is the same as before there were any.
            lua(to + 100, spans, &[], false, &root, None)
                .replace("local frame = 0", "local frame = -1")
                + &script
        };
        let script = numbers.unwrap_or_default() + &script + &slices();
        let seconds = (to / 20 + 30).to_string();
        let args = [
            game,
            "-rompath",
            &rom_path,
            "-homepath",
            &root,
            "-noreadconfig",
            "-video",
            "none",
            "-sound",
            "none",
            "-nothrottle",
            "-skip_gameinfo",
            "-nvram_directory",
            &nvram,
            "-cfg_directory",
            &root,
            "-debug",
            "-debugger",
            "none",
            "-autoboot_delay",
            "0",
            "-autoboot_script",
            &format!("{root}/{file}"),
            "-seconds_to_run",
            &seconds,
        ]
        .map(String::from)
        .to_vec();
        let mut calls = Vec::new();
        if !spans.is_empty() {
            calls.push(self.call(game, roms, work, super::WARM, &[], &[], false, None));
        }
        calls.push(Call { args, script });
        let job = Job { mame: self, game, roms, work, kind: "trace", calls: &calls };
        let files = cache.get_or_run(&job, || {
            fs::create_dir_all(work.join("nvram")).map_err(|e| e.to_string())?;
            fs::create_dir_all(work.join("cfg")).map_err(|e| e.to_string())?;
            self.execute(roms, work, &calls, file)
        })?;
        files.get("mame.tr").map(|b| String::from_utf8_lossy(b).to_string()).ok_or_else(|| {
            format!(
                "MAME wrote no trace: {}",
                String::from_utf8_lossy(files.get("stderr").map_or(&[][..], Vec::as_slice)).trim()
            )
        })
    }
}
