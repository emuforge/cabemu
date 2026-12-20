//! `cabemu-dev reference play`: pictures of both emulators in play, lined up by the game's own
//! count of its frames.
//!
//! Where a game's loading or slowdown does not end at the same host frame in both, comparing by host
//! frame compares two different moments. Here inputs, changes to RAM and pictures all go by a
//! longword in work RAM that the game counts once a frame, so both run the same game.

use std::collections::BTreeMap;
use std::fs;

use cabemu_core::{Console, CoreSettings, RawInput, RotationMode};

use super::{Opts, USAGE, mame::Frame, schedule};

/// `--counter host`: the count is of host frames, for a game that drops none or has no count.
const HOST: u32 = u32::MAX;

/// What the command was asked for beyond the common options.
pub struct Play {
    /// MAME's address of the count, and of the first byte of work RAM.
    pub counter: u32,
    pub ram: u32,
    /// At a count, a longword to write: `(count, address, value)`.
    pub pokes: Vec<(i64, u32, u32)>,
    /// The most host frames to run.
    pub limit: i64,
    /// Which bits of a colour are compared.
    pub colour: u8,
}

impl Play {
    /// Takes this command's options out of `args`, leaving the common ones.
    pub fn parse(args: &[String]) -> Result<(Self, Vec<String>), String> {
        let hex = |v: &str| {
            u32::from_str_radix(v.trim_start_matches("0x"), 16).map_err(|_| format!("invalid {v}"))
        };
        let mut p = Self { counter: 0, ram: 0, pokes: Vec::new(), limit: 20_000, colour: 0xFF };
        let (mut counter, mut ram) = (None, None);
        let mut rest = Vec::new();
        let mut it = args.iter();
        while let Some(a) = it.next() {
            let mut val = || it.next().ok_or(format!("{a} needs a value"));
            match a.as_str() {
                "--counter" => {
                    let v = val()?;
                    counter = Some(if v == "host" { HOST } else { hex(v)? });
                }
                "--ram" => ram = Some(hex(val()?)?),
                "--colour-bits" => {
                    let n: u32 = val()?.parse().map_err(|_| "invalid --colour-bits")?;
                    p.colour = !(0xFFu32 >> n.min(8)) as u8;
                }
                "--limit" => p.limit = val()?.parse().map_err(|_| "invalid --limit")?,
                "--set" => {
                    let v = val()?;
                    let bad = || format!("invalid --set {v}: COUNT:ADDR=VALUE");
                    let (at, poke) = v.split_once(':').ok_or_else(bad)?;
                    let (addr, value) = poke.split_once('=').ok_or_else(bad)?;
                    p.pokes.push((at.parse().map_err(|_| bad())?, hex(addr)?, hex(value)?));
                }
                _ => rest.push(a.clone()),
            }
        }
        p.counter = counter.ok_or("reference play needs --counter ADDR")?;
        p.ram = ram.ok_or("reference play needs --ram ADDR")?;
        Ok((p, rest))
    }
}

/// Pictures by count, and the count after each host frame.
type Seen = (BTreeMap<i64, Frame>, Vec<i64>);

fn cabemu(o: &Opts, p: &Play, game: &str, counts: &[i64]) -> Result<Seen, String> {
    let settings = CoreSettings {
        crosshair: false,
        save_nvram: false,
        rotation: RotationMode::Rot0,
        ..CoreSettings::default()
    };
    let mut console = Console::load_file(&o.roms.join(format!("{game}.zip")), settings)?;
    let at = |addr: u32| addr.wrapping_sub(p.ram) as usize;
    let (mut frames, mut log, mut count) = (BTreeMap::new(), Vec::new(), 0i64);
    let mut left = counts.iter().copied().peekable();
    while left.peek().is_some() && (log.len() as i64) < p.limit {
        let input = RawInput { buttons: schedule::bits_at(&o.inputs, count), axes: [[0; 4]; 4] };
        console.step_frame_opts(&input, true, true);
        let ram = console.system_ram().ok_or("the board shows no work RAM as bytes")?;
        let word = |ram: &[u8], a: usize| ram.get(a..a + 4).and_then(|b| b.try_into().ok());
        count = if p.counter == HOST {
            log.len() as i64 + 1
        } else {
            let bytes = word(ram, at(p.counter)).ok_or("--counter is outside work RAM")?;
            i64::from(u32::from_be_bytes(bytes))
        };
        for &(_, addr, value) in p.pokes.iter().filter(|x| x.0 == count) {
            let a = at(addr);
            ram.get_mut(a..a + 4)
                .ok_or("--set is outside work RAM")?
                .copy_from_slice(&value.to_be_bytes());
        }
        log.push(count);
        if let Some(n) = left.next_if(|&n| count >= n && count < n + 100_000) {
            let (w, h, rgba) = console.video_output();
            let rgb = rgba.as_chunks::<4>().0.iter().flat_map(|px| [px[0], px[1], px[2]]).collect();
            frames.insert(n, Frame { w: w as usize, h: h as usize, rgb });
        }
    }
    Ok((frames, log))
}

/// The counts that stayed for more than one host frame, from `from` on: frames the game dropped.
fn dropped(log: &[i64], from: i64, to: i64) -> usize {
    log.windows(2).filter(|w| w[0] == w[1] && (from..to).contains(&w[1])).count()
}

/// Runs the command: `GAME COUNT...`.
pub fn run(args: &[String]) -> Result<(), String> {
    let (p, rest) = Play::parse(args)?;
    let o = super::parse(&rest)?;
    let (game, counts) = o.games.split_first().ok_or(USAGE)?;
    let mut counts = counts
        .iter()
        .map(|f| f.parse::<i64>().map_err(|_| format!("invalid count {f}")))
        .collect::<Result<Vec<_>, _>>()?;
    counts.sort_unstable();
    let (Some(&first), Some(&last)) = (counts.first(), counts.last()) else {
        return Err(USAGE.into());
    };
    let work = o.work.join(game);
    let _ = fs::remove_dir_all(&work);
    let m = o.mame.play(game, &o.roms, &work, &p, &o.inputs, &counts, &o.cache);
    let _ = fs::remove_dir_all(&work);
    let (theirs, their_log) = m?;
    let (ours, our_log) = cabemu(&o, &p, game, &counts)?;
    fs::create_dir_all(&o.out).map_err(|e| e.to_string())?;
    let mut same = 0;
    for n in &counts {
        let (Some(a), Some(b)) = (ours.get(n), theirs.get(n)) else {
            println!(
                "{game} {n}: no picture in {}",
                if ours.contains_key(n) { "MAME" } else { "cabemu" }
            );
            continue;
        };
        let path = o.out.join(format!("{game}-{n}.png"));
        super::side_by_side(a, b, &path)?;
        if (a.w, a.h) != (b.w, b.h) {
            println!("{game} {n}: {}x{} against MAME's {}x{}", a.w, a.h, b.w, b.h);
            continue;
        }
        let (a, b) = (a.rgb.as_chunks::<3>().0, b.rgb.as_chunks::<3>().0);
        let differ =
            a.iter().zip(b).filter(|(x, y)| (0..3).any(|k| (x[k] ^ y[k]) & p.colour != 0)).count();
        same += usize::from(differ == 0);
        println!("{game} {n}: {differ} of {} pixels differ  {}", a.len(), path.display());
    }
    println!(
        "{game}: {same} of {} pictures identical; game frames dropped from {first} to {last}: cabemu {}, MAME {}",
        counts.len(),
        dropped(&our_log, first, last),
        dropped(&their_log, first, last),
    );
    Ok(())
}

impl super::mame::Mame {
    /// MAME's part of `reference play`, from `cache` when it has the same run.
    #[allow(clippy::too_many_arguments)]
    fn play(
        &self,
        game: &str,
        roms: &std::path::Path,
        work: &std::path::Path,
        p: &Play,
        spans: &[schedule::Span],
        counts: &[i64],
        cache: &super::cache::Cache,
    ) -> Result<Seen, String> {
        let list = |v: Vec<String>, by: &str| v.join(by);
        let spans = spans.iter().map(|s| {
            let held = s.buttons.iter().filter(|b| !schedule::cabemu_only(b));
            let held = held.map(|b| format!("\"{}\"", schedule::mame_token(b, s.player)));
            format!(
                "  {{ s = {}, e = {}, b = {{ {} }} }},",
                s.start,
                s.end,
                list(held.collect(), ", ")
            )
        });
        let pokes = p.pokes.iter().map(|(n, a, v)| format!("{{ {n}, {a}, {v} }}"));
        let script = include_str!("play.lua")
            .replace(
                "@COUNTER@",
                &if p.counter == HOST { "nil".to_string() } else { p.counter.to_string() },
            )
            .replace("@LIMIT@", &p.limit.to_string())
            .replace("@WANTED@", &list(counts.iter().map(i64::to_string).collect(), ", "))
            .replace("@POKES@", &list(pokes.collect(), ", "))
            .replace("@SPANS@", &list(spans.collect(), "\n"));
        let files = self.scripted(game, roms, work, p.limit, "play", &script, cache)?;
        let log = String::from_utf8_lossy(files.get("count.txt").ok_or("MAME wrote no counts")?)
            .lines()
            .filter_map(|l| l.split(' ').nth(1)?.parse().ok())
            .collect();
        let frames = files.get("frames.bin").map_or(&[][..], Vec::as_slice);
        Ok((super::mame::read_frames(frames), log))
    }
}
