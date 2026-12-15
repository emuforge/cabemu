//! Wave 2E-1 Namco and SNK arcade board drivers (Namco System 1, System 86,
//! Mappy, Rally-X, Gaplus, Pac-Land, Sky Kid, Baraduke, Warp & Warp;
//! SNK Pre-NeoGeo, SNK68, Beast Busters, Prehistoric Isle, and Lasso).

pub mod namco_classics_mod;
pub mod namco_sys_mod;
pub mod snk_mod;

use std::sync::OnceLock;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static ALL_DRIVERS: OnceLock<Vec<DriverFactory>> = OnceLock::new();

/// Returns all registered Wave 2E-1 Namco and SNK board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    ALL_DRIVERS
        .get_or_init(|| {
            let mut v = Vec::new();
            v.extend_from_slice(namco_sys_mod::drivers());
            v.extend_from_slice(namco_classics_mod::drivers());
            v.extend_from_slice(snk_mod::drivers());
            v
        })
        .as_slice()
}

/// Returns all static ROM set descriptors for Wave 2E-1 Namco and SNK boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut sets = Vec::new();
    sets.extend(namco_sys_mod::rom_sets());
    sets.extend(namco_classics_mod::rom_sets());
    sets.extend(snk_mod::rom_sets());
    sets
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::namco_snk::namco_classics_mod::{NamcoIoChip, NamcoIoType};
    use crate::registry;

    #[test]
    fn namco_snk_manifests_have_zero_duplicates_and_valid_parents() {
        let drvs = drivers();
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        for expected in [
            "namcos1", "namcos86", "mappy", "rallyx", "gaplus", "pacland", "skykid", "baraduke",
            "warpwarp", "snk", "snk68", "bbusters", "prehisle", "lasso",
        ] {
            assert!(drv_ids.contains(expected), "missing driver_id {expected}");
        }

        let sets = rom_sets();
        let mut seen = HashSet::new();
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate namco_snk shortname '{}'", s.shortname);
            assert!(
                drv_ids.contains(s.driver_id),
                "ROM set '{}' references unknown driver '{}'",
                s.shortname,
                s.driver_id
            );
            assert!(!s.regions.is_empty(), "empty regions on '{}'", s.shortname);
        }
        for s in &sets {
            if let Some(parent) = s.parent {
                assert!(
                    seen.contains(parent),
                    "clone '{}' references unknown parent '{}'",
                    s.shortname,
                    parent
                );
            }
        }
    }

    #[test]
    fn all_registered_cab_drivers_have_zero_duplicate_shortnames() {
        let all = registry::all_rom_sets();
        let mut seen = HashSet::with_capacity(all.len());
        for s in all {
            assert!(seen.insert(s.shortname), "global duplicate ROM shortname '{}'", s.shortname);
        }
    }

    #[test]
    fn namco_56xx_and_58xx_bootup_checks_and_coin_mode_match_hardware() {
        // 56XX mode 8 checksum: superpac writes 9..15 = 0xF, expects 0..1 = 0x6, 0x9 (0x69 = 7 * 15)
        let mut io56 = NamcoIoChip::new(NamcoIoType::Io56xx);
        io56.set_reset(false);
        io56.write(8, 8);
        for i in 9..16 {
            io56.write(i, 0x0F);
        }
        io56.run(|_, _| 0x0F, |_, _| {});
        assert_eq!(io56.read(0) & 0x0F, 0x06);
        assert_eq!(io56.read(1) & 0x0F, 0x09);

        // 58XX mode 5 LFSR check: mappy writes 9..15 = 3,6,5,F,A,C,E, expects 1..7 = 8,4,6,E,D,9,D
        let mut io58 = NamcoIoChip::new(NamcoIoType::Io58xx);
        io58.set_reset(false);
        io58.write(8, 5);
        for (idx, &v) in [3u8, 6, 5, 0xF, 0xA, 0xC, 0xE].iter().enumerate() {
            io58.write(9 + idx as u16, v);
        }
        io58.run(|_, _| 0x0F, |_, _| {});
        let expected = [8u8, 4, 6, 0xE, 0xD, 9, 0xD];
        for (idx, &exp) in expected.iter().enumerate() {
            assert_eq!(io58.read(1 + idx as u16) & 0x0F, exp, "58XX LFSR mismatch at {idx}");
        }

        // 58XX coin mode (mode 3) inserts a credit and decrements on start1
        io58.write(8, 2);
        io58.write(9, 1);
        io58.write(10, 1);
        io58.write(11, 1);
        io58.write(12, 1);
        io58.run(|_, _| 0x0F, |_, _| {});
        io58.write(8, 3);
        io58.write(9, 0);
        // Idle
        io58.run(|_, _| 0x0F, |_, _| {});
        assert_eq!(io58.read(3) & 0x0F, 0);
        // Coin 1 low (active)
        io58.run(|p, _| if p == 0 { 0x0E } else { 0x0F }, |_, _| {});
        assert_eq!(io58.read(3) & 0x0F, 1);
        // Release coin, press Start 1 (port 3 bit 2 low)
        io58.run(|_, _| 0x0F, |_, _| {});
        io58.run(|p, _| if p == 3 { 0x0B } else { 0x0F }, |_, _| {});
        assert_eq!(io58.read(3) & 0x0F, 0);
    }
}
