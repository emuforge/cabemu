//! Extended Williams 1st-Generation and 2nd-Generation board drivers
//! (`sinistar` with HC55516 CVSD speech and 49-way optical stick, `splat`,
//! `blaster`, `playball`, `colony7`, `mayday`, `jin`, `conquest`, `spdball`,
//! `alienar`, `lottofun`, `nextcent`, `mysticm`, `tshoot`, `inferno`, `joust2`,
//! and clones).

pub mod blitter;
pub mod board;
pub mod pia;
pub mod roms;
pub mod sound;

use cab_rom::{LoadedRomSet, RomSetDesc};

use crate::classic_ext::wave1::williams_ext::board::WilliamsExtBoard;
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig};

/// Unique board driver identifier for the extended Williams family.
pub const DRIVER_ID: &str = "williams_ext";

/// Registry constructor for [`WilliamsExtBoard`].
///
/// # Errors
/// Returns an error if required Williams ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(WilliamsExtBoard::new(rom_set, config)?))
}

static DRIVERS: &[DriverFactory] = &[DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Williams Extended (Sinistar, Blaster, Splat!, PlayBall!, Colony 7, Mayday, 2nd-Gen)",
    create: create_driver,
}];

/// Returns all board driver factories provided by the Williams extended family.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// Returns all static ROM set descriptors provided by the Williams extended family.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    roms::ROM_SETS.to_vec()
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
    use crate::classic_ext::wave1::williams_ext::blitter::{BlitterBus, WilliamsBlitter};
    use crate::classic_ext::wave1::williams_ext::board::{
        encode_49way_joystick, quantize_49way_axis,
    };
    use crate::classic_ext::wave1::williams_ext::sound::{
        SOUND_CLOCK_STANDARD_HZ, SoundBoardConfig, SoundMapKind, WilliamsExtSoundBoard,
    };
    use crate::{ArcadePad, FrameInput};

    #[test]
    fn williams_ext_has_zero_duplicate_shortnames_across_entire_registry() {
        let our_sets = rom_sets();
        assert_eq!(our_sets.len(), 34, "expected all 34 remaining williams.cpp sets");

        let mut seen = HashSet::new();
        for desc in &our_sets {
            assert_eq!(desc.driver_id, DRIVER_ID);
            assert!(
                seen.insert(desc.shortname),
                "duplicate shortname '{}' inside williams_ext",
                desc.shortname
            );
            assert!(!desc.regions.is_empty(), "empty regions on '{}'", desc.shortname);
        }

        // Check against all classic Williams sets and every other golden/classic set.
        for other in crate::golden::rom_sets()
            .into_iter()
            .chain(crate::classic::rom_sets())
            .chain(crate::classic_ext::wave1::galaxian_ext::rom_sets())
            .chain(crate::classic_ext::wave1::pacman_ext::rom_sets())
            .chain(crate::classic_ext::wave1::namco_bw_atari::rom_sets())
        {
            assert!(
                !seen.contains(other.shortname),
                "williams_ext shortname '{}' collides with existing driver '{}'",
                other.shortname,
                other.driver_id
            );
        }
    }

    #[test]
    fn sinistar_49way_optical_joystick_produces_all_49_codes_and_dpad_fallback() {
        let samples = [-30_000i16, -18_000, -8_000, 0, 8_000, 18_000, 30_000];
        let mut codes = HashSet::new();
        for (xi, &ax) in samples.iter().enumerate() {
            assert_eq!(quantize_49way_axis(ax), xi);
            for (yi, &ay) in samples.iter().enumerate() {
                assert_eq!(quantize_49way_axis(ay), yi);
                let code = encode_49way_joystick(ArcadePad::default(), ax, ay);
                assert!(codes.insert(code), "duplicate 49-way code {code:#04X} at ({xi},{yi})");
            }
        }
        assert_eq!(codes.len(), 49, "7x7 optical grid must produce 49 distinct bytes");

        // Center = 0x77 (0111_0111).
        assert_eq!(encode_49way_joystick(ArcadePad::default(), 0, 0), 0x77);
        // Full left + full down = 0x00; full right + full up = 0x88.
        assert_eq!(encode_49way_joystick(ArcadePad::default(), -32_000, -32_000), 0x00);
        assert_eq!(encode_49way_joystick(ArcadePad::default(), 32_000, 32_000), 0x88);

        // D-pad fallback overrides neutral analog stick to full deflection.
        assert_eq!(encode_49way_joystick(ArcadePad(ArcadePad::LEFT), 0, 0), 0x07);
        assert_eq!(encode_49way_joystick(ArcadePad(ArcadePad::RIGHT), 0, 0), 0x87);
        assert_eq!(encode_49way_joystick(ArcadePad(ArcadePad::DOWN), 0, 0), 0x70);
        assert_eq!(encode_49way_joystick(ArcadePad(ArcadePad::UP), 0, 0), 0x78);
        assert_eq!(encode_49way_joystick(ArcadePad(ArcadePad::RIGHT | ArcadePad::UP), 0, 0), 0x88);
    }

    #[test]
    fn hc55516_speech_board_clocks_cvsd_bits_from_pia2_ca2_and_cb2() {
        // Tiny MC6808 program at $F000 that sets PIA2 CA2=1 (digit=1) via CRA=$3C,
        // then toggles PIA2 CB2 (clock) 0 -> 1 repeatedly via CRB=$34 / $3C.
        let mut rom = vec![0x01u8; 0x10000]; // NOP fill
        let prog: &[u8] = &[
            0x86, 0x3C, // LDAA #$3C (CA2 output = 1 -> DIGIT = 1)
            0xB7, 0x04, 0x01, // STAA $0401 (PIA2 CRA)
            // loop ($F005):
            0x86, 0x34, // LDAA #$34 (CB2 output = 0 -> CLK low)
            0xB7, 0x04, 0x03, // STAA $0403 (PIA2 CRB)
            0x86, 0x3C, // LDAA #$3C (CB2 output = 1 -> CLK rising edge)
            0xB7, 0x04, 0x03, // STAA $0403 (PIA2 CRB)
            0x20, 0xF4, // BRA loop (-12)
        ];
        rom[0xF000..0xF000 + prog.len()].copy_from_slice(prog);
        rom[0xFFFE] = 0xF0;
        rom[0xFFFF] = 0x00;

        let mut sb = WilliamsExtSoundBoard::new(
            &rom,
            SoundBoardConfig {
                clock_hz: SOUND_CLOCK_STANDARD_HZ,
                extended_ram: true,
                has_cvsd: true,
                map_kind: SoundMapKind::Gen1,
                pia_pa_input_override: false,
            },
        );
        sb.begin_frame();
        sb.run_cycles(2000);

        assert!(
            sb.cvsd_bits_clocked() > 20,
            "expected PIA2 CB2 rising edges to clock HC55516 bits, got {}",
            sb.cvsd_bits_clocked()
        );
        let peak = sb.audio().iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        assert!(peak > 500, "expected non-zero HC55516 CVSD speech waveform, peak={peak}");
    }

    #[test]
    fn blitter_sc1_clip_window_and_sc2_blaster_remap_behave_accurately() {
        struct MockBus {
            mem: [u8; 0x10000],
        }
        impl BlitterBus for MockBus {
            fn read_cpu(&mut self, addr: u16) -> u8 {
                self.mem[usize::from(addr)]
            }
            fn read_vram(&self, addr: u16) -> u8 {
                self.mem[usize::from(addr)]
            }
            fn write_cpu(&mut self, addr: u16, val: u8) {
                self.mem[usize::from(addr)] = val;
            }
        }

        // SC1 Sinistar clip window at $7400 blocks $7400..$BFFF but permits <$7400 and >=$C000.
        let mut bus = MockBus { mem: [0u8; 0x10000] };
        bus.mem[0x1000] = 0xAB;
        let mut sc1 = WilliamsBlitter::new(false, 0x7400, None);
        sc1.set_window_enable(true);
        sc1.write_reg(2, 0x10);
        sc1.write_reg(3, 0x00);
        sc1.write_reg(6, 1 ^ 4); // SC1 width XOR 4
        sc1.write_reg(7, 1 ^ 4); // SC1 height XOR 4

        // Blocked in $7400..$BFFF:
        sc1.write_reg(4, 0x74);
        sc1.write_reg(5, 0x00);
        let _ = sc1.execute(0x00, &mut bus);
        assert_eq!(bus.mem[0x7400], 0x00);

        // Allowed below $7400:
        sc1.write_reg(4, 0x73);
        sc1.write_reg(5, 0xFF);
        let _ = sc1.execute(0x00, &mut bus);
        assert_eq!(bus.mem[0x73FF], 0xAB);

        // Allowed in $D000 SRAM even with window enabled:
        sc1.write_reg(4, 0xD0);
        sc1.write_reg(5, 0x00);
        let _ = sc1.execute(0x00, &mut bus);
        assert_eq!(bus.mem[0xD000], 0xAB);

        // SC2 Blaster remap PROM (no XOR 4 quirk, remaps nibbles via bank 1).
        let mut prom = vec![0u8; 0x800];
        for i in 0..16u8 {
            prom[16 + usize::from(i)] = i ^ 0x0F;
        }
        let mut sc2 = WilliamsBlitter::new(true, 0x9700, Some(&prom));
        sc2.set_remap_index(1);
        bus.mem[0x2000] = 0x3A;
        sc2.write_reg(2, 0x20);
        sc2.write_reg(3, 0x00);
        sc2.write_reg(4, 0x30);
        sc2.write_reg(5, 0x00);
        sc2.write_reg(6, 1); // SC2: exact width = 1 (no XOR 4)
        sc2.write_reg(7, 1);
        let _ = sc2.execute(0x00, &mut bus);
        assert_eq!(bus.mem[0x3000], 0xC5);
    }

    #[test]
    fn sinistar_savestate_roundtrip_is_bit_deterministic() {
        // Synthetic Sinistar-layout ROMs: main 6809 increments $D000 SRAM and writes palette/VRAM,
        // sound 6808 clocks HC55516 CVSD speech bits via PIA2 CA2/CB2.
        let mut main_rom = vec![0x12u8; 0x10000]; // 6809 NOP
        let main_prog: &[u8] = &[
            0x86, 0xFF, // LDA #$FF
            0xB7, 0xC0, 0x01, // STA $C001 (palette 1 = white)
            0xB7, 0x05, 0x20, // STA $0520 (VRAM visible pixel)
            0x7C, 0xD0, 0x00, // INC $D000 (Sinistar SRAM)
            0x20, 0xFB, // BRA -5 (tight INC loop)
        ];
        main_rom[0xE000..0xE000 + main_prog.len()].copy_from_slice(main_prog);
        main_rom[0xFFFE] = 0xE0;
        main_rom[0xFFFF] = 0x00;

        let mut snd_rom = vec![0x01u8; 0x10000];
        let snd_prog: &[u8] = &[
            0x86, 0x3C, 0xB7, 0x04, 0x01, // CA2=1
            0x86, 0x34, 0xB7, 0x04, 0x03, // CB2=0
            0x86, 0x3C, 0xB7, 0x04, 0x03, // CB2=1
            0x20, 0xF4,
        ];
        snd_rom[0xF000..0xF000 + snd_prog.len()].copy_from_slice(snd_prog);
        snd_rom[0xFFFE] = 0xF0;
        snd_rom[0xFFFF] = 0x00;

        static TEST_REGIONS: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x10000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "main.rom",
                    size: 0x10000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "soundcpu",
                total_size: 0x10000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "snd.rom",
                    size: 0x10000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
        ];
        static TEST_DESC: RomSetDesc = RomSetDesc {
            shortname: "sinistar",
            parent: None,
            bios: None,
            description: "Synthetic Sinistar Test",
            year: "1982",
            manufacturer: "Test",
            driver_id: DRIVER_ID,
            screen: ScreenSpec {
                width: 292,
                height: 240,
                refresh_hz: 60.096_153_846_153_85,
                orientation: Orientation::Rotate270,
            },
            players: 2,
            buttons: 2,
            uses_pointer: false,
            uses_analog: true,
            regions: TEST_REGIONS,
        };

        let zip = build_stored_zip(&[("main.rom", &main_rom), ("snd.rom", &snd_rom)]);
        let loaded = load_rom_set(&TEST_DESC, &zip, &EmptyRomSource).expect("load test rom");
        let cfg = DriverConfig::default();
        let mut board_a = WilliamsExtBoard::new(&loaded, &cfg).expect("create board_a");
        let mut board_b = WilliamsExtBoard::new(&loaded, &cfg).expect("create board_b");

        let input = FrameInput::default();
        for _ in 0..8 {
            board_a.step_frame(&input, true, true);
        }

        let mut save_io = StateIo::save();
        board_a.state(&mut save_io);
        let blob = save_io.into_bytes();

        let mut load_io = StateIo::load(blob);
        board_b.state(&mut load_io);
        assert!(load_io.failed().is_none(), "savestate load failed: {:?}", load_io.failed());

        for _ in 0..8 {
            board_a.step_frame(&input, true, true);
            board_b.step_frame(&input, true, true);
            assert_eq!(board_a.video_frame().rgba, board_b.video_frame().rgba);
            assert_eq!(board_a.audio_samples(), board_b.audio_samples());
            assert_eq!(board_a.cvsd_bits_clocked(), board_b.cvsd_bits_clocked());
        }
        assert!(board_a.cvsd_bits_clocked() > 0);
    }
}
