//! **Disks in a set**: the hard disks and CDs that MAME's sets list with `DISK_IMAGE` and
//! `DISK_IMAGE_READONLY`, as CHD files. A set's disks are found in a folder named after the set
//! next to its `.zip`, `<shortname>/<disk>.chd`, and for a clone in its parent's folder after
//! that, `<parent>/<disk>.chd`. MAME's own sets are laid out so.
//!
//! The core never opens a file: a [`RomSource`] opens each disk by its path under the folder of
//! the set's `.zip`, and the board is given the opened reader ([`LoadedRomSet::take_disk`]).
//! Disks are never written; a board that has a drive the game writes keeps the writes itself.

use std::io::{Seek, SeekFrom};
use std::sync::{Arc, Mutex, PoisonError};

use forge_disc::ChdHeader;

use crate::{LoadedRomSet, RomSetDesc, RomSource};

/// Where a disk's bytes are read from: opened by the front end, read and moved within.
pub use forge_disc::Source as DiskSource;

/// What a set's listing says of a disk.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DiskFlags(pub u8);

impl DiskFlags {
    /// A disk the set needs, which the game may write (MAME's `DISK_IMAGE`).
    pub const NONE: Self = Self(0);
    /// The game only reads it (MAME's `DISK_IMAGE_READONLY`).
    pub const READONLY: Self = Self(1 << 0);
    /// The game runs without it: its board has another way (such as flash that is in the set).
    pub const OPTIONAL: Self = Self(1 << 1);
    /// No dump of it is known (MAME's `NO_DUMP`): it is never asked for.
    pub const NO_DUMP: Self = Self(1 << 2);

    /// Combines two flag sets.
    #[must_use]
    pub const fn with(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Whether every flag of `other` is set.
    #[must_use]
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

/// One disk of a set, as MAME's set lists it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiskDesc {
    /// The board's name for it: MAME's `DISK_REGION` tag without the board's own prefix (such as
    /// `"ata:0:hdd"` or `"cdrom"`). The board asks for it by this name.
    pub region: &'static str,
    /// Its file's name without `.chd` (such as `"kinst"` or `"cdp-00146"`).
    pub name: &'static str,
    /// The SHA-1 that MAME lists, in lowercase hex: the CHD header's SHA-1 of its data and
    /// metadata. Empty for [`DiskFlags::NO_DUMP`].
    pub sha1: &'static str,
    /// What the listing says of it.
    pub flags: DiskFlags,
}

impl DiskDesc {
    /// Its file's name, `<name>.chd`.
    #[must_use]
    pub fn file_name(&self) -> String {
        format!("{}.chd", self.name)
    }

    /// Whether a set can be loaded without it.
    #[must_use]
    pub const fn optional(&self) -> bool {
        self.flags.contains(DiskFlags::OPTIONAL) || self.flags.contains(DiskFlags::NO_DUMP)
    }
}

/// The disks of one set, by its shortname. A clone that has no list of its own has its parent's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetDisks {
    /// The set's shortname.
    pub shortname: &'static str,
    /// Its disks, in the order its listing has them.
    pub disks: &'static [DiskDesc],
}

/// The disks of `desc` in `table`: its own list, else its parent's, else none.
#[must_use]
pub fn disks_for(desc: &RomSetDesc, table: &[&'static SetDisks]) -> &'static [DiskDesc] {
    let find = |name: &str| table.iter().find(|set| set.shortname.eq_ignore_ascii_case(name));
    find(desc.shortname).or_else(|| desc.parent.and_then(find)).map_or(&[], |set| set.disks)
}

/// The paths, under the folder of the set's `.zip`, where `disk` is looked for, in order.
#[must_use]
pub fn disk_paths(desc: &RomSetDesc, disk: &DiskDesc) -> Vec<String> {
    let file = disk.file_name();
    let mut paths = vec![format!("{}/{file}", desc.shortname)];
    if let Some(parent) = desc.parent {
        paths.push(format!("{parent}/{file}"));
    }
    paths
}

/// What was found for one disk of a set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiskCheck {
    /// The disk the set lists.
    pub desc: &'static DiskDesc,
    /// Where it was found, under the folder of the set's `.zip`, if it was.
    pub path: Option<String>,
    /// The SHA-1 of what was found, from its CHD header.
    pub found_sha1: Option<String>,
    /// What is wrong with what was found, in words for the player.
    pub problem: Option<String>,
}

impl DiskCheck {
    /// Whether the disk was found and is the one the set lists.
    #[must_use]
    pub fn is_good(&self) -> bool {
        self.path.is_some() && self.problem.is_none()
    }
}

/// A disk found for a set, opened and checked.
struct Found {
    path: String,
    sha1: String,
    source: Box<dyn DiskSource>,
}

/// Opens each place `disk` may be, and keeps the first that has the listed SHA-1, else the first
/// that is a CHD at all (MAME runs a disk whose SHA-1 differs too, and says so).
fn find(
    desc: &RomSetDesc,
    disk: &DiskDesc,
    source: &dyn RomSource,
) -> (Option<Found>, Option<String>) {
    let mut fallback: Option<Found> = None;
    let mut why = None;
    for path in disk_paths(desc, disk) {
        let Some(mut opened) = source.open_disk(&path) else {
            continue;
        };
        let header = ChdHeader::read(&mut opened);
        if opened.seek(SeekFrom::Start(0)).is_err() {
            continue;
        }
        match header {
            Ok(header) => {
                let sha1 = header.sha1_hex();
                let found = Found { path, sha1, source: opened };
                if disk.sha1.is_empty() || found.sha1.eq_ignore_ascii_case(disk.sha1) {
                    return (Some(found), None);
                }
                if fallback.is_none() {
                    fallback = Some(found);
                }
            }
            Err(e) => {
                why.get_or_insert(format!("{path}: {e}"));
            }
        }
    }
    let problem = match &fallback {
        Some(found) => Some(format!(
            "{} is not the disk the set lists (SHA-1 {}, the set lists {})",
            found.path, found.sha1, disk.sha1
        )),
        None => why,
    };
    (fallback, problem)
}

/// Looks for every disk of `desc` and says what was found, without keeping any open.
#[must_use]
pub fn check_disks(
    desc: &RomSetDesc,
    disks: &'static [DiskDesc],
    source: &dyn RomSource,
) -> Vec<DiskCheck> {
    disks
        .iter()
        .map(|disk| {
            if disk.flags.contains(DiskFlags::NO_DUMP) {
                return DiskCheck { desc: disk, path: None, found_sha1: None, problem: None };
            }
            let (found, problem) = find(desc, disk, source);
            DiskCheck {
                desc: disk,
                path: found.as_ref().map(|found| found.path.clone()),
                found_sha1: found.map(|found| found.sha1),
                problem,
            }
        })
        .collect()
}

/// The words for a disk that is not there.
#[must_use]
pub fn missing_disk_message(desc: &RomSetDesc, disk: &DiskDesc) -> String {
    let folder = desc.parent.map_or_else(
        || format!("'{}'", desc.shortname),
        |parent| format!("'{}' or '{parent}'", desc.shortname),
    );
    format!(
        "missing disk '{}' (SHA-1 {}) for '{}': it goes in a folder named {folder} next to '{}.zip'",
        disk.file_name(),
        disk.sha1,
        desc.shortname,
        desc.shortname
    )
}

/// A disk of a loaded set: where it was found, and its reader until the board takes it.
#[derive(Clone)]
pub struct LoadedDisk {
    /// The disk the set lists.
    pub desc: &'static DiskDesc,
    /// Where it was found, under the folder of the set's `.zip`.
    pub path: String,
    /// The SHA-1 of what was found, from its CHD header.
    pub sha1: String,
    source: Arc<Mutex<Option<Box<dyn DiskSource>>>>,
}

impl std::fmt::Debug for LoadedDisk {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LoadedDisk")
            .field("region", &self.desc.region)
            .field("path", &self.path)
            .field("sha1", &self.sha1)
            .finish_non_exhaustive()
    }
}

impl LoadedDisk {
    /// Whether it is the disk the set lists.
    #[must_use]
    pub fn sha1_matches(&self) -> bool {
        self.desc.sha1.is_empty() || self.sha1.eq_ignore_ascii_case(self.desc.sha1)
    }

    pub(crate) fn take(&self) -> Option<Box<dyn DiskSource>> {
        self.source.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}

/// Finds and opens every disk of `loaded`'s set, from `disks` (its listing, [`disks_for`]).
///
/// # Errors
///
/// When a disk that the set needs is not found, in words that say where it goes.
pub fn attach_disks(
    loaded: &mut LoadedRomSet,
    disks: &'static [DiskDesc],
    source: &dyn RomSource,
) -> Result<(), String> {
    let desc = loaded.desc;
    for disk in disks {
        if disk.flags.contains(DiskFlags::NO_DUMP) {
            continue;
        }
        match find(desc, disk, source) {
            (Some(found), _) => loaded.disks.push(LoadedDisk {
                desc: disk,
                path: found.path,
                sha1: found.sha1,
                source: Arc::new(Mutex::new(Some(found.source))),
            }),
            (None, why) if !disk.optional() => {
                let missing = missing_disk_message(desc, disk);
                return Err(why.map_or(missing.clone(), |why| format!("{missing} ({why})")));
            }
            (None, _) => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        MemoryRomSource, Orientation, RomEntry, RomFlags, RomRegionDesc, ScreenSpec,
        build_stored_zip, load_rom_set,
    };
    use std::io::Read;

    static REGIONS: [RomRegionDesc; 1] = [RomRegionDesc {
        name: "maincpu",
        total_size: 4,
        fill_byte: 0,
        entries: &[RomEntry { name: "a.bin", size: 4, crc32: 0, offset: 0, flags: RomFlags::NONE }],
    }];

    fn set(shortname: &'static str, parent: Option<&'static str>) -> RomSetDesc {
        RomSetDesc {
            shortname,
            parent,
            bios: None,
            description: "Disk Test",
            year: "1994",
            manufacturer: "Test",
            driver_id: "test",
            screen: ScreenSpec {
                width: 320,
                height: 240,
                refresh_hz: 60.0,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 6,
            uses_pointer: false,
            uses_analog: false,
            regions: &REGIONS,
        }
    }

    static PARENT: std::sync::LazyLock<RomSetDesc> = std::sync::LazyLock::new(|| set("game", None));
    static CLONE: std::sync::LazyLock<RomSetDesc> =
        std::sync::LazyLock::new(|| set("gamea", Some("game")));

    /// A CHD header (version 5) with this SHA-1, and some bytes after it.
    fn chd_with_sha1(sha1: &str) -> Vec<u8> {
        let mut bytes = vec![0u8; 124];
        bytes[..8].copy_from_slice(b"MComprHD");
        bytes[8..12].copy_from_slice(&124u32.to_be_bytes());
        bytes[12..16].copy_from_slice(&5u32.to_be_bytes());
        bytes[56..60].copy_from_slice(&4096u32.to_be_bytes());
        bytes[60..64].copy_from_slice(&512u32.to_be_bytes());
        for i in 0..20 {
            bytes[84 + i] = u8::from_str_radix(&sha1[i * 2..i * 2 + 2], 16).unwrap();
        }
        bytes.extend_from_slice(b"sectors");
        bytes
    }

    const SHA: &str = "81d833236e994528d1482979261401b198d1ca53";
    static DISKS: [DiskDesc; 2] = [
        DiskDesc { region: "ata:0:hdd", name: "game", sha1: SHA, flags: DiskFlags::NONE },
        DiskDesc {
            region: "cdrom",
            name: "extra",
            sha1: "0000000000000000000000000000000000000000",
            flags: DiskFlags::READONLY.with(DiskFlags::OPTIONAL),
        },
    ];

    fn loaded(desc: &'static RomSetDesc) -> LoadedRomSet {
        let zip = build_stored_zip(&[("a.bin", b"ABCD")]);
        load_rom_set(desc, &zip, &crate::EmptyRomSource).unwrap()
    }

    #[test]
    fn a_disk_is_found_in_the_sets_folder_and_handed_over_once_as_a_reader() {
        let mut source = MemoryRomSource::new();
        source.insert_disk("game/game.chd", chd_with_sha1(SHA));
        let mut set = loaded(&PARENT);
        attach_disks(&mut set, &DISKS, &source).unwrap();
        assert_eq!(set.disks().len(), 1, "the optional disk is left out");
        assert_eq!(set.disks()[0].path, "game/game.chd");
        assert!(set.disks()[0].sha1_matches());
        let mut reader = set.take_disk("ata:0:hdd").unwrap();
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).unwrap();
        assert!(bytes.starts_with(b"MComprHD"), "the reader is at its start");
        assert!(bytes.ends_with(b"sectors"));
        assert!(set.take_disk("ata:0:hdd").is_none());
        assert!(set.take_disk("cdrom").is_none());
    }

    #[test]
    fn a_clone_finds_its_disk_in_its_parents_folder_and_prefers_the_listed_one() {
        let mut source = MemoryRomSource::new();
        source.insert_disk("game/game.chd", chd_with_sha1(SHA));
        let mut set = loaded(&CLONE);
        attach_disks(&mut set, &DISKS, &source).unwrap();
        assert_eq!(set.disks()[0].path, "game/game.chd");
        // A disk of another SHA-1 in the clone's own folder is passed over for the listed one.
        source.insert_disk("gamea/game.chd", chd_with_sha1(&"1".repeat(40)));
        let mut set = loaded(&CLONE);
        attach_disks(&mut set, &DISKS, &source).unwrap();
        assert_eq!(set.disks()[0].path, "game/game.chd");
    }

    #[test]
    fn a_disk_with_another_sha1_is_used_and_check_says_so() {
        let mut source = MemoryRomSource::new();
        source.insert_disk("game/game.chd", chd_with_sha1(&"2".repeat(40)));
        let mut set = loaded(&PARENT);
        attach_disks(&mut set, &DISKS, &source).unwrap();
        assert!(!set.disks()[0].sha1_matches());
        let checks = check_disks(&PARENT, &DISKS, &source);
        assert_eq!(checks[0].path.as_deref(), Some("game/game.chd"));
        assert!(checks[0].problem.as_deref().unwrap().contains("not the disk the set lists"));
        assert!(!checks[0].is_good());
        assert_eq!(checks[1].path, None);
    }

    #[test]
    fn a_missing_disk_that_the_set_needs_says_where_it_goes() {
        let mut set = loaded(&CLONE);
        let why = attach_disks(&mut set, &DISKS, &MemoryRomSource::new()).unwrap_err();
        assert!(why.contains("missing disk 'game.chd'"), "{why}");
        assert!(why.contains("'gamea' or 'game'"), "{why}");
        let mut source = MemoryRomSource::new();
        source.insert_disk("game/game.chd", vec![b'x'; 200]);
        let why = attach_disks(&mut loaded(&PARENT), &DISKS, &source).unwrap_err();
        assert!(why.contains("not one"), "{why}");
    }

    #[test]
    fn a_clone_without_a_list_of_its_own_has_its_parents_disks() {
        static OWN: SetDisks = SetDisks { shortname: "game", disks: &DISKS };
        let table = [&OWN];
        assert_eq!(disks_for(&CLONE, &table).len(), 2);
        assert_eq!(disks_for(&set("other", None), &table).len(), 0);
        assert_eq!(disk_paths(&CLONE, &DISKS[0]), ["gamea/game.chd", "game/game.chd"]);
    }
}
