//! Static board driver registry and ROM set catalog.
//!
//! Each Wave 1 hardware family (`golden`, `classic`, `cps1`, `neogeo`) exposes
//! `pub fn drivers() -> &'static [DriverFactory]` and
//! `pub fn rom_sets() -> Vec<&'static RomSetDesc>` in its own `mod.rs` and is
//! aggregated here automatically with zero shared-file edits.

use std::sync::OnceLock;

use cab_rom::{Catalog, DiskDesc, LoadedRomSet, Revision, RomSetDesc, SetDisks};

use crate::{
    ArcadeDriver, DriverConfig, atari, atari_vector, capcom, classic, classic_ext, cps1, cv1k,
    dataeast, deco32, early80s, eighties, gaelco, golden, golden2, igs, irem_seibu, konami,
    m68020_arcade, metro, mid80s, mid90s, midway, namco_snk, namco32, neogeo, nineties, racers,
    sega16, sh2_arcade, shmup16, spi, taito, test_board, v60_arcade, vector,
};

pub use cab_board::registry::{BUILTIN_DRIVERS, DriverConstructor, DriverFactory};

/// Returns all registered arcade board driver families across built-in and family modules.
#[must_use]
pub fn all_drivers() -> Vec<DriverFactory> {
    let mut out = Vec::new();
    out.extend_from_slice(BUILTIN_DRIVERS);
    out.extend_from_slice(golden::drivers());
    out.extend_from_slice(classic::drivers());
    out.extend_from_slice(cps1::drivers());
    out.extend_from_slice(neogeo::drivers());
    out.extend_from_slice(capcom::drivers());
    out.extend_from_slice(sega16::drivers());
    out.extend_from_slice(taito::drivers());
    out.extend_from_slice(shmup16::drivers());
    out.extend_from_slice(namco_snk::drivers());
    out.extend_from_slice(classic_ext::drivers());
    out.extend_from_slice(igs::drivers());
    out.extend_from_slice(konami::drivers());
    out.extend_from_slice(irem_seibu::drivers());
    out.extend_from_slice(dataeast::drivers());
    out.extend_from_slice(mid90s::drivers());
    out.extend_from_slice(sh2_arcade::drivers());
    out.extend_from_slice(m68020_arcade::drivers());
    out.extend_from_slice(midway::drivers());
    out.extend_from_slice(namco32::drivers());
    out.extend_from_slice(v60_arcade::drivers());
    out.extend_from_slice(early80s::drivers());
    out.extend_from_slice(mid80s::drivers());
    out.extend_from_slice(atari_vector::drivers());
    out.extend_from_slice(atari::drivers());
    out.extend_from_slice(cv1k::drivers());
    out.extend_from_slice(spi::drivers());
    out.extend_from_slice(deco32::drivers());
    out.extend_from_slice(metro::drivers());
    out.extend_from_slice(gaelco::drivers());
    out.extend_from_slice(vector::drivers());
    out.extend_from_slice(racers::drivers());
    out.extend_from_slice(golden2::drivers());
    out.extend_from_slice(eighties::drivers());
    out.extend_from_slice(nineties::drivers());
    out
}

/// All static ROM set manifests across every registered driver family (parents and clones).
#[must_use]
pub fn all_rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend_from_slice(test_board::ROM_SETS);
    out.extend(golden::rom_sets());
    out.extend(classic::rom_sets());
    out.extend(cps1::rom_sets());
    out.extend(neogeo::rom_sets());
    out.extend(capcom::rom_sets());
    out.extend(sega16::rom_sets());
    out.extend(taito::rom_sets());
    out.extend(shmup16::rom_sets());
    out.extend(namco_snk::rom_sets());
    out.extend(classic_ext::rom_sets());
    out.extend(igs::rom_sets());
    out.extend(konami::rom_sets());
    out.extend(irem_seibu::rom_sets());
    out.extend(dataeast::rom_sets());
    out.extend(mid90s::rom_sets());
    out.extend(sh2_arcade::rom_sets());
    out.extend(m68020_arcade::rom_sets());
    out.extend(midway::rom_sets());
    out.extend(namco32::rom_sets());
    out.extend(v60_arcade::rom_sets());
    out.extend(early80s::rom_sets());
    out.extend(mid80s::rom_sets());
    out.extend(atari_vector::rom_sets());
    out.extend(atari::rom_sets());
    out.extend(cv1k::rom_sets());
    out.extend(spi::rom_sets());
    out.extend(deco32::rom_sets());
    out.extend(metro::rom_sets());
    out.extend(gaelco::rom_sets());
    out.extend(vector::rom_sets());
    out.extend(racers::rom_sets());
    out.extend(golden2::rom_sets());
    out.extend(eighties::rom_sets());
    out.extend(nineties::rom_sets());
    out
}

/// The revisions of supported games that MAME lists and that are not sets of their own: each plays
/// on its base set's board with its own ROMs.
#[must_use]
pub fn all_revisions() -> &'static [Revision] {
    crate::mame_listed::REVISIONS
}

/// What identification and loading choose from: every set, every revision, and the CRC-32s MAME
/// lists for manifest entries that have none.
#[must_use]
pub fn catalog() -> Catalog<'static> {
    static SETS: OnceLock<Vec<&'static RomSetDesc>> = OnceLock::new();
    Catalog {
        sets: SETS.get_or_init(all_rom_sets),
        revisions: crate::mame_listed::REVISIONS,
        listed: crate::mame_listed::LISTED_CRCS,
    }
}

/// The disks of every set that has them (CHDs), from the families whose boards have drives.
#[must_use]
pub fn all_disk_sets() -> Vec<&'static SetDisks> {
    let mut out = Vec::new();
    out.extend(sh2_arcade::disk_sets());
    out.extend(v60_arcade::disk_sets());
    out.extend(midway::disk_sets());
    out
}

/// The disks of `desc`: its own list, else its parent's, else none.
#[must_use]
pub fn disks_of(desc: &RomSetDesc) -> &'static [DiskDesc] {
    cab_rom::disks_for(desc, &all_disk_sets())
}

/// Looks up a registered ROM set descriptor by shortname (case-insensitive).
#[must_use]
pub fn find_rom_set(shortname: &str) -> Option<&'static RomSetDesc> {
    all_rom_sets().into_iter().find(|d| d.shortname.eq_ignore_ascii_case(shortname))
}

/// Looks up a registered board family factory by `driver_id`.
#[must_use]
pub fn find_driver(driver_id: &str) -> Option<DriverFactory> {
    all_drivers().into_iter().find(|d| d.driver_id == driver_id)
}

/// Instantiates the appropriate [`ArcadeDriver`] for `rom_set`.
///
/// # Errors
/// Returns an error if `rom_set.desc.driver_id` is not registered or driver
/// initialization fails.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let factory = find_driver(rom_set.desc.driver_id).ok_or_else(|| {
        format!(
            "no arcade driver registered for '{}' (set '{}')",
            rom_set.desc.driver_id, rom_set.desc.shortname
        )
    })?;
    (factory.create)(rom_set, config)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn shortnames_and_driver_ids_are_unique_and_parents_exist() {
        let sets = all_rom_sets();
        let mut names = HashSet::new();
        for s in &sets {
            assert!(names.insert(s.shortname), "duplicate shortname '{}'", s.shortname);
        }
        for s in &sets {
            if let Some(parent) = s.parent {
                assert!(
                    names.contains(parent),
                    "'{}' has unknown parent '{}'",
                    s.shortname,
                    parent
                );
            }
        }
        let mut ids = HashSet::new();
        for d in all_drivers() {
            assert!(ids.insert(d.driver_id), "duplicate driver_id '{}'", d.driver_id);
        }
    }

    #[test]
    fn generated_revisions_and_crcs_fit_the_catalog_and_are_sorted() {
        let catalog = catalog();
        let find = |name: &str| catalog.sets.iter().find(|d| d.shortname == name);
        for rev in catalog.revisions {
            assert!(find(rev.shortname).is_none(), "'{}' is a set already", rev.shortname);
            let base = find(rev.base).unwrap_or_else(|| panic!("no base '{}'", rev.base));
            assert_eq!(base.canonical_parent(), rev.parent, "'{}'", rev.shortname);
            assert!(!rev.swaps.is_empty(), "'{}' changes nothing", rev.shortname);
        }
        let key = |l: &cab_rom::ListedCrc| (l.set, l.name);
        assert!(
            catalog.listed.windows(2).all(|w| key(&w[0]) < key(&w[1])),
            "sorted by set and name"
        );
        assert!(catalog.listed.iter().all(|l| find(l.set).is_some() && l.crc32 != 0));
    }

    #[test]
    fn every_disk_list_names_a_set_and_lists_each_disk_with_a_sha1() {
        for set in all_disk_sets() {
            let desc = find_rom_set(set.shortname)
                .unwrap_or_else(|| panic!("disks for unknown set '{}'", set.shortname));
            assert!(!set.disks.is_empty(), "'{}' lists no disk", desc.shortname);
            for disk in set.disks {
                let no_dump = disk.flags.contains(cab_rom::DiskFlags::NO_DUMP);
                let hex = disk.sha1.len() == 40
                    && disk.sha1.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
                assert!(no_dump || hex, "'{}' disk '{}' has no SHA-1", desc.shortname, disk.name);
                assert!(!disk.region.is_empty() && !disk.name.is_empty());
            }
        }
        assert_eq!(disks_of(find_rom_set("kokoroj2").unwrap())[0].name, "cdp-00146");
        assert_eq!(disks_of(find_rom_set("kokoroja").unwrap())[0].name, "kokoroj");
        assert!(disks_of(find_rom_set("pacman").unwrap()).is_empty());
    }

    #[test]
    fn registry_contains_builtin_test_driver_and_sets() {
        assert!(find_driver(test_board::DRIVER_ID).is_some());
        assert!(find_rom_set("cabtest").is_some());
        assert!(find_rom_set("cabtest_v").is_some());
        assert!(!all_drivers().is_empty());
        assert!(!all_rom_sets().is_empty());
    }
}
