//! Cave 1st-Gen 68000 and Atlus 68000 sibling arcade board drivers (63 ROM sets).

pub mod atlus_misc;
pub mod cave_roms;
pub mod driver;
pub mod eeprom93c46;
pub mod video;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static CAVE_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: driver::DRIVER_ID,
        family_name: "Cave 1st-Gen 68000",
        create: driver::create_driver,
    },
    DriverFactory {
        driver_id: atlus_misc::OHMYGOD_DRIVER_ID,
        family_name: "Atlus Oh My God! 68000",
        create: atlus_misc::create_ohmygod,
    },
    DriverFactory {
        driver_id: atlus_misc::PATAPATA_DRIVER_ID,
        family_name: "Atlus / NTC Pata Pata Panic 68000",
        create: atlus_misc::create_patapata,
    },
];

/// Returns all registered Cave / Atlus driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    CAVE_DRIVERS
}

/// Returns all static ROM set descriptors for Cave / Atlus boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    cave_roms::ROM_SETS.to_vec()
}

#[cfg(test)]
mod tests {
    use cab_rom::{
        EmptyRomSource, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
        build_stored_zip, load_rom_set,
    };
    use forge_state::StateIo;

    use super::*;
    use crate::{DriverConfig, FrameInput};

    #[test]
    fn cave_synthetic_board_steps_and_reloads_deterministically() {
        // Minimal DonPachi-mapped 68000 ROM: SSP=0x10FFFE, PC=0x000100;
        // sets palette entry 0x400 to white ($7FFF) and loops.
        let mut main_rom = vec![0u8; 0x2000];
        main_rom[0..4].copy_from_slice(&0x0010_FFFEu32.to_be_bytes());
        main_rom[4..8].copy_from_slice(&0x0000_0100u32.to_be_bytes());
        // IPL1 autovector (vector 25) -> 0x000120
        main_rom[25 * 4..25 * 4 + 4].copy_from_slice(&0x0000_0120u32.to_be_bytes());
        // 0x0100: MOVE.W #$7FFF, ($A087E0).L ; BRA.S $0100 (bg_pen = 0x7F0 -> byte offset 0xFE0)
        main_rom[0x100..0x10A]
            .copy_from_slice(&[0x33, 0xFC, 0x7F, 0xFF, 0x00, 0xA0, 0x8F, 0xE0, 0x60, 0xF6]);
        // 0x0120: TST.W ($900004).L ; RTE
        main_rom[0x120..0x128].copy_from_slice(&[0x4A, 0x79, 0x00, 0x90, 0x00, 0x04, 0x4E, 0x73]);

        let spr_rom = vec![0x11u8; 0x200];
        let l0_rom = vec![0x22u8; 0x200];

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
                name: "sprites0",
                total_size: 0x200,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "spr.rom",
                    size: 0x200,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "layer0",
                total_size: 0x200,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "l0.rom",
                    size: 0x200,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
        ];

        static DESC: RomSetDesc = RomSetDesc {
            shortname: "donpachi_synth",
            parent: None,
            bios: None,
            description: "Synthetic Cave Test",
            year: "1995",
            manufacturer: "Cave",
            driver_id: driver::DRIVER_ID,
            screen: ScreenSpec {
                width: 320,
                height: 240,
                refresh_hz: 57.5506,
                orientation: Orientation::Rotate270,
            },
            players: 2,
            buttons: 3,
            uses_pointer: false,
            uses_analog: false,
            regions: REGIONS,
        };

        let zip = build_stored_zip(&[
            ("main.rom", &main_rom),
            ("spr.rom", &spr_rom),
            ("l0.rom", &l0_rom),
        ]);
        let loaded = load_rom_set(&DESC, &zip, &EmptyRomSource).expect("load synthetic Cave");
        let cfg = DriverConfig::default();
        let mut a = driver::create_driver(&loaded, &cfg).expect("create Cave A");
        let mut b = driver::create_driver(&loaded, &cfg).expect("create Cave B");

        let inp = FrameInput::default();
        for _ in 0..4 {
            a.step_frame(&inp, true, true);
        }
        assert!(a.video_frame().rgba.contains(&0xFF));

        let mut save = StateIo::save();
        a.state(&mut save);
        let snap = save.into_bytes();
        let mut load = StateIo::load(snap);
        b.state(&mut load);
        assert!(load.failed().is_none());

        for _ in 0..4 {
            a.step_frame(&inp, true, true);
            b.step_frame(&inp, true, true);
        }
        assert_eq!(a.video_frame().rgba, b.video_frame().rgba);
        assert_eq!(a.audio_samples(), b.audio_samples());
    }
}
