//! Pre-CPS 16-bit 68000 Capcom and CPS-1 bootleg/remaining arcade board drivers.
//!
//! Covers eight Capcom 68000 hardware families derived from MAME `mame0289`
//! BSD-3-Clause hardware documentation:
//!
//! - [`tigeroad`] (`tigeroad.cpp`): Tiger Road, F-1 Dream, Pushman, Bouncing Balls
//! - [`lastduel`] (`lastduel.cpp`): Last Duel, Mad Gear, Led Storm
//! - [`bionicc`] (`bionicc.cpp`): Bionic Commando / Top Secret
//! - [`sf`] (`sf.cpp`): Street Fighter (1987)
//! - [`cps1_bootleg`] (`cps1bl_5205.cpp` and `fcrash.cpp`): CPS-1 bootlegs with
//!   MSM5205 / YM2151 / YM2203 sound boards
//! - [`cps1_extra`] (`cps1.cpp` remaining sets and `kenseim.cpp`): CPS Changer sets,
//!   remaining CPS-1 sets, and Ken Sei Mogura (Street Fighter II whack-a-mole cabinet)

pub mod bionicc;
pub mod cps1_bootleg;
pub mod cps1_extra;
pub mod gfx;
pub mod lastduel;
pub mod manifests;
pub mod rom_unpack;
pub mod sf;
pub mod tigeroad;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: tigeroad::DRIVER_ID,
        family_name: "Capcom Tiger Road / F-1 Dream / Pushman",
        create: tigeroad::create_driver,
    },
    DriverFactory {
        driver_id: lastduel::DRIVER_ID,
        family_name: "Capcom Last Duel / Mad Gear / Led Storm",
        create: lastduel::create_driver,
    },
    DriverFactory {
        driver_id: bionicc::DRIVER_ID,
        family_name: "Capcom Bionic Commando",
        create: bionicc::create_driver,
    },
    DriverFactory {
        driver_id: sf::DRIVER_ID,
        family_name: "Capcom Street Fighter (1987)",
        create: sf::create_driver,
    },
    DriverFactory {
        driver_id: cps1_bootleg::BL5205_DRIVER_ID,
        family_name: "Capcom CPS-1 Bootleg (MSM5205)",
        create: cps1_bootleg::create_driver,
    },
    DriverFactory {
        driver_id: cps1_bootleg::FCRASH_DRIVER_ID,
        family_name: "Capcom CPS-1 Bootleg (Final Crash / fcrash)",
        create: cps1_bootleg::create_driver,
    },
    DriverFactory {
        driver_id: cps1_extra::EXTRA_DRIVER_ID,
        family_name: "Capcom CPS-1 Extra / CPS Changer",
        create: cps1_extra::create_extra_driver,
    },
    DriverFactory {
        driver_id: cps1_extra::KENSEIM_DRIVER_ID,
        family_name: "Capcom Ken Sei Mogura (CPS-1 + Drive Board)",
        create: cps1_extra::create_kenseim_driver,
    },
];

/// Returns Pre-CPS 16-bit Capcom and CPS-1 bootleg driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// Returns Pre-CPS 16-bit Capcom and CPS-1 bootleg ROM set descriptors.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    manifests::ROM_SETS.to_vec()
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, HashSet};

    use super::*;
    use crate::capcom::precps_16bit::rom_unpack::{
        ChunkMode, RegionLayout, RegionOp, unpack_region,
    };

    #[test]
    fn catalog_counts_and_uniqueness() {
        let sets = rom_sets();
        assert_eq!(sets.len(), 67, "expected 67 precps_16bit ROM sets");
        assert_eq!(
            manifests::ROM_LAYOUTS.len(),
            67,
            "every ROM set must have a matching unpack layout"
        );

        let driver_ids: HashSet<&str> = drivers().iter().map(|d| d.driver_id).collect();
        assert_eq!(driver_ids.len(), 8);

        let cps1_names: HashSet<&str> =
            crate::cps1::rom_sets().iter().map(|r| r.shortname).collect();

        let mut seen = HashSet::new();
        let mut per_driver: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for desc in &sets {
            assert!(seen.insert(desc.shortname), "duplicate shortname: {}", desc.shortname);
            assert!(
                !cps1_names.contains(desc.shortname),
                "overlap with existing cps1 catalog: {}",
                desc.shortname
            );
            assert!(
                driver_ids.contains(desc.driver_id),
                "unregistered driver_id {} for {}",
                desc.driver_id,
                desc.shortname
            );
            assert!(
                manifests::find_rom_layout(desc.shortname).is_some(),
                "missing layout for {}",
                desc.shortname
            );
            let entry = per_driver.entry(desc.driver_id).or_default();
            if desc.parent.is_none() {
                entry.0 += 1;
            } else {
                entry.1 += 1;
            }
        }

        assert_eq!(per_driver["tigeroad"], (4, 9));
        assert_eq!(per_driver["lastduel"], (3, 6));
        assert_eq!(per_driver["bionicc"], (1, 6));
        assert_eq!(per_driver["sf"], (1, 6));
        assert_eq!(per_driver["cps1bl_5205"], (0, 13));
        assert_eq!(per_driver["fcrash"], (0, 11));
        assert_eq!(per_driver["cps1_extra"], (2, 4));
        assert_eq!(per_driver["kenseim"], (1, 0));
    }

    #[test]
    fn rom_unpack_word16_swap_and_byte16() {
        let raw = [0x11, 0x22, 0x33, 0x44, 0xAA, 0xBB, 0xCC, 0xDD];

        let layout = RegionLayout {
            name: "maincpu",
            logical_size: 8,
            fill_byte: 0,
            ops: &[
                RegionOp::Chunk { src_off: 0, dst_off: 0, len: 4, mode: ChunkMode::Byte16 },
                RegionOp::Chunk { src_off: 4, dst_off: 1, len: 4, mode: ChunkMode::Byte16 },
            ],
        };
        let out = unpack_region(&layout, &raw, |_| None);
        assert_eq!(out, vec![0x11, 0xAA, 0x22, 0xBB, 0x33, 0xCC, 0x44, 0xDD]);

        let swap_layout = RegionLayout {
            name: "maincpu",
            logical_size: 4,
            fill_byte: 0,
            ops: &[RegionOp::Chunk { src_off: 0, dst_off: 0, len: 4, mode: ChunkMode::Word16Swap }],
        };
        let swapped = unpack_region(&swap_layout, &raw, |_| None);
        assert_eq!(swapped, vec![0x22, 0x11, 0x44, 0x33]);
    }
}
