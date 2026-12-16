//! Classic Jaleco Z80, M6809, and M68000 arcade board drivers (`exerion`, `citycon`, `argus`,
//! `psychic5`, `ginganin`, `momoko`, `aeroboto`, `blueprnt`, `homerun`, `ddayjlc`, `fcombat`,
//! `skyfox`).
#![forbid(unsafe_code)]

pub mod aeroboto;
pub mod argus;
pub mod blueprnt;
pub mod citycon;
pub mod common;
pub mod ddayjlc;
pub mod exerion;
pub mod fcombat;
pub mod ginganin;
pub mod homerun;
pub mod momoko;
pub mod psychic5;
pub mod roms;
pub mod skyfox;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: exerion::DRIVER_ID,
        family_name: "Jaleco Exerion (Dual Z80 + 2x AY-3-8910)",
        create: exerion::create_driver,
    },
    DriverFactory {
        driver_id: citycon::DRIVER_ID,
        family_name: "Jaleco City Connection (Dual M6809 + AY-3-8910 + YM2203)",
        create: citycon::create_driver,
    },
    DriverFactory {
        driver_id: argus::DRIVER_ID,
        family_name: "NMK / Jaleco Argus, Valtric, Butasan (Dual Z80 + YM2203)",
        create: argus::create_driver,
    },
    DriverFactory {
        driver_id: psychic5::DRIVER_ID,
        family_name: "Jaleco / NMK Psychic 5 & Bombs Away (Dual Z80 + 2x YM2203)",
        create: psychic5::create_driver,
    },
    DriverFactory {
        driver_id: ginganin::DRIVER_ID,
        family_name: "Jaleco Ginga Ninkyouden (M68000 + M6809 + YM2149 + Y8950)",
        create: ginganin::create_driver,
    },
    DriverFactory {
        driver_id: momoko::DRIVER_ID,
        family_name: "Jaleco Momoko 120% (Dual Z80 + 2x YM2203)",
        create: momoko::create_driver,
    },
    DriverFactory {
        driver_id: aeroboto::DRIVER_ID,
        family_name: "Jaleco Formation Z / Aeroboto (Dual M6809 + 2x AY-3-8910)",
        create: aeroboto::create_driver,
    },
    DriverFactory {
        driver_id: blueprnt::DRIVER_ID,
        family_name: "Zilec / Jaleco Blue Print (Dual Z80 + 2x AY-3-8910)",
        create: blueprnt::create_driver,
    },
    DriverFactory {
        driver_id: homerun::DRIVER_ID,
        family_name: "Jaleco Moero!! Pro Yakyuu Homerun (Z80 + YM2203 + uPD7756)",
        create: homerun::create_driver,
    },
    DriverFactory {
        driver_id: ddayjlc::DRIVER_ID,
        family_name: "Jaleco D-Day (Dual Z80 + i8257 DMA + 2x AY-3-8910)",
        create: ddayjlc::create_driver,
    },
    DriverFactory {
        driver_id: fcombat::DRIVER_ID,
        family_name: "Jaleco Field Combat (Dual Z80 + 3x YM2149)",
        create: fcombat::create_driver,
    },
    DriverFactory {
        driver_id: skyfox::DRIVER_ID,
        family_name: "Jaleco Sky Fox / Exerizer (Dual Z80 + 2x YM2203)",
        create: skyfox::create_driver,
    },
];

/// Returns all registered Classic Jaleco driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// Returns all static ROM set descriptors for Classic Jaleco boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    roms::ALL_ROM_SETS.to_vec()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn classic_jaleco_registers_all_twelve_families_and_thirty_eight_sets() {
        assert_eq!(drivers().len(), 12);
        let sets = rom_sets();
        assert_eq!(sets.len(), 38);

        let driver_ids: HashSet<&str> = drivers().iter().map(|d| d.driver_id).collect();
        assert_eq!(driver_ids.len(), 12);

        let mut shortnames = HashSet::new();
        let mut parents = 0usize;
        let mut clones = 0usize;
        for s in &sets {
            assert!(
                shortnames.insert(s.shortname),
                "duplicate shortname in jaleco_classic: {}",
                s.shortname
            );
            assert!(
                driver_ids.contains(s.driver_id),
                "set '{}' references unknown driver '{}'",
                s.shortname,
                s.driver_id
            );
            if s.parent.is_some() {
                clones += 1;
            } else {
                parents += 1;
            }
        }
        assert_eq!(parents, 20);
        assert_eq!(clones, 18);
    }

    #[test]
    fn jaleco_blend_clamps_add_and_subtract_accurately() {
        // Blend disabled (bit 3 = 0): returns source color opaque.
        assert_eq!(
            common::jaleco_blend([100, 100, 100, 0xFF], [10, 20, 30, 0xFF], 0x00),
            [10, 20, 30, 0xFF]
        );
        // Additive blend (0x08): clamps at 255.
        assert_eq!(
            common::jaleco_blend([200, 100, 50, 0xFF], [100, 50, 25, 0xFF], 0x08),
            [255, 150, 75, 0xFF]
        );
        // Subtractive blend (0x0F): clamps at 0.
        assert_eq!(
            common::jaleco_blend([40, 100, 50, 0xFF], [100, 50, 25, 0xFF], 0x0F),
            [0, 50, 25, 0xFF]
        );
    }
}
