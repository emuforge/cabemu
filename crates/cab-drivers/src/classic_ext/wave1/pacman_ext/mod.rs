//! Extended Pac-Man (`pacman_ext`), Sega Pengo (`pengo`), and Bally/Midway Jr. Pac-Man
//! (`jrpacman`) arcade board drivers.
//!
//! Covers all 116 ROM sets across audited MAME `mame0289` (`BSD-3-Clause`):
//! - `pacman_ext`: 104 remaining sets from `src/mame/pacman/pacman.cpp`
//! - `pengo`: all 10 sets from `src/mame/pacman/pengo.cpp`
//! - `jrpacman`: all 2 sets from `src/mame/pacman/jrpacman.cpp`

pub mod common;
pub mod decrypt;
pub mod jrpacman;
pub mod manifests_pacman;
pub mod manifests_pengo_jr;
#[allow(clippy::module_inception)]
pub mod pacman_ext;
pub mod pengo;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static PACMAN_EXT_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: pacman_ext::DRIVER_ID,
        family_name: "Namco Pac-Man Extended Hardware",
        create: pacman_ext::create_driver,
    },
    DriverFactory {
        driver_id: pengo::DRIVER_ID,
        family_name: "Sega Pengo Hardware",
        create: pengo::create_driver,
    },
    DriverFactory {
        driver_id: jrpacman::DRIVER_ID,
        family_name: "Bally/Midway Jr. Pac-Man Hardware",
        create: jrpacman::create_driver,
    },
];

/// Returns all board driver factories provided by the Pac-Man extended family.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    PACMAN_EXT_DRIVERS
}

/// Returns all static ROM set descriptors provided by the Pac-Man extended family.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out =
        Vec::with_capacity(manifests_pacman::ROM_SETS.len() + manifests_pengo_jr::ROM_SETS.len());
    out.extend_from_slice(manifests_pacman::ROM_SETS);
    out.extend_from_slice(manifests_pengo_jr::ROM_SETS);
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use cab_rom::{
        EmptyRomSource, LoadedRomSet, RomEntry, RomRegionDesc, RomSetDesc, build_stored_zip,
        load_rom_set,
    };
    use forge_state::StateIo;

    use super::*;
    use crate::{ArcadeDriver, DriverConfig, FrameInput};

    fn make_synthetic_loaded_set(orig: &'static RomSetDesc) -> LoadedRomSet {
        let mut zip_files: Vec<(String, Vec<u8>)> = Vec::new();
        let mut synth_regions: Vec<RomRegionDesc> = Vec::new();
        let mut seen_names = HashSet::new();

        for reg in orig.regions {
            let mut synth_entries: Vec<RomEntry> = Vec::new();
            for entry in reg.entries {
                if seen_names.insert(entry.name.to_owned()) {
                    let mut buf = vec![0u8; entry.size];
                    if reg.name.contains("maincpu") || reg.name == "bigeprom" {
                        if orig.shortname != "drivfrcp" && buf.len() >= 12 {
                            let prog = [
                                0x3E, 0x01, 0x32, 0x00, 0x50, 0x32, 0x40, 0x90, 0xFB, 0x76, 0x18,
                                0xFD,
                            ];
                            buf[..prog.len()].copy_from_slice(&prog);
                        }
                    } else {
                        for (i, b) in buf.iter_mut().enumerate() {
                            *b = ((i * 17 + 3) & 0xFF) as u8;
                        }
                    }
                    zip_files.push((entry.name.to_owned(), buf));
                }
                synth_entries.push(RomEntry {
                    name: entry.name,
                    size: entry.size,
                    crc32: 0,
                    offset: entry.offset,
                    flags: entry.flags,
                });
            }
            synth_regions.push(RomRegionDesc {
                name: reg.name,
                total_size: reg.total_size,
                fill_byte: reg.fill_byte,
                entries: Box::leak(synth_entries.into_boxed_slice()),
            });
        }

        let refs: Vec<(&str, &[u8])> =
            zip_files.iter().map(|(n, b)| (n.as_str(), b.as_slice())).collect();
        let zip = build_stored_zip(&refs);
        let desc: &'static RomSetDesc = Box::leak(Box::new(RomSetDesc {
            shortname: orig.shortname,
            parent: None,
            bios: None,
            description: orig.description,
            year: orig.year,
            manufacturer: orig.manufacturer,
            driver_id: orig.driver_id,
            screen: orig.screen,
            players: orig.players,
            buttons: orig.buttons,
            uses_pointer: orig.uses_pointer,
            uses_analog: orig.uses_analog,
            regions: Box::leak(synth_regions.into_boxed_slice()),
        }));
        load_rom_set(desc, &zip, &EmptyRomSource).expect("synthetic rom set loads")
    }

    fn verify_savestate_roundtrip(mut driver: Box<dyn ArcadeDriver>) {
        let input = FrameInput::default();
        for _ in 0..8 {
            driver.step_frame(&input, true, true);
        }
        let mut save_io = StateIo::save_into(Vec::new());
        driver.state(&mut save_io);
        assert!(save_io.failed().is_none(), "save failed: {:?}", save_io.failed());
        let snap1 = save_io.into_bytes();

        for _ in 0..6 {
            driver.step_frame(&input, true, true);
        }
        let expected_video = driver.video_frame().rgba.to_vec();
        let expected_audio = driver.audio_samples().to_vec();
        let mut save_after = StateIo::save_into(Vec::new());
        driver.state(&mut save_after);
        assert!(save_after.failed().is_none());
        let expected_post_state = save_after.into_bytes();

        // Restore snapshot and replay the exact same 6 frames.
        let mut load_io = StateIo::load(snap1);
        driver.state(&mut load_io);
        assert!(load_io.failed().is_none(), "load failed: {:?}", load_io.failed());

        for _ in 0..6 {
            driver.step_frame(&input, true, true);
        }
        assert_eq!(driver.video_frame().rgba, expected_video.as_slice());
        assert_eq!(driver.audio_samples(), expected_audio.as_slice());

        let mut save_replayed = StateIo::save_into(Vec::new());
        driver.state(&mut save_replayed);
        assert!(save_replayed.failed().is_none());
        assert_eq!(save_replayed.into_bytes(), expected_post_state);
    }

    #[test]
    fn pacman_ext_has_zero_duplicate_shortnames_across_all_drivers() {
        let own_drvs: HashSet<&str> = drivers().iter().map(|d| d.driver_id).collect();
        assert_eq!(own_drvs.len(), 3);
        assert!(own_drvs.contains("pacman_ext"));
        assert!(own_drvs.contains("pengo"));
        assert!(own_drvs.contains("jrpacman"));

        let mut other_shortnames: HashSet<&str> = HashSet::new();
        for set in crate::golden::rom_sets()
            .into_iter()
            .chain(crate::classic::rom_sets())
            .chain(crate::capcom::rom_sets())
            .chain(crate::cps1::rom_sets())
            .chain(crate::neogeo::rom_sets())
            .chain(crate::sega16::rom_sets())
            .chain(crate::taito::rom_sets())
            .chain(crate::shmup16::rom_sets())
            .chain(crate::namco_snk::rom_sets())
            .chain(crate::classic_ext::bally::rom_sets())
        {
            other_shortnames.insert(set.shortname);
        }

        let mut own_seen = HashSet::new();
        let sets = rom_sets();
        assert_eq!(sets.len(), 116);
        for s in sets {
            assert!(
                own_seen.insert(s.shortname),
                "duplicate shortname '{}' inside pacman_ext",
                s.shortname
            );
            assert!(
                !other_shortnames.contains(s.shortname),
                "shortname '{}' collides with an existing cab-drivers set",
                s.shortname
            );
            assert!(
                own_drvs.contains(s.driver_id),
                "set '{}' references unknown driver_id '{}'",
                s.shortname,
                s.driver_id
            );
            assert!(!s.regions.is_empty(), "set '{}' has empty regions", s.shortname);
        }
    }

    #[test]
    fn pengo_jrpacman_and_pacman_ext_savestates_roundtrip_deterministically() {
        let cfg = DriverConfig::default();

        // 1. Pengo (unencrypted)
        let pengo_loaded = make_synthetic_loaded_set(&manifests_pengo_jr::PENGO_DESC);
        let pengo_drv = pengo::create_driver(&pengo_loaded, &cfg).expect("pengo create");
        verify_savestate_roundtrip(pengo_drv);

        // 2. Pengo (315-5010 encrypted)
        let pengoa_loaded = make_synthetic_loaded_set(&manifests_pengo_jr::PENGOA_DESC);
        let pengoa_drv = pengo::create_driver(&pengoa_loaded, &cfg).expect("pengoa create");
        verify_savestate_roundtrip(pengoa_drv);

        // 3. Jr. Pac-Man
        let jr_loaded = make_synthetic_loaded_set(&manifests_pengo_jr::JRPACMAN_DESC);
        let jr_drv = jrpacman::create_driver(&jr_loaded, &cfg).expect("jrpacman create");
        verify_savestate_roundtrip(jr_drv);

        // 4. Pac-Man Extended (Z80: Crush Roller / Make Trax)
        let crush_loaded = make_synthetic_loaded_set(&manifests_pacman::CRUSH_DESC);
        let crush_drv = pacman_ext::create_driver(&crush_loaded, &cfg).expect("crush create");
        verify_savestate_roundtrip(crush_drv);

        // 5. Pac-Man Extended (S2650: Driving Force)
        let drv_loaded = make_synthetic_loaded_set(&manifests_pacman::DRIVFRCP_DESC);
        let drv_drv = pacman_ext::create_driver(&drv_loaded, &cfg).expect("drivfrcp create");
        verify_savestate_roundtrip(drv_drv);
    }

    #[test]
    fn decryption_routines_are_deterministic_and_non_trivial() {
        assert_eq!(decrypt::pacplus_decrypt_byte(0x0000, 0x00), 0x00);
        assert_eq!(decrypt::pacplus_decrypt_byte(0x0800, 0x00), 0x28);
        assert_eq!(decrypt::jumpshot_decrypt_byte(0x0000, 0x00), 0x00);
        assert_eq!(decrypt::jumpshot_decrypt_byte(0x0800, 0x00), 0x20);

        let mut jr_buf = vec![0u8; 0x10000];
        decrypt::init_jrpacman(&mut jr_buf);
        assert_eq!(jr_buf[0x00C1], 0x80);
        assert_eq!(jr_buf[0x00C0], 0x00);

        let raw = vec![0x5Au8; 0x8000];
        let (op_5007, dt_5007) = decrypt::decode_pengo_315_5007(&raw);
        assert_ne!(op_5007[0], dt_5007[0]);
        let (op_5010, dt_5010) = decrypt::decode_pengo_315_5010(&raw);
        assert_ne!(op_5010[0], dt_5010[0]);
    }
}
