//! `cabemu-dev reference`: each game against MAME 0.289, the reference, from power on: its
//! RAM frame by frame, its pictures and its sound, in one pass.

mod cab;
mod cache;
mod mame;
mod pictures;
mod play;
mod schedule;
mod smoke;
mod sound;
mod sync;
mod vector;
mod whole;

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};

use serde_json::{Value, json};

use mame::Mame;
use sync::Rows;

/// MAME runs this long untouched first, so it starts with the NVRAM a first boot writes.
const WARM: i64 = 1200;
/// MAME's picture is kept every this many frames.
const EVERY: i64 = 30;

struct Opts {
    roms: PathBuf,
    /// Where cabemu's archives are, when they are not in `roms`.
    cab_roms: Option<PathBuf>,
    out: PathBuf,
    work: PathBuf,
    mame: Mame,
    jobs: usize,
    attract: i64,
    play: i64,
    games: Vec<String>,
    cache: cache::Cache,
    /// `--inputs-json`: the buttons `shot`, `trace` and `watch` feed both emulators.
    inputs: Vec<schedule::Span>,
    /// Keep the sounds compared as WAV files.
    wavs: bool,
}

impl Opts {
    /// The archive that cabemu opens for `g`.
    fn zip(&self, g: &str) -> PathBuf {
        self.cab_roms.as_ref().unwrap_or(&self.roms).join(format!("{g}.zip"))
    }
}

const USAGE: &str = "usage:
  cabemu-dev reference sweep --rom-dir DIR --out DIR [--work-dir DIR] [--jobs N]
      [--mame-docker IMAGE | --mame PATH] [--attract N] [--play N] [--games-file FILE] [GAME...]
      each game against MAME 0.289 from power on: RAM frame by frame, pictures and sound;
      a folder for each game, reference.json, reference.tsv and families.tsv in DIR
  cabemu-dev reference smoke --rom-dir DIR --out DIR [--jobs N] [--games-file FILE] [GAME...]
      fast standalone cabemu input smoke test (no MAME): boots past POST, checks coin+start,
      4 directions, btn1 tap vs hold vs double-tap, btn2/btn3, non-blank video and audio;
      writes smoke.json and smoke.tsv in DIR (scans all *.zip in --rom-dir when no GAME given)
  cabemu-dev reference ports --out DIR --tags IN0,IN1,...
      each game's input ports with nothing pressed, as MAME has them (its DIP switch
      defaults), from the games' reports in DIR: a tab-separated line a game, hex, - if absent
  cabemu-dev reference report --out DIR
      reference.tsv and families.tsv again from the games' reports in DIR, the families
      worst first by what a player sees (blank, hangs, garbled pictures, sound), then RAM
  cabemu-dev reference watch --rom-dir DIR --out DIR [--mame-docker IMAGE | --mame PATH]
      [--attract N] [--from F] [--to F] [--offset N] [--inputs-json PATH] GAME ADDR...
      both emulators from power on with nothing pressed (or the script's buttons): MAME's
      and cabemu's value of each RAM address (hex, MAME's addresses) every frame that one
      of them changes, for --attract frames; cabemu's frame is MAME's plus --offset; with no
      ADDR, the number of RAM bytes that differ each frame, and the first of them
  cabemu-dev reference shot --rom-dir DIR --out DIR [--mame-docker IMAGE | --mame PATH]
      [--inputs-json PATH] GAME FRAME...
      both emulators' pictures at each FRAME with nothing pressed (or the script's
      buttons), lossless at their own size: DIR/GAME-FRAME.png, cabemu left and MAME right
  sweep --wavs keeps the two sounds it compares as DIR/GAME/cabemu.wav and mame.wav
  --cab-roms DIR: cabemu opens DIR/GAME.zip, and only MAME looks in --rom-dir: for a clone that
      only its parent's merged archive holds, DIR/GAME.zip can be a link to that archive
  cabemu-dev reference play --rom-dir DIR --out DIR [--mame-docker IMAGE | --mame PATH]
      --counter ADDR|host --ram ADDR [--set COUNT:ADDR=VALUE]... [--limit N] [--colour-bits N] [--inputs-json PATH]
      GAME COUNT...
      as shot, from a first power-on, but the script's spans, the pictures and each longword
      to --set (a random seed, so that both play the same game) go by the game's own count of
      its frames, the longword at --counter; --ram is where cabemu's work RAM starts (hex, MAME's
      addresses); also the frames the game dropped in each
  --mame-slice N: MAME's processors take turns at least every N microseconds (slower); without
      it one of them may wait milliseconds for another's answer
  --inputs-json PATH: the spans of `cabemu-dev run --inputs-json` (start, end, player,
  buttons), fed to both emulators from the compared run's frame 0; MAME gets each button
  as its input token (P2_BUTTON1, COIN2 and so on); axes, pointer, l2 and r2 are refused
  cabemu-dev reference trace --rom-dir DIR --out DIR [--mame-docker IMAGE | --mame PATH]
      [--cpu TAG] [--inputs-json PATH] GAME FROM TO
      both emulators from power on with nothing pressed (or, from the NVRAM that a first boot
      leaves, with the script's buttons), one CPU (MAME's tag, maincpu by
      default) traced instruction by instruction in frames FROM..=TO (a board that runs it
      through cab_drivers::trace):
      the first instruction where the address, the registers or the cycles taken differ,
      with those before it; both traces are kept in DIR
  cabemu-dev reference cache [--mame-cache DIR] [--prune DAYS]
      the MAME cache's size; with --prune, its entries not used in DAYS days removed
  sweep, watch, shot and trace keep MAME's runs in a cache (--mame-cache DIR, else
  CABEMU_MAME_CACHE, else ~/emuforge/work/cabemu/mame-cache; --mame-cache off for none),
  keyed by the MAME image, the ROM files MAME may load for the game, and its arguments and
  scripts; --refresh-mame-cache runs MAME again and replaces what is kept";

/// Runs `cabemu-dev reference ...`.
pub fn cmd(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("sweep") => sweep(parse(&args[1..])?, args[1..].to_vec()),
        Some("smoke") => smoke_sweep(parse(&args[1..])?, args[1..].to_vec()),
        Some("smoke-game") => {
            let o = parse(&args[1..])?;
            let g = o.games.first().ok_or(USAGE)?.clone();
            let r = smoke_game(&o, &g);
            fs::create_dir_all(o.out.join(&g)).map_err(|e| e.to_string())?;
            fs::write(
                o.out.join(&g).join("smoke.json"),
                serde_json::to_string_pretty(&r).unwrap_or_default(),
            )
            .map_err(|e| e.to_string())
        }
        Some("game") => {
            // One game, run by `sweep` in a child process so that a hang can be stopped.
            let o = parse(&args[1..])?;
            let g = o.games.first().ok_or(USAGE)?.clone();
            let r = game(&o, &g);
            fs::write(
                o.out.join(&g).join("report.json"),
                serde_json::to_string_pretty(&r).unwrap_or_default(),
            )
            .map_err(|e| e.to_string())
        }
        Some("ports") => {
            let get = |flag: &str| args.iter().skip_while(|a| *a != flag).nth(1).cloned();
            let out = get("--out").ok_or(USAGE)?;
            let tags = get("--tags").ok_or(USAGE)?;
            ports(Path::new(&out), &tags.split(',').map(String::from).collect::<Vec<_>>())
        }
        Some("watch") => {
            let mut rest = Vec::new();
            let (mut from, mut to, mut offset) = (0i64, i64::MAX, 0i64);
            let mut it = args[1..].iter();
            while let Some(a) = it.next() {
                let mut num = |name: &str| -> Result<i64, String> {
                    it.next().and_then(|v| v.parse().ok()).ok_or(format!("invalid {name}"))
                };
                match a.as_str() {
                    "--from" => from = num("--from")?,
                    "--to" => to = num("--to")?,
                    "--offset" => offset = num("--offset")?,
                    _ => rest.push(a.clone()),
                }
            }
            let o = parse(&rest)?;
            let (g, addrs) = o.games.split_first().ok_or(USAGE)?;
            let addrs = addrs
                .iter()
                .map(|a| {
                    u32::from_str_radix(a.trim_start_matches("0x"), 16)
                        .map_err(|_| format!("invalid address {a}"))
                })
                .collect::<Result<Vec<_>, _>>()?;
            watch(&o, g, &addrs, from, to, offset)
        }
        Some("shot") => {
            let o = parse(&args[1..])?;
            let (g, frames) = o.games.split_first().ok_or(USAGE)?;
            let frames = frames
                .iter()
                .map(|f| f.parse::<i64>().map_err(|_| format!("invalid frame {f}")))
                .collect::<Result<Vec<_>, _>>()?;
            shot(&o, g, &frames)
        }
        Some("play") => play::run(&args[1..]),
        Some("trace") => {
            let mut rest = Vec::new();
            let mut cpu = cab_drivers::trace::MAIN.to_string();
            let mut it = args[1..].iter();
            while let Some(a) = it.next() {
                if a == "--cpu" {
                    cpu = it.next().ok_or("--cpu requires a MAME CPU tag")?.clone();
                } else {
                    rest.push(a.clone());
                }
            }
            let o = parse(&rest)?;
            let (g, range) = o.games.split_first().ok_or(USAGE)?;
            let n = |i: usize| range.get(i).and_then(|v| v.parse::<i64>().ok()).ok_or(USAGE);
            trace(&o, g, &cpu, n(0)?, n(1)?)
        }
        Some("cache") => {
            let get = |flag: &str| args.iter().skip_while(|a| *a != flag).nth(1).cloned();
            let prune = get("--prune")
                .map(|d| d.parse::<u64>().map_err(|_| "invalid --prune"))
                .transpose()?;
            cache::info(get("--mame-cache"), prune)
        }
        Some("report") => {
            let out = args.iter().skip_while(|a| *a != "--out").nth(1).ok_or(USAGE)?;
            let out = Path::new(out);
            let mut results = reports(out)?;
            results.sort_by(|a, b| {
                (a["driver"].as_str(), a["game"].as_str())
                    .cmp(&(b["driver"].as_str(), b["game"].as_str()))
            });
            write_tsv(&out.join("reference.tsv"), &results)?;
            report(out)
        }
        _ => Err(USAGE.into()),
    }
}

fn parse(args: &[String]) -> Result<Opts, String> {
    let mut roms = None;
    let mut cab_roms = None;
    let mut out = None;
    let mut work = None;
    let mut mame = None;
    let mut jobs = 8;
    let mut attract = 1800;
    let mut play = 1800;
    let mut games = Vec::new();
    let (mut cache_dir, mut refresh, mut wavs) = (None, false, false);
    let mut inputs = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| format!("{a} needs a value"));
        match a.as_str() {
            "--rom-dir" => roms = Some(PathBuf::from(val()?)),
            "--cab-roms" => cab_roms = Some(PathBuf::from(val()?)),
            "--out" => out = Some(PathBuf::from(val()?)),
            "--work-dir" => work = Some(PathBuf::from(val()?)),
            "--mame-docker" => mame = Some(Mame::Docker(val()?)),
            "--mame" => mame = Some(Mame::Local(PathBuf::from(val()?))),
            "--jobs" => jobs = val()?.parse().map_err(|_| "invalid --jobs")?,
            "--attract" => attract = val()?.parse().map_err(|_| "invalid --attract")?,
            "--play" => play = val()?.parse().map_err(|_| "invalid --play")?,
            "--mame-cache" => cache_dir = Some(val()?),
            "--refresh-mame-cache" => refresh = true,
            "--wavs" => wavs = true,
            "--mame-slice" => {
                mame::set_slice(val()?.parse().map_err(|_| "invalid --mame-slice")?);
            }
            "--inputs-json" => inputs = schedule::read(&val()?)?,
            "--games-file" => {
                let text = fs::read_to_string(val()?).map_err(|e| e.to_string())?;
                games.extend(
                    text.lines()
                        .map(str::trim)
                        .filter(|l| !l.is_empty() && !l.starts_with('#'))
                        .map(String::from),
                );
            }
            g if !g.starts_with("--") => games.push(g.to_string()),
            other => return Err(format!("unknown option {other}\n{USAGE}")),
        }
    }
    let out = out.ok_or(USAGE)?;
    let work = work
        .or_else(|| std::env::var_os("CABEMU_WORK").map(PathBuf::from))
        .unwrap_or_else(|| out.join("work"));
    let mame = mame
        .or_else(|| std::env::var("CABEMU_MAME_DOCKER").ok().map(Mame::Docker))
        .unwrap_or(Mame::Local(PathBuf::from("/usr/games/mame")));
    let cache = cache::Cache::new(cache_dir, refresh);
    Ok(Opts {
        roms: roms.ok_or(USAGE)?,
        cab_roms,
        out,
        work,
        mame,
        jobs: jobs.max(1),
        attract,
        play,
        games,
        cache,
        inputs,
        wavs,
    })
}

/// Longest a game may take before it is stopped and reported as `TIMEOUT`.
const LIMIT: std::time::Duration = std::time::Duration::from_secs(180);
/// Longest MAME's part may take; LIMIT counts from its end (`mame.done` in the game's folder).
const MAME_LIMIT: std::time::Duration = std::time::Duration::from_secs(900);

/// Runs one game in a child process (`reference game`), stopping it after LIMIT.
fn game_in_child(o: &Opts, options: &[String], g: &str) -> Value {
    let mut args: Vec<String> = vec!["reference".into(), "game".into()];
    let mut it = options.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--games-file" | "--jobs" => {
                it.next();
            }
            "--refresh-mame-cache" | "--wavs" => args.push(a.clone()),
            x if !x.starts_with("--") => {}
            _ => {
                args.push(a.clone());
                if let Some(v) = it.next() {
                    args.push(v.clone());
                }
            }
        }
    }
    args.push(g.to_string());
    let report = o.out.join(g).join("report.json");
    let _ = fs::remove_file(&report);
    let done = o.out.join(g).join("mame.done");
    let _ = fs::remove_file(&done);
    let started = std::time::Instant::now();
    let mut cab_started = None;
    let child =
        std::env::current_exe().and_then(|exe| std::process::Command::new(exe).args(&args).spawn());
    let mut child = match child {
        Ok(c) => c,
        Err(e) => return json!({"game": g, "error": e.to_string()}),
    };
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None)
                if cab_started.is_some_and(|t: std::time::Instant| t.elapsed() > LIMIT)
                    || started.elapsed() > MAME_LIMIT + LIMIT =>
            {
                let _ = child.kill();
                let _ = child.wait();
                let _ = fs::remove_dir_all(o.work.join(g));
                let r = json!({"game": g, "driver": driver_of(&o.zip(g)),
                    "sync": {"verdict": "TIMEOUT"}, "pictures": {"verdict": "TIMEOUT"},
                    "error": format!("stopped after {} s", LIMIT.as_secs())});
                let _ = fs::create_dir_all(o.out.join(g));
                let _ = fs::write(&report, serde_json::to_string_pretty(&r).unwrap_or_default());
                return r;
            }
            Ok(None) => {
                if cab_started.is_none() && done.exists() {
                    cab_started = Some(std::time::Instant::now());
                }
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
            Err(e) => return json!({"game": g, "error": e.to_string()}),
        }
    }
    let _ = fs::remove_file(&done);
    fs::read_to_string(&report)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| json!({"game": g, "error": "the game's run ended without a report"}))
}

/// Where MAME's run of the game in `zip` starts being compared, for a board `start.tsv` lists.
fn start_of(zip: &Path) -> Option<mame::Start> {
    let driver = driver_of(zip);
    include_str!("start.tsv").lines().filter(|l| !l.starts_with('#')).find_map(|l| {
        let mut f = l.split('\t');
        if f.next()? != driver {
            return None;
        }
        let pc_below = u32::from_str_radix(f.next()?, 16).ok()?;
        let max_frames = f.next()?.parse().ok()?;
        Some(mame::Start { pc_below, max_frames })
    })
}

/// For how many frames MAME's untouched first boot runs, so that the compared run starts with the
/// NVRAM it wrote: [`WARM`], or longer for a board that `warm.tsv` lists.
fn warm_of(zip: &Path) -> i64 {
    let driver = driver_of(zip);
    include_str!("warm.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .find_map(|l| {
            let mut f = l.split('\t');
            (f.next()? == driver).then(|| f.next()?.parse().ok())?
        })
        .unwrap_or(WARM)
}

fn driver_of(zip: &Path) -> String {
    let settings = cabemu_core::CoreSettings {
        save_nvram: false,
        crosshair: false,
        ..cabemu_core::CoreSettings::default()
    };
    cabemu_core::Console::load_file(zip, settings)
        .map_or_else(|_| "unknown".into(), |c| c.rom_set().driver_id.to_string())
}

fn sweep(o: Opts, options: Vec<String>) -> Result<(), String> {
    let version = o.mame.version()?;
    if version != mame::VERSION {
        return Err(format!("MAME {version}: the reference is {}", mame::VERSION));
    }
    fs::create_dir_all(&o.out).map_err(|e| e.to_string())?;
    let games: Vec<String> = o.games.iter().filter(|g| o.zip(g).exists()).cloned().collect();
    println!("reference: {} games, MAME {version}, {} at a time", games.len(), o.jobs);
    let queue = Arc::new(Mutex::new(games.iter().cloned().collect::<VecDeque<_>>()));
    let (tx, rx) = mpsc::channel();
    let o = Arc::new(o);
    let mut workers = Vec::new();
    for _ in 0..o.jobs.min(games.len().max(1)) {
        let (queue, tx, o, options) =
            (Arc::clone(&queue), tx.clone(), Arc::clone(&o), options.clone());
        workers.push(std::thread::spawn(move || {
            while let Some(g) = next(&queue) {
                let r = game_in_child(&o, &options, &g);
                if tx.send(r).is_err() {
                    break;
                }
            }
        }));
    }
    drop(tx);
    let mut results = Vec::new();
    for (n, r) in rx.iter().enumerate() {
        println!(
            "[{}/{}] {:<10} {:<16} ram {:<16} pictures {:<10} mame {:<5} sound {}",
            n + 1,
            games.len(),
            r["game"].as_str().unwrap_or(""),
            r["driver"].as_str().unwrap_or(""),
            r["sync"]["verdict"].as_str().unwrap_or("-"),
            r["pictures"]["verdict"].as_str().unwrap_or("-"),
            r["mame_cache"].as_str().unwrap_or("-"),
            heard(&r["sound"])
        );
        results.push(r);
    }
    for w in workers {
        let _ = w.join();
    }
    let count = |what: &str| results.iter().filter(|r| r["mame_cache"] == what).count();
    println!(
        "MAME cache: {} hits, {} misses, {} refreshed, {} not cached",
        count("hit"),
        count("miss"),
        count("refresh"),
        results.len() - count("hit") - count("miss") - count("refresh")
    );
    results.sort_by(|a, b| {
        (a["driver"].as_str(), a["game"].as_str()).cmp(&(b["driver"].as_str(), b["game"].as_str()))
    });
    fs::write(
        o.out.join("reference.json"),
        serde_json::to_string_pretty(&json!({"games": results})).unwrap_or_default(),
    )
    .map_err(|e| e.to_string())?;
    write_tsv(&o.out.join("reference.tsv"), &results)?;
    report(&o.out)
}

/// Longest one standalone input smoke run may take before being reported as `TIMEOUT`.
const SMOKE_LIMIT: std::time::Duration = std::time::Duration::from_secs(60);

fn smoke_game(o: &Opts, g: &str) -> Value {
    let zip = o.zip(g);
    match smoke::run(&zip) {
        Ok(mut v) => {
            v["game"] = json!(g);
            v
        }
        Err(e) => json!({
            "game": g,
            "driver": driver_of(&zip),
            "verdict": "ERROR",
            "summary": "ERROR",
            "error": e,
        }),
    }
}

fn smoke_in_child(o: &Opts, options: &[String], g: &str) -> Value {
    let mut args: Vec<String> = vec!["reference".into(), "smoke-game".into()];
    let mut it = options.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--games-file" | "--jobs" => {
                it.next();
            }
            "--refresh-mame-cache" | "--wavs" => {}
            x if !x.starts_with("--") => {}
            _ => {
                args.push(a.clone());
                if let Some(v) = it.next() {
                    args.push(v.clone());
                }
            }
        }
    }
    args.push(g.to_string());
    let report_path = o.out.join(g).join("smoke.json");
    let _ = fs::remove_file(&report_path);
    let started = std::time::Instant::now();
    let child =
        std::env::current_exe().and_then(|exe| std::process::Command::new(exe).args(&args).spawn());
    let mut child = match child {
        Ok(c) => c,
        Err(e) => {
            return json!({"game": g, "verdict": "ERROR", "summary": "ERROR", "error": e.to_string()});
        }
    };
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() > SMOKE_LIMIT => {
                let _ = child.kill();
                let _ = child.wait();
                let r = json!({
                    "game": g,
                    "driver": driver_of(&o.zip(g)),
                    "verdict": "TIMEOUT",
                    "summary": "TIMEOUT",
                    "error": format!("stopped after {} s", SMOKE_LIMIT.as_secs()),
                });
                let _ = fs::create_dir_all(o.out.join(g));
                let _ =
                    fs::write(&report_path, serde_json::to_string_pretty(&r).unwrap_or_default());
                return r;
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(50)),
            Err(e) => {
                return json!({"game": g, "verdict": "ERROR", "summary": "ERROR", "error": e.to_string()});
            }
        }
    }
    fs::read_to_string(&report_path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| {
            json!({"game": g, "verdict": "ERROR", "summary": "ERROR", "error": "smoke run ended without a report"})
        })
}

fn discover_smoke_games(o: &Opts) -> Result<Vec<String>, String> {
    if !o.games.is_empty() {
        return Ok(o.games.iter().filter(|g| o.zip(g).exists()).cloned().collect());
    }
    let mut found = Vec::new();
    for entry in fs::read_dir(&o.roms).map_err(|e| e.to_string())?.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("zip"))
            && cabemu_core::identify_file(&path).is_ok()
            && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
        {
            found.push(stem.to_string());
        }
    }
    found.sort();
    Ok(found)
}

fn smoke_sweep(o: Opts, options: Vec<String>) -> Result<(), String> {
    fs::create_dir_all(&o.out).map_err(|e| e.to_string())?;
    let games = discover_smoke_games(&o)?;
    println!("smoke: {} games, {} at a time", games.len(), o.jobs);
    let queue = Arc::new(Mutex::new(games.iter().cloned().collect::<VecDeque<_>>()));
    let (tx, rx) = mpsc::channel();
    let o = Arc::new(o);
    let mut workers = Vec::new();
    for _ in 0..o.jobs.min(games.len().max(1)) {
        let (queue, tx, o, options) =
            (Arc::clone(&queue), tx.clone(), Arc::clone(&o), options.clone());
        workers.push(std::thread::spawn(move || {
            while let Some(g) = next(&queue) {
                let r = smoke_in_child(&o, &options, &g);
                if tx.send(r).is_err() {
                    break;
                }
            }
        }));
    }
    drop(tx);
    let mut results = Vec::new();
    for (n, r) in rx.iter().enumerate() {
        println!(
            "[{}/{}] {:<10} {:<18} {:<8} {}",
            n + 1,
            games.len(),
            r["game"].as_str().unwrap_or(""),
            r["driver"].as_str().unwrap_or(""),
            r["verdict"].as_str().unwrap_or("-"),
            r["summary"].as_str().unwrap_or("-"),
        );
        results.push(r);
    }
    for w in workers {
        let _ = w.join();
    }
    results.sort_by(|a, b| {
        (a["driver"].as_str(), a["game"].as_str()).cmp(&(b["driver"].as_str(), b["game"].as_str()))
    });
    fs::write(
        o.out.join("smoke.json"),
        serde_json::to_string_pretty(&json!({"games": results})).unwrap_or_default(),
    )
    .map_err(|e| e.to_string())?;
    write_smoke_tsv(&o.out.join("smoke.tsv"), &results)?;
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut silent = 0usize;
    for r in &results {
        *counts.entry(r["verdict"].as_str().unwrap_or("ERROR").to_string()).or_default() += 1;
        if r["audio_peak"].as_u64() == Some(0) {
            silent += 1;
        }
    }
    let breakdown = counts.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", ");
    println!("smoke summary ({} games): {breakdown}, silent {silent}", results.len());
    Ok(())
}

fn write_smoke_tsv(path: &Path, results: &[Value]) -> Result<(), String> {
    let mut t = String::from(
        "game\tdriver\tverdict\tsummary\tnon_black\taudio_peak\tsavestate_ok\tcoin_start\tdirs\tbtn1\tbtn1_hold_differs\tbtn1_dtap_differs\tbtn2\tbtn3\terror\n",
    );
    for r in results {
        let dirs = r["dirs"]
            .as_array()
            .map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(","))
            .unwrap_or_default();
        let cell = |v: &Value| match v {
            Value::Null => String::new(),
            Value::String(s) => s.replace(['\t', '\n'], " "),
            other => other.to_string(),
        };
        t.push_str(
            &[
                cell(&r["game"]),
                cell(&r["driver"]),
                cell(&r["verdict"]),
                cell(&r["summary"]),
                cell(&r["non_black"]),
                cell(&r["audio_peak"]),
                cell(&r["savestate_ok"]),
                cell(&r["coin_start_reacted"]),
                dirs,
                cell(&r["btn1_reacted"]),
                cell(&r["btn1_hold_differs"]),
                cell(&r["btn1_double_tap_differs"]),
                cell(&r["btn2_reacted"]),
                cell(&r["btn3_reacted"]),
                cell(&r["error"]),
            ]
            .join("\t"),
        );
        t.push('\n');
    }
    fs::write(path, t).map_err(|e| e.to_string())
}

fn next(queue: &Mutex<VecDeque<String>>) -> Option<String> {
    queue.lock().ok()?.pop_front()
}

/// Prints MAME's and cabemu's value of each of `addrs` from frame `from` to `to`, on the frames
/// where one of them changes.
fn watch(o: &Opts, g: &str, addrs: &[u32], from: i64, to: i64, offset: i64) -> Result<(), String> {
    let zip = o.zip(g);
    let work = o.work.join(g);
    let _ = fs::remove_dir_all(&work);
    let start = start_of(&zip);
    // A sweep's run of the game, when the cache has it, is the same as this one to the first input.
    let total = o.attract + o.play;
    let swept = o.mame.cached(
        g,
        &o.roms,
        &work,
        warm_of(&zip),
        total,
        &schedule::build(total, o.attract),
        &checkpoints(total),
        start,
        &o.cache,
    );
    let m = match swept.filter(|_| o.inputs.is_empty()) {
        Some(Ok(mut m)) => {
            m.ram.truncate(m.per * o.attract as usize);
            m.sp.truncate(o.attract as usize);
            m
        }
        _ => {
            let m = o.mame.run(
                g,
                &o.roms,
                &work,
                warm_of(&zip),
                o.attract,
                &o.inputs,
                &[],
                start,
                &o.cache,
            );
            let _ = fs::remove_dir_all(&work);
            m?
        }
    };
    let spans = schedule::shift(&o.inputs, offset);
    let q = cab::run(&zip, o.attract + offset.max(0), &spans, &BTreeSet::new())?;
    let stack = m.stack();
    let mrows = Rows { data: m.ram, width: m.per };
    let crows = Rows { data: q.ram, width: q.size };
    let map = sync::map_columns(&crows, &mrows, &m.ranges)
        .ok_or("cabemu's RAM was not found in MAME's")?;
    if addrs.is_empty() {
        let mut mask = sync::mask(g);
        mask.extend(stack);
        let mut last = String::new();
        for f in from.max(0)..to.min(mrows.len() as i64) {
            let c = f + offset;
            if c < 0 || c as usize >= crows.len() {
                continue;
            }
            let (mr, cr) = (mrows.row(f as usize), crows.row(c as usize));
            let diff: Vec<String> = (0..map.cab.len())
                .filter(|&k| mr[map.mame[k]] != cr[map.cab[k]])
                .map(|k| {
                    (sync::address_of(&m.ranges, map.mame[k]), mr[map.mame[k]], cr[map.cab[k]])
                })
                .filter(|(a, ..)| !mask.contains(a))
                .map(|(a, x, y)| format!("{a:06x}:{x:02x}/{y:02x}"))
                .collect();
            let line = format!(
                "{}\t{}",
                diff.len(),
                diff.iter().take(8).cloned().collect::<Vec<_>>().join(" ")
            );
            if line != last {
                println!("{f}\t{line}");
                last = line;
            }
        }
        return Ok(());
    }
    let cols: Vec<(u32, Option<usize>, Option<usize>)> = addrs
        .iter()
        .map(|&a| {
            let pos = (0..m.per).find(|&p| sync::address_of(&m.ranges, p) == a);
            let cab = pos.and_then(|p| map.mame.iter().position(|&x| x == p)).map(|k| map.cab[k]);
            (a, pos, cab)
        })
        .collect();
    println!(
        "frame\t{}",
        cols.iter().map(|(a, ..)| format!("{a:06x} mame/cab")).collect::<Vec<_>>().join("\t")
    );
    let value = |rows: &Rows, f: i64, col: Option<usize>| -> String {
        match col {
            Some(c) if f >= 0 && (f as usize) < rows.len() => {
                format!("{:02x}", rows.row(f as usize)[c])
            }
            _ => "--".into(),
        }
    };
    let mut last = String::new();
    for f in from.max(0)..to.min(mrows.len() as i64) {
        let line = cols
            .iter()
            .map(|(_, p, c)| format!("{}/{}", value(&mrows, f, *p), value(&crows, f + offset, *c)))
            .collect::<Vec<_>>()
            .join("\t");
        if line != last {
            println!("{f}\t{line}");
            last = line;
        }
    }
    Ok(())
}

/// Writes two pictures beside each other at their own size.
fn side_by_side(c: &mame::Frame, mf: &mame::Frame, path: &Path) -> Result<(), String> {
    let (w, h) = (c.w + 8 + mf.w, c.h.max(mf.h));
    let mut rgb = vec![255u8; w * h * 3];
    for (x0, p) in [(0, c), (c.w + 8, mf)] {
        for y in 0..p.h {
            let row = &p.rgb[y * p.w * 3..(y + 1) * p.w * 3];
            rgb[(y * w + x0) * 3..(y * w + x0 + p.w) * 3].copy_from_slice(row);
        }
    }
    let file = fs::File::create(path).map_err(|e| e.to_string())?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w as u32, h as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.write_header().and_then(|mut wr| wr.write_image_data(&rgb)).map_err(|e| e.to_string())
}

/// Writes both pictures at each of `frames` side by side as `GAME-FRAME.png` in `o.out`.
fn shot(o: &Opts, g: &str, frames: &[i64]) -> Result<(), String> {
    let zip = o.zip(g);
    let work = o.work.join(g);
    let total = frames.iter().max().copied().unwrap_or(0) + 2;
    let _ = fs::remove_dir_all(&work);
    // MAME's picture at a frame's end is the frame before's, but for a vector screen.
    let late = i64::from(vector::screen(&zip, 0).is_none());
    let after: Vec<i64> = frames.iter().map(|f| f + late).collect();
    let m = o.mame.run(
        g,
        &o.roms,
        &work,
        warm_of(&zip),
        total,
        &o.inputs,
        &after,
        start_of(&zip),
        &o.cache,
    );
    let _ = fs::remove_dir_all(&work);
    let m = m?;
    let q = cab::run(&zip, total, &o.inputs, &frames.iter().copied().collect())?;
    fs::create_dir_all(&o.out).map_err(|e| e.to_string())?;
    for f in frames {
        let (Some(c), Some(mf)) = (q.frames.get(f), m.frames.get(f)) else {
            println!("{g} {f}: no picture");
            continue;
        };
        let path = o.out.join(format!("{g}-{f}.png"));
        side_by_side(c, mf, &path)?;
        println!("{}", path.display());
    }
    Ok(())
}

/// The frames whose picture MAME keeps in a run of `total` frames.
fn checkpoints(total: i64) -> Vec<i64> {
    (EVERY - 1..total).step_by(EVERY as usize).collect()
}

fn game(o: &Opts, g: &str) -> Value {
    let out = o.out.join(g);
    let work = o.work.join(g);
    let _ = fs::remove_dir_all(&out);
    let _ = fs::create_dir_all(&out);
    let _ = fs::remove_dir_all(&work);
    let mut r = json!({"game": g});
    if let Err(e) = game_into(o, g, &out, &work, &mut r) {
        r["error"] = json!(e);
    }
    r["mame_cache"] = json!(o.cache.outcome());
    let _ = fs::remove_dir_all(&work);
    r
}

fn game_into(o: &Opts, g: &str, out: &Path, work: &Path, r: &mut Value) -> Result<(), String> {
    let zip = o.zip(g);
    match smoke::run(&zip) {
        Ok(sm) => {
            if let Some(d) = sm["driver"].as_str() {
                r["driver"] = json!(d);
            }
            r["input_smoke"] = sm;
        }
        Err(e) => {
            r["input_smoke"] = json!({"verdict": "ERROR", "error": e});
        }
    }
    let total = o.attract + o.play;
    let spans =
        if o.inputs.is_empty() { schedule::build(total, o.attract) } else { o.inputs.clone() };
    let cps = checkpoints(total);
    let m =
        o.mame.run(g, &o.roms, work, warm_of(&zip), total, &spans, &cps, start_of(&zip), &o.cache);
    // The time limit for cabemu starts here.
    let _ = fs::write(out.join("mame.done"), "");
    let m = match m {
        Ok(m) => m,
        Err(e) => {
            r["sync"] = json!({"verdict": "MAME_FAILED", "error": e});
            r["pictures"] = json!({"verdict": "MAME_FAILED"});
            if r["driver"].is_null()
                && let Ok(q) = cab::run(&zip, 1, &[], &BTreeSet::new())
            {
                r["driver"] = json!(q.driver);
            }
            return Ok(());
        }
    };
    r["mame_inputs_matched"] = json!(m.matched);
    r["mame_fields"] = json!(
        m.fields
            .iter()
            .map(|(t, mask, def, tok)| format!("{t} {mask:x} {def:x} {tok}"))
            .collect::<Vec<_>>()
    );
    r["mame_ports"] = json!(
        m.ports.iter().map(|(k, v)| (k.clone(), format!("{v:02x}"))).collect::<BTreeMap<_, _>>()
    );
    // cabemu gets only the buttons MAME found on the game.
    let spans: Vec<schedule::Span> = spans
        .iter()
        .map(|sp| schedule::Span {
            buttons: sp
                .buttons
                .iter()
                .copied()
                .filter(|b| {
                    schedule::cabemu_only(b)
                        || m.matched.iter().any(|t| *t == schedule::mame_token(b, sp.player))
                })
                .collect(),
            ..sp.clone()
        })
        .filter(|sp| !sp.buttons.is_empty() || !sp.pad.is_empty() || sp.axes.is_some())
        .collect();
    let quiet = cab::run(&zip, total, &[], &BTreeSet::new())?;
    r["driver"] = json!(quiet.driver);
    let (offset, lead, run) = ram_sync(o, g, &zip, &m, &quiet, &spans, r)?;

    // Pictures and sound from the run with inputs.
    let shots: BTreeMap<i64, mame::Frame> = m
        .frames
        .keys()
        .filter_map(|f| run.frames.get(&(f + offset)).map(|p| (*f, p.clone())))
        .collect();
    r["pictures"] = if vector::screen(&zip, 0).is_some() {
        vector::compare(&run.frames, offset, &m.frames, o.attract, out)
    } else {
        pictures::compare(&shots, &m.frames, o.attract, out)
    };
    r["pictures"]["offset"] = json!(offset);
    r["pictures"]["input_lead"] = json!(lead);
    if let Some(mw) = &m.wav {
        let cab = sound::Wav::from_interleaved(run.rate, &run.audio);
        if o.wavs {
            cab.write(&out.join("cabemu.wav"))?;
            mw.write(&out.join("mame.wav"))?;
        }
        let span = sound::Span { attract: o.attract, play: o.play, offset };
        r["sound"] = sound::compare(&cab, mw, &span);
    } else {
        r["sound"] = json!({"symptoms": ["AUDIO_MISSING_WAV"]});
    }
    Ok(())
}

/// The RAM comparison; returns the offset and input lead found and the run with inputs.
fn ram_sync(
    o: &Opts,
    g: &str,
    zip: &Path,
    m: &mame::Run,
    quiet: &cab::Run,
    spans: &[schedule::Span],
    r: &mut Value,
) -> Result<(i64, i64, cab::Run), String> {
    let total = o.attract + o.play;
    let back = if vector::screen(zip, 0).is_some() { vector::BEFORE } else { 0 };
    let pictures_at = |offset: i64| -> BTreeSet<i64> {
        m.frames.keys().flat_map(|f| f + offset - back..=f + offset).filter(|f| *f >= 0).collect()
    };
    let with_inputs = |offset: i64, lead: i64| {
        cab::run(
            zip,
            total + offset.max(0),
            &schedule::shift(spans, offset - lead),
            &pictures_at(offset),
        )
    };
    let mame_ram: Vec<String> =
        m.ranges.iter().zip(&m.shares).map(|((a, b), sh)| format!("{a:x}-{b:x} {sh}")).collect();
    let mut s = json!({"cabemu_ram_bytes": quiet.size, "mame_ram": mame_ram});
    let mrows = Rows { data: m.ram.clone(), width: m.per };
    let crows = Rows { data: quiet.ram.clone(), width: quiet.size };
    // Mapped from attract mode only, where neither run has inputs.
    let head = |r: &Rows| Rows {
        data: r.data[..r.data.len().min(o.attract as usize * r.width)].to_vec(),
        width: r.width,
    };
    let map = if quiet.size == 0 {
        None
    } else {
        sync::map_columns(&head(&crows), &head(&mrows), &m.ranges)
    };
    let Some(map) = map else {
        s["verdict"] = json!(if quiet.size == 0 { "NO_RAM" } else { "NOT_FOUND" });
        r["sync"] = s;
        return Ok((0, 0, with_inputs(0, 0)?));
    };
    let stack = m.stack();
    s["stack_bytes"] = json!(stack.len());
    let mut masked = sync::mask(g);
    masked.extend(stack);
    let keep: Vec<usize> = (0..map.cab.len())
        .filter(|&k| !masked.contains(&sync::address_of(&m.ranges, map.mame[k])))
        .collect();
    let addrs: Vec<u32> = keep.iter().map(|&k| sync::address_of(&m.ranges, map.mame[k])).collect();
    s["ram_map"] = json!(map.how);
    s["ram_address"] = json!(format!("{:#06x}", addrs.first().copied().unwrap_or(0)));
    s["ram_compared_bytes"] = json!(keep.len());
    s["masked_bytes"] = json!(map.cab.len() - keep.len());
    let (qc, mm) = sync::align(&crows, &mrows, &map, &keep);
    s["pattern"] = sync::pattern(&qc, &mm, 600);
    let Some((cj, mi)) = sync::find_sync(&qc, &mm, o.attract as usize) else {
        s["verdict"] = json!("NO_SYNC");
        s["closest"] = sync::closest(&qc, &mm, o.attract as usize, &addrs);
        r["sync"] = s;
        return Ok((0, 0, with_inputs(0, 0)?));
    };
    let offset = cj as i64 - mi as i64;
    s["sync_cabemu"] = json!(cj);
    s["sync_mame"] = json!(mi);
    s["offset"] = json!(offset);
    s["attract"] =
        sync::divergence(&qc, &mm, offset, cj, (o.attract + offset - 2).max(0) as usize, &addrs);
    // Lead 0 first; 1 and 2 only when lead 0 parts within two seconds of the first input.
    let mut best: Option<(i64, i64, Value, cab::Run)> = None;
    for lead in [0, 1, 2] {
        if let Some((parted, ..)) = &best
            && !(o.attract..o.attract + 120).contains(parted)
        {
            break;
        }
        let run = with_inputs(offset, lead)?;
        let rc =
            sync::align(&Rows { data: run.ram.clone(), width: run.size }, &mrows, &map, &keep).0;
        let div = sync::divergence(&rc, &mm, offset, cj, (total + offset) as usize, &addrs);
        let parted = div["spread"]["mame_frame"].as_i64().unwrap_or(if div["first"].is_null() {
            i64::MAX
        } else {
            i64::MAX - 1
        });
        if best.as_ref().is_none_or(|b| parted > b.0) {
            best = Some((parted, lead, div, run));
        }
    }
    let (_, lead, play, run) = best.ok_or("no run")?;
    // Check whether the play-phase inputs altered cabemu's work RAM relative to idle attract.
    let start_byte = ((o.attract + offset).max(0) as usize).saturating_mul(quiet.size);
    let cmp_len = quiet.ram.len().min(run.ram.len());
    let cabemu_input_reacted =
        start_byte < cmp_len && quiet.ram[start_byte..cmp_len] != run.ram[start_byte..cmp_len];
    let parts = play["spread"]["mame_frame"].as_i64();
    s["verdict"] = json!(match (play["first"].is_null(), parts) {
        (true, _) => "LOCKSTEP",
        (false, None) => "CONTAINED",
        (false, Some(f)) if f < o.attract => "ATTRACT_DIVERGES",
        _ => "PLAY_DIVERGES",
    });
    s["input_lead"] = json!(lead);
    s["cabemu_input_reacted"] = json!(cabemu_input_reacted);
    s["play"] = play;
    r["sync"] = s;
    Ok((offset, lead, run))
}

fn write_tsv(path: &Path, results: &[Value]) -> Result<(), String> {
    let mut t = String::from(
        "game\tdriver\tram\tsync\toffset\tlead\tparts\tparts_sample\tpictures\tsame\tattract_same\tplay_same\tpalette_off\tsound\terror\tvisible\tinput\n",
    );
    for r in results {
        let s = &r["sync"];
        let p = &r["pictures"];
        let sample = s["play"]["spread"]["sample"]
            .as_array()
            .map(|a| {
                a.iter()
                    .take(6)
                    .map(|x| {
                        format!(
                            "{}:{}/{}",
                            x["address"].as_str().unwrap_or(""),
                            x["cabemu"].as_str().unwrap_or(""),
                            x["mame"].as_str().unwrap_or("")
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default();
        let sym = r["sound"]["symptoms"]
            .as_array()
            .map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("; "))
            .unwrap_or_default();
        let cell = |v: &Value| match v {
            Value::Null => String::new(),
            Value::String(s) => s.replace(['\t', '\n'], " "),
            other => other.to_string(),
        };
        t.push_str(
            &[
                cell(&r["game"]),
                cell(&r["driver"]),
                cell(&s["verdict"]),
                cell(&s["sync_mame"]),
                cell(&s["offset"]),
                cell(&s["input_lead"]),
                cell(&s["play"]["spread"]["mame_frame"]),
                sample,
                cell(&p["verdict"]),
                cell(&p["same"]),
                cell(&p["attract_same"]),
                cell(&p["play_same"]),
                cell(&p["palette_off"]),
                sym,
                cell(&r["error"]),
                visible(r).join("+"),
                cell(&r["input_smoke"]["summary"]),
            ]
            .join("\t"),
        );
        t.push('\n');
    }
    fs::write(path, t).map_err(|e| e.to_string())
}

/// Prints each game's idle input port values for `tags`, from the games' reports in `out`.
fn ports(out: &Path, tags: &[String]) -> Result<(), String> {
    let mut lines = Vec::new();
    for entry in fs::read_dir(out).map_err(|e| e.to_string())?.flatten() {
        let Ok(text) = fs::read_to_string(entry.path().join("report.json")) else { continue };
        let Ok(r) = serde_json::from_str::<Value>(&text) else { continue };
        let p = &r["mame_ports"];
        if !p.is_object() {
            continue;
        }
        let vals: Vec<String> =
            tags.iter().map(|t| p[format!(":{t}")].as_str().unwrap_or("-").to_string()).collect();
        // The game's inputs on those ports: tag/mask/idle/token, space-separated.
        let fields: Vec<String> = r["mame_fields"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .filter(|f| tags.iter().any(|t| f.starts_with(&format!(":{t} "))))
                    .map(|f| f.trim_start_matches(':').replace(' ', "/"))
                    .collect()
            })
            .unwrap_or_default();
        lines.push(format!(
            "{}\t{}\t{}",
            r["game"].as_str().unwrap_or(""),
            vals.join("\t"),
            fields.join(" ")
        ));
    }
    lines.sort();
    println!("{}", lines.join("\n"));
    Ok(())
}

/// Every game's report in `out`.
fn reports(out: &Path) -> Result<Vec<Value>, String> {
    Ok(fs::read_dir(out)
        .map_err(|e| e.to_string())?
        .flatten()
        .filter_map(|e| fs::read_to_string(e.path().join("report.json")).ok())
        .filter_map(|t| serde_json::from_str::<Value>(&t).ok())
        .collect())
}

/// What a player would see wrong in a game, worst first: `hang`, `blank`, `garbled` (pictures
/// different), `partly-garbled`, `rotated`, `colours`, `silent`, `sound` (pitch, tempo, level,
/// cutoff and the like), `bright` (missing analog filter, low priority); `ok` when nothing;
/// `unknown` when MAME gave nothing to compare with.
fn visible(r: &Value) -> Vec<&'static str> {
    let mut v = Vec::new();
    let pictures = r["pictures"]["verdict"].as_str().unwrap_or("");
    if r["sync"]["verdict"] == "TIMEOUT" || pictures == "TIMEOUT" {
        v.push("hang");
    }
    match pictures {
        "BLANK" | "CABEMU_FAILED" => v.push("blank"),
        "DIFFERENT" => v.push("garbled"),
        "PARTLY" => {
            let same = r["pictures"]["same"].as_f64().unwrap_or(0.0);
            let attract_same = r["pictures"]["attract_same"].as_f64().unwrap_or(same);
            let play_same = r["pictures"]["play_same"].as_f64().unwrap_or(same);
            if same < 0.95 || attract_same < 0.92 || play_same < 0.92 {
                v.push("partly-garbled");
            }
        }
        "ORIENTATION" => v.push("rotated"),
        _ => {}
    }
    if r["pictures"]["palette_off"].as_bool() == Some(true) {
        v.push("colours");
    }
    let attract_same = r["pictures"]["attract_same"].as_f64();
    let play_same = r["pictures"]["play_same"].as_f64();
    if attract_same.is_some_and(|a| a >= 0.95)
        && (play_same.is_some_and(|p| p < 0.92)
            || (r["sync"]["verdict"] == "PLAY_DIVERGES" && play_same.is_some_and(|p| p < 0.95)))
    {
        v.push("input-diverges");
    }
    let smoke_verdict = r["input_smoke"]["verdict"].as_str().unwrap_or("");
    if pictures == "MAME_FAILED" {
        match smoke_verdict {
            "BLANK" => v.push("blank"),
            "NO_CS" | "NO_PLAY" => v.push("no-input"),
            _ => {}
        }
        if r["input_smoke"]["audio_peak"].as_u64() == Some(0) && !v.contains(&"silent") {
            v.push("silent");
        }
    } else if matches!(smoke_verdict, "NO_CS" | "NO_PLAY") {
        v.push("no-input");
    }
    let symptoms: Vec<&str> = r["sound"]["symptoms"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    if symptoms.iter().any(|s| s.starts_with("AUDIO_SILENT")) {
        v.push("silent");
    } else if symptoms.iter().any(|s| !s.starts_with("AUDIO_MISSING_WAV")) {
        v.push("sound");
    }
    if v.is_empty() {
        let compared = matches!(pictures, "EXACT" | "SAME" | "CLOSE" | "PARTLY");
        v.push(if compared { "ok" } else { "unknown" });
    }
    v
}

/// A game's sound in a few words: its level and how far its third octaves are from MAME's.
fn heard(sound: &Value) -> String {
    let play = &sound["whole"]["play"];
    let mut text = match (play["level_ratio"].as_f64(), play["off_db"].as_f64()) {
        (Some(level), Some(off)) => format!("{level:.2}x {off:.1} dB"),
        _ => "-".to_string(),
    };
    if let Some(first) = sound["symptoms"].as_array().and_then(|s| s.first()?.as_str()) {
        text = format!("{text} {}", first.split(':').next().unwrap_or(first));
    }
    text
}

/// What fixing each kind of damage a player sees is worth in families.tsv's ranking.
const VISIBLE_WEIGHT: [(&str, i64); 9] = [
    ("blank", 5),
    ("hang", 4),
    ("garbled", 3),
    ("input-diverges", 2),
    ("no-input", 2),
    ("partly-garbled", 2),
    ("silent", 2),
    ("sound", 1),
    ("colours", 1),
];

/// families.tsv: the games' results by board family, worst first by what a player sees (blank,
/// hangs, garbled pictures, sound), then by RAM.
fn report(out: &Path) -> Result<(), String> {
    let mut fams: BTreeMap<String, [i64; 9]> = BTreeMap::new(); // games, in step, parts, no sync, not compared, blank, pictures, palette, sound
    let mut seen: BTreeMap<String, BTreeMap<&str, i64>> = BTreeMap::new();
    let mut examples: BTreeMap<String, BTreeMap<&str, String>> = BTreeMap::new();
    for r in reports(out)? {
        let g = r["game"].as_str().unwrap_or("").to_string();
        let d = r["driver"].as_str().unwrap_or("unknown").to_string();
        for v in visible(&r) {
            *seen.entry(d.clone()).or_default().entry(v).or_default() += 1;
        }
        let f = fams.entry(d.clone()).or_insert([0; 9]);
        let ex = examples.entry(d).or_default();
        f[0] += 1;
        match r["sync"]["verdict"].as_str().unwrap_or("") {
            "LOCKSTEP" | "CONTAINED" => f[1] += 1,
            "NO_SYNC" => f[3] += 1,
            "TIMEOUT" => {
                f[4] += 1;
                ex.entry("timeout").or_insert(g.clone());
            }
            "MAME_FAILED" | "NOT_FOUND" | "NO_RAM" | "" => {
                f[4] += 1;
                ex.entry("not_compared").or_insert(g.clone());
            }
            _ => f[2] += 1,
        }
        match r["pictures"]["verdict"].as_str().unwrap_or("") {
            "BLANK" => {
                f[5] += 1;
                ex.entry("blank").or_insert(g.clone());
            }
            "PARTLY" | "DIFFERENT" => {
                f[6] += 1;
                ex.entry("pictures").or_insert(g.clone());
            }
            _ => {}
        }
        if r["pictures"]["palette_off"].as_bool() == Some(true) {
            f[7] += 1;
            ex.entry("palette").or_insert(g.clone());
        }
        if r["sound"]["symptoms"].as_array().is_some_and(|s| !s.is_empty()) {
            f[8] += 1;
            ex.entry("sound").or_insert(g.clone());
        }
    }
    let count =
        |name: &str, kind: &str| seen.get(name).and_then(|s| s.get(kind)).copied().unwrap_or(0);
    let shown = |name: &str| VISIBLE_WEIGHT.iter().map(|(k, w)| count(name, k) * w).sum::<i64>();
    let score = |f: &[i64; 9]| f[5] * 3 + f[6] * 2 + f[8] + f[7] + (f[0] - f[1] - f[4]);
    let mut order: Vec<_> = fams.iter().collect();
    order
        .sort_by(|a, b| (shown(b.0), score(b.1)).cmp(&(shown(a.0), score(a.1))).then(a.0.cmp(b.0)));
    let mut t = String::from(
        "family\tgames\tin_step\tparts\tno_sync\tnot_compared\tblank\tpictures_off\tpalette\tsound_off\tscore\texamples\thang\tgarbled\tpartly_garbled\tsilent\tsound_wrong\tvisible_ok\tvisible_unknown\tvisible_score\n",
    );
    for (name, f) in &order {
        let ex =
            examples[*name].iter().map(|(k, v)| format!("{k}:{v}")).collect::<Vec<_>>().join(" ");
        let new: Vec<String> =
            ["hang", "garbled", "partly-garbled", "silent", "sound", "ok", "unknown"]
                .iter()
                .map(|k| count(name, k).to_string())
                .collect();
        t.push_str(&format!(
            "{name}\t{}\t{}\t{ex}\t{}\t{}\n",
            f.iter().map(i64::to_string).collect::<Vec<_>>().join("\t"),
            score(f),
            new.join("\t"),
            shown(name)
        ));
    }
    fs::write(out.join("families.tsv"), t).map_err(|e| e.to_string())?;
    let tot: Vec<i64> = (0..9).map(|k| fams.values().map(|f| f[k]).sum()).collect();
    println!(
        "{} games in {} families: in step {}, parting {}, no sync {}, not compared {}, blank {}, pictures off {}, palette {}, sound off {}",
        tot[0],
        fams.len(),
        tot[1],
        tot[2],
        tot[3],
        tot[4],
        tot[5],
        tot[6],
        tot[7],
        tot[8]
    );
    let kinds = [
        "hang",
        "blank",
        "garbled",
        "partly-garbled",
        "input-diverges",
        "no-input",
        "rotated",
        "colours",
        "silent",
        "sound",
        "ok",
        "unknown",
    ];
    println!(
        "seen by a player: {}",
        kinds
            .iter()
            .map(|k| format!("{k} {}", seen.values().filter_map(|s| s.get(k)).sum::<i64>()))
            .collect::<Vec<_>>()
            .join(", ")
    );
    Ok(())
}

/// One traced instruction: its address, its registers and the cycle count before it, and
/// MAME's disassembly when it has one.
struct Step {
    regs: Vec<String>,
    cycles: i64,
    text: String,
}

/// A trace line of either emulator in `cab_drivers::trace`'s layout. MAME's 68000 `pc` is
/// ahead by its prefetch, so the address of its disassembly is taken instead.
fn step(line: &str) -> Option<Step> {
    let toks: Vec<&str> = line.split_whitespace().collect();
    // cabemu marks interrupt entries, which MAME does not trace.
    if toks.last() == Some(&"int") {
        return None;
    }
    let end = toks.iter().position(|t| t.ends_with(':')).unwrap_or(toks.len());
    let mut vals: Vec<String> = toks[..end].iter().map(|t| (*t).to_string()).collect();
    let cycles = vals.pop()?.parse().ok()?;
    if end < toks.len() && vals.len() == 18 {
        vals[0] = format!("{:0>6}", toks[end].trim_end_matches(':'));
    }
    Some(Step { regs: vals, cycles, text: toks[end.min(toks.len())..].join(" ") })
}

/// MAME's trace without the boot ROM inside a TMS320C3x (below `$1000`), which is the chip maker's
/// program: it is not to be read. Its lines have the 24 registers of that layout, or none.
fn without_boot_rom(trace: &str) -> String {
    let inside = |line: &str| {
        let mut tokens = line.split_whitespace();
        let Some(at) = tokens.position(|t| t.ends_with(':')) else { return false };
        let address = line.split_whitespace().nth(at).map_or("", |t| t.trim_end_matches(':'));
        matches!(at, 0 | 25)
            && address.len() == 6
            && u32::from_str_radix(address, 16).is_ok_and(|a| a < 0x1000)
    };
    trace.lines().filter(|l| !inside(l)).flat_map(|l| [l, "\n"]).collect()
}

/// Traces both emulators' main CPU in frames `from..=to` and prints where they first differ.
fn trace(o: &Opts, g: &str, cpu: &str, from: i64, to: i64) -> Result<(), String> {
    let work = o.work.join(format!("{g}-trace"));
    let _ = fs::remove_dir_all(&work);
    let mame = o.mame.trace(g, &o.roms, &work, cpu, from, to, &o.inputs, &o.cache);
    let _ = fs::remove_dir_all(&work);
    let mame = without_boot_rom(&mame?);
    fs::create_dir_all(&o.out).map_err(|e| e.to_string())?;
    let mpath = o.out.join(format!("{g}.mame.tr"));
    let cpath = o.out.join(format!("{g}.cab.tr"));
    fs::write(&mpath, &mame).map_err(|e| e.to_string())?;
    cab::trace(&o.zip(g), &cpath, cpu, from, to, &o.inputs)?;
    let cab = fs::read_to_string(&cpath).map_err(|e| e.to_string())?;
    let mut m: Vec<Step> = mame.lines().filter_map(step).collect();
    let mut c: Vec<Step> = cab.lines().filter_map(step).collect();
    // MAME traces a CPU other than the main one only from its first frame end on: both start
    // at the first cycle both traced.
    if let (Some(m0), Some(c0)) = (m.first(), c.first()) {
        let first = m0.cycles.max(c0.cycles);
        m.retain(|s| s.cycles >= first);
        c.retain(|s| s.cycles >= first);
    }
    println!(
        "MAME {} instructions, cabemu {} ({} and {})",
        m.len(),
        c.len(),
        mpath.display(),
        cpath.display()
    );
    let (Some(m0), Some(c0)) = (m.first(), c.first()) else {
        return Err(
            "a trace is empty: does the board run its CPU through cab_drivers::trace?".into()
        );
    };
    let skew = c0.cycles - m0.cycles;
    println!("cabemu's cycles are MAME's {skew:+} at the first instruction");
    for i in 0..m.len().min(c.len()) {
        let (a, b) = (&m[i], &c[i]);
        let taken = |s: &[Step]| s.get(i + 1).map(|n| n.cycles - s[i].cycles);
        let why = if a.regs != b.regs {
            Some("registers")
        } else if b.cycles - a.cycles != skew {
            Some("cycles")
        } else if taken(&m) != taken(&c) && i + 1 < m.len().min(c.len()) {
            Some("cycles taken")
        } else {
            None
        };
        if let Some(why) = why {
            println!("instruction {i} differs ({why}):");
            for k in i.saturating_sub(4)..=(i + 1).min(m.len().min(c.len()) - 1) {
                println!("  MAME   {} {} {}", m[k].regs.join(" "), m[k].cycles, m[k].text);
                println!("  cabemu {} {}", c[k].regs.join(" "), c[k].cycles);
            }
            return Ok(());
        }
    }
    println!("the same for all {} instructions both traced", m.len().min(c.len()));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::without_boot_rom;

    #[test]
    fn the_boot_rom_of_a_tms320c3x_is_left_out_of_a_trace() {
        let registers = "00000000 ".repeat(23);
        let kept = format!("001000 {registers}12 001000: LDI\n");
        let text = format!("000045: LDI\n000046 {registers}9 000046: LSH\n{kept}");
        assert_eq!(without_boot_rom(&text), kept);
        let other = "000DF4 2004 00000000 1 000DF4: move\n";
        assert_eq!(without_boot_rom(other), other);
    }
}
