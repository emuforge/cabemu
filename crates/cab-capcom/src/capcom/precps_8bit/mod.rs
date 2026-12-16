//! Pre-CPS 8-bit Capcom and Mitchell arcade board drivers.
//!
//! Covers 16 MAME `mame0289` arcade board families (133 parent and clone ROM sets):
//! - [`mitchell`]: Mitchell / Pang (Kabuki Z80 + YM2413 + OKI6295 + 93C46 EEPROM)
//! - [`egghunt`]: Invi Image Egg Hunt (2x Z80 + OKI6295)
//! - [`supduck`]: Comad Super Duck (M68000 + Z80 + OKI6295)
//! - [`vulgus`]: Capcom Vulgus (2x Z80 + 2x AY-3-8910)
//! - [`sonson`]: Capcom SonSon (2x MC6809 + 2x AY-3-8910)
//! - [`higemaru`]: Capcom Pirate Ship Higemaru (Z80 + 2x AY-3-8910)
//! - [`c1942`]: Capcom 1942 (2x Z80 + 2x AY-3-8910)
//! - [`exedexes`]: Capcom Exed Exes (2x Z80 + AY-3-8910 + 2x SN76489A)
//! - [`commando`]: Capcom Commando (2x Z80 + 2x YM2203)
//! - [`gng`]: Capcom Ghosts'n Goblins / Diamond Run (MC6809 + Z80 + 2x YM2203)
//! - [`gunsmoke`]: Capcom Gun.Smoke (2x Z80 + 2x YM2203)
//! - [`lwings`]: Capcom Legendary Wings / Section Z / Trojan / Avengers / Fire Ball
//! - [`srumbler`]: Capcom The Speed Rumbler (MC6809 + Z80 + 2x YM2203)
//! - [`sidearms`]: Capcom Side Arms / Turtle Ship / Dyger / Twin Falcons / Whizz
//! - [`c1943`]: Capcom 1943: The Battle of Midway / 1943 Kai / 1943 Mark II
//! - [`blktiger`]: Capcom Black Tiger / Black Dragon (Z80 + I8751 + Z80 + 2x YM2203)

pub mod blktiger;
pub mod c1942;
pub mod c1943;
pub mod commando;
pub mod common;
pub mod egghunt;
pub mod exedexes;
pub mod gng;
pub mod gunsmoke;
pub mod higemaru;
pub mod lwings;
pub mod mitchell;
pub mod roms_ay;
pub mod roms_mitchell;
pub mod roms_opn;
pub mod sidearms;
pub mod sonson;
pub mod srumbler;
pub mod supduck;
pub mod vulgus;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static PRECPS_8BIT_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: mitchell::DRIVER_ID,
        family_name: "Capcom / Mitchell (Pang / Kabuki Z80)",
        create: mitchell::create_driver,
    },
    DriverFactory {
        driver_id: egghunt::DRIVER_ID,
        family_name: "Invi Image Egg Hunt (Mitchell-like Z80)",
        create: egghunt::create_driver,
    },
    DriverFactory {
        driver_id: supduck::DRIVER_ID,
        family_name: "Comad Super Duck (M68000 / Z80 / OKI6295)",
        create: supduck::create_driver,
    },
    DriverFactory {
        driver_id: vulgus::DRIVER_ID,
        family_name: "Capcom Vulgus (2x Z80 / 2x AY-3-8910)",
        create: vulgus::create_driver,
    },
    DriverFactory {
        driver_id: sonson::DRIVER_ID,
        family_name: "Capcom SonSon (2x MC6809 / 2x AY-3-8910)",
        create: sonson::create_driver,
    },
    DriverFactory {
        driver_id: higemaru::DRIVER_ID,
        family_name: "Capcom Pirate Ship Higemaru (Z80 / 2x AY-3-8910)",
        create: higemaru::create_driver,
    },
    DriverFactory {
        driver_id: c1942::DRIVER_ID,
        family_name: "Capcom 1942 (2x Z80 / 2x AY-3-8910)",
        create: c1942::create_driver,
    },
    DriverFactory {
        driver_id: exedexes::DRIVER_ID,
        family_name: "Capcom Exed Exes (2x Z80 / AY-3-8910 / 2x SN76489)",
        create: exedexes::create_driver,
    },
    DriverFactory {
        driver_id: commando::DRIVER_ID,
        family_name: "Capcom Commando (2x Z80 / 2x YM2203)",
        create: commando::create_driver,
    },
    DriverFactory {
        driver_id: gng::DRIVER_ID,
        family_name: "Capcom Ghosts'n Goblins (MC6809 / Z80 / 2x YM2203)",
        create: gng::create_driver,
    },
    DriverFactory {
        driver_id: gunsmoke::DRIVER_ID,
        family_name: "Capcom Gun.Smoke (2x Z80 / 2x YM2203)",
        create: gunsmoke::create_driver,
    },
    DriverFactory {
        driver_id: lwings::DRIVER_ID,
        family_name: "Capcom Legendary Wings / Section Z / Trojan / Avengers / Fire Ball",
        create: lwings::create_driver,
    },
    DriverFactory {
        driver_id: srumbler::DRIVER_ID,
        family_name: "Capcom The Speed Rumbler (MC6809 / Z80 / 2x YM2203)",
        create: srumbler::create_driver,
    },
    DriverFactory {
        driver_id: sidearms::DRIVER_ID,
        family_name: "Capcom Side Arms / Turtle Ship / Dyger / Whizz (2x Z80 / 2x YM2203)",
        create: sidearms::create_driver,
    },
    DriverFactory {
        driver_id: c1943::DRIVER_ID,
        family_name: "Capcom 1943 (2x Z80 / I8751 / 2x YM2203)",
        create: c1943::create_driver,
    },
    DriverFactory {
        driver_id: blktiger::DRIVER_ID,
        family_name: "Capcom Black Tiger (2x Z80 / I8751 / 2x YM2203)",
        create: blktiger::create_driver,
    },
];

/// Returns Pre-CPS 8-bit Capcom and Mitchell driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    PRECPS_8BIT_DRIVERS
}

/// Returns Pre-CPS 8-bit Capcom and Mitchell ROM set descriptors.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::with_capacity(
        roms_mitchell::ROM_SETS.len() + roms_ay::ROM_SETS.len() + roms_opn::ROM_SETS.len(),
    );
    out.extend_from_slice(roms_mitchell::ROM_SETS);
    out.extend_from_slice(roms_ay::ROM_SETS);
    out.extend_from_slice(roms_opn::ROM_SETS);
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::capcom::precps_8bit::common::{KabukiKey, mitchell_decode};

    #[test]
    fn precps_8bit_registry_has_16_drivers_and_133_unique_sets() {
        let drvs = drivers();
        assert_eq!(drvs.len(), 16);
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), 16);

        let expected = [
            "mitchell", "egghunt", "supduck", "vulgus", "sonson", "higemaru", "1942", "exedexes",
            "commando", "gng", "gunsmoke", "lwings", "srumbler", "sidearms", "1943", "blktiger",
        ];
        for id in expected {
            assert!(drv_ids.contains(id), "missing driver_id '{id}'");
        }

        let sets = rom_sets();
        assert_eq!(sets.len(), 133, "expected 133 matched ROM sets");

        let mut seen = HashSet::new();
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate ROM set shortname '{}'", s.shortname);
            assert!(
                drv_ids.contains(s.driver_id),
                "ROM set '{}' references unknown driver '{}'",
                s.shortname,
                s.driver_id
            );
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
    fn mitchell_kabuki_decode_handles_fixed_and_banked_spaces() {
        let key = KabukiKey::new(0x0123_4567, 0x7654_3210, 0x6548, 0x24);
        let raw = vec![0x5Au8; 0x18000];
        let (ops, data) = mitchell_decode(&raw, key);
        assert_eq!(ops.len(), 0x18000);
        assert_eq!(data.len(), 0x18000);
        // Fixed ROM opcode vs data spaces differ.
        assert_ne!(ops[..0x100], data[..0x100]);
        // Banked ROM at 0x10000 and 0x14000 decode identically for identical input (both base 0x8000).
        assert_eq!(ops[0x10000..0x14000], ops[0x14000..0x18000]);
        assert_eq!(data[0x10000..0x14000], data[0x14000..0x18000]);
        assert_ne!(ops[0x10000..0x10100], data[0x10000..0x10100]);
    }
}
