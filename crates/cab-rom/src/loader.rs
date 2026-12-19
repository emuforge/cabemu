//! Split, merged, and non-merged `.zip` archive loading and ROM set identification: the sources
//! of archives, the loaded set, and the entry points over [`crate::resolve`].

use std::collections::BTreeMap;
#[cfg(not(target_family = "wasm"))]
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use forge_zip::{Archive, Entry};

use crate::disks::{DiskSource, LoadedDisk};
use crate::index::RomIndex;
use crate::resolve::{Catalog, plan_one, rank_sets};
use crate::transform::{reverse_bytes, swap_bytes_16};
use crate::{RomEntry, RomFlags, RomSetDesc};

/// Upper bound enforced per decompressed ROM entry (128 MiB).
pub(crate) const MAX_ROM_ENTRY_BYTES: u64 = 128 * 1024 * 1024;

/// Supplies the archives next to the one being loaded (its parent's, its BIOS's, and any other
/// that holds one of its ROMs), and the set's disks.
pub trait RomSource {
    /// Reads a sibling archive by filename (for example `"pacman.zip"` or `"neogeo.zip"`).
    fn read_archive(&self, filename: &str) -> Option<Vec<u8>>;

    /// Opens a disk image by its path under the folder of the set's `.zip`, such as
    /// `"kinst/kinst.chd"`, to be read in place. Each part of the path may match in any case.
    fn open_disk(&self, _path: &str) -> Option<Box<dyn DiskSource>> {
        None
    }

    /// The entries of a sibling archive, from its central directory. By default the archive is
    /// read whole; a source that can seek reads only its directory.
    fn archive_entries(&self, filename: &str) -> Option<Vec<Entry>> {
        let bytes = self.read_archive(filename)?;
        Archive::open(&bytes).ok().map(|a| a.entries().to_vec())
    }

    /// Reads one entry of a sibling archive that [`Self::archive_entries`] or
    /// [`Self::rom_index`] listed, or `None` when the source cannot read one entry alone (the
    /// archive is then read whole with [`Self::read_archive`]).
    fn read_entry(
        &self,
        _filename: &str,
        _entry: &Entry,
        _max: u64,
    ) -> Option<Result<Vec<u8>, String>> {
        None
    }

    /// Every archive the source can reach, by its ROMs' CRC-32 and size, so that a ROM is found
    /// in whichever archive holds it; `None` (the default) when the source cannot look through
    /// its files.
    fn rom_index(&self) -> Option<Arc<RomIndex>> {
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

/// An in-memory [`RomSource`] holding named `.zip` byte slices and disk images (WebAssembly
/// mounts, tests). Every archive it holds is in its [`RomSource::rom_index`].
#[derive(Clone, Debug, Default)]
pub struct MemoryRomSource {
    archives: Vec<(String, Vec<u8>)>,
    disks: Vec<(String, Arc<[u8]>)>,
    index: OnceLock<Arc<RomIndex>>,
}

impl MemoryRomSource {
    /// Creates a new empty in-memory archive source.
    #[must_use]
    pub const fn new() -> Self {
        Self { archives: Vec::new(), disks: Vec::new(), index: OnceLock::new() }
    }

    /// Inserts an archive under `filename` (matched case-insensitively).
    pub fn insert(&mut self, filename: impl Into<String>, bytes: Vec<u8>) {
        self.archives.push((filename.into(), bytes));
        self.index = OnceLock::new();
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

    fn archive_entries(&self, filename: &str) -> Option<Vec<Entry>> {
        let (_, bytes) =
            self.archives.iter().find(|(name, _)| name.eq_ignore_ascii_case(filename))?;
        Archive::open(bytes).ok().map(|a| a.entries().to_vec())
    }

    fn read_entry(
        &self,
        filename: &str,
        entry: &Entry,
        max: u64,
    ) -> Option<Result<Vec<u8>, String>> {
        let (_, bytes) =
            self.archives.iter().find(|(name, _)| name.eq_ignore_ascii_case(filename))?;
        let mut file = std::io::Cursor::new(bytes.as_slice());
        Some(forge_zip::read_entry_from(&mut file, entry, max))
    }

    fn rom_index(&self) -> Option<Arc<RomIndex>> {
        let index = self.index.get_or_init(|| {
            Arc::new(RomIndex::from_memory(
                self.archives.iter().map(|(name, bytes)| (name.as_str(), bytes.as_slice())),
            ))
        });
        Some(Arc::clone(index))
    }
}

/// Adapts any lookup closure into a [`RomSource`].
pub struct FnRomSource<F>(pub F);

impl<F: Fn(&str) -> Option<Vec<u8>>> RomSource for FnRomSource<F> {
    fn read_archive(&self, filename: &str) -> Option<Vec<u8>> {
        (self.0)(filename)
    }
}

/// Reads the archives of a folder on a native filesystem, a directory or one entry at a time,
/// finds any ROM in any of them through the folder's index ([`crate::folder_index`]), and opens
/// disks in its sub-folders.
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

    /// The file `filename` in the folder, matched in any case.
    fn find(&self, filename: &str) -> Option<PathBuf> {
        if filename.is_empty() || filename.contains("..") || filename.contains(['/', '\\']) {
            return None;
        }
        let direct = self.dir.join(filename);
        if direct.is_file() {
            return Some(direct);
        }
        std::fs::read_dir(&self.dir)
            .ok()?
            .flatten()
            .find(|entry| {
                entry.file_name().to_string_lossy().eq_ignore_ascii_case(filename)
                    && entry.path().is_file()
            })
            .map(|entry| entry.path())
    }
}

#[cfg(not(target_family = "wasm"))]
impl RomSource for DirRomSource {
    fn read_archive(&self, filename: &str) -> Option<Vec<u8>> {
        std::fs::read(self.find(filename)?).ok()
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

    fn archive_entries(&self, filename: &str) -> Option<Vec<Entry>> {
        read_zip_directory(&self.find(filename)?).ok()
    }

    fn read_entry(
        &self,
        filename: &str,
        entry: &Entry,
        max: u64,
    ) -> Option<Result<Vec<u8>, String>> {
        let file = std::fs::File::open(self.find(filename)?).ok()?;
        Some(forge_zip::read_entry_from(&mut std::io::BufReader::new(file), entry, max))
    }

    fn rom_index(&self) -> Option<Arc<RomIndex>> {
        Some(crate::index::folder_index(&self.dir))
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
    warnings: Vec<String>,
    borrowed: Vec<String>,
    pub(crate) modified: Option<String>,
}

impl LoadedRomSet {
    pub(crate) fn new(
        desc: &'static RomSetDesc,
        canonical_id: String,
        regions: BTreeMap<String, Vec<u8>>,
        warnings: Vec<String>,
        borrowed: Vec<String>,
    ) -> Self {
        Self { desc, canonical_id, regions, disks: Vec::new(), warnings, borrowed, modified: None }
    }

    /// The ROMs whose copy differs from the dump the set lists (the set still loaded).
    #[must_use]
    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    /// What it is a modified version of, and how many ROMs differ, when it is one (a hack).
    #[must_use]
    pub fn modified(&self) -> Option<&str> {
        self.modified.as_deref()
    }

    /// The archives, besides the set's own, its parent's and its BIOS's, that ROMs were read from.
    #[must_use]
    pub fn borrowed(&self) -> &[String] {
        &self.borrowed
    }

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
    /// Matched archive shortname (clone, revision or parent).
    pub shortname: String,
    /// Canonical parent shortname.
    pub parent: String,
    /// Human-readable game description.
    pub description: String,
    /// Board driver identifier.
    pub driver_id: String,
}

/// Whether a region holds PLDs (logic chips), which the boards do not read: a set loads without
/// them.
pub fn is_pld_region(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower == "plds"
        || lower == "pld"
        || lower == "pals"
        || lower == "pal"
        || lower.ends_with("plds")
        || lower.ends_with("pals")
}

pub(crate) fn place_rom(
    region: &mut [u8],
    rom: &RomEntry,
    mut data: Vec<u8>,
) -> Result<(), String> {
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

/// Loads the regions of the set `desc` from `primary_zip`, finding each ROM by CRC-32 and size,
/// then by name, in the archive, its parent's and BIOS's archives through `source`, then in any
/// archive `source` reaches.
///
/// # Errors
/// Returns a player-facing error if `primary_zip` is not a valid ZIP, a required ROM is found in
/// no archive (all of them are named), or a ROM fails its CRC-32 or region bounds.
pub fn load_rom_set(
    desc: &'static RomSetDesc,
    primary_zip: &[u8],
    source: &dyn RomSource,
) -> Result<LoadedRomSet, String> {
    plan_one(desc, primary_zip, source)?.load(primary_zip, source)
}

/// Identifies a `.zip` ROM archive against `catalog` by its contents, its name breaking ties
/// ([`crate::rank_sets`], with no other archives). Known parent and clone sets return the
/// parent set's canonical 40-hex ID, so that compatibility stays grouped by parent set, and
/// the matched set's own name in [`RomIdentity::shortname`].
///
/// # Errors
/// Returns an error if `zip_bytes` is not a valid ZIP archive or matches no supported ROM set.
pub fn identify_bytes(
    zip_bytes: &[u8],
    filename_hint: Option<&str>,
    catalog: &[&'static RomSetDesc],
) -> Result<(&'static RomSetDesc, RomIdentity), String> {
    identify_in(zip_bytes, filename_hint, &Catalog::of_sets(catalog), &EmptyRomSource)
}

/// Identifies a `.zip` against `catalog`, reaching the archives of `source`: the best plan of
/// [`crate::rank_sets`], complete or not.
///
/// # Errors
/// Returns an error if `zip_bytes` is not a valid ZIP archive or matches no supported ROM set.
pub fn identify_in(
    zip_bytes: &[u8],
    filename_hint: Option<&str>,
    catalog: &Catalog<'_>,
    source: &dyn RomSource,
) -> Result<(&'static RomSetDesc, RomIdentity), String> {
    let plans = rank_sets(zip_bytes, filename_hint, catalog, source)?;
    let best = &plans[0];
    Ok((best.desc(), best.identity().clone()))
}

/// Identifies an arcade `.zip` file on disk against `catalog`, with the archives of its folder.
///
/// # Errors
/// Returns an error if the file cannot be read or matches no supported ROM set.
#[cfg(not(target_family = "wasm"))]
pub fn identify_path(
    path: &Path,
    catalog: &Catalog<'_>,
) -> Result<(&'static RomSetDesc, RomIdentity), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let hint = path.file_name().and_then(|n| n.to_str());
    let source = DirRomSource::new(path.parent().unwrap_or_else(|| Path::new(".")));
    identify_in(&bytes, hint, catalog, &source)
}

/// Lists the entries of a `.zip` on disk from its central directory alone, without reading or
/// decompressing its contents.
///
/// # Errors
/// Returns an error if the file cannot be opened or is not a valid ZIP archive.
#[cfg(not(target_family = "wasm"))]
pub fn read_zip_directory(path: &Path) -> Result<Vec<Entry>, String> {
    let file =
        std::fs::File::open(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    forge_zip::read_directory(&mut std::io::BufReader::new(file))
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
    use crate::{Orientation, RomRegionDesc, ScreenSpec, canonical_parent_id};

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
