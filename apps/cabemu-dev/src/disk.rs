//! Disks (CHDs) for developers: what a set's disks are and where they were found (`identify`),
//! what a CHD is (`identify <file.chd>`), and a hard disk read through `forge-ata`'s drive the
//! way a board reads it (`disk`).

use std::path::Path;

use cabemu_core::{DirRomSource, RomSetDesc};
use forge_ata::{AtaDrive, reg, status};
use forge_disc::{ChdHeader, ChdKind, Disc, HardDisk, TrackKind};

/// Prints one line for each disk of `desc`'s set, as found next to `zip`.
pub fn print_set_disks(desc: &RomSetDesc, zip: &Path) {
    let dir = zip.parent().unwrap_or_else(|| Path::new("."));
    for check in cabemu_core::check_disks(desc, &DirRomSource::new(dir)) {
        let disk = check.desc;
        let state = match (&check.path, &check.problem) {
            _ if disk.flags.contains(cabemu_core::DiskFlags::NO_DUMP) => "no-dump".to_owned(),
            (Some(path), None) => format!("found={path} ok"),
            (Some(path), Some(problem)) => format!("found={path} WRONG: {problem}"),
            (None, problem) => {
                let optional = if disk.optional() { " (optional)" } else { "" };
                let why = problem.as_deref().map(|p| format!(": {p}")).unwrap_or_default();
                format!(
                    "MISSING{optional}: {}{why}",
                    cabemu_core::disk_paths(desc, disk).join(" or ")
                )
            }
        };
        println!(
            "disk region={} file={} sha1={} {state}",
            disk.region,
            disk.file_name(),
            if disk.sha1.is_empty() { "-" } else { disk.sha1 }
        );
    }
}

/// `identify <file.chd>`: what the CHD holds, and which sets list it.
pub fn identify_chd(path: &Path) -> Result<(), String> {
    let mut file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let header = ChdHeader::read(&mut file).map_err(|e| format!("{}: {e}", path.display()))?;
    let kind = match header.kind() {
        ChdKind::Cd => "cd",
        ChdKind::Dvd => "dvd",
        ChdKind::HardDisk => "hard-disk",
    };
    println!(
        "chd kind={kind} sha1={} raw_sha1={} bytes={} unit={} hunk={}",
        header.sha1_hex(),
        cabemu_core::hex20(&header.raw_sha1),
        header.logical_bytes,
        header.unit_bytes,
        header.hunk_bytes
    );
    match header.kind() {
        ChdKind::HardDisk => {
            let disk = HardDisk::open(path)?;
            let g = disk.geometry();
            println!(
                "geometry cylinders={} heads={} sectors={} bytes_per_sector={} total_sectors={} ident={}",
                g.cylinders,
                g.heads,
                g.sectors,
                g.sector_bytes,
                disk.sectors(),
                disk.ident().is_some()
            );
        }
        ChdKind::Cd | ChdKind::Dvd => {
            let disc = Disc::open_start(path)?;
            let audio = disc.tracks().iter().filter(|t| t.kind == TrackKind::Audio).count();
            println!(
                "tracks={} audio={audio} data={} sectors={}",
                disc.tracks().len(),
                disc.tracks().len() - audio,
                disc.sectors()
            );
        }
    }
    let sha1 = header.sha1_hex();
    let mut listed = false;
    for set in cabemu_core::all_disk_sets() {
        for disk in set.disks.iter().filter(|disk| disk.sha1.eq_ignore_ascii_case(&sha1)) {
            println!(
                "listed-by set={} region={} file={}",
                set.shortname,
                disk.region,
                disk.file_name()
            );
            listed = true;
        }
    }
    if !listed {
        println!("listed-by none");
    }
    Ok(())
}

/// `disk [--sectors N] <file.chd>`: reads a hard disk through an ATA drive's task file, as a
/// board does, checks each block against the CHD read directly, and, when the whole disk was read,
/// its SHA-1 against the CHD header's.
pub fn cmd_disk(args: &[String]) -> Result<(), String> {
    let mut limit = None;
    let mut path = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--sectors" => {
                i += 1;
                let n = args.get(i).ok_or("--sectors needs a number")?;
                limit = Some(n.parse::<u64>().map_err(|e| format!("--sectors {n}: {e}"))?);
            }
            other => path = Some(other.to_owned()),
        }
        i += 1;
    }
    let path = path.ok_or("disk requires <file.chd>")?;
    let path = Path::new(&path);
    let started = std::time::Instant::now();
    let mut direct = HardDisk::open(path)?;
    let header = *direct.header();
    let disk = HardDisk::open(path)?;
    let mut drive = AtaDrive::new(Some(Box::new(disk)), 0);
    let total = drive.sectors();
    let wanted = limit.unwrap_or(total).min(total);

    drive.write(reg::DEVICE_HEAD, 0xA0);
    drive.write(reg::STATUS_COMMAND, 0xEC);
    let words: Vec<u16> = (0..256).map(|_| drive.read_data()).collect();
    let text = |range: std::ops::Range<usize>| {
        let bytes: Vec<u8> = words[range].iter().flat_map(|w| w.to_be_bytes()).collect();
        String::from_utf8_lossy(&bytes).trim().to_owned()
    };
    let lba_sectors = u32::from(words[60]) | (u32::from(words[61]) << 16);
    println!(
        "identify cylinders={} heads={} sectors={} lba_sectors={lba_sectors} model=\"{}\" max_multiple={}",
        words[1],
        words[3],
        words[6],
        text(27..47),
        words[47] & 0xFF
    );

    // READ MULTIPLE in blocks of 16, 256 sectors a command, by LBA.
    drive.write(reg::SECTOR_COUNT, 16);
    drive.write(reg::STATUS_COMMAND, 0xC6);
    if drive.read(reg::STATUS_COMMAND) & status::ERR != 0 {
        return Err("SET MULTIPLE MODE 16 was refused".into());
    }
    let mut hash = cabemu_core::Sha1::new();
    let mut expected = vec![0u8; 256 * forge_ata::SECTOR];
    let mut got = vec![0u8; 256 * forge_ata::SECTOR];
    let mut lba = 0u64;
    let mut interrupts = 0u64;
    while lba < wanted {
        let count = (wanted - lba).min(256);
        let lba32 = lba as u32;
        drive.write(reg::SECTOR_COUNT, count as u8);
        drive.write(reg::SECTOR_NUMBER, lba32 as u8);
        drive.write(reg::CYLINDER_LOW, (lba32 >> 8) as u8);
        drive.write(reg::CYLINDER_HIGH, (lba32 >> 16) as u8);
        drive.write(reg::DEVICE_HEAD, 0xE0 | ((lba32 >> 24) as u8 & 0x0F));
        drive.write(reg::STATUS_COMMAND, 0xC4);
        let bytes = count as usize * forge_ata::SECTOR;
        let mut at = 0;
        while at < bytes {
            if drive.irq() {
                interrupts += 1;
            }
            let st = drive.read(reg::STATUS_COMMAND);
            if st & status::ERR != 0 {
                return Err(format!(
                    "the drive failed at sector {} (error {:02X})",
                    lba + (at / forge_ata::SECTOR) as u64,
                    drive.read(reg::ERROR_FEATURES)
                ));
            }
            if st & status::DRQ == 0 {
                return Err(format!("no data at sector {}", lba + (at / forge_ata::SECTOR) as u64));
            }
            let block = (16 * forge_ata::SECTOR).min(bytes - at);
            for pair in got[at..at + block].as_chunks_mut::<2>().0 {
                *pair = drive.read_data().to_le_bytes();
            }
            at += block;
        }
        direct.read(lba, &mut expected[..bytes]).map_err(|e| e.to_string())?;
        if got[..bytes] != expected[..bytes] {
            return Err(format!("the drive's sectors {lba}.. differ from the CHD's"));
        }
        hash.update(&got[..bytes]);
        lba += count;
    }
    let seconds = started.elapsed().as_secs_f64();
    let digest = cabemu_core::hex20(&hash.finish());
    let whole = wanted == total && total * forge_ata::SECTOR as u64 == header.logical_bytes;
    let verdict = if !whole {
        "partial (no SHA-1 to compare)"
    } else if digest == cabemu_core::hex20(&header.raw_sha1) {
        "matches the CHD's raw SHA-1"
    } else {
        "DIFFERS from the CHD's raw SHA-1"
    };
    println!(
        "read sectors={wanted} of {total} interrupts={interrupts} sha1={digest} {verdict} seconds={seconds:.2}"
    );
    if whole && verdict.starts_with("DIFFERS") {
        return Err("the disk read through the drive is not the CHD's data".into());
    }
    Ok(())
}
