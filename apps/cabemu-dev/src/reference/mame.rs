//! Runs MAME, the reference, and reads back what it recorded.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::schedule::{self, Span};
use super::sound::Wav;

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

    fn command(&self, mounts: Option<(&Path, &Path)>, args: &[&str]) -> Command {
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
    /// screen at `checkpoints`, into `work`.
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
    ) -> Result<Run, String> {
        fs::create_dir_all(work.join("nvram")).map_err(|e| e.to_string())?;
        fs::create_dir_all(work.join("cfg")).map_err(|e| e.to_string())?;
        if warm > 0 {
            self.once(game, roms, work, warm, &[], &[], false, None)?;
        }
        let stdout = self.once(game, roms, work, total, spans, checkpoints, true, start)?;
        let listed: Vec<(u32, u32, String)> = fs::read_to_string(work.join("ram.txt"))
            .map_err(|_| format!("MAME did not run {game}"))?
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
        let ram = fs::read(work.join("ram.bin")).unwrap_or_default();
        if per > 0 && ram.len() < per * total as usize {
            let why = stdout.lines().find(|l| l.contains("error")).unwrap_or("").trim().to_string();
            return Err(format!("MAME recorded {} of {total} frames {why}", ram.len() / per));
        }
        let frames = read_frames(&work.join("frames.bin"));
        let mut wav = fs::read(work.join("mame.wav")).ok().and_then(|b| Wav::parse(&b));
        // The sound before the compared run starts is left out.
        if let (Some(w), Some(secs)) = (
            wav.as_mut(),
            fs::read_to_string(work.join("start.txt"))
                .ok()
                .and_then(|t| t.trim().parse::<f64>().ok()),
        ) {
            let n = ((secs * f64::from(w.rate)) as usize).min(w.left.len());
            w.left.drain(..n);
            w.right.drain(..n.min(w.right.len()));
        }
        let matched = stdout
            .lines()
            .find_map(|l| l.strip_prefix("MAME_MATCHED="))
            .map(|s| s.split(',').filter(|x| !x.is_empty()).map(String::from).collect())
            .unwrap_or_default();
        let ports = fs::read_to_string(work.join("ports.txt"))
            .unwrap_or_default()
            .lines()
            .filter_map(|l| {
                let (tag, v) = l.rsplit_once(' ')?;
                Some((tag.to_string(), u32::from_str_radix(v, 16).ok()?))
            })
            .collect();
        let fields = fs::read_to_string(work.join("fields.txt"))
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
        let sp = fs::read_to_string(work.join("sp.txt"))
            .unwrap_or_default()
            .lines()
            .map(|l| l.split(' ').filter_map(|v| u32::from_str_radix(v, 16).ok()).collect())
            .collect();
        Ok(Run { ranges, shares, per, ram, frames, wav, matched, ports, fields, sp })
    }

    #[allow(clippy::too_many_arguments)]
    fn once(
        &self,
        game: &str,
        roms: &Path,
        work: &Path,
        total: i64,
        spans: &[Span],
        checkpoints: &[i64],
        record: bool,
        start: Option<Start>,
    ) -> Result<String, String> {
        let root = match self {
            Mame::Docker(_) => "/work".to_string(),
            Mame::Local(_) => work.display().to_string(),
        };
        let rom_path = match self {
            Mame::Docker(_) => "/roms".to_string(),
            Mame::Local(_) => roms.display().to_string(),
        };
        fs::write(work.join("driver.lua"), lua(total, spans, checkpoints, record, &root, start))
            .map_err(|e| e.to_string())?;
        // A cap only: the script ends the run at `total` frames. Room for boards down to 20 Hz
        // (Midway MCR draws 30 frames a second).
        let seconds = ((total + start.map_or(0, |s| s.max_frames)) / 20 + 15).max(30).to_string();
        let script = format!("{root}/driver.lua");
        let nvram = format!("{root}/nvram");
        let cfg = format!("{root}/cfg");
        let wav = format!("{root}/mame.wav");
        let mut args = vec![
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
            &cfg,
            "-autoboot_delay",
            "0",
            "-autoboot_script",
            &script,
            "-seconds_to_run",
            &seconds,
        ];
        if record {
            args.extend(["-wavwrite", &wav]);
        }
        let out = self
            .command(Some((roms, work)), &args)
            .output()
            .map_err(|e| format!("cannot start MAME: {e}"))?;
        let stdout = String::from_utf8_lossy(&out.stdout).to_string();
        if record && !work.join("ram.txt").exists() {
            let err = String::from_utf8_lossy(&out.stderr);
            let tail: String =
                err.lines().filter(|l| !l.contains("Fontconfig")).collect::<Vec<_>>().join(" ");
            return Err(tail
                .chars()
                .rev()
                .take(300)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect());
        }
        Ok(stdout)
    }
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

fn lua(
    total: i64,
    spans: &[Span],
    checkpoints: &[i64],
    record: bool,
    root: &str,
    start: Option<Start>,
) -> String {
    let cps: Vec<String> = checkpoints.iter().map(|f| format!("[{f}] = true")).collect();
    let sp: Vec<String> = spans
        .iter()
        .map(|s| {
            let b: Vec<String> =
                s.buttons.iter().map(|b| format!("\"{}\"", schedule::mame_token(b))).collect();
            format!("  {{ s = {}, e = {}, b = {{ {} }} }},", s.start, s.end, b.join(", "))
        })
        .collect();
    include_str!("mame.lua")
        .replace("@TOTAL@", &total.to_string())
        .replace("@CHECKPOINTS@", &cps.join(", "))
        .replace("@SPANS@", &sp.join("\n"))
        .replace("@RECORD@", if record { "true" } else { "false" })
        .replace("@ROOT@", root)
        .replace("@STARTPC@", &start.map_or("nil".into(), |s| s.pc_below.to_string()))
        .replace("@STARTMAX@", &start.map_or(0, |s| s.max_frames).to_string())
}

/// The raw frames file: a little-endian u32 frame, u16 width and u16 height, then width *
/// height 32-bit pixels (B, G, R, A in memory).
fn read_frames(path: &Path) -> BTreeMap<i64, Frame> {
    let mut out = BTreeMap::new();
    let Ok(data) = fs::read(path) else { return out };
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
    /// Runs `game` from power on with MAME's debugger tracing its main CPU for frames
    /// `from..=to` (`trace.lua`); returns the trace.
    pub fn trace(
        &self,
        game: &str,
        roms: &Path,
        work: &Path,
        from: i64,
        to: i64,
    ) -> Result<String, String> {
        fs::create_dir_all(work).map_err(|e| e.to_string())?;
        let root = match self {
            Mame::Docker(_) => "/work".to_string(),
            Mame::Local(_) => work.display().to_string(),
        };
        let rom_path = match self {
            Mame::Docker(_) => "/roms".to_string(),
            Mame::Local(_) => roms.display().to_string(),
        };
        let lua = include_str!("trace.lua")
            .replace("@FROM@", &from.to_string())
            .replace("@TO@", &to.to_string())
            .replace("@ROOT@", &root);
        fs::write(work.join("trace.lua"), lua).map_err(|e| e.to_string())?;
        let script = format!("{root}/trace.lua");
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
            &root,
            "-cfg_directory",
            &root,
            "-debug",
            "-debugger",
            "none",
            "-autoboot_delay",
            "0",
            "-autoboot_script",
            &script,
            "-seconds_to_run",
            &seconds,
        ];
        let out = self
            .command(Some((roms, work)), &args)
            .output()
            .map_err(|e| format!("cannot start MAME: {e}"))?;
        fs::read_to_string(work.join("mame.tr")).map_err(|_| {
            format!("MAME wrote no trace: {}", String::from_utf8_lossy(&out.stderr).trim())
        })
    }
}
