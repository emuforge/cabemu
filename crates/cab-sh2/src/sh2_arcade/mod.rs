//! Wave 4 SH-2 arcade board family (`cps3`, `suprnova`, `psikyosh`, `psikyo4`).
//!
//! Covers:
//! - **Capcom CPS-3 (`cps3`)**: Street Fighter III (New Generation, 2nd Impact,
//!   3rd Strike), JoJo's Venture / Bizarre Adventure, Red Earth (61 sets: 7
//!   parents, 54 clones).
//! - **Super Kaneko Nova System (`suprnova`)**: Cyvern, Gals Panic S/S2/S3/4,
//!   Sengeki Striker, Puzz Loop, Jan Jan Paradise, Panic Street, Sarukani Hamu
//!   Zou, Sen-Know, and more with built-in clean-room SKNS BIOS HLE (41 sets:
//!   15 parents, 26 clones).
//! - **Psikyo SH-2 (`psikyosh`)**: Strikers 1945 II, Strikers 1945 III,
//!   Gunbird 2, Dragon Blaze, Sol Divide, Space Bomber, Daraku Tenshi, Mahjong
//!   G-Taste (16 sets: 10 parents, 6 clones).
//! - **Psikyo PS4 (`psikyo4`)**: Taisen Hot Gimmick series, Lode Runner: The
//!   Dig Fight, Quiz de Idol! Hot Debut (8 sets: 7 parents, 1 clone).

mod common;
mod cps3;
mod cps3_bios;
pub mod cps3_dev;
mod cps3_disks;
mod cps3_font;
mod cps3_manifest;
mod psikyo4;
mod psikyo4_manifest;
mod psikyosh;
mod psikyosh_manifest;
mod suprnova;
mod suprnova_manifest;

use cab_rom::{RomSetDesc, SetDisks};

use crate::registry::DriverFactory;

/// All registered Wave 4 SH-2 arcade board driver factories.
static SH2_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: cps3_manifest::DRIVER_ID,
        family_name: cps3_manifest::FAMILY_NAME,
        create: cps3::create_driver,
    },
    DriverFactory {
        driver_id: suprnova_manifest::DRIVER_ID,
        family_name: suprnova_manifest::FAMILY_NAME,
        create: suprnova::create_driver,
    },
    DriverFactory {
        driver_id: psikyosh_manifest::DRIVER_ID,
        family_name: psikyosh_manifest::FAMILY_NAME,
        create: psikyosh::create_driver,
    },
    DriverFactory {
        driver_id: psikyo4_manifest::DRIVER_ID,
        family_name: psikyo4_manifest::FAMILY_NAME,
        create: psikyo4::create_driver,
    },
];

/// Returns all registered board driver factories in this family.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    SH2_DRIVERS
}

/// Returns all static ROM set descriptors in this family.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::with_capacity(
        cps3_manifest::ROM_SETS.len()
            + suprnova_manifest::ROM_SETS.len()
            + psikyosh_manifest::ROM_SETS.len()
            + psikyo4_manifest::ROM_SETS.len(),
    );
    out.extend_from_slice(cps3_manifest::ROM_SETS);
    out.extend_from_slice(suprnova_manifest::ROM_SETS);
    out.extend_from_slice(psikyosh_manifest::ROM_SETS);
    out.extend_from_slice(psikyo4_manifest::ROM_SETS);
    out
}

/// Returns the disks of the sets in this family that have them.
#[must_use]
pub fn disk_sets() -> Vec<&'static SetDisks> {
    cps3_disks::DISK_SETS.iter().collect()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use cab_board::{DriverConfig, FrameInput};
    use cab_rom::{
        EmptyRomSource, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
        build_stored_zip, load_rom_set,
    };
    use forge_state::StateIo;

    use super::*;
    use crate::registry::create_driver;

    #[test]
    fn manifest_integrity_and_counts() {
        let drvs = drivers();
        assert_eq!(drvs.len(), 4);
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), 4);
        assert!(drv_ids.contains("cps3"));
        assert!(drv_ids.contains("suprnova"));
        assert!(drv_ids.contains("psikyosh"));
        assert!(drv_ids.contains("psikyo4"));

        let sets = rom_sets();
        assert_eq!(sets.len(), 126);

        let mut seen = HashSet::new();
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate shortname '{}'", s.shortname);
            assert!(
                drv_ids.contains(s.driver_id),
                "unknown driver_id '{}' on set '{}'",
                s.driver_id,
                s.shortname
            );
            let mut region_names = HashSet::new();
            for r in s.regions {
                assert!(
                    region_names.insert(r.name),
                    "duplicate region '{}' in set '{}'",
                    r.name,
                    s.shortname
                );
            }
        }

        // Every clone parent must exist in the catalog and be a parent itself.
        for s in &sets {
            if let Some(p) = s.parent {
                let parent_desc =
                    sets.iter().find(|cand| cand.shortname == p).unwrap_or_else(|| {
                        panic!("clone '{}' references missing parent '{p}'", s.shortname)
                    });
                assert!(
                    parent_desc.parent.is_none(),
                    "parent '{}' of '{}' is itself a clone",
                    p,
                    s.shortname
                );
            }
        }

        // Verify exact per-driver parent/clone counts.
        let count_for = |id: &str| -> (usize, usize) {
            let parents = sets.iter().filter(|s| s.driver_id == id && s.parent.is_none()).count();
            let clones = sets.iter().filter(|s| s.driver_id == id && s.parent.is_some()).count();
            (parents, clones)
        };
        assert_eq!(count_for("cps3"), (7, 54));
        assert_eq!(count_for("suprnova"), (15, 26));
        assert_eq!(count_for("psikyosh"), (10, 6));
        assert_eq!(count_for("psikyo4"), (7, 1));

        // Verify CPS-3 NO-CD vs CD set partition (18 NO-CD SIMM + 43 CD = 61).
        let nocd = cps3_manifest::ROM_SETS
            .iter()
            .filter(|s| !cps3_manifest::meta_for(s.shortname).is_cd_set)
            .count();
        let cd = cps3_manifest::ROM_SETS
            .iter()
            .filter(|s| cps3_manifest::meta_for(s.shortname).is_cd_set)
            .count();
        assert_eq!((nocd, cd), (18, 43));

        // No set names the cart's boot flash: the boot program is ours.
        for s in cps3_manifest::ROM_SETS {
            for r in s.regions {
                assert!(r.name.starts_with("simm"), "{} lists region {}", s.shortname, r.name);
                for e in r.entries {
                    assert!(!e.name.contains("29f400"), "{} lists {}", s.shortname, e.name);
                }
            }
        }
    }

    #[test]
    fn suprnova_rle_and_hit_asic_helpers() {
        // Test Kaneko RLE sprite decompression (bit 7 set = literal run of (code&0x7F)+1,
        // bit 7 clear = repeat run of (code&0x7F)+1 copies of next byte).
        // Stream: 0x82 1,2,3 (3 literals), 0x01 5 (2 copies of 5), 0x02 0 (3 copies of 0).
        let rle_rom = [0x82u8, 0x01, 0x02, 0x03, 0x01, 0x05, 0x02, 0x00];
        let mut out = vec![0xFFu8; 8];
        let next = suprnova::kaneko_rle_decode(&rle_rom, 0, 8, &mut out);
        assert_eq!(next, 8);
        assert_eq!(&out[..8], &[1, 2, 3, 5, 5, 0, 0, 0]);

        // Test HIT 3D bounding-box collision ASIC unlock & overlap flag.
        let mut hit = suprnova::HitAsic::new(b'J');
        assert_eq!(hit.disconnect, 1);
        hit.write_unlock(b'J', 0x0000_0000);
        assert_eq!(hit.disconnect, 0);
        hit.x1p = 10;
        hit.x1s = 20;
        hit.x2p = 15;
        hit.x2s = 10;
        hit.y1p = 10;
        hit.y1s = 20;
        hit.y2p = 15;
        hit.y2s = 10;
        hit.z1p = 0;
        hit.z1s = 10;
        hit.z2p = 5;
        hit.z2s = 10;
        hit.recalc();
        assert_ne!(hit.flag & 0x000F, 0);

        // Test clean-room SKNS BIOS HLE image generation.
        let cart = make_sh2_loop_rom(0x1000, 0x0400_0100, 0x060F_FFF0);
        let hle = suprnova::build_hle_bios(b'J', &cart);
        assert_eq!(hle.len(), 0x08_0000);
        assert_eq!(u32::from_be_bytes([hle[0], hle[1], hle[2], hle[3]]), 0x0000_0500);
        assert_eq!(&hle[0x420..0x429], b"FOR JAPAN");
    }

    #[test]
    fn eeprom_93c56x8_mirrors_256_bytes() {
        let mut ee = common::Eeprom93c56x8::new(0xA5);
        assert_eq!(ee.data().len(), 256);
        assert!(ee.data().iter().all(|&b| b == 0xA5));

        let mut payload = [0u8; 256];
        for (i, b) in payload.iter_mut().enumerate() {
            *b = i as u8;
        }
        ee.load(&payload);
        assert_eq!(ee.data(), &payload);

        let mut saved = StateIo::save();
        forge_state::Stateful::state(&mut ee, &mut saved);
        let bytes = saved.into_bytes();

        let mut ee2 = common::Eeprom93c56x8::new(0x00);
        let mut loader = StateIo::load(bytes);
        forge_state::Stateful::state(&mut ee2, &mut loader);
        assert!(loader.failed().is_none(), "state load failed: {:?}", loader.failed());
        assert_eq!(ee2.data(), &payload);
    }

    /// Builds a minimal big-endian SH-2 reset table + tight `BRA -2; NOP` loop.
    macro_rules! synth_simm {
        ($region:expr, $file:expr) => {
            RomRegionDesc {
                name: $region,
                total_size: 0x20_0000,
                fill_byte: 0xFF,
                entries: &[RomEntry {
                    name: $file,
                    size: 0x20_0000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            }
        };
    }

    fn make_sh2_loop_rom(size: usize, code_pc: u32, sp: u32) -> Vec<u8> {
        let mut rom = vec![0u8; size];
        // Vector 0: initial PC; Vector 1: initial SP.
        rom[0..4].copy_from_slice(&code_pc.to_be_bytes());
        rom[4..8].copy_from_slice(&sp.to_be_bytes());
        // At offset 0x100: BRA -2 (0xAFFE); NOP (0x0009).
        rom[0x100..0x102].copy_from_slice(&0xAFFEu16.to_be_bytes());
        rom[0x102..0x104].copy_from_slice(&0x0009u16.to_be_bytes());
        rom
    }

    fn verify_driver_step_and_savestate(desc: &'static RomSetDesc, files: &[(&str, &[u8])]) {
        let zip = build_stored_zip(files);
        let loaded = load_rom_set(desc, &zip, &EmptyRomSource).expect("synthetic ROM set loads");

        let mut drv = create_driver(&loaded, &DriverConfig::default()).expect("driver creates");
        assert!(!drv.hardware_summary().is_empty());

        let input = FrameInput::default();
        drv.step_frame(&input, true, true);
        let vf = drv.video_frame();
        assert_eq!(vf.rgba.len(), (vf.width * vf.height * 4) as usize);
        assert!(!drv.audio_samples().is_empty());

        // Save state after frame 1, advance to frame 2, capture frame 2 outputs.
        let mut save_io = StateIo::save();
        drv.state(&mut save_io);
        let snap = save_io.into_bytes();

        drv.step_frame(&input, true, true);
        let expected_rgba = drv.video_frame().rgba.to_vec();
        let expected_audio = drv.audio_samples().to_vec();

        // Advance another frame to mutate state, then restore snapshot and re-run frame 2.
        drv.step_frame(&input, false, false);
        let mut load_io = StateIo::load(snap);
        drv.state(&mut load_io);
        assert!(load_io.failed().is_none(), "savestate load failed: {:?}", load_io.failed());

        drv.step_frame(&input, true, true);
        assert_eq!(drv.video_frame().rgba, expected_rgba.as_slice());
        assert_eq!(drv.audio_samples(), expected_audio.as_slice());

        // Reset must succeed cleanly and remain steppable.
        drv.reset();
        drv.step_frame(&input, true, true);
    }

    #[test]
    fn cps3_synthetic_boot_and_savestate_roundtrip() {
        static SYNTH_CPS3: RomSetDesc = RomSetDesc {
            shortname: "cps3boot",
            parent: None,
            bios: None,
            description: "Synthetic CPS-3 Test",
            year: "1999",
            manufacturer: "Capcom",
            driver_id: "cps3",
            screen: ScreenSpec {
                width: 384,
                height: 224,
                refresh_hz: 59.599,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 6,
            uses_pointer: false,
            uses_analog: false,
            regions: &[
                synth_simm!("simm1.0", "c0"),
                synth_simm!("simm1.1", "c1"),
                synth_simm!("simm1.2", "c2"),
                synth_simm!("simm1.3", "c3"),
            ],
        };
        // A game program at 0x0600_0000 (unencrypted set): vectors, then a loop at +0x100.
        let game = make_sh2_loop_rom(0x200, 0x0600_0100, 0x0207_FFF0);
        let mut chips = vec![vec![0xFFu8; 0x20_0000]; 4];
        for (o, &b) in game.iter().enumerate() {
            chips[o % 4][o / 4] = b;
        }
        verify_driver_step_and_savestate(
            &SYNTH_CPS3,
            &[("c0", &chips[0]), ("c1", &chips[1]), ("c2", &chips[2]), ("c3", &chips[3])],
        );
    }

    #[test]
    fn suprnova_synthetic_hle_boot_without_skns_bios() {
        static SYNTH_SKNS: RomSetDesc = RomSetDesc {
            shortname: "cyvern",
            parent: None,
            bios: Some("skns"),
            description: "Synthetic SKNS HLE Test",
            year: "1998",
            manufacturer: "Kaneko",
            driver_id: "suprnova",
            screen: ScreenSpec {
                width: 320,
                height: 240,
                refresh_hz: 59.5971,
                orientation: Orientation::Rotate270,
            },
            players: 2,
            buttons: 3,
            uses_pointer: false,
            uses_analog: false,
            regions: &[
                RomRegionDesc {
                    name: "maincpu",
                    total_size: 0x08_0000,
                    fill_byte: 0x00,
                    entries: &[RomEntry {
                        name: "skns_bios.bin",
                        size: 0x08_0000,
                        crc32: 0,
                        offset: 0,
                        flags: RomFlags::BIOS_OPTIONAL,
                    }],
                },
                RomRegionDesc {
                    name: "game",
                    total_size: 0x10_0000,
                    fill_byte: 0x00,
                    entries: &[RomEntry {
                        name: "prog.bin",
                        size: 0x10_0000,
                        crc32: 0,
                        offset: 0,
                        flags: RomFlags::NONE,
                    }],
                },
                RomRegionDesc {
                    name: "tiles0",
                    total_size: 0x01_0000,
                    fill_byte: 0x00,
                    entries: &[RomEntry {
                        name: "tiles0.bin",
                        size: 0x01_0000,
                        crc32: 0,
                        offset: 0,
                        flags: RomFlags::NONE,
                    }],
                },
                RomRegionDesc {
                    name: "tiles1",
                    total_size: 0x01_0000,
                    fill_byte: 0x00,
                    entries: &[RomEntry {
                        name: "tiles1.bin",
                        size: 0x01_0000,
                        crc32: 0,
                        offset: 0,
                        flags: RomFlags::NONE,
                    }],
                },
                RomRegionDesc {
                    name: "spritegen",
                    total_size: 0x01_0000,
                    fill_byte: 0x00,
                    entries: &[RomEntry {
                        name: "sprites.bin",
                        size: 0x01_0000,
                        crc32: 0,
                        offset: 0,
                        flags: RomFlags::NONE,
                    }],
                },
                RomRegionDesc {
                    name: "ymz",
                    total_size: 0x01_0000,
                    fill_byte: 0x00,
                    entries: &[RomEntry {
                        name: "ymz.bin",
                        size: 0x01_0000,
                        crc32: 0,
                        offset: 0,
                        flags: RomFlags::NONE,
                    }],
                },
            ],
        };
        // Cart header at 0x0400_0000: entry point at 0x0400_0100, SP at 0x060F_FFF0.
        let prog = make_sh2_loop_rom(0x10_0000, 0x0400_0100, 0x060F_FFF0);
        let zeros = vec![0u8; 0x01_0000];
        verify_driver_step_and_savestate(
            &SYNTH_SKNS,
            &[
                ("prog.bin", &prog),
                ("tiles0.bin", &zeros),
                ("tiles1.bin", &zeros),
                ("sprites.bin", &zeros),
                ("ymz.bin", &zeros),
            ],
        );
    }

    #[test]
    fn psikyosh_synthetic_boot_and_savestate_roundtrip() {
        static SYNTH_PSH: RomSetDesc = RomSetDesc {
            shortname: "s1945ii",
            parent: None,
            bios: None,
            description: "Synthetic Psikyo SH-2 Test",
            year: "1997",
            manufacturer: "Psikyo",
            driver_id: "psikyosh",
            screen: ScreenSpec {
                width: 320,
                height: 224,
                refresh_hz: 60.0,
                orientation: Orientation::Rotate270,
            },
            players: 2,
            buttons: 3,
            uses_pointer: false,
            uses_analog: false,
            regions: &[
                RomRegionDesc {
                    name: "maincpu",
                    total_size: 0x08_0000,
                    fill_byte: 0x00,
                    entries: &[RomEntry {
                        name: "main.bin",
                        size: 0x08_0000,
                        crc32: 0,
                        offset: 0,
                        flags: RomFlags::NONE,
                    }],
                },
                RomRegionDesc {
                    name: "sprites",
                    total_size: 0x01_0000,
                    fill_byte: 0x00,
                    entries: &[RomEntry {
                        name: "spr.bin",
                        size: 0x01_0000,
                        crc32: 0,
                        offset: 0,
                        flags: RomFlags::NONE,
                    }],
                },
                RomRegionDesc {
                    name: "ymf",
                    total_size: 0x01_0000,
                    fill_byte: 0x00,
                    entries: &[RomEntry {
                        name: "ymf.bin",
                        size: 0x01_0000,
                        crc32: 0,
                        offset: 0,
                        flags: RomFlags::NONE,
                    }],
                },
            ],
        };
        let main = make_sh2_loop_rom(0x08_0000, 0x0000_0100, 0x060F_FFF0);
        let zeros = vec![0u8; 0x01_0000];
        verify_driver_step_and_savestate(
            &SYNTH_PSH,
            &[("main.bin", &main), ("spr.bin", &zeros), ("ymf.bin", &zeros)],
        );
    }

    #[test]
    fn psikyo4_synthetic_boot_and_savestate_roundtrip() {
        static SYNTH_PS4: RomSetDesc = RomSetDesc {
            shortname: "loderndf",
            parent: None,
            bios: None,
            description: "Synthetic Psikyo PS4 Test",
            year: "2000",
            manufacturer: "Psikyo",
            driver_id: "psikyo4",
            screen: ScreenSpec {
                width: 320,
                height: 224,
                refresh_hz: 60.0,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 3,
            uses_pointer: false,
            uses_analog: false,
            regions: &[
                RomRegionDesc {
                    name: "maincpu",
                    total_size: 0x08_0000,
                    fill_byte: 0x00,
                    entries: &[RomEntry {
                        name: "main.bin",
                        size: 0x08_0000,
                        crc32: 0,
                        offset: 0,
                        flags: RomFlags::NONE,
                    }],
                },
                RomRegionDesc {
                    name: "gfx1",
                    total_size: 0x01_0000,
                    fill_byte: 0x00,
                    entries: &[RomEntry {
                        name: "gfx.bin",
                        size: 0x01_0000,
                        crc32: 0,
                        offset: 0,
                        flags: RomFlags::NONE,
                    }],
                },
                RomRegionDesc {
                    name: "ymf",
                    total_size: 0x01_0000,
                    fill_byte: 0x00,
                    entries: &[RomEntry {
                        name: "ymf.bin",
                        size: 0x01_0000,
                        crc32: 0,
                        offset: 0,
                        flags: RomFlags::NONE,
                    }],
                },
            ],
        };
        let main = make_sh2_loop_rom(0x08_0000, 0x0000_0100, 0x060F_FFF0);
        let zeros = vec![0u8; 0x01_0000];
        verify_driver_step_and_savestate(
            &SYNTH_PS4,
            &[("main.bin", &main), ("gfx.bin", &zeros), ("ymf.bin", &zeros)],
        );
    }
}
