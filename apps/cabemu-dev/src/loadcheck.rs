//! `loadcheck DIR`: identifies and loads every `.zip` in a folder the way the app does, without
//! running a frame, and says for each which set it is and whether it loads.
//!
//! A zip counts as a set of a board cabemu emulates when its name is a set's name, or when it
//! holds at least half of one set's required ROMs (by CRC-32 and size). The rest are "other":
//! not a supported board. Totals are printed for each.
//!
//! `--quick` reads only the archives' directories: whether every ROM is there, with nothing
//! decompressed and no board made. Disks and boards are then not checked.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use cab_rom::RomFlags;
use cabemu_core::{Console, CoreSettings, DirRomSource};

use crate::DevErr;

/// What happened to one zip.
struct Row {
    zip: String,
    supported: bool,
    outcome: &'static str,
    set: String,
    detail: String,
}

/// The required ROMs of every set, by CRC-32 and size.
struct Catalog {
    names: HashSet<String>,
    by_rom: HashMap<(u32, u64), Vec<usize>>,
    required: Vec<usize>,
}

impl Catalog {
    fn new() -> Self {
        let sets = cab_drivers::registry::all_rom_sets();
        let mut by_rom: HashMap<(u32, u64), Vec<usize>> = HashMap::new();
        let mut required = Vec::with_capacity(sets.len());
        for (i, desc) in sets.iter().enumerate() {
            let mut seen = HashSet::new();
            for rom in desc.regions.iter().flat_map(|r| r.entries) {
                if rom.crc32 == 0
                    || rom.flags.contains(RomFlags::FILL)
                    || rom.flags.contains(RomFlags::OPTIONAL)
                    || rom.flags.contains(RomFlags::NO_DUMP)
                    || !seen.insert((rom.crc32, rom.size as u64))
                {
                    continue;
                }
                by_rom.entry((rom.crc32, rom.size as u64)).or_default().push(i);
            }
            required.push(seen.len());
        }
        let names = sets
            .iter()
            .map(|d| d.shortname)
            .chain(cab_drivers::registry::all_revisions().iter().map(|r| r.shortname))
            .map(str::to_ascii_lowercase)
            .collect();
        Self { names, by_rom, required }
    }

    /// Whether the zip is a set of a supported board: by its name, or by half of a set's ROMs.
    fn supported(&self, stem: &str, entries: &[cab_rom::ZipEntry]) -> bool {
        if self.names.contains(stem) {
            return true;
        }
        let mut hits: HashMap<usize, usize> = HashMap::new();
        let mut seen = HashSet::new();
        for e in entries.iter().filter(|e| !e.is_dir()) {
            if !seen.insert((e.crc32(), e.size())) {
                continue;
            }
            for &set in self.by_rom.get(&(e.crc32(), e.size())).into_iter().flatten() {
                *hits.entry(set).or_default() += 1;
            }
        }
        hits.iter().any(|(&set, &n)| self.required[set] > 0 && n * 2 >= self.required[set])
    }
}

pub fn cmd(args: &[String]) -> Result<(), DevErr> {
    let usage = "loadcheck [--quick] [--jobs N] [--only NAME,...] DIR";
    let mut jobs = 4usize;
    let mut quick = false;
    let mut dir = None;
    let mut only: Option<HashSet<String>> = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--quick" => quick = true,
            "--jobs" => jobs = it.next().and_then(|v| v.parse().ok()).ok_or(usage)?,
            "--only" => {
                only = Some(
                    it.next().ok_or(usage)?.split(',').map(|s| s.to_ascii_lowercase()).collect(),
                );
            }
            other if !other.starts_with("--") => dir = Some(PathBuf::from(other)),
            _ => return Err(usage.into()),
        }
    }
    let dir = dir.ok_or(usage)?;
    let mut zips: Vec<PathBuf> = std::fs::read_dir(&dir)
        .map_err(|e| format!("cannot read {}: {e}", dir.display()))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("zip")) && p.is_file())
        .filter(|p| only.as_ref().is_none_or(|o| o.contains(&stem(p))))
        .collect();
    zips.sort();

    let catalog = Catalog::new();
    let next = AtomicUsize::new(0);
    let rows: Mutex<Vec<(usize, Row)>> = Mutex::new(Vec::with_capacity(zips.len()));
    std::panic::set_hook(Box::new(|_| {}));
    std::thread::scope(|scope| {
        for _ in 0..jobs.max(1) {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(path) = zips.get(i) else { break };
                    let row = check(path, &catalog, quick);
                    rows.lock().unwrap().push((i, row));
                }
            });
        }
    });
    let _ = std::panic::take_hook();
    let mut rows = rows.into_inner().unwrap();
    rows.sort_by_key(|(i, _)| *i);

    let mut totals: HashMap<(bool, &str), usize> = HashMap::new();
    println!("# zip\tboard\toutcome\tset\tdetail");
    for (_, r) in &rows {
        *totals.entry((r.supported, r.outcome)).or_default() += 1;
        let board = if r.supported { "set" } else { "other" };
        println!("{}\t{board}\t{}\t{}\t{}", r.zip, r.outcome, r.set, r.detail);
    }
    let count = |s: bool, o: &str| totals.get(&(s, o)).copied().unwrap_or(0);
    let sets: usize = totals.iter().filter(|((s, _), _)| *s).map(|(_, n)| n).sum();
    println!(
        "# total {} zips; sets of supported boards {sets}: loaded {}, loaded with warnings {}, failed {}, not identified {}; other {} (of which loaded {})",
        rows.len(),
        count(true, "loaded"),
        count(true, "warned"),
        count(true, "failed"),
        count(true, "unidentified"),
        rows.len() - sets,
        count(false, "loaded") + count(false, "warned"),
    );
    Ok(())
}

fn stem(path: &Path) -> String {
    path.file_stem().map(|s| s.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

fn check(path: &Path, catalog: &Catalog, quick: bool) -> Row {
    let zip = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let mut row = Row {
        zip,
        supported: false,
        outcome: "unidentified",
        set: String::new(),
        detail: String::new(),
    };
    let entries = match cab_rom::read_zip_directory(path) {
        Ok(e) => e,
        Err(e) => {
            row.detail = e;
            return row;
        }
    };
    row.supported = catalog.supported(&stem(path), &entries);
    let names_a_set = catalog.names.contains(&stem(path));
    let any_known = entries.iter().any(|e| catalog.by_rom.contains_key(&(e.crc32(), e.size())));
    if !names_a_set && !any_known {
        row.detail = "no ROM of a supported set".into();
        return row;
    }
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    let source = DirRomSource::new(dir);
    if quick {
        let all = cab_drivers::registry::catalog();
        match cab_rom::rank_entries(&entries, Some(&row.zip), &all, &source) {
            Err(e) => row.detail = e,
            Ok(plans) => {
                let best = &plans[0];
                row.set = best.name().to_owned();
                let warnings = best.warnings();
                row.outcome = match (best.is_complete(), warnings.is_empty()) {
                    (false, _) => "failed",
                    (true, true) => "loaded",
                    (true, false) => "warned",
                };
                row.detail =
                    if best.is_complete() { warnings } else { best.missing().to_vec() }.join("; ");
            }
        }
        return row;
    }
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            row.outcome = "failed";
            row.detail = e.to_string();
            return row;
        }
    };
    let settings = CoreSettings { save_nvram: false, ..CoreSettings::default() };
    let loaded = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        Console::load(&bytes, Some(&row.zip), &source, settings)
    }));
    match loaded {
        Ok(Ok(console)) => {
            row.set = console.identity().shortname.clone();
            let mut notes: Vec<String> = console.load_warnings().to_vec();
            row.outcome = if notes.is_empty() { "loaded" } else { "warned" };
            if !console.borrowed_archives().is_empty() {
                notes.push(format!("ROMs from {}", console.borrowed_archives().join(", ")));
            }
            row.detail = notes.join("; ");
        }
        Ok(Err(e)) => {
            row.outcome =
                if e.starts_with("unsupported arcade ROM set") { "unidentified" } else { "failed" };
            row.detail = e.replace(['\t', '\n'], " ");
        }
        Err(panic) => {
            row.outcome = "failed";
            row.detail = format!(
                "board panicked: {}",
                panic
                    .downcast_ref::<String>()
                    .map(String::as_str)
                    .or_else(|| panic.downcast_ref::<&str>().copied())
                    .unwrap_or("?")
            );
        }
    }
    row
}
