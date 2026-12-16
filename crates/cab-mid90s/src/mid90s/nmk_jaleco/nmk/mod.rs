//! NMK16 and NMK/Face sibling arcade board drivers (110 ROM sets across 5 drivers).
//!
//! - [`chips`]: NMK004 (TLCS-90), NMK112, NMK214, NMK_IRQ, NMK110/113/215 protection MCU,
//!   Seibu sound bootleg subsystem, and NMK 16-bit sprite renderer
//! - [`nmk16`]: NMK16 / UPL / Power Instinct / Afega 68000 boards (101 ROM sets)
//! - [`siblings`]: `cultures`, `ddealer`, `quizdna`, and `quizpani` (9 ROM sets)
#![forbid(unsafe_code)]

pub mod chips;
pub mod nmk16;
pub mod nmk16_roms;
pub mod siblings;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static NMK_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: nmk16_roms::NMK16_DRIVER_ID,
        family_name: "NMK16 / UPL / Power Instinct / Afega 68000",
        create: nmk16::create_driver,
    },
    DriverFactory {
        driver_id: siblings::CULTURES_DRIVER_ID,
        family_name: "Face Culture School Mahjong Z80",
        create: siblings::create_cultures,
    },
    DriverFactory {
        driver_id: siblings::DDEALER_DRIVER_ID,
        family_name: "NMK Double Dealer 68000",
        create: siblings::create_ddealer,
    },
    DriverFactory {
        driver_id: siblings::QUIZDNA_DRIVER_ID,
        family_name: "NMK / Face Quiz DNA Z80",
        create: siblings::create_quizdna,
    },
    DriverFactory {
        driver_id: siblings::QUIZPANI_DRIVER_ID,
        family_name: "NMK Quiz Panicuru Fantasy 68000",
        create: siblings::create_quizpani,
    },
];

/// Returns all registered NMK driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    NMK_DRIVERS
}

/// Returns all static ROM set descriptors for NMK boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::with_capacity(nmk16_roms::ROM_SETS.len() + siblings::SIBLING_ROM_SETS.len());
    out.extend_from_slice(nmk16_roms::ROM_SETS);
    out.extend_from_slice(siblings::SIBLING_ROM_SETS);
    out
}

#[cfg(test)]
mod tests {
    use cab_rom::{
        EmptyRomSource, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
        build_stored_zip, load_rom_set,
    };
    use forge_state::StateIo;

    use super::chips::{NMK214_BG_ADDR_SWAP, NMK214_SPRITE_ADDR_SWAP, Nmk112, Nmk214, NmkIrq};
    use super::*;
    use crate::{DriverConfig, FrameInput};

    #[test]
    fn nmk214_descrambler_config_mode_filtering_and_roundtrip() {
        let mut spr = Nmk214::new(0, NMK214_SPRITE_ADDR_SWAP);
        let mut bg = Nmk214::new(1, NMK214_BG_ADDR_SWAP);
        // Mode bit 3 = 0 initializes spr only.
        spr.set_init_config(0x05);
        bg.set_init_config(0x05);
        assert!(spr.initialized);
        assert!(!bg.initialized);
        // Mode bit 3 = 1 initializes bg only.
        spr.set_init_config(0x0D);
        bg.set_init_config(0x0D);
        assert!(bg.initialized);
        assert_eq!(spr.init_config, 5);
        assert_eq!(bg.init_config, 5);
        // Config 5 has identity bitswap at selection 5; verify non-trivial decode executes cleanly.
        let _ = spr.decode_word(0x1234, 0xABCD);
        let _ = bg.decode_byte(0x1234, 0xAB);
    }

    #[test]
    fn nmk112_rebuilds_paged_phrase_table_and_sample_banks() {
        let mut raw = vec![0u8; 0x4_0000];
        for page in 0..4usize {
            raw[page * 0x1_0000..page * 0x1_0000 + 0x400].fill((page as u8) + 0x10);
            raw[page * 0x1_0000 + 0x500] = (page as u8) + 0xA0;
        }
        let mut nmk = Nmk112::new(0xFF);
        nmk.write(0, 3);
        nmk.write(1, 2);
        nmk.write(2, 1);
        nmk.write(3, 0);
        let mut view = vec![0u8; 0x4_0000];
        nmk.rebuild_view(0, &raw, &mut view);
        assert_eq!(view[0x000], 0x13);
        assert_eq!(view[0x100], 0x12);
        assert_eq!(view[0x200], 0x11);
        assert_eq!(view[0x300], 0x10);
        assert_eq!(view[0x0_0500], 0xA3);
        assert_eq!(view[0x1_0500], 0xA2);
        assert_eq!(view[0x2_0500], 0xA1);
        assert_eq!(view[0x3_0500], 0xA0);
    }

    #[test]
    fn nmk_irq_fallback_emits_expected_scanline_interrupts_and_dma() {
        let mut irq = NmkIrq::new(Vec::new());
        let mut events = Vec::new();
        for y in 0..278u32 {
            let (lvl, dma) = irq.step_scanline(y);
            if lvl != 0 || dma {
                events.push((y, lvl, dma));
            }
        }
        assert_eq!(
            events,
            vec![(16, 2, false), (68, 1, false), (196, 1, false), (240, 4, false), (242, 0, true)]
        );
    }

    #[test]
    fn nmk16_synthetic_board_steps_and_reloads_deterministically() {
        let mut main_rom = vec![0u8; 0x2000];
        // SSP = 0x0FFFFE, PC = 0x000100
        main_rom[0..4].copy_from_slice(&0x000F_FFFEu32.to_be_bytes());
        main_rom[4..8].copy_from_slice(&0x0000_0100u32.to_be_bytes());
        // Autovectors 1..=4 -> 0x000120 (RTE)
        for v in 25..=28usize {
            main_rom[v * 4..v * 4 + 4].copy_from_slice(&0x0000_0120u32.to_be_bytes());
        }
        // 0x0100: MOVE.W #$FFFE, ($088000).L ; BRA.S $0100
        main_rom[0x100..0x10A]
            .copy_from_slice(&[0x33, 0xFC, 0xFF, 0xFE, 0x00, 0x08, 0x80, 0x00, 0x60, 0xF6]);
        // 0x0120: RTE
        main_rom[0x120..0x122].copy_from_slice(&[0x4E, 0x73]);

        let tile_rom = vec![0x00u8; 0x400];
        let fg_rom = vec![0xFFu8; 0x400]; // Pen 15 is transparent on NMK16 FG so BG0 shows through.
        static REGIONS: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x2000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "main.rom",
                    size: 0x2000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "bgtile",
                total_size: 0x400,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "bg.rom",
                    size: 0x400,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "fgtile",
                total_size: 0x400,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "fg.rom",
                    size: 0x400,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x400,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "spr.rom",
                    size: 0x400,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
        ];
        static DESC: RomSetDesc = RomSetDesc {
            shortname: "blkheart",
            parent: None,
            bios: None,
            description: "Synthetic NMK16 Test",
            year: "1991",
            manufacturer: "NMK",
            driver_id: nmk16_roms::NMK16_DRIVER_ID,
            screen: ScreenSpec {
                width: 256,
                height: 224,
                refresh_hz: 56.1806,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 2,
            uses_pointer: false,
            uses_analog: false,
            regions: REGIONS,
        };

        let zip = build_stored_zip(&[
            ("main.rom", &main_rom),
            ("bg.rom", &tile_rom),
            ("fg.rom", &fg_rom),
            ("spr.rom", &fg_rom),
        ]);
        let loaded = load_rom_set(&DESC, &zip, &EmptyRomSource).expect("synthetic zip loads");
        let mut drv = nmk16::create_driver(&loaded, &DriverConfig::default()).expect("driver");
        let input = FrameInput::default();
        drv.step_frame(&input, true, true);
        // Palette entry 0 was written with 0xFFFE (white) -> pixel (0,0) must be bright white.
        let vf = drv.video_frame();
        assert_eq!(&vf.rgba[0..4], &[0xFF, 0xFF, 0xFF, 0xFF]);

        // Savestate determinism check.
        let mut saver = StateIo::save();
        drv.state(&mut saver);
        let blob = saver.into_bytes();

        drv.step_frame(&input, true, true);
        let expected_rgba = drv.video_frame().rgba.to_vec();

        let mut loader = StateIo::load(blob);
        drv.state(&mut loader);
        drv.step_frame(&input, true, true);
        assert_eq!(drv.video_frame().rgba, expected_rgba.as_slice());
    }
}
