//! Toaplan 1 (`toaplan1`, `rallybik`, `fireshrk`) and Pipi & Bibis (`pipibibs`)
//! arcade board drivers.
//!
//! Hardware memory maps, interrupts, inputs, and sound subsystems follow audited
//! MAME `mame0289` BSD-3-Clause sources (`toaplan1.cpp`, `rallybik.cpp`,
//! `fireshrk.cpp`, `pipibibi.cpp`, `toaplan_bcu.cpp`, `toaplan_fcu.cpp`,
//! `toaplan_scu.cpp`, `toaplan_dsp.cpp`, `toaplan_video_controller.cpp`,
//! `gp9001.cpp`, and `toaplipt.h`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::shmup16::toaplan::state_u16_slice;
use crate::shmup16::toaplan::toaplan1::tms32010::{Tms32010, Tms32010Bus};
use crate::shmup16::toaplan::toaplan1::video::{
    Gp9001Single, SCREEN_HEIGHT, SCREEN_WIDTH, ToaplanBcu, ToaplanFcu, ToaplanScu, ToaplanVctrl,
    decode_toaplan_8x8_tiles, decode_toaplan_scu_16x16, xbgr555_to_rgba,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, Region, VideoFrame};

/// Driver ID for `toaplan1.cpp` boards (`truxton`, `hellfire`, `zerowing`, `demonwld`, `outzone`, `vimana`).
pub const DRIVER_ID_TOAPLAN1: &str = "toaplan1";
/// Driver ID for `rallybik.cpp` (`rallybik`).
pub const DRIVER_ID_RALLYBIK: &str = "rallybik";
/// Driver ID for `fireshrk.cpp` (`fireshrk`, `samesame`).
pub const DRIVER_ID_FIRESHRK: &str = "fireshrk";
/// Driver ID for `pipibibi.cpp` (`pipibibs`).
pub const DRIVER_ID_PIPIBIBS: &str = "pipibibs";

const M68K_CLOCK_HZ: u64 = 10_000_000;
const PIXEL_CLOCK_HZ: u64 = 7_000_000;
const Z80_CLOCK_28_HZ: u64 = 3_500_000;
const Z80_CLOCK_27_HZ: u64 = 3_375_000;
const HD647180_PHI_HZ: u64 = 5_000_000;
const DSP_INST_HZ: u64 = 3_500_000; // 14 MHz / 4 clocks per instruction cycle
const SLICES_PER_FRAME: usize = 16;

/// Hardware memory-map and peripheral variant across Toaplan 1 boards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Toaplan1Variant {
    Truxton,
    Hellfire,
    Zerowing,
    Demonwld,
    Outzone,
    OutzoneCv,
    Vimana,
    Rallybik,
    Fireshrk,
}

impl Toaplan1Variant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "truxton" => Self::Truxton,
            "hellfire" | "hellfire1" | "hellfire2a" | "hellfire1a" => Self::Hellfire,
            "zerowing" | "zerowing1" | "zerowingw" => Self::Zerowing,
            "demonwld" | "demonwld1" | "demonwld2" | "demonwld3" | "demonwld4" | "demonwld5" => {
                Self::Demonwld
            }
            "outzonecv" => Self::OutzoneCv,
            "outzone" | "outzoneh" | "outzonea" | "outzoneb" | "outzonec" => Self::Outzone,
            "vimana" | "vimanan" | "vimanaj" => Self::Vimana,
            "rallybik" => Self::Rallybik,
            "fireshrk" | "fireshrka" | "fireshrkd" | "fireshrkdh" | "samesame" | "samesame2"
            | "samesamecn" | "samesamenh" => Self::Fireshrk,
            _ => Self::Truxton,
        }
    }

    const fn is_hd647180(self) -> bool {
        matches!(self, Self::Vimana | Self::Fireshrk)
    }

    const fn vis_y(self) -> i32 {
        match self {
            Self::Hellfire | Self::Zerowing | Self::Demonwld => 16,
            _ => 0,
        }
    }

    const fn total_scanlines(self) -> u32 {
        match self {
            Self::Rallybik | Self::Demonwld | Self::Outzone | Self::OutzoneCv => 282,
            _ => 270,
        }
    }

    /// The lines VBLANK ends and starts at (MAME `toaplan1.cpp` `VBEND`, `VBSTART`).
    const fn vblank_lines(self) -> (u32, u32) {
        match self {
            Self::Hellfire | Self::Zerowing | Self::Demonwld => (16, 256),
            _ => (0, 240),
        }
    }

    const fn work_ram_size(self) -> usize {
        match self {
            Self::Hellfire | Self::Zerowing | Self::OutzoneCv | Self::Vimana => 0x8000,
            _ => 0x4000,
        }
    }

    const fn uses_reset_opcode(self) -> bool {
        matches!(
            self,
            Self::Zerowing | Self::Outzone | Self::OutzoneCv | Self::Vimana | Self::Fireshrk
        )
    }
}

/// Converts a player's `FrameInput` pad + left analog stick into a Toaplan active-high byte.
#[inline]
fn encode_player_input(input: &FrameInput, player: usize, has_btn3: bool) -> u8 {
    let pad = input.pads[player];
    let ax = input.axes[player][0];
    let ay = input.axes[player][1];
    let mut out = 0u8;
    if pad.has(ArcadePad::UP) || ay > 12_000 {
        out |= 0x01;
    }
    if pad.has(ArcadePad::DOWN) || ay < -12_000 {
        out |= 0x02;
    }
    if pad.has(ArcadePad::LEFT) || ax < -12_000 {
        out |= 0x04;
    }
    if pad.has(ArcadePad::RIGHT) || ax > 12_000 {
        out |= 0x08;
    }
    if pad.has(ArcadePad::BTN1) {
        out |= 0x10;
    }
    if pad.has(ArcadePad::BTN2) {
        out |= 0x20;
    }
    if has_btn3 && pad.has(ArcadePad::BTN3) {
        out |= 0x40;
    }
    out
}

/// Converts `FrameInput` coin/start/service switches into Toaplan's active-high `SYSTEM` byte.
#[inline]
fn encode_system_input(input: &FrameInput) -> u8 {
    let mut out = 0u8;
    if input.pads[0].has(ArcadePad::SERVICE) {
        out |= 0x01;
    }
    if input.service_active || input.pads[0].has(ArcadePad::TEST) {
        out |= 0x04;
    }
    if input.pads[0].has(ArcadePad::COIN) {
        out |= 0x08;
    }
    if input.pads[1].has(ArcadePad::COIN) {
        out |= 0x10;
    }
    if input.pads[0].has(ArcadePad::START) {
        out |= 0x20;
    }
    if input.pads[1].has(ArcadePad::START) {
        out |= 0x40;
    }
    out
}

/// Computes default `(dswa, dswb, tjump)` bytes for a Toaplan 1 ROM set and configuration.
fn compute_dips(shortname: &str, config: &DriverConfig, service_active: bool) -> (u8, u8, u8) {
    let mut dswa = match shortname {
        "truxton" | "hellfire1" | "hellfire1a" | "zerowing1" | "rallybik" | "samesame"
        | "samesamenh" => 0x01,
        _ => 0x00,
    };
    if service_active {
        dswa |= 0x04;
    }
    if config.dip_a != 0 {
        dswa = config.dip_a;
    }

    let mut dswb = match shortname {
        "rallybik" => 0x20,
        _ => 0x00,
    };
    dswb = (dswb & !0x03)
        | match config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x01,
            Difficulty::Default | Difficulty::Normal => 0x00,
            Difficulty::Hard => 0x02,
            Difficulty::Hardest => 0x03,
        };
    if config.dip_b != 0 {
        dswb = config.dip_b;
    }

    let default_tjump = match shortname {
        "zerowing" | "zerowingw" | "vimanaj" | "fireshrkd" | "fireshrkdh" | "samesame"
        | "samesame2" | "samesamecn" | "samesamenh" => 0x00,
        "demonwld" | "demonwld1" => 0x01,
        "zerowing1" | "fireshrka" => 0x03,
        "outzonec" => 0x06,
        "pipibibs" | "pipibibsa" => 0x06,
        "pipibibsp" => 0x02,
        _ => 0x02,
    };
    let tjump = match config.region {
        Region::Auto => default_tjump,
        Region::Japan => 0x00,
        Region::Usa => 0x01,
        Region::Europe | Region::World => default_tjump,
    };
    (dswa, dswb, tjump)
}

/// Shared mutable board state accessed by M68000, Z80/HD647180, and TMS320C10 buses.
struct Toaplan1State {
    variant: Toaplan1Variant,
    shortname: &'static str,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    work_ram: Vec<u8>,
    shared_ram: Vec<u8>,
    hd_internal_ram: [u8; 512],
    bcu: ToaplanBcu,
    fcu: Option<ToaplanFcu>,
    scu: Option<ToaplanScu>,
    vctrl: ToaplanVctrl,
    opl: Opl,
    /// 68000 interrupt levels held until acknowledged (`HOLD_LINE`).
    irqs: crate::m68k::Irqs,
    in_vblank: bool,
    // Sound reset requested by 68000 port or RESET opcode
    sound_reset_pending: bool,
    // Fire Shark 8-bit sound latch with separate acknowledge
    sound_latch: u8,
    sound_latch_pending: bool,
    // Demon's World TMS320C10 DSP bridge
    dsp: Option<Tms32010>,
    dsp_on: bool,
    dsp_bio: bool,
    dsp_execute: bool,
    dsp_main_seg: u32,
    dsp_addr_w: u32,
    main_halted_by_dsp: bool,
    // Live input ports
    p1: u8,
    p2: u8,
    sys: u8,
    dswa: u8,
    dswb: u8,
    tjump: u8,
    coin_reg: u8,
    // HD647180 port DDR/ODR registers
    hd_ddr: [u8; 6],
    hd_odr: [u8; 6],
    hd_rmcr: u8,
    // Native OPL samples collected during the frame
    opl_samples: Vec<i16>,
    opl_cycle_accum: u64,
    audio_clock_hz: u64,
    render_audio: bool,
}

impl Toaplan1State {
    #[inline]
    fn rom_read_byte(&self, addr: u32) -> u8 {
        let idx = addr as usize;
        if idx < self.main_rom.len() { self.main_rom[idx] } else { 0 }
    }

    #[inline]
    fn rom_read_word(&self, addr: u32) -> u16 {
        let idx = (addr & !1) as usize;
        if idx + 1 < self.main_rom.len() {
            u16::from_be_bytes([self.main_rom[idx], self.main_rom[idx + 1]])
        } else {
            0
        }
    }

    #[inline]
    fn ram_read_word(&self, offset: u32) -> u16 {
        let mask = self.work_ram.len() - 1;
        let idx = (offset as usize) & mask & !1;
        u16::from_be_bytes([self.work_ram[idx], self.work_ram[idx + 1]])
    }

    #[inline]
    fn ram_write_word(&mut self, offset: u32, val: u16, byte_mask: u16) {
        let mask = self.work_ram.len() - 1;
        let idx = (offset as usize) & mask & !1;
        if (byte_mask & 0xFF00) != 0 {
            self.work_ram[idx] = (val >> 8) as u8;
        }
        if (byte_mask & 0x00FF) != 0 {
            self.work_ram[idx + 1] = val as u8;
        }
    }

    fn step_opl_for_audio_cycles(&mut self, audio_cycles: u64) {
        // OPL2 runs at 3.5 MHz -> 1 sample every 72 OPL clocks.
        // Convert audio CPU cycles into OPL clocks: opl_clocks = audio_cycles * 3_500_000 / audio_clock_hz.
        let opl_clocks_num = audio_cycles * Z80_CLOCK_28_HZ;
        let denom = self.audio_clock_hz * 72;
        self.opl_cycle_accum += opl_clocks_num;
        let samples = self.opl_cycle_accum / denom;
        self.opl_cycle_accum %= denom;
        if self.render_audio {
            for _ in 0..samples {
                let s = self.opl.step_sample();
                self.opl_samples.push(s);
            }
        } else if samples > 0 {
            self.opl.step_timers_only(samples as u32);
        }
    }

    fn m68k_read_word_inner(&self, addr: u32) -> u16 {
        let a = addr & 0xFF_FFFE;
        match self.variant {
            Toaplan1Variant::Truxton => match a {
                0x00_0000..=0x03_FFFE => self.rom_read_word(a),
                0x08_0000..=0x08_3FFE => self.ram_read_word(a - 0x08_0000),
                0x0C_0000..=0x0C_0006 => {
                    self.fcu.as_ref().map_or(0, |f| f.read_word(a - 0x0C_0000, self.in_vblank))
                }
                0x10_0000..=0x10_001E => self.bcu.read_word(a - 0x10_0000),
                0x14_0000..=0x14_7FFE => self.vctrl.read_word(a - 0x14_0000, self.in_vblank),
                0x18_0000..=0x18_0FFE => {
                    u16::from(self.shared_ram[((a - 0x18_0000) >> 1) as usize & 0x7FF])
                }
                _ => 0,
            },
            Toaplan1Variant::Hellfire => match a {
                0x00_0000..=0x03_FFFE => self.rom_read_word(a),
                0x04_0000..=0x04_7FFE => self.ram_read_word(a - 0x04_0000),
                0x08_0000..=0x08_7FFE => self.vctrl.read_word(a - 0x08_0000, self.in_vblank),
                0x0C_0000..=0x0C_0FFE => {
                    u16::from(self.shared_ram[((a - 0x0C_0000) >> 1) as usize & 0x7FF])
                }
                0x10_0000..=0x10_001E => self.bcu.read_word(a - 0x10_0000),
                0x14_0000..=0x14_0006 => {
                    self.fcu.as_ref().map_or(0, |f| f.read_word(a - 0x14_0000, self.in_vblank))
                }
                _ => 0,
            },
            Toaplan1Variant::Zerowing => match a {
                0x00_0000..=0x00_FFFE => self.rom_read_word(a),
                0x04_0000..=0x07_FFFE => self.rom_read_word(a),
                0x08_0000..=0x08_7FFE => self.ram_read_word(a - 0x08_0000),
                0x40_0000..=0x40_7FFE => self.vctrl.read_word(a - 0x40_0000, self.in_vblank),
                0x44_0000..=0x44_0FFE => {
                    u16::from(self.shared_ram[((a - 0x44_0000) >> 1) as usize & 0x7FF])
                }
                0x48_0000..=0x48_001E => self.bcu.read_word(a - 0x48_0000),
                0x4C_0000..=0x4C_0006 => {
                    self.fcu.as_ref().map_or(0, |f| f.read_word(a - 0x4C_0000, self.in_vblank))
                }
                _ => 0,
            },
            Toaplan1Variant::Demonwld => match a {
                0x00_0000..=0x03_FFFE => self.rom_read_word(a),
                0x40_0000..=0x40_7FFE => self.vctrl.read_word(a - 0x40_0000, self.in_vblank),
                0x60_0000..=0x60_0FFE => {
                    u16::from(self.shared_ram[((a - 0x60_0000) >> 1) as usize & 0x7FF])
                }
                0x80_0000..=0x80_001E => self.bcu.read_word(a - 0x80_0000),
                0xA0_0000..=0xA0_0006 => {
                    self.fcu.as_ref().map_or(0, |f| f.read_word(a - 0xA0_0000, self.in_vblank))
                }
                0xC0_0000..=0xC0_3FFE => self.ram_read_word(a - 0xC0_0000),
                _ => 0,
            },
            Toaplan1Variant::Outzone => match a {
                0x00_0000..=0x03_FFFE => self.rom_read_word(a),
                0x10_0000..=0x10_0006 => {
                    self.fcu.as_ref().map_or(0, |f| f.read_word(a - 0x10_0000, self.in_vblank))
                }
                0x14_0000..=0x14_0FFE => {
                    u16::from(self.shared_ram[((a - 0x14_0000) >> 1) as usize & 0x7FF])
                }
                0x20_0000..=0x20_001E => self.bcu.read_word(a - 0x20_0000),
                0x24_0000..=0x24_3FFE => self.ram_read_word(a - 0x24_0000),
                0x30_0000..=0x30_7FFE => self.vctrl.read_word(a - 0x30_0000, self.in_vblank),
                _ => 0,
            },
            Toaplan1Variant::OutzoneCv => match a {
                0x00_0000..=0x03_FFFE => self.rom_read_word(a),
                0x08_0000..=0x08_7FFE => self.ram_read_word(a - 0x08_0000),
                0x40_0000..=0x40_7FFE => self.vctrl.read_word(a - 0x40_0000, self.in_vblank),
                0x44_0000..=0x44_0FFE => {
                    u16::from(self.shared_ram[((a - 0x44_0000) >> 1) as usize & 0x7FF])
                }
                0x48_0000..=0x48_001E => self.bcu.read_word(a - 0x48_0000),
                0x4C_0000..=0x4C_0006 => {
                    self.fcu.as_ref().map_or(0, |f| f.read_word(a - 0x4C_0000, self.in_vblank))
                }
                _ => 0,
            },
            Toaplan1Variant::Vimana => match a {
                0x00_0000..=0x03_FFFE => self.rom_read_word(a),
                0x0C_0000..=0x0C_0006 => {
                    self.fcu.as_ref().map_or(0, |f| f.read_word(a - 0x0C_0000, self.in_vblank))
                }
                0x40_0000..=0x40_7FFE => self.vctrl.read_word(a - 0x40_0000, self.in_vblank),
                0x44_0000..=0x44_07FE => {
                    u16::from(self.shared_ram[((a - 0x44_0000) >> 1) as usize & 0x7FF])
                }
                0x48_0000..=0x48_7FFE => self.ram_read_word(a - 0x48_0000),
                0x4C_0000..=0x4C_001E => self.bcu.read_word(a - 0x4C_0000),
                _ => 0,
            },
            Toaplan1Variant::Rallybik => match a {
                0x00_0000..=0x00_FFFE => self.rom_read_word(a),
                0x04_0000..=0x07_FFFE => self.rom_read_word(a),
                0x08_0000..=0x08_3FFE => self.ram_read_word(a - 0x08_0000),
                0x0C_0000..=0x0C_0FFE => {
                    let idx = ((a - 0x0C_0000) >> 1) as usize & 0x7FF;
                    self.scu.as_ref().map_or(0, |s| s.spriteram[idx])
                }
                0x10_0000..=0x10_001E => self.bcu.read_word(a - 0x10_0000),
                0x14_0000..=0x14_7FFE => self.vctrl.read_word(a - 0x14_0000, self.in_vblank),
                0x18_0000..=0x18_0FFE => {
                    u16::from(self.shared_ram[((a - 0x18_0000) >> 1) as usize & 0x7FF])
                }
                _ => 0,
            },
            Toaplan1Variant::Fireshrk => match a {
                0x00_0000..=0x00_FFFE => self.rom_read_word(a),
                0x04_0000..=0x07_FFFE => self.rom_read_word(a),
                0x0C_0000..=0x0C_3FFE => self.ram_read_word(a - 0x0C_0000),
                0x10_0000..=0x10_7FFE => self.vctrl.read_word(a - 0x10_0000, self.in_vblank),
                0x14_0000 => u16::from(self.p1),
                0x14_0002 => u16::from(self.p2),
                0x14_0004 => u16::from(self.dswa),
                0x14_0006 => u16::from(self.dswb),
                0x14_0008 => u16::from(self.sys),
                0x14_000A => {
                    let ready = if self.sound_latch_pending { 0x00 } else { 0x80 };
                    u16::from(ready | (self.tjump & 0x0F))
                }
                0x14_000E => 0,
                0x18_0000..=0x18_001E => self.bcu.read_word(a - 0x18_0000),
                0x1C_0000..=0x1C_0006 => {
                    self.fcu.as_ref().map_or(0, |f| f.read_word(a - 0x1C_0000, self.in_vblank))
                }
                _ => 0,
            },
        }
    }

    fn write_tile_offset_or_fcu_flip(&mut self, offset: u32, val: u16, mask: u16) {
        match offset & 6 {
            0 | 2 => self.bcu.write_tile_offsets(offset, val, mask),
            6 if (mask & 0xFF00) != 0 => {
                if let Some(fcu) = &mut self.fcu {
                    fcu.write_flipscreen((val >> 8) as u8);
                }
            }
            _ => {}
        }
    }

    fn m68k_write_word_inner(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0xFF_FFFE;
        match self.variant {
            Toaplan1Variant::Truxton => match a {
                0x08_0000..=0x08_3FFE => self.ram_write_word(a - 0x08_0000, val, mask),
                0x0C_0000..=0x0C_0006 => {
                    if let Some(fcu) = &mut self.fcu {
                        fcu.write_word(a - 0x0C_0000, val, mask);
                    }
                }
                0x10_0000..=0x10_001E => self.bcu.write_word(a - 0x10_0000, val, mask),
                0x14_0000..=0x14_7FFE => self.vctrl.write_word(a - 0x14_0000, val, mask),
                0x18_0000..=0x18_0FFE => {
                    if (mask & 0x00FF) != 0 {
                        self.shared_ram[((a - 0x18_0000) >> 1) as usize & 0x7FF] =
                            (val & 0xFF) as u8;
                    }
                }
                0x1C_0000..=0x1C_0006 => {
                    self.write_tile_offset_or_fcu_flip(a - 0x1C_0000, val, mask)
                }
                0x1D_0000 if (mask & 0x00FF) != 0 && (val & 0xFF) == 0 => {
                    self.sound_reset_pending = true;
                }
                _ => {}
            },
            Toaplan1Variant::Hellfire => match a {
                0x04_0000..=0x04_7FFE => self.ram_write_word(a - 0x04_0000, val, mask),
                0x08_0000..=0x08_7FFE => self.vctrl.write_word(a - 0x08_0000, val, mask),
                0x0C_0000..=0x0C_0FFE => {
                    if (mask & 0x00FF) != 0 {
                        self.shared_ram[((a - 0x0C_0000) >> 1) as usize & 0x7FF] =
                            (val & 0xFF) as u8;
                    }
                }
                0x10_0000..=0x10_001E => self.bcu.write_word(a - 0x10_0000, val, mask),
                0x14_0000..=0x14_0006 => {
                    if let Some(fcu) = &mut self.fcu {
                        fcu.write_word(a - 0x14_0000, val, mask);
                    }
                }
                0x18_0000..=0x18_0006 => {
                    self.write_tile_offset_or_fcu_flip(a - 0x18_0000, val, mask)
                }
                0x18_0008 if (mask & 0x00FF) != 0 && (val & 0xFF) == 0 => {
                    self.sound_reset_pending = true;
                }
                _ => {}
            },
            Toaplan1Variant::Zerowing | Toaplan1Variant::OutzoneCv => match a {
                0x08_0000..=0x08_7FFE => self.ram_write_word(a - 0x08_0000, val, mask),
                0x0C_0000..=0x0C_0006 => {
                    self.write_tile_offset_or_fcu_flip(a - 0x0C_0000, val, mask)
                }
                0x40_0000..=0x40_7FFE => self.vctrl.write_word(a - 0x40_0000, val, mask),
                0x44_0000..=0x44_0FFE => {
                    if (mask & 0x00FF) != 0 {
                        self.shared_ram[((a - 0x44_0000) >> 1) as usize & 0x7FF] =
                            (val & 0xFF) as u8;
                    }
                }
                0x48_0000..=0x48_001E => self.bcu.write_word(a - 0x48_0000, val, mask),
                0x4C_0000..=0x4C_0006 => {
                    if let Some(fcu) = &mut self.fcu {
                        fcu.write_word(a - 0x4C_0000, val, mask);
                    }
                }
                _ => {}
            },
            Toaplan1Variant::Demonwld => match a {
                0x40_0000..=0x40_7FFE => self.vctrl.write_word(a - 0x40_0000, val, mask),
                0x60_0000..=0x60_0FFE => {
                    if (mask & 0x00FF) != 0 {
                        self.shared_ram[((a - 0x60_0000) >> 1) as usize & 0x7FF] =
                            (val & 0xFF) as u8;
                    }
                }
                0x80_0000..=0x80_001E => self.bcu.write_word(a - 0x80_0000, val, mask),
                0xA0_0000..=0xA0_0006 => {
                    if let Some(fcu) = &mut self.fcu {
                        fcu.write_word(a - 0xA0_0000, val, mask);
                    }
                }
                0xC0_0000..=0xC0_3FFE => self.ram_write_word(a - 0xC0_0000, val, mask),
                0xE0_0000..=0xE0_0006 => {
                    self.write_tile_offset_or_fcu_flip(a - 0xE0_0000, val, mask)
                }
                0xE0_0008 => {
                    if (mask & 0x00FF) != 0 && (val & 0xFF) == 0 {
                        self.sound_reset_pending = true;
                    }
                }
                0xE0_000A if (mask & 0x00FF) != 0 => {
                    let data = (val & 0xFF) as u8;
                    if (data & !0x01) == 0 {
                        let enable = (data & 0x01) == 0;
                        self.dsp_on = enable;
                        if enable {
                            self.main_halted_by_dsp = true;
                            if let Some(mut dsp) = self.dsp.take() {
                                dsp.halted = false;
                                dsp.irq_pending = true;
                                let mut steps = 0u32;
                                while self.main_halted_by_dsp && !dsp.halted && steps < 100_000 {
                                    dsp.step(self);
                                    steps += 1;
                                }
                                self.dsp = Some(dsp);
                            }
                        } else if let Some(dsp) = &mut self.dsp {
                            dsp.irq_pending = false;
                            dsp.halted = true;
                        }
                    }
                }
                _ => {}
            },
            Toaplan1Variant::Outzone => match a {
                0x10_0000..=0x10_0006 => {
                    if let Some(fcu) = &mut self.fcu {
                        fcu.write_word(a - 0x10_0000, val, mask);
                    }
                }
                0x14_0000..=0x14_0FFE => {
                    if (mask & 0x00FF) != 0 {
                        self.shared_ram[((a - 0x14_0000) >> 1) as usize & 0x7FF] =
                            (val & 0xFF) as u8;
                    }
                }
                0x20_0000..=0x20_001E => self.bcu.write_word(a - 0x20_0000, val, mask),
                0x24_0000..=0x24_3FFE => self.ram_write_word(a - 0x24_0000, val, mask),
                0x30_0000..=0x30_7FFE => self.vctrl.write_word(a - 0x30_0000, val, mask),
                0x34_0000..=0x34_0006 => {
                    self.write_tile_offset_or_fcu_flip(a - 0x34_0000, val, mask)
                }
                _ => {}
            },
            Toaplan1Variant::Vimana => match a {
                0x08_0000..=0x08_0006 => {
                    self.write_tile_offset_or_fcu_flip(a - 0x08_0000, val, mask)
                }
                0x0C_0000..=0x0C_0006 => {
                    if let Some(fcu) = &mut self.fcu {
                        fcu.write_word(a - 0x0C_0000, val, mask);
                    }
                }
                0x40_0000..=0x40_7FFE => self.vctrl.write_word(a - 0x40_0000, val, mask),
                0x44_0000..=0x44_07FE => {
                    if (mask & 0x00FF) != 0 {
                        self.shared_ram[((a - 0x44_0000) >> 1) as usize & 0x7FF] =
                            (val & 0xFF) as u8;
                    }
                }
                0x48_0000..=0x48_7FFE => self.ram_write_word(a - 0x48_0000, val, mask),
                0x4C_0000..=0x4C_001E => self.bcu.write_word(a - 0x4C_0000, val, mask),
                _ => {}
            },
            Toaplan1Variant::Rallybik => match a {
                0x08_0000..=0x08_3FFE => self.ram_write_word(a - 0x08_0000, val, mask),
                0x0C_0000..=0x0C_0FFE => {
                    let idx = ((a - 0x0C_0000) >> 1) as usize & 0x7FF;
                    if let Some(scu) = &mut self.scu {
                        scu.spriteram[idx] = (scu.spriteram[idx] & !mask) | (val & mask);
                    }
                }
                0x10_0000..=0x10_001E => self.bcu.write_word(a - 0x10_0000, val, mask),
                0x14_0000..=0x14_7FFE => self.vctrl.write_word(a - 0x14_0000, val, mask),
                0x18_0000..=0x18_0FFE => {
                    if (mask & 0x00FF) != 0 {
                        self.shared_ram[((a - 0x18_0000) >> 1) as usize & 0x7FF] =
                            (val & 0xFF) as u8;
                    }
                }
                0x1C_0000..=0x1C_0002 => self.bcu.write_tile_offsets(a - 0x1C_0000, val, mask),
                0x1C_8000 if (mask & 0x00FF) != 0 && (val & 0xFF) == 0 => {
                    self.sound_reset_pending = true;
                }
                _ => {}
            },
            Toaplan1Variant::Fireshrk => match a {
                0x08_0000..=0x08_0006 => {
                    self.write_tile_offset_or_fcu_flip(a - 0x08_0000, val, mask)
                }
                0x0C_0000..=0x0C_3FFE => self.ram_write_word(a - 0x0C_0000, val, mask),
                0x10_0000..=0x10_7FFE => self.vctrl.write_word(a - 0x10_0000, val, mask),
                0x14_000C => {
                    if (mask & 0x00FF) != 0 {
                        self.coin_reg = (val & 0xFF) as u8;
                    }
                }
                0x14_000E => {
                    if (mask & 0x00FF) != 0 {
                        self.sound_latch = (val & 0xFF) as u8;
                        self.sound_latch_pending = true;
                    }
                }
                0x18_0000..=0x18_001E => self.bcu.write_word(a - 0x18_0000, val, mask),
                0x1C_0000..=0x1C_0006 => {
                    if let Some(fcu) = &mut self.fcu {
                        fcu.write_word(a - 0x1C_0000, val, mask);
                    }
                }
                _ => {}
            },
        }
    }
}

impl M68kBus for Toaplan1State {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        // Fast path for ROM/RAM byte reads.
        if a < 0x04_0000
            && !matches!(
                self.variant,
                Toaplan1Variant::Zerowing | Toaplan1Variant::Rallybik | Toaplan1Variant::Fireshrk
            )
        {
            return self.rom_read_byte(a);
        }
        let word = self.m68k_read_word_inner(a & !1);
        if (a & 1) == 0 { (word >> 8) as u8 } else { (word & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.m68k_read_word_inner(addr & 0xFF_FFFE)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0xFF_FFFF;
        if (a & 1) == 0 {
            self.m68k_write_word_inner(a, u16::from(val) << 8, 0xFF00);
        } else {
            self.m68k_write_word_inner(a & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.m68k_write_word_inner(addr & 0xFF_FFFE, val, 0xFFFF);
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.irqs.ipl(at.saturating_sub(4))
    }

    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        self.irqs.ipl(sample)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.irqs.next(at)
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.irqs.clear(level);
        None
    }

    fn reset_peripherals(&mut self, _at: u64) {
        if self.variant.uses_reset_opcode() {
            self.sound_reset_pending = true;
            self.sound_latch_pending = false;
        }
    }
}

impl Z80Bus for Toaplan1State {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match self.variant {
            Toaplan1Variant::Fireshrk => {
                if address < 0x4000 {
                    let idx = usize::from(address);
                    if idx < self.audio_rom.len() { self.audio_rom[idx] } else { 0xFF }
                } else if address >= 0xFE00 {
                    self.hd_internal_ram[usize::from(address - 0xFE00)]
                } else {
                    0xFF
                }
            }
            Toaplan1Variant::Vimana => {
                if address < 0x4000 {
                    let idx = usize::from(address);
                    if idx < self.audio_rom.len() { self.audio_rom[idx] } else { 0xFF }
                } else if (0x8000..=0x87FF).contains(&address) {
                    self.shared_ram[usize::from(address - 0x8000)]
                } else if address >= 0xFE00 {
                    self.hd_internal_ram[usize::from(address - 0xFE00)]
                } else {
                    0xFF
                }
            }
            _ => {
                if address < 0x8000 {
                    let idx = usize::from(address);
                    if idx < self.audio_rom.len() { self.audio_rom[idx] } else { 0xFF }
                } else if (0x8000..=0x87FF).contains(&address) {
                    self.shared_ram[usize::from(address - 0x8000)]
                } else {
                    0xFF
                }
            }
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match self.variant {
            Toaplan1Variant::Fireshrk => {
                if address >= 0xFE00 {
                    self.hd_internal_ram[usize::from(address - 0xFE00)] = value;
                }
            }
            Toaplan1Variant::Vimana => {
                if (0x8000..=0x87FF).contains(&address) {
                    self.shared_ram[usize::from(address - 0x8000)] = value;
                } else if address >= 0xFE00 {
                    self.hd_internal_ram[usize::from(address - 0xFE00)] = value;
                }
            }
            _ => {
                if (0x8000..=0x87FF).contains(&address) {
                    self.shared_ram[usize::from(address - 0x8000)] = value;
                }
            }
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        match self.variant {
            Toaplan1Variant::Truxton | Toaplan1Variant::Rallybik => match p {
                0x00 => self.p1,
                0x10 => self.p2,
                0x20 => self.sys,
                0x40 => self.dswa,
                0x50 => self.dswb,
                0x60 => self.opl.read_status(),
                0x70 => self.tjump,
                _ => 0xFF,
            },
            Toaplan1Variant::Hellfire => match p {
                0x00 => self.dswa,
                0x10 => self.dswb,
                0x20 => self.tjump,
                0x40 => self.p1,
                0x50 => self.p2,
                0x60 => self.sys,
                0x70 => self.opl.read_status(),
                _ => 0xFF,
            },
            Toaplan1Variant::Zerowing | Toaplan1Variant::OutzoneCv => match p {
                0x00 => self.p1,
                0x08 => self.p2,
                0x20 => self.dswa,
                0x28 => self.dswb,
                0x80 => self.sys,
                0x88 => self.tjump,
                0xA8 => self.opl.read_status(),
                _ => 0xFF,
            },
            Toaplan1Variant::Demonwld => match p {
                0x00 => self.opl.read_status(),
                0x20 => self.tjump,
                0x60 => self.sys,
                0x80 => self.p1,
                0xA0 => self.dswb,
                0xC0 => self.p2,
                0xE0 => self.dswa,
                _ => 0xFF,
            },
            Toaplan1Variant::Outzone => match p {
                0x00 => self.opl.read_status(),
                0x08 => self.dswa,
                0x0C => self.dswb,
                0x10 => self.sys,
                0x14 => self.p1,
                0x18 => self.p2,
                0x1C => self.tjump,
                _ => 0xFF,
            },
            Toaplan1Variant::Vimana => match p {
                0x51 => self.hd_rmcr | 0x0F,
                0x60 => (self.hd_odr[0] & self.hd_ddr[0]) | ((!self.dswb) & !self.hd_ddr[0]),
                0x61..=0x65 => {
                    let idx = usize::from(p - 0x60);
                    (self.hd_odr[idx] & self.hd_ddr[idx]) | !self.hd_ddr[idx]
                }
                0x66 => (!self.tjump) | 0xC0,
                0x80 => self.p1,
                0x81 => self.p2,
                0x82 => self.dswa,
                0x83 => self.sys,
                0x87 => self.opl.read_status(),
                _ => 0xFF,
            },
            Toaplan1Variant::Fireshrk => match p {
                0x51 => self.hd_rmcr | 0x0F,
                0x63 => {
                    let cmd_avail = u8::from(self.sound_latch_pending);
                    self.hd_ddr[3] | (cmd_avail & !self.hd_ddr[3])
                }
                0x80 => self.opl.read_status(),
                0xA0 => self.sound_latch,
                _ => 0xFF,
            },
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        match self.variant {
            Toaplan1Variant::Truxton | Toaplan1Variant::Rallybik => match p {
                0x30 => self.coin_reg = value,
                0x60 => self.opl.write_port(0, value),
                0x61 => self.opl.write_port(1, value),
                _ => {}
            },
            Toaplan1Variant::Hellfire => match p {
                0x30 => self.coin_reg = value,
                0x70 => self.opl.write_port(0, value),
                0x71 => self.opl.write_port(1, value),
                _ => {}
            },
            Toaplan1Variant::Zerowing | Toaplan1Variant::OutzoneCv => match p {
                0xA0 => self.coin_reg = value,
                0xA8 => self.opl.write_port(0, value),
                0xA9 => self.opl.write_port(1, value),
                _ => {}
            },
            Toaplan1Variant::Demonwld => match p {
                0x00 => self.opl.write_port(0, value),
                0x01 => self.opl.write_port(1, value),
                0x40 => self.coin_reg = value,
                _ => {}
            },
            Toaplan1Variant::Outzone => match p {
                0x00 => self.opl.write_port(0, value),
                0x01 => self.opl.write_port(1, value),
                0x04 => self.coin_reg = value,
                _ => {}
            },
            Toaplan1Variant::Vimana => match p {
                0x51 => self.hd_rmcr = value & 0xF0,
                0x60..=0x65 => self.hd_odr[usize::from(p - 0x60)] = value,
                0x70..=0x75 => self.hd_ddr[usize::from(p - 0x70)] = value,
                0x84 => self.coin_reg = value,
                0x87 => self.opl.write_port(0, value),
                0x8F => self.opl.write_port(1, value),
                _ => {}
            },
            Toaplan1Variant::Fireshrk => match p {
                0x51 => self.hd_rmcr = value & 0xF0,
                0x60..=0x65 => self.hd_odr[usize::from(p - 0x60)] = value,
                0x70..=0x75 => self.hd_ddr[usize::from(p - 0x70)] = value,
                0x80 => self.opl.write_port(0, value),
                0x81 => self.opl.write_port(1, value),
                0xB0 => self.sound_latch_pending = false,
                _ => {}
            },
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.opl.irq()
    }
}

impl Tms32010Bus for Toaplan1State {
    fn io_read(&mut self, port: u8) -> u16 {
        if port == 1 && self.dsp_main_seg == 0xC0_0000 {
            self.ram_read_word(self.dsp_addr_w)
        } else {
            0
        }
    }

    fn io_write(&mut self, port: u8, data: u16) {
        match port {
            0 => {
                self.dsp_main_seg = u32::from(data & 0xE000) << 9;
                self.dsp_addr_w = u32::from(data & 0x1FFF) << 1;
            }
            1 => {
                if self.dsp_main_seg == 0xC0_0000 {
                    if self.dsp_addr_w < 3 && data == 0 {
                        self.dsp_execute = true;
                    }
                    self.ram_write_word(self.dsp_addr_w, data, 0xFFFF);
                }
            }
            3 => {
                if (data & 0x8000) != 0 {
                    self.dsp_bio = false;
                }
                if data == 0 {
                    if self.dsp_execute {
                        self.main_halted_by_dsp = false;
                        self.dsp_execute = false;
                    }
                    self.dsp_bio = true;
                }
            }
            _ => {}
        }
    }

    fn bio(&self) -> bool {
        self.dsp_bio
    }
}

/// Complete arcade board driver for Toaplan 1 (`toaplan1`, `rallybik`, `fireshrk`).
pub struct Toaplan1Driver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    m68k: M68kCpu,
    audiocpu: Z80Cpu,
    bus: Toaplan1State,
    fb: Framebuffer,
    pri_buf: Vec<u8>,
    mixer: AudioMixer,
    audio_out_accum: f64,
    frame_count: u64,
}

impl Toaplan1Driver {
    /// Creates a new Toaplan 1, Rally Bike, or Fire Shark board driver from loaded ROMs.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing or empty.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let variant = Toaplan1Variant::from_shortname(desc.shortname);
        let main_rom = rom_set
            .region("maincpu")
            .ok_or_else(|| format!("missing 'maincpu' ROM region for '{}'", desc.shortname))?
            .to_vec();
        let audio_rom = rom_set
            .region("audiocpu")
            .ok_or_else(|| format!("missing 'audiocpu' ROM region for '{}'", desc.shortname))?
            .to_vec();
        let tiles_rom = rom_set.region("tiles").unwrap_or(&[]);
        let tiles = decode_toaplan_8x8_tiles(tiles_rom);

        let (dx, dy, dx_flip, dy_flip, rallybik_quirk) = if variant == Toaplan1Variant::Rallybik {
            (-0x00D, -0x111, -0x80, 0x08, true)
        } else {
            (-0x1EF, -0x101, -0x11, -0xFF, false)
        };
        let bcu = ToaplanBcu::new(tiles, dx, dy, dx_flip, dy_flip, rallybik_quirk);

        let (fcu, scu) = if variant == Toaplan1Variant::Rallybik {
            let spr_rom = rom_set.region("spritegen").unwrap_or(&[]);
            (None, Some(ToaplanScu::new(decode_toaplan_scu_16x16(spr_rom), 31, 15)))
        } else {
            let spr_rom = rom_set.region("sprites").unwrap_or(&[]);
            (Some(ToaplanFcu::new(decode_toaplan_8x8_tiles(spr_rom))), None)
        };

        let dsp = if variant == Toaplan1Variant::Demonwld {
            let dsp_rom = rom_set.region("dsp").unwrap_or(&[]);
            Some(Tms32010::new(dsp_rom))
        } else {
            None
        };

        let audiocpu =
            if variant.is_hd647180() { Z80Cpu::new_z180() } else { crate::z80::power_on() };
        let audio_clock_hz = if variant.is_hd647180() { HD647180_PHI_HZ } else { Z80_CLOCK_28_HZ };
        let (dswa, dswb, tjump) = compute_dips(desc.shortname, config, false);

        let bus = Toaplan1State {
            variant,
            shortname: desc.shortname,
            main_rom,
            audio_rom,
            work_ram: vec![0; variant.work_ram_size()],
            shared_ram: vec![0; 0x800],
            hd_internal_ram: [0; 512],
            bcu,
            fcu,
            scu,
            vctrl: ToaplanVctrl::new(),
            opl: Opl::ym3812(),
            irqs: crate::m68k::Irqs::default(),
            in_vblank: false,
            sound_reset_pending: false,
            sound_latch: 0,
            sound_latch_pending: false,
            dsp,
            dsp_on: false,
            dsp_bio: false,
            dsp_execute: false,
            dsp_main_seg: 0,
            dsp_addr_w: 0,
            main_halted_by_dsp: false,
            p1: 0,
            p2: 0,
            sys: 0,
            dswa,
            dswb,
            tjump,
            coin_reg: 0,
            hd_ddr: [0; 6],
            hd_odr: [0; 6],
            hd_rmcr: 0,
            opl_samples: Vec::with_capacity(1024),
            opl_cycle_accum: 0,
            audio_clock_hz,
            render_audio: true,
        };

        // `drv.reset()` below starts the 68000 (once, as at power on).
        let m68k = M68kCpu::new();

        let mut drv = Self {
            desc,
            config: *config,
            m68k,
            audiocpu,
            bus,
            fb: Framebuffer::new(SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
            pri_buf: vec![0; SCREEN_WIDTH * SCREEN_HEIGHT],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_out_accum: 0.0,
            frame_count: 0,
        };
        drv.reset();
        Ok(drv)
    }

    fn service_pending_controls(&mut self) {
        if self.bus.sound_reset_pending {
            self.bus.sound_reset_pending = false;
            self.bus.opl.reset();
            self.audiocpu.reset();
            self.bus.hd_ddr = [0; 6];
            self.bus.hd_odr = [0; 6];
            self.bus.hd_rmcr = 0;
        }
    }
}

impl ArcadeDriver for Toaplan1Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.bus.variant {
            Toaplan1Variant::Rallybik => {
                "M68000 @ 10 MHz + Z80 @ 3.5 MHz + YM3812 + Toaplan BCU/SCU".to_owned()
            }
            Toaplan1Variant::Fireshrk | Toaplan1Variant::Vimana => {
                "M68000 @ 10 MHz + HD647180X (Z180) + YM3812 + Toaplan BCU/FCU".to_owned()
            }
            Toaplan1Variant::Demonwld => {
                "M68000 @ 10 MHz + Z80 @ 3.5 MHz + TMS320C10 DSP + YM3812 + Toaplan BCU/FCU"
                    .to_owned()
            }
            _ => "M68000 @ 10 MHz + Z80 @ 3.5 MHz + YM3812 + Toaplan BCU/FCU".to_owned(),
        }
    }

    fn reset(&mut self) {
        self.bus.work_ram.fill(0);
        self.bus.shared_ram.fill(0);
        self.bus.hd_internal_ram.fill(0);
        self.bus.bcu.reset();
        if let Some(fcu) = &mut self.bus.fcu {
            fcu.reset();
        }
        if let Some(scu) = &mut self.bus.scu {
            scu.reset();
        }
        self.bus.vctrl.reset();
        self.bus.opl.reset();
        self.bus.irqs = crate::m68k::Irqs::default();
        self.bus.in_vblank = false;
        self.bus.sound_reset_pending = false;
        self.bus.sound_latch = 0;
        self.bus.sound_latch_pending = false;
        self.bus.dsp_on = false;
        self.bus.dsp_bio = false;
        self.bus.dsp_execute = false;
        self.bus.dsp_main_seg = 0;
        self.bus.dsp_addr_w = 0;
        self.bus.main_halted_by_dsp = false;
        self.bus.hd_ddr = [0; 6];
        self.bus.hd_odr = [0; 6];
        self.bus.hd_rmcr = 0;
        self.bus.opl_samples.clear();
        self.bus.opl_cycle_accum = 0;
        crate::m68k::reset(&mut self.m68k, &mut self.bus);
        self.audiocpu.reset();
        if let Some(dsp) = &mut self.bus.dsp {
            dsp.reset();
        }
        self.mixer.reset();
        self.audio_out_accum = 0.0;
        self.frame_count = 0;
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let has_btn3 = self.desc.buttons >= 3;
        self.bus.p1 = encode_player_input(input, 0, has_btn3);
        self.bus.p2 = encode_player_input(input, 1, has_btn3);
        self.bus.sys = encode_system_input(input);
        let mut eff_cfg = self.config;
        if input.dip_a != 0 {
            eff_cfg.dip_a = input.dip_a;
        }
        if input.dip_b != 0 {
            eff_cfg.dip_b = input.dip_b;
        }
        let (dswa, dswb, tjump) = compute_dips(self.bus.shortname, &eff_cfg, input.service_active);
        self.bus.dswa = dswa;
        self.bus.dswb = dswb;
        self.bus.tjump = tjump;
        self.bus.render_audio = render_audio;
        self.bus.opl_samples.clear();

        let refresh_hz = self.desc.screen.refresh_hz.max(30.0);
        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let audio_frame_cycles = (self.bus.audio_clock_hz as f64 / refresh_hz) as u64;
        let dsp_frame_cycles = (DSP_INST_HZ as f64 / refresh_hz) as u64;

        let total_lines = self.bus.variant.total_scanlines();
        let (vbend, vbstart) = self.bus.variant.vblank_lines();
        // The frame starts at VBLANK, on the 68000's clock: `HTOTAL` 450 pixels at 7 MHz a line
        // (MAME `toaplan1.cpp`).
        let clock = M68K_CLOCK_HZ * speed_pct / 100;
        let (start, end) = crate::frame::bounds_rate(
            self.m68k.cycles(),
            clock,
            PIXEL_CLOCK_HZ,
            450 * u64::from(total_lines),
        );
        let frame_len = (end as i64 - start) as u64;
        let vblank_lines = total_lines - vbstart + vbend;
        // VBLANK (the FCU's frame-done bit) ends on its own cycle, not on a slice boundary.
        let vblank_end =
            crate::frame::at(start, frame_len * u64::from(vblank_lines) / u64::from(total_lines));
        self.bus.in_vblank = true;
        let audio_per_slice = (audio_frame_cycles / SLICES_PER_FRAME as u64).max(1);
        let dsp_per_slice = (dsp_frame_cycles / SLICES_PER_FRAME as u64).max(1);

        for slice in 0..SLICES_PER_FRAME {
            if slice == 0 && start >= 0 {
                if let Some(fcu) = &mut self.bus.fcu {
                    fcu.vblank_latch();
                }
                if let Some(scu) = &mut self.bus.scu {
                    scu.vblank_latch();
                }
                if self.bus.vctrl.intenable != 0 {
                    self.bus.irqs.raise(4, crate::frame::at(start, 0));
                }
                if self.bus.variant == Toaplan1Variant::Fireshrk {
                    self.bus.irqs.raise(2, crate::frame::at(start, 0));
                }
                self.m68k.invalidate_irq_cache();
            }

            let target =
                crate::frame::at(start, frame_len * (slice as u64 + 1) / SLICES_PER_FRAME as u64);
            for until in [vblank_end.min(target), target] {
                if self.bus.main_halted_by_dsp {
                    self.m68k.set_cycles(self.m68k.cycles().max(until));
                } else {
                    crate::trace::run_m68k(&mut self.m68k, &mut self.bus, until, |_| true);
                }
                if until >= vblank_end {
                    self.bus.in_vblank = false;
                }
            }
            self.service_pending_controls();

            if let Some(mut dsp) = self.bus.dsp.take() {
                if !dsp.halted {
                    let mut ran = 0u64;
                    while ran < dsp_per_slice && !dsp.halted {
                        ran += u64::from(dsp.step(&mut self.bus));
                    }
                }
                self.bus.dsp = Some(dsp);
            }

            // Step audio CPU and OPL2 in small sub-steps so OPL2 timer IRQs fire accurately.
            let sub_steps = 12u64;
            let sub_cyc = (audio_per_slice / sub_steps).max(1);
            for _ in 0..sub_steps {
                let z_target = self.audiocpu.cycles().wrapping_add(sub_cyc);
                self.audiocpu.run(&mut self.bus, z_target);
                self.bus.step_opl_for_audio_cycles(sub_cyc);
            }
        }

        // VIDEO_UPDATE_BEFORE_VBLANK: drawn as the next VBLANK starts, before it latches sprites.
        if render_video {
            self.render_video_frame();
        }

        let exact_out = f64::from(DEFAULT_SAMPLE_RATE) / refresh_hz;
        self.audio_out_accum += exact_out;
        let out_frames = self.audio_out_accum.floor() as usize;
        self.audio_out_accum -= out_frames as f64;

        self.mixer.begin_frame(out_frames);
        if render_audio && !self.bus.opl_samples.is_empty() {
            self.mixer.mix_resampled_mono(&self.bus.opl_samples, 256);
        }
        self.mixer.finish_frame(false);
        self.frame_count += 1;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.bus.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TP1D", 2, |io, v| {
            self.m68k.state(io);
            self.audiocpu.state(io);
            if let Some(dsp) = &mut self.bus.dsp {
                dsp.state(io);
            }
            io.bytes(&mut self.bus.work_ram);
            io.bytes(&mut self.bus.shared_ram);
            io.bytes(&mut self.bus.hd_internal_ram);
            self.bus.bcu.state(io);
            if let Some(fcu) = &mut self.bus.fcu {
                fcu.state(io);
            }
            if let Some(scu) = &mut self.bus.scu {
                scu.state(io);
            }
            self.bus.vctrl.state(io);
            self.bus.opl.state(io);
            if v >= 2 {
                self.bus.irqs.held.state(io);
                for t in &mut self.bus.irqs.at {
                    t.state(io);
                }
            } else {
                let mut held = 0u8;
                held.state(io);
                self.bus.irqs = crate::m68k::Irqs::default();
                for level in 1..8 {
                    if held & (1 << level) != 0 {
                        self.bus.irqs.raise(level, 0);
                    }
                }
            }
            self.bus.in_vblank.state(io);
            self.bus.sound_reset_pending.state(io);
            self.bus.sound_latch.state(io);
            self.bus.sound_latch_pending.state(io);
            self.bus.dsp_on.state(io);
            self.bus.dsp_bio.state(io);
            self.bus.dsp_execute.state(io);
            self.bus.dsp_main_seg.state(io);
            self.bus.dsp_addr_w.state(io);
            self.bus.main_halted_by_dsp.state(io);
            self.bus.coin_reg.state(io);
            self.bus.hd_ddr.state(io);
            self.bus.hd_odr.state(io);
            self.bus.hd_rmcr.state(io);
            self.bus.opl_cycle_accum.state(io);
            self.mixer.state(io);
            self.audio_out_accum.state(io);
            self.frame_count.state(io);
        });
    }
}

impl Toaplan1Driver {
    fn render_video_frame(&mut self) {
        let vis_y = self.bus.variant.vis_y();
        self.bus.bcu.render(
            &mut self.fb,
            &mut self.pri_buf,
            &self.bus.vctrl.palette_rgba[0],
            vis_y,
        );
        if let Some(fcu) = &self.bus.fcu {
            fcu.render(&mut self.fb, &self.pri_buf, &self.bus.vctrl.palette_rgba[1], vis_y);
        }
        if let Some(scu) = &self.bus.scu {
            scu.render(&mut self.fb, &self.pri_buf, &self.bus.vctrl.palette_rgba[1]);
        }
    }
}

/// Shared mutable board state for `pipibibs` (`M68000 + Z80 + YM3812 + GP9001`).
struct PipibibsState {
    shortname: &'static str,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    work_ram: Vec<u8>,
    shared_ram: Vec<u8>,
    paletteram: Vec<u16>,
    palette_rgba: [[u8; 4]; 0x800],
    vdp: Gp9001Single,
    opl: Opl,
    vpos: u32,
    sound_reset_pending: bool,
    p1: u8,
    p2: u8,
    sys: u8,
    dswa: u8,
    dswb: u8,
    jmpr: u8,
    coin_reg: u8,
    opl_samples: Vec<i16>,
    opl_cycle_accum: u64,
    render_audio: bool,
}

impl PipibibsState {
    fn rebuild_palette(&mut self) {
        for (i, &w) in self.paletteram.iter().enumerate().take(0x800) {
            self.palette_rgba[i] = xbgr555_to_rgba(w);
        }
    }

    fn step_opl_for_z80_cycles(&mut self, z80_cycles: u64) {
        // Z80 and YM3812 share the 27 MHz / 8 = 3.375 MHz clock; OPL2 outputs 1 sample per 72 clocks.
        self.opl_cycle_accum += z80_cycles;
        let samples = self.opl_cycle_accum / 72;
        self.opl_cycle_accum %= 72;
        if self.render_audio {
            for _ in 0..samples {
                let s = self.opl.step_sample();
                self.opl_samples.push(s);
            }
        } else if samples > 0 {
            self.opl.step_timers_only(samples as u32);
        }
    }

    fn m68k_read_word_inner(&mut self, addr: u32) -> u16 {
        let a = addr & 0xFF_FFFE;
        match a {
            0x00_0000..=0x03_FFFE => {
                let idx = a as usize;
                if idx + 1 < self.main_rom.len() {
                    u16::from_be_bytes([self.main_rom[idx], self.main_rom[idx + 1]])
                } else {
                    0
                }
            }
            0x08_0000..=0x08_2FFE => {
                let idx = (a - 0x08_0000) as usize;
                u16::from_be_bytes([self.work_ram[idx], self.work_ram[idx + 1]])
            }
            0x0C_0000..=0x0C_0FFE => self.paletteram[((a - 0x0C_0000) >> 1) as usize & 0x7FF],
            0x14_0000..=0x14_000C => self.vdp.read_word(a - 0x14_0000, self.vpos),
            0x19_0000..=0x19_0FFE => {
                u16::from(self.shared_ram[((a - 0x19_0000) >> 1) as usize & 0x7FF])
            }
            0x19_C020 => u16::from(self.dswa),
            0x19_C024 => u16::from(self.dswb),
            0x19_C028 => u16::from(self.jmpr),
            0x19_C02C => u16::from(self.sys),
            0x19_C030 => u16::from(self.p1),
            0x19_C034 => u16::from(self.p2),
            _ => 0,
        }
    }

    fn m68k_write_word_inner(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0xFF_FFFE;
        match a {
            0x08_0000..=0x08_2FFE => {
                let idx = (a - 0x08_0000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.work_ram[idx] = (val >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.work_ram[idx + 1] = val as u8;
                }
            }
            0x0C_0000..=0x0C_0FFE => {
                let idx = ((a - 0x0C_0000) >> 1) as usize & 0x7FF;
                let next = (self.paletteram[idx] & !mask) | (val & mask);
                self.paletteram[idx] = next;
                self.palette_rgba[idx] = xbgr555_to_rgba(next);
            }
            0x14_0000..=0x14_000C => self.vdp.write_word(a - 0x14_0000, val, mask),
            0x19_0000..=0x19_0FFE => {
                if (mask & 0x00FF) != 0 {
                    self.shared_ram[((a - 0x19_0000) >> 1) as usize & 0x7FF] = (val & 0xFF) as u8;
                }
            }
            0x19_C01C if (mask & 0x00FF) != 0 => {
                self.coin_reg = (val & 0xFF) as u8;
            }
            _ => {}
        }
    }
}

impl M68kBus for PipibibsState {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        let word = self.m68k_read_word_inner(a & !1);
        if (a & 1) == 0 { (word >> 8) as u8 } else { (word & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.m68k_read_word_inner(addr & 0xFF_FFFE)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0xFF_FFFF;
        if (a & 1) == 0 {
            self.m68k_write_word_inner(a, u16::from(val) << 8, 0xFF00);
        } else {
            self.m68k_write_word_inner(a & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.m68k_write_word_inner(addr & 0xFF_FFFE, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.vdp.vint_asserted { 4 } else { 0 }
    }

    fn reset_peripherals(&mut self, _at: u64) {
        self.sound_reset_pending = true;
    }
}

impl Z80Bus for PipibibsState {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => {
                let idx = usize::from(address);
                if idx < self.audio_rom.len() { self.audio_rom[idx] } else { 0xFF }
            }
            0x8000..=0x87FF => self.shared_ram[usize::from(address - 0x8000)],
            0xE000 => self.opl.read_status(),
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x8000..=0x87FF => self.shared_ram[usize::from(address - 0x8000)] = value,
            0xE000 => self.opl.write_port(0, value),
            0xE001 => self.opl.write_port(1, value),
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.opl.irq()
    }
}

/// Complete arcade board driver for Pipi & Bibis / Whoopee!! (`pipibibs`).
pub struct PipibibsDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    m68k: M68kCpu,
    z80: Z80Cpu,
    bus: PipibibsState,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_out_accum: f64,
    frame_count: u64,
}

impl PipibibsDriver {
    /// Creates a new Pipi & Bibis board driver from loaded ROMs.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let main_rom = rom_set
            .region("maincpu")
            .ok_or_else(|| format!("missing 'maincpu' ROM region for '{}'", desc.shortname))?
            .to_vec();
        let audio_rom = rom_set
            .region("audiocpu")
            .ok_or_else(|| format!("missing 'audiocpu' ROM region for '{}'", desc.shortname))?
            .to_vec();
        let gp_rom = rom_set.region("gp9001").unwrap_or(&[]);
        let (dswa, dswb, jmpr) = compute_dips(desc.shortname, config, false);

        let mut bus = PipibibsState {
            shortname: desc.shortname,
            main_rom,
            audio_rom,
            work_ram: vec![0; 0x3000],
            shared_ram: vec![0; 0x800],
            paletteram: vec![0; 0x800],
            palette_rgba: [[0, 0, 0, 0xFF]; 0x800],
            vdp: Gp9001Single::new(gp_rom),
            opl: Opl::ym3812(),
            vpos: 0,
            sound_reset_pending: false,
            p1: 0,
            p2: 0,
            sys: 0,
            dswa,
            dswb,
            jmpr,
            coin_reg: 0,
            opl_samples: Vec::with_capacity(1024),
            opl_cycle_accum: 0,
            render_audio: true,
        };

        let mut m68k = M68kCpu::new();
        m68k.reset(&mut bus);

        let mut drv = Self {
            desc,
            config: *config,
            m68k,
            z80: crate::z80::power_on(),
            bus,
            fb: Framebuffer::new(SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_out_accum: 0.0,
            frame_count: 0,
        };
        drv.reset();
        Ok(drv)
    }
}

impl ArcadeDriver for PipibibsDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "M68000 @ 10 MHz + Z80 @ 3.375 MHz + YM3812 + GP9001 VDP".to_owned()
    }

    fn reset(&mut self) {
        self.bus.work_ram.fill(0);
        self.bus.shared_ram.fill(0);
        self.bus.paletteram.fill(0);
        self.bus.rebuild_palette();
        self.bus.vdp.reset();
        self.bus.opl.reset();
        self.bus.vpos = 0;
        self.bus.sound_reset_pending = false;
        self.bus.opl_samples.clear();
        self.bus.opl_cycle_accum = 0;
        self.m68k.reset(&mut self.bus);
        self.z80.reset();
        self.mixer.reset();
        self.audio_out_accum = 0.0;
        self.frame_count = 0;
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.bus.p1 = encode_player_input(input, 0, false);
        self.bus.p2 = encode_player_input(input, 1, false);
        self.bus.sys = encode_system_input(input);
        let mut eff_cfg = self.config;
        if input.dip_a != 0 {
            eff_cfg.dip_a = input.dip_a;
        }
        if input.dip_b != 0 {
            eff_cfg.dip_b = input.dip_b;
        }
        let (dswa, dswb, jmpr) = compute_dips(self.bus.shortname, &eff_cfg, input.service_active);
        self.bus.dswa = dswa;
        self.bus.dswb = dswb;
        self.bus.jmpr = jmpr;
        self.bus.render_audio = render_audio;
        self.bus.opl_samples.clear();

        let refresh_hz = self.desc.screen.refresh_hz.max(30.0);
        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let m68k_frame_cycles = ((M68K_CLOCK_HZ as f64 / refresh_hz) as u64 * speed_pct) / 100;
        let z80_frame_cycles = (Z80_CLOCK_27_HZ as f64 / refresh_hz) as u64;
        let m68k_per_slice = (m68k_frame_cycles / SLICES_PER_FRAME as u64).max(1);
        let z80_per_slice = (z80_frame_cycles / SLICES_PER_FRAME as u64).max(1);
        let vblank_slice = ((240 * SLICES_PER_FRAME as u32) / 262) as usize;
        let mut video_drawn = false;

        for slice in 0..SLICES_PER_FRAME {
            self.bus.vpos = ((slice as u32) * 262) / SLICES_PER_FRAME as u32;
            if slice == vblank_slice {
                if render_video {
                    self.bus.vdp.render(&mut self.fb, &self.bus.palette_rgba);
                    video_drawn = true;
                }
                self.bus.vdp.vblank_latch();
                self.bus.vdp.vint_asserted = true;
            }
            let target = self.m68k.cycles().wrapping_add(m68k_per_slice);
            self.m68k.run(&mut self.bus, target);
            if self.bus.sound_reset_pending {
                self.bus.sound_reset_pending = false;
                self.z80.reset();
            }

            let sub_steps = 12u64;
            let sub_cyc = (z80_per_slice / sub_steps).max(1);
            for _ in 0..sub_steps {
                let z_target = self.z80.cycles().wrapping_add(sub_cyc);
                self.z80.run(&mut self.bus, z_target);
                self.bus.step_opl_for_z80_cycles(sub_cyc);
            }
        }

        if render_video && !video_drawn {
            self.bus.vdp.render(&mut self.fb, &self.bus.palette_rgba);
        }

        let exact_out = f64::from(DEFAULT_SAMPLE_RATE) / refresh_hz;
        self.audio_out_accum += exact_out;
        let out_frames = self.audio_out_accum.floor() as usize;
        self.audio_out_accum -= out_frames as f64;

        self.mixer.begin_frame(out_frames);
        if render_audio && !self.bus.opl_samples.is_empty() {
            self.mixer.mix_resampled_mono(&self.bus.opl_samples, 256);
        }
        self.mixer.finish_frame(false);
        self.frame_count += 1;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.bus.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PIPI", 1, |io, _| {
            self.m68k.state(io);
            self.z80.state(io);
            io.bytes(&mut self.bus.work_ram);
            io.bytes(&mut self.bus.shared_ram);
            state_u16_slice(io, &mut self.bus.paletteram);
            if io.loading() {
                self.bus.rebuild_palette();
            }
            self.bus.vdp.state(io);
            self.bus.opl.state(io);
            self.bus.vpos.state(io);
            self.bus.sound_reset_pending.state(io);
            self.bus.coin_reg.state(io);
            self.bus.opl_cycle_accum.state(io);
            self.mixer.state(io);
            self.audio_out_accum.state(io);
            self.frame_count.state(io);
        });
    }
}

/// Factory constructor for `toaplan1`, `rallybik`, and `fireshrk` boards.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_toaplan1(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Toaplan1Driver::new(rom_set, config)?))
}

/// Factory constructor for `pipibibs` boards.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_pipibibs(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(PipibibsDriver::new(rom_set, config)?))
}
