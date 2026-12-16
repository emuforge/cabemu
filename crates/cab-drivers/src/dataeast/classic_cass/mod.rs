//! Classic Data East 6502, DECO CPU-7, DECO16, and DECO Cassette System board drivers.
//!
//! Families:
//! - `btime` (16 sets): Burger Time, Lock'n'Chase, Minky Monkey, Burnin' Rubber,
//!   Bump 'n' Jump, Zoar, Disco No.1, Dommy, Scrambled Egg, Eggs, Rock Duck.
//! - `decocass` (56 sets): DECO Cassette System with clean-room zero-BIOS tape HLE
//!   covering Dongle Types 1, 2, 3, 4, 5, No-Dongle, and David Widel's `decomult`.
//! - `liberate` (7 sets): Boomer Rang'r, Kamikaze Cabbie, Yellow Cab, Liberation,
//!   Dual Assault.
//! - `progolf` (2 sets): 18 Holes Pro Golf (DECO 222 and DECO CPU-6 sets).

pub mod btime;
mod btime_roms;
pub mod decocass;
mod decocass_roms;
pub mod liberate;
mod liberate_roms;
pub mod progolf;
pub mod sound;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: btime::DRIVER_ID,
        family_name: "Data East Burger Time / Lock'n'Chase Hardware",
        create: btime::create_driver,
    },
    DriverFactory {
        driver_id: decocass::DRIVER_ID,
        family_name: "Data East DECO Cassette System",
        create: decocass::create_driver,
    },
    DriverFactory {
        driver_id: liberate::DRIVER_ID,
        family_name: "Data East DECO16 Liberation / Boomer Rang'r Hardware",
        create: liberate::create_driver,
    },
    DriverFactory {
        driver_id: progolf::DRIVER_ID,
        family_name: "Data East 18 Holes Pro Golf Hardware",
        create: progolf::create_driver,
    },
];

/// Returns all registered classic Data East and DECO Cassette driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// Returns all static ROM set descriptors for classic Data East and DECO Cassette boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend_from_slice(btime::rom_sets());
    out.extend_from_slice(decocass::rom_sets());
    out.extend_from_slice(liberate::rom_sets());
    out.extend_from_slice(progolf::rom_sets());
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn unique_drivers_and_sets() {
        let drvs = drivers();
        assert_eq!(drvs.len(), 4);
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), drvs.len());

        let sets = rom_sets();
        assert_eq!(btime::rom_sets().len(), 16);
        assert_eq!(decocass::rom_sets().len(), 56);
        assert_eq!(liberate::rom_sets().len(), 7);
        assert_eq!(progolf::rom_sets().len(), 2);
        assert_eq!(sets.len(), 81);

        let mut seen = HashSet::new();
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate shortname: {}", s.shortname);
            assert!(
                drv_ids.contains(s.driver_id),
                "set {} references unknown driver {}",
                s.shortname,
                s.driver_id
            );
            assert!(s.bios.is_none(), "set {} must not require external BIOS", s.shortname);
        }

        // Verify every clone's parent exists within our set list.
        for s in &sets {
            if let Some(parent) = s.parent {
                assert!(
                    seen.contains(parent),
                    "clone {} references missing parent {}",
                    s.shortname,
                    parent
                );
            }
        }
    }

    #[test]
    fn decocass_type3_swap12_decrypts_stream() {
        // Verify stateful d0 latch + bit 1/2 swap matches cbtime's Type 3 PAL logic.
        let raw = [0x01u8, 0x04, 0x02];
        let out = decocass::decrypt_cassette(
            &raw,
            &[],
            decocass::DongleKind::Type3 { swap: decocass::Type3Swap::Swap12, zeroize_synth: false },
        );
        // Byte 0: d0_latch=0, raw=0x01 -> out=0x00, next latch=1
        // Byte 1: d0_latch=1, raw=0x04 (bit2->bit1) -> out=0x03, next latch=0
        // Byte 2: d0_latch=0, raw=0x02 (bit1->bit2) -> out=0x04, next latch=0
        assert_eq!(out, vec![0x00, 0x03, 0x04]);
    }
}
