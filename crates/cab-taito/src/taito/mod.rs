//! Taito Wave 2C arcade board drivers (F2, B, Z, L, X, H, TNZS, Asuka, SJ, Arkanoid,
//! Bubble Bobble, Rastan, Darius, Operation Wolf, and Qix).

pub mod chips;
pub mod classic_mod;
pub mod f2;
pub mod f2_roms;
pub mod m68k_sub_mod;
pub mod ports;

use std::sync::OnceLock;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static F2_DRIVER: DriverFactory = DriverFactory {
    driver_id: f2::DRIVER_ID,
    family_name: "Taito F2 System (68000 + Z80 + YM2610)",
    create: f2::create_driver,
};

static ALL_DRIVERS: OnceLock<Vec<DriverFactory>> = OnceLock::new();

/// Returns all registered Taito Wave 2C board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    ALL_DRIVERS
        .get_or_init(|| {
            let mut v = Vec::new();
            v.push(F2_DRIVER);
            v.extend_from_slice(m68k_sub_mod::drivers());
            v.extend_from_slice(classic_mod::drivers());
            v
        })
        .as_slice()
}

/// Returns all static ROM set descriptors for Taito Wave 2C boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut sets = Vec::with_capacity(
        f2_roms::ROM_SETS.len() + m68k_sub_mod::rom_sets().len() + classic_mod::rom_sets().len(),
    );
    sets.extend_from_slice(f2_roms::ROM_SETS);
    sets.extend(m68k_sub_mod::rom_sets());
    sets.extend(classic_mod::rom_sets());
    sets
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use cab_rom::{
        EmptyRomSource, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
        build_stored_zip, load_rom_set,
    };
    use forge_state::{StateIo, Stateful};

    use super::*;
    use crate::taito::chips::{
        CChipGame, CChipHle, PaletteFormat, Pc080Sn, Pc090Oj, Tc0080Vco, Tc0100Scn, Tc0110Pcr,
        Tc0140Syt, Tc0150Rod, Tc0180Vcu, Tc0220Ioc, Tc0280Grd, Tc0360Pri, Tc0480Scp,
    };
    use crate::{DriverConfig, FrameInput};

    #[test]
    fn taito_registry_manifests_are_unique_and_consistent() {
        let drvs = drivers();
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert!(drv_ids.contains("taito_f2"));

        let sets = rom_sets();
        assert!(sets.len() >= 69, "expected at least 69 F2 sets, got {}", sets.len());

        let mut seen = HashSet::new();
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate Taito ROM set '{}'", s.shortname);
            assert!(
                drv_ids.contains(s.driver_id),
                "ROM set '{}' references unknown driver '{}'",
                s.shortname,
                s.driver_id
            );
        }
        for s in &sets {
            if let Some(parent) = s.parent {
                assert!(
                    seen.contains(parent),
                    "clone '{}' references unknown parent '{}'",
                    s.shortname,
                    parent
                );
            }
        }
    }

    #[test]
    fn tc0140syt_four_nibble_handshake_and_nmi_roundtrip() {
        let mut syt = Tc0140Syt::new();
        assert!(!syt.nmi_asserted());

        // Slave enables NMI (mode 6)
        syt.slave_port_w(6);
        syt.slave_comm_w(0);
        assert!(!syt.nmi_asserted());

        // Master writes 2 nibbles to port 0 & 1
        syt.master_port_w(0);
        assert!(!syt.master_comm_w(0x0A));
        assert!(!syt.master_comm_w(0x05));
        assert!(syt.nmi_asserted());

        // Slave reads both nibbles and clears NMI
        syt.slave_port_w(0);
        assert_eq!(syt.slave_comm_r(), 0x0A);
        assert_eq!(syt.slave_comm_r(), 0x05);
        assert!(!syt.nmi_asserted());

        // Slave replies to master on port 2 & 3
        syt.slave_port_w(2);
        syt.slave_comm_w(0x03);
        syt.slave_comm_w(0x0C);
        syt.master_port_w(4);
        assert_eq!(syt.master_comm_r() & 0x08, 0x08);
        syt.master_port_w(2);
        assert_eq!(syt.master_comm_r(), 0x03);
        assert_eq!(syt.master_comm_r(), 0x0C);

        // Savestate roundtrip
        let mut save = StateIo::save_into(Vec::new());
        syt.state(&mut save);
        let bytes = save.into_bytes();
        let mut restored = Tc0140Syt::new();
        let mut load = StateIo::load(bytes);
        restored.state(&mut load);
        assert!(load.failed().is_none());
    }

    #[test]
    fn tc0110pcr_and_cchip_hle_behave_deterministically() {
        let mut pcr = Tc0110Pcr::new(1, PaletteFormat::Xbgr555);
        pcr.word_w(0, 0x0010); // addr = 0x10 >> 1 = 8
        pcr.word_w(1, 0x7C1F); // R=31, G=0, B=31
        assert_eq!(pcr.word_r(1), 0x7C1F);
        assert_eq!(pcr.color(8), [0xFF, 0x00, 0xFF, 0xFF]);

        let mut cchip = CChipHle::new(CChipGame::Megablst);
        assert_eq!(cchip.asic_r(1), 0x01);
        cchip.asic68_w(0x200, 3);
        cchip.mem68_w(0x42, 0x99);
        assert_eq!(cchip.mem68_r(0x42), 0x99);
        cchip.asic68_w(0x200, 0);
        assert_eq!(cchip.mem68_r(0x42), 0x00);

        let mut ioc = Tc0220Ioc::new();
        ioc.write(4, 0x05);
        assert_eq!(ioc.read(4, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE), 0x05);
        assert_eq!(ioc.read(0, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE), 0xAA);
        assert_eq!(ioc.read(7, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE), 0xEE);

        let mut pri = Tc0360Pri::new();
        pri.write(5, 0x42);
        assert_eq!(pri.read(5), 0x42);
    }

    #[test]
    fn shared_video_asics_render_and_roundtrip_state() {
        let mut scn = Tc0100Scn::new(vec![1u8; 64 * 16]);
        scn.ram_w(0, 0x0001, 0xFFFF);
        scn.ram_w(1, 0x0001, 0xFFFF);
        let mut dest = vec![0u16; 320 * 224];
        let mut pri = vec![0u8; 320 * 224];
        scn.draw_layer(&mut dest, &mut pri, 320, 224, 0, 16, 0, true, 1, 0xFF);
        assert!(dest.iter().any(|&p| p != 0));

        let mut scp = Tc0480Scp::new(vec![2u8; 256 * 16]);
        scp.ram_w(0, 0x0002, 0xFFFF);
        scp.ram_w(1, 0x0001, 0xFFFF);
        scp.draw_layer(&mut dest, &mut pri, 320, 224, 0, 16, 0, true, 1, 0xFF);

        let mut grd = Tc0280Grd::new(vec![3u8; 64 * 16], false);
        grd.ctrl_w(2, 0x0080, 0xFFFF);
        grd.ctrl_w(7, 0x0100, 0xFFFF);
        grd.zoom_draw(&mut dest, &mut pri, 320, 224, 0, 16, 0, 0, 0, 2, 0xFF);

        let mut pc80 = Pc080Sn::new(vec![1u8; 64 * 16], false);
        pc80.ram_w(0, 0x0001, 0xFFFF);
        pc80.draw_layer(&mut dest, &mut pri, 320, 224, 0, 16, 0, true, 1, 0xFF);

        let mut pc90 = Pc090Oj::new(vec![4u8; 256 * 16], false);
        pc90.word_w(0x0DFF, 1, 0xFFFF);
        pc90.word_w(0, 0x0001, 0xFFFF);
        pc90.word_w(1, 0x0020, 0xFFFF);
        pc90.word_w(2, 0x0001, 0xFFFF);
        pc90.word_w(3, 0x0020, 0xFFFF);
        pc90.draw_sprites(&mut dest, &mut pri, 320, 224, 0, 16, 0, 0);

        let mut vco = Tc0080Vco::new(vec![5u8; 256 * 16], true);
        vco.word_w(0x10406, 0x3F7F, 0xFFFF); // BG0 normal zoom (0x3F, 0x7F)
        vco.word_w(0x10401, 16, 0xFFFF); // BG0 scroll X = +16 shifts tile 0 right to x=16
        vco.word_w(0x6000, 1, 0xFFFF);
        vco.word_w(0xE000, 2, 0xFFFF); // color 2 -> pen 0x25
        dest.fill(0);
        vco.draw_tilemap(&mut dest, &mut pri, 320, 224, 0, 0, 0, true, 1, 0xFF);
        assert_eq!(dest[16], 0x25);
        assert_eq!(dest[0], 0x05);

        let mut rod = Tc0150Rod::new(vec![0xFFu8; 0x400]);
        rod.word_w(3, 0x0001, 0xFFFF);
        rod.draw(&mut dest, &mut pri, 320, 224, 0, 0, 0, 0, false, (1, 2));

        let mut vcu = Tc0180Vcu::new(&vec![0xAAu8; 0x2000]);
        vcu.vblank_update(320, 224);
        vcu.render_screen(&mut dest, 320, 224, 0);

        let mut save = StateIo::save_into(Vec::new());
        scn.state(&mut save);
        scp.state(&mut save);
        grd.state(&mut save);
        pc80.state(&mut save);
        pc90.state(&mut save);
        vco.state(&mut save);
        rod.state(&mut save);
        vcu.state(&mut save);
        let bytes = save.into_bytes();

        let mut load = StateIo::load(bytes);
        scn.state(&mut load);
        scp.state(&mut load);
        grd.state(&mut load);
        pc80.state(&mut load);
        pc90.state(&mut load);
        vco.state(&mut load);
        rod.state(&mut load);
        vcu.state(&mut load);
        assert!(load.failed().is_none());
    }

    #[test]
    fn taito_f2_synthetic_board_steps_and_reloads_deterministically() {
        // Minimal 68000 ROM: SSP=0x10FFFE, PC=0x000100; loop writing palette color + NOPs.
        let mut main_rom = vec![0u8; 0x4000];
        main_rom[0..4].copy_from_slice(&0x0010_FFFEu32.to_be_bytes());
        main_rom[4..8].copy_from_slice(&0x0000_0100u32.to_be_bytes());
        // Vectors 29 & 30 (IPL 5 & 6) -> 0x000120 (RTE = 0x4E73)
        main_rom[29 * 4..29 * 4 + 4].copy_from_slice(&0x0000_0120u32.to_be_bytes());
        main_rom[30 * 4..30 * 4 + 4].copy_from_slice(&0x0000_0120u32.to_be_bytes());
        // 0x0100: MOVE.W #$7FFF, ($200004).L ; BRA.S $0100 (palette entry 2 used by scn0 pen 2)
        main_rom[0x100..0x10A]
            .copy_from_slice(&[0x33, 0xFC, 0x7F, 0xFF, 0x00, 0x20, 0x00, 0x04, 0x60, 0xF6]);
        // 0x0120: RTE
        main_rom[0x120..0x122].copy_from_slice(&[0x4E, 0x73]);

        let sprites_rom = vec![0x11u8; 0x200];
        let scn_rom = vec![0x22u8; 0x200];

        static REGIONS: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x4000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "main.rom",
                    size: 0x4000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "sprites",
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
                name: "tc0100scn_1",
                total_size: 0x200,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "scn.rom",
                    size: 0x200,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
        ];

        static DESC: RomSetDesc = RomSetDesc {
            shortname: "liquidk_synth",
            parent: None,
            bios: None,
            description: "Synthetic Taito F2 Test",
            year: "1990",
            manufacturer: "Taito",
            driver_id: f2::DRIVER_ID,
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
            regions: REGIONS,
        };

        let zip = build_stored_zip(&[
            ("main.rom", &main_rom),
            ("spr.rom", &sprites_rom),
            ("scn.rom", &scn_rom),
        ]);
        let loaded = load_rom_set(&DESC, &zip, &EmptyRomSource).expect("load synthetic F2");
        let cfg = DriverConfig::default();
        let mut drv_a = f2::create_driver(&loaded, &cfg).expect("create F2 A");
        let mut drv_b = f2::create_driver(&loaded, &cfg).expect("create F2 B");

        let input = FrameInput::default();
        for _ in 0..5 {
            drv_a.step_frame(&input, true, true);
        }
        // Palette entry 0 should now be white (0x7FFF -> RGBx444 -> 0x77, 0xFF, 0xFF)
        assert!(drv_a.video_frame().rgba.iter().any(|&b| b != 0 && b != 0xFF));

        // Save state from A, load into B, step both 5 more frames and confirm identical video/audio.
        let mut save = StateIo::save_into(Vec::new());
        drv_a.state(&mut save);
        let snap = save.into_bytes();

        let mut load = StateIo::load(snap);
        drv_b.state(&mut load);
        assert!(load.failed().is_none());

        for _ in 0..5 {
            drv_a.step_frame(&input, true, true);
            drv_b.step_frame(&input, true, true);
        }
        assert_eq!(drv_a.video_frame().rgba, drv_b.video_frame().rgba);
        assert_eq!(drv_a.audio_samples(), drv_b.audio_samples());
    }
}
