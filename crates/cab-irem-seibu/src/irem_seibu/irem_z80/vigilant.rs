//! Irem M75 / M77 (`vigilant`, `kikcubic`, `buccanrs`, `bowmen`) arcade board driver.
//!
//! Hardware modeled from MAME `mame0289` (`vigilant.cpp`, `m72_a.cpp`, `m72_a.h`,
//! `iremipt.h`, BSD-3-Clause):
//! - Main Z80 CPU (`3.579545 MHz` on Vigilante/Kickle Cubicle, `5.0688 MHz` on Buccaneers,
//!   `5.0 MHz` + MC68705R3 decryption MCU on Captain X, `6.0 MHz` on Bowmen);
//! - Secondary Z80 sound CPU in IM 0 with `RST 18H` (sound latch) / `RST 28H` (FM timer)
//!   priority-encoded `rst_neg_buffer` and 2-scanline NMI driving an 8-bit R2R PCM DAC;
//! - Yamaha YM2151 OPM FM synth (`vigilant`, `kikcubic`) or dual Yamaha YM2203 OPN
//!   (`buccanrs`, `captainx`, `bowmen`);
//! - 4bpp foreground tilemap with split-priority masking, 4bpp 16x16 multi-height sprites,
//!   4bpp 512x256 multi-page parallax rear background bitmap, and KNA91H014 RGB555 palette RAM.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, YM2151, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m6805::{Bus as M6805Bus, Cpu as M6805Cpu, Model as M6805Model, port as m6805_port};
use forge_state::{StateIo, Stateful, state_enum};
use forge_ym2151::Ym2151;
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "irem_vigilant";

const TOTAL_SCANLINES: u32 = 284;
const VISIBLE_SCANLINES: u32 = 256;

/// Hardware sub-variant within the Vigilante board family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VigilantVariant {
    Vigilant,
    Kikcubic,
    Buccanrs,
    Buccanrsa,
    Captainx,
    Bowmen,
}

state_enum!(VigilantVariant { Vigilant, Kikcubic, Buccanrs, Buccanrsa, Captainx, Bowmen });

impl VigilantVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "kikcubic" | "kikcubicb" => Self::Kikcubic,
            "buccanrs" | "buccanrsb" => Self::Buccanrs,
            "buccanrsa" => Self::Buccanrsa,
            "captainx" => Self::Captainx,
            "bowmen" => Self::Bowmen,
            _ => Self::Vigilant,
        }
    }

    const fn uses_ym2203(self) -> bool {
        matches!(self, Self::Buccanrs | Self::Buccanrsa | Self::Captainx | Self::Bowmen)
    }

    const fn main_clock_hz(self) -> u64 {
        match self {
            Self::Vigilant | Self::Kikcubic => 3_579_545,
            Self::Buccanrs | Self::Buccanrsa => 5_068_800,
            Self::Captainx => 5_000_000,
            Self::Bowmen => 6_000_000,
        }
    }

    const fn sound_clock_hz(self) -> u64 {
        match self {
            Self::Vigilant | Self::Kikcubic => 3_579_545,
            Self::Buccanrs | Self::Buccanrsa | Self::Captainx => 18_432_000 / 6,
            Self::Bowmen => 18_000_000 / 3,
        }
    }

    /// Pixel clock and pixels a line (`vigilant.cpp` `set_raw`; 284 lines).
    const fn pixel_clock_htotal(self) -> (u64, u64) {
        match self {
            Self::Kikcubic => (8_000_000, 512),
            Self::Bowmen => (6_000_000, 384),
            _ => (6_144_000, 384),
        }
    }

    const fn fm_clock_hz(self) -> u64 {
        match self {
            Self::Vigilant | Self::Kikcubic => 3_579_545,
            Self::Buccanrs | Self::Buccanrsa | Self::Captainx => 18_432_000 / 6,
            Self::Bowmen => 18_000_000 / 6,
        }
    }

    const fn vis_min_x(self) -> i32 {
        match self {
            Self::Kikcubic => 64,
            _ => 128,
        }
    }

    const fn width(self) -> u32 {
        match self {
            Self::Kikcubic => 384,
            _ => 256,
        }
    }

    const fn rear_pages(self) -> usize {
        match self {
            Self::Kikcubic => 0,
            Self::Bowmen => 16,
            _ => 4,
        }
    }
}

/// Decoded 4bpp tile/sprite bitmap sheet (`0..=15` pen index per pixel).
#[derive(Clone, Debug)]
struct GfxSheet4 {
    tile_w: usize,
    tile_h: usize,
    count: usize,
    pixels: Vec<u8>,
}

impl GfxSheet4 {
    #[inline]
    fn pixel(&self, code: usize, x: usize, y: usize) -> u8 {
        if self.count == 0 {
            return 0;
        }
        let tile = code % self.count;
        self.pixels[(tile * self.tile_h + y) * self.tile_w + x]
    }
}

/// Decodes Vigilante 8x8 4bpp text/foreground characters (`text_layout`).
fn decode_chars(data: &[u8]) -> GfxSheet4 {
    let half = data.len() / 2;
    let count = half / 16;
    let mut pixels = vec![0u8; count * 64];
    for tile in 0..count {
        let base = tile * 16;
        for y in 0..8 {
            for col in 0..2 {
                let off = base + col * 8 + y;
                let lo = data[off];
                let hi = data[half + off];
                for x4 in 0..4 {
                    let s_hi = 7 - x4;
                    let s_lo = 3 - x4;
                    let pen = (((hi >> s_hi) & 1) << 3)
                        | (((hi >> s_lo) & 1) << 2)
                        | (((lo >> s_hi) & 1) << 1)
                        | ((lo >> s_lo) & 1);
                    pixels[tile * 64 + y * 8 + col * 4 + x4] = pen;
                }
            }
        }
    }
    GfxSheet4 { tile_w: 8, tile_h: 8, count, pixels }
}

/// Decodes Vigilante 16x16 4bpp sprites (`sprite_layout` / `sprite_layout_buccanrs`).
fn decode_sprites(data: &[u8], reversed_nibble_x: bool) -> GfxSheet4 {
    let half = data.len() / 2;
    let count = half / 64;
    let mut pixels = vec![0u8; count * 256];
    for tile in 0..count {
        let base = tile * 64;
        for y in 0..16 {
            for col in 0..4 {
                let off = base + col * 16 + y;
                let lo = data[off];
                let hi = data[half + off];
                for x4 in 0..4 {
                    let (s_hi, s_lo) =
                        if reversed_nibble_x { (4 + x4, x4) } else { (7 - x4, 3 - x4) };
                    let pen = (((hi >> s_hi) & 1) << 3)
                        | (((hi >> s_lo) & 1) << 2)
                        | (((lo >> s_hi) & 1) << 1)
                        | ((lo >> s_lo) & 1);
                    pixels[tile * 256 + y * 16 + col * 4 + x4] = pen;
                }
            }
        }
    }
    GfxSheet4 { tile_w: 16, tile_h: 16, count, pixels }
}

/// Decodes the multi-page 512x256 rear background bitmap (`back_layout` / `buccaneer_back_layout`).
fn decode_rear_bg(data: &[u8], pages: usize, reversed_planes: bool) -> Vec<u8> {
    if pages == 0 {
        return Vec::new();
    }
    let bg_w = 512 * pages;
    let mut bitmap = vec![0u8; bg_w * 256];
    let mut strip = 0usize;
    for page in 0..pages {
        for row in 0..256 {
            for col in (0..512).step_by(32) {
                let base = strip * 16;
                for k in 0..16 {
                    let b = data.get(base + k).copied().unwrap_or(0);
                    // Even pixel (x = 2*k) uses MAME xoffset +1 -> bits 6,4,2,0.
                    // Odd pixel (x = 2*k+1) uses MAME xoffset +0 -> bits 7,5,3,1.
                    let p_even = if reversed_planes {
                        ((b & 1) << 3)
                            | (((b >> 2) & 1) << 2)
                            | (((b >> 4) & 1) << 1)
                            | ((b >> 6) & 1)
                    } else {
                        (((b >> 6) & 1) << 3)
                            | (((b >> 4) & 1) << 2)
                            | (((b >> 2) & 1) << 1)
                            | (b & 1)
                    };
                    let p_odd = if reversed_planes {
                        (((b >> 1) & 1) << 3)
                            | (((b >> 3) & 1) << 2)
                            | (((b >> 5) & 1) << 1)
                            | ((b >> 7) & 1)
                    } else {
                        (((b >> 7) & 1) << 3)
                            | (((b >> 5) & 1) << 2)
                            | (((b >> 3) & 1) << 1)
                            | ((b >> 1) & 1)
                    };
                    let x0 = page * 512 + col + k * 2;
                    bitmap[row * bg_w + x0] = p_even;
                    bitmap[row * bg_w + x0 + 1] = p_odd;
                }
                strip += 1;
            }
        }
    }
    bitmap
}

#[inline]
fn expand_5bit(v: u8) -> u8 {
    let v5 = v & 0x1F;
    (v5 << 3) | (v5 >> 2)
}

/// Swaps the interleaved 64 KiB halves of Vigilante / Buccaneers 128 KiB sprite ROMs.
fn swap_vigilant_sprite_rom_halves(buf: &mut [u8]) {
    if buf.len() >= 0x80000 {
        let mut tmp = vec![0u8; 0x10000];
        tmp.copy_from_slice(&buf[0x10000..0x20000]);
        buf.copy_within(0x20000..0x30000, 0x10000);
        buf[0x20000..0x30000].copy_from_slice(&tmp);

        tmp.copy_from_slice(&buf[0x50000..0x60000]);
        buf.copy_within(0x60000..0x70000, 0x50000);
        buf[0x60000..0x70000].copy_from_slice(&tmp);
    }
}

/// Captain X MC68705R3 decryption MCU bus.
struct CaptainxMcuBus<'a> {
    mcu_rom: &'a [u8],
    decryption_ram: &'a mut [u8; 0x800],
    porta: &'a mut u8,
    portb: &'a mut u8,
    portc: &'a mut u8,
    main_halted: &'a mut bool,
}

impl M6805Bus for CaptainxMcuBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.mcu_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
    }

    fn write_port(&mut self, port: u8, value: u8, _ddr: u8, _at: u64) {
        match port {
            m6805_port::A => *self.porta = value,
            m6805_port::B => {
                if (*self.portb & 0x02) != 0 && (value & 0x02) == 0 {
                    let addr = (usize::from(value & 0x70) << 4) | usize::from(*self.porta);
                    self.decryption_ram[addr & 0x7FF] = *self.portc;
                }
                *self.main_halted = (value & 0x01) == 0;
                *self.portb = value;
            }
            m6805_port::C => *self.portc = value,
            _ => {}
        }
    }
}

/// Irem Vigilante / Kickle Cubicle / Buccaneers / Bowmen arcade board driver.
pub struct VigilantDriver {
    desc: &'static RomSetDesc,
    variant: VigilantVariant,
    main_cpu: Z80Cpu,
    sound_cpu: Z80Cpu,
    main_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    sample_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    mcu: M6805Cpu,
    decryption_ram: [u8; 0x800],
    mcu_porta: u8,
    mcu_portb: u8,
    mcu_portc: u8,
    main_halted: bool,
    work_ram: [u8; 0x2000],
    video_ram: [u8; 0x1000],
    sprite_ram: [u8; 0x0100],
    palette_ram: [u8; 0x0800],
    sound_ram: [u8; 0x1000],
    palette: [[u8; 4]; 512],
    chars_gfx: GfxSheet4,
    sprites_gfx: GfxSheet4,
    rear_bg: Vec<u8>,
    rom_bank: u8,
    horiz_scroll_low: u8,
    horiz_scroll_high: u16,
    rear_horiz_scroll_low: u8,
    rear_horiz_scroll_high: u16,
    rear_color: u8,
    rear_disable: bool,
    main_vblank_irq: bool,
    soundlatch: u8,
    soundlatch_pending: bool,
    sample_addr: u16,
    dac_level: u8,
    dac_dc_prev_in: f32,
    dac_dc_prev_out: f32,
    ym2151: Ym2151,
    ym2203_1: Ym2203,
    ym2203_2: Ym2203,
    fm_cycle_acc: u64,
    frame_sample_frac: u64,
    stereo_buf: Vec<i16>,
    mixer: AudioMixer,
    config: DriverConfig,
    fb: Framebuffer,
}

struct MainBus<'a> {
    variant: VigilantVariant,
    main_rom: &'a [u8],
    decryption_ram: &'a [u8; 0x800],
    work_ram: &'a mut [u8; 0x2000],
    video_ram: &'a mut [u8; 0x1000],
    sprite_ram: &'a mut [u8; 0x0100],
    palette_ram: &'a mut [u8; 0x0800],
    palette: &'a mut [[u8; 4]; 512],
    rom_bank: &'a mut u8,
    horiz_scroll_low: &'a mut u8,
    horiz_scroll_high: &'a mut u16,
    rear_horiz_scroll_low: &'a mut u8,
    rear_horiz_scroll_high: &'a mut u16,
    rear_color: &'a mut u8,
    rear_disable: &'a mut bool,
    soundlatch: &'a mut u8,
    soundlatch_pending: &'a mut bool,
    vblank_irq: &'a mut bool,
    ports: [u8; 5],
}

impl MainBus<'_> {
    fn write_paletteram(&mut self, offset: usize, data: u8) {
        self.palette_ram[offset] = data;
        let bank = offset & 0x400;
        let idx = offset & 0xFF;
        let r = expand_5bit(self.palette_ram[bank + idx]);
        let g = expand_5bit(self.palette_ram[bank + idx + 0x100]);
        let b = expand_5bit(self.palette_ram[bank + idx + 0x200]);
        self.palette[(bank >> 2) + idx] = [r, g, b, 0xFF];
    }
}

impl Z80Bus for MainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x7FFF => {
                if self.variant == VigilantVariant::Captainx {
                    let raw = self.main_rom.get(a).copied().unwrap_or(0xFF);
                    let dec_addr = (if (addr & 1) != 0 { 0x100 } else { 0 }) | usize::from(raw);
                    self.decryption_ram[dec_addr] ^ 0xFF
                } else {
                    self.main_rom.get(a).copied().unwrap_or(0xFF)
                }
            }
            0x8000..=0xBFFF => {
                let bank_off = 0x10000 + usize::from(*self.rom_bank & 0x07) * 0x4000 + (a - 0x8000);
                self.main_rom.get(bank_off).copied().unwrap_or(0xFF)
            }
            0xC000..=0xC0FF if self.variant == VigilantVariant::Kikcubic => {
                self.sprite_ram[a - 0xC000]
            }
            0xC020..=0xC0DF if self.variant != VigilantVariant::Kikcubic => {
                self.sprite_ram[a - 0xC020]
            }
            0xC800..=0xCAFF if self.variant == VigilantVariant::Kikcubic => {
                self.palette_ram[a - 0xC800]
            }
            0xC800..=0xCFFF if self.variant != VigilantVariant::Kikcubic => {
                self.palette_ram[a - 0xC800]
            }
            0xD000..=0xDFFF => self.video_ram[a - 0xD000],
            0xE000..=0xEFFF => self.work_ram[a - 0xE000],
            0xF000..=0xFFFF if self.variant == VigilantVariant::Kikcubic => {
                self.work_ram[a - 0xE000]
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        let a = usize::from(addr);
        match addr {
            0xC000..=0xC0FF if self.variant == VigilantVariant::Kikcubic => {
                self.sprite_ram[a - 0xC000] = val;
            }
            0xC020..=0xC0DF if self.variant != VigilantVariant::Kikcubic => {
                self.sprite_ram[a - 0xC020] = val;
            }
            0xC800..=0xCAFF if self.variant == VigilantVariant::Kikcubic => {
                self.write_paletteram(a - 0xC800, val);
            }
            0xC800..=0xCFFF if self.variant != VigilantVariant::Kikcubic => {
                self.write_paletteram(a - 0xC800, val);
            }
            0xD000..=0xDFFF => self.video_ram[a - 0xD000] = val,
            0xE000..=0xEFFF => self.work_ram[a - 0xE000] = val,
            0xF000..=0xFFFF if self.variant == VigilantVariant::Kikcubic => {
                self.work_ram[a - 0xE000] = val;
            }
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        match self.variant {
            VigilantVariant::Kikcubic => match p {
                0x00 => self.ports[3], // DSW1
                0x01 => self.ports[4], // DSW2
                0x02 => self.ports[0], // IN0
                0x03 => self.ports[1], // IN1
                0x04 => self.ports[2], // IN2
                _ => 0xFF,
            },
            VigilantVariant::Bowmen => match p {
                0x00 => self.ports[0],
                0x01 => self.ports[1],
                0x02 => self.ports[2],
                0x03 => self.ports[4], // DSW2
                0x04 => self.ports[3], // DSW1
                _ => 0xFF,
            },
            _ => match p {
                0x00..=0x04 => self.ports[usize::from(p)],
                _ => 0xFF,
            },
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        match self.variant {
            VigilantVariant::Kikcubic => match p {
                0x04 => *self.rom_bank = val & 0x07,
                0x06 => {
                    *self.soundlatch = val;
                    *self.soundlatch_pending = true;
                }
                _ => {}
            },
            VigilantVariant::Bowmen => match p {
                0x00 => {
                    *self.soundlatch = val;
                    *self.soundlatch_pending = true;
                }
                0x04 => *self.rom_bank = val & 0x07,
                0x12 => *self.rear_horiz_scroll_low = val,
                0x13 => *self.rear_horiz_scroll_high = u16::from(val & 0x1F) * 256,
                0x14 => {
                    *self.rear_disable = (val & 0x40) != 0;
                    *self.rear_color = val & 0x0F;
                }
                _ => {}
            },
            _ => match p {
                0x00 => {
                    *self.soundlatch = val;
                    *self.soundlatch_pending = true;
                }
                0x04 => *self.rom_bank = val & 0x07,
                0x80 => *self.horiz_scroll_low = val,
                0x81 => *self.horiz_scroll_high = u16::from(val) * 256,
                0x82 => *self.rear_horiz_scroll_low = val,
                0x83 => *self.rear_horiz_scroll_high = u16::from(val & 0x07) * 256,
                0x84 => {
                    *self.rear_disable = (val & 0x40) != 0;
                    *self.rear_color = val & 0x0D;
                }
                _ => {}
            },
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.vblank_irq
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if *self.vblank_irq { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.vblank_irq = false;
        0xFF
    }
}

struct SoundBus<'a> {
    uses_ym2203: bool,
    sound_rom: &'a [u8],
    sound_ram: &'a mut [u8; 0x1000],
    sample_rom: &'a [u8],
    soundlatch: u8,
    soundlatch_pending: &'a mut bool,
    sample_addr: &'a mut u16,
    dac_level: &'a mut u8,
    ym2151: &'a mut Ym2151,
    ym2203_1: &'a mut Ym2203,
    ym2203_2: &'a mut Ym2203,
}

impl SoundBus<'_> {
    #[inline]
    fn rst_vector(&self) -> u8 {
        let mut vec = 0xFFu8;
        if *self.soundlatch_pending {
            vec &= !0x20; // RST 18H (0xDF)
        }
        let fm_irq = if self.uses_ym2203 { self.ym2203_1.irq() } else { self.ym2151.irq() };
        if fm_irq {
            vec &= !0x10; // RST 28H (0xEF); simultaneous = 0xCF (RST 08H)
        }
        vec
    }
}

impl Z80Bus for SoundBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        if addr < 0xF000 {
            self.sound_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
        } else {
            self.sound_ram[usize::from(addr - 0xF000)]
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        if addr >= 0xF000 {
            self.sound_ram[usize::from(addr - 0xF000)] = val;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        match p {
            0x00..=0x01 => {
                if self.uses_ym2203 {
                    self.ym2203_1.read_port(p)
                } else {
                    self.ym2151.read_port(p)
                }
            }
            0x02..=0x03 if self.uses_ym2203 => self.ym2203_2.read_port(p),
            0x80 | 0x81 => self.soundlatch,
            0x84 => {
                if self.sample_rom.is_empty() {
                    0x00
                } else {
                    self.sample_rom[usize::from(*self.sample_addr) % self.sample_rom.len()]
                }
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        match p {
            0x00..=0x01 => {
                if self.uses_ym2203 {
                    self.ym2203_1.write_port(p, val);
                } else {
                    self.ym2151.write_port(p, val);
                }
            }
            0x02..=0x03 if self.uses_ym2203 => self.ym2203_2.write_port(p, val),
            0x80 => *self.sample_addr = (*self.sample_addr & 0xFF00) | u16::from(val),
            0x81 => *self.sample_addr = (*self.sample_addr & 0x00FF) | (u16::from(val) << 8),
            0x82 => {
                *self.dac_level = val;
                *self.sample_addr = self.sample_addr.wrapping_add(1);
            }
            0x83 => *self.soundlatch_pending = false,
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.rst_vector() != 0xFF
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.rst_vector() != 0xFF { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.rst_vector()
    }
}

impl VigilantDriver {
    fn build_ports(&self, input: &FrameInput) -> [u8; 5] {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut in1 = 0xFFu8;
        if p1.has(ArcadePad::RIGHT) {
            in1 &= !0x01;
        }
        if p1.has(ArcadePad::LEFT) {
            in1 &= !0x02;
        }
        if p1.has(ArcadePad::DOWN) {
            in1 &= !0x04;
        }
        if p1.has(ArcadePad::UP) {
            in1 &= !0x08;
        }
        if p1.has(ArcadePad::BTN2) {
            in1 &= !0x20;
        }
        if self.variant == VigilantVariant::Bowmen && p1.has(ArcadePad::BTN3) {
            in1 &= !0x40;
        }
        if p1.has(ArcadePad::BTN1) {
            in1 &= !0x80;
        }

        let mut in2 = 0xFFu8;
        if p2.has(ArcadePad::RIGHT) {
            in2 &= !0x01;
        }
        if p2.has(ArcadePad::LEFT) {
            in2 &= !0x02;
        }
        if p2.has(ArcadePad::DOWN) {
            in2 &= !0x04;
        }
        if p2.has(ArcadePad::UP) {
            in2 &= !0x08;
        }
        if p2.has(ArcadePad::COIN) && self.variant != VigilantVariant::Kikcubic {
            in2 &= !0x10;
        }
        if p2.has(ArcadePad::BTN2) {
            in2 &= !0x20;
        }
        if self.variant == VigilantVariant::Bowmen && p2.has(ArcadePad::BTN3) {
            in2 &= !0x40;
        }
        if p2.has(ArcadePad::BTN1) {
            in2 &= !0x80;
        }

        let (p0, p1_out, p2_out, default_dsw1, default_dsw2) = match self.variant {
            VigilantVariant::Kikcubic => {
                let mut sys = 0xFFu8;
                if p1.has(ArcadePad::START) {
                    sys &= !0x01;
                }
                if p2.has(ArcadePad::START) {
                    sys &= !0x02;
                }
                if p1.has(ArcadePad::COIN) {
                    sys &= !0x10;
                }
                if p2.has(ArcadePad::COIN) {
                    sys &= !0x20;
                }
                if p1.has(ArcadePad::SERVICE) {
                    sys &= !0x40;
                }
                // DSW2 default: upright (bit1=0), demo sounds ON (bit3=0), level select ON (bit5=0)
                (in1, sys, in2, 0xFF, 0xD5)
            }
            VigilantVariant::Buccanrs | VigilantVariant::Captainx | VigilantVariant::Bowmen => {
                let mut sys = 0xFFu8;
                if p1.has(ArcadePad::COIN) {
                    sys &= !0x10;
                }
                if p2.has(ArcadePad::START) {
                    sys &= !0x40;
                }
                if p1.has(ArcadePad::START) {
                    sys &= !0x80;
                }
                if input.service_active || p1.has(ArcadePad::TEST) {
                    sys &= !0x01;
                }
                let (d1, d2) = if self.variant == VigilantVariant::Bowmen {
                    (0xFF, 0xFF)
                } else {
                    (0xFF, 0x7F) // Allow continue Yes (bit7=0)
                };
                (sys, in1, in2, d1, d2)
            }
            VigilantVariant::Vigilant | VigilantVariant::Buccanrsa => {
                let mut sys = 0xFFu8;
                if p1.has(ArcadePad::START) {
                    sys &= !0x01;
                }
                if p2.has(ArcadePad::START) {
                    sys &= !0x02;
                }
                if p1.has(ArcadePad::SERVICE) {
                    sys &= !0x04;
                }
                if p1.has(ArcadePad::COIN) {
                    sys &= !0x08;
                }
                let d2 = if self.variant == VigilantVariant::Buccanrsa { 0x7F } else { 0xFD };
                (sys, in1, in2, 0xFF, d2)
            }
        };

        let mut dsw1 = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            default_dsw1
        };
        let mut dsw2 = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            default_dsw2
        };

        if self.config.free_play
            && matches!(self.variant, VigilantVariant::Vigilant | VigilantVariant::Kikcubic)
        {
            dsw1 &= 0x0F;
        }
        match self.config.difficulty {
            Difficulty::Hard | Difficulty::Hardest => match self.variant {
                VigilantVariant::Vigilant => dsw1 &= !0x04,
                VigilantVariant::Kikcubic => dsw1 = (dsw1 & !0x03) | 0x01,
                _ => {}
            },
            _ => {}
        }
        if (input.service_active || p1.has(ArcadePad::TEST))
            && self.variant == VigilantVariant::Kikcubic
        {
            dsw2 &= !0x80;
        }

        [p0, p1_out, p2_out, dsw1, dsw2]
    }

    fn rear_palette(&self) -> [[u8; 4]; 32] {
        let mut out = [[0, 0, 0, 0xFF]; 32];
        let base = 0x400 + 16 * usize::from(self.rear_color);
        for i in 0..16 {
            let idx0 = (base + i) & 0x7FF;
            let r0 = expand_5bit(self.palette_ram[idx0]);
            let g0 = expand_5bit(self.palette_ram[(idx0 + 0x100) & 0x7FF]);
            let b0 = expand_5bit(self.palette_ram[(idx0 + 0x200) & 0x7FF]);
            out[i] = [r0, g0, b0, 0xFF];

            let idx1 = (base + 32 + i) & 0x7FF;
            let r1 = expand_5bit(self.palette_ram[idx1]);
            let g1 = expand_5bit(self.palette_ram[(idx1 + 0x100) & 0x7FF]);
            let b1 = expand_5bit(self.palette_ram[(idx1 + 0x200) & 0x7FF]);
            out[16 + i] = [r1, g1, b1, 0xFF];
        }
        out
    }

    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);
        let width = self.variant.width() as i32;
        let min_x = self.variant.vis_min_x();

        match self.variant {
            VigilantVariant::Kikcubic => {
                for fb_y in 0..256i32 {
                    let row = (fb_y >> 3) as usize;
                    let py = (fb_y & 7) as usize;
                    for fb_x in 0..width {
                        let sx = min_x + fb_x;
                        let col = ((sx >> 3) & 63) as usize;
                        let offs = (row * 64 + col) * 2;
                        let attr = self.video_ram[offs + 1];
                        let color = usize::from((attr & 0xF0) >> 4);
                        let code =
                            usize::from(self.video_ram[offs]) | (usize::from(attr & 0x0F) << 8);
                        let pen = self.chars_gfx.pixel(code, (sx & 7) as usize, py);
                        self.fb.put_pixel_prio(
                            fb_x,
                            fb_y,
                            self.palette[color * 16 + usize::from(pen)],
                            0,
                        );
                    }
                }
                self.draw_sprites(min_x, width, 0);
            }
            VigilantVariant::Bowmen => {
                if !self.rear_disable {
                    self.draw_rear_background(min_x, width, 0, 0x179, true);
                }
                self.draw_bowmen_foreground(min_x, width, self.rear_disable);
                self.draw_sprites(min_x, width, 0);
            }
            _ => {
                if !self.rear_disable {
                    self.draw_rear_background(min_x, width, 48, 0x17A, false);
                }
                self.draw_vigilant_foreground(min_x, width, false, self.rear_disable);
                self.draw_sprites(min_x, width, 48);
                self.draw_vigilant_foreground(min_x, width, true, false);
            }
        }
    }

    fn draw_rear_background(
        &mut self,
        min_x: i32,
        width: i32,
        min_y: i32,
        x_base: i32,
        bowmen: bool,
    ) {
        let pages = self.variant.rear_pages();
        if pages == 0 || self.rear_bg.is_empty() {
            return;
        }
        let bg_w = (512 * pages) as i32;
        let rear_pal = self.rear_palette();
        let scrollx = x_base + 128
            - (i32::from(self.rear_horiz_scroll_low) + i32::from(self.rear_horiz_scroll_high));

        for y in min_y..256i32 {
            let pal_base = if bowmen || y < 128 { 0 } else { 16 };
            let row_off = (y as usize) * (bg_w as usize);
            for fb_x in 0..width {
                let sx = min_x + fb_x;
                let src_x = (sx - scrollx).rem_euclid(bg_w) as usize;
                let pen = usize::from(self.rear_bg[row_off + src_x]);
                self.fb.put_pixel_prio(fb_x, y, rear_pal[pal_base + pen], 0);
            }
        }
    }

    fn draw_vigilant_foreground(&mut self, min_x: i32, width: i32, priority: bool, opaque: bool) {
        let hscroll = i32::from(self.horiz_scroll_low) + i32::from(self.horiz_scroll_high);
        let y_start = if priority { 48 } else { 0 };
        for fb_y in y_start..256i32 {
            let row = (fb_y >> 3) as usize;
            let py = (fb_y & 7) as usize;
            let row_scroll = if fb_y >= 48 { hscroll } else { 0 };
            for fb_x in 0..width {
                let sx = min_x + fb_x;
                let mx = (sx + row_scroll) & 0x1FF;
                let col = (mx >> 3) as usize;
                let offs = (row * 64 + col) * 2;
                let attr = self.video_ram[offs + 1];
                let color = usize::from(attr & 0x0F);
                if priority && (color & 0x0C) != 0x0C {
                    continue;
                }
                let code = usize::from(self.video_ram[offs]) | (usize::from(attr & 0xF0) << 4);
                let pen = self.chars_gfx.pixel(code, (mx & 7) as usize, py);
                if priority {
                    // transmask 0x00FF -> pens 0..=7 transparent, pens 8..=15 opaque over sprites.
                    if pen < 8 {
                        continue;
                    }
                } else if !opaque && color < 4 && pen == 0 {
                    continue;
                }
                let rgba = self.palette[256 + color * 16 + usize::from(pen)];
                self.fb.put_pixel_prio(fb_x, fb_y, rgba, 0);
            }
        }
    }

    fn draw_bowmen_foreground(&mut self, min_x: i32, width: i32, opaque: bool) {
        for fb_y in 0..256i32 {
            let row = (fb_y >> 3) as usize;
            let py = (fb_y & 7) as usize;
            for fb_x in 0..width {
                let sx = min_x + fb_x;
                let col = ((sx >> 3) & 63) as usize;
                let offs = (row * 64 + col) * 2;
                let attr = self.video_ram[offs + 1];
                let color = usize::from(attr & 0x0F);
                let code = usize::from(self.video_ram[offs]) | (usize::from(attr & 0xF0) << 4);
                let pen = self.chars_gfx.pixel(code, (sx & 7) as usize, py);
                if !opaque && pen == 0 {
                    continue;
                }
                let rgba = self.palette[256 + color * 16 + usize::from(pen)];
                self.fb.put_pixel_prio(fb_x, fb_y, rgba, 0);
            }
        }
    }

    fn draw_sprites(&mut self, min_x: i32, width: i32, min_y: i32) {
        let spr_bytes = if self.variant == VigilantVariant::Kikcubic { 0x100 } else { 0xC0 };
        let mut offs = 0usize;
        while offs < spr_bytes {
            let attr5 = self.sprite_ram[offs + 5];
            let mut code = i32::from(self.sprite_ram[offs + 4]) | (i32::from(attr5 & 0x0F) << 8);
            let color = usize::from(self.sprite_ram[offs] & 0x0F);
            let sx = i32::from(self.sprite_ram[offs + 6])
                | (i32::from(self.sprite_ram[offs + 7] & 0x01) << 8);
            let mut sy = 256 + 128
                - (i32::from(self.sprite_ram[offs + 2])
                    | (i32::from(self.sprite_ram[offs + 3] & 0x01) << 8));
            let flipx = (attr5 & 0x40) != 0;
            let flipy = (attr5 & 0x80) != 0;
            let h = 1i32 << ((attr5 & 0x30) >> 4);
            sy -= 16 * h;
            code &= !(h - 1);

            for y_part in 0..h {
                let c = (if flipy { code + h - 1 - y_part } else { code + y_part }) as usize;
                let draw_y = sy + 16 * y_part;
                for py in 0..16i32 {
                    let fy = draw_y + py;
                    if fy < min_y || fy >= 256 {
                        continue;
                    }
                    let src_y = if flipy { 15 - py } else { py } as usize;
                    for px in 0..16i32 {
                        let fx = sx + px - min_x;
                        if fx < 0 || fx >= width {
                            continue;
                        }
                        let src_x = if flipx { 15 - px } else { px } as usize;
                        let pen = self.sprites_gfx.pixel(c, src_x, src_y);
                        if pen == 0 {
                            continue;
                        }
                        self.fb.put_pixel_prio(
                            fx,
                            fy,
                            self.palette[color * 16 + usize::from(pen)],
                            0,
                        );
                    }
                }
            }
            offs += 8;
        }
    }

    fn step_fm_samples(&mut self, fm_clocks: u64, render_audio: bool) {
        self.fm_cycle_acc += fm_clocks;
        let uses_ym2203 = self.variant.uses_ym2203();
        let step_clocks = if uses_ym2203 {
            u64::from(self.ym2203_1.clocks_per_sample())
        } else {
            u64::from(forge_ym2151::CLOCKS_PER_SAMPLE)
        };

        while self.fm_cycle_acc >= step_clocks {
            self.fm_cycle_acc -= step_clocks;

            // DC-blocked 8-bit R2R PCM DAC sample.
            let dac_raw = (f32::from(self.dac_level) - 128.0) / 128.0;
            let mut dac_hp = dac_raw - self.dac_dc_prev_in + 0.996 * self.dac_dc_prev_out;
            if dac_hp.abs() < 1.0e-5 && dac_raw == self.dac_dc_prev_in {
                dac_hp = 0.0;
            }
            self.dac_dc_prev_in = dac_raw;
            self.dac_dc_prev_out = dac_hp;
            let dac_route = if uses_ym2203 { 0.35 } else { 0.50 };
            let dac_i32 = (dac_hp * 32_768.0 * dac_route) as i32;

            if uses_ym2203 {
                let (fm, ssg) = (route(0.50, YM2203_FM), route(0.35, YM2203_SSG));
                let s1 = self.ym2203_1.step_sample_mixed(fm, ssg);
                let s2 = self.ym2203_2.step_sample_mixed(fm, ssg);
                if render_audio {
                    let mixed = half(s1 + s2 + dac_i32);
                    self.stereo_buf.push(mixed);
                    self.stereo_buf.push(mixed);
                }
            } else {
                let (fl, fr) = self.ym2151.step_sample();
                if render_audio {
                    for side in [fl, fr] {
                        let fm = (i32::from(side) * route(0.28, YM2151)) >> 8;
                        self.stereo_buf.push(half(fm + dac_i32));
                    }
                }
            }
        }
    }

    fn run_captainx_mcu_boot(&mut self) {
        if self.variant != VigilantVariant::Captainx || self.mcu_rom.is_empty() {
            return;
        }
        // Step MC68705R3 until it populates decryption_ram and releases main Z80 HALT.
        let mut bus = CaptainxMcuBus {
            mcu_rom: &self.mcu_rom,
            decryption_ram: &mut self.decryption_ram,
            porta: &mut self.mcu_porta,
            portb: &mut self.mcu_portb,
            portc: &mut self.mcu_portc,
            main_halted: &mut self.main_halted,
        };
        let limit = self.mcu.cycles().saturating_add(500_000);
        while *bus.main_halted && self.mcu.cycles() < limit {
            self.mcu.step(&mut bus);
        }
    }
}

impl ArcadeDriver for VigilantDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let synth = if self.variant.uses_ym2203() { "2x YM2203" } else { "YM2151" };
        format!("Irem M75/M77 ({:?}): 2x Z80 + {synth} + 8-bit PCM DAC", self.variant)
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let ports = self.build_ports(input);
        let refresh_hz = self.desc.screen.refresh_hz;
        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));

        // Frames start at VBLANK (line 256 of 284), on each CPU's own clock.
        let (pixel_clock, htotal) = self.variant.pixel_clock_htotal();
        let line_den = htotal * u64::from(TOTAL_SCANLINES);
        let main_clock = self.variant.main_clock_hz() * speed_pct / 100;
        let (main_start, main_end) =
            crate::frame::bounds_rate(self.main_cpu.cycles(), main_clock, pixel_clock, line_den);
        let (sound_start, sound_end) = crate::frame::bounds_rate(
            self.sound_cpu.cycles(),
            self.variant.sound_clock_hz(),
            pixel_clock,
            line_den,
        );
        let main_span = main_end as i64 - main_start;
        let sound_span = sound_end as i64 - sound_start;
        let fm_frame_cyc = (self.variant.fm_clock_hz() as f64 / refresh_hz).round() as u64;

        let mut prev_fm = 0u64;
        let uses_ym2203 = self.variant.uses_ym2203();

        self.stereo_buf.clear();

        if main_start >= 0 {
            self.main_vblank_irq = true;
        }
        for l in 0..u64::from(TOTAL_SCANLINES) {
            let sl = (u64::from(VISIBLE_SCANLINES) + l) % u64::from(TOTAL_SCANLINES);

            // 1. Run Main Z80 for one scanline (unless held by Captain X MCU).
            let main_target =
                (main_start + main_span * (l as i64 + 1) / i64::from(TOTAL_SCANLINES)) as u64;
            if !self.main_halted {
                let mut bus = MainBus {
                    variant: self.variant,
                    main_rom: &self.main_rom,
                    decryption_ram: &self.decryption_ram,
                    work_ram: &mut self.work_ram,
                    video_ram: &mut self.video_ram,
                    sprite_ram: &mut self.sprite_ram,
                    palette_ram: &mut self.palette_ram,
                    palette: &mut self.palette,
                    rom_bank: &mut self.rom_bank,
                    horiz_scroll_low: &mut self.horiz_scroll_low,
                    horiz_scroll_high: &mut self.horiz_scroll_high,
                    rear_horiz_scroll_low: &mut self.rear_horiz_scroll_low,
                    rear_horiz_scroll_high: &mut self.rear_horiz_scroll_high,
                    rear_color: &mut self.rear_color,
                    rear_disable: &mut self.rear_disable,
                    soundlatch: &mut self.soundlatch,
                    soundlatch_pending: &mut self.soundlatch_pending,
                    vblank_irq: &mut self.main_vblank_irq,
                    ports,
                };
                crate::trace::run_z80(&mut self.main_cpu, &mut bus, main_target);
            }

            // 2. Pulse sound CPU NMI every 2nd scanline (1, 3, 5, ..., 283) for PCM DAC.
            if (sl & 1) == 1 {
                self.sound_cpu.nmi();
            }

            // 3. Run Sound Z80 for one scanline.
            let sound_target =
                (sound_start + sound_span * (l as i64 + 1) / i64::from(TOTAL_SCANLINES)) as u64;
            {
                let mut sbus = SoundBus {
                    uses_ym2203,
                    sound_rom: &self.sound_rom,
                    sound_ram: &mut self.sound_ram,
                    sample_rom: &self.sample_rom,
                    soundlatch: self.soundlatch,
                    soundlatch_pending: &mut self.soundlatch_pending,
                    sample_addr: &mut self.sample_addr,
                    dac_level: &mut self.dac_level,
                    ym2151: &mut self.ym2151,
                    ym2203_1: &mut self.ym2203_1,
                    ym2203_2: &mut self.ym2203_2,
                };
                self.sound_cpu.run(&mut sbus, sound_target);
            }

            // 4. Advance FM synth & DAC for this scanline.
            let fm_next = fm_frame_cyc * (l + 1) / u64::from(TOTAL_SCANLINES);
            let fm_delta = fm_next - prev_fm;
            prev_fm = fm_next;
            self.step_fm_samples(fm_delta, render_audio);
        }

        if render_video {
            self.render_frame();
        }

        let hz_milli = (refresh_hz * 1000.0).round() as u64;
        self.frame_sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * 1000;
        let out_frames = ((self.frame_sample_frac / hz_milli) as usize).max(1);
        self.frame_sample_frac %= hz_milli;

        self.mixer.begin_frame(out_frames);
        if render_audio && !self.stereo_buf.is_empty() {
            self.mixer.mix_resampled_stereo(&self.stereo_buf, DOUBLE);
        }
        let _ = self.mixer.finish_frame(render_audio);
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.sound_cpu.reset();
        self.work_ram.fill(0);
        self.video_ram.fill(0);
        self.sprite_ram.fill(0);
        self.palette_ram.fill(0);
        self.sound_ram.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.rom_bank = 0;
        self.horiz_scroll_low = 0;
        self.horiz_scroll_high = 0;
        self.rear_horiz_scroll_low = 0;
        self.rear_horiz_scroll_high = 0;
        self.rear_color = 0;
        self.rear_disable = true;
        self.main_vblank_irq = false;
        self.soundlatch = 0;
        self.soundlatch_pending = false;
        self.sample_addr = 0;
        self.dac_level = 0x80;
        self.dac_dc_prev_in = 0.0;
        self.dac_dc_prev_out = 0.0;
        self.ym2151.reset();
        self.ym2203_1.reset();
        self.ym2203_2.reset();
        self.fm_cycle_acc = 0;
        self.frame_sample_frac = 0;
        self.stereo_buf.clear();
        self.mixer.reset();

        if self.variant == VigilantVariant::Captainx {
            self.decryption_ram.fill(0);
            self.mcu_porta = 0;
            self.mcu_portb = 0;
            self.mcu_portc = 0;
            self.main_halted = true;
            let mut mbus = CaptainxMcuBus {
                mcu_rom: &self.mcu_rom,
                decryption_ram: &mut self.decryption_ram,
                porta: &mut self.mcu_porta,
                portb: &mut self.mcu_portb,
                portc: &mut self.mcu_portc,
                main_halted: &mut self.main_halted,
            };
            self.mcu.reset(&mut mbus);
            self.run_captainx_mcu_boot();
        } else {
            self.main_halted = false;
        }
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

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"IVIG", 1, |io, _| {
            self.variant.state(io);
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            self.mcu.state(io);
            self.decryption_ram.state(io);
            self.mcu_porta.state(io);
            self.mcu_portb.state(io);
            self.mcu_portc.state(io);
            self.main_halted.state(io);
            self.work_ram.state(io);
            self.video_ram.state(io);
            self.sprite_ram.state(io);
            self.palette_ram.state(io);
            self.sound_ram.state(io);
            self.rom_bank.state(io);
            self.horiz_scroll_low.state(io);
            self.horiz_scroll_high.state(io);
            self.rear_horiz_scroll_low.state(io);
            self.rear_horiz_scroll_high.state(io);
            self.rear_color.state(io);
            self.rear_disable.state(io);
            self.main_vblank_irq.state(io);
            self.soundlatch.state(io);
            self.soundlatch_pending.state(io);
            self.sample_addr.state(io);
            self.dac_level.state(io);
            self.dac_dc_prev_in.state(io);
            self.dac_dc_prev_out.state(io);
            self.ym2151.state(io);
            self.ym2203_1.state(io);
            self.ym2203_2.state(io);
            self.fm_cycle_acc.state(io);
            self.frame_sample_frac.state(io);
            self.mixer.state(io);

            if io.loading() {
                for bank_bit in [0usize, 0x400] {
                    for idx in 0..256 {
                        let r = expand_5bit(self.palette_ram[bank_bit + idx]);
                        let g = expand_5bit(self.palette_ram[bank_bit + idx + 0x100]);
                        let b = expand_5bit(self.palette_ram[bank_bit + idx + 0x200]);
                        self.palette[(bank_bit >> 2) + idx] = [r, g, b, 0xFF];
                    }
                }
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram[..0x1000])
    }
}

/// Constructs a [`VigilantDriver`] from a loaded ROM set and board configuration.
///
/// # Errors
/// Returns an error if required ROM regions are missing from `rom_set`.
pub fn create(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let sn = rom_set.desc.shortname;
    let variant = VigilantVariant::from_shortname(sn);

    let mut main_rom = rom_set
        .region("maincpu")
        .ok_or_else(|| format!("vigilant '{sn}': missing 'maincpu' region"))?
        .to_vec();
    if sn == "kikcubicb" && main_rom.len() >= 0x30000 {
        main_rom.copy_within(0x20000..0x28000, 0x28000);
    }
    if variant == VigilantVariant::Bowmen {
        for b in &mut main_rom {
            let v = *b;
            // bitswap(v, 2, 5, 0, 7, 6, 1, 4, 3)
            *b = (((v >> 2) & 1) << 7)
                | (((v >> 5) & 1) << 6)
                | ((v & 1) << 5)
                | (((v >> 7) & 1) << 4)
                | (((v >> 6) & 1) << 3)
                | (((v >> 1) & 1) << 2)
                | (((v >> 4) & 1) << 1)
                | ((v >> 3) & 1);
        }
    }

    let sound_rom = rom_set
        .region("soundcpu")
        .ok_or_else(|| format!("vigilant '{sn}': missing 'soundcpu' region"))?
        .to_vec();
    let sample_rom = rom_set.region("m72").unwrap_or(&[]).to_vec();
    let mcu_rom = rom_set.region("mcu").unwrap_or(&[]).to_vec();

    let chars_raw = rom_set
        .region("chars")
        .ok_or_else(|| format!("vigilant '{sn}': missing 'chars' region"))?;
    let mut sprites_raw = rom_set
        .region("sprites")
        .ok_or_else(|| format!("vigilant '{sn}': missing 'sprites' region"))?
        .to_vec();

    if matches!(
        sn,
        "vigilant"
            | "vigilantg"
            | "vigilanto"
            | "vigilanta"
            | "vigilantb"
            | "vigilantc"
            | "vigilantd"
            | "buccanrs"
            | "buccanrsa"
            | "buccanrsb"
            | "captainx"
    ) {
        swap_vigilant_sprite_rom_halves(&mut sprites_raw);
    } else if sn == "kikcubicb" && sprites_raw.len() >= 0x80000 {
        sprites_raw.copy_within(0x00000..0x20000, 0x20000);
        sprites_raw.copy_within(0x40000..0x60000, 0x60000);
    }

    let chars_gfx = decode_chars(chars_raw);
    let reversed_spr_x = matches!(
        variant,
        VigilantVariant::Buccanrs
            | VigilantVariant::Buccanrsa
            | VigilantVariant::Captainx
            | VigilantVariant::Bowmen
    );
    let sprites_gfx = decode_sprites(&sprites_raw, reversed_spr_x);

    let rear_bg = if let Some(bgtiles_raw) = rom_set.region("bgtiles") {
        decode_rear_bg(bgtiles_raw, variant.rear_pages(), reversed_spr_x)
    } else {
        Vec::new()
    };

    let fb = Framebuffer::new(variant.width(), VISIBLE_SCANLINES);
    let mut drv = VigilantDriver {
        desc: rom_set.desc,
        variant,
        main_cpu: crate::z80::power_on(),
        sound_cpu: crate::z80::power_on(),
        main_rom,
        sound_rom,
        sample_rom,
        mcu_rom,
        mcu: M6805Cpu::new(M6805Model::Mc68705R3),
        decryption_ram: [0; 0x800],
        mcu_porta: 0,
        mcu_portb: 0,
        mcu_portc: 0,
        main_halted: false,
        work_ram: [0; 0x2000],
        video_ram: [0; 0x1000],
        sprite_ram: [0; 0x0100],
        palette_ram: [0; 0x0800],
        sound_ram: [0; 0x1000],
        palette: [[0, 0, 0, 0xFF]; 512],
        chars_gfx,
        sprites_gfx,
        rear_bg,
        rom_bank: 0,
        horiz_scroll_low: 0,
        horiz_scroll_high: 0,
        rear_horiz_scroll_low: 0,
        rear_horiz_scroll_high: 0,
        rear_color: 0,
        rear_disable: true,
        main_vblank_irq: false,
        soundlatch: 0,
        soundlatch_pending: false,
        sample_addr: 0,
        dac_level: 0x80,
        dac_dc_prev_in: 0.0,
        dac_dc_prev_out: 0.0,
        ym2151: Ym2151::new(),
        ym2203_1: Ym2203::new(),
        ym2203_2: Ym2203::new(),
        fm_cycle_acc: 0,
        frame_sample_frac: 0,
        stereo_buf: Vec::with_capacity(2048),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        config: *config,
        fb,
    };
    drv.reset();
    Ok(Box::new(drv))
}
