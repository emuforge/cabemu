//! Developer CLI for `cabemu`: headless stepping, arcade coin/start/audio
//! playability probing (`probe`), screenshots/WAV export, determinism and
//! savestate reload checks (`verify`, `core`, `reload`), driver registry
//! inspection (`drivers`, `identify`), and opt-in `--features firmware`
//! boundary hooks.
#![forbid(unsafe_code)]

mod cps3;
mod disk;
mod loadcheck;
mod mame_listed;
mod reference;

use std::fs;
use std::path::Path;
use std::time::Instant;

use cabemu_core::{
    Console, CoreSettings, CpuMode, EmptyRomSource, RawInput, RotationMode, identify_file,
};
use forge_state::{StateIo, Stateful};

/// Raw P1 input bit positions matching `cabemu-core` / `ArcadePad`.
const BIT_UP: u32 = 1 << 0;
const BIT_DOWN: u32 = 1 << 1;
const BIT_LEFT: u32 = 1 << 2;
const BIT_RIGHT: u32 = 1 << 3;
const BIT_BTN1: u32 = 1 << 4;
const BIT_BTN2: u32 = 1 << 5;
const BIT_BTN3: u32 = 1 << 6;
const BIT_START: u32 = 1 << 10;
const BIT_COIN: u32 = 1 << 11;

const FNV_OFFSET: u64 = 0xCBF2_9CE4_8422_2325;
const DEFAULT_RUN_FRAMES: usize = 300;
const DEFAULT_PROBE_FRAMES: usize = 720;
const MIN_PROBE_FRAMES: usize = 40;

enum DevErr {
    Refused(String),
    Fatal(String),
}

impl From<String> for DevErr {
    fn from(s: String) -> Self {
        Self::Fatal(s)
    }
}

impl From<&str> for DevErr {
    fn from(s: &str) -> Self {
        Self::Fatal(s.to_owned())
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        print_usage();
        return;
    }
    let res = match args[0].as_str() {
        "drivers" => cmd_drivers(),
        "catalog" => cmd_catalog(&args[1..]),
        "identify" => cmd_identify(&args[1..]),
        "rom-find" => cmd_rom_find(&args[1..]),
        "loadcheck" => loadcheck::cmd(&args[1..]),
        "mame-listed" => mame_listed::cmd(&args[1..]),
        "disk" => disk::cmd_disk(&args[1..]).map_err(DevErr::Fatal),
        "run" => cmd_run(&args[1..]),
        "probe" => cmd_probe(&args[1..]),
        "verify" => cmd_verify(&args[1..]),
        "core" => cmd_core(&args[1..]),
        "reload" => cmd_reload(&args[1..]),
        "hints" => cmd_hints(&args[1..]),
        "cps3" => cps3::cmd(&args[1..]),
        "reference" => reference::cmd(&args[1..]).map_err(DevErr::Fatal),
        #[cfg(feature = "firmware")]
        "firmware-id" => cmd_firmware_id(&args[1..]),
        other => Err(DevErr::Fatal(format!("unknown subcommand: {other}"))),
    };
    if let Err(e) = res {
        match e {
            DevErr::Refused(msg) => {
                eprintln!("cabemu-dev: {msg}");
                std::process::exit(3);
            }
            DevErr::Fatal(msg) => {
                eprintln!("cabemu-dev: {msg}");
                std::process::exit(1);
            }
        }
    }
}

fn print_usage() {
    println!(
        "Usage: cabemu-dev <command> [options] [<rom.zip|@cabtest|@cabtest_v>]\n\
         Commands:\n\
         \x20 drivers\n\
         \x20 catalog [--json]\n\
         \x20 identify [--all] <rom.zip|disk.chd>  (--all: every set it may be, in the order tried)\n\
         \x20 loadcheck [--quick] [--jobs N] [--only NAME,...] <dir>  (identify and load every zip, no frames run)\n\
         \x20 mame-listed [--out FILE] <mame/src/mame>  (revisions and CRC-32s from MAME's drivers)\n\
         \x20 rom-find <a.zip> <region> <b.zip> <region> [--min N]  (shared runs, offsets only)\n\
         \x20 disk [--sectors N] <hard-disk.chd>\n\
         \x20 run [--frames N] [--headless|--no-video] [--seed N] [--coin-start] [--inputs-json PATH] [--require-audio] [--rotation auto|0|90|270|180|tate] [--fast-boot] [--cpu fast|interp|plain] [--crosshair] [--png] [--screenshot PATH.ppm|.png] [--screenshot-dir DIR] [--checkpoints F1,F2,...] [--wav PATH.wav] [--state PATH] [--firmware PATH] <game>\n\
         \x20 probe [--frames N] [--inputs-json PATH] [--require-audio] [--rotation auto|0|90|270|180|tate] [--fast-boot] [--cpu fast|interp|plain] [--crosshair] [--png] [--screenshot PATH.ppm|.png] [--screenshot-dir DIR] [--checkpoints F1,F2,...] [--wav PATH.wav] [--ram-dump PATH] [--trace PATH --trace-frames FROM-TO] [--state PATH] [--firmware PATH] <game>\n\
         \x20 verify [--frames N] [--seed N] [--out FILE] <game>\n\
         \x20 core [--frames N] [--seed N] [--headless] --out FILE <game>\n\
         \x20 reload [--frames N] [--seed N] [--cpu MODE] [--cpu-b MODE] <game>  (MODE: fast|interp|plain; b loads the state)\n\
         \x20 hints <game>  (the controls that the menu's How to play page shows)\n\
         \x20 firmware-id <dump-path>  (requires --features firmware)"
    );
}

struct CommonOpts {
    frames: usize,
    settings: CoreSettings,
    screenshot: Option<String>,
    screenshot_dir: Option<String>,
    checkpoints: Vec<usize>,
    inputs_json: Option<String>,
    wav: Option<String>,
    ram_dump: Option<String>,
    trace: Option<String>,
    trace_frames: (u64, u64),
    render_video: bool,
    render_audio: bool,
    coin_start: bool,
    require_audio: bool,
    firmware: Option<String>,
    game: String,
    state: Option<String>,
    out: Option<String>,
    seed: Option<u64>,
    png: bool,
    /// `reload`: the path that runs the console the state is loaded into.
    cpu_b: Option<CpuMode>,
}

fn parse_opts(args: &[String]) -> Result<CommonOpts, DevErr> {
    parse_opts_with_default_frames(args, DEFAULT_RUN_FRAMES)
}

fn parse_opts_with_default_frames(
    args: &[String],
    default_frames: usize,
) -> Result<CommonOpts, DevErr> {
    let mut opts = CommonOpts {
        frames: default_frames,
        settings: CoreSettings { save_nvram: false, crosshair: false, ..CoreSettings::default() },
        screenshot: None,
        screenshot_dir: None,
        checkpoints: Vec::new(),
        inputs_json: None,
        wav: None,
        ram_dump: None,
        trace: None,
        trace_frames: (0, 0),
        render_video: true,
        render_audio: true,
        coin_start: false,
        require_audio: false,
        firmware: None,
        game: String::new(),
        state: None,
        out: None,
        seed: None,
        png: false,
        cpu_b: None,
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--frames" => {
                i += 1;
                opts.frames = args
                    .get(i)
                    .ok_or("--frames requires a number")?
                    .parse()
                    .map_err(|_| "invalid --frames")?;
            }
            "--rotation" => {
                i += 1;
                opts.settings.rotation = match args.get(i).map(String::as_str) {
                    Some("auto") => RotationMode::Auto,
                    Some("0") => RotationMode::Rot0,
                    Some("90") => RotationMode::Rot90Cw,
                    Some("270") => RotationMode::Rot90Ccw,
                    Some("180") => RotationMode::Rot180,
                    Some("tate") => RotationMode::Tate,
                    _ => return Err("--rotation must be auto|0|90|270|180|tate".into()),
                };
            }
            "--fast-boot" => {
                opts.settings.fast_boot = true;
            }
            "--cpu" | "--cpu-b" => {
                let which = args[i].clone();
                i += 1;
                let mode = match args.get(i).map(String::as_str) {
                    Some("fast") => CpuMode::Fast,
                    Some("interp") => CpuMode::Interpreter,
                    Some("plain") => CpuMode::Plain,
                    _ => return Err(format!("{which} must be fast|interp|plain").into()),
                };
                if which == "--cpu" {
                    opts.settings.cpu = mode;
                } else {
                    opts.cpu_b = Some(mode);
                }
            }
            "--crosshair" => opts.settings.crosshair = true,
            "--png" => opts.png = true,
            "--screenshot" => {
                i += 1;
                opts.screenshot = Some(args.get(i).ok_or("--screenshot requires a path")?.clone());
            }
            "--screenshot-dir" => {
                i += 1;
                opts.screenshot_dir =
                    Some(args.get(i).ok_or("--screenshot-dir requires a directory path")?.clone());
            }
            "--checkpoints" => {
                i += 1;
                let list = args.get(i).ok_or("--checkpoints requires comma-separated frames")?;
                for part in list.split(',').filter(|s| !s.trim().is_empty()) {
                    let f: usize = part
                        .trim()
                        .parse()
                        .map_err(|_| format!("invalid checkpoint frame: {part}"))?;
                    opts.checkpoints.push(f);
                }
            }
            "--inputs-json" => {
                i += 1;
                opts.inputs_json =
                    Some(args.get(i).ok_or("--inputs-json requires a path")?.clone());
            }
            "--wav" => {
                i += 1;
                opts.wav = Some(args.get(i).ok_or("--wav requires a path")?.clone());
            }
            "--trace" => {
                i += 1;
                opts.trace = Some(args.get(i).ok_or("--trace requires a path")?.clone());
            }
            "--trace-frames" => {
                i += 1;
                let v = args.get(i).ok_or("--trace-frames requires FROM-TO")?;
                let (a, b) = v.split_once('-').ok_or("--trace-frames requires FROM-TO")?;
                opts.trace_frames = (
                    a.parse().map_err(|_| "invalid --trace-frames")?,
                    b.parse().map_err(|_| "invalid --trace-frames")?,
                );
            }
            "--ram-dump" => {
                i += 1;
                opts.ram_dump = Some(args.get(i).ok_or("--ram-dump requires a path")?.clone());
            }
            "--no-video" | "--headless" => {
                opts.render_video = false;
                opts.render_audio = false;
            }
            "--coin-start" => {
                opts.coin_start = true;
            }
            "--require-audio" => {
                opts.require_audio = true;
            }
            "--out" => {
                i += 1;
                opts.out = Some(args.get(i).ok_or("--out requires a path")?.clone());
            }
            "--seed" => {
                i += 1;
                opts.seed = Some(
                    args.get(i)
                        .ok_or("--seed requires a number")?
                        .parse()
                        .map_err(|_| "invalid --seed")?,
                );
            }
            "--firmware" => {
                i += 1;
                opts.firmware = Some(args.get(i).ok_or("--firmware requires a path")?.clone());
            }
            "--state" => {
                i += 1;
                opts.state = Some(args.get(i).ok_or("--state requires a path")?.clone());
            }
            arg if arg.starts_with('-') => return Err(format!("unknown flag: {arg}").into()),
            path => opts.game = path.to_owned(),
        }
        i += 1;
    }
    if opts.game.is_empty() {
        return Err("missing game path (or @cabtest / @cabtest_v)".into());
    }
    Ok(opts)
}

fn load_console(opts: &CommonOpts) -> Result<Console, DevErr> {
    let mut console = if opts.game == "@cabtest" || opts.game == "@cabtest_v" {
        let name = format!("{}.zip", &opts.game[1..]);
        let zip = cab_drivers::test_board::synthetic_test_zip();
        Console::load(&zip, Some(&name), &EmptyRomSource, opts.settings).map_err(DevErr::Refused)?
    } else {
        Console::load_file(Path::new(&opts.game), opts.settings).map_err(DevErr::Refused)?
    };

    #[cfg(feature = "firmware")]
    if let Some(fw_path) = &opts.firmware {
        let bytes = fs::read(fw_path)
            .map_err(|e| DevErr::Fatal(format!("failed to read firmware {fw_path}: {e}")))?;
        console.set_firmware_override(bytes);
    }
    #[cfg(not(feature = "firmware"))]
    if opts.firmware.is_some() {
        return Err(DevErr::Fatal(
            "--firmware requires building cabemu-dev with --features firmware".into(),
        ));
    }

    if let Some(state_path) = &opts.state {
        let bytes = fs::read(state_path)
            .map_err(|e| DevErr::Fatal(format!("failed to read state {state_path}: {e}")))?;
        let payload = forge_state::unpack(&bytes, "cabemu", console.canonical_id())
            .or_else(|_| {
                let dir_id = Path::new(state_path)
                    .parent()
                    .and_then(|p| p.file_name())
                    .and_then(|n| n.to_str())
                    .unwrap_or("");
                forge_state::unpack(&bytes, "cabemu", dir_id)
            })
            .map_err(DevErr::Fatal)?;
        console.load_state(payload).map_err(DevErr::Fatal)?;
    }
    Ok(console)
}

fn fnv1a_update(mut h: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

fn fnv1a(bytes: &[u8]) -> u64 {
    fnv1a_update(FNV_OFFSET, bytes)
}

const CLIP_THRESHOLD: i32 = 32760;

#[derive(Clone, Copy, Debug)]
struct AudioStats {
    peak: i32,
    sum: f64,
    sq_sum: f64,
    left_sum: f64,
    right_sum: f64,
    left_sq_sum: f64,
    right_sq_sum: f64,
    stereo_frames: u64,
    clip_count: u64,
    zero_crossings: u64,
    last_sign: i8,
    total_samples: u64,
    nonzero_samples: u64,
    hash: u64,
}

impl AudioStats {
    const fn new() -> Self {
        Self {
            peak: 0,
            sum: 0.0,
            sq_sum: 0.0,
            left_sum: 0.0,
            right_sum: 0.0,
            left_sq_sum: 0.0,
            right_sq_sum: 0.0,
            stereo_frames: 0,
            clip_count: 0,
            zero_crossings: 0,
            last_sign: 0,
            total_samples: 0,
            nonzero_samples: 0,
            hash: FNV_OFFSET,
        }
    }

    fn push(&mut self, samples: &[i16]) {
        for &s in samples {
            let v = i32::from(s);
            let abs_v = v.abs();
            self.peak = self.peak.max(abs_v);
            if abs_v >= CLIP_THRESHOLD {
                self.clip_count += 1;
            }
            let vf = f64::from(v);
            self.sum += vf;
            self.sq_sum += vf * vf;
            if s != 0 {
                self.nonzero_samples += 1;
            }
            self.hash = fnv1a_update(self.hash, &s.to_le_bytes());
        }
        for pair in samples.as_chunks::<2>().0 {
            let l = f64::from(i32::from(pair[0]));
            let r = f64::from(i32::from(pair[1]));
            self.left_sum += l;
            self.right_sum += r;
            self.left_sq_sum += l * l;
            self.right_sq_sum += r * r;
            self.stereo_frames += 1;

            let mono = i32::from(pair[0]) + i32::from(pair[1]);
            if mono > 0 {
                if self.last_sign < 0 {
                    self.zero_crossings += 1;
                }
                self.last_sign = 1;
            } else if mono < 0 {
                if self.last_sign > 0 {
                    self.zero_crossings += 1;
                }
                self.last_sign = -1;
            }
        }
        self.total_samples += samples.len() as u64;
    }

    fn dc_offset(self) -> f64 {
        if self.total_samples > 0 { self.sum / self.total_samples as f64 } else { 0.0 }
    }

    fn rms(self) -> f64 {
        if self.total_samples > 0 { (self.sq_sum / self.total_samples as f64).sqrt() } else { 0.0 }
    }

    fn ac_rms(self) -> f64 {
        if self.total_samples > 0 {
            let n = self.total_samples as f64;
            let mean = self.sum / n;
            ((self.sq_sum / n) - mean * mean).max(0.0).sqrt()
        } else {
            0.0
        }
    }

    fn clip_ratio(self) -> f64 {
        if self.total_samples > 0 {
            self.clip_count as f64 / self.total_samples as f64
        } else {
            0.0
        }
    }

    fn lr_ratio(self) -> f64 {
        if self.stereo_frames == 0 {
            return 1.0;
        }
        let n = self.stereo_frames as f64;
        let l_mean = self.left_sum / n;
        let r_mean = self.right_sum / n;
        let l_ac = ((self.left_sq_sum / n) - l_mean * l_mean).max(0.0).sqrt();
        let r_ac = ((self.right_sq_sum / n) - r_mean * r_mean).max(0.0).sqrt();
        let hi = l_ac.max(r_ac);
        if hi < 1e-6 { 1.0 } else { l_ac.min(r_ac) / hi }
    }

    fn zcr_hz(self, sample_rate: u32) -> f64 {
        if self.stereo_frames > 1 {
            (self.zero_crossings as f64 * f64::from(sample_rate))
                / (2.0 * self.stereo_frames as f64)
        } else {
            0.0
        }
    }

    fn nonzero_ratio(self) -> f64 {
        if self.total_samples > 0 {
            self.nonzero_samples as f64 / self.total_samples as f64
        } else {
            0.0
        }
    }
}

fn frame_ac_rms(samples: &[i16]) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let mut sum = 0.0f64;
    let mut sq_sum = 0.0f64;
    for &s in samples {
        let v = f64::from(i32::from(s));
        sum += v;
        sq_sum += v * v;
    }
    let n = samples.len() as f64;
    let mean = sum / n;
    ((sq_sum / n) - mean * mean).max(0.0).sqrt()
}

#[derive(Clone, Debug, PartialEq)]
struct InputSpan {
    start: usize,
    end: usize,
    /// Player `0..=3` (`"player"` in the file counts from 1).
    player: usize,
    bits: u32,
    /// `[left_x, left_y, right_x, right_y]`, up above zero.
    axes: Option<[i16; 4]>,
    /// Mouse at `(x, y)` across the picture (`0.0..=1.0`) with its left and right buttons.
    pointer: Option<(f32, f32, bool, bool)>,
}

fn button_name_to_bit(name: &str) -> Result<u32, DevErr> {
    match name.to_ascii_lowercase().as_str() {
        "up" => Ok(BIT_UP),
        "down" => Ok(BIT_DOWN),
        "left" => Ok(BIT_LEFT),
        "right" => Ok(BIT_RIGHT),
        "btn1" | "b1" | "button1" => Ok(BIT_BTN1),
        "btn2" | "b2" | "button2" => Ok(BIT_BTN2),
        "btn3" | "b3" | "button3" => Ok(BIT_BTN3),
        "btn4" | "b4" | "button4" => Ok(1 << 7),
        "btn5" | "b5" | "button5" => Ok(1 << 8),
        "btn6" | "b6" | "button6" => Ok(1 << 9),
        "start" | "start1" => Ok(BIT_START),
        "coin" | "coin1" => Ok(BIT_COIN),
        "service" => Ok(1 << 12),
        "l2" => Ok(1 << 13),
        "r2" => Ok(1 << 14),
        other => Err(DevErr::Fatal(format!("unknown button name in inputs json: {other}"))),
    }
}

/// Reads an input script: a JSON array of spans `{"start": F, "end": F, "buttons": [...],
/// "player": 1..4, "axes": [lx, ly, rx, ry], "pointer": [x, y], "click": "left"|"right"}`,
/// each held from frame `start` up to (not including) `end`. All but `start` and `end` are
/// optional.
fn parse_inputs_json_str(src: &str) -> Result<Vec<InputSpan>, DevErr> {
    let bad = |why: String| DevErr::Fatal(format!("inputs json: {why}"));
    let doc: serde_json::Value = serde_json::from_str(src).map_err(|e| bad(e.to_string()))?;
    let list = doc.as_array().ok_or_else(|| bad("must be an array of span objects".into()))?;
    let mut spans = Vec::with_capacity(list.len());
    for span in list {
        let num = |key: &str| {
            span.get(key)
                .and_then(serde_json::Value::as_u64)
                .ok_or_else(|| bad(format!("missing integer \"{key}\"")))
        };
        let (start, end) = (num("start")? as usize, num("end")? as usize);
        let player = span.get("player").and_then(serde_json::Value::as_u64).unwrap_or(1);
        if !(1..=4).contains(&player) {
            return Err(bad(format!("player {player} is not 1 to 4")));
        }
        let mut bits = 0;
        for name in span.get("buttons").and_then(serde_json::Value::as_array).into_iter().flatten()
        {
            bits |= button_name_to_bit(
                name.as_str().ok_or_else(|| bad("a button is not text".into()))?,
            )?;
        }
        let axes = match span.get("axes").and_then(serde_json::Value::as_array) {
            Some(a) if a.len() == 4 => {
                let mut out = [0i16; 4];
                for (o, v) in out.iter_mut().zip(a) {
                    let v = v.as_i64().ok_or_else(|| bad("an axis is not an integer".into()))?;
                    *o = v.clamp(-32_767, 32_767) as i16;
                }
                Some(out)
            }
            Some(_) => return Err(bad("\"axes\" needs four values".into())),
            None => None,
        };
        let click = span.get("click").and_then(serde_json::Value::as_str);
        let pointer = match span.get("pointer").and_then(serde_json::Value::as_array) {
            Some(p) if p.len() == 2 => {
                let at = |i: usize| p[i].as_f64().map(|v| v as f32);
                let (Some(x), Some(y)) = (at(0), at(1)) else {
                    return Err(bad("\"pointer\" needs two numbers".into()));
                };
                Some((x, y, click == Some("left"), click == Some("right")))
            }
            Some(_) => return Err(bad("\"pointer\" needs two numbers".into())),
            None => None,
        };
        spans.push(InputSpan { start, end, player: (player - 1) as usize, bits, axes, pointer });
    }
    Ok(spans)
}

fn load_inputs_json(path: &str) -> Result<Vec<InputSpan>, DevErr> {
    let text = fs::read_to_string(path)
        .map_err(|e| DevErr::Fatal(format!("failed to read inputs json {path}: {e}")))?;
    parse_inputs_json_str(&text)
}

/// The script's input for `frame`, added to `base` (the `--coin-start` schedule, or nothing).
fn input_for_script(spans: &[InputSpan], frame: usize) -> RawInput {
    script_over(RawInput::default(), spans, frame)
}

fn script_over(mut input: RawInput, spans: &[InputSpan], frame: usize) -> RawInput {
    for s in spans.iter().filter(|s| (s.start..s.end).contains(&frame)) {
        input.buttons[s.player] |= s.bits;
        if let Some(axes) = s.axes {
            input.axes[s.player] = axes;
        }
    }
    input
}

/// Gives the console the script's mouse for `frame` (off the picture when no span has one).
fn script_pointer(console: &mut Console, spans: &[InputSpan], frame: usize) {
    let at = spans.iter().filter(|s| (s.start..s.end).contains(&frame)).find_map(|s| s.pointer);
    match at {
        Some((x, y, left, right)) => console.set_pointer(x, y, left, right, true),
        None => console.set_pointer(0.0, 0.0, false, false, false),
    }
}

fn resolve_checkpoints(opts: &CommonOpts, attract_frames: usize) -> Vec<usize> {
    if opts.screenshot_dir.is_none() || opts.frames == 0 {
        return Vec::new();
    }
    let last = opts.frames - 1;
    let mut pts: Vec<usize> = if !opts.checkpoints.is_empty() {
        opts.checkpoints.iter().map(|&f| f.min(last)).collect()
    } else if opts.frames > 240 {
        let mut v: Vec<usize> =
            [240usize, 480, 720, 900].into_iter().filter(|&f| f < opts.frames).collect();
        v.push(last);
        v
    } else {
        vec![attract_frames.saturating_sub(1).min(last), last]
    };
    pts.sort_unstable();
    pts.dedup();
    pts
}

fn save_checkpoint_ppm(
    dir: &str,
    frame: usize,
    console: &mut Console,
    png: bool,
) -> Result<(), DevErr> {
    let (w, h, fb) = console.video_output();
    let ext = if png { "png" } else { "ppm" };
    let path = format!("{dir}/frame_{frame:04}.{ext}");
    write_ppm(&path, w, h, fb)?;
    Ok(())
}

fn count_non_black(rgba: &[u8]) -> usize {
    rgba.as_chunks::<4>().0.iter().filter(|p| p[0] > 4 || p[1] > 4 || p[2] > 4).count()
}

fn frame_delta_pixels(a: &[u8], b: &[u8]) -> (usize, usize) {
    let pa = a.as_chunks::<4>().0;
    let pb = b.as_chunks::<4>().0;
    let total = pa.len().max(pb.len());
    if pa.len() != pb.len() {
        return (total, total);
    }
    let changed = pa
        .iter()
        .zip(pb.iter())
        .filter(|(x, y)| {
            x[0].abs_diff(y[0]) > 4 || x[1].abs_diff(y[1]) > 4 || x[2].abs_diff(y[2]) > 4
        })
        .count();
    (changed, total)
}

/// Number of initial idle boot/attract frames before injecting coins and gameplay inputs.
fn coin_start_attract_frames(total_frames: usize) -> usize {
    if total_frames >= 480 { 240 } else { (total_frames * 2 / 5).clamp(1, 240) }
}

/// Realistic timed arcade coin-up (2x `COIN`), `START`, and active gameplay inputs
/// (`UP`/`DOWN`/`LEFT`/`RIGHT`, `BTN1`, `BTN2`, `BTN3`) after an initial boot/attract phase.
fn coin_start_input_for_frame(frame: usize, total_frames: usize) -> RawInput {
    let attract = coin_start_attract_frames(total_frames);
    let Some(t) = frame.checked_sub(attract) else {
        return RawInput::default();
    };
    let post = total_frames.saturating_sub(attract);
    let mut p1 = 0u32;

    if post >= 240 {
        // Full arcade schedule: spaced coin-up/start waves (t=0..92 for fast-booting boards,
        // t=140..228 for boards with 5-6s hardware POST such as Pac-Man/Neo Geo, and t=480..568
        // when post >= 600 for floppy-booting boards such as Sega System 24), interleaved with
        // sustained directional movement and BTN1/BTN2/BTN3 gameplay taps.
        let wave3 = post >= 600;
        match t {
            0..8 | 28..36 | 140..148 | 168..176 => p1 |= BIT_COIN,
            56..64 | 196..204 => p1 |= BIT_START,
            84..92 | 220..228 => p1 |= BIT_BTN1,
            480..488 | 508..516 if wave3 => p1 |= BIT_COIN,
            536..544 if wave3 => p1 |= BIT_START,
            560..568 if wave3 => p1 |= BIT_BTN1,
            g if (96..136).contains(&g) || g >= 232 => {
                let step = if g >= 232 { g - 232 } else { g - 96 };
                p1 |= match (step / 24) % 4 {
                    0 => BIT_RIGHT,
                    1 => BIT_LEFT,
                    2 => BIT_UP,
                    _ => BIT_DOWN,
                };
                match step % 36 {
                    4..12 => p1 |= BIT_BTN1,
                    16..24 => p1 |= BIT_BTN2,
                    28..36 => p1 |= BIT_BTN3,
                    _ => {}
                }
            }
            _ => {}
        }
    } else if post >= 96 {
        // Medium schedule (e.g., 180-479 total frames).
        match t {
            0..6 | 18..24 => p1 |= BIT_COIN,
            36..42 => p1 |= BIT_START,
            g if g >= 54 => {
                let step = g - 54;
                p1 |= match (step / 12) % 4 {
                    0 => BIT_RIGHT,
                    1 => BIT_LEFT,
                    2 => BIT_UP,
                    _ => BIT_DOWN,
                };
                match step % 24 {
                    2..8 => p1 |= BIT_BTN1,
                    10..16 => p1 |= BIT_BTN2,
                    18..24 => p1 |= BIT_BTN3,
                    _ => {}
                }
            }
            _ => {}
        }
    } else {
        // Compact schedule for very short test runs (40-159 total frames).
        match t {
            0..3 | 6..9 => p1 |= BIT_COIN,
            12..15 => p1 |= BIT_START,
            g if g >= 18 => {
                let step = g - 18;
                p1 |= match (step / 4) % 4 {
                    0 => BIT_RIGHT,
                    1 => BIT_LEFT,
                    2 => BIT_UP,
                    _ => BIT_DOWN,
                };
                match step % 6 {
                    0..2 => p1 |= BIT_BTN1,
                    2..4 => p1 |= BIT_BTN2,
                    _ => p1 |= BIT_BTN3,
                }
            }
            _ => {}
        }
    }

    RawInput { buttons: [p1, 0, 0, 0], axes: [[0; 4]; 4] }
}

/// Appends the board's work RAM after a frame to a `--ram-dump` file (the same
/// number of bytes each frame), for comparing with a reference frame by frame.
fn dump_ram(
    out: &mut Option<std::io::BufWriter<fs::File>>,
    console: &mut Console,
) -> Result<(), DevErr> {
    if let Some(w) = out
        && let Some(ram) = console.work_ram()
    {
        std::io::Write::write_all(w, &ram)
            .map_err(|e| DevErr::Fatal(format!("failed to write RAM dump: {e}")))?;
    }
    Ok(())
}

/// Hash of the board's work RAM in address order (`Console::work_ram`, so boards that keep it
/// as words count too); 0 for a board that exposes none.
fn ram_hash(console: &mut Console) -> u64 {
    console.work_ram().map_or(0, |ram| fnv1a(&ram))
}

fn audio_hash(console: &Console) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &s in console.audio_samples() {
        h = fnv1a_update(h, &s.to_le_bytes());
    }
    h
}

fn state_hash(console: &mut Console) -> u64 {
    let mut io = StateIo::save();
    console.state(&mut io);
    fnv1a(&io.into_bytes())
}

fn input_for_frame(frame: usize, seed: Option<u64>) -> RawInput {
    let mut p1 = 0u32;
    if let Some(s) = seed {
        match frame {
            60 | 120 => p1 |= 1 << 11,        // COIN
            150 | 210 | 270 => p1 |= 1 << 10, // START
            f if f > 180 => {
                let mut x = s ^ ((f as u64 / 12).wrapping_mul(0x9E37_79B9_7F4A_7C15));
                x ^= x >> 30;
                x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
                x ^= x >> 27;
                match x & 3 {
                    1 => p1 |= 1 << 2, // LEFT
                    2 => p1 |= 1 << 3, // RIGHT
                    _ => {}
                }
                match (x >> 2) & 3 {
                    1 => p1 |= 1 << 0, // UP
                    2 => p1 |= 1 << 1, // DOWN
                    _ => {}
                }
                if (x >> 4) & 3 == 1 {
                    p1 |= 1 << 4; // BTN1
                }
                if (x >> 6) & 3 == 1 {
                    p1 |= 1 << 5; // BTN2
                }
            }
            _ => {}
        }
    } else if frame == 120 {
        p1 |= 1 << 11; // COIN
    } else if frame == 180 {
        p1 |= 1 << 10; // START
    }
    RawInput { buttons: [p1, 0, 0, 0], axes: [[0; 4]; 4] }
}

/// Writes a picture: PNG when `path` ends in `.png`, else binary PPM.
fn write_ppm(path: &str, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    if path.ends_with(".png") {
        return write_png(path, width, height, rgba);
    }
    let mut out = format!("P6\n{width} {height}\n255\n").into_bytes();
    out.reserve((width as usize) * (height as usize) * 3);
    for px in rgba.as_chunks::<4>().0 {
        out.extend_from_slice(&px[0..3]);
    }
    fs::write(path, out).map_err(|e| format!("failed to write {path}: {e}"))
}

fn write_png(path: &str, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    let file = fs::File::create(path).map_err(|e| format!("failed to write {path}: {e}"))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    enc.set_color(png::ColorType::Rgba);
    enc.write_header()
        .and_then(|mut wr| wr.write_image_data(rgba))
        .map_err(|e| format!("failed to write {path}: {e}"))
}

fn write_wav(path: &str, samples: &[i16], sample_rate: u32) -> Result<(), String> {
    let data_bytes = (samples.len() * 2) as u32;
    let riff_size = 36u32.saturating_add(data_bytes);
    let byte_rate = sample_rate * 4;
    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&4u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    fs::write(path, out).map_err(|e| format!("failed to write {path}: {e}"))
}

fn cmd_drivers() -> Result<(), DevErr> {
    let drivers = cab_drivers::registry::all_drivers();
    println!("Registered board families ({}):", drivers.len());
    for f in drivers {
        println!("  {:<12} {}", f.driver_id, f.family_name);
    }
    let sets = cab_drivers::registry::all_rom_sets();
    println!("Registered ROM sets ({}):", sets.len());
    for d in sets {
        let rel = d.parent.map_or_else(|| "parent".to_owned(), |p| format!("clone of {p}"));
        println!(
            "  {:<12} [{:<8}] ({}) {}x{} @ {:.2} Hz {:?} - {}",
            d.shortname,
            d.driver_id,
            rel,
            d.screen.width,
            d.screen.height,
            d.screen.refresh_hz,
            d.screen.orientation,
            d.description
        );
    }
    Ok(())
}

fn slug_from_shortname(shortname: &str) -> String {
    let mut out = String::with_capacity(shortname.len());
    for ch in shortname.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if ch == '_' || ch == '-' {
            out.push('-');
        }
    }
    out
}

fn cmd_catalog(args: &[String]) -> Result<(), DevErr> {
    let as_json = args.iter().any(|a| a == "--json");
    let mut parents: Vec<&'static cabemu_core::RomSetDesc> = cab_drivers::registry::all_rom_sets()
        .into_iter()
        .filter(|d| !d.is_clone() && d.driver_id != cab_drivers::test_board::DRIVER_ID)
        .collect();
    parents.sort_by_key(|d| slug_from_shortname(d.shortname));

    if as_json {
        println!("[");
        for (i, d) in parents.iter().enumerate() {
            let id = slug_from_shortname(d.shortname);
            let short = d.shortname.replace('\\', "\\\\").replace('"', "\\\"");
            let drv = d.driver_id.replace('\\', "\\\\").replace('"', "\\\"");
            let name = d.description.replace('\\', "\\\\").replace('"', "\\\"");
            let pub_name = d.manufacturer.replace('\\', "\\\\").replace('"', "\\\"");
            let comma = if i + 1 < parents.len() { "," } else { "" };
            let analog = if d.uses_analog { ", \"analog\": true" } else { "" };
            if pub_name.is_empty() {
                println!(
                    "  {{\"id\": \"{id}\", \"shortname\": \"{short}\", \"driver\": \"{drv}\", \"name\": \"{name}\"{analog}}}{comma}"
                );
            } else {
                println!(
                    "  {{\"id\": \"{id}\", \"shortname\": \"{short}\", \"driver\": \"{drv}\", \"name\": \"{name}\", \"publisher\": \"{pub_name}\"{analog}}}{comma}"
                );
            }
        }
        println!("]");
        return Ok(());
    }

    println!("# cabemu compatibility lab parent-set catalog (tab-separated, 7 fields).");
    println!("# Tracks parent sets only; cab-rom resolves clones and revisions at runtime.");
    println!("# Fields: key(40-hex)\tid\trelease\tname\tpublisher\taliases\tpictures");
    for d in parents {
        let key = cabemu_core::canonical_parent_id(d.shortname);
        let id = slug_from_shortname(d.shortname);
        let drv = slug_from_shortname(d.driver_id);
        let release = format!("{drv}-{}", &key[..8]);
        let name = d.description.replace(['\t', '\n', '\r'], " ");
        let publisher = d.manufacturer.replace(['\t', '\n', '\r'], " ");
        println!("{key}\t{id}\t{release}\t{name}\t{publisher}\t\t");
    }
    Ok(())
}

/// Loads `zip`'s set and returns region `name` (for `rom-find`).
fn load_region(zip: &str, name: &str) -> Result<Vec<u8>, DevErr> {
    let path = Path::new(zip);
    let (desc, _) = identify_file(path).map_err(DevErr::Refused)?;
    let bytes = fs::read(path).map_err(|e| DevErr::Fatal(format!("cannot read {zip}: {e}")))?;
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    let set = cab_rom::load_rom_set(desc, &bytes, &cab_rom::DirRomSource::new(dir))
        .map_err(DevErr::Refused)?;
    set.region(name)
        .map(<[u8]>::to_vec)
        .ok_or_else(|| DevErr::Fatal(format!("{zip} has no region {name}")))
}

/// `rom-find A.zip REGION B.zip REGION [--min N]`: the runs of at least `N` bytes (default 32)
/// of the first region that also appear in the second, as offsets and lengths only.
fn cmd_rom_find(args: &[String]) -> Result<(), DevErr> {
    let usage = "rom-find <a.zip> <region> <b.zip> <region> [--min N]";
    let [za, ra, zb, rb] = [0, 1, 2, 3].map(|i| args.get(i));
    let (Some(za), Some(ra), Some(zb), Some(rb)) = (za, ra, zb, rb) else {
        return Err(usage.into());
    };
    let min = match args.get(4).map(String::as_str) {
        Some("--min") => args.get(5).and_then(|v| v.parse().ok()).ok_or(usage)?,
        _ => 32usize,
    };
    let (a, b) = (load_region(za, ra)?, load_region(zb, rb)?);
    let mut i = 0;
    while i + min <= a.len() {
        let window = &a[i..i + min];
        if window.iter().all(|&v| v == window[0]) {
            i += 1;
            continue;
        }
        if let Some(j) = b.windows(min).position(|w| w == window) {
            let mut n = min;
            while i + n < a.len() && j + n < b.len() && a[i + n] == b[j + n] {
                n += 1;
            }
            println!("{ra}+{i:#06x} = {rb}+{j:#06x} len {n:#05x}");
            i += n;
        } else {
            i += 1;
        }
    }
    Ok(())
}

fn cmd_identify(args: &[String]) -> Result<(), DevErr> {
    let all = args.iter().any(|a| a == "--all");
    let path = args
        .iter()
        .find(|a| !a.starts_with("--"))
        .ok_or("identify [--all] requires <rom.zip> or <disk.chd>")?;
    if all {
        return print_plans(Path::new(path));
    }
    if Path::new(path).extension().is_some_and(|e| e.eq_ignore_ascii_case("chd")) {
        return disk::identify_chd(Path::new(path)).map_err(DevErr::Refused);
    }
    let (desc, info) = identify_file(Path::new(path)).map_err(DevErr::Refused)?;
    println!(
        "id={} shortname={} parent={} driver={} description={}",
        info.id, info.shortname, info.parent, info.driver_id, info.description
    );
    disk::print_set_disks(desc, Path::new(path));
    Ok(())
}

/// Every set the zip may be loaded as, in the order they are tried, and where their ROMs are.
fn print_plans(path: &Path) -> Result<(), DevErr> {
    let zip = fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    let label = path.file_name().and_then(|n| n.to_str());
    let source = cabemu_core::DirRomSource::new(dir);
    let plans = cabemu_core::rank_sets(&zip, label, &source).map_err(DevErr::Refused)?;
    for plan in plans {
        let [own, family, folder, near] = plan.counts();
        println!(
            "{} ({}): {} own={own} family={family} other={folder} near={near} missing={}{}",
            plan.name(),
            plan.identity().description,
            if plan.is_complete() { "complete" } else { "incomplete" },
            plan.missing().len(),
            if plan.borrowed().is_empty() {
                String::new()
            } else {
                format!(" from {}", plan.borrowed().join(","))
            },
        );
        for missing in plan.missing().iter().take(4) {
            println!("  missing {missing}");
        }
        for warning in plan.warnings() {
            println!("  {warning}");
        }
    }
    Ok(())
}

fn cmd_run(args: &[String]) -> Result<(), DevErr> {
    let opts = parse_opts(args)?;
    if opts.require_audio && !opts.render_audio {
        return Err(DevErr::Fatal(
            "--require-audio cannot be combined with --headless or --no-video".into(),
        ));
    }
    let script = opts.inputs_json.as_deref().map(load_inputs_json).transpose()?;
    if let Some(dir) = &opts.screenshot_dir {
        fs::create_dir_all(dir)
            .map_err(|e| DevErr::Fatal(format!("failed to create screenshot dir {dir}: {e}")))?;
    }
    let checkpoints = resolve_checkpoints(&opts, coin_start_attract_frames(opts.frames));
    let mut console = load_console(&opts)?;
    let mut wav_buf: Vec<i16> =
        if opts.wav.is_some() { Vec::with_capacity(opts.frames * 1500) } else { Vec::new() };
    let mut audio = AudioStats::new();

    let t0 = Instant::now();
    for f in 0..opts.frames {
        let base = if opts.coin_start {
            coin_start_input_for_frame(f, opts.frames)
        } else if script.is_some() {
            RawInput::default()
        } else {
            input_for_frame(f, opts.seed)
        };
        let input = match script.as_deref() {
            Some(spans) => {
                script_pointer(&mut console, spans, f);
                script_over(base, spans, f)
            }
            None => base,
        };
        console.step_frame_opts(&input, opts.render_video, opts.render_audio);
        if opts.render_audio {
            let samples = console.audio_samples();
            if opts.wav.is_some() {
                wav_buf.extend_from_slice(samples);
            }
            audio.push(samples);
        }
        if let Some(dir) = &opts.screenshot_dir
            && opts.render_video
            && checkpoints.binary_search(&f).is_ok()
        {
            save_checkpoint_ppm(dir, f, &mut console, opts.png)?;
        }
    }
    let total_us = t0.elapsed().as_micros();
    let per_frame_us = total_us as f64 / opts.frames.max(1) as f64;
    let sample_rate = console.audio_sample_rate();
    let shortname = console.rom_set().shortname;
    let (w, h, fb_hash, non_black, shot_copy) = {
        let (w, h, fb) = console.video_output();
        let non_black = count_non_black(fb);
        let fb_hash = fnv1a(fb);
        let copy = if opts.screenshot.is_some() { Some(fb.to_vec()) } else { None };
        (w, h, fb_hash, non_black, copy)
    };
    let ram = ram_hash(&mut console);
    let audio_rms = audio.rms();
    let audio_ac_rms = audio.ac_rms();
    let audio_dc = audio.dc_offset();
    let audio_clip_ratio = audio.clip_ratio();
    let audio_lr_ratio = audio.lr_ratio();
    let audio_zcr_hz = audio.zcr_hz(sample_rate);
    let audio_nonzero_ratio = audio.nonzero_ratio();

    if let (Some(shot), Some(fb)) = (&opts.screenshot, shot_copy.as_deref()) {
        write_ppm(shot, w, h, fb)?;
    }
    if let Some(wav_path) = &opts.wav {
        write_wav(wav_path, &wav_buf, sample_rate)?;
    }
    for p in 0..console.light_guns() {
        let aim = console.gun_aim(p);
        let one = f64::from(cabemu_core::AIM_ONE);
        println!(
            "gun{}: x={:.3} y={:.3}",
            p + 1,
            f64::from(aim.x()) / one,
            f64::from(aim.y()) / one
        );
    }

    println!(
        "set={} frames={} size={}x{} non_black={}/{} fb={:016x} ram={:016x} snd={:016x} peak={} rms={:.1} ac_rms={:.1} dc={:.1} clip={:.2}% lr={:.2} zcr={:.0}Hz nonzero={:.1}% us={}",
        shortname,
        opts.frames,
        w,
        h,
        non_black,
        (w as usize) * (h as usize),
        fb_hash,
        ram,
        audio.hash,
        audio.peak,
        audio_rms,
        audio_ac_rms,
        audio_dc,
        audio_clip_ratio * 100.0,
        audio_lr_ratio,
        audio_zcr_hz,
        audio_nonzero_ratio * 100.0,
        total_us
    );
    println!(
        "{{\"us\":{per_frame_us:.2},\"ram\":\"{ram:016x}\",\"fb\":\"{fb_hash:016x}\",\"snd\":\"{:016x}\",\"peak\":{},\"rms\":{audio_rms:.1},\"ac_rms\":{audio_ac_rms:.1},\"dc_offset\":{audio_dc:.1},\"clip_count\":{},\"clip_ratio\":{audio_clip_ratio:.4},\"lr_ratio\":{audio_lr_ratio:.4},\"zcr_hz\":{audio_zcr_hz:.1},\"nonzero_ratio\":{audio_nonzero_ratio:.4}}}",
        audio.hash, audio.peak, audio.clip_count
    );
    if opts.require_audio && audio.peak == 0 {
        return Err(DevErr::Fatal(format!("run failed for {shortname}: audio is silent (peak=0)")));
    }
    Ok(())
}

struct ProbeReport {
    shortname: &'static str,
    driver: &'static str,
    sample_rate: u32,
    frames: usize,
    attract_frames: usize,
    ingame_frames: usize,
    width: u32,
    height: u32,
    total_pixels: usize,
    attract_non_black: usize,
    attract_fb_hash: u64,
    ingame_non_black: usize,
    ingame_fb_hash: u64,
    phase_delta_pixels: usize,
    input_delta_pixels: usize,
    attract_audio: AudioStats,
    ingame_audio: AudioStats,
    attract_steady_ratio: f64,
    onset_frame: Option<usize>,
    total_us: u128,
}

fn probe_flags(r: &ProbeReport) -> Vec<&'static str> {
    let mut flags = Vec::new();
    let attract_ac = r.attract_audio.ac_rms();
    let ingame_ac = r.ingame_audio.ac_rms();
    let attract_dc = r.attract_audio.dc_offset().abs();
    let ingame_dc = r.ingame_audio.dc_offset().abs();
    let attract_zcr = r.attract_audio.zcr_hz(r.sample_rate);
    let onset_delay = r.onset_frame.map(|f| f.saturating_sub(r.attract_frames));

    if r.ingame_audio.peak == 0 || ingame_ac < 1.0 {
        flags.push("silent");
    }
    if attract_dc > 2000.0 || ingame_dc > 2000.0 {
        flags.push("high_dc");
    }
    if r.attract_audio.clip_ratio() > 0.01 || r.ingame_audio.clip_ratio() > 0.01 {
        flags.push("clipping");
    }
    if attract_ac > 300.0
        && (attract_zcr > 3000.0
            || (r.attract_steady_ratio > 0.85 && ingame_ac <= attract_ac * 1.25))
    {
        flags.push("stuck_idle_noise");
    }
    if (ingame_ac >= 50.0 && r.ingame_audio.lr_ratio() < 0.05)
        || (attract_ac >= 50.0 && r.attract_audio.lr_ratio() < 0.05)
    {
        flags.push("dead_channel");
    }
    if ingame_ac >= 25.0 && attract_ac < 50.0 && onset_delay.is_some_and(|d| d > 150) {
        flags.push("delayed_audio");
    }
    if r.input_delta_pixels == 0 {
        flags.push("no_input_delta");
    }
    if r.total_pixels > 0 && r.ingame_non_black * 100 < r.total_pixels * 2 {
        flags.push("low_video");
    }
    flags
}

fn run_probe(opts: &CommonOpts) -> Result<ProbeReport, DevErr> {
    if !opts.render_video || !opts.render_audio {
        return Err(DevErr::Fatal(
            "probe requires video and audio rendering (cannot use --headless or --no-video)".into(),
        ));
    }
    if opts.frames < MIN_PROBE_FRAMES {
        return Err(DevErr::Fatal(format!(
            "probe requires at least {MIN_PROBE_FRAMES} frames (got {})",
            opts.frames
        )));
    }
    let script = opts.inputs_json.as_deref().map(load_inputs_json).transpose()?;
    if let Some(dir) = &opts.screenshot_dir {
        fs::create_dir_all(dir)
            .map_err(|e| DevErr::Fatal(format!("failed to create screenshot dir {dir}: {e}")))?;
    }
    let mut console = load_console(opts)?;
    let attract_frames = if let Some(spans) = script.as_deref() {
        spans
            .iter()
            .map(|s| s.start)
            .min()
            .unwrap_or_else(|| coin_start_attract_frames(opts.frames))
            .clamp(1, opts.frames.saturating_sub(1))
    } else {
        coin_start_attract_frames(opts.frames)
    };
    let checkpoints = resolve_checkpoints(opts, attract_frames);
    let ingame_frames = opts.frames - attract_frames;
    let compare_len = ingame_frames.min(360);
    let compare_frame = attract_frames + compare_len - 1;

    let mut wav_buf: Vec<i16> =
        if opts.wav.is_some() { Vec::with_capacity(opts.frames * 1500) } else { Vec::new() };
    let mut attract_audio = AudioStats::new();
    let mut ingame_audio = AudioStats::new();
    let mut attract_frame_rms = Vec::with_capacity(attract_frames);

    let mut ram_dump = opts
        .ram_dump
        .as_deref()
        .map(|path| {
            fs::File::create(path)
                .map(std::io::BufWriter::new)
                .map_err(|e| DevErr::Fatal(format!("failed to create RAM dump {path}: {e}")))
        })
        .transpose()?;
    if let Some(path) = &opts.trace {
        cab_drivers::trace::start(path, opts.trace_frames.0, opts.trace_frames.1)
            .map_err(|e| DevErr::Fatal(format!("failed to create trace {path}: {e}")))?;
    }
    let t0 = Instant::now();
    for f in 0..attract_frames {
        cab_drivers::trace::set_frame(f as u64);
        console.step_frame_opts(&RawInput::default(), true, true);
        dump_ram(&mut ram_dump, &mut console)?;
        let samples = console.audio_samples();
        if opts.wav.is_some() {
            wav_buf.extend_from_slice(samples);
        }
        attract_audio.push(samples);
        if f >= 30 {
            attract_frame_rms.push(frame_ac_rms(samples));
        }
        if let Some(dir) = &opts.screenshot_dir
            && checkpoints.binary_search(&f).is_ok()
        {
            save_checkpoint_ppm(dir, f, &mut console, opts.png)?;
        }
    }

    let attract_ac = attract_audio.ac_rms();
    let attract_steady_ratio = if !attract_frame_rms.is_empty() && attract_ac > 1.0 {
        let steady = attract_frame_rms
            .iter()
            .filter(|&&r| (r - attract_ac).abs() <= attract_ac * 0.15)
            .count();
        steady as f64 / attract_frame_rms.len() as f64
    } else {
        0.0
    };
    let onset_threshold = if attract_ac < 50.0 { (attract_ac * 2.0).max(25.0) } else { 25.0 };
    let mut onset_frame: Option<usize> = None;

    let (attract_fb, attract_non_black, attract_fb_hash) = {
        let (_w, _h, fb) = console.video_output();
        (fb.to_vec(), count_non_black(fb), fnv1a(fb))
    };
    let attract_state = console.save_state();

    let mut fb_with_input = Vec::new();
    for f in attract_frames..opts.frames {
        let input = if let Some(spans) = script.as_deref() {
            script_pointer(&mut console, spans, f);
            input_for_script(spans, f)
        } else {
            coin_start_input_for_frame(f, opts.frames)
        };
        cab_drivers::trace::set_frame(f as u64);
        console.step_frame_opts(&input, true, true);
        dump_ram(&mut ram_dump, &mut console)?;
        let samples = console.audio_samples();
        if opts.wav.is_some() {
            wav_buf.extend_from_slice(samples);
        }
        ingame_audio.push(samples);
        if onset_frame.is_none() && frame_ac_rms(samples) > onset_threshold {
            onset_frame = Some(f);
        }
        if f == compare_frame {
            fb_with_input = console.video_output().2.to_vec();
        }
        if let Some(dir) = &opts.screenshot_dir
            && checkpoints.binary_search(&f).is_ok()
        {
            save_checkpoint_ppm(dir, f, &mut console, opts.png)?;
        }
    }

    let sample_rate = console.audio_sample_rate();
    let shortname = console.rom_set().shortname;
    let driver = console.rom_set().driver_id;
    let (width, height, ingame_fb, ingame_non_black, ingame_fb_hash) = {
        let (w, h, fb) = console.video_output();
        (w, h, fb.to_vec(), count_non_black(fb), fnv1a(fb))
    };

    if let Some(shot) = &opts.screenshot {
        write_ppm(shot, width, height, &ingame_fb)?;
    }
    if let Some(wav_path) = &opts.wav {
        write_wav(wav_path, &wav_buf, sample_rate)?;
    }
    cab_drivers::trace::finish();
    if let Some(mut w) = ram_dump.take() {
        std::io::Write::flush(&mut w)
            .map_err(|e| DevErr::Fatal(format!("failed to write RAM dump: {e}")))?;
    }

    // Measure counterfactual input response by re-running the comparison window with no input.
    // For slow-booting media (such as floppy-based System 24 games that finish loading after
    // frame 600), continue idle replay to the final frame if the early 360-frame window saw
    // zero delta so late-wave coin/start/gameplay responses are measured accurately.
    let (input_delta_pixels, _) = if console.load_state(&attract_state).is_ok() {
        for i in 0..compare_len {
            let render = i + 1 == compare_len;
            console.step_frame_opts(&RawInput::default(), render, false);
        }
        let early = frame_delta_pixels(console.video_output().2, &fb_with_input);
        if early.0 == 0 && ingame_frames > compare_len {
            let rem = ingame_frames - compare_len;
            for i in 0..rem {
                let render = i + 1 == rem;
                console.step_frame_opts(&RawInput::default(), render, false);
            }
            frame_delta_pixels(console.video_output().2, &ingame_fb)
        } else {
            early
        }
    } else {
        (0, (width as usize) * (height as usize))
    };
    let total_us = t0.elapsed().as_micros();

    let (phase_delta_pixels, _) = frame_delta_pixels(&attract_fb, &ingame_fb);
    let total_pixels = (width as usize) * (height as usize);

    Ok(ProbeReport {
        shortname,
        driver,
        sample_rate,
        frames: opts.frames,
        attract_frames,
        ingame_frames,
        width,
        height,
        total_pixels,
        attract_non_black,
        attract_fb_hash,
        ingame_non_black,
        ingame_fb_hash,
        phase_delta_pixels,
        input_delta_pixels,
        attract_audio,
        ingame_audio,
        attract_steady_ratio,
        onset_frame,
        total_us,
    })
}

fn cmd_probe(args: &[String]) -> Result<(), DevErr> {
    let opts = parse_opts_with_default_frames(args, DEFAULT_PROBE_FRAMES)?;
    let r = run_probe(&opts)?;
    let pct = |n: usize| {
        if r.total_pixels > 0 { (n as f64 * 100.0) / r.total_pixels as f64 } else { 0.0 }
    };
    let attract_rms = r.attract_audio.rms();
    let attract_ac_rms = r.attract_audio.ac_rms();
    let attract_dc = r.attract_audio.dc_offset();
    let attract_clip_ratio = r.attract_audio.clip_ratio();
    let attract_lr = r.attract_audio.lr_ratio();
    let attract_zcr = r.attract_audio.zcr_hz(r.sample_rate);
    let attract_nz = r.attract_audio.nonzero_ratio();

    let ingame_rms = r.ingame_audio.rms();
    let ingame_ac_rms = r.ingame_audio.ac_rms();
    let ingame_dc = r.ingame_audio.dc_offset();
    let ingame_clip_ratio = r.ingame_audio.clip_ratio();
    let ingame_lr = r.ingame_audio.lr_ratio();
    let ingame_zcr = r.ingame_audio.zcr_hz(r.sample_rate);
    let ingame_nz = r.ingame_audio.nonzero_ratio();

    let onset_delay = r.onset_frame.map(|f| f.saturating_sub(r.attract_frames));
    let flags = probe_flags(&r);
    let flags_json: String = flags.iter().map(|f| format!("\"{f}\"")).collect::<Vec<_>>().join(",");
    let onset_frame_json = r.onset_frame.map_or_else(|| "null".to_owned(), |f| f.to_string());
    let onset_delay_json = onset_delay.map_or_else(|| "null".to_owned(), |d| d.to_string());

    let audio_ok = r.ingame_audio.peak > 0;
    let video_ok = r.ingame_non_black > 0;
    let responded = r.input_delta_pixels > 0;

    println!(
        "probe set={} driver={} frames={} attract={} ingame={} size={}x{} onset={} flags=[{}] us={}",
        r.shortname,
        r.driver,
        r.frames,
        r.attract_frames,
        r.ingame_frames,
        r.width,
        r.height,
        onset_frame_json,
        flags.join(","),
        r.total_us
    );
    println!(
        "  attract: non_black={}/{} fb={:016x} audio_peak={} rms={:.1} ac_rms={:.1} dc={:.1} clip={:.2}% lr={:.2} zcr={:.0}Hz nonzero={:.1}%",
        r.attract_non_black,
        r.total_pixels,
        r.attract_fb_hash,
        r.attract_audio.peak,
        attract_rms,
        attract_ac_rms,
        attract_dc,
        attract_clip_ratio * 100.0,
        attract_lr,
        attract_zcr,
        attract_nz * 100.0
    );
    println!(
        "  ingame:  non_black={}/{} fb={:016x} audio_peak={} rms={:.1} ac_rms={:.1} dc={:.1} clip={:.2}% lr={:.2} zcr={:.0}Hz nonzero={:.1}%",
        r.ingame_non_black,
        r.total_pixels,
        r.ingame_fb_hash,
        r.ingame_audio.peak,
        ingame_rms,
        ingame_ac_rms,
        ingame_dc,
        ingame_clip_ratio * 100.0,
        ingame_lr,
        ingame_zcr,
        ingame_nz * 100.0
    );
    println!(
        "  delta:   phase_changed={}/{} ({:.1}%) input_response={}/{} ({:.1}%)",
        r.phase_delta_pixels,
        r.total_pixels,
        pct(r.phase_delta_pixels),
        r.input_delta_pixels,
        r.total_pixels,
        pct(r.input_delta_pixels)
    );
    println!(
        "{{\"set\":\"{}\",\"driver\":\"{}\",\"sample_rate\":{},\"frames\":{},\"attract_frames\":{},\"ingame_frames\":{},\"width\":{},\"height\":{},\"attract_non_black\":{},\"ingame_non_black\":{},\"total_pixels\":{},\"phase_delta_pixels\":{},\"input_delta_pixels\":{},\"attract_peak\":{},\"attract_rms\":{attract_rms:.1},\"attract_ac_rms\":{attract_ac_rms:.1},\"attract_dc_offset\":{attract_dc:.1},\"attract_clip_count\":{},\"attract_clip_ratio\":{attract_clip_ratio:.4},\"attract_lr_ratio\":{attract_lr:.4},\"attract_zcr_hz\":{attract_zcr:.1},\"attract_nonzero_ratio\":{attract_nz:.4},\"ingame_peak\":{},\"ingame_rms\":{ingame_rms:.1},\"ingame_ac_rms\":{ingame_ac_rms:.1},\"ingame_dc_offset\":{ingame_dc:.1},\"ingame_clip_count\":{},\"ingame_clip_ratio\":{ingame_clip_ratio:.4},\"ingame_lr_ratio\":{ingame_lr:.4},\"ingame_zcr_hz\":{ingame_zcr:.1},\"ingame_nonzero_ratio\":{ingame_nz:.4},\"onset_frame\":{onset_frame_json},\"onset_delay_frames\":{onset_delay_json},\"flags\":[{flags_json}],\"audio_ok\":{audio_ok},\"video_ok\":{video_ok},\"responded\":{responded}}}",
        r.shortname,
        r.driver,
        r.sample_rate,
        r.frames,
        r.attract_frames,
        r.ingame_frames,
        r.width,
        r.height,
        r.attract_non_black,
        r.ingame_non_black,
        r.total_pixels,
        r.phase_delta_pixels,
        r.input_delta_pixels,
        r.attract_audio.peak,
        r.attract_audio.clip_count,
        r.ingame_audio.peak,
        r.ingame_audio.clip_count
    );

    if !audio_ok {
        return Err(DevErr::Fatal(format!(
            "probe failed for {}: post-coin/in-game audio is silent (peak=0, attract_peak={})",
            r.shortname, r.attract_audio.peak
        )));
    }
    Ok(())
}

fn cmd_verify(args: &[String]) -> Result<(), DevErr> {
    let opts = parse_opts(args)?;
    if let Some(out_path) = &opts.out {
        let mut c = load_console(&opts)?;
        let mut buf = Vec::with_capacity(opts.frames * 32);
        for f in 0..opts.frames {
            let input = input_for_frame(f, opts.seed);
            c.step_frame_opts(&input, true, true);
            buf.extend_from_slice(&ram_hash(&mut c).to_le_bytes());
            buf.extend_from_slice(&fnv1a(c.video_output().2).to_le_bytes());
            buf.extend_from_slice(&audio_hash(&c).to_le_bytes());
            buf.extend_from_slice(&state_hash(&mut c).to_le_bytes());
        }
        fs::write(out_path, buf)
            .map_err(|e| DevErr::Fatal(format!("failed to write {out_path}: {e}")))?;
        return Ok(());
    }
    let mut a = load_console(&opts)?;
    let mut b = load_console(&opts)?;
    for f in 0..opts.frames {
        let input = input_for_frame(f, opts.seed);
        a.step_frame(&input);
        b.step_frame(&input);
    }
    let fb_a = fnv1a(a.video_output().2);
    let fb_b = fnv1a(b.video_output().2);
    if fb_a != fb_b || ram_hash(&mut a) != ram_hash(&mut b) {
        return Err(DevErr::Fatal("determinism check failed: two identical runs diverged".into()));
    }
    println!("verify: OK ({} frames identical, fb={fb_a:016x})", opts.frames);
    Ok(())
}

fn cmd_core(args: &[String]) -> Result<(), DevErr> {
    let opts = parse_opts(args)?;
    let out_path =
        opts.out.as_deref().ok_or_else(|| DevErr::Fatal("core requires --out FILE".into()))?;
    let mut c = load_console(&opts)?;
    let mut buf = Vec::with_capacity(opts.frames * 8);
    for f in 0..opts.frames {
        let input = input_for_frame(f, opts.seed);
        c.step_frame_opts(&input, opts.render_video, opts.render_audio);
        let h = ram_hash(&mut c) ^ state_hash(&mut c);
        buf.extend_from_slice(&h.to_le_bytes());
    }
    fs::write(out_path, buf)
        .map_err(|e| DevErr::Fatal(format!("failed to write {out_path}: {e}")))?;
    Ok(())
}

fn cmd_reload(args: &[String]) -> Result<(), DevErr> {
    let opts = parse_opts(args)?;
    let half = opts.frames / 2;
    let mut a = load_console(&opts)?;
    for f in 0..half {
        a.step_frame(&input_for_frame(f, opts.seed));
    }
    let saved = a.save_state();

    let mut opts_b = parse_opts(args)?;
    if let Some(cpu) = opts.cpu_b {
        opts_b.settings.cpu = cpu;
    }
    let mut b = load_console(&opts_b)?;
    b.load_state(&saved).map_err(DevErr::Fatal)?;

    for f in half..opts.frames {
        let input = input_for_frame(f, opts.seed);
        a.step_frame(&input);
        b.step_frame(&input);
    }
    let fb_a = fnv1a(a.video_output().2);
    let fb_b = fnv1a(b.video_output().2);
    if fb_a != fb_b || ram_hash(&mut a) != ram_hash(&mut b) || audio_hash(&a) != audio_hash(&b) {
        return Err(DevErr::Fatal("reload check failed: savestate roundtrip diverged".into()));
    }
    println!("reload: OK ({} frames, saved at frame {half}, fb={fb_a:016x})", opts.frames);
    Ok(())
}

/// Prints how the game is played on a gamepad: the hints that the menu shows.
fn cmd_hints(args: &[String]) -> Result<(), DevErr> {
    let opts = parse_opts(args)?;
    let console = load_console(&opts)?;
    for (control, does) in console.control_hints() {
        println!("{control:<18} {does}");
    }
    println!("{:<18} {}", "(on a touch screen)", console.controller());
    println!("{:<18} {:.2} wide to 1 high", "(the picture)", console.display_aspect());
    Ok(())
}

#[cfg(feature = "firmware")]
fn cmd_firmware_id(args: &[String]) -> Result<(), DevErr> {
    let path = args.first().ok_or("firmware-id requires <dump-path>")?;
    let bytes = fs::read(path).map_err(|e| DevErr::Fatal(format!("failed to read {path}: {e}")))?;
    match forge_firmware::identify(&bytes, &[]) {
        Ok(name) => println!("firmware: known ({name})"),
        Err(sha1) => println!("firmware: sha1={sha1} ({} bytes)", bytes.len()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coin_start_schedule_injects_two_coins_start_and_all_gameplay_inputs() {
        for total in [1200usize, 900, 720, 600, 300, 180, 80] {
            let attract = coin_start_attract_frames(total);
            for f in 0..attract {
                assert_eq!(coin_start_input_for_frame(f, total), RawInput::default());
            }
            let mut coin_edges = 0usize;
            let mut prev_coin = false;
            let mut seen = 0u32;
            for f in attract..total {
                let bits = coin_start_input_for_frame(f, total).buttons[0];
                let coin = (bits & BIT_COIN) != 0;
                let start = (bits & BIT_START) != 0;
                assert!(!(coin && start), "coin and start overlapped at frame {f} (total={total})");
                if coin && !prev_coin {
                    coin_edges += 1;
                }
                prev_coin = coin;
                seen |= bits;
            }
            let min_coins = if total >= 840 { 6 } else { 2 };
            assert!(
                coin_edges >= min_coins,
                "expected at least {min_coins} coin pulses for total={total}, got {coin_edges}"
            );
            for required in [
                BIT_COIN, BIT_START, BIT_UP, BIT_DOWN, BIT_LEFT, BIT_RIGHT, BIT_BTN1, BIT_BTN2,
                BIT_BTN3,
            ] {
                assert_ne!(
                    seen & required,
                    0,
                    "missing required bit {required:#x} for total={total}"
                );
            }
        }
    }

    #[test]
    fn probe_reports_attract_silence_ingame_audio_and_input_delta_on_cabtest() {
        let args: Vec<String> = ["--frames", "180", "--require-audio", "@cabtest"]
            .into_iter()
            .map(str::to_owned)
            .collect();
        let opts = parse_opts_with_default_frames(&args, DEFAULT_PROBE_FRAMES)
            .unwrap_or_else(|_| panic!("failed to parse probe args"));
        let report = run_probe(&opts).unwrap_or_else(|_| panic!("probe failed on @cabtest"));

        assert_eq!(report.attract_audio.peak, 0, "@cabtest is silent during idle attract");
        assert!(report.ingame_audio.peak > 0, "@cabtest should play tone during gameplay BTN1");
        assert!(report.ingame_audio.nonzero_ratio() > 0.0);
        assert!(report.attract_non_black > 0);
        assert!(report.ingame_non_black > 0);
        assert!(report.input_delta_pixels > 0, "directional inputs must move @cabtest cursor");
        assert!(cmd_probe(&args).is_ok());
    }

    #[test]
    fn run_require_audio_catches_silence_and_passes_with_coin_start() {
        let silent_args: Vec<String> = ["--frames", "180", "--require-audio", "@cabtest"]
            .into_iter()
            .map(str::to_owned)
            .collect();
        assert!(cmd_run(&silent_args).is_err(), "silent attract run must fail --require-audio");

        let coin_start_args: Vec<String> =
            ["--frames", "180", "--coin-start", "--require-audio", "@cabtest"]
                .into_iter()
                .map(str::to_owned)
                .collect();
        assert!(
            cmd_run(&coin_start_args).is_ok(),
            "--coin-start run on @cabtest must pass --require-audio"
        );
    }

    #[test]
    fn audio_stats_computes_dc_ac_rms_clip_lr_and_zcr() {
        // Pure DC signal at +5000 on both channels: ac_rms must be 0, dc must be 5000.
        let mut dc_only = AudioStats::new();
        dc_only.push(&[5000i16; 200]);
        assert!((dc_only.dc_offset() - 5000.0).abs() < 1e-6);
        assert!(dc_only.ac_rms() < 1e-6);
        assert_eq!(dc_only.clip_count, 0);

        // 480 Hz square wave at 48 kHz on Left only (100 samples/period, 50 high / 50 low),
        // clipped at 32767 on Left, silent on Right.
        let mut mono_clip = AudioStats::new();
        let mut buf = Vec::with_capacity(48_000 * 2);
        for i in 0..48_000usize {
            let l = if (i % 100) < 50 { 32767i16 } else { -32767i16 };
            buf.push(l);
            buf.push(0);
        }
        mono_clip.push(&buf);
        assert!(mono_clip.dc_offset().abs() < 1.0);
        assert!(mono_clip.ac_rms() > 20_000.0);
        assert!((mono_clip.clip_ratio() - 0.5).abs() < 1e-3);
        assert!(mono_clip.lr_ratio() < 0.001, "right channel is dead");
        assert!(
            (mono_clip.zcr_hz(48_000) - 480.0).abs() < 2.0,
            "expected ~480 Hz ZCR, got {}",
            mono_clip.zcr_hz(48_000)
        );
    }

    #[test]
    fn probe_flags_detect_audio_and_video_anomalies() {
        let mut dc_audio = AudioStats::new();
        dc_audio.push(&[4000i16; 400]);

        let mut dead_ch = AudioStats::new();
        for i in 0..400usize {
            let s = if i % 8 < 4 { 32765i16 } else { -32765i16 };
            dead_ch.push(&[s, 0]);
        }

        let report = ProbeReport {
            shortname: "test",
            driver: "test",
            sample_rate: 48_000,
            frames: 900,
            attract_frames: 240,
            ingame_frames: 660,
            width: 320,
            height: 240,
            total_pixels: 320 * 240,
            attract_non_black: 100,
            attract_fb_hash: 1,
            ingame_non_black: 100,
            ingame_fb_hash: 2,
            phase_delta_pixels: 0,
            input_delta_pixels: 0,
            attract_audio: dc_audio,
            ingame_audio: dead_ch,
            attract_steady_ratio: 0.0,
            onset_frame: Some(500),
            total_us: 1000,
        };
        let flags = probe_flags(&report);
        for expected in
            ["high_dc", "clipping", "dead_channel", "delayed_audio", "no_input_delta", "low_video"]
        {
            assert!(flags.contains(&expected), "missing flag {expected} in {flags:?}");
        }
    }

    #[test]
    fn inputs_json_parser_reads_button_spans() {
        let json = r#"[
            {"start": 240, "end": 248, "buttons": ["coin"]},
            {"start": 300, "end": 310, "buttons": ["right", "btn1"]}
        ]"#;
        let spans = parse_inputs_json_str(json).unwrap_or_else(|_| panic!("parse failed"));
        assert_eq!(spans.len(), 2);
        assert_eq!(input_for_script(&spans, 239).buttons[0], 0);
        assert_eq!(input_for_script(&spans, 240).buttons[0], BIT_COIN);
        assert_eq!(input_for_script(&spans, 248).buttons[0], 0);
        assert_eq!(input_for_script(&spans, 305).buttons[0], BIT_RIGHT | BIT_BTN1);
    }
}
