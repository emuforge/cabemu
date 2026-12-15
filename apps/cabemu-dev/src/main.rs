//! Developer CLI for `cabemu`: headless stepping, screenshots/WAV export,
//! determinism and savestate reload checks (`verify`, `core`, `reload`),
//! driver registry inspection (`drivers`, `identify`), and opt-in
//! `--features firmware` boundary hooks.
#![forbid(unsafe_code)]

use std::fs;
use std::path::Path;
use std::time::Instant;

use cabemu_core::{Console, CoreSettings, EmptyRomSource, RawInput, RotationMode, identify_file};
use forge_state::{StateIo, Stateful};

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
        "run" => cmd_run(&args[1..]),
        "verify" => cmd_verify(&args[1..]),
        "core" => cmd_core(&args[1..]),
        "reload" => cmd_reload(&args[1..]),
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
         \x20 identify <rom.zip>\n\
         \x20 run [--frames N] [--headless|--no-video] [--seed N] [--rotation auto|0|90|270|180|tate] [--fast-boot] [--screenshot PATH.ppm] [--wav PATH.wav] [--state PATH] [--firmware PATH] <game>\n\
         \x20 verify [--frames N] [--seed N] [--out FILE] <game>\n\
         \x20 core [--frames N] [--seed N] [--headless] --out FILE <game>\n\
         \x20 reload [--frames N] [--seed N] <game>\n\
         \x20 firmware-id <dump-path>  (requires --features firmware)"
    );
}

struct CommonOpts {
    frames: usize,
    settings: CoreSettings,
    screenshot: Option<String>,
    wav: Option<String>,
    render_video: bool,
    render_audio: bool,
    firmware: Option<String>,
    game: String,
    state: Option<String>,
    out: Option<String>,
    seed: Option<u64>,
}

fn parse_opts(args: &[String]) -> Result<CommonOpts, DevErr> {
    let mut opts = CommonOpts {
        frames: 300,
        settings: CoreSettings { save_nvram: false, ..CoreSettings::default() },
        screenshot: None,
        wav: None,
        render_video: true,
        render_audio: true,
        firmware: None,
        game: String::new(),
        state: None,
        out: None,
        seed: None,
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
            "--screenshot" => {
                i += 1;
                opts.screenshot = Some(args.get(i).ok_or("--screenshot requires a path")?.clone());
            }
            "--wav" => {
                i += 1;
                opts.wav = Some(args.get(i).ok_or("--wav requires a path")?.clone());
            }
            "--no-video" | "--headless" => {
                opts.render_video = false;
                opts.render_audio = false;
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
    fnv1a_update(0xCBF2_9CE4_8422_2325u64, bytes)
}

fn ram_hash(console: &mut Console) -> u64 {
    console.system_ram().map_or(0, |ram| fnv1a(ram))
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

fn write_ppm(path: &str, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    let mut out = format!("P6\n{width} {height}\n255\n").into_bytes();
    out.reserve((width as usize) * (height as usize) * 3);
    for px in rgba.as_chunks::<4>().0 {
        out.extend_from_slice(&px[0..3]);
    }
    fs::write(path, out).map_err(|e| format!("failed to write {path}: {e}"))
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
            let name = d.description.replace('\\', "\\\\").replace('"', "\\\"");
            let pub_name = d.manufacturer.replace('\\', "\\\\").replace('"', "\\\"");
            let comma = if i + 1 < parents.len() { "," } else { "" };
            if pub_name.is_empty() {
                println!("  {{\"id\": \"{id}\", \"name\": \"{name}\"}}{comma}");
            } else {
                println!(
                    "  {{\"id\": \"{id}\", \"name\": \"{name}\", \"publisher\": \"{pub_name}\"}}{comma}"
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

fn cmd_identify(args: &[String]) -> Result<(), DevErr> {
    let path = args.first().ok_or("identify requires <rom.zip>")?;
    let (_desc, info) = identify_file(Path::new(path)).map_err(DevErr::Refused)?;
    println!(
        "id={} shortname={} parent={} driver={} description={}",
        info.id, info.shortname, info.parent, info.driver_id, info.description
    );
    Ok(())
}

fn cmd_run(args: &[String]) -> Result<(), DevErr> {
    let opts = parse_opts(args)?;
    let mut console = load_console(&opts)?;
    let mut wav_buf: Vec<i16> =
        if opts.wav.is_some() { Vec::with_capacity(opts.frames * 1500) } else { Vec::new() };
    let mut audio_peak: i32 = 0;
    let mut audio_sq_sum: f64 = 0.0;
    let mut audio_count: u64 = 0;
    let mut audio_stream_hash: u64 = 0xCBF2_9CE4_8422_2325;

    let t0 = Instant::now();
    for f in 0..opts.frames {
        let input = input_for_frame(f, opts.seed);
        console.step_frame_opts(&input, opts.render_video, opts.render_audio);
        if opts.render_audio {
            let samples = console.audio_samples();
            if opts.wav.is_some() {
                wav_buf.extend_from_slice(samples);
            }
            for &s in samples {
                let v = i32::from(s);
                audio_peak = audio_peak.max(v.abs());
                audio_sq_sum += f64::from(v) * f64::from(v);
                audio_stream_hash = fnv1a_update(audio_stream_hash, &s.to_le_bytes());
            }
            audio_count += samples.len() as u64;
        }
    }
    let total_us = t0.elapsed().as_micros();
    let per_frame_us = total_us as f64 / opts.frames.max(1) as f64;
    let sample_rate = console.audio_sample_rate();
    let shortname = console.rom_set().shortname;
    let (w, h, fb_hash, non_black, shot_copy) = {
        let (w, h, fb) = console.video_output();
        let non_black =
            fb.as_chunks::<4>().0.iter().filter(|p| p[0] > 4 || p[1] > 4 || p[2] > 4).count();
        let fb_hash = fnv1a(fb);
        let copy = if opts.screenshot.is_some() { Some(fb.to_vec()) } else { None };
        (w, h, fb_hash, non_black, copy)
    };
    let ram = ram_hash(&mut console);
    let audio_rms = if audio_count > 0 { (audio_sq_sum / audio_count as f64).sqrt() } else { 0.0 };

    if let (Some(shot), Some(fb)) = (&opts.screenshot, shot_copy.as_deref()) {
        write_ppm(shot, w, h, fb)?;
    }
    if let Some(wav_path) = &opts.wav {
        write_wav(wav_path, &wav_buf, sample_rate)?;
    }

    println!(
        "set={} frames={} size={}x{} non_black={}/{} fb={:016x} ram={:016x} snd={:016x} peak={} rms={:.1} us={}",
        shortname,
        opts.frames,
        w,
        h,
        non_black,
        (w as usize) * (h as usize),
        fb_hash,
        ram,
        audio_stream_hash,
        audio_peak,
        audio_rms,
        total_us
    );
    println!(
        "{{\"us\":{per_frame_us:.2},\"ram\":\"{ram:016x}\",\"fb\":\"{fb_hash:016x}\",\"snd\":\"{audio_stream_hash:016x}\",\"peak\":{audio_peak},\"rms\":{audio_rms:.1}}}"
    );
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

    let mut b = load_console(&opts)?;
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
