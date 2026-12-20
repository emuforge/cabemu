//! Golden Age 2D arcade board drivers (Space Invaders, Pac-Man / Ms. Pac-Man,
//! Galaxian / Galaga, and Frogger / Scramble).

pub mod frogger_scramble;
pub mod frogger_scramble_roms;
pub mod galaga;
pub mod galaxian;
pub mod galaxian_galaga_roms;
pub mod invaders;
pub mod invaders_roms;
pub mod konami_amp;
pub mod namco52;
pub mod namco54;
pub mod namco_wsg;
pub mod pacman;
pub mod pacman_roms;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// All Golden Age arcade board driver factories.
static GOLDEN_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: invaders::DRIVER_ID,
        family_name: "Midway 8080 B&W (Space Invaders)",
        create: invaders::create_driver,
    },
    DriverFactory {
        driver_id: pacman::DRIVER_ID,
        family_name: "Namco Pac-Man / Ms. Pac-Man",
        create: pacman::create_driver,
    },
    DriverFactory {
        driver_id: galaxian::DRIVER_ID,
        family_name: "Namco Galaxian",
        create: galaxian::create_driver,
    },
    DriverFactory {
        driver_id: galaga::DRIVER_ID,
        family_name: "Namco Galaga",
        create: galaga::create_driver,
    },
    DriverFactory {
        driver_id: frogger_scramble::FROGGER_DRIVER_ID,
        family_name: "Konami Frogger",
        create: frogger_scramble::create_driver,
    },
    DriverFactory {
        driver_id: frogger_scramble::SCRAMBLE_DRIVER_ID,
        family_name: "Konami Scramble",
        create: frogger_scramble::create_driver,
    },
];

/// Returns all board driver factories provided by the Golden Age family.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    GOLDEN_DRIVERS
}

/// Returns all parent and clone ROM set manifests provided by the Golden Age family.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::with_capacity(
        invaders_roms::ROM_SETS.len()
            + pacman_roms::ROM_SETS.len()
            + galaxian_galaga_roms::ROM_SETS.len()
            + frogger_scramble_roms::ROM_SETS.len(),
    );
    out.extend_from_slice(invaders_roms::ROM_SETS);
    out.extend_from_slice(pacman_roms::ROM_SETS);
    out.extend_from_slice(galaxian_galaga_roms::ROM_SETS);
    out.extend_from_slice(frogger_scramble_roms::ROM_SETS);
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use forge_state::{StateIo, Stateful};

    use super::*;
    use crate::{ArcadeDriver, DriverConfig, FrameInput};

    #[test]
    fn golden_registry_and_manifests_are_valid() {
        let drvs = drivers();
        assert_eq!(drvs.len(), 6);
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        for expected in ["mw8080bw", "pacman", "galaxian", "galaga", "frogger", "scramble"] {
            assert!(drv_ids.contains(expected), "missing driver_id {expected}");
        }

        let sets = rom_sets();
        assert!(sets.len() >= 100, "expected >=100 Golden Age sets, got {}", sets.len());

        let mut seen = HashSet::new();
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate shortname {}", s.shortname);
            assert!(
                drv_ids.contains(s.driver_id),
                "unknown driver_id {} on {}",
                s.driver_id,
                s.shortname
            );
            assert!(!s.regions.is_empty(), "empty regions on {}", s.shortname);
        }

        for required in [
            "invaders", "puckman", "pacman", "mspacman", "galaxian", "galaga", "frogger",
            "scramble",
        ] {
            assert!(seen.contains(required), "missing flagship set {required}");
        }

        for s in &sets {
            if let Some(par) = s.parent {
                assert!(
                    seen.contains(par),
                    "clone {} references missing parent {}",
                    s.shortname,
                    par
                );
            }
        }
    }

    #[test]
    fn mb14241_barrel_shifter_matches_hardware() {
        let mut s = invaders::Mb14241::default();
        s.write_data(0xAA);
        s.write_data(0x55);
        // shift_data = (0x55 << 7) | (0xAA >> 1) = 0x2A80 | 0x0055 = 0x2AD5
        // With count = 0 (OUT 2, 0 -> shift_count = 7): (0x2AD5 >> 7) & 0xFF = 0x55
        s.write_count(0);
        assert_eq!(s.read_result(), 0x55);
        // With count = 4 (OUT 2, 4 -> shift_count = 3): (0x2AD5 >> 3) & 0xFF = 0x5A
        s.write_count(4);
        assert_eq!(s.read_result(), 0x5A);
        // With count = 7 (OUT 2, 7 -> shift_count = 0): 0xD5
        s.write_count(7);
        assert_eq!(s.read_result(), 0xD5);
    }

    #[test]
    fn namco_wsg_generates_audio_and_roundtrips_state() {
        let mut prom = [0u8; 256];
        for (i, slot) in prom.iter_mut().enumerate().take(32) {
            *slot = if i < 16 { 15 } else { 0 };
        }
        let mut wsg = namco_wsg::NamcoWsg::new(&prom);
        wsg.set_enabled(true);
        // Voice 0 frequency = 0x08000, volume = 12, wave = 0
        wsg.write_reg(0x05, 0);
        wsg.write_reg(0x13, 0x8);
        wsg.write_reg(0x15, 12);

        let mut buf = [0i16; 256];
        wsg.render_mono(44_100, &mut buf);
        assert!(buf.iter().any(|&s| s > 1000));
        assert!(buf.iter().any(|&s| s < -1000));

        let mut io = StateIo::save();
        wsg.state(&mut io);
        let saved = io.into_bytes();

        let mut a = [0i16; 64];
        wsg.render_mono(44_100, &mut a);

        let mut io = StateIo::load(saved);
        wsg.state(&mut io);
        assert!(io.failed().is_none());
        let mut b = [0i16; 64];
        wsg.render_mono(44_100, &mut b);
        assert_eq!(a, b);
    }

    #[test]
    fn mspacman_trap_and_decryption_work() {
        assert_eq!(pacman::mspacman_trap(0x0038), Some(false));
        assert_eq!(pacman::mspacman_trap(0x3FF0), Some(false));
        assert_eq!(pacman::mspacman_trap(0x3FF8), Some(true));
        assert_eq!(pacman::mspacman_trap(0x8000), Some(false));
        assert_eq!(pacman::mspacman_trap(0x1234), None);

        // Verify bitswap permutation is bijective across all 256 byte values
        let mut seen = [false; 256];
        for v in 0..=255u8 {
            seen[usize::from(pacman::mspacman_bitswap_data(v))] = true;
        }
        assert!(seen.iter().all(|&b| b));

        // Verify 64 KB banks build cleanly from 128 KB region
        let raw = vec![0xA5u8; 0x20000];
        let (b0, b1) = pacman::build_mspacman_banks(&raw);
        assert_eq!(b0.len(), 0x10000);
        assert_eq!(b1.len(), 0x10000);
        assert_eq!(b0[0x0000], 0xA5);
        assert_eq!(b0[0x8000], 0xA5);
        assert_eq!(b1[0x0000], 0xA5);
    }

    #[test]
    fn namco_51xx_and_54xx_hle_handle_credits_inputs_and_explosions() {
        let mut n51 = galaga::Namco51xxHle::new();
        // Switch mode
        n51.write(0x05);
        n51.begin_read(0xFD, 0xFE);
        assert_eq!(n51.read_next(), 0xFD);
        assert_eq!(n51.read_next(), 0xFE);
        assert_eq!(n51.read_next(), 0x00);

        // Coinage 1C/1C, remap on, credit mode
        for b in [0x01, 1, 1, 1, 1, 0x04, 0x02] {
            n51.write(b);
        }
        // Release all inputs
        n51.begin_read(0xFF, 0xFF);
        assert_eq!(n51.read_next(), 0x00);
        assert_eq!(n51.read_next() & 0x0F, 8); // centered

        // Press COIN1 (IN1 bit 4 low) -> 1 credit
        n51.begin_read(0xFF, 0xEF);
        assert_eq!(n51.read_next(), 0x01);

        // Release coin, then press START1 (IN1 bit 2 low) -> decrements to 0 credits
        n51.begin_read(0xFF, 0xFF);
        assert_eq!(n51.read_next(), 0x01);
        n51.begin_read(0xF7, 0xFB); // P1 LEFT + START1
        assert_eq!(n51.read_next(), 0x00);
        assert_eq!(n51.read_next() & 0x0F, 6); // Left remaps to 6

        // Fire button bit layout in credit mode (active-LOW):
        // bit 4 (0x10) = press edge (0 only on press transition), bit 5 (0x20) = held (0 while held).
        n51.begin_read(0xFF, 0xFF); // release all
        let _ = n51.read_next();
        assert_eq!(n51.read_next(), 0xF8);
        assert_eq!(n51.read_next(), 0xF8);

        // Press P1 fire (IN1 bit 0 low) -> both bit 4 (edge) and bit 5 (held) go low (0xC8).
        n51.begin_read(0xFF, 0xFE);
        let _ = n51.read_next();
        assert_eq!(n51.read_next(), 0xC8);
        assert_eq!(n51.read_next(), 0xF8);

        // Continue holding P1 fire -> bit 4 (edge) returns high, bit 5 (held) stays low (0xD8).
        n51.begin_read(0xFF, 0xFE);
        let _ = n51.read_next();
        assert_eq!(n51.read_next(), 0xD8);
        assert_eq!(n51.read_next(), 0xF8);

        // Press P2 fire (IN1 bit 1 low) while P1 stays held -> P2 edge+held low (0xC8), then held only (0xD8).
        n51.begin_read(0xFF, 0xFC);
        let _ = n51.read_next();
        assert_eq!(n51.read_next(), 0xD8);
        assert_eq!(n51.read_next(), 0xC8);

        n51.begin_read(0xFF, 0xFC);
        let _ = n51.read_next();
        assert_eq!(n51.read_next(), 0xD8);
        assert_eq!(n51.read_next(), 0xD8);

        // Namco 54xx explosion synthesis
        let mut n54 = galaga::Namco54xxHle::new();
        for b in [0x30, 0x40, 0x00, 0x02, 0xDF, 0x10] {
            n54.write(b);
        }
        let mut buf = [0i16; 256];
        n54.mix_mono(&mut buf);
        assert!(buf.iter().any(|&s| s != 0));
    }

    #[test]
    fn frogger_descrambling_and_sound_timer_match_hardware() {
        assert_eq!(frogger_scramble::swap_d0_d1(0b1010_0101), 0b1010_0110);
        assert_eq!(frogger_scramble::swap_d0_d1(0b1010_0110), 0b1010_0101);
        let k = frogger_scramble::konami_sound_timer(10_000);
        let f = frogger_scramble::frogger_sound_timer(10_000);
        assert_eq!((k >> 3) & 1, (f >> 5) & 1);
        assert_eq!((k >> 5) & 1, (f >> 3) & 1);
    }

    #[test]
    fn invaders_synthetic_boot_and_savestate_roundtrip() {
        static ENTRIES: &[cab_rom::RomEntry] = &[cab_rom::RomEntry {
            name: "test.rom",
            size: 0x2000,
            crc32: 0,
            offset: 0,
            flags: cab_rom::RomFlags::NONE,
        }];
        static REGS: &[cab_rom::RomRegionDesc] = &[cab_rom::RomRegionDesc {
            name: "maincpu",
            total_size: 0x10000,
            fill_byte: 0,
            entries: ENTRIES,
        }];
        static DESC: RomSetDesc = RomSetDesc {
            shortname: "inv_syn",
            parent: None,
            bios: None,
            description: "Synthetic Invaders",
            year: "1978",
            manufacturer: "Test",
            driver_id: invaders::DRIVER_ID,
            screen: invaders_roms::INVADERS_DESC.screen,
            players: 1,
            buttons: 1,
            uses_pointer: false,
            uses_analog: false,
            regions: REGS,
        };

        // Minimal 8080 loop: LXI H, 0x2400; MVI M, 0xFF; JMP 0x0000
        let mut rom = vec![0u8; 0x2000];
        rom[0..8].copy_from_slice(&[0x21, 0x00, 0x24, 0x36, 0xFF, 0xC3, 0x00, 0x00]);
        let zip = cab_rom::build_stored_zip(&[("test.rom", &rom)]);
        let loaded =
            cab_rom::load_rom_set(&DESC, &zip, &cab_rom::EmptyRomSource).expect("load invaders");

        let mut drv = invaders::Mw8080bwDriver::new(&loaded, &DriverConfig::default()).unwrap();
        let input = FrameInput::default();
        drv.step_frame(&input, true, true);
        assert!(
            drv.video_frame()
                .rgba
                .as_chunks::<4>()
                .0
                .iter()
                .any(|px| px[0] > 0 || px[1] > 0 || px[2] > 0)
        );

        let mut io = StateIo::save();
        drv.state(&mut io);
        let blob = io.into_bytes();

        drv.step_frame(&input, true, true);
        let fb_a = drv.video_frame().rgba.to_vec();

        let mut io = StateIo::load(blob);
        drv.state(&mut io);
        assert!(io.failed().is_none());
        drv.step_frame(&input, true, true);
        assert_eq!(fb_a, drv.video_frame().rgba);
    }
}
