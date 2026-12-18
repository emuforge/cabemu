//! Wave 4 Namco System 2, NA-1/NA-2, NB-1/NB-2, and 20 Year Reunion arcade boards.
//!
//! Shared Namco custom ASICs (`c116`, `c123`, `c148`, `c169`, `c355`, `c45`) are reused
//! cleanly across `namcos2` and `namconb1`.

pub mod c116;
pub mod c123;
pub mod c148;
pub mod c169;
pub mod c355;
pub mod c45;
pub mod namco_20pacgal;
pub mod namco_20pacgal_roms;
pub mod namcona1;
pub mod namcona1_roms;
pub mod namconb1;
pub mod namconb1_roms;
pub mod namcos2;
pub mod namcos2_asic;
pub mod namcos2_roms;

use cab_rom::{LoadedRomSet, RomSetDesc};

use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig};

fn create_namcos2(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(namcos2::NamcoS2Driver::new(rom_set, config)))
}

fn create_namcona1(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(namcona1::NamcoNa1Driver::new(rom_set, config)?))
}

fn create_namconb1(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(namconb1::NamcoNb1Driver::new(rom_set, config)?))
}

fn create_20pacgal(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(namco_20pacgal::Namco20PacGalDriver::new(rom_set, config)?))
}

static DRIVERS: &[DriverFactory] = &[
    DriverFactory { driver_id: "namcos2", family_name: "Namco System 2", create: create_namcos2 },
    DriverFactory {
        driver_id: "namcona1",
        family_name: "Namco NA-1 / NA-2",
        create: create_namcona1,
    },
    DriverFactory {
        driver_id: "namconb1",
        family_name: "Namco System NB-1 / NB-2",
        create: create_namconb1,
    },
    DriverFactory {
        driver_id: "namco_20pacgal",
        family_name: "Namco Ms. Pac-Man / Galaga - 20 Year Reunion",
        create: create_20pacgal,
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
        namcos2_roms::NAMCOS2_ROM_SETS.len()
            + namcona1_roms::ROM_SETS.len()
            + namconb1_roms::ROM_SETS.len()
            + namco_20pacgal_roms::ROM_SETS.len(),
    );
    out.extend(namcos2_roms::NAMCOS2_ROM_SETS.iter());
    out.extend(namcona1_roms::ROM_SETS.iter());
    out.extend(namconb1_roms::ROM_SETS.iter());
    out.extend(namco_20pacgal_roms::ROM_SETS.iter());
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use cab_rom::{
        EmptyRomSource, LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc,
        ScreenSpec, build_stored_zip, load_rom_set,
    };
    use forge_state::StateIo;

    use super::c45::NamcoC45Road;
    use super::c116::{ClipRect, NamcoC116};
    use super::c123::NamcoC123;
    use super::c148::{C148Event, NamcoC148};
    use super::c169::NamcoC169;
    use super::c355::NamcoC355;
    use super::namcos2::{S2GameType, read_finallap_prot, read_s2_key};
    use super::namcos2_asic::{
        NamcoC65C68Hle, NamcoS2Roz, NamcoS2Sprites, S2InputProfile, S2SpriteKind,
    };
    use super::{drivers, rom_sets};
    use crate::registry::create_driver;
    use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput};

    fn load_synth_set(desc: &'static RomSetDesc, files: &[(&str, &[u8])]) -> LoadedRomSet {
        let zip = build_stored_zip(files);
        load_rom_set(desc, &zip, &EmptyRomSource)
            .unwrap_or_else(|e| panic!("failed to load synthetic {}: {e}", desc.shortname))
    }

    fn save_driver_state(drv: &mut dyn ArcadeDriver) -> Vec<u8> {
        let mut io = StateIo::save();
        drv.state(&mut io);
        assert!(io.failed().is_none(), "savestate save failed: {:?}", io.failed());
        io.into_bytes()
    }

    fn load_driver_state(drv: &mut dyn ArcadeDriver, data: &[u8]) {
        let mut io = StateIo::load(data.to_vec());
        drv.state(&mut io);
        assert!(io.failed().is_none(), "savestate load failed: {:?}", io.failed());
    }

    #[test]
    fn manifest_integrity_across_all_four_drivers() {
        let all_sets = rom_sets();
        let driver_ids: HashSet<&str> = drivers().iter().map(|d| d.driver_id).collect();
        assert_eq!(driver_ids.len(), 4);

        let mut seen = HashSet::new();
        let mut parents = HashSet::new();
        for desc in &all_sets {
            assert!(seen.insert(desc.shortname), "duplicate shortname: {}", desc.shortname);
            assert!(
                driver_ids.contains(desc.driver_id),
                "unknown driver_id '{}' on '{}'",
                desc.driver_id,
                desc.shortname
            );
            assert!(!desc.regions.is_empty(), "empty regions on {}", desc.shortname);
            if desc.parent.is_none() {
                parents.insert(desc.shortname);
            }
        }

        // Every clone must reference a registered parent set.
        for desc in &all_sets {
            if let Some(p) = desc.parent {
                assert!(
                    parents.contains(p),
                    "clone '{}' references unknown or non-parent '{}'",
                    desc.shortname,
                    p
                );
            }
        }

        // Verify expected Wave 4 set counts: 61 (S2) + 26 (NA1) + 21 (NB1) + 8 (20pacgal) = 116.
        assert_eq!(all_sets.len(), 116);
    }

    #[test]
    fn c116_palette_and_posirq_helpers() {
        let mut c116 = NamcoC116::new();
        // Write pen 1 RGB = (0x12, 0x34, 0x56).
        c116.write(0x0001, 0x12); // R
        c116.write(0x0801, 0x34); // G
        c116.write(0x1001, 0x56); // B
        let pens = [1u16; 4];
        let mut rgba = [0u8; 16];
        c116.resolve_rgba(&pens, &mut rgba);
        assert_eq!(&rgba[0..4], &[0x12, 0x34, 0x56, 0xFF]);

        // Set POSIRQ scanline via register 5 (offset 0x180A/0x180B).
        c116.write(0x180A, 0x00);
        c116.write(0x180B, 0x90);
        assert_eq!(c116.pos_irq_line(), 0x90);
    }

    #[test]
    fn c148_linked_irq_and_vblank_auto_ack() {
        let mut master = NamcoC148::new();
        master.write_u16(0x0E000, 5); // VBLANK level = 5
        master.write_u16(0x0A000, 3); // POSIRQ level = 3
        master.trigger_vblank();
        master.trigger_pos();
        assert_eq!(master.ipl(), 5);
        // VBLANK auto-acknowledges on CPU IACK (Phelios compatibility), leaving POSIRQ level 3.
        master.on_cpu_ack(5);
        assert_eq!(master.ipl(), 3);
        // Writing 0x10000 signals linked CPU IRQ.
        assert_eq!(master.write_u16(0x10000, 1), C148Event::AssertLinkedCpuIrq);
        assert_eq!(master.write_u16(0x22000, 1), C148Event::Ext1(1));
        assert_eq!(master.write_u16(0x24000, 1), C148Event::Ext2(1));
    }

    #[test]
    fn c123_c169_c355_c45_and_s2_asic_helpers() {
        let clip = ClipRect { min_x: 0, max_x: 31, min_y: 0, max_y: 31 };
        let mut pen_buf = vec![0u16; 32 * 32];
        let mut pri_buf = vec![0u8; 32 * 32];

        // C123 tilemap draw with solid tile 1.
        let mut tmap_gfx = vec![0u8; 64 * 4];
        tmap_gfx[64..128].fill(0x2A);
        let mut tmap_mask = vec![0u8; 8 * 4];
        tmap_mask[8..16].fill(0xFF);
        let mut c123 = NamcoC123::new(0x1000, 0, 0, false);
        c123.write_control_u16(0x10, 2, 0xFFFF); // Layer 0 pri = 2
        c123.write_control_u16(0x18, 1, 0xFFFF); // Layer 0 color = 1
        for i in 0..4096 {
            c123.write_vram_u16(i, 1, 0xFFFF);
        }
        c123.draw_priority(
            &tmap_gfx,
            &tmap_mask,
            32,
            clip,
            2,
            2,
            &mut pen_buf,
            &mut pri_buf,
            |code| (usize::from(code), usize::from(code)),
        );
        assert!(pen_buf.iter().any(|&p| (p & 0xFF) == 0x2A));

        // C169 ROZ 1:1 fast path draw.
        let mut roz_gfx = vec![0u8; 256 * 4];
        roz_gfx[256..512].fill(0x55);
        let mut roz_mask = vec![0u8; 32 * 4];
        roz_mask[32..64].fill(0xFF);
        let mut c169 = NamcoC169::new(0x8000, 0);
        for i in 0..1024 {
            c169.write_vram_u16(i, 1, 0xFFFF);
        }
        c169.write_control_u16(1, 0x0030, 0xFFFF); // pri = 3, color = 0, wrap = true
        c169.write_control_u16(2, 0x0100, 0xFFFF); // incxx = 1.0
        c169.write_control_u16(5, 0x0100, 0xFFFF); // incyy = 1.0
        c169.draw_priority(
            &roz_gfx,
            &roz_mask,
            32,
            clip,
            3,
            3,
            &mut pen_buf,
            &mut pri_buf,
            |code, _| (usize::from(code), usize::from(code)),
        );
        assert!(pen_buf.iter().any(|&p| (p & 0xFF) == 0x55));

        // C355 zoomed sprite state roundtrip.
        let mut c355 = NamcoC355::new(32, 32, 0, [0, 0], 2, true);
        c355.write_ram_u16(0, 0x1234, 0xFFFF);
        c355.copy_buffer_on_vblank();
        assert_eq!(c355.read_ram_u16(0), 0x1234);

        // C45 road tile decode + draw.
        let mut c45 = NamcoC45Road::new(0);
        c45.write_u16(0x8000, 0xFFFF, 0xFFFF); // Tile 0 row 0 left pixels = 3
        c45.write_u16(0xFD00, 0x0004, 0xFFFF); // Line 0 pri = 4
        c45.write_u16(0xFF00, 0x0100, 0xFFFF); // Line 0 zoom = 1.0
        c45.draw_priority(&[], 32, clip, 4, 4, &mut pen_buf, &mut pri_buf);

        // System 2 sprites & C102 ROZ helpers.
        let mut s2spr = NamcoS2Sprites::new(S2SpriteKind::Standard, &vec![0u8; 2048], 0x2000);
        s2spr.write_word(0, 0x1000, 0xFFFF);
        assert_eq!(s2spr.read_word(0), 0x1000);

        let mut s2roz = NamcoS2Roz::new(vec![0x77u8; 128]);
        s2roz.write_ram(0, 1, 0xFFFF);
        s2roz.write_ctrl(0, 0x0100, 0xFFFF);
        s2roz.write_ctrl(3, 0x0100, 0xFFFF);
        s2roz.draw(&mut pen_buf, &mut pri_buf, 32, clip, 0, 5, false);
        assert!(pen_buf.iter().any(|&p| (p & 0xFF) == 0x77));

        // C65/C68 HLE tick updates DPRAM without touching 6809 area (0x100..0x7FF).
        let mut dpram = [0xAAu8; 0x800];
        let mut hle = NamcoC65C68Hle::new(S2InputProfile::FinalLap, false);
        hle.on_reset_release(&mut dpram);
        let mut inp = FrameInput::default();
        hle.tick_frame(&inp, &mut dpram);
        assert_eq!(dpram[0x3A], 0x00); // not ready until the start-up tick has passed
        inp.pads[0] = ArcadePad(ArcadePad::COIN | ArcadePad::START);
        inp.triggers[0] = [0, 255];
        hle.tick_frame(&inp, &mut dpram);
        assert_eq!(dpram[0x3A], 0xA6); // MCU ready signature
        assert_eq!(dpram[0x02], 0x10); // Coin 1 held
        assert_eq!(dpram[0x46], 0); // a coin counts on release
        assert_eq!(dpram[0x0F], 0x80); // full accelerator on AN7
        assert_eq!(dpram[0x13], 0x00); // DIP switches all off
        inp.pads[0] = ArcadePad(0);
        hle.tick_frame(&inp, &mut dpram);
        assert_eq!(dpram[0x46], 1); // Coin 1 counted
        assert_eq!(dpram[0x19], 1);
        assert_eq!(dpram[0x05], 0x10); // released this tick
        dpram[0x16] = 1; // the 68000 takes one coin
        hle.tick_frame(&inp, &mut dpram);
        assert_eq!((dpram[0x16], dpram[0x19]), (0, 0));
        assert_eq!(dpram[0x100], 0xAA); // 6809 region untouched
    }

    #[test]
    fn key_protection_helpers_match_expected_ids() {
        let mut sendval = false;
        let mut prng = 1u32;
        assert_eq!(read_s2_key(S2GameType::Phelios, 2, &mut sendval, &mut prng), 0x00B2);
        assert_eq!(read_s2_key(S2GameType::CosmoGang, 3, &mut sendval, &mut prng), 0x014A);
        sendval = true;
        assert_eq!(read_s2_key(S2GameType::RollingThunder2, 4, &mut sendval, &mut prng), 0x013F);
        assert!(!sendval);

        let mut fl_cnt = 0u32;
        assert_eq!(read_finallap_prot(0, &mut fl_cnt), 0x0101);
        assert_eq!(read_finallap_prot(1, &mut fl_cnt), 0x3E55);
        assert_eq!(read_finallap_prot(3, &mut fl_cnt), 0x0040);
        assert_eq!(fl_cnt, 1);

        // NA-1 Tinkle Pit sequential key helper: 0 seeds bit 31 -> next read emits bit 13 (0x2000).
        let mut tk = 0u32;
        assert_eq!(super::namcona1::tinklpit_key_step(&mut tk), 0x0000);
        assert_eq!(tk, 0x8000_0000);
        assert_eq!(super::namcona1::tinklpit_key_step(&mut tk), 0x2000);
    }

    /// Minimal synthetic M68K/M68020 program: stack at `0x0010_0400`, PC at `0x0000_0100`,
    /// infinite `BRA.S *` (`0x60FE`) loop so synthetic tests execute cleanly without halting.
    fn synth_m68k_rom(size: usize, sp: u32) -> Vec<u8> {
        let mut rom = vec![0u8; size];
        rom[0..4].copy_from_slice(&sp.to_be_bytes());
        rom[4..8].copy_from_slice(&0x0000_0100u32.to_be_bytes());
        rom[0x100] = 0x60;
        rom[0x101] = 0xFE;
        rom
    }

    #[test]
    fn all_four_drivers_step_and_savestate_roundtrip_deterministically() {
        static SYNTH_S2_DESC: RomSetDesc = RomSetDesc {
            shortname: "assault",
            parent: None,
            bios: None,
            description: "Synthetic Assault",
            year: "1988",
            manufacturer: "Namco",
            driver_id: "namcos2",
            screen: ScreenSpec {
                width: 288,
                height: 224,
                refresh_hz: 60.6061,
                orientation: Orientation::Rotate90,
            },
            players: 2,
            buttons: 2,
            uses_pointer: false,
            uses_analog: false,
            regions: &[
                RomRegionDesc {
                    name: "maincpu",
                    total_size: 0x40000,
                    fill_byte: 0,
                    entries: &[RomEntry {
                        name: "main.bin",
                        size: 0x40000,
                        crc32: 0,
                        offset: 0,
                        flags: RomFlags::NONE,
                    }],
                },
                RomRegionDesc {
                    name: "slave",
                    total_size: 0x40000,
                    fill_byte: 0,
                    entries: &[RomEntry {
                        name: "slave.bin",
                        size: 0x40000,
                        crc32: 0,
                        offset: 0,
                        flags: RomFlags::NONE,
                    }],
                },
                RomRegionDesc { name: "data_rom", total_size: 0x40000, fill_byte: 0, entries: &[] },
                RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0, entries: &[] },
                RomRegionDesc { name: "c140", total_size: 0x20000, fill_byte: 0, entries: &[] },
                RomRegionDesc { name: "c123tmap", total_size: 0x10000, fill_byte: 0, entries: &[] },
                RomRegionDesc {
                    name: "c123tmap:mask",
                    total_size: 0x2000,
                    fill_byte: 0,
                    entries: &[],
                },
                RomRegionDesc { name: "sprite", total_size: 0x10000, fill_byte: 0, entries: &[] },
                RomRegionDesc { name: "s2roz", total_size: 0x10000, fill_byte: 0, entries: &[] },
            ],
        };
        let s2_main = synth_m68k_rom(0x40000, 0x0010_0400);
        let s2_slave = synth_m68k_rom(0x40000, 0x0010_0400);
        let s2_loaded =
            load_synth_set(&SYNTH_S2_DESC, &[("main.bin", &s2_main), ("slave.bin", &s2_slave)]);

        static SYNTH_NA1_DESC: RomSetDesc = RomSetDesc {
            shortname: "cgangpzl",
            parent: None,
            bios: None,
            description: "Synthetic Cosmo Gang the Puzzle",
            year: "1992",
            manufacturer: "Namco",
            driver_id: "namcona1",
            screen: ScreenSpec {
                width: 304,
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
                    total_size: 0x100000,
                    fill_byte: 0,
                    entries: &[RomEntry {
                        name: "main.bin",
                        size: 0x100000,
                        crc32: 0,
                        offset: 0,
                        flags: RomFlags::NONE,
                    }],
                },
                RomRegionDesc { name: "maskrom", total_size: 0x10000, fill_byte: 0, entries: &[] },
                RomRegionDesc { name: "mcu", total_size: 0x4000, fill_byte: 0, entries: &[] },
            ],
        };
        let na1_main = synth_m68k_rom(0x100000, 0x0000_0400);
        let na1_loaded = load_synth_set(&SYNTH_NA1_DESC, &[("main.bin", &na1_main)]);

        static SYNTH_NB1_DESC: RomSetDesc = RomSetDesc {
            shortname: "ptblank",
            parent: None,
            bios: None,
            description: "Synthetic Point Blank",
            year: "1994",
            manufacturer: "Namco",
            driver_id: "namconb1",
            screen: ScreenSpec {
                width: 288,
                height: 224,
                refresh_hz: 60.0,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 1,
            uses_pointer: true,
            uses_analog: true,
            regions: &[
                RomRegionDesc {
                    name: "maincpu",
                    total_size: 0x100000,
                    fill_byte: 0,
                    entries: &[RomEntry {
                        name: "main.bin",
                        size: 0x100000,
                        crc32: 0,
                        offset: 0,
                        flags: RomFlags::NONE,
                    }],
                },
                RomRegionDesc { name: "c75data", total_size: 0x10000, fill_byte: 0, entries: &[] },
                RomRegionDesc { name: "c352", total_size: 0x10000, fill_byte: 0, entries: &[] },
                RomRegionDesc { name: "c355spr", total_size: 0x10000, fill_byte: 0, entries: &[] },
                RomRegionDesc { name: "c123tmap", total_size: 0x10000, fill_byte: 0, entries: &[] },
                RomRegionDesc {
                    name: "c123tmap:mask",
                    total_size: 0x2000,
                    fill_byte: 0,
                    entries: &[],
                },
                RomRegionDesc { name: "mcu", total_size: 0x4000, fill_byte: 0, entries: &[] },
            ],
        };
        let nb1_main = synth_m68k_rom(0x100000, 0x0010_0400);
        let nb1_loaded = load_synth_set(&SYNTH_NB1_DESC, &[("main.bin", &nb1_main)]);

        static SYNTH_20PG_DESC: RomSetDesc = RomSetDesc {
            shortname: "20pacgal",
            parent: None,
            bios: None,
            description: "Synthetic 20pacgal",
            year: "2000",
            manufacturer: "Namco",
            driver_id: "namco_20pacgal",
            screen: ScreenSpec {
                width: 288,
                height: 224,
                refresh_hz: 60.6061,
                orientation: Orientation::Rotate90,
            },
            players: 2,
            buttons: 1,
            uses_pointer: false,
            uses_analog: false,
            regions: &[
                RomRegionDesc {
                    name: "maincpu",
                    total_size: 0x40000,
                    fill_byte: 0,
                    entries: &[RomEntry {
                        name: "main.bin",
                        size: 0x40000,
                        crc32: 0,
                        offset: 0,
                        flags: RomFlags::NONE,
                    }],
                },
                RomRegionDesc { name: "proms", total_size: 0x8000, fill_byte: 0, entries: &[] },
            ],
        };
        let mut pg_rom = vec![0u8; 0x40000];
        pg_rom[0] = 0x18; // JR -2
        pg_rom[1] = 0xFE;
        let pg_loaded = load_synth_set(&SYNTH_20PG_DESC, &[("main.bin", &pg_rom)]);

        let cfg = DriverConfig::default();
        let inp = FrameInput::default();

        for loaded in [s2_loaded, na1_loaded, nb1_loaded, pg_loaded] {
            let mut drv = create_driver(&loaded, &cfg)
                .unwrap_or_else(|e| panic!("failed to create {}: {e}", loaded.desc.driver_id));
            assert!(!drv.hardware_summary().is_empty());

            // Warm up 2 frames, snapshot state, step 2 more frames, restore, step 2 frames -> identical!
            drv.step_frame(&inp, true, true);
            drv.step_frame(&inp, true, true);
            let snap = save_driver_state(drv.as_mut());

            drv.step_frame(&inp, true, true);
            drv.step_frame(&inp, true, true);
            let rgba_a = drv.video_frame().rgba.to_vec();
            let audio_a = drv.audio_samples().to_vec();
            let state_a = save_driver_state(drv.as_mut());

            load_driver_state(drv.as_mut(), &snap);
            drv.step_frame(&inp, true, true);
            drv.step_frame(&inp, true, true);
            let rgba_b = drv.video_frame().rgba.to_vec();
            let audio_b = drv.audio_samples().to_vec();
            let state_b = save_driver_state(drv.as_mut());

            assert_eq!(rgba_a, rgba_b, "video diverged after reload on {}", loaded.desc.driver_id);
            assert_eq!(
                audio_a, audio_b,
                "audio diverged after reload on {}",
                loaded.desc.driver_id
            );
            assert_eq!(
                state_a, state_b,
                "state diverged after reload on {}",
                loaded.desc.driver_id
            );
        }
    }
}
