//! Classic early-1980s mixed-CPU arcade board drivers:
//! - Nintendo Donkey Kong (`dkong`: Z80 + Intel 8035 MCU + discrete SFX)
//! - Atari Centipede (`centiped`: MOS 6502 + POKEY + ER2055 EAROM + trackball)
//! - Williams 1st-Generation (`williams`: MC6809E + MC6808/MC1408 DAC sound board +
//!   SC1 blitter for Defender, Stargate, Joust, Robotron: 2084, and Bubbles)

pub mod centiped;
pub mod centiped_kit;
pub mod centiped_roms;
pub mod dkong;
pub mod dkong_roms;
pub mod williams;
pub mod williams_roms;
pub mod williams_sound;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// All arcade board driver factories provided by the Classic mixed-CPU family.
static CLASSIC_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: dkong::DRIVER_ID,
        family_name: "Nintendo Donkey Kong (TKG-04)",
        create: dkong::create_driver,
    },
    DriverFactory {
        driver_id: centiped::DRIVER_ID,
        family_name: "Atari Centipede",
        create: centiped::create_driver,
    },
    DriverFactory {
        driver_id: williams::DRIVER_ID,
        family_name: "Williams 1st-Gen (6809/6808)",
        create: williams::create_driver,
    },
];

/// Returns all board driver factories provided by the Classic family.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    CLASSIC_DRIVERS
}

/// Returns all parent and clone ROM set manifests provided by the Classic family.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut sets = Vec::with_capacity(
        dkong_roms::ROM_SETS.len() + centiped_roms::ROM_SETS.len() + williams_roms::ROM_SETS.len(),
    );
    sets.extend_from_slice(dkong_roms::ROM_SETS);
    sets.extend_from_slice(centiped_roms::ROM_SETS);
    sets.extend_from_slice(williams_roms::ROM_SETS);
    sets
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use cab_rom::{
        EmptyRomSource, LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc,
        ScreenSpec, build_stored_zip, load_rom_set,
    };
    use forge_state::StateIo;

    use super::*;
    use crate::classic::centiped::Er2055;
    use crate::classic::williams::{Sc1Blitter, Sc1Bus};
    use crate::classic::williams_sound::{M6800Bus, M6800Cpu, Pia6821};
    use crate::{DriverConfig, FrameInput};

    #[test]
    fn classic_registry_manifests_are_unique_and_consistent() {
        let drvs = drivers();
        assert_eq!(drvs.len(), 3);
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert!(drv_ids.contains("dkong"));
        assert!(drv_ids.contains("centiped"));
        assert!(drv_ids.contains("williams"));

        let sets = rom_sets();
        assert_eq!(sets.len(), 36);

        let mut seen = HashSet::new();
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate ROM set shortname '{}'", s.shortname);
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
    fn er2055_earom_erase_write_and_read_cycle() {
        let mut earom = Er2055::new();
        assert_eq!(earom.as_slice()[5], 0xFF);

        // Write 0xA5 to address 5: CS1=1 (0x08), C1=0 (DB1=1 -> 0x02), C2=0 (0x00), CK=0.
        earom.write_addr_data(5, 0xA5);
        earom.write_control(0x0A);
        assert_eq!(earom.as_slice()[5], 0xA5);

        // Writing 0xFF without erasing performs bitwise AND (remains 0xA5).
        earom.write_addr_data(5, 0xFF);
        earom.write_control(0x0B);
        earom.write_control(0x0A);
        assert_eq!(earom.as_slice()[5], 0xA5);

        // Read back address 5: CS1=1 (0x08), C1=1 (DB1=0), CK pulse high -> low.
        earom.write_addr_data(5, 0x00);
        earom.write_control(0x09);
        earom.write_control(0x08);
        assert_eq!(earom.read_data(), 0xA5);

        // Erase address 5: CS1=1 (0x08), C1=0 (DB1=1 -> 0x02), C2=1 (0x04).
        earom.write_control(0x0E);
        assert_eq!(earom.as_slice()[5], 0xFF);
    }

    #[test]
    fn pia6821_edge_irq_and_cb2_mux() {
        let mut pia = Pia6821::new();
        // Configure Port B as input, ORB selected (bit 2), CB1 rising-edge IRQ enabled, CB2 high.
        pia.write(3, 0x3F);
        assert!(pia.cb2_out());
        assert!(!pia.irq_b());

        // Rising edge on CB1 asserts IRQB.
        pia.set_cb1(false);
        pia.set_cb1(true);
        assert!(pia.irq_b());
        assert_eq!(pia.read(3, None, None) & 0x80, 0x80);

        // Reading Port B data register clears IRQB1 flag.
        pia.set_port_b_input(0x5A);
        assert_eq!(pia.read(2, None, None), 0x5A);
        assert!(!pia.irq_b());

        // Toggle CB2 low via CRB manual output.
        pia.write(3, 0x37);
        assert!(!pia.cb2_out());
    }

    struct Simple6800Bus {
        mem: [u8; 0x10000],
    }

    impl M6800Bus for Simple6800Bus {
        fn read(&mut self, addr: u16) -> u8 {
            self.mem[usize::from(addr)]
        }

        fn write(&mut self, addr: u16, val: u8) {
            self.mem[usize::from(addr)] = val;
        }
    }

    #[test]
    fn m6800_cpu_arithmetic_subroutine_and_irq() {
        let mut bus = Simple6800Bus { mem: [0; 0x10000] };
        bus.mem[0xFFFE] = 0xF0;
        bus.mem[0xFFFF] = 0x00;
        bus.mem[0xFFF8] = 0xF0;
        bus.mem[0xFFF9] = 0x20;

        let prog: &[u8] = &[
            0x8E, 0x00, 0x7F, // LDS #$007F
            0x86, 0x12, // LDAA #$12
            0xC6, 0x34, // LDAB #$34
            0x1B, // ABA -> A = $46
            0x97, 0x10, // STAA $10
            0x0E, // CLI
            0x3E, // WAI
            0x20, 0xFE, // BRA $F00C
        ];
        bus.mem[0xF000..0xF000 + prog.len()].copy_from_slice(prog);

        bus.mem[0xF020] = 0x7C; // INC ext
        bus.mem[0xF021] = 0x00;
        bus.mem[0xF022] = 0x10;
        bus.mem[0xF023] = 0x3B; // RTI

        let mut cpu = M6800Cpu::new();
        cpu.reset(&mut bus);

        for _ in 0..7 {
            cpu.step(&mut bus);
        }
        assert_eq!(bus.mem[0x0010], 0x46);
        assert!(cpu.wai);

        cpu.set_irq(true);
        cpu.step(&mut bus);
        cpu.set_irq(false);
        cpu.step(&mut bus);
        cpu.step(&mut bus);
        assert_eq!(bus.mem[0x0010], 0x47);
        assert!(!cpu.wai);
    }

    struct ArraySc1Bus {
        mem: [u8; 0x10000],
    }

    impl Sc1Bus for ArraySc1Bus {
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

    #[test]
    fn sc1_blitter_size_xor_and_fg_transparency() {
        let mut blitter = Sc1Blitter::default();
        let mut bus = ArraySc1Bus { mem: [0u8; 0x10000] };
        bus.mem[0x1000] = 0xA0;
        bus.mem[0x1001] = 0x05;
        bus.mem[0x2000] = 0x33;
        bus.mem[0x2001] = 0x44;

        blitter.write_reg(2, 0x10);
        blitter.write_reg(3, 0x00);
        blitter.write_reg(4, 0x20);
        blitter.write_reg(5, 0x00);
        blitter.write_reg(6, 2 ^ 4);
        blitter.write_reg(7, 1 ^ 4);

        let halt = blitter.execute(0x08, &mut bus);
        assert!(halt > 0);
        assert_eq!(bus.mem[0x2000], 0xA3);
        assert_eq!(bus.mem[0x2001], 0x45);
    }

    fn verify_synthetic_driver_roundtrip(loaded: &LoadedRomSet) {
        let cfg = DriverConfig::default();
        let mut drv_a = crate::registry::create_driver(loaded, &cfg).expect("create driver A");
        let mut drv_b = crate::registry::create_driver(loaded, &cfg).expect("create driver B");
        let input = FrameInput::default();

        for _ in 0..4 {
            drv_a.step_frame(&input, true, true);
        }

        let mut save_io = StateIo::save();
        drv_a.state(&mut save_io);
        assert!(save_io.failed().is_none());
        let blob = save_io.into_bytes();
        assert!(!blob.is_empty());

        let mut load_io = StateIo::load(blob);
        drv_b.state(&mut load_io);
        assert!(
            load_io.failed().is_none(),
            "state load failed for {}: {:?}",
            loaded.desc.shortname,
            load_io.failed()
        );

        for _ in 0..4 {
            drv_a.step_frame(&input, true, true);
            drv_b.step_frame(&input, true, true);
        }

        assert_eq!(drv_a.video_frame().rgba, drv_b.video_frame().rgba);
        assert_eq!(drv_a.audio_samples(), drv_b.audio_samples());
        assert_eq!(drv_a.system_ram(), drv_b.system_ram());
    }

    #[test]
    fn synthetic_boards_step_and_savestate_roundtrip() {
        // 1. Donkey Kong synthetic set
        static DK_REGIONS: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x4000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "main.bin",
                    size: 0x4000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "soundcpu",
                total_size: 0x1000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "snd.bin",
                    size: 0x1000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "gfx1",
                total_size: 0x1000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "gfx1.bin",
                    size: 0x1000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "gfx2",
                total_size: 0x2000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "gfx2.bin",
                    size: 0x2000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "proms",
                total_size: 0x300,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "prom.bin",
                    size: 0x300,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
        ];
        static DK_SYNTH: RomSetDesc = RomSetDesc {
            shortname: "dkong_synth",
            parent: None,
            bios: None,
            description: "Synthetic Donkey Kong",
            year: "1981",
            manufacturer: "Test",
            driver_id: "dkong",
            screen: ScreenSpec {
                width: 256,
                height: 224,
                refresh_hz: 60.606_060_606_060_61,
                orientation: Orientation::Rotate270,
            },
            players: 2,
            buttons: 1,
            uses_pointer: false,
            uses_analog: false,
            regions: DK_REGIONS,
        };
        let mut dk_main = vec![0u8; 0x4000];
        dk_main[0] = 0x18; // JR -2
        dk_main[1] = 0xFE;
        let mut dk_snd = vec![0u8; 0x1000];
        dk_snd[0] = 0x04; // JMP 0
        dk_snd[1] = 0x00;
        let dk_zip = build_stored_zip(&[
            ("main.bin", &dk_main),
            ("snd.bin", &dk_snd),
            ("gfx1.bin", &vec![0u8; 0x1000]),
            ("gfx2.bin", &vec![0u8; 0x2000]),
            ("prom.bin", &vec![0u8; 0x300]),
        ]);
        let dk_loaded = load_rom_set(&DK_SYNTH, &dk_zip, &EmptyRomSource).expect("load dk");
        verify_synthetic_driver_roundtrip(&dk_loaded);

        // 2. Centipede synthetic set
        static CP_REGIONS: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x2000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "main.bin",
                    size: 0x2000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "gfx1",
                total_size: 0x1000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "gfx1.bin",
                    size: 0x1000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
        ];
        static CP_SYNTH: RomSetDesc = RomSetDesc {
            shortname: "centiped_synth",
            parent: None,
            bios: None,
            description: "Synthetic Centipede",
            year: "1980",
            manufacturer: "Test",
            driver_id: "centiped",
            screen: ScreenSpec {
                width: 256,
                height: 240,
                refresh_hz: 60.0,
                orientation: Orientation::Rotate270,
            },
            players: 2,
            buttons: 1,
            uses_pointer: true,
            uses_analog: true,
            regions: CP_REGIONS,
        };
        let mut cp_main = vec![0u8; 0x2000];
        cp_main[0x0000] = 0x4C; // JMP $2000
        cp_main[0x0001] = 0x00;
        cp_main[0x0002] = 0x20;
        cp_main[0x1FFC] = 0x00;
        cp_main[0x1FFD] = 0x20;
        cp_main[0x1FFE] = 0x00;
        cp_main[0x1FFF] = 0x20;
        let cp_zip = build_stored_zip(&[("main.bin", &cp_main), ("gfx1.bin", &vec![0u8; 0x1000])]);
        let cp_loaded = load_rom_set(&CP_SYNTH, &cp_zip, &EmptyRomSource).expect("load centiped");
        verify_synthetic_driver_roundtrip(&cp_loaded);
        let mut board = crate::registry::create_driver(&cp_loaded, &DriverConfig::default())
            .expect("create centiped");
        let mut probe = StateIo::probe();
        board.state(&mut probe);
        assert!(probe.shape().starts_with("CNTPv2{"), "{}", probe.shape());
        assert_eq!(
            probe.shape_hash(),
            0x7B57_90EE_D2DD_F6B2,
            "a changed layout needs a new version"
        );

        // 3. Williams synthetic set (Joust standard board + SC1 blitter)
        static WM_REGIONS: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x10000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "main.bin",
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
                    name: "snd.bin",
                    size: 0x10000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
        ];
        static WM_SYNTH: RomSetDesc = RomSetDesc {
            shortname: "joust",
            parent: None,
            bios: None,
            description: "Synthetic Williams Joust",
            year: "1982",
            manufacturer: "Test",
            driver_id: "williams",
            screen: ScreenSpec {
                width: 292,
                height: 240,
                refresh_hz: 60.096_153_846_153_85,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 1,
            uses_pointer: false,
            uses_analog: false,
            regions: WM_REGIONS,
        };
        let mut wm_main = vec![0u8; 0x10000];
        wm_main[0xF000] = 0x20; // BRA -2
        wm_main[0xF001] = 0xFE;
        wm_main[0xFFFE] = 0xF0;
        wm_main[0xFFFF] = 0x00;
        let mut wm_snd = vec![0u8; 0x10000];
        wm_snd[0xF000] = 0x20; // BRA -2
        wm_snd[0xF001] = 0xFE;
        wm_snd[0xFFFE] = 0xF0;
        wm_snd[0xFFFF] = 0x00;
        let wm_zip = build_stored_zip(&[("main.bin", &wm_main), ("snd.bin", &wm_snd)]);
        let wm_loaded = load_rom_set(&WM_SYNTH, &wm_zip, &EmptyRomSource).expect("load williams");
        verify_synthetic_driver_roundtrip(&wm_loaded);
    }

    #[test]
    fn centiped_pokey_audio_and_trackball_inputs() {
        static CP_REGIONS: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x2000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "main.bin",
                    size: 0x2000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "gfx1",
                total_size: 0x1000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "gfx1.bin",
                    size: 0x1000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
        ];
        static CP_SYNTH: RomSetDesc = RomSetDesc {
            shortname: "centiped_audio_test",
            parent: None,
            bios: None,
            description: "Synthetic Centipede Audio/Trackball Test",
            year: "1980",
            manufacturer: "Test",
            driver_id: "centiped",
            screen: ScreenSpec {
                width: 256,
                height: 240,
                refresh_hz: 60.0,
                orientation: Orientation::Rotate270,
            },
            players: 2,
            buttons: 1,
            uses_pointer: true,
            uses_analog: true,
            regions: CP_REGIONS,
        };

        // 6502 program at $2000:
        // Enable POKEY square wave on ch0 (AUDF1=$40, AUDC1=$AF, SKCTL=$03),
        // then continuously poll IN0 ($0C00) into $00 and IN2 ($0C02) into $01.
        let mut prg = vec![0u8; 0x2000];
        let code: &[u8] = &[
            0xA9, 0x03, 0x8D, 0x0F, 0x10, // LDA #$03; STA $100F (SKCTL)
            0xA9, 0x40, 0x8D, 0x00, 0x10, // LDA #$40; STA $1000 (AUDF1)
            0xA9, 0xAF, 0x8D, 0x01, 0x10, // LDA #$AF; STA $1001 (AUDC1)
            0xAD, 0x00, 0x0C, 0x85, 0x00, // LDA $0C00; STA $00 (IN0 track X)
            0xAD, 0x02, 0x0C, 0x85, 0x01, // LDA $0C02; STA $01 (IN2 track Y)
            0x4C, 0x0F, 0x20, // JMP $200F
        ];
        prg[..code.len()].copy_from_slice(code);
        prg[0x1FFC] = 0x00;
        prg[0x1FFD] = 0x20;
        prg[0x1FFE] = 0x0F;
        prg[0x1FFF] = 0x20;

        let zip = build_stored_zip(&[("main.bin", &prg), ("gfx1.bin", &vec![0u8; 0x1000])]);
        let loaded = load_rom_set(&CP_SYNTH, &zip, &EmptyRomSource).expect("load centiped");
        let mut drv = crate::registry::create_driver(&loaded, &DriverConfig::default())
            .expect("create centiped");

        let mut input = FrameInput::default();
        input.pointer.dx = 8.0;
        input.pointer.dy = 6.0;
        drv.step_frame(&input, false, true);

        let peak = drv.audio_samples().iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        assert!(peak > 500, "expected active POKEY audio, got peak={peak}");

        let ram = drv.system_ram().expect("centiped work ram");
        // Trackball X counter (low 4 bits) and Y counter should both have moved from 0.
        assert_ne!(ram[0] & 0x0F, 0, "expected trackball X counter movement");
        assert_ne!(ram[1] & 0x0F, 0, "expected trackball Y counter movement");
    }

    #[test]
    fn williams_sound_board_command_produces_dac_audio() {
        static WM_REGIONS: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x10000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "main.bin",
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
                    name: "snd.bin",
                    size: 0x10000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
        ];
        static WM_SYNTH: RomSetDesc = RomSetDesc {
            shortname: "joust",
            parent: None,
            bios: None,
            description: "Synthetic Williams Audio Test",
            year: "1982",
            manufacturer: "Test",
            driver_id: "williams",
            screen: ScreenSpec {
                width: 292,
                height: 240,
                refresh_hz: 60.096_153_846_153_85,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 1,
            uses_pointer: false,
            uses_analog: false,
            regions: WM_REGIONS,
        };

        // Main 6809 at $F000: brief delay so 6808 finishes boot into WAI, then configure
        // PIA1 Port B as output ($C80E/$C80F), pulse idle $3F, and send cmd $05.
        let mut main = vec![0u8; 0x10000];
        let main_code: &[u8] = &[
            0x8E, 0x00, 0x40, // LDX #$0040
            0x30, 0x1F, // LEAX -1,X
            0x26, 0xFC, // BNE -4
            0x86, 0xFF, 0xB7, 0xC8, 0x0E, // LDA #$FF; STA $C80E (DDRB)
            0x86, 0x04, 0xB7, 0xC8, 0x0F, // LDA #$04; STA $C80F (CRB -> ORB)
            0x86, 0x3F, 0xB7, 0xC8, 0x0E, // LDA #$3F; STA $C80E (idle, CB1=0)
            0x86, 0x05, 0xB7, 0xC8, 0x0E, // LDA #$05; STA $C80E (cmd $05, CB1=1)
            0x20, 0xFE, // BRA -2
        ];
        main[0xF000..0xF000 + main_code.len()].copy_from_slice(main_code);
        main[0xFFFE] = 0xF0;
        main[0xFFFF] = 0x00;

        // Sound 6808 at $F000: configure PIA2 Port A as output, enable CB1 rising-edge IRQ,
        // wait for IRQ, then toggle DAC output $20 <-> $E0 continuously.
        let mut snd = vec![0u8; 0x10000];
        let snd_code: &[u8] = &[
            0x8E, 0x00, 0x7F, // LDS #$007F
            0x86, 0xFF, 0xB7, 0x04, 0x00, // LDAA #$FF; STAA $0400 (DDRA)
            0x86, 0x04, 0xB7, 0x04, 0x01, // LDAA #$04; STAA $0401 (CRA -> ORA)
            0x86, 0x07, 0xB7, 0x04,
            0x03, // LDAA #$07; STAA $0403 (CRB -> ORB, CB1 rising IRQ)
            0x0E, // CLI
            0x3E, // WAI
            0x86, 0xE0, 0xB7, 0x04, 0x00, // LDAA #$E0; STAA $0400 (DAC high)
            0x86, 0x20, 0xB7, 0x04, 0x00, // LDAA #$20; STAA $0400 (DAC low)
            0x20, 0xF4, // BRA loop
        ];
        snd[0xF000..0xF000 + snd_code.len()].copy_from_slice(snd_code);
        // IRQ handler at $F040: read $0402 to clear IRQB, then RTI.
        snd[0xF040] = 0xB6; // LDAA $0402
        snd[0xF041] = 0x04;
        snd[0xF042] = 0x02;
        snd[0xF043] = 0x3B; // RTI
        snd[0xFFFE] = 0xF0;
        snd[0xFFFF] = 0x00;
        snd[0xFFF8] = 0xF0;
        snd[0xFFF9] = 0x40;

        let zip = build_stored_zip(&[("main.bin", &main), ("snd.bin", &snd)]);
        let loaded = load_rom_set(&WM_SYNTH, &zip, &EmptyRomSource).expect("load williams");
        let mut drv = crate::registry::create_driver(&loaded, &DriverConfig::default())
            .expect("create williams");

        drv.step_frame(&FrameInput::default(), false, true);
        let peak = drv.audio_samples().iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        assert!(peak > 1000, "expected active 6808 DAC audio, got peak={peak}");
    }
}
