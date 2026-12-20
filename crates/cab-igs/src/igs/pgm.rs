//! IGS PolyGame Master (PGM) arcade board driver (`cab-drivers`).
//!
//! Hardware architecture (audited MAME `mame0289` `src/mame/igs/pgm.cpp`, BSD-3-Clause):
//! - Main CPU: Motorola MC68000 @ 20.0 MHz (`forge-m68000`)
//! - Sound CPU: Zilog Z80 @ 8.4672 MHz (`33.8688 MHz / 4`, `forge-z80`), RAM-loaded by 68000
//! - Sound chip: ICS2115 WaveFront 32-voice synthesizer @ 33.8688 MHz (`forge-ics2115`,
//!   33,075 Hz native stereo resampled via `AudioMixer::mix_resampled_stereo`)
//! - Video chip: IGS023 (`448x224 @ ~59.1856 Hz`, BG 32x32x5bpp + rowscroll, TX 8x8x4bpp,
//!   zoomed RLE 5bpp sprites, xRGB555 palette)
//! - RTC: EM V3021 deterministic serial BCD clock
//! - Built-in BIOS: `forge-pgm-bios` clean-room 68000 BIOS (zero external `pgm.zip` required),
//!   with optional `pgm.zip` / `set_firmware_override` support
//! - Cartridge protections: ASIC 3 (`orlegend`), IGS025 + IGS012 (`drgw2`), IGS025 + IGS022
//!   (`killbld`, `drgw3`, `dwex`), IGS025 + IGS028 (`olds`), real `IGS027A` ARM7TDMI Type 1/2/3
//!   (`forge-arm7tdmi`), and audited Type 1 protocol simulation (`kov`, `ddp3`, `ket`, `espgal`,
//!   `puzzli2`, `py2k2`, `puzlstar`, `oldsplus`, `pgm3in1`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{ICS2115, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_pgm_bios::{PgmBiosConfig, PgmRegion, build_pgm_bios};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::igs::pgm_arm::{PgmArm, PgmArmKind};
use crate::igs::pgm_crypt::{
    Drgw2Patch, PgmCrypt, THEGLADA_JUMPTABLE_BASE, fill_dummy_internal_arm_region,
    patch_drgw2_maincpu, patch_dummy_internal_arm_region_theglad, patch_dwpc_internal_arm_rom,
    patch_external_arm_rom_jumptable_theglada, patch_type3_internal_arm_region,
};
use crate::igs::pgm_ics2115::{ICS2115_CLOCK_HZ, PgmIcs2115};
use crate::igs::pgm_manifest::{
    PgmCryptKind, PgmMeta, PgmPostLoadOp, PgmProtKind, Type1ArmSub, Type1SimSub, Type2ArmSub,
    Type3ArmSub, meta_for,
};
use crate::igs::pgm_prot::{
    Asic3Orlegend, Igs012, Igs022, Igs025, Igs025SourceTable, Igs028, Type1Sim, Type1SimKind,
};
use crate::igs::pgm_rtc::V3021Rtc;
use crate::igs::pgm_video::{Igs023Video, PGM_HEIGHT, PGM_TOTAL_LINES, PGM_WIDTH};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, Region, VideoFrame};

/// Stock MC68000 clock in Hz (`20 MHz`).
const M68K_CLOCK_HZ: u64 = 20_000_000;
/// Exact MC68000 cycles per scanline (`20 MHz / (10 MHz / 640) = 1280`).
const M68K_CYCLES_PER_LINE: u64 = 1280;
/// Sub-slices per scanline for tight 68000 <-> ARM7 synchronization.
const SLICES_PER_LINE: u64 = 4;
/// Stock Z80 clock in Hz (`33.8688 MHz / 4 = 8,467,200 Hz`).
const Z80_CLOCK_HZ: u64 = 8_467_200;
/// Exact horizontal line rate denominator (`10_000_000 / 640 = 15_625 Hz`).
const LINE_RATE_HZ: u64 = 15_625;
/// Analog stick deadzone threshold for modern gamepad D-pad fallback.
const STICK_DEADZONE: i16 = 8_192;

/// Active cartridge protection device for a PGM board instance.
#[derive(Clone, Debug)]
enum ActiveProt {
    None,
    Asic3(Asic3Orlegend),
    Drgw2 {
        igs025: Igs025,
        igs012: Igs012,
    },
    Killbld {
        igs025: Igs025,
        igs022: Igs022,
        shared_ram: Vec<u16>,
        prot_rom: Vec<u8>,
    },
    Drgw3 {
        igs025: Igs025,
        igs022: Igs022,
        shared_ram: Vec<u16>,
        prot_rom: Vec<u8>,
    },
    Olds {
        igs025: Igs025,
        igs028: Igs028,
        shared_ram: Vec<u16>,
        prot_rom: Vec<u8>,
    },
    Arm(Box<PgmArm>),
    Type1Sim {
        sim: Box<Type1Sim>,
        /// Command latch base (`0x40_0000` for `ket`/`espgal`, `0x50_0000` otherwise).
        latch_base: u32,
        /// Whether `0x4F_0000..=0x4F_003F` protection RAM window is mapped.
        has_protram: bool,
        /// Region byte fed to `Type1Sim` commands.
        region: u8,
    },
}

/// Mutable hardware state accessed through the 68000 and Z80 bus adapters.
#[derive(Clone, Debug)]
struct PgmHardware {
    meta: &'static PgmMeta,
    config: DriverConfig,

    // ROMs (immutable after decryption, stored in board)
    bios_rom: Vec<u8>,
    main_rom: Vec<u8>,
    tile_rom: Vec<u8>,
    sprcol: Vec<u16>,
    sprmask: Vec<u16>,
    /// Default SRAM region kept empty unless needed.
    ics_rom: Vec<u8>,

    // RAMs
    main_ram: Vec<u8>, // 128 KiB battery-backed Work RAM
    z80_ram: Vec<u8>,  // 64 KiB shared Z80 RAM

    // Peripherals
    video: Igs023Video,
    ics: PgmIcs2115,
    rtc: V3021Rtc,
    prot: ActiveProt,

    // Latches, IRQ lines, and Z80 control
    sound_latch: [u8; 3],
    z80_halted: bool,
    z80_reset_pulse: bool,
    z80_nmi_pending: bool,
    m68k_irq4: bool,
    m68k_irq6: bool,
    current_vpos: u16,
    coin_counters: u8,

    // Live frame input snapshot
    input: FrameInput,
    /// Current 68000 PC passed through for Type1Sim hooks.
    m68k_pc_hint: u32,
}

impl PgmHardware {
    fn current_ipl(&self) -> u8 {
        if self.m68k_irq6 {
            6
        } else if self.m68k_irq4 {
            4
        } else {
            0
        }
    }

    fn read_pad_1p2p(&self) -> u16 {
        let mut v = 0xFFFFu16;
        let p1 = effective_pad(&self.input, 0);
        let p2 = effective_pad(&self.input, 1);

        if p1.has(ArcadePad::START) {
            v &= !0x0001;
        }
        if p1.has(ArcadePad::UP) {
            v &= !0x0002;
        }
        if p1.has(ArcadePad::DOWN) {
            v &= !0x0004;
        }
        if p1.has(ArcadePad::LEFT) {
            v &= !0x0008;
        }
        if p1.has(ArcadePad::RIGHT) {
            v &= !0x0010;
        }
        if p1.has(ArcadePad::BTN1) {
            v &= !0x0020;
        }
        if p1.has(ArcadePad::BTN2) {
            v &= !0x0040;
        }
        if p1.has(ArcadePad::BTN3) {
            v &= !0x0080;
        }

        if p2.has(ArcadePad::START) {
            v &= !0x0100;
        }
        if p2.has(ArcadePad::UP) {
            v &= !0x0200;
        }
        if p2.has(ArcadePad::DOWN) {
            v &= !0x0400;
        }
        if p2.has(ArcadePad::LEFT) {
            v &= !0x0800;
        }
        if p2.has(ArcadePad::RIGHT) {
            v &= !0x1000;
        }
        if p2.has(ArcadePad::BTN1) {
            v &= !0x2000;
        }
        if p2.has(ArcadePad::BTN2) {
            v &= !0x4000;
        }
        if p2.has(ArcadePad::BTN3) {
            v &= !0x8000;
        }
        v
    }

    fn read_pad_3p4p(&self) -> u16 {
        let mut v = 0xFFFFu16;
        let p3 = effective_pad(&self.input, 2);
        let p4 = effective_pad(&self.input, 3);

        if p3.has(ArcadePad::START) {
            v &= !0x0001;
        }
        if p3.has(ArcadePad::UP) {
            v &= !0x0002;
        }
        if p3.has(ArcadePad::DOWN) {
            v &= !0x0004;
        }
        if p3.has(ArcadePad::LEFT) {
            v &= !0x0008;
        }
        if p3.has(ArcadePad::RIGHT) {
            v &= !0x0010;
        }
        if p3.has(ArcadePad::BTN1) {
            v &= !0x0020;
        }
        if p3.has(ArcadePad::BTN2) {
            v &= !0x0040;
        }
        if p3.has(ArcadePad::BTN3) {
            v &= !0x0080;
        }

        if p4.has(ArcadePad::START) {
            v &= !0x0100;
        }
        if p4.has(ArcadePad::UP) {
            v &= !0x0200;
        }
        if p4.has(ArcadePad::DOWN) {
            v &= !0x0400;
        }
        if p4.has(ArcadePad::LEFT) {
            v &= !0x0800;
        }
        if p4.has(ArcadePad::RIGHT) {
            v &= !0x1000;
        }
        if p4.has(ArcadePad::BTN1) {
            v &= !0x2000;
        }
        if p4.has(ArcadePad::BTN2) {
            v &= !0x4000;
        }
        if p4.has(ArcadePad::BTN3) {
            v &= !0x8000;
        }
        v
    }

    fn read_service_btn4(&self) -> u16 {
        let mut v = 0xFFFFu16;
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x0001;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x0002;
        }
        if self.input.pads[2].has(ArcadePad::COIN) {
            v &= !0x0004;
        }
        if self.input.pads[3].has(ArcadePad::COIN) {
            v &= !0x0008;
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            v &= !0x0010;
        }
        if self.input.pads[0].has(ArcadePad::SERVICE) {
            v &= !0x0020;
        }
        if self.input.pads[0].has(ArcadePad::BTN4) {
            v &= !0x0100;
        }
        if self.input.pads[1].has(ArcadePad::BTN4) {
            v &= !0x0200;
        }
        if self.input.pads[2].has(ArcadePad::BTN4) {
            v &= !0x0400;
        }
        if self.input.pads[3].has(ArcadePad::BTN4) {
            v &= !0x0800;
        }
        v
    }

    fn read_dsw(&self) -> u16 {
        // Default SW1: all Off except Music (bit 1) and Voice (bit 2) On -> 0xFF.
        // Active-low bits: bit 0 = Service/Test, bit 3 = Free Play.
        let mut dsw = 0x00FFu16;
        if self.config.dip_a != 0 {
            dsw = u16::from(self.config.dip_a);
        }
        if self.config.free_play {
            dsw &= !0x0008;
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            dsw &= !0x0001;
        }
        0xFF00 | dsw
    }

    fn read_prot_word(&mut self, addr: u32) -> Option<u16> {
        let a = addr & 0x00FF_FFFE;
        match &mut self.prot {
            ActiveProt::None => None,
            ActiveProt::Asic3(asic3) => {
                if (0xC0_4000..=0xC0_400E).contains(&a) {
                    Some(asic3.read())
                } else {
                    None
                }
            }
            ActiveProt::Drgw2 { igs025, .. } => {
                if (0xD8_0000..=0xD8_0002).contains(&a) {
                    Some(igs025.prot_r((a - 0xD8_0000) >> 1))
                } else if (0xD0_0000..=0xD0_0FFE).contains(&a) {
                    Some(0)
                } else {
                    None
                }
            }
            ActiveProt::Killbld { igs025, shared_ram, .. } => {
                if (0x30_0000..=0x30_3FFE).contains(&a) {
                    Some(shared_ram[((a - 0x30_0000) >> 1) as usize])
                } else if (0xD4_0000..=0xD4_0002).contains(&a) {
                    Some(igs025.prot_r((a - 0xD4_0000) >> 1))
                } else {
                    None
                }
            }
            ActiveProt::Drgw3 { igs025, shared_ram, .. } => {
                if (0x30_0000..=0x30_3FFE).contains(&a) {
                    Some(shared_ram[((a - 0x30_0000) >> 1) as usize])
                } else if (0xDA_5610..=0xDA_5612).contains(&a) {
                    Some(igs025.prot_r((a - 0xDA_5610) >> 1))
                } else {
                    None
                }
            }
            ActiveProt::Olds { igs025, shared_ram, .. } => {
                if (0x40_0000..=0x40_3FFE).contains(&a) {
                    Some(shared_ram[((a - 0x40_0000) >> 1) as usize])
                } else if (0xDC_B400..=0xDC_B402).contains(&a) {
                    Some(igs025.prot_r((a - 0xDC_B400) >> 1))
                } else {
                    None
                }
            }
            ActiveProt::Arm(arm) => arm.m68k_read_word(a),
            ActiveProt::Type1Sim { sim, latch_base, has_protram, region } => {
                if a >= *latch_base && a <= *latch_base + 4 {
                    Some(sim.read_word((a - *latch_base) >> 1))
                } else if *has_protram && (0x4F_0000..=0x4F_003E).contains(&a) {
                    Some(sim.read_protram((a - 0x4F_0000) >> 1, *region))
                } else {
                    None
                }
            }
        }
    }

    fn write_prot_word(&mut self, addr: u32, data: u16, mask: u16) -> bool {
        let a = addr & 0x00FF_FFFE;
        match &mut self.prot {
            ActiveProt::None => false,
            ActiveProt::Asic3(asic3) => {
                if (0xC0_4000..=0xC0_400E).contains(&a) {
                    asic3.write((a - 0xC0_4000) >> 1, data);
                    true
                } else {
                    false
                }
            }
            ActiveProt::Drgw2 { igs025, .. } => {
                if (0xD8_0000..=0xD8_0002).contains(&a) {
                    igs025.drgw2_prot_w((a - 0xD8_0000) >> 1, data);
                    true
                } else {
                    (0xD0_0000..=0xD0_0FFE).contains(&a)
                }
            }
            ActiveProt::Killbld { igs025, igs022, shared_ram, prot_rom } => {
                if (0x30_0000..=0x30_3FFE).contains(&a) {
                    let slot = &mut shared_ram[((a - 0x30_0000) >> 1) as usize];
                    *slot = (*slot & !mask) | (data & mask);
                    true
                } else if (0xD4_0000..=0xD4_0002).contains(&a) {
                    if igs025.killbld_prot_w((a - 0xD4_0000) >> 1, data) {
                        igs022.handle_command(shared_ram, prot_rom);
                    }
                    true
                } else {
                    false
                }
            }
            ActiveProt::Drgw3 { igs025, igs022, shared_ram, prot_rom } => {
                if (0x30_0000..=0x30_3FFE).contains(&a) {
                    let slot = &mut shared_ram[((a - 0x30_0000) >> 1) as usize];
                    *slot = (*slot & !mask) | (data & mask);
                    true
                } else if (0xDA_5610..=0xDA_5612).contains(&a) {
                    if igs025.killbld_prot_w((a - 0xDA_5610) >> 1, data) {
                        igs022.handle_command(shared_ram, prot_rom);
                    }
                    true
                } else {
                    false
                }
            }
            ActiveProt::Olds { igs025, igs028, shared_ram, prot_rom } => {
                if (0x40_0000..=0x40_3FFE).contains(&a) {
                    let slot = &mut shared_ram[((a - 0x40_0000) >> 1) as usize];
                    *slot = (*slot & !mask) | (data & mask);
                    true
                } else if (0xDC_B400..=0xDC_B402).contains(&a) {
                    if igs025.olds_w((a - 0xDC_B400) >> 1, data) {
                        igs028.handle_command(shared_ram, prot_rom);
                    }
                    true
                } else {
                    false
                }
            }
            ActiveProt::Arm(arm) => {
                let claimed = arm.m68k_write_word(a, data, mask);
                if claimed && matches!(a, 0x50_0000..=0x50_0004 | 0x5C_0000 | 0x5C_0300 | 0xD1_0000)
                {
                    // Tightly catch up ARM7 on latch/FIQ writes so 68k polling sees fast replies.
                    arm.run_cycles(128);
                }
                claimed
            }
            ActiveProt::Type1Sim { sim, latch_base, region, .. } => {
                if a >= *latch_base && a <= *latch_base + 4 {
                    sim.write_word((a - *latch_base) >> 1, data, self.m68k_pc_hint, *region);
                    true
                } else {
                    false
                }
            }
        }
    }

    fn read_m68k_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if let Some(v) = self.read_prot_word(a) {
            return v;
        }
        match a {
            0x00_0000..=0x0F_FFFE => {
                if self.meta.has_own_bios {
                    read_be16(&self.main_rom, a as usize)
                } else {
                    let off = (a as usize) & (self.bios_rom.len().saturating_sub(1));
                    read_be16(&self.bios_rom, off)
                }
            }
            0x10_0000..=0x5F_FFFE => read_be16(&self.main_rom, a as usize),
            0x80_0000..=0x8F_FFFE => {
                let off = (a & 0x1_FFFE) as usize;
                u16::from_be_bytes([self.main_ram[off], self.main_ram[off + 1]])
            }
            0x90_0000..=0x9F_FFFE => self.video.read_vram_word(a),
            0xA0_0000..=0xA0_13FE => self.video.read_palette_word(a - 0xA0_0000),
            0xB0_0000..=0xB0_FFFE => self.video.read_reg_word(a - 0xB0_0000, self.current_vpos),
            0xC0_0002 => u16::from(self.sound_latch[0]),
            0xC0_0004 => u16::from(self.sound_latch[1]),
            0xC0_0006 => u16::from(self.rtc.read()),
            0xC0_000C => u16::from(self.sound_latch[2]),
            0xC0_8000 => self.read_pad_1p2p(),
            0xC0_8002 => self.read_pad_3p4p(),
            0xC0_8004 => self.read_service_btn4(),
            0xC0_8006 => self.read_dsw(),
            0xC1_0000..=0xC1_FFFE => {
                let off = (a & 0xFFFE) as usize;
                u16::from_be_bytes([self.z80_ram[off], self.z80_ram[off + 1]])
            }
            _ => 0xFFFF,
        }
    }

    fn write_m68k_word(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        if self.write_prot_word(a, data, mask) {
            return;
        }
        match a {
            0x70_0006 => {} // Watchdog kick
            0x80_0000..=0x8F_FFFE => {
                let off = (a & 0x1_FFFE) as usize;
                if (mask & 0xFF00) != 0 {
                    self.main_ram[off] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.main_ram[off + 1] = data as u8;
                }
            }
            0x90_0000..=0x9F_FFFE => self.video.write_vram_word(a, data, mask),
            0xA0_0000..=0xA0_13FE => self.video.write_palette_word(a - 0xA0_0000, data, mask),
            0xB0_0000..=0xB0_FFFE => self.video.write_reg_word(a - 0xB0_0000, data, mask),
            0xC0_0002 => {
                if (mask & 0x00FF) != 0 {
                    self.sound_latch[0] = data as u8;
                    self.z80_nmi_pending = true;
                }
            }
            0xC0_0004 => {
                if (mask & 0x00FF) != 0 {
                    self.sound_latch[1] = data as u8;
                }
            }
            0xC0_0006 => {
                if (mask & 0x00FF) != 0 {
                    self.rtc.write(data as u8);
                }
            }
            0xC0_0008 => {
                if data == 0x5050 {
                    self.ics.reset();
                    self.z80_halted = false;
                    self.z80_reset_pulse = true;
                } else {
                    self.z80_halted = true;
                }
            }
            0xC0_000A => {} // Z80 bus request control
            0xC0_000C => {
                if (mask & 0x00FF) != 0 {
                    self.sound_latch[2] = data as u8;
                }
            }
            0xC0_8006 => {
                self.coin_counters = (data & 0x0F) as u8;
            }
            0xC1_0000..=0xC1_FFFE => {
                let off = (a & 0xFFFE) as usize;
                if (mask & 0xFF00) != 0 {
                    self.z80_ram[off] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.z80_ram[off + 1] = data as u8;
                }
            }
            _ => {}
        }
    }
}

/// 68000 bus adapter over [`PgmHardware`].
struct PgmM68kBus<'a>(&'a mut PgmHardware);

impl M68kBus for PgmM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.0.read_m68k_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_m68k_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.0.write_m68k_word(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.0.write_m68k_word(addr & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_m68k_word(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        self.0.current_ipl()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.current_ipl() != 0 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 6 {
            self.0.m68k_irq6 = false;
        } else if level == 4 {
            self.0.m68k_irq4 = false;
        }
        None
    }

    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }
}

/// Z80 bus adapter over [`PgmHardware`].
struct PgmZ80Bus<'a>(&'a mut PgmHardware);

impl Z80Bus for PgmZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.z80_ram[usize::from(address)]
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.0.z80_ram[usize::from(address)] = value;
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port {
            0x8000..=0x8003 => self.0.ics.read((port & 3) as u8),
            0x8100..=0x81FF => self.0.sound_latch[2],
            0x8200..=0x82FF => self.0.sound_latch[0],
            0x8400..=0x84FF => self.0.sound_latch[1],
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port {
            0x8000..=0x8003 => self.0.ics.write((port & 3) as u8, value),
            0x8100..=0x81FF => self.0.sound_latch[2] = value,
            0x8200..=0x82FF => self.0.sound_latch[0] = value,
            0x8400..=0x84FF => self.0.sound_latch[1] = value,
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.ics.irq_pending()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.ics.irq_pending() { at } else { u64::MAX }
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.0.z80_nmi_pending {
            self.0.z80_nmi_pending = false;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.z80_nmi_pending { at } else { u64::MAX }
    }
}

/// Complete IGS PolyGame Master (PGM) arcade board instance.
pub struct PgmBoard {
    desc: &'static RomSetDesc,
    hw: PgmHardware,
    m68k: M68kCpu,
    z80: Z80Cpu,
    z80_cycle_rem: u64,
    arm_cycle_rem: u64,
    ics_sample_rem: u64,
    audio_sample_rem: u64,
    ics_buf: Vec<i16>,
    audio_mixer: AudioMixer,
    custom_bios: bool,
}

impl PgmBoard {
    /// Creates and initializes a PGM board instance from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required `"maincpu"` ROM data is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let meta = meta_for(rom_set.desc.shortname);
        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        let mut tile_rom = rom_set.region("igs023").map(<[u8]>::to_vec).unwrap_or_default();
        let mut sprcol_raw =
            rom_set.region("igs023:sprcol").map(<[u8]>::to_vec).unwrap_or_default();
        let mut sprmask_raw =
            rom_set.region("igs023:sprmask").map(<[u8]>::to_vec).unwrap_or_default();
        let mut ics_rom = rom_set.region("ics").map(<[u8]>::to_vec).unwrap_or_default();
        let mut arm_ext = rom_set.region("user1").map(<[u8]>::to_vec).unwrap_or_default();
        let mut arm_int = rom_set.region("prot").map(<[u8]>::to_vec).unwrap_or_default();
        let default_sram = rom_set.region("sram").map(<[u8]>::to_vec);

        // Apply post-load ROM_CONTINUE fixups before decryption.
        match meta.post_op {
            PgmPostLoadOp::None => {}
            PgmPostLoadOp::KetblSecondHalf => {
                if main_rom.len() >= 0x40_0000 {
                    main_rom.copy_within(0x20_0000..0x40_0000, 0x00_0000);
                }
            }
            PgmPostLoadOp::Lsqh2AudioContinue => {
                if ics_rom.len() >= 0x100_0000 {
                    ics_rom.copy_within(0xC0_0000..0x100_0000, 0x80_0000);
                    ics_rom.truncate(0xC0_0000);
                }
            }
        }

        // Apply audited ROM decryption and graphics/sample descrambling.
        let crypt = map_crypt_enum(meta.crypt);
        crypt.apply_all(
            &mut main_rom,
            if arm_ext.is_empty() { None } else { Some(&mut arm_ext) },
            if tile_rom.is_empty() { None } else { Some(&mut tile_rom) },
            if sprcol_raw.is_empty() { None } else { Some(&mut sprcol_raw) },
            if sprmask_raw.is_empty() { None } else { Some(&mut sprmask_raw) },
            if ics_rom.is_empty() { None } else { Some(&mut ics_rom) },
        );

        // Per-variant maincpu / ARM internal ROM patches matching MAME init routines.
        if let PgmProtKind::Igs012Igs025Drgw2 { variant } = meta.prot {
            let patch = match variant {
                0 => Drgw2Patch::World,
                1 => Drgw2Patch::V100x,
                2 => Drgw2Patch::Japan,
                3 => Drgw2Patch::China101,
                4 => Drgw2Patch::China,
                _ => Drgw2Patch::HongKong,
            };
            patch_drgw2_maincpu(&mut main_rom, patch);
        }

        if let PgmProtKind::ArmType2 { sub: Type2ArmSub::Dwpc, .. } = meta.prot {
            if arm_int.len() < 0x4000 {
                arm_int.resize(0x4000, 0);
            }
            patch_dwpc_internal_arm_rom(&mut arm_int);
        }

        if let PgmProtKind::ArmType3 { sub, .. } = meta.prot {
            if arm_int.len() < 0x4000 {
                arm_int.resize(0x4000, 0);
            }
            match sub {
                Type3ArmSub::Dmnfrnt => fill_dummy_internal_arm_region(&mut arm_int),
                Type3ArmSub::Theglad => {
                    patch_dummy_internal_arm_region_theglad(&mut arm_int, false)
                }
                Type3ArmSub::Theglada => {
                    patch_dummy_internal_arm_region_theglad(&mut arm_int, false);
                    patch_external_arm_rom_jumptable_theglada(
                        &mut arm_ext,
                        THEGLADA_JUMPTABLE_BASE,
                    );
                }
                Type3ArmSub::Svg => patch_dummy_internal_arm_region_theglad(&mut arm_int, true),
                Type3ArmSub::Svgpcb | Type3ArmSub::Happy6 => {
                    patch_dummy_internal_arm_region_theglad(&mut arm_int, false);
                }
                Type3ArmSub::Killbldp => {}
            }
            // Apply Type 3 internal-ROM region override when set has a non-0xFF default.
            if meta.region_default != 0xFF
                && let Some(off) = type3_region_offset(meta.shortname)
            {
                patch_type3_internal_arm_region(&mut arm_int, off, meta.region_default);
            }
        }

        // Convert sprite color and mask ROMs to power-of-two 16-bit LE slices.
        let sprcol = bytes_to_le_u16_pow2(&sprcol_raw);
        let sprmask = bytes_to_le_u16_pow2(&sprmask_raw);

        // Built-in clean-room PGM BIOS (zero external pgm.zip required), with
        // optional pgm.zip BIOS override when present and non-blank.
        let (bios_rom, custom_bios) = if !meta.has_own_bios
            && let Some(raw_bios) = rom_set.region("bios")
            && raw_bios.len() >= 0x2_0000
            && raw_bios.iter().any(|&b| b != 0xFF && b != 0x00)
        {
            (raw_bios.to_vec(), true)
        } else {
            let bios_cfg = PgmBiosConfig {
                region: map_bios_region(config.region),
                ..PgmBiosConfig::default()
            };
            (build_pgm_bios(&bios_cfg), false)
        };

        // Initialize protection ASIC or ARM7TDMI coprocessor.
        let prot = build_protection(meta, rom_set, arm_int, &arm_ext, config.region);

        let mut main_ram = vec![0u8; 0x2_0000];
        if let Some(ref sram) = default_sram {
            let n = sram.len().min(main_ram.len());
            main_ram[..n].copy_from_slice(&sram[..n]);
        }

        let mut hw = PgmHardware {
            meta,
            config: *config,
            bios_rom,
            main_rom,
            tile_rom,
            sprcol,
            sprmask,
            ics_rom,
            main_ram,
            z80_ram: vec![0u8; 0x1_0000],
            video: Igs023Video::new(),
            ics: PgmIcs2115::new(),
            rtc: V3021Rtc::new(),
            prot,
            sound_latch: [0; 3],
            z80_halted: true,
            z80_reset_pulse: false,
            z80_nmi_pending: false,
            m68k_irq4: false,
            m68k_irq6: false,
            current_vpos: 0,
            coin_counters: 0,
            input: FrameInput::default(),
            m68k_pc_hint: 0,
        };

        let mut m68k = M68kCpu::new();
        {
            let mut bus = PgmM68kBus(&mut hw);
            m68k.reset(&mut bus);
        }
        let mut z80 = crate::z80::power_on();
        z80.reset();

        Ok(Self {
            desc: rom_set.desc,
            hw,
            m68k,
            z80,
            z80_cycle_rem: 0,
            arm_cycle_rem: 0,
            ics_sample_rem: 0,
            audio_sample_rem: 0,
            ics_buf: Vec::with_capacity(1200),
            audio_mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            custom_bios,
        })
    }

    fn scaled_m68k_cycles_per_line(&self) -> u64 {
        let pct = u64::from(self.hw.config.cpu_speed_percent.clamp(25, 400));
        ((M68K_CYCLES_PER_LINE * pct) / 100).max(16)
    }

    fn step_scanline(&mut self, line: u16, render_audio: bool) {
        self.hw.current_vpos = line;

        // Scanline 0: VBlank end IRQ 4 (disabled on Puzzli 2 / Flash 3-in-1).
        if line == 0 && !self.hw.meta.irq4_disabled {
            self.hw.m68k_irq4 = true;
            self.m68k.invalidate_irq_cache();
        }

        // Scanline 224: VBlank start sprite DMA + IRQ 6.
        if line == PGM_HEIGHT as u16 {
            self.hw.video.latch_sprites_from_mainram(&self.hw.main_ram);
            self.hw.m68k_irq6 = true;
            self.m68k.invalidate_irq_cache();
        }

        let m68k_line = self.scaled_m68k_cycles_per_line();
        let m68k_slice = (m68k_line / SLICES_PER_LINE).max(1);
        let m68k_rem = m68k_line - m68k_slice * SLICES_PER_LINE;

        let arm_clock = match &self.hw.prot {
            ActiveProt::Arm(arm) => u64::from(arm.clock_hz()),
            _ => 0,
        };

        for slice in 0..SLICES_PER_LINE {
            let cyc = m68k_slice + if slice == SLICES_PER_LINE - 1 { m68k_rem } else { 0 };
            let target = self.m68k.cycles().wrapping_add(cyc);
            self.hw.m68k_pc_hint = self.m68k.pc;
            {
                let mut bus = PgmM68kBus(&mut self.hw);
                self.m68k.run(&mut bus, target);
            }
            self.hw.m68k_pc_hint = self.m68k.pc;

            if self.hw.z80_reset_pulse {
                self.hw.z80_reset_pulse = false;
                self.z80.reset();
            }

            if arm_clock > 0 {
                let numer = arm_clock + self.arm_cycle_rem;
                let denom = LINE_RATE_HZ * SLICES_PER_LINE;
                let arm_cyc = numer / denom;
                self.arm_cycle_rem = numer % denom;
                if let ActiveProt::Arm(ref mut arm) = self.hw.prot {
                    arm.run_cycles(arm_cyc as i32);
                }
            }
        }

        // Step ICS2115 at its active native rate (clock / ((active_osc + 1) * 32))
        // and Z80 sound CPU at 8.4672 MHz.
        let z80_num = Z80_CLOCK_HZ + self.z80_cycle_rem;
        let z80_cyc = z80_num / LINE_RATE_HZ;
        self.z80_cycle_rem = z80_num % LINE_RATE_HZ;

        let ics_rate = ICS2115_CLOCK_HZ / self.hw.ics.clocks_per_sample();
        let ics_num = ics_rate + self.ics_sample_rem;
        let ics_samples = (ics_num / LINE_RATE_HZ) as usize;
        self.ics_sample_rem = ics_num % LINE_RATE_HZ;

        if ics_samples == 0 {
            if !self.hw.z80_halted {
                let target = self.z80.cycles().wrapping_add(z80_cyc);
                let mut bus = PgmZ80Bus(&mut self.hw);
                self.z80.run(&mut bus, target);
            }
        } else {
            let z80_per_sample = z80_cyc / (ics_samples as u64);
            let z80_tail = z80_cyc - z80_per_sample * (ics_samples as u64);
            for i in 0..ics_samples {
                let (l, r) = self.hw.ics.step_sample_stereo(&self.hw.ics_rom);
                if render_audio {
                    self.ics_buf.push(l);
                    self.ics_buf.push(r);
                }
                if !self.hw.z80_halted {
                    let step_c = z80_per_sample + if i + 1 == ics_samples { z80_tail } else { 0 };
                    let target = self.z80.cycles().wrapping_add(step_c);
                    let mut bus = PgmZ80Bus(&mut self.hw);
                    self.z80.run(&mut bus, target);
                }
            }
        }
    }
}

impl ArcadeDriver for PgmBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let prot_desc = match self.hw.meta.prot {
            PgmProtKind::None => "Unprotected",
            PgmProtKind::Asic3Orlegend { .. } => "ASIC 3",
            PgmProtKind::Igs012Igs025Drgw2 { .. } => "IGS025+IGS012",
            PgmProtKind::Igs022Igs025Killbld | PgmProtKind::Igs022Igs025Drgw3 { .. } => {
                "IGS025+IGS022"
            }
            PgmProtKind::Igs028Igs025Olds => "IGS025+IGS028",
            PgmProtKind::ArmType1 { .. } => "IGS027A ARM7 Type 1",
            PgmProtKind::ArmType1Sim { .. } => "IGS027A Type 1 Sim",
            PgmProtKind::ArmType2 { .. } => "IGS027A ARM7 Type 2",
            PgmProtKind::ArmType3 { .. } => "IGS027A ARM7 Type 3",
        };
        format!("IGS PGM: MC68000 20 MHz + Z80 8.47 MHz + ICS2115 + IGS023 ({prot_desc})")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.input = *input;
        self.hw.rtc.tick_frame();
        self.ics_buf.clear();

        for line in 0..PGM_TOTAL_LINES {
            self.step_scanline(line, render_audio);
        }

        if render_video {
            self.hw.video.render_frame(&self.hw.tile_rom, &self.hw.sprcol, &self.hw.sprmask);
        }

        // Exact output stereo sample count at 44,100 Hz for 59.185606 Hz frames.
        // Numerator = 44100 * 640 * 264 = 7_451_136_000; Denominator = 10_000_000.
        let num = u64::from(DEFAULT_SAMPLE_RATE) * 640 * u64::from(PGM_TOTAL_LINES)
            + self.audio_sample_rem;
        let out_frames = (num / 10_000_000) as usize;
        self.audio_sample_rem = num % 10_000_000;

        self.audio_mixer.begin_frame(out_frames);
        if render_audio && !self.ics_buf.is_empty() {
            // Gain 256 (unity) over ICS2115's already headroom-scaled 32-voice stereo output.
            self.audio_mixer.mix_resampled_stereo(&self.ics_buf, route(0.10, ICS2115));
        }
        let _ = self.audio_mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.hw.video.reset();
        self.hw.ics.reset();
        self.hw.rtc.reset();
        self.hw.z80_ram.fill(0);
        self.hw.sound_latch = [0; 3];
        self.hw.z80_halted = true;
        self.hw.z80_reset_pulse = false;
        self.hw.z80_nmi_pending = false;
        self.hw.m68k_irq4 = false;
        self.hw.m68k_irq6 = false;
        self.hw.current_vpos = 0;

        match &mut self.hw.prot {
            ActiveProt::None => {}
            ActiveProt::Asic3(a) => a.reset(),
            ActiveProt::Drgw2 { igs025, igs012 } => {
                igs025.reset();
                igs012.reset();
            }
            ActiveProt::Killbld { igs025, igs022, shared_ram, prot_rom }
            | ActiveProt::Drgw3 { igs025, igs022, shared_ram, prot_rom } => {
                igs025.reset();
                igs022.reset_with_ram(shared_ram, prot_rom);
            }
            ActiveProt::Olds { igs025, igs028, shared_ram, .. } => {
                igs025.reset();
                igs028.reset_with_ram(shared_ram);
            }
            ActiveProt::Arm(arm) => arm.reset(),
            ActiveProt::Type1Sim { sim, .. } => sim.reset(),
        }

        {
            let mut bus = PgmM68kBus(&mut self.hw);
            self.m68k.reset(&mut bus);
        }
        self.z80.reset();
        self.z80_cycle_rem = 0;
        self.arm_cycle_rem = 0;
        self.ics_sample_rem = 0;
        self.audio_sample_rem = 0;
        self.audio_mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: PGM_WIDTH as u32,
            height: PGM_HEIGHT as u32,
            rgba: self.hw.video.rgba_frame(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio_mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        let region_changed = self.hw.config.region != config.region;
        self.hw.config = *config;
        if region_changed && !self.custom_bios && !self.hw.meta.has_own_bios {
            let bios_cfg = PgmBiosConfig {
                region: map_bios_region(config.region),
                ..PgmBiosConfig::default()
            };
            self.hw.bios_rom = build_pgm_bios(&bios_cfg);
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PGMB", 1, |io, _| {
            self.m68k.state(io);
            self.z80.state(io);
            self.hw.video.state(io);
            self.hw.ics.state(io);
            self.hw.rtc.state(io);
            self.audio_mixer.state(io);

            for b in &mut self.hw.main_ram {
                b.state(io);
            }
            for b in &mut self.hw.z80_ram {
                b.state(io);
            }
            for b in &mut self.hw.sound_latch {
                b.state(io);
            }
            self.hw.z80_halted.state(io);
            self.hw.z80_reset_pulse.state(io);
            self.hw.z80_nmi_pending.state(io);
            self.hw.m68k_irq4.state(io);
            self.hw.m68k_irq6.state(io);
            self.hw.current_vpos.state(io);
            self.hw.coin_counters.state(io);
            self.z80_cycle_rem.state(io);
            self.arm_cycle_rem.state(io);
            self.ics_sample_rem.state(io);
            self.audio_sample_rem.state(io);

            match &mut self.hw.prot {
                ActiveProt::None => {}
                ActiveProt::Asic3(a) => a.state(io),
                ActiveProt::Drgw2 { igs025, igs012 } => {
                    igs025.state(io);
                    igs012.state(io);
                }
                ActiveProt::Killbld { igs025, igs022, shared_ram, .. }
                | ActiveProt::Drgw3 { igs025, igs022, shared_ram, .. } => {
                    igs025.state(io);
                    igs022.state(io);
                    for w in shared_ram.iter_mut() {
                        w.state(io);
                    }
                }
                ActiveProt::Olds { igs025, igs028, shared_ram, .. } => {
                    igs025.state(io);
                    igs028.state(io);
                    for w in shared_ram.iter_mut() {
                        w.state(io);
                    }
                }
                ActiveProt::Arm(arm) => arm.state(io),
                ActiveProt::Type1Sim { sim, .. } => sim.state(io),
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.hw.main_ram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if data.is_empty() {
            return;
        }
        let n = data.len().min(self.hw.main_ram.len());
        self.hw.main_ram[..n].copy_from_slice(&data[..n]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.main_ram)
    }

    fn set_firmware_override(&mut self, mut bytes: Vec<u8>) {
        if bytes.is_empty() {
            return;
        }
        // Auto-detect little-endian word-swapped PGM BIOS dumps (`0x0081_xxxx` SSP).
        if bytes.len() >= 4 && bytes[0] == 0x81 && bytes[1] == 0x00 {
            cab_rom::swap_bytes_16(&mut bytes);
        }
        if bytes.len() < 0x20000 {
            bytes.resize(0x20000, 0xFF);
        }
        self.hw.bios_rom = bytes;
        self.custom_bios = true;
    }
}

/// Factory entry point for the IGS PGM board family.
///
/// # Errors
/// Returns an error if required ROM regions cannot be initialized.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let board = PgmBoard::new(rom_set, config)?;
    Ok(Box::new(board))
}

/// Combines digital pad and Left Stick axes (`+Y = up`) into an effective [`ArcadePad`].
#[inline]
fn effective_pad(input: &FrameInput, player: usize) -> ArcadePad {
    let mut bits = input.pads[player].0;
    let lx = input.axes[player][0];
    let ly = input.axes[player][1];
    if lx < -STICK_DEADZONE {
        bits |= ArcadePad::LEFT;
    } else if lx > STICK_DEADZONE {
        bits |= ArcadePad::RIGHT;
    }
    if ly > STICK_DEADZONE {
        bits |= ArcadePad::UP;
    } else if ly < -STICK_DEADZONE {
        bits |= ArcadePad::DOWN;
    }
    ArcadePad(bits)
}

#[inline]
fn read_be16(rom: &[u8], off: usize) -> u16 {
    if off + 1 < rom.len() { u16::from_be_bytes([rom[off], rom[off + 1]]) } else { 0xFFFF }
}

fn bytes_to_le_u16_pow2(raw: &[u8]) -> Vec<u16> {
    let words = raw.len() / 2;
    let target = words.max(2).next_power_of_two();
    let mut out = vec![0u16; target];
    for (i, pair) in raw.as_chunks::<2>().0.iter().enumerate() {
        out[i] = u16::from_le_bytes([pair[0], pair[1]]);
    }
    out
}

fn map_bios_region(region: Region) -> PgmRegion {
    match region {
        Region::Auto | Region::World => PgmRegion::World,
        Region::Usa => PgmRegion::Usa,
        Region::Japan => PgmRegion::Japan,
        Region::Europe => PgmRegion::Europe,
    }
}

fn map_crypt_enum(kind: PgmCryptKind) -> PgmCrypt {
    match kind {
        PgmCryptKind::None => PgmCrypt::None,
        PgmCryptKind::Drgw2 => PgmCrypt::Drgw2,
        PgmCryptKind::Drgw3 => PgmCrypt::Drgw3,
        PgmCryptKind::Killbld => PgmCrypt::Killbld,
        PgmCryptKind::Photoy2k => PgmCrypt::Photoy2k,
        PgmCryptKind::Kovsh => PgmCrypt::Kovsh,
        PgmCryptKind::Kovshp => PgmCrypt::Kovshp,
        PgmCryptKind::Kovqhsgs => PgmCrypt::Kovqhsgs,
        PgmCryptKind::Kovlsqh2 => PgmCrypt::Kovlsqh2,
        PgmCryptKind::Kov => PgmCrypt::Kov,
        PgmCryptKind::Oldsplus => PgmCrypt::Oldsplus,
        PgmCryptKind::Pstar => PgmCrypt::Pstar,
        PgmCryptKind::Puzzli2 => PgmCrypt::Puzzli2,
        PgmCryptKind::Py2k2 => PgmCrypt::Py2k2,
        PgmCryptKind::Pgm3in1 => PgmCrypt::Pgm3in1,
        PgmCryptKind::Ket => PgmCrypt::Ket,
        PgmCryptKind::Espgal => PgmCrypt::Espgal,
        PgmCryptKind::Kov2 => PgmCrypt::Kov2,
        PgmCryptKind::Kov2p => PgmCrypt::Kov2p,
        PgmCryptKind::Martmast => PgmCrypt::Martmast,
        PgmCryptKind::Ddp2 => PgmCrypt::Ddp2,
        PgmCryptKind::Dwpc => PgmCrypt::Dwpc,
        PgmCryptKind::Dmnfrnt => PgmCrypt::Dmnfrnt,
        PgmCryptKind::Theglad | PgmCryptKind::Theglada => PgmCrypt::Theglad,
        PgmCryptKind::Svg => PgmCrypt::Svg,
        PgmCryptKind::Svgpcb => PgmCrypt::Svgpcb,
        PgmCryptKind::Killbldp => PgmCrypt::Killbldp,
        PgmCryptKind::Happy6 => PgmCrypt::Happy6,
    }
}

fn type3_region_offset(shortname: &str) -> Option<usize> {
    match shortname {
        "theglad" | "theglad100" | "theglad101" | "theglad104" => Some(0x3316),
        "happy6" | "happy6101" | "happy6100hk" => Some(0x3586),
        "svgpcb" | "svgtw" | "svghk" => Some(0x3A8E),
        "svg" => Some(0x3C3E),
        _ => None,
    }
}

fn build_protection(
    meta: &'static PgmMeta,
    rom_set: &LoadedRomSet,
    arm_int: Vec<u8>,
    arm_ext: &[u8],
    config_region: Region,
) -> ActiveProt {
    match meta.prot {
        PgmProtKind::None => ActiveProt::None,
        PgmProtKind::Asic3Orlegend { input_variant } => {
            let reg = match input_variant {
                1 => 4, // Taiwan
                2 => 2, // Korea
                _ => match config_region {
                    Region::Auto | Region::World | Region::Usa | Region::Europe => 0,
                    Region::Japan => 0,
                },
            };
            ActiveProt::Asic3(Asic3Orlegend::new(reg))
        }
        PgmProtKind::Igs012Igs025Drgw2 { variant } => {
            let mut igs025 = Igs025::new(Igs025SourceTable::Drgw2);
            // Match MAME drgw2 region IDs per set variant.
            let reg = match variant {
                2 => 1,     // Japan
                3 | 4 => 5, // China
                5 => 4,     // Hong Kong
                _ => 6,     // Export / World
            };
            igs025.configure_drgw2(reg);
            ActiveProt::Drgw2 { igs025, igs012: Igs012::new() }
        }
        PgmProtKind::Igs022Igs025Killbld => {
            let mut igs025 = Igs025::new(Igs025SourceTable::Killbld);
            let dip = match config_region {
                Region::Japan => 0x19,
                _ => 0x21, // World, MAME killbld port default
            };
            igs025.configure_killbld(dip);
            let mut igs022 = Igs022::new();
            let mut shared_ram = vec![0u16; 0x2000];
            let prot_rom = rom_set.region("igs022").map(<[u8]>::to_vec).unwrap_or_default();
            igs022.reset_with_ram(&mut shared_ram, &prot_rom);
            ActiveProt::Killbld { igs025, igs022, shared_ram, prot_rom }
        }
        PgmProtKind::Igs022Igs025Drgw3 { japan_only } => {
            let mut igs025 = Igs025::new(Igs025SourceTable::Drgw3);
            let reg = if japan_only || config_region == Region::Japan { 1 } else { 6 };
            igs025.configure_drgw3(reg);
            let mut igs022 = Igs022::new();
            let mut shared_ram = vec![0u16; 0x2000];
            let prot_rom = rom_set.region("igs022").map(<[u8]>::to_vec).unwrap_or_default();
            igs022.reset_with_ram(&mut shared_ram, &prot_rom);
            ActiveProt::Drgw3 { igs025, igs022, shared_ram, prot_rom }
        }
        PgmProtKind::Igs028Igs025Olds => {
            let mut igs025 = Igs025::new(Igs025SourceTable::Olds);
            let reg = match config_region {
                Region::Japan => 3,
                _ => 6, // World
            };
            igs025.configure_olds(reg);
            let mut igs028 = Igs028::new();
            let mut shared_ram = vec![0u16; 0x2000];
            let prot_rom = rom_set.region("igs028").map(<[u8]>::to_vec).unwrap_or_default();
            igs028.reset_with_ram(&mut shared_ram);
            ActiveProt::Olds { igs025, igs028, shared_ram, prot_rom }
        }
        PgmProtKind::ArmType1 { sub } => {
            let reg_hack = match sub {
                Type1ArmSub::Photoy2k
                | Type1ArmSub::Kovsh
                | Type1ArmSub::Kovshp
                | Type1ArmSub::Kovshxas
                | Type1ArmSub::Kovlsqh2
                | Type1ArmSub::Kovqhsgs => meta.region_default,
            };
            ActiveProt::Arm(Box::new(PgmArm::new(
                PgmArmKind::Type1(sub),
                M68K_CLOCK_HZ as u32,
                arm_int,
                arm_ext,
                reg_hack,
            )))
        }
        PgmProtKind::ArmType1Sim { sub, cave_mem } => {
            // default_region: the "Region" port default of each game's MAME input ports.
            let (kind, latch_base, has_protram, default_region) = match sub {
                Type1SimSub::Kov => (Type1SimKind::Kov, 0x50_0000, true, 5),
                Type1SimSub::KovBoot => (Type1SimKind::Kov, 0x50_0000, true, 0),
                Type1SimSub::Oldsplus => (Type1SimKind::Oldsplus, 0x50_0000, true, 1),
                Type1SimSub::Pstar => (Type1SimKind::Pstar, 0x50_0000, true, 5),
                Type1SimSub::Puzzli2 => {
                    let k = if meta.shortname == "puzzli2s" {
                        Type1SimKind::Puzzli2Super
                    } else {
                        Type1SimKind::Puzzli2
                    };
                    (k, 0x50_0000, true, 5)
                }
                Type1SimSub::Py2k2 => (Type1SimKind::Py2k2, 0x50_0000, true, 3),
                Type1SimSub::Pgm3in1 => (Type1SimKind::Pgm3in1, 0x50_0000, true, 3),
                Type1SimSub::Ddp3 => (Type1SimKind::Ddp3, 0x50_0000, false, 5),
                Type1SimSub::Ket | Type1SimSub::Espgal => (Type1SimKind::Ddp3, 0x40_0000, false, 5),
            };
            let _ = cave_mem;
            let region = if meta.region_default != 0xFF {
                meta.region_default
            } else if config_region == Region::Japan {
                2
            } else {
                default_region
            };
            ActiveProt::Type1Sim {
                sim: Box::new(Type1Sim::new(kind)),
                latch_base,
                has_protram,
                region,
            }
        }
        PgmProtKind::ArmType2 { sub, arm_clock_hz } => ActiveProt::Arm(Box::new(PgmArm::new(
            PgmArmKind::Type2(sub),
            arm_clock_hz,
            arm_int,
            arm_ext,
            meta.region_default,
        ))),
        PgmProtKind::ArmType3 { sub, arm_clock_hz } => ActiveProt::Arm(Box::new(PgmArm::new(
            PgmArmKind::Type3(sub),
            arm_clock_hz,
            arm_int,
            arm_ext,
            meta.region_default,
        ))),
    }
}
