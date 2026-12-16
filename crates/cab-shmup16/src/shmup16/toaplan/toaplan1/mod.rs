//! Toaplan 1 arcade board drivers (`toaplan1`, `rallybik`, `fireshrk`, `pipibibs`).

pub mod driver;
pub mod roms;
pub mod tms32010;
pub mod video;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;
use crate::shmup16::toaplan::toaplan1::driver::{
    DRIVER_ID_FIRESHRK, DRIVER_ID_PIPIBIBS, DRIVER_ID_RALLYBIK, DRIVER_ID_TOAPLAN1,
    create_pipibibs, create_toaplan1,
};

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: DRIVER_ID_TOAPLAN1,
        family_name: "Toaplan 1 (BCU/FCU, M68000 + Z80/HD647180 + YM3812)",
        create: create_toaplan1,
    },
    DriverFactory {
        driver_id: DRIVER_ID_RALLYBIK,
        family_name: "Toaplan Rally Bike (BCU/SCU, M68000 + Z80 + YM3812)",
        create: create_toaplan1,
    },
    DriverFactory {
        driver_id: DRIVER_ID_FIRESHRK,
        family_name: "Toaplan Fire Shark (BCU/FCU, M68000 + HD647180 + YM3812)",
        create: create_toaplan1,
    },
    DriverFactory {
        driver_id: DRIVER_ID_PIPIBIBS,
        family_name: "Toaplan Pipi & Bibis (GP9001, M68000 + Z80 + YM3812)",
        create: create_pipibibs,
    },
];

/// Returns all registered Toaplan 1 driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// Returns all static ROM set descriptors for Toaplan 1 boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    roms::ROM_SETS.to_vec()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use cab_rom::{
        EmptyRomSource, LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc,
        ScreenSpec, build_stored_zip, load_rom_set,
    };
    use forge_state::StateIo;

    use super::*;
    use crate::{DriverConfig, FrameInput};

    fn make_synthetic_loaded(shortname: &'static str, driver_id: &'static str) -> LoadedRomSet {
        static SYNTH_MAIN_ENTRY: &[RomEntry] = &[RomEntry {
            name: "main.bin",
            size: 0x400,
            crc32: 0,
            offset: 0,
            flags: RomFlags::NONE,
        }];
        static SYNTH_AUDIO_ENTRY: &[RomEntry] = &[RomEntry {
            name: "audio.bin",
            size: 0x400,
            crc32: 0,
            offset: 0,
            flags: RomFlags::NONE,
        }];
        static SYNTH_REGIONS: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x400,
                fill_byte: 0,
                entries: SYNTH_MAIN_ENTRY,
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x400,
                fill_byte: 0,
                entries: SYNTH_AUDIO_ENTRY,
            },
        ];

        let desc: &'static RomSetDesc = Box::leak(Box::new(RomSetDesc {
            shortname,
            parent: None,
            bios: None,
            description: "Synthetic Toaplan 1 Test",
            year: "1989",
            manufacturer: "Toaplan",
            driver_id,
            screen: ScreenSpec {
                width: 320,
                height: 240,
                refresh_hz: 57.6132,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 2,
            uses_pointer: false,
            uses_analog: false,
            regions: SYNTH_REGIONS,
        }));

        let mut main_bytes = vec![0u8; 0x400];
        main_bytes[0..4].copy_from_slice(&0x0008_0400u32.to_be_bytes());
        main_bytes[4..8].copy_from_slice(&0x0000_0010u32.to_be_bytes());
        main_bytes[0x10] = 0x60;
        main_bytes[0x11] = 0xFE;

        let mut audio_bytes = vec![0u8; 0x400];
        audio_bytes[0] = 0x18;
        audio_bytes[1] = 0xFE;

        let zip = build_stored_zip(&[
            ("main.bin", main_bytes.as_slice()),
            ("audio.bin", audio_bytes.as_slice()),
        ]);
        load_rom_set(desc, &zip, &EmptyRomSource).expect("synthetic ROM set loads")
    }

    #[test]
    fn toaplan1_manifests_are_unique_and_have_valid_parents() {
        let drvs = drivers();
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drvs.len(), 4);

        let sets = rom_sets();
        assert_eq!(sets.len(), 35);
        let mut seen = HashSet::new();
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate shortname '{}'", s.shortname);
            assert!(drv_ids.contains(s.driver_id), "unknown driver '{}'", s.driver_id);
        }
        for s in &sets {
            if let Some(p) = s.parent {
                assert!(seen.contains(p), "orphan clone '{}' -> '{}'", s.shortname, p);
            }
        }
    }

    #[test]
    fn toaplan1_drivers_roundtrip_savestates_deterministically() {
        let cfg = DriverConfig::default();
        let input = FrameInput::default();
        for (shortname, driver_id) in [
            ("truxton", DRIVER_ID_TOAPLAN1),
            ("rallybik", DRIVER_ID_RALLYBIK),
            ("fireshrk", DRIVER_ID_FIRESHRK),
            ("pipibibs", DRIVER_ID_PIPIBIBS),
            ("demonwld", DRIVER_ID_TOAPLAN1),
        ] {
            let loaded = make_synthetic_loaded(shortname, driver_id);
            let factory =
                drivers().iter().find(|f| f.driver_id == driver_id).expect("driver factory exists");
            let mut drv = (factory.create)(&loaded, &cfg).expect("driver created");
            for _ in 0..4 {
                drv.step_frame(&input, true, true);
            }
            let mut save_io = StateIo::save();
            drv.state(&mut save_io);
            let blob = save_io.into_bytes();

            drv.step_frame(&input, true, true);
            let expected_video = drv.video_frame().rgba.to_vec();
            let expected_audio = drv.audio_samples().to_vec();

            let mut load_io = StateIo::load(blob);
            drv.state(&mut load_io);
            assert!(
                load_io.failed().is_none(),
                "{shortname} state load failed: {:?}",
                load_io.failed()
            );

            drv.step_frame(&input, true, true);
            assert_eq!(
                drv.video_frame().rgba,
                expected_video.as_slice(),
                "{shortname} video mismatch"
            );
            assert_eq!(
                drv.audio_samples(),
                expected_audio.as_slice(),
                "{shortname} audio mismatch"
            );
        }
    }
}
