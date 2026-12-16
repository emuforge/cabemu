//! Technos Japan arcade board drivers (Wave 3B Track 3E).
//!
//! Covers all 17 Technos Japan board families (27 parents, 72 clones, 99 ROM sets):
//! - `ddragon` (`ddragon`, `ddragon2`, `tstrike`, `ddungeon`, `darktowr`, `toffy`, `stoffy`)
//! - `chinagat` (`chinagat`, `saiyugou`)
//! - `ddragon3` (`ddragon3`, `ctribe`, `wwfwfest`)
//! - `wwfsstar` (`wwfsstar`)
//! - `shadfrce` (`shadfrce`)
//! - `blockout` (`blockout`, `agress`)
//! - `renegade` (`renegade`, `kuniokun`)
//! - `matmania` (`matmania`, `excthour`, `maniach`)
//! - `xain` (`xsleena`, `solrwarr`)
//! - `vball` (`vball`)
//! - `spdodgeb` (`spdodgeb`, `nkdodge`)
//! - `battlane`, `bogeyman`, `tagteam` (`bigprowr`, `tagteam`), `mystston`, `dogfgt`, `ssozumo`.
#![forbid(unsafe_code)]

pub mod classic_boards;
pub mod classic_roms;
pub mod common;
pub mod ddragon;
pub mod ddragon_roms;
pub mod m6809_boards;
pub mod m6809_roms;
pub mod m68k_boards;
pub mod m68k_roms;

use std::sync::OnceLock;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static ALL_DRIVERS: OnceLock<Vec<DriverFactory>> = OnceLock::new();

/// Returns all registered Technos driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    ALL_DRIVERS
        .get_or_init(|| {
            let mut out = Vec::new();
            out.extend_from_slice(ddragon::drivers());
            out.extend_from_slice(m68k_boards::drivers());
            out.extend_from_slice(m6809_boards::drivers());
            out.extend_from_slice(classic_boards::drivers());
            out
        })
        .as_slice()
}

/// Returns all static ROM set descriptors for Technos boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend(ddragon::rom_sets());
    out.extend(m68k_boards::rom_sets());
    out.extend(m6809_boards::rom_sets());
    out.extend(classic_boards::rom_sets());
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::common::{SoundLatch, Taito68705Mcu, pal4bit, technos_444_bgr};
    use super::*;
    use forge_state::{StateIo, Stateful};

    #[test]
    fn technos_catalog_has_all_17_drivers_and_no_duplicate_sets() {
        let drvs = drivers();
        assert_eq!(drvs.len(), 17, "expected 17 Technos board drivers");
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), 17, "duplicate Technos driver_id");

        let sets = rom_sets();
        assert_eq!(sets.len(), 99, "expected 99 Technos ROM sets");
        let mut seen = HashSet::new();
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate Technos shortname '{}'", s.shortname);
            assert!(
                drv_ids.contains(s.driver_id),
                "ROM set '{}' references unknown Technos driver '{}'",
                s.shortname,
                s.driver_id
            );
            assert!(!s.regions.is_empty(), "ROM set '{}' has zero regions", s.shortname);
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
        // Verify 4P flag on wwfwfest and 3P on ddragon3/ctribe
        let wwfwfest = sets.iter().find(|s| s.shortname == "wwfwfest").unwrap();
        assert_eq!(wwfwfest.players, 4, "wwfwfest must advertise 4 players");
        let ddragon3 = sets.iter().find(|s| s.shortname == "ddragon3").unwrap();
        assert_eq!(ddragon3.players, 3, "ddragon3 must advertise 3 players");
    }

    #[test]
    fn technos_palette_and_sound_latch_behave_as_specified() {
        assert_eq!(pal4bit(0x0F), 0xFF);
        assert_eq!(pal4bit(0x08), 0x88);
        assert_eq!(technos_444_bgr(0x0F, 0xA5), [0x55, 0xAA, 0xFF, 0xFF]);

        let mut latch = SoundLatch::default();
        assert!(!latch.pending);
        latch.write(0x3C);
        assert!(latch.pending);
        assert_eq!(latch.peek(), 0x3C);
        assert!(latch.pending);
        assert_eq!(latch.read(), 0x3C);
        assert!(!latch.pending);

        latch.write(0x91);
        let mut io = StateIo::save();
        latch.state(&mut io);
        let buf = io.into_bytes();
        let mut restored = SoundLatch::default();
        let mut io = StateIo::load(buf);
        restored.state(&mut io);
        assert_eq!(restored.data, 0x91);
        assert!(restored.pending);
    }

    #[test]
    fn taito68705_mcu_semaphores_and_state_roundtrip() {
        // Minimal 68705 ROM: reset vector -> $0100; $0100: BRA $0100 (0x20 0xFE)
        let mut rom = vec![0x9D; 0x0800];
        rom[0x07FE] = 0x01;
        rom[0x07FF] = 0x00;
        rom[0x0100] = 0x20;
        rom[0x0101] = 0xFE;

        let mut mcu = Taito68705Mcu::new(&rom);
        assert!(!mcu.host_semaphore_r());
        assert!(!mcu.mcu_semaphore_r());
        mcu.data_w(0x5A);
        assert!(mcu.host_semaphore_r());
        mcu.step_cycles(32);

        let mut io = StateIo::save();
        mcu.state(&mut io);
        let buf = io.into_bytes();
        let mut restored = Taito68705Mcu::new(&rom);
        let mut io = StateIo::load(buf);
        restored.state(&mut io);
        assert_eq!(restored.host_semaphore_r(), mcu.host_semaphore_r());
    }
}
