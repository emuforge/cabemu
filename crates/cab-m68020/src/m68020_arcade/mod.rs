//! Wave 4 MC68020 arcade board family (`taito_f3`, `itech32`, `psikyo`,
//! `cps1bl_pic`, `dreamwld`, `rabbit`, `macrossp`).

pub mod cps1bl_pic;
pub mod dreamwld;
pub mod itech32;
mod itech32_manifests;
pub mod macrossp;
pub mod psikyo;
mod psikyo_manifests;
pub mod rabbit;
pub mod shared;
pub mod taito_en;
pub mod taito_f3;
mod taito_f3_manifests;
pub mod taito_f3_video;

use cab_rom::{LoadedRomSet, RomSetDesc};

use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig};

fn create_taito_f3(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(taito_f3::TaitoF3Driver::new(roms, config)?))
}

fn create_itech32(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(itech32::Itech32Driver::new(roms, config)?))
}

fn create_psikyo(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut drv = psikyo::PsikyoDriver::new(roms)?;
    drv.apply_config(config);
    Ok(Box::new(drv))
}

fn create_cps1bl_pic(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(cps1bl_pic::Cps1blPicDriver::new(roms, config)?))
}

fn create_dreamwld(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(dreamwld::DreamwldDriver::new(roms, config)?))
}

fn create_rabbit(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(rabbit::RabbitDriver::new(roms, config)?))
}

fn create_macrossp(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(macrossp::MacrosspDriver::new(roms, config)?))
}

/// All registered Wave 4 MC68020 board driver factories.
static M68020_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: "taito_f3",
        family_name: "Taito F3 System",
        create: create_taito_f3,
    },
    DriverFactory {
        driver_id: "itech32",
        family_name: "Incredible Technologies 32-bit",
        create: create_itech32,
    },
    DriverFactory {
        driver_id: "psikyo",
        family_name: "Psikyo 68EC020 Arcade",
        create: create_psikyo,
    },
    DriverFactory {
        driver_id: "cps1bl_pic",
        family_name: "CPS-1 Bootleg (PIC16C57)",
        create: create_cps1bl_pic,
    },
    DriverFactory {
        driver_id: "dreamwld",
        family_name: "Dream World / SemiCom 68020",
        create: create_dreamwld,
    },
    DriverFactory {
        driver_id: "rabbit",
        family_name: "Aorn / Metro Rabbit (I5000)",
        create: create_rabbit,
    },
    DriverFactory {
        driver_id: "macrossp",
        family_name: "NMK Macross Plus",
        create: create_macrossp,
    },
];

/// Returns all registered board driver factories in this family.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    M68020_DRIVERS
}

/// Returns all static ROM set descriptors in this family.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::with_capacity(
        taito_f3_manifests::ROM_SETS.len()
            + itech32_manifests::ROM_SETS.len()
            + psikyo_manifests::ROM_SETS.len()
            + cps1bl_pic::ROM_SETS.len()
            + dreamwld::ROM_SETS.len()
            + rabbit::ROM_SETS.len()
            + macrossp::ROM_SETS.len(),
    );
    for set in taito_f3_manifests::ROM_SETS {
        out.push(set);
    }
    for set in itech32_manifests::ROM_SETS {
        out.push(set);
    }
    for set in psikyo_manifests::ROM_SETS {
        out.push(set);
    }
    for set in &cps1bl_pic::ROM_SETS {
        out.push(set);
    }
    for set in &dreamwld::ROM_SETS {
        out.push(set);
    }
    for set in &rabbit::ROM_SETS {
        out.push(set);
    }
    for set in &macrossp::ROM_SETS {
        out.push(set);
    }
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use cab_rom::{
        EmptyRomSource, Orientation, RomEntry, RomFlags, RomRegionDesc, ScreenSpec,
        build_stored_zip, load_rom_set,
    };
    use forge_state::StateIo;

    use super::*;
    use crate::FrameInput;
    use crate::registry::{all_drivers, all_rom_sets, create_driver};

    const CROSS_CRATE_PARENTS: &[&str] = &["dino", "punisher", "slammast", "wof", "spacedx"];

    #[test]
    fn catalog_counts_and_integrity() {
        let drvs = drivers();
        assert_eq!(drvs.len(), 7);

        assert_eq!(taito_f3_manifests::ROM_SETS.len(), 100);
        assert_eq!(itech32_manifests::ROM_SETS.len(), 89);
        assert_eq!(psikyo_manifests::ROM_SETS.len(), 19);
        assert_eq!(cps1bl_pic::ROM_SETS.len(), 10);
        assert_eq!(dreamwld::ROM_SETS.len(), 7);
        assert_eq!(rabbit::ROM_SETS.len(), 4);
        assert_eq!(macrossp::ROM_SETS.len(), 2);

        let sets = rom_sets();
        assert_eq!(sets.len(), 231);

        let mut seen_drivers = HashSet::new();
        for drv in all_drivers() {
            assert!(seen_drivers.insert(drv.driver_id), "duplicate driver_id: {}", drv.driver_id);
        }

        let mut seen_shortnames = HashSet::new();
        for set in all_rom_sets() {
            assert!(
                seen_shortnames.insert(set.shortname),
                "duplicate shortname: {}",
                set.shortname
            );
        }

        let mut local_parents = 0usize;
        let mut clones = 0usize;
        for set in &sets {
            assert!(
                seen_drivers.contains(set.driver_id),
                "unknown driver_id '{}' for '{}'",
                set.driver_id,
                set.shortname
            );
            assert!(set.screen.width > 0 && set.screen.height > 0);
            assert!(set.screen.refresh_hz > 0.0);
            assert!(!set.regions.is_empty(), "{} has no regions", set.shortname);
            if let Some(p) = set.parent {
                clones += 1;
                assert!(
                    seen_shortnames.contains(p) || CROSS_CRATE_PARENTS.contains(&p),
                    "clone '{}' references unknown parent '{}'",
                    set.shortname,
                    p
                );
            } else {
                local_parents += 1;
            }
        }
        assert_eq!(local_parents, 65);
        assert_eq!(clones, 166);
    }

    fn synthetic_m68k_prog(size: usize, ssp: u32, pc: u32) -> Vec<u8> {
        let mut buf = vec![0u8; size];
        buf[0..4].copy_from_slice(&ssp.to_be_bytes());
        buf[4..8].copy_from_slice(&pc.to_be_bytes());
        let pc_off = (pc as usize) & (size - 1);
        if pc_off + 2 <= size {
            // BRA.S -2 (infinite self-loop)
            buf[pc_off] = 0x60;
            buf[pc_off + 1] = 0xFE;
        }
        buf
    }

    fn build_synthetic_set(
        desc: &'static RomSetDesc,
        main_ssp: u32,
        main_pc: u32,
        sound_is_m68k: bool,
    ) -> LoadedRomSet {
        let mut files: Vec<(&'static str, Vec<u8>)> = Vec::new();
        for reg in desc.regions {
            for entry in reg.entries {
                let mut data = vec![0u8; entry.size];
                if (reg.name == "maincpu" || reg.name == "maindata") && entry.offset == 0 {
                    data = synthetic_m68k_prog(entry.size, main_ssp, main_pc);
                } else if (reg.name == "audiocpu" || reg.name == "soundcpu") && entry.offset == 0 {
                    if sound_is_m68k {
                        data = synthetic_m68k_prog(entry.size, 0x0000_1000, 0x0000_0100);
                    } else if entry.size >= 4 {
                        // Z80 JR -2 (0x18 0xFE) and 6809 reset vector at end -> 0xFE00 with BRA -2 (0x20 0xFE)
                        data[0] = 0x18;
                        data[1] = 0xFE;
                        let n = data.len();
                        data[n - 2] = 0xFF;
                        data[n - 1] = 0x00;
                        if n >= 0x102 {
                            data[n - 0x100] = 0x20;
                            data[n - 0xFF] = 0xFE;
                        }
                    }
                }
                files.push((entry.name, data));
            }
        }
        let refs: Vec<(&str, &[u8])> = files.iter().map(|(n, d)| (*n, d.as_slice())).collect();
        let zip = build_stored_zip(&refs);
        load_rom_set(desc, &zip, &EmptyRomSource).expect("synthetic set loads")
    }

    fn verify_driver_lifecycle(mut drv: Box<dyn ArcadeDriver>) {
        assert!(!drv.hardware_summary().is_empty());
        let input = FrameInput::default();
        drv.step_frame(&input, true, true);
        let vf = drv.video_frame();
        assert!(vf.width > 0 && vf.height > 0);
        assert_eq!(vf.rgba.len(), (vf.width * vf.height * 4) as usize);
        assert!(!drv.audio_samples().is_empty());

        // Savestate roundtrip determinism check: save -> step 2 frames -> load -> step 2 frames.
        let mut save_io = StateIo::save();
        drv.state(&mut save_io);
        assert!(save_io.failed().is_none());
        let saved = save_io.into_bytes();
        assert!(!saved.is_empty());

        drv.step_frame(&input, true, true);
        drv.step_frame(&input, true, true);
        let expected_rgba = drv.video_frame().rgba.to_vec();
        let expected_audio = drv.audio_samples().to_vec();

        let mut load_io = StateIo::load(saved);
        drv.state(&mut load_io);
        assert!(load_io.failed().is_none(), "savestate load failed: {:?}", load_io.failed());
        drv.step_frame(&input, true, true);
        drv.step_frame(&input, true, true);
        assert_eq!(drv.video_frame().rgba, expected_rgba.as_slice());
        assert_eq!(drv.audio_samples(), expected_audio.as_slice());

        drv.reset();
        drv.step_frame(&input, false, false);
    }

    const fn syn_entry(name: &'static str, size: usize) -> RomEntry {
        RomEntry { name, size, crc32: 0, offset: 0, flags: RomFlags::NONE }
    }

    static SYN_F3_MAIN: [RomEntry; 1] = [syn_entry("main.bin", 0x10000)];
    static SYN_F3_AUDIO: [RomEntry; 1] = [syn_entry("audio.bin", 0x10000)];
    static SYN_F3_GFX: [RomEntry; 1] = [syn_entry("gfx.bin", 0x2000)];
    static SYN_F3_SPR: [RomEntry; 1] = [syn_entry("spr.bin", 0x2000)];
    static SYN_F3_SND: [RomEntry; 1] = [syn_entry("snd.bin", 0x2000)];
    static SYN_F3_REGIONS: [RomRegionDesc; 5] = [
        RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0, entries: &SYN_F3_MAIN },
        RomRegionDesc {
            name: "audiocpu",
            total_size: 0x10000,
            fill_byte: 0,
            entries: &SYN_F3_AUDIO,
        },
        RomRegionDesc { name: "gfx", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_GFX },
        RomRegionDesc { name: "sprites", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_SPR },
        RomRegionDesc { name: "ensoniq", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_SND },
    ];
    static SYN_F3_DESC: RomSetDesc = RomSetDesc {
        shortname: "bublbob2",
        parent: None,
        bios: None,
        description: "Synthetic Taito F3",
        year: "1994",
        manufacturer: "Taito",
        driver_id: "taito_f3",
        screen: ScreenSpec {
            width: 320,
            height: 232,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &SYN_F3_REGIONS,
    };

    static SYN_F3_BL_REGIONS: [RomRegionDesc; 4] = [
        RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0, entries: &SYN_F3_MAIN },
        RomRegionDesc { name: "tilemap", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_GFX },
        RomRegionDesc { name: "sprites", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_SPR },
        RomRegionDesc { name: "oki", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_SND },
    ];
    static SYN_F3_BL_DESC: RomSetDesc = RomSetDesc {
        shortname: "bubsymphb",
        parent: Some("bublbob2"),
        bios: None,
        description: "Synthetic Taito F3 Bootleg OKI",
        year: "1994",
        manufacturer: "bootleg",
        driver_id: "taito_f3",
        screen: ScreenSpec {
            width: 320,
            height: 232,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &SYN_F3_BL_REGIONS,
    };

    static SYN_IT32_REGIONS: [RomRegionDesc; 4] = [
        RomRegionDesc {
            name: "maindata",
            total_size: 0x10000,
            fill_byte: 0,
            entries: &SYN_F3_MAIN,
        },
        RomRegionDesc {
            name: "soundcpu",
            total_size: 0x10000,
            fill_byte: 0,
            entries: &SYN_F3_AUDIO,
        },
        RomRegionDesc { name: "grom", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_GFX },
        RomRegionDesc { name: "ensoniq.0", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_SND },
    ];
    static SYN_IT32_REV1_DESC: RomSetDesc = RomSetDesc {
        shortname: "timekill",
        parent: None,
        bios: None,
        description: "Synthetic ITech32 68000",
        year: "1992",
        manufacturer: "Strata",
        driver_id: "itech32",
        screen: ScreenSpec {
            width: 384,
            height: 240,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 5,
        uses_pointer: false,
        uses_analog: false,
        regions: &SYN_IT32_REGIONS,
    };
    static SYN_IT32_REV2_DESC: RomSetDesc = RomSetDesc {
        shortname: "gt98",
        parent: None,
        bios: None,
        description: "Synthetic ITech32 68EC020",
        year: "1998",
        manufacturer: "Incredible Technologies",
        driver_id: "itech32",
        screen: ScreenSpec {
            width: 384,
            height: 240,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 3,
        uses_pointer: true,
        uses_analog: true,
        regions: &SYN_IT32_REGIONS,
    };

    static SYN_PSIKYO_REGIONS: [RomRegionDesc; 5] = [
        RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0, entries: &SYN_F3_MAIN },
        RomRegionDesc {
            name: "audiocpu",
            total_size: 0x10000,
            fill_byte: 0,
            entries: &SYN_F3_AUDIO,
        },
        RomRegionDesc { name: "sprites", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_SPR },
        RomRegionDesc { name: "tiles", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_GFX },
        RomRegionDesc { name: "ymsnd", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_SND },
    ];
    static SYN_PSIKYO_DESC: RomSetDesc = RomSetDesc {
        shortname: "s1945",
        parent: None,
        bios: None,
        description: "Synthetic Psikyo",
        year: "1995",
        manufacturer: "Psikyo",
        driver_id: "psikyo",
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
        regions: &SYN_PSIKYO_REGIONS,
    };

    static SYN_CPS1BL_REGIONS: [RomRegionDesc; 4] = [
        RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0, entries: &SYN_F3_MAIN },
        RomRegionDesc { name: "gfx", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_GFX },
        RomRegionDesc { name: "pic", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_SPR },
        RomRegionDesc { name: "oki", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_SND },
    ];
    static SYN_CPS1BL_DESC: RomSetDesc = RomSetDesc {
        shortname: "dinopic",
        parent: Some("dino"),
        bios: None,
        description: "Synthetic CPS1BL PIC",
        year: "1993",
        manufacturer: "bootleg",
        driver_id: "cps1bl_pic",
        screen: ScreenSpec {
            width: 384,
            height: 224,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 3,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: &SYN_CPS1BL_REGIONS,
    };

    static SYN_DREAMWLD_REGIONS: [RomRegionDesc; 5] = [
        RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0, entries: &SYN_F3_MAIN },
        RomRegionDesc { name: "gfx1", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_GFX },
        RomRegionDesc { name: "gfx2", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_SPR },
        RomRegionDesc { name: "oki1", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_SND },
        RomRegionDesc { name: "oki2", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_SND },
    ];
    static SYN_DREAMWLD_DESC: RomSetDesc = RomSetDesc {
        shortname: "dreamwld",
        parent: None,
        bios: None,
        description: "Synthetic Dream World",
        year: "2000",
        manufacturer: "SemiCom",
        driver_id: "dreamwld",
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &SYN_DREAMWLD_REGIONS,
    };

    static SYN_RABBIT_REGIONS: [RomRegionDesc; 4] = [
        RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0, entries: &SYN_F3_MAIN },
        RomRegionDesc { name: "gfx1", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_GFX },
        RomRegionDesc { name: "gfx2", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_SPR },
        RomRegionDesc { name: "i5000", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_SND },
    ];
    static SYN_RABBIT_DESC: RomSetDesc = RomSetDesc {
        shortname: "rabbit",
        parent: None,
        bios: None,
        description: "Synthetic Rabbit",
        year: "1997",
        manufacturer: "Aorn / Electronic Arts",
        driver_id: "rabbit",
        screen: ScreenSpec {
            width: 320,
            height: 224,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: &SYN_RABBIT_REGIONS,
    };

    static SYN_MACROSSP_REGIONS: [RomRegionDesc; 5] = [
        RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0, entries: &SYN_F3_MAIN },
        RomRegionDesc {
            name: "audiocpu",
            total_size: 0x10000,
            fill_byte: 0,
            entries: &SYN_F3_AUDIO,
        },
        RomRegionDesc { name: "sprites", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_SPR },
        RomRegionDesc { name: "tiles", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_GFX },
        RomRegionDesc { name: "es5506", total_size: 0x2000, fill_byte: 0, entries: &SYN_F3_SND },
    ];
    static SYN_MACROSSP_DESC: RomSetDesc = RomSetDesc {
        shortname: "macrossp",
        parent: None,
        bios: None,
        description: "Synthetic Macross Plus",
        year: "1996",
        manufacturer: "MOSS / Banpresto",
        driver_id: "macrossp",
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 60.0,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &SYN_MACROSSP_REGIONS,
    };

    #[test]
    fn taito_f3_en_and_bootleg_lifecycle_and_savestate() {
        let cfg = DriverConfig::default();
        let loaded = build_synthetic_set(&SYN_F3_DESC, 0x0040_1000, 0x0000_0100, true);
        let drv = create_driver(&loaded, &cfg).expect("taito_f3 creates");
        verify_driver_lifecycle(drv);

        let loaded_bl = build_synthetic_set(&SYN_F3_BL_DESC, 0x0040_1000, 0x0000_0100, false);
        let drv_bl = create_driver(&loaded_bl, &cfg).expect("taito_f3 bootleg creates");
        verify_driver_lifecycle(drv_bl);
    }

    #[test]
    fn itech32_rev1_and_rev2_lifecycle_and_savestate() {
        let cfg = DriverConfig::default();
        let loaded1 = build_synthetic_set(&SYN_IT32_REV1_DESC, 0x0000_1000, 0x0000_0100, false);
        let drv1 = create_driver(&loaded1, &cfg).expect("itech32 rev1 creates");
        verify_driver_lifecycle(drv1);

        let loaded2 = build_synthetic_set(&SYN_IT32_REV2_DESC, 0x0000_1000, 0x0000_0100, false);
        let drv2 = create_driver(&loaded2, &cfg).expect("itech32 rev2 creates");
        verify_driver_lifecycle(drv2);
    }

    #[test]
    fn psikyo_lifecycle_and_savestate() {
        let cfg = DriverConfig::default();
        let loaded = build_synthetic_set(&SYN_PSIKYO_DESC, 0x00FE_1000, 0x0000_0100, false);
        let drv = create_driver(&loaded, &cfg).expect("psikyo creates");
        verify_driver_lifecycle(drv);
    }

    #[test]
    fn cps1bl_pic_lifecycle_and_savestate() {
        let cfg = DriverConfig::default();
        let loaded = build_synthetic_set(&SYN_CPS1BL_DESC, 0x00FF_1000, 0x0000_0100, false);
        let drv = create_driver(&loaded, &cfg).expect("cps1bl_pic creates");
        verify_driver_lifecycle(drv);
    }

    #[test]
    fn dreamwld_lifecycle_and_savestate() {
        let cfg = DriverConfig::default();
        let loaded = build_synthetic_set(&SYN_DREAMWLD_DESC, 0x0040_1000, 0x0000_0100, false);
        let drv = create_driver(&loaded, &cfg).expect("dreamwld creates");
        verify_driver_lifecycle(drv);
    }

    #[test]
    fn rabbit_lifecycle_and_savestate() {
        let cfg = DriverConfig::default();
        let loaded = build_synthetic_set(&SYN_RABBIT_DESC, 0x00FF_1000, 0x0000_0100, false);
        let drv = create_driver(&loaded, &cfg).expect("rabbit creates");
        verify_driver_lifecycle(drv);
    }

    #[test]
    fn macrossp_lifecycle_and_savestate() {
        let cfg = DriverConfig::default();
        let loaded = build_synthetic_set(&SYN_MACROSSP_DESC, 0x0020_1000, 0x0000_0100, true);
        let drv = create_driver(&loaded, &cfg).expect("macrossp creates");
        verify_driver_lifecycle(drv);
    }
}
