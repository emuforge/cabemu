//! Split, merged, and non-merged `.zip` archive loading and ROM set identification.

use std::collections::BTreeMap;
#[cfg(not(target_family = "wasm"))]
use std::path::{Path, PathBuf};

use forge_zip::Archive;

use std::sync::Arc;

use crate::disks::{DiskSource, LoadedDisk};
use crate::hash::{canonical_parent_id, sha1_hex};
use crate::transform::{reverse_bytes, swap_bytes_16};
use crate::{RomEntry, RomFlags, RomSetDesc};

/// Upper bound enforced per decompressed ROM entry (128 MiB).
const MAX_ROM_ENTRY_BYTES: u64 = 128 * 1024 * 1024;

/// Supplies sibling `.zip` archives (parent sets and BIOS archives) for split ROM sets, and the
/// set's disks.
pub trait RomSource {
    /// Reads a sibling archive by filename (for example `"pacman.zip"` or `"neogeo.zip"`).
    fn read_archive(&self, filename: &str) -> Option<Vec<u8>>;

    /// Opens a disk image by its path under the folder of the set's `.zip`, such as
    /// `"kinst/kinst.chd"`, to be read in place. Each part of the path may match in any case.
    fn open_disk(&self, _path: &str) -> Option<Box<dyn DiskSource>> {
        None
    }
}

/// A [`RomSource`] that supplies no sibling archives (for non-merged sets and tests).
#[derive(Clone, Copy, Debug, Default)]
pub struct EmptyRomSource;

impl RomSource for EmptyRomSource {
    fn read_archive(&self, _filename: &str) -> Option<Vec<u8>> {
        None
    }
}

/// An in-memory [`RomSource`] holding named `.zip` byte slices and disk images (useful on WASM
/// and in tests).
#[derive(Clone, Debug, Default)]
pub struct MemoryRomSource {
    archives: Vec<(String, Vec<u8>)>,
    disks: Vec<(String, Arc<[u8]>)>,
}

impl MemoryRomSource {
    /// Creates a new empty in-memory archive source.
    #[must_use]
    pub const fn new() -> Self {
        Self { archives: Vec::new(), disks: Vec::new() }
    }

    /// Inserts an archive under `filename` (matched case-insensitively).
    pub fn insert(&mut self, filename: impl Into<String>, bytes: Vec<u8>) {
        self.archives.push((filename.into(), bytes));
    }

    /// Inserts a disk image under its path, such as `"kinst/kinst.chd"` (matched in any case).
    pub fn insert_disk(&mut self, path: impl Into<String>, bytes: impl Into<Arc<[u8]>>) {
        self.disks.push((path.into(), bytes.into()));
    }
}

impl RomSource for MemoryRomSource {
    fn read_archive(&self, filename: &str) -> Option<Vec<u8>> {
        self.archives
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(filename))
            .map(|(_, data)| data.clone())
    }

    fn open_disk(&self, path: &str) -> Option<Box<dyn DiskSource>> {
        let wanted = path.replace('\\', "/");
        let (_, bytes) = self
            .disks
            .iter()
            .find(|(name, _)| name.replace('\\', "/").eq_ignore_ascii_case(&wanted))?;
        Some(Box::new(std::io::Cursor::new(Arc::clone(bytes))))
    }
}

/// Adapts any lookup closure into a [`RomSource`] (used to bridge `CompanionFiles`).
pub struct FnRomSource<F>(pub F);

impl<F: Fn(&str) -> Option<Vec<u8>>> RomSource for FnRomSource<F> {
    fn read_archive(&self, filename: &str) -> Option<Vec<u8>> {
        (self.0)(filename)
    }
}

/// Reads sibling `.zip` archives lazily from a directory on native filesystems, and opens disks
/// in its folders.
#[cfg(not(target_family = "wasm"))]
#[derive(Clone, Debug)]
pub struct DirRomSource {
    dir: PathBuf,
}

#[cfg(not(target_family = "wasm"))]
impl DirRomSource {
    /// Creates a directory-backed sibling archive resolver.
    #[must_use]
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }
}

#[cfg(not(target_family = "wasm"))]
impl RomSource for DirRomSource {
    fn read_archive(&self, filename: &str) -> Option<Vec<u8>> {
        if filename.is_empty() || filename.contains("..") || filename.contains(['/', '\\']) {
            return None;
        }
        let direct = self.dir.join(filename);
        if let Ok(bytes) = std::fs::read(&direct) {
            return Some(bytes);
        }
        let entries = std::fs::read_dir(&self.dir).ok()?;
        for entry in entries.flatten() {
            let name = entry.file_name();
            if name.to_string_lossy().eq_ignore_ascii_case(filename)
                && entry.path().is_file()
                && let Ok(bytes) = std::fs::read(entry.path())
            {
                return Some(bytes);
            }
        }
        None
    }

    fn open_disk(&self, path: &str) -> Option<Box<dyn DiskSource>> {
        let parts: Vec<&str> = path.split(['/', '\\']).filter(|part| !part.is_empty()).collect();
        if parts.is_empty() || parts.iter().any(|part| matches!(*part, "." | "..")) {
            return None;
        }
        let mut at = self.dir.clone();
        for part in parts {
            let exact = at.join(part);
            at = if exact.exists() {
                exact
            } else {
                std::fs::read_dir(&at)
                    .ok()?
                    .flatten()
                    .find(|entry| entry.file_name().to_string_lossy().eq_ignore_ascii_case(part))?
                    .path()
            };
        }
        if !at.is_file() {
            return None;
        }
        let file = forge_disc::opened::open(&at).ok()?;
        Some(Box::new(std::io::BufReader::new(file)))
    }
}

/// Loaded ROM regions for a validated arcade ROM set, and its disks.
#[derive(Clone, Debug)]
pub struct LoadedRomSet {
    /// Static manifest descriptor for this set.
    pub desc: &'static RomSetDesc,
    /// Canonical 40-hex parent set identifier (matches `cabemu-lab` and `forge-c`).
    pub canonical_id: String,
    regions: BTreeMap<String, Vec<u8>>,
    pub(crate) disks: Vec<LoadedDisk>,
}

impl LoadedRomSet {
    /// Returns the loaded byte buffer for a named region (for example `"maincpu"`).
    #[must_use]
    pub fn region(&self, name: &str) -> Option<&[u8]> {
        self.regions.get(name).map(Vec::as_slice)
    }

    /// Returns a required region or an error message naming the missing region.
    ///
    /// # Errors
    /// Returns an error if the named region was not declared or loaded.
    pub fn require_region(&self, name: &str) -> Result<&[u8], String> {
        self.region(name)
            .ok_or_else(|| format!("ROM set '{}' is missing region '{name}'", self.desc.shortname))
    }

    /// Returns all loaded regions in sorted name order.
    #[must_use]
    pub fn regions(&self) -> &BTreeMap<String, Vec<u8>> {
        &self.regions
    }

    /// The set's disks that were found ([`crate::attach_disks`]).
    #[must_use]
    pub fn disks(&self) -> &[LoadedDisk] {
        &self.disks
    }

    /// Takes the reader of the disk that the board calls `region` (such as `"ata:0:hdd"`). It is
    /// handed over once; a board that is made again from the same set gets `None`.
    #[must_use]
    pub fn take_disk(&self, region: &str) -> Option<Box<dyn DiskSource>> {
        self.disks.iter().find(|disk| disk.desc.region == region).and_then(LoadedDisk::take)
    }
}

/// Canonical identification result for an arcade `.zip` archive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RomIdentity {
    /// Canonical 40-hex SHA-1 ID for the parent set (compatibility DB key).
    pub id: String,
    /// Matched archive shortname (clone or parent).
    pub shortname: String,
    /// Canonical parent shortname.
    pub parent: String,
    /// Human-readable game description.
    pub description: String,
    /// Board driver identifier.
    pub driver_id: String,
}

fn stem_from_filename(name: &str) -> Option<String> {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let stem = base.strip_suffix(".zip").or_else(|| base.strip_suffix(".ZIP")).unwrap_or(base);
    if stem.is_empty() { None } else { Some(stem.to_ascii_lowercase()) }
}

fn entry_basename(name: &str) -> &str {
    name.rsplit(['/', '\\']).next().unwrap_or(name)
}

fn find_entry_by_crc(
    archive: &Archive<'_>,
    rom: &RomEntry,
    clone_subdir: Option<&str>,
) -> Option<usize> {
    if rom.crc32 == 0 {
        return None;
    }
    let entries = archive.entries();
    if let Some(sub) = clone_subdir {
        let prefix = format!("{sub}/");
        if let Some(idx) = entries.iter().position(|e| {
            !e.is_dir()
                && e.crc32() == rom.crc32
                && (rom.size == 0 || e.size() == rom.size as u64)
                && e.name().to_ascii_lowercase().starts_with(&prefix)
        }) {
            return Some(idx);
        }
    }
    entries.iter().position(|e| {
        !e.is_dir() && e.crc32() == rom.crc32 && (rom.size == 0 || e.size() == rom.size as u64)
    })
}

fn find_entry_by_name(
    archive: &Archive<'_>,
    rom: &RomEntry,
    clone_subdir: Option<&str>,
) -> Option<usize> {
    let entries = archive.entries();
    if let Some(sub) = clone_subdir {
        let wanted_sub = format!("{sub}/{}", rom.name);
        if let Some(idx) =
            entries.iter().position(|e| !e.is_dir() && e.name().eq_ignore_ascii_case(&wanted_sub))
        {
            return Some(idx);
        }
    }
    entries
        .iter()
        .position(|e| !e.is_dir() && entry_basename(e.name()).eq_ignore_ascii_case(rom.name))
}

fn find_entry_index(
    archive: &Archive<'_>,
    rom: &RomEntry,
    clone_subdir: Option<&str>,
) -> Option<usize> {
    find_entry_by_crc(archive, rom, clone_subdir)
        .or_else(|| find_entry_by_name(archive, rom, clone_subdir))
}

fn is_optional_pld_region(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower == "plds"
        || lower == "pld"
        || lower == "pals"
        || lower == "pal"
        || lower.ends_with("plds")
        || lower.ends_with("pals")
}

fn place_rom(region: &mut [u8], rom: &RomEntry, mut data: Vec<u8>) -> Result<(), String> {
    if rom.flags.contains(RomFlags::REVERSE) {
        reverse_bytes(&mut data);
    }
    if rom.flags.contains(RomFlags::SWAP_16) {
        swap_bytes_16(&mut data);
    }

    if rom.flags.contains(RomFlags::SKIP_1) {
        let end = rom
            .offset
            .checked_add(data.len().saturating_mul(2))
            .ok_or_else(|| format!("ROM '{}' interleaved offset overflow", rom.name))?;
        if end > region.len() + 1 {
            return Err(format!(
                "ROM '{}' (stride 2, {} bytes) exceeds region size {}",
                rom.name,
                data.len(),
                region.len()
            ));
        }
        for (i, &b) in data.iter().enumerate() {
            let pos = rom.offset + i * 2;
            if pos < region.len() {
                region[pos] = b;
            }
        }
        return Ok(());
    }

    if rom.flags.contains(RomFlags::SKIP_3) {
        for (i, &b) in data.iter().enumerate() {
            let pos = rom.offset + i * 4;
            if pos >= region.len() {
                return Err(format!(
                    "ROM '{}' (stride 4, {} bytes) exceeds region size {}",
                    rom.name,
                    data.len(),
                    region.len()
                ));
            }
            region[pos] = b;
        }
        return Ok(());
    }

    if rom.flags.contains(RomFlags::GROUP_2_SKIP_2) {
        for (i, pair) in data.as_chunks::<2>().0.iter().enumerate() {
            let pos = rom.offset + i * 4;
            if pos + 2 > region.len() {
                return Err(format!(
                    "ROM '{}' (word interleave, {} bytes) exceeds region size {}",
                    rom.name,
                    data.len(),
                    region.len()
                ));
            }
            region[pos] = pair[0];
            region[pos + 1] = pair[1];
        }
        return Ok(());
    }

    let copy_len = if rom.size > 0 { rom.size.min(data.len()) } else { data.len() };
    let end = rom
        .offset
        .checked_add(copy_len)
        .ok_or_else(|| format!("ROM '{}' offset overflow", rom.name))?;
    if end > region.len() {
        return Err(format!(
            "ROM '{}' ({copy_len} bytes at {:#X}) exceeds region size {:#X}",
            rom.name,
            rom.offset,
            region.len()
        ));
    }
    region[rom.offset..end].copy_from_slice(&data[..copy_len]);
    Ok(())
}

/// Loads all ROM regions declared by `desc` from `primary_zip`, lazily falling back
/// to parent and BIOS archives supplied by `source` for split sets.
///
/// # Errors
/// Returns a player-facing error if `primary_zip` is not a valid ZIP, any required
/// ROM is missing across primary/parent/BIOS archives, or a ROM fails CRC-32 or
/// region bounds checks.
pub fn load_rom_set(
    desc: &'static RomSetDesc,
    primary_zip: &[u8],
    source: &dyn RomSource,
) -> Result<LoadedRomSet, String> {
    let primary = Archive::open(primary_zip)?;
    let mut parent_bytes: Option<Vec<u8>> = None;
    let mut parent_loaded = false;
    let mut bios_bytes: Option<Vec<u8>> = None;
    let mut bios_loaded = false;

    let clone_sub = if desc.is_clone() { Some(desc.shortname) } else { None };
    let mut regions = BTreeMap::new();

    for reg_desc in desc.regions {
        let optional_region = is_optional_pld_region(reg_desc.name);
        let mut buf = vec![reg_desc.fill_byte; reg_desc.total_size];
        for rom in reg_desc.entries {
            if rom.flags.contains(RomFlags::FILL) {
                let end = rom.offset.saturating_add(rom.size).min(buf.len());
                if rom.offset < end {
                    buf[rom.offset..end].fill(reg_desc.fill_byte);
                }
                continue;
            }

            let limit = if rom.size > 0 {
                (rom.size as u64).max(MAX_ROM_ENTRY_BYTES)
            } else {
                MAX_ROM_ENTRY_BYTES
            };

            // Pass 1: exact CRC-32 + size match across [primary, parent, bios].
            // Handles split clones whose parent ROMs have different filenames with identical CRCs.
            if rom.crc32 != 0 {
                if let Some(idx) = find_entry_by_crc(&primary, rom, clone_sub) {
                    let data = primary.read_entry(idx, limit)?;
                    place_rom(&mut buf, rom, data)?;
                    continue;
                }
                if let Some(parent_name) = desc.parent {
                    if !parent_loaded {
                        parent_loaded = true;
                        parent_bytes = source.read_archive(&format!("{parent_name}.zip"));
                    }
                    if let Some(ref pbytes) = parent_bytes {
                        let parent_arch = Archive::open(pbytes)?;
                        if let Some(idx) = find_entry_by_crc(&parent_arch, rom, None) {
                            let data = parent_arch.read_entry(idx, limit)?;
                            place_rom(&mut buf, rom, data)?;
                            continue;
                        }
                    }
                }
                if let Some(bios_name) = desc.bios {
                    if !bios_loaded {
                        bios_loaded = true;
                        bios_bytes = source.read_archive(&format!("{bios_name}.zip"));
                    }
                    if let Some(ref bbytes) = bios_bytes {
                        let bios_arch = Archive::open(bbytes)?;
                        if let Some(idx) = find_entry_by_crc(&bios_arch, rom, None) {
                            let data = bios_arch.read_entry(idx, limit)?;
                            place_rom(&mut buf, rom, data)?;
                            continue;
                        }
                    }
                }
            }

            // Pass 2: filename match across [primary, parent, bios].
            if let Some(idx) = find_entry_by_name(&primary, rom, clone_sub) {
                let data = primary.read_entry(idx, limit)?;
                place_rom(&mut buf, rom, data)?;
                continue;
            }
            if let Some(parent_name) = desc.parent {
                if !parent_loaded {
                    parent_loaded = true;
                    parent_bytes = source.read_archive(&format!("{parent_name}.zip"));
                }
                if let Some(ref pbytes) = parent_bytes {
                    let parent_arch = Archive::open(pbytes)?;
                    if let Some(idx) = find_entry_by_name(&parent_arch, rom, None) {
                        let data = parent_arch.read_entry(idx, limit)?;
                        place_rom(&mut buf, rom, data)?;
                        continue;
                    }
                }
            }
            if let Some(bios_name) = desc.bios {
                if !bios_loaded {
                    bios_loaded = true;
                    bios_bytes = source.read_archive(&format!("{bios_name}.zip"));
                }
                if let Some(ref bbytes) = bios_bytes {
                    let bios_arch = Archive::open(bbytes)?;
                    if let Some(idx) = find_entry_by_name(&bios_arch, rom, None) {
                        let data = bios_arch.read_entry(idx, limit)?;
                        place_rom(&mut buf, rom, data)?;
                        continue;
                    }
                }
            }

            if optional_region
                || rom.flags.contains(RomFlags::OPTIONAL)
                || rom.flags.contains(RomFlags::NO_DUMP)
            {
                continue;
            }

            let hint = match (desc.parent, desc.bios) {
                (Some(p), _) => {
                    format!(" (if this is a split clone, place '{p}.zip' in the same folder)")
                }
                (None, Some(b)) if rom.flags.contains(RomFlags::BIOS) => {
                    format!(" (place '{b}.zip' in the same folder)")
                }
                _ => String::new(),
            };
            return Err(format!(
                "missing ROM '{}' (CRC {:08x}) for '{}' in region '{}'{hint}",
                rom.name, rom.crc32, desc.shortname, reg_desc.name
            ));
        }
        regions.insert(reg_desc.name.to_owned(), buf);
    }

    Ok(LoadedRomSet {
        desc,
        canonical_id: canonical_parent_id(desc.canonical_parent()),
        regions,
        disks: Vec::new(),
    })
}

/// Identifies a `.zip` ROM archive against `catalog` by filename stem and/or CRC-32 overlap.
///
/// Known parent and clone sets return the parent set's canonical 40-hex ID so
/// compatibility tracking stays grouped by parent set while preserving the exact
/// matched clone shortname in [`RomIdentity::shortname`].
///
/// # Errors
/// Returns an error if `zip_bytes` is not a valid ZIP archive or matches no
/// supported ROM set in `catalog`.
pub fn identify_bytes(
    zip_bytes: &[u8],
    filename_hint: Option<&str>,
    catalog: &[&'static RomSetDesc],
) -> Result<(&'static RomSetDesc, RomIdentity), String> {
    let archive = Archive::open(zip_bytes)?;

    // 1. Direct shortname match from filename stem (fast path for split/merged/non-merged zips).
    //    MAME renames revisions between versions (0.276's `aburner` is 0.289's `aburner131`), so a
    //    named set that lacks some of its own ROMs gives way to a set of the same game that the
    //    archive holds completely.
    if let Some(stem) = filename_hint.and_then(stem_from_filename)
        && let Some(&desc) = catalog.iter().find(|d| d.shortname.eq_ignore_ascii_case(&stem))
    {
        if missing_required(&archive, desc) > 0
            && let Some(&other) = catalog.iter().find(|d| {
                d.shortname != desc.shortname
                    && d.canonical_parent() == desc.canonical_parent()
                    && missing_required(&archive, d) == 0
            })
        {
            return Ok((other, identity_for(other)));
        }
        return Ok((desc, identity_for(desc)));
    }

    // 2. Content-based match by entry CRC-32 and entry filenames (handles renamed zips).
    let mut best: Option<(&'static RomSetDesc, usize)> = None;
    for &desc in catalog {
        let mut matched = 0usize;
        let mut required = 0usize;
        for region in desc.regions {
            for rom in region.entries {
                if rom.flags.contains(RomFlags::FILL) || rom.flags.contains(RomFlags::OPTIONAL) {
                    continue;
                }
                required += 1;
                if find_entry_index(&archive, rom, None).is_some() {
                    matched += 1;
                }
            }
        }
        if required > 0 && matched > 0 {
            let better = match best {
                None => true,
                Some((prev, prev_hits)) => {
                    matched > prev_hits
                        || (matched == prev_hits && !desc.is_clone() && prev.is_clone())
                }
            };
            if better {
                best = Some((desc, matched));
            }
        }
    }

    if let Some((desc, _)) = best {
        return Ok((desc, identity_for(desc)));
    }

    // Compute a deterministic manifest hash for clear diagnostics.
    let mut manifest = String::new();
    let mut rows: Vec<(String, u32, u64)> = archive
        .entries()
        .iter()
        .filter(|e| !e.is_dir())
        .map(|e| (e.name().to_ascii_lowercase(), e.crc32(), e.size()))
        .collect();
    rows.sort();
    for (name, crc, size) in rows {
        manifest.push_str(&format!("{name}:{crc:08x}:{size}\n"));
    }
    let sig = &sha1_hex(manifest.as_bytes())[..8];
    let label = filename_hint.unwrap_or("archive");
    Err(format!("unsupported arcade ROM set '{label}' (manifest {sig})"))
}

/// Identifies an arcade `.zip` file on disk against `catalog`.
///
/// # Errors
/// Returns an error if the file cannot be read or matches no supported ROM set.
#[cfg(not(target_family = "wasm"))]
pub fn identify_path(
    path: &Path,
    catalog: &[&'static RomSetDesc],
) -> Result<(&'static RomSetDesc, RomIdentity), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let hint = path.file_name().and_then(|n| n.to_str());
    identify_bytes(&bytes, hint, catalog)
}

/// Lists the entries of a `.zip` on disk from its central directory alone, without reading or
/// decompressing its contents.
///
/// # Errors
/// Returns an error if the file cannot be opened or is not a valid ZIP archive.
#[cfg(not(target_family = "wasm"))]
pub fn read_zip_directory(path: &Path) -> Result<Vec<forge_zip::Entry>, String> {
    let file =
        std::fs::File::open(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    forge_zip::read_directory(&mut std::io::BufReader::new(file))
}

/// How many of `desc`'s required ROMs (not optional, not fill) `archive` lacks.
fn missing_required(archive: &Archive<'_>, desc: &RomSetDesc) -> usize {
    desc.regions
        .iter()
        .flat_map(|region| region.entries)
        .filter(|rom| {
            !rom.flags.contains(RomFlags::FILL)
                && !rom.flags.contains(RomFlags::OPTIONAL)
                && !rom.flags.contains(RomFlags::NO_DUMP)
        })
        .filter(|rom| find_entry_index(archive, rom, None).is_none())
        .count()
}

fn identity_for(desc: &'static RomSetDesc) -> RomIdentity {
    RomIdentity {
        id: canonical_parent_id(desc.canonical_parent()),
        shortname: desc.shortname.to_owned(),
        parent: desc.canonical_parent().to_owned(),
        description: desc.description.to_owned(),
        driver_id: desc.driver_id.to_owned(),
    }
}

/// Builds a valid uncompressed (method 0) ZIP archive from `(filename, bytes)` pairs.
///
/// Used by unit tests and developer tooling to package synthetic test ROM sets with
/// zero external archive dependencies.
#[must_use]
pub fn build_stored_zip(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();

    for &(name, data) in files {
        let offset = out.len() as u32;
        let crc = crate::hash::crc32(data);
        let len = data.len() as u32;
        let nlen = name.len() as u16;

        out.extend_from_slice(&0x0403_4B50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&nlen.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);

        central.extend_from_slice(&0x0201_4B50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&len.to_le_bytes());
        central.extend_from_slice(&len.to_le_bytes());
        central.extend_from_slice(&nlen.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }

    let cd_offset = out.len() as u32;
    let cd_size = central.len() as u32;
    let count = files.len() as u16;
    out.extend_from_slice(&central);

    out.extend_from_slice(&0x0605_4B50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Orientation, RomRegionDesc, ScreenSpec};

    fn make_stored_zip(files: &[(&str, &[u8])]) -> Vec<u8> {
        build_stored_zip(files)
    }

    const PARENT_DATA: &[u8] = b"ABCD";
    const CLONE_DATA: &[u8] = b"WXYZ";
    const BIOS_DATA: &[u8] = b"BIOS";

    static CLONE_REGIONS: [RomRegionDesc; 2] = [
        RomRegionDesc {
            name: "maincpu",
            total_size: 8,
            fill_byte: 0xFF,
            entries: &[
                RomEntry {
                    name: "clone.bin",
                    size: 4,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::SWAP_16,
                },
                RomEntry {
                    name: "shared.bin",
                    size: 4,
                    crc32: 0,
                    offset: 4,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "bios",
            total_size: 4,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "sys.bios",
                size: 4,
                crc32: 0,
                offset: 0,
                flags: RomFlags::BIOS,
            }],
        },
    ];

    static CLONE_DESC: RomSetDesc = RomSetDesc {
        shortname: "game_clone",
        parent: Some("game_parent"),
        bios: Some("sysbios"),
        description: "Test Game (Clone)",
        year: "1985",
        manufacturer: "Test",
        driver_id: "test",
        screen: ScreenSpec {
            width: 320,
            height: 224,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: &CLONE_REGIONS,
    };

    fn revision_desc(
        shortname: &'static str,
        parent: Option<&'static str>,
        regions: &'static [RomRegionDesc],
    ) -> RomSetDesc {
        RomSetDesc {
            shortname,
            parent,
            bios: None,
            description: "Test Game",
            year: "1987",
            manufacturer: "Test",
            driver_id: "test",
            screen: ScreenSpec {
                width: 320,
                height: 224,
                refresh_hz: 60.0,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 3,
            uses_pointer: false,
            uses_analog: false,
            regions,
        }
    }

    static NEW_REGIONS: [RomRegionDesc; 1] = [RomRegionDesc {
        name: "maincpu",
        total_size: 4,
        fill_byte: 0,
        entries: &[RomEntry {
            name: "new.bin",
            size: 4,
            crc32: 0,
            offset: 0,
            flags: RomFlags::NONE,
        }],
    }];
    static OLD_REGIONS: [RomRegionDesc; 1] = [RomRegionDesc {
        name: "maincpu",
        total_size: 4,
        fill_byte: 0,
        entries: &[RomEntry {
            name: "old.bin",
            size: 4,
            crc32: 0,
            offset: 0,
            flags: RomFlags::NONE,
        }],
    }];

    #[test]
    fn a_zip_named_for_one_revision_but_holding_another_is_identified_by_its_contents() {
        let new = Box::leak(Box::new(revision_desc("game", None, &NEW_REGIONS)));
        let old = Box::leak(Box::new(revision_desc("game131", Some("game"), &OLD_REGIONS)));
        let catalog: [&'static RomSetDesc; 2] = [new, old];
        let older_zip = make_stored_zip(&[("old.bin", b"OLD1")]);
        assert_eq!(
            identify_bytes(&older_zip, Some("game.zip"), &catalog).unwrap().0.shortname,
            "game131"
        );
        let newer_zip = make_stored_zip(&[("new.bin", b"NEW1")]);
        assert_eq!(
            identify_bytes(&newer_zip, Some("game.zip"), &catalog).unwrap().0.shortname,
            "game"
        );
        let merged_zip = make_stored_zip(&[("new.bin", b"NEW1"), ("old.bin", b"OLD1")]);
        assert_eq!(
            identify_bytes(&merged_zip, Some("game.zip"), &catalog).unwrap().0.shortname,
            "game"
        );
    }

    #[test]
    fn split_clone_resolves_parent_and_bios_archives_and_swaps_16_bit_words() {
        let clone_zip = make_stored_zip(&[("clone.bin", CLONE_DATA)]);
        let parent_zip = make_stored_zip(&[("shared.bin", PARENT_DATA)]);
        let bios_zip = make_stored_zip(&[("sys.bios", BIOS_DATA)]);

        let mut source = MemoryRomSource::new();
        source.insert("game_parent.zip", parent_zip);
        source.insert("sysbios.zip", bios_zip);

        let loaded = load_rom_set(&CLONE_DESC, &clone_zip, &source).unwrap();
        assert_eq!(loaded.canonical_id, canonical_parent_id("game_parent"));
        assert_eq!(loaded.region("maincpu").unwrap(), b"XWZYA\x42\x43\x44");
        assert_eq!(loaded.region("bios").unwrap(), b"BIOS");
    }

    #[test]
    fn identify_maps_clone_to_parent_canonical_id() {
        let clone_zip = make_stored_zip(&[("clone.bin", CLONE_DATA)]);
        let catalog = [&CLONE_DESC];
        let (desc, id) = identify_bytes(&clone_zip, Some("game_clone.zip"), &catalog).unwrap();
        assert_eq!(desc.shortname, "game_clone");
        assert_eq!(id.parent, "game_parent");
        assert_eq!(id.id, canonical_parent_id("game_parent"));
    }

    #[test]
    fn split_clone_matches_renamed_parent_rom_by_crc_and_skips_pld_and_optional_bios() {
        static RENAMED_REGIONS: [RomRegionDesc; 3] = [
            RomRegionDesc {
                name: "maincpu",
                total_size: 4,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "pacman.6e",
                    size: 4,
                    crc32: 0xDB17_20A5, // crc32(b"ABCD")
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "bboardplds",
                total_size: 8,
                fill_byte: 0xAA,
                entries: &[RomEntry {
                    name: "buf1.jed",
                    size: 8,
                    crc32: 0xDEAD_BEEF,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "bios",
                total_size: 4,
                fill_byte: 0x55,
                entries: &[RomEntry {
                    name: "sp-s2.sp1",
                    size: 4,
                    crc32: 0x1234_5678,
                    offset: 0,
                    flags: RomFlags::BIOS_OPTIONAL,
                }],
            },
        ];
        static RENAMED_CLONE: RomSetDesc = RomSetDesc {
            shortname: "pacman",
            parent: Some("puckman"),
            bios: Some("neogeo"),
            description: "Pac-Man (Split Clone Test)",
            year: "1980",
            manufacturer: "Namco",
            driver_id: "pacman",
            screen: ScreenSpec {
                width: 288,
                height: 224,
                refresh_hz: 60.6061,
                orientation: Orientation::Rotate90,
            },
            players: 2,
            buttons: 0,
            uses_pointer: false,
            uses_analog: false,
            regions: &RENAMED_REGIONS,
        };

        assert_eq!(crate::crc32(b"ABCD"), 0xDB17_20A5);
        let clone_zip = make_stored_zip(&[("dummy.bin", b"0000")]);
        // Parent zip holds the ROM under a completely different filename ("pm1_prg1.6e") with matching CRC32 + size.
        let parent_zip = make_stored_zip(&[("pm1_prg1.6e", b"ABCD")]);
        let mut source = MemoryRomSource::new();
        source.insert("puckman.zip", parent_zip);

        // No neogeo.zip present, no PLD present: both optional BIOS and PLD region are skipped cleanly.
        let loaded = load_rom_set(&RENAMED_CLONE, &clone_zip, &source).unwrap();
        assert_eq!(loaded.region("maincpu").unwrap(), b"ABCD");
        assert_eq!(loaded.region("bboardplds").unwrap(), &[0xAA; 8]);
        assert_eq!(loaded.region("bios").unwrap(), &[0x55; 4]);
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn a_folder_opens_a_disk_in_a_sets_folder_in_any_case_and_nothing_outside_it() {
        use std::io::Read;
        let dir = std::env::temp_dir().join(format!("cab-rom-disk-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Roms/KINST")).unwrap();
        std::fs::write(dir.join("Roms/KINST/Kinst.chd"), b"disk").unwrap();
        let source = DirRomSource::new(dir.join("Roms"));
        let mut text = String::new();
        source.open_disk("kinst/kinst.chd").unwrap().read_to_string(&mut text).unwrap();
        assert_eq!(text, "disk");
        assert!(source.open_disk("kinst").is_none(), "a folder is not a disk");
        assert!(source.open_disk("kinst/other.chd").is_none());
        assert!(source.open_disk("../Roms/KINST/Kinst.chd").is_none());
        assert!(source.open_disk("").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
