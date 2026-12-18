//! `cabemu-dev cps3`: views of a CPS-3 game's own program and of what it does at the
//! boundary with the board's boot program (which is ours, `cps3_bios`).
//!
//! Nothing here reads or runs Capcom's boot program; the u2 file in a zip is never opened.

use std::path::Path;

use cab_drivers::sh2_arcade::cps3_dev::{self, Kind};
use cab_drivers::{ArcadePad, FrameInput};
use cab_rom::{DirRomSource, LoadedRomSet, load_rom_set};
use cabemu_core::identify_file;

use crate::DevErr;

fn load_set(path: &str) -> Result<LoadedRomSet, DevErr> {
    let p = Path::new(path);
    let (desc, _) = identify_file(p).map_err(DevErr::Refused)?;
    if desc.driver_id != "cps3" {
        return Err(DevErr::Refused(format!("{} is not a CPS-3 set", desc.shortname)));
    }
    let bytes = std::fs::read(p).map_err(|e| DevErr::Fatal(format!("cannot read {path}: {e}")))?;
    let source = DirRomSource::new(p.parent().unwrap_or_else(|| Path::new(".")));
    load_rom_set(desc, &bytes, &source).map_err(DevErr::Refused)
}

fn parse_u32(s: &str) -> Result<u32, DevErr> {
    let r = if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u32::from_str_radix(&h.replace('_', ""), 16)
    } else {
        s.parse()
    };
    r.map_err(|_| DevErr::Fatal(format!("not a number: {s}")))
}

/// `cabemu-dev cps3 <words|...> ...`
pub fn cmd(args: &[String]) -> Result<(), DevErr> {
    match args.first().map(String::as_str) {
        Some("words") => cmd_words(&args[1..]),
        Some("disasm") => cmd_disasm(&args[1..]),
        Some("watch") => cmd_watch(&args[1..]),
        _ => Err(DevErr::Fatal("usage: cabemu-dev cps3 <words|disasm> <rom.zip> <addr> [count] | cps3 watch [--frames N] [--coin-at F] [--poke ADDR=BYTE] [--shots DIR:F1,F2] <rom.zip>".into())),
    }
}

/// Prints decrypted 32-bit words of the game's program SIMMs at CPU address `addr`.
fn cmd_words(args: &[String]) -> Result<(), DevErr> {
    let path = args.first().ok_or("cps3 words requires <rom.zip> <addr> [count]")?;
    let addr = parse_u32(args.get(1).ok_or("cps3 words requires <addr>")?)? & !3;
    let count = args.get(2).map(|s| parse_u32(s)).transpose()?.unwrap_or(64) as usize;
    let set = load_set(path)?;
    let img = cps3_dev::program_image(&set).ok_or_else(|| {
        DevErr::Refused(format!("{}: no program SIMMs in the zip", set.desc.shortname))
    })?;
    if !(0x0600_0000..0x0700_0000).contains(&addr) {
        return Err(DevErr::Fatal("addr must be in 0x06000000..0x07000000".into()));
    }
    let base = (addr - 0x0600_0000) as usize;
    for row in 0..count.div_ceil(4) {
        let a = base + row * 16;
        let mut line = format!("{:08X}:", 0x0600_0000 + a as u32);
        for k in 0..4 {
            let o = a + k * 4;
            if row * 4 + k >= count || o + 4 > img.len() {
                break;
            }
            let w = u32::from_be_bytes([img[o], img[o + 1], img[o + 2], img[o + 3]]);
            line.push_str(&format!(" {w:08X}"));
        }
        let ascii: String = img[a..(a + 16).min(img.len())]
            .iter()
            .map(|&b| if (0x20..0x7F).contains(&b) { b as char } else { '.' })
            .collect();
        println!("{line}  {ascii}");
    }
    Ok(())
}

/// Prints the game's own program as SH-2 instructions from CPU address `addr`.
fn cmd_disasm(args: &[String]) -> Result<(), DevErr> {
    let path = args.first().ok_or("cps3 disasm requires <rom.zip> <addr> [count]")?;
    let addr = parse_u32(args.get(1).ok_or("cps3 disasm requires <addr>")?)?;
    let count = args.get(2).map(|s| parse_u32(s)).transpose()?.unwrap_or(64) as usize;
    let set = load_set(path)?;
    let img = cps3_dev::program_image(&set).ok_or_else(|| {
        DevErr::Refused(format!("{}: no program SIMMs in the zip", set.desc.shortname))
    })?;
    for line in cps3_dev::disasm_lines(&img, 0x0600_0000, addr, count) {
        println!("{line}");
    }
    Ok(())
}

/// Coin, start and some play for player 1 from frame `at`, as `FrameInput`.
fn play_input(frame: usize, at: usize) -> FrameInput {
    let mut input = FrameInput::default();
    let Some(t) = frame.checked_sub(at) else { return input };
    let bits = match t {
        0..6 | 30..36 => ArcadePad::COIN,
        60..66 | 90..96 => ArcadePad::START,
        t if t >= 120 => {
            let dir = [ArcadePad::RIGHT, ArcadePad::LEFT, ArcadePad::UP, ArcadePad::DOWN];
            let btn = [ArcadePad::BTN1, ArcadePad::BTN4, ArcadePad::BTN2, ArcadePad::BTN5];
            let mut b = dir[(t / 30) % 4];
            if t % 20 < 4 {
                b |= btn[(t / 20) % 4] | ArcadePad::START;
            }
            b
        }
        _ => 0,
    };
    input.pads[0] = ArcadePad(bits);
    input
}

/// Runs the game on our boot program and prints what it did at the boundary.
fn cmd_watch(args: &[String]) -> Result<(), DevErr> {
    let mut frames = 1200usize;
    let mut coin_at = 600usize;
    let mut pokes = Vec::new();
    let mut shots_at = Vec::new();
    let mut shot_dir = None;
    let mut path = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--frames" => {
                i += 1;
                frames = parse_u32(args.get(i).ok_or("--frames requires N")?)? as usize;
            }
            "--coin-at" => {
                i += 1;
                coin_at = parse_u32(args.get(i).ok_or("--coin-at requires N")?)? as usize;
            }
            "--poke" => {
                i += 1;
                let v = args.get(i).ok_or("--poke requires ADDR=BYTE")?;
                let (a, b) = v.split_once('=').ok_or("--poke requires ADDR=BYTE")?;
                pokes.push((parse_u32(a)?, parse_u32(b)? as u8));
            }
            "--shots" => {
                i += 1;
                let v = args.get(i).ok_or("--shots requires DIR:F1,F2,...")?;
                let (dir, list) = v.split_once(':').ok_or("--shots requires DIR:F1,F2,...")?;
                shot_dir = Some(dir.to_owned());
                for f in list.split(',') {
                    shots_at.push(parse_u32(f)? as usize);
                }
            }
            p => path = Some(p.to_owned()),
        }
        i += 1;
    }
    let path = path.ok_or("cps3 watch requires <rom.zip>")?;
    let set = load_set(&path)?;
    let report = cps3_dev::watch(&set, frames, &|f| play_input(f, coin_at), &pokes, &shots_at)
        .map_err(DevErr::Refused)?;
    if let Some(dir) = &shot_dir {
        std::fs::create_dir_all(dir).map_err(|e| DevErr::Fatal(format!("{dir}: {e}")))?;
        for (f, w, h, rgba) in &report.shots {
            let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
            for px in rgba.as_chunks::<4>().0 {
                ppm.extend_from_slice(&px[..3]);
            }
            let p = format!("{dir}/frame_{f:05}.ppm");
            std::fs::write(&p, ppm).map_err(|e| DevErr::Fatal(format!("{p}: {e}")))?;
        }
    }
    println!("set={} frames={frames} coin_at={coin_at}", set.desc.shortname);
    for ((kind, pc, addr), e) in &report.events {
        let what = match kind {
            Kind::BiosRead => "bios-read",
            Kind::BiosEntry => "bios-entry",
            Kind::RamUnwritten => "ram-unwritten",
            Kind::Unmapped => "unmapped",
            Kind::ScsiRead => "scsi-read",
            Kind::ScsiWrite => "scsi-write",
        };
        if *kind == Kind::BiosEntry {
            let r = e.regs;
            println!(
                "{what} pc={pc:08X} to={addr:08X} frame={} count={} r0={:08X} r4={:08X} r5={:08X} r6={:08X} r7={:08X} pr={:08X} sp={:08X}",
                e.frame, e.count, e.value, r[0], r[1], r[2], r[3], r[4], r[5]
            );
        } else {
            println!(
                "{what} pc={pc:08X} addr={addr:08X} size={} value={:08X} frame={} count={}",
                e.size, e.value, e.frame, e.count
            );
        }
    }
    if std::env::var_os("CPS3_SCSI_LOG").is_some() {
        for (f, pc, w, a, v) in &report.scsi_log {
            let op = if *w { "W" } else { "R" };
            println!("scsi {f:5} {pc:08X} {op} {a:08X} {v:02X}");
        }
    }
    let tail: Vec<String> =
        report.frame_pc.iter().rev().take(8).rev().map(|p| format!("{p:08X}")).collect();
    println!("last frame PCs: {}", tail.join(" "));
    Ok(())
}
