//! Frogger (`frogger`) and Scramble (`scramble`) dual-Z80 Konami arcade board drivers.
//!
//! Hardware architecture:
//! - Main CPU: Zilog Z80 at `3.072 MHz` (`18.432 MHz / 6`), `~60.606061 Hz` frame rate
//!   (`264` scanlines x `192` T-states = `50,688` T-states/frame), VBLANK triggers `/NMI`.
//! - Sound CPU: Zilog Z80 at `1.789772 MHz` (`14.318181 MHz / 8`), receiving commands
//!   through an Intel 8255 PPI (`soundlatch` + falling-edge `/INT` on PB3) and reading a
//!   hardware cascade timer on AY-3-8910 #0 Port B.
//! - Audio: One (`frogger`) or two (`scramble`) General Instrument AY-3-8910 PSGs
//!   (`forge-ym2149::Ym2149::ay38910`) clocked at `1.789772 MHz`.
//! - Video: Galaxian-derived `256 x 224` (`Orientation::Rotate90`) column-scrolled 32x32
//!   tilemap, 8 hardware 16x16 sprites, 32-byte resistor-weighted color PROM.
//!   - Scramble adds 2-pixel yellow bullets, switchable blue background, 17-bit LFSR
//!     blinking starfield, and PAL protection on PPI1 Port C.
//!   - Frogger adds D0/D1 sound and graphics ROM descrambling, nibble-swapped scroll/sprite
//!     coordinates (`m_frogger_adjust`), rotated 3-bit color attributes, and the blue river
//!     half-screen background split.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, half};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus, Cpu};

use super::galaxian::{
    BulletMode, GALAXIAN_SAMPLES_PER_FRAME, GalaxianStarTable, STAR_RNG_PERIOD,
    decode_galaxian_gfx, decode_galaxian_palette, render_galaxian_frame,
};
use crate::golden::konami_amp::KonamiAmp;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Frogger hardware.
pub const FROGGER_DRIVER_ID: &str = "frogger";
/// Board driver identifier for Scramble hardware.
pub const SCRAMBLE_DRIVER_ID: &str = "scramble";

const MAIN_CYCLES_PER_LINE: u64 = 192;
const TOTAL_LINES: u64 = 264;
/// Sound Z80 clock (`14.318181 MHz / 8 = 1,789,772 Hz`).
const SOUND_CLOCK_HZ: u64 = 1_789_772;
/// Sound Z80 cycles per video frame (`1,789,772 / 60.606061 = 29,531`).
const SOUND_CYCLES_PER_FRAME: u64 = 29_531;

/// Board hardware variant for Frogger and Scramble sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KonamiVariant {
    /// Standard Konami Frogger (`m_frogger_adjust`, sound + gfx D0/D1 swap).
    Frogger,
    /// Sega Frogger (`froggers`: sound D0/D1 swap only, no nibble-swap or gfx swap).
    Froggers,
    /// Frogger on Sega PCB with scrambled GFX (`froggrs`: sound + gfx swap, no nibble-swap).
    Froggrs,
    /// Falcon Frog (`frogf`: swapped PPI0/PPI1 at `(offset >> 3) & 3`, sound swap only).
    Frogf,
    /// Turtles PCB Frogger (`froggert`: PPI at `0xD000`/`0xD800` `(offset >> 4) & 3`, no swaps).
    Froggert,
    /// Standard Konami/Stern Scramble (2x AY-3-8910, PAL protection, stars, bullets).
    Scramble,
}

impl KonamiVariant {
    /// Classifies a Frogger or Scramble shortname into its exact PCB variant.
    #[must_use]
    pub fn from_shortname(shortname: &str, driver_id: &str) -> Self {
        if driver_id == SCRAMBLE_DRIVER_ID {
            return Self::Scramble;
        }
        match shortname {
            "froggers" => Self::Froggers,
            "froggrs" => Self::Froggrs,
            "frogf" => Self::Frogf,
            "froggert" => Self::Froggert,
            _ => Self::Frogger,
        }
    }

    const fn uses_theend_main_map(self) -> bool {
        matches!(self, Self::Scramble | Self::Froggers | Self::Froggrs)
    }

    const fn uses_two_ay_sound(self) -> bool {
        matches!(self, Self::Scramble | Self::Froggert)
    }

    const fn is_frogger(self) -> bool {
        !matches!(self, Self::Scramble)
    }

    const fn has_frogger_adjust(self) -> bool {
        matches!(self, Self::Frogger)
    }

    const fn decode_sound_d0_d1(self) -> bool {
        matches!(self, Self::Frogger | Self::Froggers | Self::Froggrs | Self::Frogf)
    }

    const fn decode_gfx_d0_d1(self) -> bool {
        matches!(self, Self::Frogger | Self::Froggrs)
    }
}

/// Swaps bits 0 and 1 of a byte (`bitswap<8>(v, 7,6,5,4,3,2,0,1)`), used for Frogger ROM descrambling.
#[inline]
#[must_use]
pub const fn swap_d0_d1(v: u8) -> u8 {
    (v & 0xFC) | ((v & 0x01) << 1) | ((v & 0x02) >> 1)
}

/// Computes the Konami hardware cascade sound timer byte read on AY-3-8910 #0 Port B.
#[must_use]
pub fn konami_sound_timer(sound_cycles: u64) -> u8 {
    let mut cycles = ((sound_cycles.wrapping_mul(8)) % 40_960) as u32;
    let hibit = if cycles >= 20_480 {
        cycles -= 20_480;
        1u8
    } else {
        0u8
    };
    (hibit << 7)
        | ((((cycles >> 14) & 1) as u8) << 6)
        | ((((cycles >> 13) & 1) as u8) << 5)
        | ((((cycles >> 11) & 1) as u8) << 4)
        | 0x0E
}

/// Computes the Frogger sound timer byte (bits 3 and 5 swapped from [`konami_sound_timer`]).
#[must_use]
pub fn frogger_sound_timer(sound_cycles: u64) -> u8 {
    let v = konami_sound_timer(sound_cycles);
    // bitswap<8>(v, 7,6,3,4,5,2,1,0)
    (v & 0xD7) | (((v >> 3) & 1) << 5) | (((v >> 5) & 1) << 3)
}

/// Lightweight Intel 8255 Programmable Peripheral Interface (Mode 0 + BSR).
#[derive(Clone, Copy, Debug, Default)]
struct Ppi8255 {
    control: u8,
    port_a_out: u8,
    port_b_out: u8,
    port_c_out: u8,
}

impl Ppi8255 {
    fn reset(&mut self) {
        self.control = 0x9B; // All ports input by default
        self.port_a_out = 0;
        self.port_b_out = 0;
        self.port_c_out = 0;
    }

    fn read(&self, reg: usize, in_a: u8, in_b: u8, in_c: u8) -> u8 {
        match reg & 3 {
            0 => {
                if (self.control & 0x10) != 0 {
                    in_a
                } else {
                    self.port_a_out
                }
            }
            1 => {
                if (self.control & 0x02) != 0 {
                    in_b
                } else {
                    self.port_b_out
                }
            }
            2 => {
                let lo =
                    if (self.control & 0x01) != 0 { in_c & 0x0F } else { self.port_c_out & 0x0F };
                let hi =
                    if (self.control & 0x08) != 0 { in_c & 0xF0 } else { self.port_c_out & 0xF0 };
                hi | lo
            }
            _ => self.control,
        }
    }

    /// Writes a PPI register and returns `Some((port_idx, new_value))` when an output port updates.
    fn write(&mut self, reg: usize, data: u8) -> Option<(usize, u8)> {
        match reg & 3 {
            0 => {
                self.port_a_out = data;
                Some((0, data))
            }
            1 => {
                self.port_b_out = data;
                Some((1, data))
            }
            2 => {
                self.port_c_out = data;
                Some((2, data))
            }
            _ => {
                if (data & 0x80) != 0 {
                    self.control = data;
                    self.port_a_out = 0;
                    self.port_b_out = 0;
                    self.port_c_out = 0;
                    None
                } else {
                    // Bit Set/Reset (BSR) on Port C
                    let bit = (data >> 1) & 7;
                    if (data & 1) != 0 {
                        self.port_c_out |= 1 << bit;
                    } else {
                        self.port_c_out &= !(1 << bit);
                    }
                    Some((2, self.port_c_out))
                }
            }
        }
    }
}

impl Stateful for Ppi8255 {
    fn state(&mut self, io: &mut StateIo) {
        self.control.state(io);
        self.port_a_out.state(io);
        self.port_b_out.state(io);
        self.port_c_out.state(io);
    }
}

/// Shared communication state between Main Z80 and Sound Z80.
struct KonamiShared {
    variant: KonamiVariant,
    ppi0: Ppi8255,
    ppi1: Ppi8255,
    soundlatch: u8,
    sound_control: u8,
    sound_irq_pending: bool,
    sound_muted: bool,
    protection_state: u32,
    protection_result: u8,
    in0: u8,
    in1: u8,
    in2: u8,
}

impl KonamiShared {
    fn new(variant: KonamiVariant) -> Self {
        let mut ppi0 = Ppi8255::default();
        let mut ppi1 = Ppi8255::default();
        ppi0.reset();
        ppi1.reset();
        Self {
            variant,
            ppi0,
            ppi1,
            soundlatch: 0,
            sound_control: 0,
            sound_irq_pending: false,
            sound_muted: false,
            protection_state: 0,
            protection_result: 0,
            in0: 0xFF,
            in1: 0xFF,
            in2: 0xFF,
        }
    }

    fn reset(&mut self) {
        self.ppi0.reset();
        self.ppi1.reset();
        self.soundlatch = 0;
        self.sound_control = 0;
        self.sound_irq_pending = false;
        self.sound_muted = false;
        self.protection_state = 0;
        self.protection_result = 0;
    }

    fn read_ppi0(&self, reg: usize) -> u8 {
        let mut in2 = self.in2;
        if !self.variant.is_frogger() {
            // Scramble protection alt bits on IN2 bits 5 and 7 (active-LOW)
            let pbit = (self.protection_result >> 7) & 1;
            if pbit != 0 {
                in2 &= !0xA0;
            } else {
                in2 |= 0xA0;
            }
        }
        self.ppi0.read(reg, self.in0, self.in1, in2)
    }

    fn read_ppi1(&self, reg: usize) -> u8 {
        let pc_in = if self.variant.is_frogger() { 0xFF } else { self.protection_result };
        self.ppi1.read(reg, self.soundlatch, self.sound_control, pc_in)
    }

    fn write_ppi0(&mut self, reg: usize, data: u8) {
        let _ = self.ppi0.write(reg, data);
    }

    fn write_ppi1(&mut self, reg: usize, data: u8) {
        if let Some((port, val)) = self.ppi1.write(reg, data) {
            match port {
                0 => self.soundlatch = val,
                1 => {
                    let old = self.sound_control;
                    self.sound_control = val;
                    if (old & 0x08) != 0 && (val & 0x08) == 0 {
                        self.sound_irq_pending = true;
                    }
                    self.sound_muted = (val & 0x10) != 0;
                }
                2 if !self.variant.is_frogger() => {
                    self.write_scramble_protection(val);
                }
                _ => {}
            }
        }
    }

    fn write_scramble_protection(&mut self, data: u8) {
        self.protection_state = (self.protection_state << 4) | u32::from(data & 0x0F);
        let num1 = ((self.protection_state >> 8) & 0x0F) as i32;
        let num2 = ((self.protection_state >> 4) & 0x0F) as i32;
        let op = (self.protection_state & 0x0F) as u8;
        match op {
            0x6 => self.protection_result ^= 0x80,
            0x9 => self.protection_result = ((num1 + 1).min(0x0F) as u8) << 4,
            0xB => self.protection_result = ((num2 - num1).max(0) as u8) << 4,
            0xA => self.protection_result = 0x00,
            0xF => self.protection_result = ((num1 - num2).max(0) as u8) << 4,
            _ => {}
        }
    }
}

impl Stateful for KonamiShared {
    fn state(&mut self, io: &mut StateIo) {
        self.ppi0.state(io);
        self.ppi1.state(io);
        self.soundlatch.state(io);
        self.sound_control.state(io);
        self.sound_irq_pending.state(io);
        self.sound_muted.state(io);
        self.protection_state.state(io);
        self.protection_result.state(io);
    }
}

struct MainBus<'a> {
    variant: KonamiVariant,
    rom: &'a [u8],
    ram: &'a mut [u8; 0x0800],
    vram: &'a mut [u8; 0x0400],
    objram: &'a mut [u8; 0x0100],
    shared: &'a mut KonamiShared,
    irq_enable: &'a mut bool,
    bg_blue: &'a mut bool,
    stars_enable: &'a mut bool,
    star_origin: &'a mut u32,
    flip_x: &'a mut bool,
    flip_y: &'a mut bool,
}

impl Bus for MainBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if self.variant.uses_theend_main_map() {
            match address {
                0x0000..=0x3FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0x4000..=0x47FF => self.ram[usize::from(address - 0x4000)],
                0x4800..=0x4FFF => self.vram[usize::from(address & 0x03FF)],
                0x5000..=0x57FF => self.objram[usize::from(address & 0x00FF)],
                0x7000..=0x77FF => 0xFF, // watchdog
                0x8000..=0xFFFF => {
                    let reg = usize::from(address & 3);
                    let mut res = 0xFF;
                    if (address & 0x0100) != 0 {
                        res &= self.shared.read_ppi0(reg);
                    }
                    if (address & 0x0200) != 0 {
                        res &= self.shared.read_ppi1(reg);
                    }
                    res
                }
                _ => 0xFF,
            }
        } else if self.variant == KonamiVariant::Frogf {
            match address {
                0x0000..=0x3FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0x8000..=0x87FF => self.ram[usize::from(address - 0x8000)],
                0x8800..=0x8FFF => self.vram[usize::from(address & 0x03FF)],
                0x9000..=0x97FF => self.objram[usize::from(address & 0x00FF)],
                0xB800..=0xBFFF => 0xFF, // watchdog
                0xC000..=0xFFFF => {
                    let reg = usize::from((address >> 3) & 3);
                    let mut res = 0xFF;
                    if (address & 0x1000) != 0 {
                        res &= self.shared.read_ppi0(reg);
                    }
                    if (address & 0x2000) != 0 {
                        res &= self.shared.read_ppi1(reg);
                    }
                    res
                }
                _ => 0xFF,
            }
        } else if self.variant == KonamiVariant::Froggert {
            match address {
                0x0000..=0x7FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0x8000..=0x87FF => self.ram[usize::from(address - 0x8000)],
                0x9000..=0x97FF => self.vram[usize::from(address & 0x03FF)],
                0x9800..=0x98FF => self.objram[usize::from(address & 0x00FF)],
                0xA800..=0xAFFF => 0xFF, // watchdog
                0xB000..=0xB7FF => self.shared.read_ppi0(usize::from((address >> 4) & 3)),
                0xB800..=0xBFFF => self.shared.read_ppi1(usize::from((address >> 4) & 3)),
                _ => 0xFF,
            }
        } else {
            // Standard Konami `frogger_map`
            match address {
                0x0000..=0x3FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0x8000..=0x87FF => self.ram[usize::from(address - 0x8000)],
                0x8800..=0x8FFF => 0xFF, // watchdog
                0xA800..=0xAFFF => self.vram[usize::from(address & 0x03FF)],
                0xB000..=0xB7FF => self.objram[usize::from(address & 0x00FF)],
                0xC000..=0xFFFF => {
                    let reg = usize::from((address >> 1) & 3);
                    let mut res = 0xFF;
                    if (address & 0x1000) != 0 {
                        res &= self.shared.read_ppi1(reg);
                    }
                    if (address & 0x2000) != 0 {
                        res &= self.shared.read_ppi0(reg);
                    }
                    res
                }
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if self.variant.uses_theend_main_map() {
            match address {
                0x4000..=0x47FF => self.ram[usize::from(address - 0x4000)] = value,
                0x4800..=0x4FFF => self.vram[usize::from(address & 0x03FF)] = value,
                0x5000..=0x57FF => self.objram[usize::from(address & 0x00FF)] = value,
                0x6800..=0x6FFF => match address & 7 {
                    1 => *self.irq_enable = (value & 1) != 0,
                    3 => *self.bg_blue = (value & 1) != 0,
                    4 => {
                        let on = (value & 1) != 0;
                        if !*self.stars_enable && on {
                            *self.star_origin = 0;
                        }
                        *self.stars_enable = on;
                    }
                    6 => *self.flip_x = (value & 1) != 0,
                    7 => *self.flip_y = (value & 1) != 0,
                    _ => {}
                },
                0x8000..=0xFFFF => {
                    let reg = usize::from(address & 3);
                    if (address & 0x0100) != 0 {
                        self.shared.write_ppi0(reg, value);
                    }
                    if (address & 0x0200) != 0 {
                        self.shared.write_ppi1(reg, value);
                    }
                }
                _ => {}
            }
        } else if self.variant == KonamiVariant::Frogf {
            match address {
                0x8000..=0x87FF => self.ram[usize::from(address - 0x8000)] = value,
                0x8800..=0x8FFF => self.vram[usize::from(address & 0x03FF)] = value,
                0x9000..=0x97FF => self.objram[usize::from(address & 0x00FF)] = value,
                0xA800..=0xAFFF => match address & 0x0E {
                    0x02 => *self.flip_x = (value & 1) != 0,
                    0x04 => *self.irq_enable = (value & 1) != 0,
                    0x06 => *self.flip_y = (value & 1) != 0,
                    _ => {}
                },
                0xC000..=0xFFFF => {
                    let reg = usize::from((address >> 3) & 3);
                    if (address & 0x1000) != 0 {
                        self.shared.write_ppi0(reg, value);
                    }
                    if (address & 0x2000) != 0 {
                        self.shared.write_ppi1(reg, value);
                    }
                }
                _ => {}
            }
        } else if self.variant == KonamiVariant::Froggert {
            match address {
                0x8000..=0x87FF => self.ram[usize::from(address - 0x8000)] = value,
                0x9000..=0x97FF => self.vram[usize::from(address & 0x03FF)] = value,
                0x9800..=0x98FF => self.objram[usize::from(address & 0x00FF)] = value,
                0xA000..=0xA03F => match address & 0x38 {
                    0x08 => *self.irq_enable = (value & 1) != 0,
                    0x20 => *self.flip_x = (value & 1) != 0,
                    0x28 => *self.flip_y = (value & 1) != 0,
                    _ => {}
                },
                0xB000..=0xB7FF => self.shared.write_ppi0(usize::from((address >> 4) & 3), value),
                0xB800..=0xBFFF => self.shared.write_ppi1(usize::from((address >> 4) & 3), value),
                _ => {}
            }
        } else {
            // Standard Konami `frogger_map`
            match address {
                0x8000..=0x87FF => self.ram[usize::from(address - 0x8000)] = value,
                0xA800..=0xAFFF => self.vram[usize::from(address & 0x03FF)] = value,
                0xB000..=0xB7FF => self.objram[usize::from(address & 0x00FF)] = value,
                0xB800..=0xBFFF => match address & 0x1C {
                    0x08 => *self.irq_enable = (value & 1) != 0,
                    0x0C => *self.flip_y = (value & 1) != 0,
                    0x10 => *self.flip_x = (value & 1) != 0,
                    _ => {}
                },
                0xC000..=0xFFFF => {
                    let reg = usize::from((address >> 1) & 3);
                    if (address & 0x1000) != 0 {
                        self.shared.write_ppi1(reg, value);
                    }
                    if (address & 0x2000) != 0 {
                        self.shared.write_ppi0(reg, value);
                    }
                }
                _ => {}
            }
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }
}

struct SoundBus<'a> {
    is_frogger: bool,
    rom: &'a [u8],
    ram: &'a mut [u8; 0x0400],
    shared: &'a mut KonamiShared,
    amp: &'a mut KonamiAmp,
    ay0: &'a mut Ym2149,
    ay1: &'a mut Ym2149,
    ay0_addr: &'a mut u8,
    ay1_addr: &'a mut u8,
}

impl Bus for SoundBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if self.is_frogger {
            let addr = address & 0x7FFF;
            match addr {
                0x0000..=0x1FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0x4000..=0x5FFF => self.ram[usize::from(addr & 0x03FF)],
                _ => 0xFF,
            }
        } else {
            match address {
                0x0000..=0x1FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                a if (a & 0x9000) == 0x8000 => self.ram[usize::from(a & 0x03FF)],
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if self.is_frogger {
            let addr = address & 0x7FFF;
            if (0x4000..=0x5FFF).contains(&addr) {
                self.ram[usize::from(addr & 0x03FF)] = value;
            } else if addr >= 0x6000 {
                self.amp.write(addr);
            }
        } else if (address & 0x9000) == 0x8000 {
            self.ram[usize::from(address & 0x03FF)] = value;
        } else if address & 0x9000 == 0x9000 {
            self.amp.write(address);
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        self.ay0.set_port_a(self.shared.soundlatch);
        let timer = if self.is_frogger { frogger_sound_timer(at) } else { konami_sound_timer(at) };
        self.ay0.set_port_b(timer);

        if self.is_frogger {
            if (p & 0x40) != 0 { self.ay0.read(*self.ay0_addr) } else { 0xFF }
        } else {
            let mut res = 0xFF;
            if (p & 0x20) != 0 {
                res &= self.ay1.read(*self.ay1_addr);
            }
            if (p & 0x80) != 0 {
                res &= self.ay0.read(*self.ay0_addr);
            }
            res
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        if self.is_frogger {
            if (p & 0x40) != 0 {
                self.ay0.write(*self.ay0_addr, value);
            } else if (p & 0x80) != 0 {
                *self.ay0_addr = value & 0x0F;
            }
        } else {
            if (p & 0x10) != 0 {
                *self.ay1_addr = value & 0x0F;
            } else if (p & 0x20) != 0 {
                self.ay1.write(*self.ay1_addr, value);
            }
            if (p & 0x40) != 0 {
                *self.ay0_addr = value & 0x0F;
            } else if (p & 0x80) != 0 {
                self.ay0.write(*self.ay0_addr, value);
            }
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.shared.sound_irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.shared.sound_irq_pending = false;
        0xFF
    }
}

/// Dual-Z80 Konami arcade board driver for Frogger and Scramble.
pub struct FroggerScrambleDriver {
    desc: &'static RomSetDesc,
    variant: KonamiVariant,
    rom_main: Vec<u8>,
    rom_sound: Vec<u8>,
    tiles: Vec<[u8; 64]>,
    sprites: Vec<[u8; 256]>,
    palette: [[u8; 4]; 32],
    star_table: GalaxianStarTable,
    main_cpu: Cpu,
    sound_cpu: Cpu,
    main_ram: [u8; 0x0800],
    vram: [u8; 0x0400],
    objram: [u8; 0x0100],
    sound_ram: [u8; 0x0400],
    shared: KonamiShared,
    ay0: Ym2149,
    ay1: Ym2149,
    ay0_addr: u8,
    ay1_addr: u8,
    irq_enable: bool,
    bg_blue: bool,
    stars_enable: bool,
    star_origin: u32,
    stars_blink_frames: u32,
    stars_blink_state: u8,
    flip_x: bool,
    flip_y: bool,
    ay_clock_accum: u64,
    amp: KonamiAmp,
    dc_prev_in: f32,
    dc_prev_out: f32,
    fb: Framebuffer,
    mixer: AudioMixer,
    scratch_mono: Vec<i16>,
    config: DriverConfig,
}

impl FroggerScrambleDriver {
    /// Creates a new Frogger or Scramble driver from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions (`maincpu`, `audiocpu`, `gfx1`, `proms`) are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = KonamiVariant::from_shortname(rom_set.desc.shortname, rom_set.desc.driver_id);
        let rom_main = rom_set.require_region("maincpu")?.to_vec();
        let mut rom_sound = rom_set.require_region("audiocpu")?.to_vec();
        let mut gfx1 = rom_set.require_region("gfx1")?.to_vec();
        let proms = rom_set.require_region("proms")?;

        // Frogger ROM descrambling (D0/D1 swap)
        if variant.decode_sound_d0_d1() {
            let end = rom_sound.len().min(0x0800);
            for b in &mut rom_sound[..end] {
                *b = swap_d0_d1(*b);
            }
        }
        if variant.decode_gfx_d0_d1() && gfx1.len() >= 0x1000 {
            for b in &mut gfx1[0x0800..0x1000] {
                *b = swap_d0_d1(*b);
            }
        }

        let (tiles, sprites) = decode_galaxian_gfx(&gfx1);
        let palette = decode_galaxian_palette(proms);

        Ok(Self {
            desc: rom_set.desc,
            variant,
            rom_main,
            rom_sound,
            tiles,
            sprites,
            palette,
            star_table: GalaxianStarTable::build(),
            main_cpu: crate::z80::power_on(),
            sound_cpu: crate::z80::power_on(),
            main_ram: [0; 0x0800],
            vram: [0; 0x0400],
            objram: [0; 0x0100],
            sound_ram: [0; 0x0400],
            shared: KonamiShared::new(variant),
            ay0: Ym2149::ay38910(),
            ay1: Ym2149::ay38910(),
            ay0_addr: 0,
            ay1_addr: 0,
            irq_enable: false,
            bg_blue: false,
            stars_enable: false,
            star_origin: 0,
            stars_blink_frames: 0,
            stars_blink_state: 0,
            flip_x: false,
            flip_y: false,
            ay_clock_accum: 0,
            amp: KonamiAmp::new(f64::from(DEFAULT_SAMPLE_RATE)),
            dc_prev_in: 0.0,
            dc_prev_out: 0.0,
            fb: Framebuffer::new(256, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            scratch_mono: Vec::with_capacity(GALAXIAN_SAMPLES_PER_FRAME),
            config: *config,
        })
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        // Both Frogger and Scramble share the active-LOW Konami PPI0 port layout:
        // IN0: bit0=P2 UP, bit1=P1 BTN2, bit2=SVC, bit3=P1 BTN1, bit4=P1 RIGHT, bit5=P1 LEFT, bit6=COIN2, bit7=COIN1
        let mut in0 = 0xFFu8;
        if p2.has(ArcadePad::UP) {
            in0 &= !0x01;
        }
        if p1.has(ArcadePad::BTN2) {
            in0 &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            in0 &= !0x04;
        }
        if p1.has(ArcadePad::BTN1) {
            in0 &= !0x08;
        }
        if p1.has(ArcadePad::RIGHT) {
            in0 &= !0x10;
        }
        if p1.has(ArcadePad::LEFT) {
            in0 &= !0x20;
        }
        if p2.has(ArcadePad::COIN) {
            in0 &= !0x40;
        }
        if p1.has(ArcadePad::COIN) {
            in0 &= !0x80;
        }

        // IN1: bits0..1=Lives DIP (0=3), bit2=P2 BTN2, bit3=P2 BTN1, bit4=P2 RIGHT, bit5=P2 LEFT, bit6=START2, bit7=START1
        let lives_dip = self.config.dip_a & 0x03;
        let mut in1 = 0xFC | lives_dip;
        if p2.has(ArcadePad::BTN2) {
            in1 &= !0x04;
        }
        if p2.has(ArcadePad::BTN1) {
            in1 &= !0x08;
        }
        if p2.has(ArcadePad::RIGHT) {
            in1 &= !0x10;
        }
        if p2.has(ArcadePad::LEFT) {
            in1 &= !0x20;
        }
        if p2.has(ArcadePad::START) {
            in1 &= !0x40;
        }
        if p1.has(ArcadePad::START) {
            in1 &= !0x80;
        }

        // IN2: bit0=P2 DOWN, bits1..2=Coinage (0=1C/1C), bit3=Cabinet (0=Upright), bit4=P1 UP, bit6=P1 DOWN
        let mut in2 = 0xF1;
        if p2.has(ArcadePad::DOWN) {
            in2 &= !0x01;
        }
        if p1.has(ArcadePad::UP) {
            in2 &= !0x10;
        }
        if p1.has(ArcadePad::DOWN) {
            in2 &= !0x40;
        }

        self.shared.in0 = in0;
        self.shared.in1 = in1;
        self.shared.in2 = in2;
    }

    /// Generates `count` audio samples from the AY-3-8910 chip(s) using exact clock division
    /// and a gentle DC-blocking filter.
    fn step_audio_samples(&mut self, count: usize) {
        let rate = u64::from(DEFAULT_SAMPLE_RATE);
        let two_chips = self.variant.uses_two_ay_sound();
        for _ in 0..count {
            self.ay_clock_accum += SOUND_CLOCK_HZ;
            let clocks = (self.ay_clock_accum / rate) as u32;
            self.ay_clock_accum %= rate;
            self.ay0.clock_many(clocks);
            if two_chips {
                self.ay1.clock_many(clocks);
            }

            let chips = if two_chips { 2 } else { 1 };
            let levels = [&self.ay0, &self.ay1]
                .into_iter()
                .take(chips)
                .flat_map(|ay| (0..3).map(|ch| ay.channel_output(ch)));
            let x = self.amp.mix(levels);
            let raw = if self.shared.sound_muted { 0.0 } else { x };

            // The coupling capacitor: 0.15 microfarads into 100 kilohms.
            let filtered = raw - self.dc_prev_in + 0.998_49 * self.dc_prev_out;
            self.dc_prev_in = raw;
            self.dc_prev_out = filtered;

            let sample = half(filtered as i32);
            self.scratch_mono.push(sample);
        }
    }
}

/// Registry constructor for [`FroggerScrambleDriver`] (used by both `"frogger"` and `"scramble"`).
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(FroggerScrambleDriver::new(rom_set, config)?))
}

impl ArcadeDriver for FroggerScrambleDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.variant.is_frogger() {
            "Konami Frogger (2x Z80, AY-3-8910, 2x 8255 PPI, 256x224 Rotate90)".to_string()
        } else {
            "Konami Scramble (2x Z80, 2x AY-3-8910, 2x 8255 PPI, 256x224 Rotate90)".to_string()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let main_slice = (MAIN_CYCLES_PER_LINE * speed) / 100;

        self.scratch_mono.clear();
        let mut sound_budget_acc = 0u64;
        let snd_frame_start =
            self.sound_cpu.cycles() / SOUND_CYCLES_PER_FRAME * SOUND_CYCLES_PER_FRAME;
        let mut snd_done = 0u64;
        let mut audio_sample_acc = 0usize;
        let total_lines_usize = TOTAL_LINES as usize;

        let (main_start, main_end) =
            crate::frame::bounds(self.main_cpu.cycles(), main_slice * TOTAL_LINES);
        if main_start >= 0 && self.irq_enable {
            self.main_cpu.nmi();
        }

        for line in 0..TOTAL_LINES {
            // 1. Main Z80 slice
            let main_target = if line + 1 == TOTAL_LINES {
                main_end
            } else {
                crate::frame::at(main_start, (line + 1) * main_slice)
            };
            {
                let mut bus = MainBus {
                    variant: self.variant,
                    rom: &self.rom_main,
                    ram: &mut self.main_ram,
                    vram: &mut self.vram,
                    objram: &mut self.objram,
                    shared: &mut self.shared,
                    irq_enable: &mut self.irq_enable,
                    bg_blue: &mut self.bg_blue,
                    stars_enable: &mut self.stars_enable,
                    star_origin: &mut self.star_origin,
                    flip_x: &mut self.flip_x,
                    flip_y: &mut self.flip_y,
                };
                crate::trace::run_z80(&mut self.main_cpu, &mut bus, main_target);
            }

            // 2. Sound Z80 slice (exact Bresenham over 29,531 cycles/frame)
            sound_budget_acc += SOUND_CYCLES_PER_FRAME;
            let snd_slice = sound_budget_acc / TOTAL_LINES;
            sound_budget_acc %= TOTAL_LINES;

            snd_done += snd_slice;
            let snd_target = snd_frame_start + snd_done;
            {
                let mut sbus = SoundBus {
                    is_frogger: !self.variant.uses_two_ay_sound(),
                    rom: &self.rom_sound,
                    ram: &mut self.sound_ram,
                    shared: &mut self.shared,
                    amp: &mut self.amp,
                    ay0: &mut self.ay0,
                    ay1: &mut self.ay1,
                    ay0_addr: &mut self.ay0_addr,
                    ay1_addr: &mut self.ay1_addr,
                };
                self.sound_cpu.run(&mut sbus, snd_target);
            }

            // 3. Step AY-3-8910 audio proportionally per scanline
            audio_sample_acc += GALAXIAN_SAMPLES_PER_FRAME;
            let samples_now = audio_sample_acc / total_lines_usize;
            audio_sample_acc %= total_lines_usize;
            self.step_audio_samples(samples_now);
        }

        // Advance Scramble starfield origin and 555 blink timer (~42 frames per state)
        if !self.variant.is_frogger() {
            if self.flip_x {
                self.star_origin = (self.star_origin + 1) % STAR_RNG_PERIOD;
            } else {
                self.star_origin = (self.star_origin + STAR_RNG_PERIOD - 1) % STAR_RNG_PERIOD;
            }
            self.stars_blink_frames += 1;
            if self.stars_blink_frames >= 42 {
                self.stars_blink_frames = 0;
                self.stars_blink_state = self.stars_blink_state.wrapping_add(1);
            }
        }

        if render_video {
            let is_frogger = self.variant.is_frogger();
            let bg_fill = if !is_frogger && self.bg_blue {
                [0x00, 0x00, 0x56, 0xFF]
            } else {
                [0, 0, 0, 0xFF]
            };
            let blink_mask = match self.stars_blink_state & 3 {
                0 => 0x04,
                1 => 0x08,
                2 => 0x10,
                _ => 0x20,
            };
            let stars = if is_frogger {
                None
            } else {
                Some((&self.star_table, self.stars_enable, self.star_origin, blink_mask))
            };
            render_galaxian_frame(
                &mut self.fb,
                &self.vram,
                &self.objram,
                &self.tiles,
                &self.sprites,
                &self.palette,
                stars,
                bg_fill,
                is_frogger,
                self.variant.has_frogger_adjust(),
                is_frogger,
                if is_frogger { BulletMode::None } else { BulletMode::Scramble },
                self.flip_x,
                self.flip_y,
            );
        }

        if render_audio {
            self.mixer.begin_frame(self.scratch_mono.len());
            self.mixer.mix_mono(&self.scratch_mono, DOUBLE);
            let _ = self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.sound_cpu = crate::z80::power_on();
        self.main_ram.fill(0);
        self.vram.fill(0);
        self.objram.fill(0);
        self.sound_ram.fill(0);
        self.shared.reset();
        self.ay0 = Ym2149::ay38910();
        self.ay1 = Ym2149::ay38910();
        self.ay0_addr = 0;
        self.ay1_addr = 0;
        self.irq_enable = false;
        self.bg_blue = false;
        self.stars_enable = false;
        self.star_origin = 0;
        self.stars_blink_frames = 0;
        self.stars_blink_state = 0;
        self.flip_x = false;
        self.flip_y = false;
        self.ay_clock_accum = 0;
        self.amp.reset();
        self.dc_prev_in = 0.0;
        self.dc_prev_out = 0.0;
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        if self.variant.is_frogger() { 60 } else { 180 }
    }

    fn state(&mut self, io: &mut StateIo) {
        self.main_cpu.state(io);
        self.sound_cpu.state(io);
        self.main_ram.state(io);
        self.vram.state(io);
        self.objram.state(io);
        self.sound_ram.state(io);
        self.shared.state(io);
        self.ay0.state(io);
        self.ay1.state(io);
        self.ay0_addr.state(io);
        self.ay1_addr.state(io);
        self.irq_enable.state(io);
        self.bg_blue.state(io);
        self.stars_enable.state(io);
        self.star_origin.state(io);
        self.stars_blink_frames.state(io);
        self.stars_blink_state.state(io);
        self.flip_x.state(io);
        self.flip_y.state(io);
        self.ay_clock_accum.state(io);
        self.dc_prev_in.state(io);
        self.dc_prev_out.state(io);
        self.amp.state(io);
        self.mixer.state(io);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main_ram)
    }
}
