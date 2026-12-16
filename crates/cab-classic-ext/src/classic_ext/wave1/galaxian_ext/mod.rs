//! Extended Galaxian, Scramble, Super Cobra, and Fast Freddie board drivers.
//!
//! Covers all remaining sets from audited MAME `mame0289` BSD-3-Clause
//! `galaxian/galaxian.cpp`, `galaxian/scramble.cpp`, `galaxian/scobra.cpp`,
//! and `galaxian/fastfred.cpp` not already registered in `crate::golden`.

pub mod audio;
pub mod boards;
pub mod decrypt;
pub mod fastfred;
pub mod meta;
pub mod roms_fastfred;
pub mod roms_galaxian;
pub mod roms_scramble;
pub mod video;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// All board driver factories provided by the Galaxian extended family.
static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: boards::GALAXIAN_EXT_DRIVER_ID,
        family_name: "Namco Galaxian Extended (Moon Cresta / Amidar / Super Cobra)",
        create: boards::create_driver,
    },
    DriverFactory {
        driver_id: boards::SCRAMBLE_EXT_DRIVER_ID,
        family_name: "Konami Scramble Extended (Mariner / Mars / Hunchback / Harem)",
        create: boards::create_driver,
    },
    DriverFactory {
        driver_id: boards::SCOBRA_EXT_DRIVER_ID,
        family_name: "Konami Super Cobra Extended (Strategy X / Rescue / Minefield)",
        create: boards::create_driver,
    },
    DriverFactory {
        driver_id: fastfred::DRIVER_ID,
        family_name: "Kaneko Fast Freddie / Jump Coaster / Imago",
        create: fastfred::create_driver,
    },
];

/// Returns all board driver factories provided by the Galaxian extended family.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// Returns all static ROM set descriptors provided by the Galaxian extended family.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::with_capacity(
        roms_galaxian::ROM_SETS.len()
            + roms_scramble::ROM_SETS.len()
            + roms_fastfred::ROM_SETS.len(),
    );
    out.extend_from_slice(roms_galaxian::ROM_SETS);
    out.extend_from_slice(roms_scramble::ROM_SETS);
    out.extend_from_slice(roms_fastfred::ROM_SETS);
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn galaxian_ext_manifests_have_no_duplicates_and_cover_flagships() {
        let drvs = drivers();
        assert_eq!(drvs.len(), 4);
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();

        let existing: HashSet<&str> = crate::golden::rom_sets()
            .into_iter()
            .chain(crate::classic::rom_sets())
            .map(|s| s.shortname)
            .collect();

        let mut seen = HashSet::new();
        for s in rom_sets() {
            assert!(seen.insert(s.shortname), "duplicate shortname '{}'", s.shortname);
            assert!(
                !existing.contains(s.shortname),
                "galaxian_ext shortname '{}' collides with golden/classic",
                s.shortname
            );
            assert!(
                drv_ids.contains(s.driver_id),
                "unknown driver_id '{}' on '{}'",
                s.driver_id,
                s.shortname
            );
        }

        for flagship in [
            "mooncrst", "amidar", "scobra", "fastfred", "uniwars", "pisces", "theend", "turtles",
            "jumpbug", "mshuttle", "stratgyx", "rescue", "minefld", "hunchbks",
        ] {
            assert!(seen.contains(flagship), "missing flagship set '{flagship}'");
        }
    }

    #[test]
    fn mooncrst_decryption_is_deterministic() {
        let input = [0x00u8, 0x02, 0x20, 0x22, 0xFF, 0xA5, 0x5A, 0x33];
        let mut out1 = [0u8; 8];
        let mut out2 = [0u8; 8];
        decrypt::decode_mooncrst(&input, &mut out1, 8);
        decrypt::decode_mooncrst(&input, &mut out2, 8);
        assert_eq!(out1, out2);
        assert_ne!(out1, input);
    }

    #[test]
    fn galaxian_ext_and_fastfred_savestate_roundtrip_is_deterministic() {
        use cab_rom::{
            EmptyRomSource, Orientation, RomEntry, RomFlags, RomRegionDesc, ScreenSpec,
            build_stored_zip, load_rom_set,
        };
        use forge_state::{StateIo, Stateful};

        use crate::{ArcadeDriver, DriverConfig, FrameInput};

        // 1. Verify discrete audio + PPI8255 deterministic state roundtrip
        let mut disc = audio::GalaxianDiscreteAudio::new();
        disc.write_lfo(0, 1);
        disc.write_sound_reg(0, 1);
        disc.write_sound_reg(3, 1);
        disc.write_sound_reg(5, 1);
        disc.write_pitch(0x40);
        let mut buf_a = vec![0i16; 728];
        disc.render_mono(&mut buf_a);
        assert!(
            buf_a.iter().any(|&s| s != 0),
            "discrete Galaxian audio must produce non-zero output"
        );

        let mut writer = StateIo::save();
        disc.state(&mut writer);
        let saved = writer.into_bytes();

        let mut disc_after = disc.clone();
        let mut buf_expected = vec![0i16; 728];
        disc_after.render_mono(&mut buf_expected);

        let mut disc_loaded = audio::GalaxianDiscreteAudio::new();
        let mut reader = StateIo::load(saved);
        disc_loaded.state(&mut reader);
        assert!(reader.failed().is_none());
        let mut buf_loaded = vec![0i16; 728];
        disc_loaded.render_mono(&mut buf_loaded);
        assert_eq!(buf_expected, buf_loaded, "GalaxianDiscreteAudio reload must be bit-identical");

        let mut ppi = audio::Ppi8255::default();
        ppi.reset();
        let _ = ppi.write(3, 0x80);
        let _ = ppi.write(0, 0x5A);
        let _ = ppi.write(1, 0xA5);
        let mut pw = StateIo::save();
        ppi.state(&mut pw);
        let pbytes = pw.into_bytes();
        let mut ppi2 = audio::Ppi8255::default();
        let mut pr = StateIo::load(pbytes);
        ppi2.state(&mut pr);
        assert!(pr.failed().is_none());
        assert_eq!(ppi2.read(0, 0, 0, 0), 0x5A);
        assert_eq!(ppi2.read(1, 0, 0, 0), 0xA5);

        // 2. Verify synthetic FastfredDriver boot + savestate roundtrip
        static MAIN_ENT: &[RomEntry] = &[RomEntry {
            name: "main.rom",
            size: 0x1000,
            crc32: 0,
            offset: 0,
            flags: RomFlags::NONE,
        }];
        static GFX_ENT: &[RomEntry] = &[RomEntry {
            name: "gfx.rom",
            size: 0x0600,
            crc32: 0,
            offset: 0,
            flags: RomFlags::NONE,
        }];
        static PROM_ENT: &[RomEntry] = &[RomEntry {
            name: "prom.rom",
            size: 0x0300,
            crc32: 0,
            offset: 0,
            flags: RomFlags::NONE,
        }];
        static REGS: &[RomRegionDesc] = &[
            RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0, entries: MAIN_ENT },
            RomRegionDesc { name: "gfx1", total_size: 0x0600, fill_byte: 0, entries: GFX_ENT },
            RomRegionDesc { name: "gfx2", total_size: 0x0600, fill_byte: 0, entries: GFX_ENT },
            RomRegionDesc { name: "proms", total_size: 0x0300, fill_byte: 0, entries: PROM_ENT },
        ];
        static DESC: RomSetDesc = RomSetDesc {
            shortname: "fastfred_syn",
            parent: None,
            bios: None,
            description: "Synthetic Fastfred",
            year: "1982",
            manufacturer: "Test",
            driver_id: fastfred::DRIVER_ID,
            screen: ScreenSpec {
                width: 256,
                height: 224,
                refresh_hz: 60.0,
                orientation: Orientation::Rotate90,
            },
            players: 2,
            buttons: 2,
            uses_pointer: false,
            uses_analog: false,
            regions: REGS,
        };
        let mut rom = vec![0u8; 0x1000];
        // LD A, 0x01; LD (0xD000), A; JP 0x0000
        rom[0..8].copy_from_slice(&[0x3E, 0x01, 0x32, 0x00, 0xD0, 0xC3, 0x00, 0x00]);
        let gfx = vec![0xFFu8; 0x0600];
        let prom = vec![0x0Fu8; 0x0300];
        let zip = build_stored_zip(&[("main.rom", &rom), ("gfx.rom", &gfx), ("prom.rom", &prom)]);
        let loaded = load_rom_set(&DESC, &zip, &EmptyRomSource).expect("load synthetic fastfred");
        let mut drv = fastfred::FastfredDriver::new(&loaded, &DriverConfig::default()).unwrap();
        let input = FrameInput::default();
        drv.step_frame(&input, true, true);

        let mut io = StateIo::save();
        ArcadeDriver::state(&mut drv, &mut io);
        let blob = io.into_bytes();

        drv.step_frame(&input, true, true);
        let fb_expected = drv.video_frame().rgba.to_vec();

        let mut io = StateIo::load(blob);
        ArcadeDriver::state(&mut drv, &mut io);
        assert!(io.failed().is_none());
        drv.step_frame(&input, true, true);
        assert_eq!(fb_expected, drv.video_frame().rgba);
    }

    #[test]
    fn galaxian_ext_loads_a_state_saved_before_new_sinbad_7s_irq_was_kept() {
        use cab_rom::{
            EmptyRomSource, RomEntry, RomFlags, RomRegionDesc, build_stored_zip, load_rom_set,
        };
        use forge_state::StateIo;

        use crate::{ArcadeDriver, DriverConfig, FrameInput};

        static MAIN_ENT: &[RomEntry] = &[RomEntry {
            name: "main.rom",
            size: 0x1000,
            crc32: 0,
            offset: 0,
            flags: RomFlags::NONE,
        }];
        static GFX_ENT: &[RomEntry] = &[RomEntry {
            name: "gfx.rom",
            size: 0x3000,
            crc32: 0,
            offset: 0,
            flags: RomFlags::NONE,
        }];
        static PROM_ENT: &[RomEntry] = &[RomEntry {
            name: "prom.rom",
            size: 0x20,
            crc32: 0,
            offset: 0,
            flags: RomFlags::NONE,
        }];
        static REGS: &[RomRegionDesc] = &[
            RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0, entries: MAIN_ENT },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x10000,
                fill_byte: 0,
                entries: MAIN_ENT,
            },
            RomRegionDesc { name: "gfx1", total_size: 0x3000, fill_byte: 0, entries: GFX_ENT },
            RomRegionDesc { name: "proms", total_size: 0x20, fill_byte: 0, entries: PROM_ENT },
        ];
        let mut desc = *crate::classic_ext::rom_sets()
            .into_iter()
            .find(|d| d.shortname == "newsin7")
            .expect("newsin7 is listed");
        desc.regions = REGS;
        let desc: &'static RomSetDesc = Box::leak(Box::new(desc));
        let rom = vec![0u8; 0x1000];
        let gfx = vec![0u8; 0x3000];
        let prom = vec![0u8; 0x20];
        let zip = build_stored_zip(&[("main.rom", &rom), ("gfx.rom", &gfx), ("prom.rom", &prom)]);
        let loaded = load_rom_set(desc, &zip, &EmptyRomSource).expect("load synthetic newsin7");
        let mut drv = boards::GalaxianExtDriver::new(&loaded, &DriverConfig::default()).unwrap();
        drv.step_frame(&FrameInput::default(), false, false);

        let mut io = StateIo::save();
        ArcadeDriver::state(&mut drv, &mut io);
        let mut bytes = io.into_bytes();
        // The state as it was saved before the IRQ was kept: without its last byte.
        bytes.pop();
        let mut io = StateIo::load(bytes);
        ArcadeDriver::state(&mut drv, &mut io);
        assert_eq!(io.failed(), None);
    }
}
