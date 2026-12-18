//! Wave 4 V60/V70 and YM2608 (OPNA) arcade boards.
//!
//! Registers all 7 drivers and their complete audited MAME `mame0289` parent + clone manifests:
//! - `sega_s32`: Sega System 32 & System Multi 32 (`segas32`, `segas32_video`, `segas32_roms`, `segas32_cd`)
//! - `seta_ssv`: Seta / Sammy / Visco SSV (`ssv`, `ssv_roms`)
//! - `jaleco_ms32`: Jaleco MegaSystem 32 (`ms32`, `ms32_roms`)
//! - `jaleco_bnstars`: Jaleco Vs. Janshi Brandnew Stars (`ms32`, `ms32_roms`)
//! - `vsystem_pipedrm`: Video System Pipe Dream / Hatris (`pipedrm`)
//! - `vsystem_tail2nos`: Video System Tail to Nose / Super Formula (`tail2nos`)
//! - `snk_mechatt`: SNK Mechanized Attack (`mechatt`)
#![forbid(unsafe_code)]

pub mod mechatt;
pub mod ms32;
pub mod ms32_roms;
pub mod pipedrm;
pub mod segas32;
pub mod segas32_cd;
pub mod segas32_roms;
pub mod segas32_video;
pub mod ssv;
pub mod ssv_roms;
pub mod tail2nos;

use cab_rom::{LoadedRomSet, RomSetDesc, SetDisks};

use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig};

fn create_ssv(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    ssv::SsvDriver::new(rom_set, config).map(|d| Box::new(d) as Box<dyn ArcadeDriver>)
}

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: "sega_s32",
        family_name: "Sega System 32 / Multi 32",
        create: segas32::SegaS32Driver::new,
    },
    DriverFactory {
        driver_id: "seta_ssv",
        family_name: "Seta / Sammy / Visco SSV",
        create: create_ssv,
    },
    DriverFactory {
        driver_id: "jaleco_ms32",
        family_name: "Jaleco MegaSystem 32",
        create: ms32::create_ms32,
    },
    DriverFactory {
        driver_id: "jaleco_bnstars",
        family_name: "Jaleco Vs. Janshi Brandnew Stars",
        create: ms32::create_bnstars,
    },
    DriverFactory {
        driver_id: "vsystem_pipedrm",
        family_name: "Video System Pipe Dream / Hatris",
        create: pipedrm::create,
    },
    DriverFactory {
        driver_id: "vsystem_tail2nos",
        family_name: "Video System Tail to Nose",
        create: tail2nos::create,
    },
    DriverFactory {
        driver_id: "snk_mechatt",
        family_name: "SNK Mechanized Attack",
        create: mechatt::create,
    },
];

/// Returns all registered board driver factories in this family.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// Returns all static ROM set descriptors in this family.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::with_capacity(
        segas32_roms::SEGA_S32_ROM_SETS.len()
            + ssv_roms::ROM_SETS.len()
            + ms32_roms::MS32_ROM_SETS.len()
            + ms32_roms::BNSTARS_ROM_SETS.len()
            + pipedrm::ROM_SETS.len()
            + tail2nos::ROM_SETS.len()
            + mechatt::ROM_SETS.len(),
    );
    out.extend(segas32_roms::SEGA_S32_ROM_SETS.iter());
    out.extend(ssv_roms::ROM_SETS.iter());
    out.extend(ms32_roms::MS32_ROM_SETS.iter().copied());
    out.extend(ms32_roms::BNSTARS_ROM_SETS.iter().copied());
    out.extend(pipedrm::ROM_SETS.iter().copied());
    out.extend(tail2nos::ROM_SETS.iter().copied());
    out.extend(mechatt::ROM_SETS.iter().copied());
    out
}

/// Returns the disks of the sets in this family that have them.
#[must_use]
pub fn disk_sets() -> Vec<&'static SetDisks> {
    segas32_cd::DISK_SETS.iter().collect()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use cab_rom::{
        EmptyRomSource, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
        build_stored_zip, load_rom_set,
    };
    use forge_state::StateIo;

    use super::*;
    use crate::FrameInput;

    #[test]
    fn manifests_are_unique_and_well_formed() {
        let sets = rom_sets();
        assert!(!sets.is_empty());

        let driver_ids: HashSet<&str> = drivers().iter().map(|d| d.driver_id).collect();
        assert_eq!(driver_ids.len(), 7);

        let mut names = HashSet::new();
        for set in &sets {
            assert!(
                names.insert(set.shortname),
                "duplicate shortname '{}' in cab-v60",
                set.shortname
            );
            assert!(
                driver_ids.contains(set.driver_id),
                "set '{}' references unknown driver_id '{}'",
                set.shortname,
                set.driver_id
            );
            assert!(!set.description.is_empty(), "empty description for '{}'", set.shortname);
            assert!(!set.regions.is_empty(), "no regions for '{}'", set.shortname);
            assert!(set.screen.width > 0 && set.screen.height > 0);
            assert!(set.screen.refresh_hz > 20.0 && set.screen.refresh_hz < 120.0);
        }

        // Every clone parent must exist in cab-v60, except `tp2m32` whose parent `tetrisp2`
        // lives in `cab-mid90s` (`jaleco/tetrisp2.cpp`).
        for set in &sets {
            if let Some(parent) = set.parent {
                if set.shortname == "tp2m32" && parent == "tetrisp2" {
                    continue;
                }
                assert!(
                    names.contains(parent),
                    "clone '{}' references unknown parent '{}'",
                    set.shortname,
                    parent
                );
            }
        }
    }

    #[test]
    fn driver_counts_match_audited_mame0289() {
        let count_for = |id: &str| -> (usize, usize) {
            let mut parents = 0usize;
            let mut clones = 0usize;
            for s in rom_sets() {
                if s.driver_id == id {
                    if s.parent.is_none() {
                        parents += 1;
                    } else {
                        clones += 1;
                    }
                }
            }
            (parents, clones)
        };
        assert_eq!(count_for("sega_s32"), (24, 39));
        assert_eq!(count_for("seta_ssv"), (26, 7));
        assert_eq!(count_for("jaleco_ms32"), (13, 8));
        assert_eq!(count_for("jaleco_bnstars"), (1, 0));
        assert_eq!(count_for("vsystem_pipedrm"), (2, 5));
        assert_eq!(count_for("vsystem_tail2nos"), (1, 3));
        assert_eq!(count_for("snk_mechatt"), (1, 3));
    }

    fn build_synthetic_loaded(
        desc: &'static RomSetDesc,
        files: &[(&str, Vec<u8>)],
    ) -> LoadedRomSet {
        let zip_inputs: Vec<(&str, &[u8])> =
            files.iter().map(|(n, d)| (*n, d.as_slice())).collect();
        let zip = build_stored_zip(&zip_inputs);
        load_rom_set(desc, &zip, &EmptyRomSource).expect("synthetic ROM load failed")
    }

    fn verify_driver_roundtrip(desc: &'static RomSetDesc, files: &[(&str, Vec<u8>)]) {
        let loaded = build_synthetic_loaded(desc, files);
        let cfg = DriverConfig::default();
        let mut drv = crate::registry::create_driver(&loaded, &cfg)
            .unwrap_or_else(|e| panic!("failed to create driver {}: {e}", desc.driver_id));
        assert!(!drv.hardware_summary().is_empty());

        let input = FrameInput::default();
        drv.step_frame(&input, true, true);
        let vf = drv.video_frame();
        assert!(vf.width > 0 && vf.height > 0);
        assert_eq!(vf.rgba.len(), (vf.width * vf.height * 4) as usize);

        // Save state after frame 1, step 2 more frames, reload state, step 2 more frames -> identical!
        let mut save_io = StateIo::save();
        drv.state(&mut save_io);
        assert!(save_io.failed().is_none(), "savestate save failed for {}", desc.driver_id);
        let snap = save_io.into_bytes();
        assert!(!snap.is_empty());

        drv.step_frame(&input, true, true);
        drv.step_frame(&input, true, true);
        let fb_a = drv.video_frame().rgba.to_vec();
        let aud_a = drv.audio_samples().to_vec();

        let mut load_io = StateIo::load(snap);
        drv.state(&mut load_io);
        assert!(
            load_io.failed().is_none(),
            "savestate load failed for {}: {:?}",
            desc.driver_id,
            load_io.failed()
        );

        drv.step_frame(&input, true, true);
        drv.step_frame(&input, true, true);
        let fb_b = drv.video_frame().rgba.to_vec();
        let aud_b = drv.audio_samples().to_vec();

        assert_eq!(fb_a, fb_b, "video determinism mismatch for {}", desc.driver_id);
        assert_eq!(aud_a, aud_b, "audio determinism mismatch for {}", desc.driver_id);

        // Reset must also run cleanly.
        drv.reset();
        drv.step_frame(&input, true, true);
    }

    #[test]
    fn synthetic_roundtrip_all_seven_drivers() {
        // 1. sega_s32 (System 32: `svf`)
        static S32_SYNTH_REGS: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x20_0000,
                fill_byte: 0xCD, // V60 NOP
                entries: &[RomEntry {
                    name: "main.bin",
                    size: 0x2_0000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "soundcpu",
                total_size: 0x40_0000,
                fill_byte: 0x00, // Z80 NOP
                entries: &[RomEntry {
                    name: "snd.bin",
                    size: 0x2_0000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc { name: "tiles", total_size: 0x1000, fill_byte: 0, entries: &[] },
            RomRegionDesc { name: "sprites", total_size: 0x1000, fill_byte: 0xFF, entries: &[] },
        ];
        static S32_SYNTH: RomSetDesc = RomSetDesc {
            shortname: "svf",
            parent: None,
            bios: None,
            description: "Synthetic System 32",
            year: "1994",
            manufacturer: "Sega",
            driver_id: "sega_s32",
            screen: ScreenSpec {
                width: 416,
                height: 224,
                refresh_hz: 60.0,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 3,
            uses_pointer: false,
            uses_analog: false,
            regions: S32_SYNTH_REGS,
        };
        verify_driver_roundtrip(
            &S32_SYNTH,
            &[("main.bin", vec![0xCDu8; 0x2_0000]), ("snd.bin", vec![0x00u8; 0x2_0000])],
        );

        // 1b. sega_s32 (Multi 32: `orunners`)
        static M32_SYNTH_REGS: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x20_0000,
                fill_byte: 0xCD,
                entries: &[RomEntry {
                    name: "main.bin",
                    size: 0x2_0000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "soundcpu",
                total_size: 0x8_0000,
                fill_byte: 0x00,
                entries: &[RomEntry {
                    name: "snd.bin",
                    size: 0x2_0000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc { name: "tiles", total_size: 0x1000, fill_byte: 0, entries: &[] },
            RomRegionDesc { name: "sprites", total_size: 0x1000, fill_byte: 0xFF, entries: &[] },
            RomRegionDesc { name: "sega", total_size: 0x1000, fill_byte: 0x00, entries: &[] },
        ];
        static M32_SYNTH: RomSetDesc = RomSetDesc {
            shortname: "orunners",
            parent: None,
            bios: None,
            description: "Synthetic Multi 32",
            year: "1992",
            manufacturer: "Sega",
            driver_id: "sega_s32",
            screen: ScreenSpec {
                width: 416,
                height: 224,
                refresh_hz: 60.0,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 4,
            uses_pointer: false,
            uses_analog: true,
            regions: M32_SYNTH_REGS,
        };
        verify_driver_roundtrip(
            &M32_SYNTH,
            &[("main.bin", vec![0xCDu8; 0x2_0000]), ("snd.bin", vec![0x00u8; 0x2_0000])],
        );

        // 2. seta_ssv
        static SSV_SYNTH_REGS: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x8_0000,
                fill_byte: 0xCD,
                entries: &[RomEntry {
                    name: "main.bin",
                    size: 0x8_0000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc { name: "gfx1", total_size: 0x1000, fill_byte: 0, entries: &[] },
            RomRegionDesc { name: "es5506", total_size: 0x1000, fill_byte: 0, entries: &[] },
        ];
        static SSV_SYNTH: RomSetDesc = RomSetDesc {
            shortname: "vasara",
            parent: None,
            bios: None,
            description: "Synthetic SSV",
            year: "2000",
            manufacturer: "Visco",
            driver_id: "seta_ssv",
            screen: ScreenSpec {
                width: 336,
                height: 240,
                refresh_hz: 60.0,
                orientation: Orientation::Rotate270,
            },
            players: 2,
            buttons: 3,
            uses_pointer: false,
            uses_analog: false,
            regions: SSV_SYNTH_REGS,
        };
        verify_driver_roundtrip(&SSV_SYNTH, &[("main.bin", vec![0xCDu8; 0x8_0000])]);

        // 3. jaleco_ms32
        static MS32_SYNTH_REGS: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x8_0000,
                fill_byte: 0xCD,
                entries: &[RomEntry {
                    name: "main.bin",
                    size: 0x8_0000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x2_0000,
                fill_byte: 0x00,
                entries: &[RomEntry {
                    name: "snd.bin",
                    size: 0x2_0000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc { name: "gfx1", total_size: 0x1000, fill_byte: 0, entries: &[] },
            RomRegionDesc { name: "gfx2", total_size: 0x1000, fill_byte: 0, entries: &[] },
            RomRegionDesc { name: "gfx3", total_size: 0x1000, fill_byte: 0, entries: &[] },
            RomRegionDesc { name: "gfx4", total_size: 0x1000, fill_byte: 0, entries: &[] },
            RomRegionDesc { name: "ymf271", total_size: 0x1000, fill_byte: 0, entries: &[] },
        ];
        static MS32_SYNTH: RomSetDesc = RomSetDesc {
            shortname: "gratia",
            parent: None,
            bios: None,
            description: "Synthetic MS32",
            year: "1996",
            manufacturer: "Jaleco",
            driver_id: "jaleco_ms32",
            screen: ScreenSpec {
                width: 320,
                height: 224,
                refresh_hz: 59.406,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 3,
            uses_pointer: false,
            uses_analog: false,
            regions: MS32_SYNTH_REGS,
        };
        verify_driver_roundtrip(
            &MS32_SYNTH,
            &[("main.bin", vec![0xCDu8; 0x8_0000]), ("snd.bin", vec![0x00u8; 0x2_0000])],
        );

        // 4. jaleco_bnstars
        static BNST_SYNTH: RomSetDesc = RomSetDesc {
            shortname: "bnstars1",
            parent: None,
            bios: None,
            description: "Synthetic BnStars",
            year: "1996",
            manufacturer: "Jaleco",
            driver_id: "jaleco_bnstars",
            screen: ScreenSpec {
                width: 320,
                height: 224,
                refresh_hz: 59.406,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 3,
            uses_pointer: false,
            uses_analog: false,
            regions: MS32_SYNTH_REGS,
        };
        verify_driver_roundtrip(
            &BNST_SYNTH,
            &[("main.bin", vec![0xCDu8; 0x8_0000]), ("snd.bin", vec![0x00u8; 0x2_0000])],
        );

        // 5. vsystem_pipedrm
        static PIPEDRM_SYNTH_REGS: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x2_0000,
                fill_byte: 0x00,
                entries: &[RomEntry {
                    name: "main.bin",
                    size: 0x2_0000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x1_0000,
                fill_byte: 0x00,
                entries: &[RomEntry {
                    name: "snd.bin",
                    size: 0x1_0000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc { name: "gfx1", total_size: 0x1000, fill_byte: 0, entries: &[] },
            RomRegionDesc { name: "gfx2", total_size: 0x1000, fill_byte: 0, entries: &[] },
            RomRegionDesc { name: "gfx3", total_size: 0x1000, fill_byte: 0, entries: &[] },
        ];
        static PIPEDRM_SYNTH: RomSetDesc = RomSetDesc {
            shortname: "pipedrm",
            parent: None,
            bios: None,
            description: "Synthetic Pipe Dream",
            year: "1990",
            manufacturer: "Video System",
            driver_id: "vsystem_pipedrm",
            screen: ScreenSpec {
                width: 352,
                height: 240,
                refresh_hz: 59.1856,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 2,
            uses_pointer: false,
            uses_analog: false,
            regions: PIPEDRM_SYNTH_REGS,
        };
        verify_driver_roundtrip(
            &PIPEDRM_SYNTH,
            &[("main.bin", vec![0x00u8; 0x2_0000]), ("snd.bin", vec![0x00u8; 0x1_0000])],
        );

        // 6. vsystem_tail2nos (68000 reset vector -> 0x4E71 NOP loop)
        let mut m68k_rom = vec![0u8; 0x2_0000];
        // Initial SSP = 0x0010_4000, PC = 0x0000_0100
        m68k_rom[0..4].copy_from_slice(&0x0010_4000u32.to_be_bytes());
        m68k_rom[4..8].copy_from_slice(&0x0000_0100u32.to_be_bytes());
        for off in (0x100..0x200).step_by(2) {
            m68k_rom[off] = 0x4E;
            m68k_rom[off + 1] = 0x71; // NOP
        }
        // BRA.S -2 at 0x200
        m68k_rom[0x200] = 0x60;
        m68k_rom[0x201] = 0xFE;

        static T2N_SYNTH_REGS: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x2_0000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "main.bin",
                    size: 0x2_0000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x1_0000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "snd.bin",
                    size: 0x1_0000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc { name: "gfx1", total_size: 0x1000, fill_byte: 0, entries: &[] },
            RomRegionDesc { name: "gfx2", total_size: 0x1000, fill_byte: 0, entries: &[] },
            RomRegionDesc { name: "gfx3", total_size: 0x1000, fill_byte: 0, entries: &[] },
            RomRegionDesc { name: "ymsnd", total_size: 0x1000, fill_byte: 0, entries: &[] },
        ];
        static T2N_SYNTH: RomSetDesc = RomSetDesc {
            shortname: "tail2nos",
            parent: None,
            bios: None,
            description: "Synthetic Tail to Nose",
            year: "1989",
            manufacturer: "Video System",
            driver_id: "vsystem_tail2nos",
            screen: ScreenSpec {
                width: 320,
                height: 224,
                refresh_hz: 60.0,
                orientation: Orientation::Horizontal,
            },
            players: 1,
            buttons: 2,
            uses_pointer: false,
            uses_analog: true,
            regions: T2N_SYNTH_REGS,
        };
        verify_driver_roundtrip(
            &T2N_SYNTH,
            &[("main.bin", m68k_rom.clone()), ("snd.bin", vec![0x00u8; 0x1_0000])],
        );

        // 7. snk_mechatt
        static MECHATT_SYNTH_REGS: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x2_0000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "main.bin",
                    size: 0x2_0000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x1_0000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "snd.bin",
                    size: 0x1_0000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc { name: "gfx1", total_size: 0x1000, fill_byte: 0, entries: &[] },
            RomRegionDesc { name: "gfx2", total_size: 0x1000, fill_byte: 0, entries: &[] },
            RomRegionDesc { name: "gfx3", total_size: 0x1000, fill_byte: 0, entries: &[] },
            RomRegionDesc { name: "gfx4", total_size: 0x1000, fill_byte: 0, entries: &[] },
            RomRegionDesc { name: "ymsnd:adpcmb", total_size: 0x1000, fill_byte: 0, entries: &[] },
        ];
        static MECHATT_SYNTH: RomSetDesc = RomSetDesc {
            shortname: "mechatt",
            parent: None,
            bios: None,
            description: "Synthetic Mechanized Attack",
            year: "1989",
            manufacturer: "SNK",
            driver_id: "snk_mechatt",
            screen: ScreenSpec {
                width: 256,
                height: 224,
                refresh_hz: 59.1856,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 2,
            uses_pointer: true,
            uses_analog: false,
            regions: MECHATT_SYNTH_REGS,
        };
        verify_driver_roundtrip(
            &MECHATT_SYNTH,
            &[("main.bin", m68k_rom), ("snd.bin", vec![0x00u8; 0x1_0000])],
        );
    }
}
