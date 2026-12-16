//! Irem Z80 / M6803 classic arcade board drivers (`m62`, `vigilant`, `travrusa`,
//! `m58`, `m52`, `m63`, `m57`, `m80`, `olibochu`).

pub mod irem_audio;
pub mod m52;
pub mod m52_roms;
pub mod m57;
pub mod m57_roms;
pub mod m58;
pub mod m58_roms;
pub mod m62;
pub mod m62_roms;
pub mod m63;
pub mod m63_roms;
pub mod m80;
pub mod m80_roms;
pub mod olibochu;
pub mod olibochu_roms;
pub mod travrusa;
pub mod travrusa_roms;
pub mod vigilant;
pub mod vigilant_roms;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: m62::DRIVER_ID,
        family_name: "Irem M62 (Kung-Fu Master / Lode Runner / Kid Niki / Spelunker)",
        create: m62::create,
    },
    DriverFactory {
        driver_id: vigilant::DRIVER_ID,
        family_name: "Irem M75/M77 (Vigilante / Kickle Cubicle / Buccaneers / Bowmen)",
        create: vigilant::create,
    },
    DriverFactory {
        driver_id: travrusa::DRIVER_ID,
        family_name: "Irem M52/M62-derived (Traverse USA / Shot Rider)",
        create: travrusa::create,
    },
    DriverFactory {
        driver_id: m58::DRIVER_ID,
        family_name: "Irem M58 (10-Yard Fight)",
        create: m58::create,
    },
    DriverFactory {
        driver_id: m52::DRIVER_ID,
        family_name: "Irem M52 (Moon Patrol / Alpha One)",
        create: m52::create,
    },
    DriverFactory {
        driver_id: m63::DRIVER_ID,
        family_name: "Irem M63 (Wily Tower / Atomic Boy / Fighting Basketball)",
        create: m63::create,
    },
    DriverFactory {
        driver_id: m57::DRIVER_ID,
        family_name: "Irem M57 (Tropical Angel)",
        create: m57::create,
    },
    DriverFactory {
        driver_id: m80::DRIVER_ID,
        family_name: "Irem M80 (Match It / Shisensho / Sichuan II)",
        create: m80::create,
    },
    DriverFactory {
        driver_id: olibochu::DRIVER_ID,
        family_name: "Irem Olibochu (Oli-Boo-Chu / Punching Kid)",
        create: olibochu::create,
    },
];

/// Returns all registered Irem Z80/M6803 arcade board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// Returns all static ROM set descriptors for Irem Z80/M6803 arcade boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend_from_slice(m62_roms::ROM_SETS);
    out.extend_from_slice(vigilant_roms::ROM_SETS);
    out.extend_from_slice(travrusa_roms::ROM_SETS);
    out.extend_from_slice(m58_roms::ROM_SETS);
    out.extend_from_slice(m52_roms::ROM_SETS);
    out.extend_from_slice(m63_roms::ROM_SETS);
    out.extend_from_slice(m57_roms::ROM_SETS);
    out.extend_from_slice(m80_roms::ROM_SETS);
    out.extend_from_slice(olibochu_roms::ROM_SETS);
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use forge_state::{StateIo, Stateful};

    use super::*;
    use crate::irem_seibu::irem_z80::irem_audio::{IremAudio, IremAudioVariant};

    #[test]
    fn irem_z80_registry_and_manifest_integrity() {
        let drvs = drivers();
        assert_eq!(drvs.len(), 9);
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), 9);

        let sets = rom_sets();
        assert_eq!(sets.len(), 73);
        let mut seen = HashSet::new();
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate shortname {}", s.shortname);
            assert!(drv_ids.contains(s.driver_id), "unknown driver {}", s.driver_id);
        }
        for s in &sets {
            if let Some(parent) = s.parent {
                assert!(seen.contains(parent), "clone {} missing parent {}", s.shortname, parent);
            }
        }
    }

    #[test]
    fn irem_audio_idle_floor_and_state_roundtrip() {
        // Minimal 32 KiB sound ROM: reset vector -> $7000, $7000: BRA $7000 (0x20, 0xFE).
        let mut rom = vec![0x01u8; 0x8000];
        rom[0x7000] = 0x20;
        rom[0x7001] = 0xFE;
        rom[0x7FFE] = 0x70;
        rom[0x7FFF] = 0x00;

        let mut audio = IremAudio::new(IremAudioVariant::M52Small, rom.clone());
        audio.begin_frame();
        audio.step_e_cycles(15_000, true);
        let samples = audio.finish_frame(56.7376, true);
        assert!(!samples.is_empty());
        assert!(samples.iter().all(|&s| s == 0), "idle IremAudio must have strictly zero floor");

        let mut save_io = StateIo::save();
        audio.state(&mut save_io);
        let blob = save_io.into_bytes();

        let mut restored = IremAudio::new(IremAudioVariant::M52Small, rom);
        let mut load_io = StateIo::load(blob);
        restored.state(&mut load_io);
        assert!(load_io.failed().is_none());

        audio.begin_frame();
        audio.step_e_cycles(15_000, true);
        let a = audio.finish_frame(56.7376, true).to_vec();

        restored.begin_frame();
        restored.step_e_cycles(15_000, true);
        let b = restored.finish_frame(56.7376, true).to_vec();
        assert_eq!(a, b);
    }
}
