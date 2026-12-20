//! Taito Classic miscellaneous Z80 arcade board drivers:
//! - `taito_roundup`: Round-Up / The Pit / Intrepid / Dock Man / Super Mouse / Desert Dan /
//!   Romar Triv / Zarya Vostoka (dual Z80 + dual AY-3-8910 + column-scroll tilemap + sprites).
//! - `tsamurai`: Samurai Nihon-Ichi / VS Gong Fight / Lady Master of Kung Fu / Go Go Mr.
//!   Yamaguchi / Mission 660 / The Alphax Z (multi-Z80 + AY-3-8910 + dual DAC + 2 tilemaps +
//!   32x32 sprites).
//! - `superqix`: Super Qix / Prebillian / Vs. Hot Smash / Perestroika Girls (Z80 + authentic
//!   i8751/i8031 `forge-mcs51` or MC68705P5 `forge-m6805` MCU + AY-3-8910 + dual 4bpp bitmap +
//!   tilemap + sprites).
//! - `lkage`: The Legend of Kage / Bygone (dual Z80 + authentic MC68705P5 `forge-m6805` MCU +
//!   dual YM2203 `forge-ym2203` + 3 scrolling tilemaps + sprites).
//!
//! Hardware details verified against audited MAME `mame0289` BSD-3-Clause sources:
//! `src/mame/taito/roundup.cpp`, `tsamurai.cpp`/`tsamurai.h`/`tsamurai_v.cpp`,
//! `superqix.cpp`/`superqix.h`/`superqix_v.cpp`, `lkage.cpp`, and
//! `src/mame/shared/taito68705.cpp`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DAC, DOUBLE, SSG, YM2203_FM, YM2203_SSG, half, route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m6805::{Bus as Bus6805, Cpu as Cpu6805, Model as Model6805, port as port6805};
use forge_mcs51::{Bus as Bus8051, Cpu as Cpu8051, Model as Model8051};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_ym2203::Ym2203;
use forge_z80::{Bus as BusZ80, Cpu as CpuZ80};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Taito Roundup / The Pit hardware.
pub const ROUNDUP_DRIVER_ID: &str = "taito_roundup";

/// Board driver identifier for Taito Samurai / Mission 660 hardware.
pub const TSAMURAI_DRIVER_ID: &str = "tsamurai";

/// Board driver identifier for Taito Super Qix / Prebillian hardware.
pub const SUPERQIX_DRIVER_ID: &str = "superqix";

/// Board driver identifier for Taito Legend of Kage hardware.
pub const LKAGE_DRIVER_ID: &str = "lkage";

const SCREEN_W: usize = 256;
const SCREEN_H: usize = 224;
const SAMPLES_PER_FRAME_60: usize = 735;

/// Converts a 4-bit channel (`0..=15`) to 8-bit (`0..=255`).
#[inline]
const fn pal4bit(v: u8) -> u8 {
    let n = v & 0x0F;
    (n << 4) | n
}

/// Converts a 4-bit PROM channel (`0..=15`) using the standard 220/470/1k/2.2k
/// resistor ladder (`RGB_444_PROMS`) to 8-bit (`0..=255`).
#[inline]
const fn pal4bit_prom(v: u8) -> u8 {
    let b0 = v & 1;
    let b1 = (v >> 1) & 1;
    let b2 = (v >> 2) & 1;
    let b3 = (v >> 3) & 1;
    0x0E * b0 + 0x1F * b1 + 0x43 * b2 + 0x8F * b3
}

/// Converts a 5-bit channel (`0..=31`) to 8-bit (`0..=255`).
#[inline]
const fn pal5bit(v: u8) -> u8 {
    let n = v & 0x1F;
    (n << 3) | (n >> 2)
}

/// Helper to read a bit from a byte slice, returning 0 if out of bounds.
#[inline]
fn read_byte(buf: &[u8], idx: usize) -> u8 {
    buf.get(idx).copied().unwrap_or(0)
}

/// Converts `Ym2149::output()` (`0.0..=1.0` sum of 3 channels) into signed `i16`.
#[inline]
/// Three channels of 10,000 each.
fn ym2149_sample_i16(ay: &Ym2149) -> i16 {
    (ay.output() * 10_000.0) as i16
}

// ============================================================================
// 1. Taito Roundup / The Pit / Intrepid / Super Mouse (`taito_roundup`)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RoundupVariant {
    Roundup,
    ThePit,
    DesertDan,
    Intrepid,
    DockmanB,
    ThePortr,
    Suprmous,
    Rtriv,
}

impl RoundupVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "thepit" | "thepitu1" | "thepitu2" | "thepitu3" | "thepitj" | "thehole" => Self::ThePit,
            "desertdn" => Self::DesertDan,
            "dockmanb" | "dockmanc" => Self::DockmanB,
            "theportr" => Self::ThePortr,
            "suprmous" | "funnymou" | "machomou" => Self::Suprmous,
            "rtriv" => Self::Rtriv,
            "intrepid" | "intrepid2" | "intrepidb" | "intrepidb2" | "intrepidb3" | "dockman"
            | "portman" | "portmanj" | "zaryavos" => Self::Intrepid,
            _ => Self::Roundup,
        }
    }

    const fn is_intrepid_map(self) -> bool {
        matches!(
            self,
            Self::Intrepid | Self::DockmanB | Self::ThePortr | Self::Suprmous | Self::Rtriv
        )
    }

    const fn has_two_gfx_banks(self) -> bool {
        matches!(
            self,
            Self::DesertDan | Self::Intrepid | Self::DockmanB | Self::ThePortr | Self::Rtriv
        )
    }
}

struct RoundupHw {
    variant: RoundupVariant,
    shortname: &'static str,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    gfx_rom: Vec<u8>,
    questions_rom: Vec<u8>,
    palette: [[u8; 4]; 40],

    main_ram: [u8; 0x0800],
    video_ram: [u8; 0x0400],
    color_ram: [u8; 0x0400],
    attr_ram: [u8; 0x0040],
    sprite_ram: [u8; 0x0020],
    extra_ram: [u8; 0x00A0],
    audio_ram: [u8; 0x0400],

    nmi_mask: bool,
    sound_enable: bool,
    graphics_bank: u8,
    flip_x: bool,
    flip_y: bool,
    sound_latch: u8,
    audio_irq: bool,

    // Romar Triv question banking
    question_addr: u16,
    question_rom: u8,
    remap_addr: [u8; 16],

    // AY-3-8910 #1 and #2
    ay1: Ym2149,
    ay2: Ym2149,
    ay1_addr: u8,
    ay2_addr: u8,

    // Current-frame inputs
    in0: u8,
    in1: u8,
    in2: u8,
    dsw: u8,
}

impl RoundupHw {
    fn new(rom_set: &LoadedRomSet) -> Result<Self, String> {
        let variant = RoundupVariant::from_shortname(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.region("audiocpu").map_or_else(Vec::new, <[u8]>::to_vec);
        let gfx_rom = rom_set.require_region("gfx")?.to_vec();
        let questions_rom = rom_set.region("questions").map_or_else(Vec::new, <[u8]>::to_vec);
        let proms = rom_set.region("proms").unwrap_or(&[]);

        let mut palette = [[0u8, 0, 0, 0xFF]; 40];
        if variant == RoundupVariant::Suprmous && proms.len() >= 0x40 {
            for i in 0..32 {
                let b = proms[i].reverse_bits();
                let g = proms[i + 0x20].reverse_bits();
                let r = (((b >> 5) & 7) << 2) | ((g >> 6) & 3);
                palette[i] = [pal5bit(r), pal5bit(g), pal4bit(b), 0xFF];
            }
        } else {
            for (i, slot) in palette.iter_mut().enumerate().take(32) {
                let p = read_byte(proms, i);
                let r = 0x21 * (p & 1) + 0x47 * ((p >> 1) & 1) + 0x97 * ((p >> 2) & 1);
                let g = 0x21 * ((p >> 3) & 1) + 0x47 * ((p >> 4) & 1) + 0x97 * ((p >> 5) & 1);
                let b = 0x47 * ((p >> 6) & 1) + 0x97 * ((p >> 7) & 1);
                *slot = [r, g, b, 0xFF];
            }
        }
        for i in 0..8 {
            let r = if (i & 4) != 0 { 0xFF } else { 0 };
            let g = if (i & 2) != 0 { 0xFF } else { 0 };
            let b = if (i & 1) != 0 { 0xFF } else { 0 };
            palette[32 + i] = [r, g, b, 0xFF];
        }

        let default_dsw = match variant {
            RoundupVariant::ThePit => 0x00,
            RoundupVariant::Roundup => 0x55,
            RoundupVariant::DesertDan => 0x05,
            _ => 0x15,
        };

        Ok(Self {
            variant,
            shortname: rom_set.desc.shortname,
            main_rom,
            audio_rom,
            gfx_rom,
            questions_rom,
            palette,
            main_ram: [0; 0x0800],
            video_ram: [0; 0x0400],
            color_ram: [0; 0x0400],
            attr_ram: [0; 0x0040],
            sprite_ram: [0; 0x0020],
            extra_ram: [0; 0x00A0],
            audio_ram: [0; 0x0400],
            nmi_mask: false,
            sound_enable: true,
            graphics_bank: 0,
            flip_x: false,
            flip_y: false,
            sound_latch: 0,
            audio_irq: false,
            question_addr: 0,
            question_rom: 0,
            remap_addr: [0; 16],
            ay1: Ym2149::ay38910(),
            ay2: Ym2149::ay38910(),
            ay1_addr: 0,
            ay2_addr: 0,
            in0: 0xFF,
            in1: 0x00,
            in2: 0xFF,
            dsw: default_dsw,
        })
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.video_ram.fill(0);
        self.color_ram.fill(0);
        self.attr_ram.fill(0);
        self.sprite_ram.fill(0);
        self.extra_ram.fill(0);
        self.audio_ram.fill(0);
        self.nmi_mask = false;
        self.sound_enable = true;
        self.graphics_bank = 0;
        self.flip_x = false;
        self.flip_y = false;
        self.sound_latch = 0;
        self.audio_irq = false;
        self.question_addr = 0;
        self.question_rom = 0;
        self.remap_addr = [0; 16];
        self.ay1 = Ym2149::ay38910();
        self.ay2 = Ym2149::ay38910();
        self.ay1_addr = 0;
        self.ay2_addr = 0;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut i0 = 0xFFu8;
        if p1.has(ArcadePad::LEFT) {
            i0 &= !0x01;
        }
        if p1.has(ArcadePad::RIGHT) {
            i0 &= !0x02;
        }
        if p1.has(ArcadePad::DOWN) {
            i0 &= !0x04;
        }
        if p1.has(ArcadePad::UP) {
            i0 &= !0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            i0 &= !0x10;
        }
        self.in0 = i0;

        let mut i2 = 0xFFu8;
        if p2.has(ArcadePad::LEFT) {
            i2 &= !0x01;
        }
        if p2.has(ArcadePad::RIGHT) {
            i2 &= !0x02;
        }
        if p2.has(ArcadePad::DOWN) {
            i2 &= !0x04;
        }
        if p2.has(ArcadePad::UP) {
            i2 &= !0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            i2 &= !0x10;
        }
        self.in2 = i2;

        let mut i1 = 0x00u8;
        if p1.has(ArcadePad::COIN) || p1.has(ArcadePad::SERVICE) {
            i1 |= 0x01;
        }
        if self.variant.is_intrepid_map() && !self.shortname.starts_with("dockman") {
            if p1.has(ArcadePad::START) {
                i1 |= 0x04;
            }
            if p2.has(ArcadePad::START) {
                i1 |= 0x08;
            }
        } else {
            if p2.has(ArcadePad::START) {
                i1 |= 0x02;
            }
            if p1.has(ArcadePad::START) {
                i1 |= 0x04;
            }
        }
        self.in1 = i1;
    }

    fn question_r(&mut self, offset: u16) -> u8 {
        match offset & 0x0C00 {
            0x0800 => {
                self.remap_addr[usize::from(offset & 0x0F)] = (((offset & 0xF0) >> 4) as u8) ^ 0x0F;
                0
            }
            0x0400 => {
                self.question_rom = ((offset & 0x70) >> 4) as u8;
                self.question_addr = ((offset & 0x80) << 3) | ((offset & 0x0F) << 11);
                0
            }
            0x0C00 => {
                let real = (usize::from(self.question_rom) * 0x8000)
                    | usize::from(self.question_addr)
                    | usize::from(offset & 0x03F0)
                    | usize::from(self.remap_addr[usize::from(offset & 0x0F)]);
                read_byte(&self.questions_rom, real)
            }
            _ => 0,
        }
    }

    fn main_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x3FFF => read_byte(&self.main_rom, usize::from(addr)),
            0x4000..=0x47FF if self.variant == RoundupVariant::ThePortr => {
                self.main_ram[usize::from(addr & 0x07FF)]
            }
            0x4000..=0x4FFF if self.variant == RoundupVariant::Rtriv => {
                self.question_r(addr - 0x4000)
            }
            0x4000..=0x4FFF => read_byte(&self.main_rom, usize::from(addr)),
            0x5000..=0x7FFF
                if self.variant == RoundupVariant::DesertDan || self.variant.is_intrepid_map() =>
            {
                read_byte(&self.main_rom, usize::from(addr))
            }
            0x8000..=0x87FF if self.variant != RoundupVariant::ThePortr => {
                self.main_ram[usize::from(addr & 0x07FF)]
            }
            0x8800..=0x8BFF
                if !self.variant.is_intrepid_map()
                    || matches!(
                        self.variant,
                        RoundupVariant::DockmanB | RoundupVariant::ThePortr
                    ) =>
            {
                self.color_ram[usize::from(addr & 0x03FF)]
            }
            0x8C00..=0x8FFF
                if !matches!(self.variant, RoundupVariant::DockmanB | RoundupVariant::ThePortr) =>
            {
                self.color_ram[usize::from(addr & 0x03FF)]
            }
            0x9000..=0x93FF => self.video_ram[usize::from(addr & 0x03FF)],
            0x9400..=0x97FF => {
                if self.variant.is_intrepid_map()
                    && !matches!(self.variant, RoundupVariant::DockmanB | RoundupVariant::ThePortr)
                {
                    self.color_ram[usize::from(addr & 0x03FF)]
                } else if !self.variant.is_intrepid_map() {
                    self.video_ram[usize::from(addr & 0x03FF)]
                } else {
                    0xFF
                }
            }
            0x9800..=0x983F
            | 0x9900..=0x993F
            | 0x9A00..=0x9A3F
            | 0x9B00..=0x9B3F
            | 0x9C00..=0x9C3F
            | 0x9D00..=0x9D3F
            | 0x9E00..=0x9E3F
            | 0x9F00..=0x9F3F => self.attr_ram[usize::from(addr & 0x3F)],
            0x9840..=0x985F => self.sprite_ram[usize::from(addr - 0x9840)],
            0x9860..=0x98FF => self.extra_ram[usize::from(addr - 0x9860)],
            0xA000 => !(if self.flip_x { self.in2 } else { self.in0 }),
            0xA800 => self.in1,
            0xB000 => self.dsw,
            0xB800 => 0xFF, // watchdog reset
            _ => 0xFF,
        }
    }

    fn main_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x4000..=0x47FF if self.variant == RoundupVariant::ThePortr => {
                self.main_ram[usize::from(addr & 0x07FF)] = val;
            }
            0x8000..=0x87FF if self.variant != RoundupVariant::ThePortr => {
                self.main_ram[usize::from(addr & 0x07FF)] = val;
            }
            0x8800..=0x8BFF
                if !self.variant.is_intrepid_map()
                    || matches!(
                        self.variant,
                        RoundupVariant::DockmanB | RoundupVariant::ThePortr
                    ) =>
            {
                self.color_ram[usize::from(addr & 0x03FF)] = val;
            }
            0x8C00..=0x8FFF
                if !matches!(self.variant, RoundupVariant::DockmanB | RoundupVariant::ThePortr) =>
            {
                self.color_ram[usize::from(addr & 0x03FF)] = val;
            }
            0x9000..=0x93FF => self.video_ram[usize::from(addr & 0x03FF)] = val,
            0x9400..=0x97FF => {
                if self.variant.is_intrepid_map()
                    && !matches!(self.variant, RoundupVariant::DockmanB | RoundupVariant::ThePortr)
                {
                    self.color_ram[usize::from(addr & 0x03FF)] = val;
                } else if !self.variant.is_intrepid_map() {
                    self.video_ram[usize::from(addr & 0x03FF)] = val;
                }
            }
            0x9800..=0x983F
            | 0x9900..=0x993F
            | 0x9A00..=0x9A3F
            | 0x9B00..=0x9B3F
            | 0x9C00..=0x9C3F
            | 0x9D00..=0x9D3F
            | 0x9E00..=0x9E3F
            | 0x9F00..=0x9F3F => {
                self.attr_ram[usize::from(addr & 0x3F)] = val;
            }
            0x9840..=0x985F => self.sprite_ram[usize::from(addr - 0x9840)] = val,
            0x9860..=0x98FF => self.extra_ram[usize::from(addr - 0x9860)] = val,
            0xB000..=0xB007 => {
                let bit = (val & 1) != 0;
                match addr & 7 {
                    0 => self.nmi_mask = bit,
                    3 => self.sound_enable = bit,
                    5 if self.variant.is_intrepid_map() => self.graphics_bank = u8::from(bit),
                    6 => self.flip_x = bit,
                    7 => self.flip_y = bit,
                    _ => {}
                }
            }
            0xB800 => {
                self.sound_latch = val;
                self.ay1.set_port_a(val);
            }
            _ => {}
        }
    }

    fn tile_pixel(&self, bank: u8, code: usize, px: usize, py: usize) -> u8 {
        if self.variant == RoundupVariant::Suprmous {
            let off = code * 8 + py;
            let shift = 7 - px;
            let b2 = (read_byte(&self.gfx_rom, 0x2000 + off) >> shift) & 1;
            let b1 = (read_byte(&self.gfx_rom, 0x1000 + off) >> shift) & 1;
            let b0 = (read_byte(&self.gfx_rom, off) >> shift) & 1;
            (b2 << 2) | (b1 << 1) | b0
        } else {
            let bank_off = if self.variant.has_two_gfx_banks() && bank != 0 { 0x0800 } else { 0 };
            let off = bank_off + code * 8 + py;
            let shift = 7 - px;
            let b1 = (read_byte(&self.gfx_rom, 0x1000 + off) >> shift) & 1;
            let b0 = (read_byte(&self.gfx_rom, off) >> shift) & 1;
            (b1 << 1) | b0
        }
    }

    fn sprite_pixel(&self, bank: u8, code: usize, px: usize, py: usize) -> u8 {
        let sub_x = px >> 3;
        let sub_y = py >> 3;
        let bit_x = px & 7;
        let bit_y = py & 7;
        let byte_off = code * 32 + sub_y * 16 + sub_x * 8 + bit_y;
        let shift = 7 - bit_x;
        if self.variant == RoundupVariant::Suprmous {
            let base = 0x0800 + byte_off;
            let b2 = (read_byte(&self.gfx_rom, 0x2000 + base) >> shift) & 1;
            let b1 = (read_byte(&self.gfx_rom, 0x1000 + base) >> shift) & 1;
            let b0 = (read_byte(&self.gfx_rom, base) >> shift) & 1;
            (b2 << 2) | (b1 << 1) | b0
        } else {
            let bank_off = if self.variant.has_two_gfx_banks() && bank != 0 { 0x0800 } else { 0 };
            let base = bank_off + byte_off;
            let b1 = (read_byte(&self.gfx_rom, 0x1000 + base) >> shift) & 1;
            let b0 = (read_byte(&self.gfx_rom, base) >> shift) & 1;
            (b1 << 1) | b0
        }
    }

    fn render_frame(&self, fb: &mut Framebuffer) {
        let tile_bank =
            if self.variant == RoundupVariant::DesertDan { 0 } else { self.graphics_bank };
        let sprite_bank =
            if self.variant == RoundupVariant::DesertDan { 1 } else { self.graphics_bank };
        let colors_per_tile = if self.variant == RoundupVariant::Suprmous { 8 } else { 4 };
        let max_color_groups = if self.variant == RoundupVariant::Suprmous { 4 } else { 8 };

        let dst = fb.rgba_mut();

        // Pass 1: low-priority solid tiles + foreground character tiles.
        for sy in 0..SCREEN_H {
            let raw_y = sy + 16;
            let row_start = sy * SCREEN_W * 4;
            for sx in 0..SCREEN_W {
                let col = if self.flip_x { 31 - (sx >> 3) } else { sx >> 3 };
                let scroll_y = usize::from(self.attr_ram[col * 2]);
                let eff_y = if self.flip_y {
                    (255usize.wrapping_sub(raw_y)).wrapping_add(scroll_y) & 0xFF
                } else {
                    raw_y.wrapping_add(scroll_y) & 0xFF
                };
                let tile_row = eff_y >> 3;
                let tile_idx = tile_row * 32 + col;
                let color_byte = self.color_ram[tile_idx];
                let back_color = usize::from((color_byte & 0x70) >> 4);
                let high_prio = back_color != 0 && (color_byte & 0x80) == 0;

                let mut rgba =
                    if !high_prio { self.palette[32 + back_color] } else { self.palette[32] };

                let px = if self.flip_x { 7 - (sx & 7) } else { sx & 7 };
                let py = eff_y & 7;
                let pen = self.tile_pixel(tile_bank, usize::from(self.video_ram[tile_idx]), px, py);
                if pen != 0 {
                    let fg_col = usize::from(color_byte) % max_color_groups;
                    rgba = self.palette[(fg_col * colors_per_tile + usize::from(pen)) & 31];
                }
                let p = row_start + sx * 4;
                dst[p..p + 4].copy_from_slice(&rgba);
            }
        }

        // Helper to draw sprites of priority 0 or 1.
        let (clip_min_x, clip_max_x) = if self.variant == RoundupVariant::DesertDan {
            if self.flip_y { (64isize, 254isize) } else { (1isize, 191isize) }
        } else if self.flip_x {
            (0isize, 238isize)
        } else {
            (17isize, 255isize)
        };

        let draw_spr_pass = |prio: u8, dst: &mut [u8]| {
            for idx in (0..8).rev() {
                let offs = idx * 4;
                let s0 = self.sprite_ram[offs];
                let s1 = self.sprite_ram[offs + 1];
                let s2 = self.sprite_ram[offs + 2];
                let s3 = self.sprite_ram[offs + 3];
                if ((s2 & 0x08) >> 3) != prio {
                    continue;
                }
                if s0 == 0 || s3 == 0 {
                    continue;
                }
                let mut y = 240u8.wrapping_sub(s0) as i32;
                let mut x = i32::from(s3.wrapping_add(1));
                let mut fx = (s1 & 0x40) != 0;
                let mut fy = (s1 & 0x80) != 0;
                if self.flip_y {
                    y = 240 - y;
                    fy = !fy;
                }
                if self.flip_x {
                    x = 242 - x;
                    fx = !fx;
                }
                if offs < 16 {
                    y += 1;
                }
                let code = usize::from(s1 & 0x3F);
                let col_grp = usize::from(s2) % max_color_groups;
                for wrap_dx in [0i32, -256] {
                    let base_x = x + wrap_dx;
                    for dy in 0..16i32 {
                        let screen_y = y + dy - 16;
                        if !(0..SCREEN_H as i32).contains(&screen_y) {
                            continue;
                        }
                        let ty = if fy { 15 - dy } else { dy } as usize;
                        for dx in 0..16i32 {
                            let screen_x = base_x + dx;
                            if !(clip_min_x..=clip_max_x).contains(&(screen_x as isize)) {
                                continue;
                            }
                            let tx = if fx { 15 - dx } else { dx } as usize;
                            let pen = self.sprite_pixel(sprite_bank, code, tx, ty);
                            if pen != 0 {
                                let rgba = self.palette
                                    [(col_grp * colors_per_tile + usize::from(pen)) & 31];
                                let p = (screen_y as usize * SCREEN_W + screen_x as usize) * 4;
                                dst[p..p + 4].copy_from_slice(&rgba);
                            }
                        }
                    }
                }
            }
        };

        // Pass 2: low-priority sprites.
        draw_spr_pass(0, dst);

        // Pass 3: high-priority solid tiles.
        for sy in 0..SCREEN_H {
            let raw_y = sy + 16;
            let row_start = sy * SCREEN_W * 4;
            for sx in 0..SCREEN_W {
                let col = if self.flip_x { 31 - (sx >> 3) } else { sx >> 3 };
                let scroll_y = usize::from(self.attr_ram[col * 2]);
                let eff_y = if self.flip_y {
                    (255usize.wrapping_sub(raw_y)).wrapping_add(scroll_y) & 0xFF
                } else {
                    raw_y.wrapping_add(scroll_y) & 0xFF
                };
                let tile_idx = (eff_y >> 3) * 32 + col;
                let color_byte = self.color_ram[tile_idx];
                let back_color = usize::from((color_byte & 0x70) >> 4);
                if back_color != 0 && (color_byte & 0x80) == 0 {
                    let p = row_start + sx * 4;
                    dst[p..p + 4].copy_from_slice(&self.palette[32 + back_color]);
                }
            }
        }

        // Pass 4: high-priority sprites.
        draw_spr_pass(1, dst);
    }
}

impl Stateful for RoundupHw {
    fn state(&mut self, io: &mut StateIo) {
        self.main_ram.state(io);
        self.video_ram.state(io);
        self.color_ram.state(io);
        self.attr_ram.state(io);
        self.sprite_ram.state(io);
        self.extra_ram.state(io);
        self.audio_ram.state(io);
        self.nmi_mask.state(io);
        self.sound_enable.state(io);
        self.graphics_bank.state(io);
        self.flip_x.state(io);
        self.flip_y.state(io);
        self.sound_latch.state(io);
        self.audio_irq.state(io);
        self.question_addr.state(io);
        self.question_rom.state(io);
        self.remap_addr.state(io);
        self.ay1.state(io);
        self.ay2.state(io);
        self.ay1_addr.state(io);
        self.ay2_addr.state(io);
    }
}

struct RoundupMainBus<'a>(&'a mut RoundupHw);
impl BusZ80 for RoundupMainBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.main_read(address)
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.0.main_write(address, value);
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

struct RoundupAudioBus<'a>(&'a mut RoundupHw);
impl BusZ80 for RoundupAudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x1FFF => read_byte(&self.0.audio_rom, usize::from(address)),
            0x3800..=0x3BFF => self.0.audio_ram[usize::from(address - 0x3800)],
            _ => 0xFF,
        }
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if (0x3800..=0x3BFF).contains(&address) {
            self.0.audio_ram[usize::from(address - 0x3800)] = value;
        }
    }
    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x8D => self.0.ay2.read(self.0.ay2_addr),
            0x8F => {
                self.0.ay1.set_port_a(self.0.sound_latch);
                self.0.ay1.read(self.0.ay1_addr)
            }
            _ => 0xFF,
        }
    }
    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x00 => {
                self.0.sound_latch = 0;
                self.0.ay1.set_port_a(0);
            }
            0x8C => self.0.ay2_addr = value & 0x0F,
            0x8D => self.0.ay2.write(self.0.ay2_addr, value),
            0x8E => self.0.ay1_addr = value & 0x0F,
            0x8F => self.0.ay1.write(self.0.ay1_addr, value),
            _ => {}
        }
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.audio_irq
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.audio_irq = false;
        0xFF
    }
}

/// Complete Taito Roundup / The Pit / Intrepid board driver.
pub struct RoundupDriver {
    desc: &'static RomSetDesc,
    main_cpu: CpuZ80,
    audio_cpu: CpuZ80,
    hw: RoundupHw,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_buf: Vec<i16>,
    cpu_speed_pct: u32,
}

impl RoundupDriver {
    /// Creates a new Taito Roundup board instance.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let hw = RoundupHw::new(rom_set)?;
        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: crate::z80::power_on(),
            audio_cpu: crate::z80::power_on(),
            hw,
            fb: Framebuffer::new(SCREEN_W as u32, SCREEN_H as u32),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_buf: Vec::with_capacity(SAMPLES_PER_FRAME_60),
            cpu_speed_pct: config.cpu_speed_percent.clamp(25, 400),
        };
        drv.reset();
        Ok(drv)
    }
}

impl ArcadeDriver for RoundupDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Dual Z80 (3.072 MHz + 2.5 MHz) + 2x AY-3-8910 + 256x224 tilemap/sprites".to_owned()
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.audio_cpu.reset();
        self.hw.reset();
        self.mixer.reset();
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_pct = config.cpu_speed_percent.clamp(25, 400);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.update_inputs(input);
        self.audio_buf.clear();

        let main_cycles = ((50_688u64 * u64::from(self.cpu_speed_pct)) / 100).max(1000);
        let audio_cycles = 41_250u64;
        // AY-3-8910 clock = 18.432 MHz / 12 = 1.536 MHz (~25,344 clocks/frame)
        let ay_clocks = 25_344u32;
        let slices = 64u64;
        let mut ay_acc = 0u32;
        let mut smp_acc = 0u32;

        for s in 0..slices {
            if s == 56 && self.hw.nmi_mask {
                self.main_cpu.nmi();
            }
            if s == 60 {
                self.hw.audio_irq = true;
            }
            let m_step = main_cycles / slices;
            let a_step = audio_cycles / slices;
            {
                let target = self.main_cpu.cycles() + m_step;
                let mut bus = RoundupMainBus(&mut self.hw);
                self.main_cpu.run(&mut bus, target);
            }
            if !self.hw.audio_rom.is_empty() {
                let target = self.audio_cpu.cycles() + a_step;
                let mut bus = RoundupAudioBus(&mut self.hw);
                self.audio_cpu.run(&mut bus, target);
            }

            ay_acc += ay_clocks;
            let ticks = ay_acc / (slices as u32);
            ay_acc %= slices as u32;
            self.hw.ay1.clock_many(ticks);
            self.hw.ay2.clock_many(ticks);

            if render_audio {
                smp_acc += SAMPLES_PER_FRAME_60 as u32;
                while smp_acc >= slices as u32 {
                    smp_acc -= slices as u32;
                    let s1 = i32::from(ym2149_sample_i16(&self.hw.ay1));
                    let s2 = i32::from(ym2149_sample_i16(&self.hw.ay2));
                    let mixed = if self.hw.sound_enable { (s1 + s2) >> 1 } else { 0 };
                    self.audio_buf.push(mixed as i16);
                }
            }
        }

        if render_video {
            self.hw.render_frame(&mut self.fb);
        }
        if render_audio {
            self.mixer.begin_frame(SAMPLES_PER_FRAME_60);
            self.mixer.mix_resampled_mono(&self.audio_buf, route(0.50, ssg(10_000.0)));
            self.mixer.finish_frame(false);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.main_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"RNDP", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.hw.state(io);
            self.mixer.state(io);
        });
    }
}

/// Constructs a Taito Roundup board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing or invalid.
pub fn create_roundup_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(RoundupDriver::new(rom_set, config)?))
}

// ============================================================================
// 2. Taito Samurai / VS Gong Fight / Mission 660 (`tsamurai`)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TsamuraiVariant {
    Tsamurai,
    M660,
    The26thZ,
    VsGongF,
}

impl TsamuraiVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "vsgongf" | "ringfgt" | "ringfgta" => Self::VsGongF,
            "m660" | "m660j" | "m660b" | "alphaxz" => Self::M660,
            "the26thz" => Self::The26thZ,
            _ => Self::Tsamurai,
        }
    }

    const fn is_m660_hw(self) -> bool {
        matches!(self, Self::M660 | Self::The26thZ)
    }
}

struct TsamuraiHw {
    variant: TsamuraiVariant,
    shortname: &'static str,
    main_rom: Vec<u8>,
    audio1_rom: Vec<u8>,
    audio2_rom: Vec<u8>,
    audio3_rom: Vec<u8>,
    gfx1: Vec<u8>, // BG 8x8x3 planar
    gfx2: Vec<u8>, // FG 8x8x3 planar
    gfx3: Vec<u8>, // Sprites 32x32x3 planar
    palette: [[u8; 4]; 256],

    main_ram: [u8; 0x1000],
    fg_vram: [u8; 0x0400],
    fg_cram: [u8; 0x0400],
    bg_vram: [u8; 0x0800],
    spr_ram: [u8; 0x0400],
    audio1_ram: [u8; 0x0800],
    audio2_ram: [u8; 0x0800],
    audio3_ram: [u8; 0x0800],
    audio3_hi: [u8; 4],

    flip_screen: bool,
    nmi_enabled: bool,
    textbank1: bool,
    textbank2: bool,
    bgcolor: u8,
    scroll_x: u8,
    scroll_y: u8,
    vsgongf_color: u8,
    vsgongf_snd_nmi_en: bool,

    snd_cmd1: u8,
    snd_cmd2: u8,
    snd_cmd3: u8,
    audio1_irq: bool,
    audio2_irq: bool,
    audio3_irq: bool,
    vsgongf_snd_nmi_pending: bool,

    ay: Ym2149,
    ay_addr: u8,
    dac1: u8,
    dac2: u8,

    in_p1: u8,
    in_p2: u8,
    in_sys: u8,
    dsw1: u8,
    dsw2: u8,
}

impl TsamuraiHw {
    fn new(rom_set: &LoadedRomSet) -> Result<Self, String> {
        let variant = TsamuraiVariant::from_shortname(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio1_rom = rom_set.region("audiocpu").map_or_else(Vec::new, <[u8]>::to_vec);
        let audio2_rom = rom_set.region("audio2").map_or_else(Vec::new, <[u8]>::to_vec);
        let audio3_rom = rom_set.region("audio3").map_or_else(Vec::new, <[u8]>::to_vec);
        let gfx1 = rom_set.region("gfx1").map_or_else(Vec::new, <[u8]>::to_vec);
        let gfx2 = rom_set.region("gfx2").map_or_else(Vec::new, <[u8]>::to_vec);
        let gfx3 = rom_set.region("gfx3").map_or_else(Vec::new, <[u8]>::to_vec);
        let proms = rom_set.region("proms").unwrap_or(&[]);

        let mut palette = [[0u8, 0, 0, 0xFF]; 256];
        for (i, slot) in palette.iter_mut().enumerate() {
            let r = pal4bit_prom(read_byte(proms, i));
            let g = pal4bit_prom(read_byte(proms, i + 0x100));
            let b = pal4bit_prom(read_byte(proms, i + 0x200));
            *slot = [r, g, b, 0xFF];
        }

        let dsw2 = match variant {
            TsamuraiVariant::VsGongF => 0x00,
            TsamuraiVariant::M660 | TsamuraiVariant::The26thZ => 0x9C,
            TsamuraiVariant::Tsamurai => 0xFC,
        };

        Ok(Self {
            variant,
            shortname: rom_set.desc.shortname,
            main_rom,
            audio1_rom,
            audio2_rom,
            audio3_rom,
            gfx1,
            gfx2,
            gfx3,
            palette,
            main_ram: [0; 0x1000],
            fg_vram: [0; 0x0400],
            fg_cram: [0; 0x0400],
            bg_vram: [0; 0x0800],
            spr_ram: [0; 0x0400],
            audio1_ram: [0; 0x0800],
            audio2_ram: [0; 0x0800],
            audio3_ram: [0; 0x0800],
            audio3_hi: [0; 4],
            flip_screen: false,
            nmi_enabled: false,
            textbank1: false,
            textbank2: false,
            bgcolor: 0,
            scroll_x: 0,
            scroll_y: 0,
            vsgongf_color: 0,
            vsgongf_snd_nmi_en: false,
            snd_cmd1: 0,
            snd_cmd2: 0,
            snd_cmd3: 0,
            audio1_irq: false,
            audio2_irq: false,
            audio3_irq: false,
            vsgongf_snd_nmi_pending: false,
            ay: Ym2149::ay38910(),
            ay_addr: 0,
            dac1: 0x00,
            dac2: 0x00,
            in_p1: 0,
            in_p2: 0,
            in_sys: 0,
            dsw1: 0x00,
            dsw2,
        })
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.fg_vram.fill(0);
        self.fg_cram.fill(0);
        self.bg_vram.fill(0);
        self.spr_ram.fill(0);
        self.audio1_ram.fill(0);
        self.audio2_ram.fill(0);
        self.audio3_ram.fill(0);
        self.audio3_hi = [0; 4];
        self.flip_screen = false;
        self.nmi_enabled = false;
        self.textbank1 = false;
        self.textbank2 = false;
        self.bgcolor = 0;
        self.scroll_x = 0;
        self.scroll_y = 0;
        self.vsgongf_color = 0;
        self.vsgongf_snd_nmi_en = false;
        self.snd_cmd1 = 0;
        self.snd_cmd2 = 0;
        self.snd_cmd3 = 0;
        self.audio1_irq = false;
        self.audio2_irq = false;
        self.audio3_irq = false;
        self.vsgongf_snd_nmi_pending = false;
        self.ay = Ym2149::ay38910();
        self.ay_addr = 0;
        self.dac1 = 0x00;
        self.dac2 = 0x00;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut b1 = 0u8;
        if p1.has(ArcadePad::RIGHT) {
            b1 |= 0x01;
        }
        if p1.has(ArcadePad::LEFT) {
            b1 |= 0x02;
        }
        if p1.has(ArcadePad::UP) {
            b1 |= 0x04;
        }
        if p1.has(ArcadePad::DOWN) {
            b1 |= 0x08;
        }
        let swap_btns = self.shortname == "yamagchi";
        if p1.has(ArcadePad::BTN1) {
            b1 |= if swap_btns { 0x20 } else { 0x10 };
        }
        if p1.has(ArcadePad::BTN2) {
            b1 |= if swap_btns { 0x10 } else { 0x20 };
        }
        self.in_p1 = b1;

        let mut b2 = 0u8;
        if p2.has(ArcadePad::RIGHT) {
            b2 |= 0x01;
        }
        if p2.has(ArcadePad::LEFT) {
            b2 |= 0x02;
        }
        if p2.has(ArcadePad::UP) {
            b2 |= 0x04;
        }
        if p2.has(ArcadePad::DOWN) {
            b2 |= 0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            b2 |= if swap_btns { 0x20 } else { 0x10 };
        }
        if p2.has(ArcadePad::BTN2) {
            b2 |= if swap_btns { 0x10 } else { 0x20 };
        }
        self.in_p2 = b2;

        let mut sys = 0u8;
        if p1.has(ArcadePad::COIN) {
            sys |= 0x01;
        }
        if p2.has(ArcadePad::COIN) {
            sys |= 0x02;
        }
        if p1.has(ArcadePad::SERVICE) || input.service_active {
            sys |= 0x04;
        }
        if p1.has(ArcadePad::START) {
            sys |= 0x10;
        }
        if p2.has(ArcadePad::START) {
            sys |= 0x20;
        }
        self.in_sys = sys;
    }

    fn main_read(&self, addr: u16) -> u8 {
        if self.variant == TsamuraiVariant::VsGongF {
            return match addr {
                0x0000..=0x7FFF => read_byte(&self.main_rom, usize::from(addr)),
                0xA006 => {
                    if self.shortname == "ringfgta" {
                        0xC0
                    } else {
                        0x80
                    }
                }
                0xA100 => match self.shortname {
                    "ringfgt" => 0x63,
                    "ringfgta" => 0x6A,
                    _ => 0xAA,
                },
                0xC000..=0xC7FF => self.main_ram[usize::from(addr - 0xC000)],
                0xE000..=0xE3FF => self.fg_vram[usize::from(addr - 0xE000)],
                0xE400..=0xE47B => self.spr_ram[usize::from(addr - 0xE400)],
                0xF800 => self.in_p1,
                0xF801 => self.in_p2,
                0xF802 => self.in_sys,
                0xF804 => self.dsw1,
                0xF805 => self.dsw2,
                _ => 0xFF,
            };
        }

        match addr {
            0x0000..=0xBFFF => read_byte(&self.main_rom, usize::from(addr)),
            0xC000..=0xCFFF => self.main_ram[usize::from(addr - 0xC000)],
            0xD803 => {
                if self.variant == TsamuraiVariant::M660 {
                    0x53
                } else {
                    0x6B
                }
            }
            0xD806 => 0x40,
            0xD900 => 0x6A,
            0xD938 => 0xFB,
            0xE000..=0xE3FF => self.fg_vram[usize::from(addr - 0xE000)],
            0xE400..=0xE7FF => self.fg_cram[usize::from(addr - 0xE400)],
            0xE800..=0xEFFF => self.bg_vram[usize::from(addr - 0xE800)],
            0xF000..=0xF3FF => self.spr_ram[usize::from(addr - 0xF000)],
            0xF800 => self.in_p1,
            0xF801 => self.in_p2,
            0xF802 => self.in_sys,
            0xF804 => self.dsw1,
            0xF805 => self.dsw2,
            _ => 0xFF,
        }
    }

    fn main_write(&mut self, addr: u16, val: u8) {
        if self.variant == TsamuraiVariant::VsGongF {
            match addr {
                0xC000..=0xC7FF => self.main_ram[usize::from(addr - 0xC000)] = val,
                0xE000..=0xE3FF => self.fg_vram[usize::from(addr - 0xE000)] = val,
                0xE400..=0xE47B => self.spr_ram[usize::from(addr - 0xE400)] = val,
                0xE800 => {
                    self.snd_cmd1 = val;
                    self.vsgongf_snd_nmi_pending = true;
                }
                0xF000 => self.vsgongf_color = val,
                0xFC00..=0xFC07 => {
                    let bit = (val & 1) != 0;
                    match addr & 7 {
                        1 => self.nmi_enabled = bit,
                        4 => self.textbank1 = bit,
                        _ => {}
                    }
                }
                _ => {}
            }
            return;
        }

        match addr {
            0xC000..=0xCFFF => self.main_ram[usize::from(addr - 0xC000)] = val,
            0xE000..=0xE3FF => self.fg_vram[usize::from(addr - 0xE000)] = val,
            0xE400..=0xE7FF => self.fg_cram[usize::from(addr - 0xE400)] = val,
            0xE800..=0xEFFF => self.bg_vram[usize::from(addr - 0xE800)] = val,
            0xF000..=0xF3FF => self.spr_ram[usize::from(addr - 0xF000)] = val,
            0xF401 => {
                if self.variant.is_m660_hw() {
                    self.snd_cmd3 = val;
                    self.audio3_irq = true;
                } else {
                    self.snd_cmd1 = val;
                    self.audio1_irq = true;
                }
            }
            0xF402 => {
                self.snd_cmd2 = val;
                self.audio2_irq = true;
            }
            0xF403 if self.variant.is_m660_hw() => {
                self.snd_cmd1 = val;
                self.audio1_irq = true;
            }
            0xF801 => self.bgcolor = val,
            0xF802 => self.scroll_y = val,
            0xF803 => self.scroll_x = val,
            0xFC00..=0xFC07 => {
                let bit = (val & 1) != 0;
                match addr & 7 {
                    0 => self.flip_screen = bit,
                    1 => self.nmi_enabled = bit,
                    2 => self.textbank1 = bit,
                    7 if self.variant.is_m660_hw() => self.textbank2 = bit,
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn planar_8x8_3bpp(rom: &[u8], code: usize, px: usize, py: usize) -> u8 {
        if rom.len() < 3 {
            return 0;
        }
        let plane = rom.len() / 3;
        let off = code * 8 + py;
        let shift = 7 - px;
        let b0 = (read_byte(rom, off) >> shift) & 1;
        let b1 = (read_byte(rom, plane + off) >> shift) & 1;
        let b2 = (read_byte(rom, 2 * plane + off) >> shift) & 1;
        (b2 << 2) | (b1 << 1) | b0
    }

    fn sprite_32x32_3bpp(&self, code: usize, px: usize, py: usize) -> u8 {
        if self.gfx3.len() < 3 {
            return 0;
        }
        let plane = self.gfx3.len() / 3;
        let sub_x = px >> 3;
        let sub_y = py >> 3;
        let bit_x = px & 7;
        let bit_y = py & 7;
        let off = code * 128 + sub_y * 32 + sub_x * 8 + bit_y;
        let shift = 7 - bit_x;
        let b0 = (read_byte(&self.gfx3, off) >> shift) & 1;
        let b1 = (read_byte(&self.gfx3, plane + off) >> shift) & 1;
        let b2 = (read_byte(&self.gfx3, 2 * plane + off) >> shift) & 1;
        (b2 << 2) | (b1 << 1) | b0
    }

    fn render_frame(&self, fb: &mut Framebuffer) {
        let dst = fb.rgba_mut();

        if self.variant == TsamuraiVariant::VsGongF {
            let fg_col = usize::from(self.vsgongf_color & 0x1F);
            for sy in 0..SCREEN_H {
                let raw_y = sy + 16;
                let row_start = sy * SCREEN_W * 4;
                for sx in 0..SCREEN_W {
                    let tile_idx = (raw_y >> 3) * 32 + (sx >> 3);
                    let mut code = usize::from(self.fg_vram[tile_idx]);
                    if self.textbank1 {
                        code += 0x100;
                    }
                    let pen = Self::planar_8x8_3bpp(&self.gfx2, code, sx & 7, raw_y & 7);
                    let rgba = self.palette[(fg_col * 8 + usize::from(pen)) & 0xFF];
                    let p = row_start + sx * 4;
                    dst[p..p + 4].copy_from_slice(&rgba);
                }
            }
            self.draw_sprites(dst, 16);
            return;
        }

        // Fill with bgcolor.
        let bg_rgba = self.palette[usize::from(self.bgcolor)];
        for px in dst.as_chunks_mut::<4>().0 {
            px.copy_from_slice(&bg_rgba);
        }

        // Layer 1: Background 32x32 tilemap.
        for sy in 0..SCREEN_H {
            let raw_y = if self.flip_screen { 255 - (sy + 16) } else { sy + 16 };
            let eff_y = raw_y.wrapping_add(usize::from(self.scroll_y)) & 0xFF;
            let row_start = sy * SCREEN_W * 4;
            for sx in 0..SCREEN_W {
                let raw_x = if self.flip_screen { 255 - sx } else { sx };
                let eff_x = raw_x.wrapping_add(usize::from(self.scroll_x)) & 0xFF;
                let tile_idx = (eff_y >> 3) * 32 + (eff_x >> 3);
                let lo = usize::from(self.bg_vram[tile_idx * 2]);
                let attr = self.bg_vram[tile_idx * 2 + 1];
                let mut code = lo + (usize::from((attr & 0xC0) >> 6) * 256);
                if self.variant.is_m660_hw() && (attr & 0x20) != 0 {
                    code += 1024;
                }
                let pen = Self::planar_8x8_3bpp(&self.gfx1, code, eff_x & 7, eff_y & 7);
                if pen != 0 {
                    let color = usize::from(attr & 0x1F);
                    let rgba = self.palette[(color * 8 + usize::from(pen)) & 0xFF];
                    let p = row_start + sx * 4;
                    dst[p..p + 4].copy_from_slice(&rgba);
                }
            }
        }

        // Layer 2: Sprites (32 entries of 32x32).
        self.draw_sprites(dst, 32);

        // Layer 3: Foreground 32x32 tilemap with per-column vertical scroll.
        for sy in 0..SCREEN_H {
            let raw_y = if self.flip_screen { 255 - (sy + 16) } else { sy + 16 };
            let row_start = sy * SCREEN_W * 4;
            for sx in 0..SCREEN_W {
                let raw_x = if self.flip_screen { 255 - sx } else { sx };
                let col = raw_x >> 3;
                let col_scroll = usize::from(self.fg_cram[col * 2]);
                let eff_y = raw_y.wrapping_add(col_scroll) & 0xFF;
                let tile_idx = (eff_y >> 3) * 32 + col;
                let mut code = usize::from(self.fg_vram[tile_idx]);
                if self.textbank1 {
                    code += 256;
                }
                if self.variant.is_m660_hw() && self.textbank2 {
                    code += 512;
                }
                let pen = Self::planar_8x8_3bpp(&self.gfx2, code, raw_x & 7, eff_y & 7);
                if pen != 0 {
                    let color = usize::from(self.fg_cram[col * 2 + 1] & 0x1F);
                    let rgba = self.palette[(color * 8 + usize::from(pen)) & 0xFF];
                    let p = row_start + sx * 4;
                    dst[p..p + 4].copy_from_slice(&rgba);
                }
            }
        }
    }

    fn draw_sprites(&self, dst: &mut [u8], num_sprites: usize) {
        for idx in (0..num_sprites).rev() {
            let offs = idx * 4;
            let s0 = self.spr_ram[offs];
            let s1 = self.spr_ram[offs + 1];
            let s2 = self.spr_ram[offs + 2];
            let s3 = self.spr_ram[offs + 3];
            let mut sx = i32::from(s3) - 16;
            let mut sy = 240 - i32::from(s0);
            if sy < -16 {
                sy += 256;
            }
            let code = usize::from(s1 & 0x7F);
            let color = usize::from(s2 & 0x1F);
            let mut fx = false;
            let mut fy = (s1 & 0x80) != 0;
            if self.flip_screen {
                sx = 256 - 32 - sx;
                sy = 256 - 32 - sy;
                fx = true;
                fy = !fy;
            }
            for dy in 0..32i32 {
                let py_scr = sy + dy - 16;
                if !(0..SCREEN_H as i32).contains(&py_scr) {
                    continue;
                }
                let ty = if fy { 31 - dy } else { dy } as usize;
                for dx in 0..32i32 {
                    let px_scr = sx + dx;
                    if !(0..SCREEN_W as i32).contains(&px_scr) {
                        continue;
                    }
                    let tx = if fx { 31 - dx } else { dx } as usize;
                    let pen = self.sprite_32x32_3bpp(code, tx, ty);
                    if pen != 0 {
                        let rgba = self.palette[(color * 8 + usize::from(pen)) & 0xFF];
                        let p = (py_scr as usize * SCREEN_W + px_scr as usize) * 4;
                        dst[p..p + 4].copy_from_slice(&rgba);
                    }
                }
            }
        }
    }
}

impl Stateful for TsamuraiHw {
    fn state(&mut self, io: &mut StateIo) {
        self.main_ram.state(io);
        self.fg_vram.state(io);
        self.fg_cram.state(io);
        self.bg_vram.state(io);
        self.spr_ram.state(io);
        self.audio1_ram.state(io);
        self.audio2_ram.state(io);
        self.audio3_ram.state(io);
        self.audio3_hi.state(io);
        self.flip_screen.state(io);
        self.nmi_enabled.state(io);
        self.textbank1.state(io);
        self.textbank2.state(io);
        self.bgcolor.state(io);
        self.scroll_x.state(io);
        self.scroll_y.state(io);
        self.vsgongf_color.state(io);
        self.vsgongf_snd_nmi_en.state(io);
        self.snd_cmd1.state(io);
        self.snd_cmd2.state(io);
        self.snd_cmd3.state(io);
        self.audio1_irq.state(io);
        self.audio2_irq.state(io);
        self.audio3_irq.state(io);
        self.vsgongf_snd_nmi_pending.state(io);
        self.ay.state(io);
        self.ay_addr.state(io);
        self.dac1.state(io);
        self.dac2.state(io);
    }
}

struct TsamuraiMainBus<'a>(&'a mut TsamuraiHw);
impl BusZ80 for TsamuraiMainBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.main_read(address)
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.0.main_write(address, value);
    }
    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }
    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        if self.0.variant == TsamuraiVariant::Tsamurai {
            match port & 0xFF {
                0x00 => self.0.ay_addr = value & 0x0F,
                0x01 => self.0.ay.write(self.0.ay_addr, value),
                _ => {}
            }
        }
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        false
    }
}

struct TsamuraiAudio1Bus<'a>(&'a mut TsamuraiHw);
impl BusZ80 for TsamuraiAudio1Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if self.0.variant == TsamuraiVariant::VsGongF {
            return match address {
                0x0000..=0x3FFF => read_byte(&self.0.audio1_rom, usize::from(address)),
                0x6000..=0x63FF => self.0.audio1_ram[usize::from(address - 0x6000)],
                0x8000 => self.0.snd_cmd1,
                _ => 0xFF,
            };
        }
        if self.0.variant.is_m660_hw() {
            match address {
                0x0000..=0x3FFF => read_byte(&self.0.audio1_rom, usize::from(address)),
                0x8000..=0x87FF => self.0.audio1_ram[usize::from(address - 0x8000)],
                0xC000 => self.0.snd_cmd1,
                _ => 0xFF,
            }
        } else {
            match address {
                0x0000..=0x3FFF => read_byte(&self.0.audio1_rom, usize::from(address)),
                0x6000 => self.0.snd_cmd1,
                0x7F00..=0x7FFF => self.0.audio1_ram[usize::from(address - 0x7F00)],
                _ => 0xFF,
            }
        }
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if self.0.variant == TsamuraiVariant::VsGongF {
            match address {
                0x6000..=0x63FF => self.0.audio1_ram[usize::from(address - 0x6000)] = value,
                0x8000 => self.0.vsgongf_snd_nmi_en = value != 0,
                0xA000 => self.0.dac1 = value,
                _ => {}
            }
            return;
        }
        if self.0.variant.is_m660_hw() {
            match address {
                0x8000..=0x87FF => self.0.audio1_ram[usize::from(address - 0x8000)] = value,
                0xC002 => self.0.dac1 = value,
                _ => {}
            }
        } else {
            match address {
                0x6002 => self.0.dac1 = value,
                0x7F00..=0x7FFF => self.0.audio1_ram[usize::from(address - 0x7F00)] = value,
                _ => {}
            }
        }
    }
    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }
    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        if self.0.variant == TsamuraiVariant::VsGongF {
            match port & 0xFF {
                0x00 => self.0.ay_addr = value & 0x0F,
                0x01 => self.0.ay.write(self.0.ay_addr, value),
                _ => {}
            }
        }
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.audio1_irq
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.audio1_irq = false;
        0xFF
    }
}

struct TsamuraiAudio2Bus<'a>(&'a mut TsamuraiHw);
impl BusZ80 for TsamuraiAudio2Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if self.0.variant.is_m660_hw() {
            match address {
                0x0000..=0x3FFF => read_byte(&self.0.audio2_rom, usize::from(address)),
                0x8000..=0x87FF => self.0.audio2_ram[usize::from(address - 0x8000)],
                0xC000 => self.0.snd_cmd2,
                _ => 0xFF,
            }
        } else {
            match address {
                0x0000..=0x3FFF => read_byte(&self.0.audio2_rom, usize::from(address)),
                0x6000 => self.0.snd_cmd2,
                0x7F00..=0x7FFF => self.0.audio2_ram[usize::from(address - 0x7F00)],
                _ => 0xFF,
            }
        }
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if self.0.variant.is_m660_hw() {
            match address {
                0x8000..=0x87FF => self.0.audio2_ram[usize::from(address - 0x8000)] = value,
                0xC002 => self.0.dac2 = value,
                _ => {}
            }
        } else {
            match address {
                0x6002 => self.0.dac2 = value,
                0x7F00..=0x7FFF => self.0.audio2_ram[usize::from(address - 0x7F00)] = value,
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
        self.0.audio2_irq
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.audio2_irq = false;
        0xFF
    }
}

struct TsamuraiAudio3Bus<'a>(&'a mut TsamuraiHw);
impl BusZ80 for TsamuraiAudio3Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => read_byte(&self.0.audio3_rom, usize::from(address)),
            0x8000..=0x87FF => self.0.audio3_ram[usize::from(address - 0x8000)],
            0xC000 => self.0.snd_cmd3,
            0xFFFC..=0xFFFF => self.0.audio3_hi[usize::from(address - 0xFFFC)],
            _ => 0xFF,
        }
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x8000..=0x87FF => self.0.audio3_ram[usize::from(address - 0x8000)] = value,
            0xFFFC..=0xFFFF => self.0.audio3_hi[usize::from(address - 0xFFFC)] = value,
            _ => {}
        }
    }
    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }
    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x00 => self.0.ay_addr = value & 0x0F,
            0x01 => self.0.ay.write(self.0.ay_addr, value),
            _ => {}
        }
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.audio3_irq
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.audio3_irq = false;
        0xFF
    }
}

/// Complete Taito Samurai / VS Gong Fight / Mission 660 board driver.
pub struct TsamuraiDriver {
    desc: &'static RomSetDesc,
    main_cpu: CpuZ80,
    audio1_cpu: CpuZ80,
    audio2_cpu: CpuZ80,
    audio3_cpu: CpuZ80,
    hw: TsamuraiHw,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_buf: Vec<i16>,
    cpu_speed_pct: u32,
}

impl TsamuraiDriver {
    /// Creates a new Taito Samurai board instance.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let hw = TsamuraiHw::new(rom_set)?;
        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: crate::z80::power_on(),
            audio1_cpu: crate::z80::power_on(),
            audio2_cpu: crate::z80::power_on(),
            audio3_cpu: crate::z80::power_on(),
            hw,
            fb: Framebuffer::new(SCREEN_W as u32, SCREEN_H as u32),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_buf: Vec::with_capacity(SAMPLES_PER_FRAME_60),
            cpu_speed_pct: config.cpu_speed_percent.clamp(25, 400),
        };
        drv.reset();
        Ok(drv)
    }
}

impl ArcadeDriver for TsamuraiDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Multi-Z80 @ 3 MHz + AY-3-8910 + Dual 8-bit DAC + 256x224 BG/FG/32x32 sprites".to_owned()
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.audio1_cpu.reset();
        self.audio2_cpu.reset();
        self.audio3_cpu.reset();
        self.hw.reset();
        self.mixer.reset();
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_pct = config.cpu_speed_percent.clamp(25, 400);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.update_inputs(input);
        self.audio_buf.clear();

        // 24 MHz / 8 = 3 MHz -> 50,000 cycles per 60 Hz frame.
        let main_cycles = ((50_000u64 * u64::from(self.cpu_speed_pct)) / 100).max(1000);
        let slices = 60u64;
        let ay_clocks = 50_000u32;
        let mut ay_acc = 0u32;
        let mut smp_acc = 0u32;

        for s in 0..slices {
            if s == 54 {
                if render_video {
                    self.hw.render_frame(&mut self.fb);
                }
                if self.hw.nmi_enabled {
                    self.main_cpu.nmi();
                }
                if self.hw.variant.is_m660_hw() && !self.hw.audio3_rom.is_empty() {
                    self.audio3_cpu.nmi();
                }
            }
            if self.hw.variant == TsamuraiVariant::VsGongF
                && ((s == 20 || s == 40 || s == 59) && self.hw.vsgongf_snd_nmi_en
                    || self.hw.vsgongf_snd_nmi_pending)
            {
                self.hw.vsgongf_snd_nmi_pending = false;
                self.audio1_cpu.nmi();
            }

            let step = main_cycles / slices;
            {
                let target = self.main_cpu.cycles() + step;
                let mut bus = TsamuraiMainBus(&mut self.hw);
                self.main_cpu.run(&mut bus, target);
            }
            if !self.hw.audio1_rom.is_empty() {
                let target = self.audio1_cpu.cycles() + (50_000 / slices);
                let mut bus = TsamuraiAudio1Bus(&mut self.hw);
                self.audio1_cpu.run(&mut bus, target);
            }
            if !self.hw.audio2_rom.is_empty() {
                let target = self.audio2_cpu.cycles() + (50_000 / slices);
                let mut bus = TsamuraiAudio2Bus(&mut self.hw);
                self.audio2_cpu.run(&mut bus, target);
            }
            if self.hw.variant.is_m660_hw() && !self.hw.audio3_rom.is_empty() {
                let target = self.audio3_cpu.cycles() + (50_000 / slices);
                let mut bus = TsamuraiAudio3Bus(&mut self.hw);
                self.audio3_cpu.run(&mut bus, target);
            }

            ay_acc += ay_clocks;
            let ticks = ay_acc / (slices as u32);
            ay_acc %= slices as u32;
            self.hw.ay.clock_many(ticks);

            if render_audio {
                smp_acc += SAMPLES_PER_FRAME_60 as u32;
                while smp_acc >= slices as u32 {
                    smp_acc -= slices as u32;
                    // Hardware routes AY-3-8910 and both 8-bit R2R DACs at 0.1 gain each.
                    let ay_s = (f64::from(self.hw.ay.output()) * 0.1 * SSG) as i32;
                    let d1 = (i32::from(self.hw.dac1) - 128) * route(0.1, DAC);
                    let d2 = (i32::from(self.hw.dac2) - 128) * route(0.1, DAC);
                    self.audio_buf.push(half(ay_s + d1 + d2));
                }
            }
        }

        if render_audio {
            self.mixer.begin_frame(SAMPLES_PER_FRAME_60);
            self.mixer.mix_resampled_mono(&self.audio_buf, DOUBLE);
            self.mixer.finish_frame(false);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.main_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TSAM", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio1_cpu.state(io);
            self.audio2_cpu.state(io);
            self.audio3_cpu.state(io);
            self.hw.state(io);
            self.mixer.state(io);
        });
    }
}

/// Constructs a Taito Samurai board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing or invalid.
pub fn create_tsamurai_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(TsamuraiDriver::new(rom_set, config)?))
}

// ============================================================================
// 3. Taito Super Qix / Prebillian / Vs. Hot Smash (`superqix`)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SuperQixVariant {
    Sqix8751,
    Sqix8031,
    SqixNoMcu,
    PbillianMcu,
    PbillianNoMcu,
    Hotsmash,
}

impl SuperQixVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "pbillian" => Self::PbillianMcu,
            "pbillianb" => Self::PbillianNoMcu,
            "hotsmash" => Self::Hotsmash,
            "sqixb1" => Self::Sqix8031,
            "sqixb2" | "perestro" | "perestrof" => Self::SqixNoMcu,
            _ => Self::Sqix8751,
        }
    }

    const fn is_pbillian_hw(self) -> bool {
        matches!(self, Self::PbillianMcu | Self::PbillianNoMcu | Self::Hotsmash)
    }

    const fn has_mcs51(self) -> bool {
        matches!(self, Self::Sqix8751 | Self::Sqix8031)
    }

    const fn has_m6805(self) -> bool {
        matches!(self, Self::PbillianMcu | Self::Hotsmash)
    }
}

#[inline]
fn sqix_bbggrrii_to_rgba(raw: u8) -> [u8; 4] {
    let i = raw & 0x03;
    let r = (raw) & 0x0C;
    let g = (raw >> 2) & 0x0C;
    let b = (raw >> 4) & 0x0C;
    [pal4bit(r | i), pal4bit(g | i), pal4bit(b | i), 0xFF]
}

struct SuperQixHw {
    variant: SuperQixVariant,
    main_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    has_mcu_rom: bool,
    gfx1: Vec<u8>,
    gfx2: Vec<u8>,
    gfx3: Vec<u8>,
    samples_rom: Vec<u8>,

    // Main RAM & VRAM
    spr_ram: [u8; 0x0100],
    extra_vram: [u8; 0x0700],
    video_ram: [u8; 0x0800],
    work_ram: [u8; 0x1000],
    palette_ram: [u8; 0x0200],
    palette_rgba: [[u8; 4]; 0x0200],
    bitmap0: Vec<u8>, // 0x7000 bytes (256x224 4bpp packed)
    bitmap1: Vec<u8>, // 0x7000 bytes

    // Control registers
    rom_bank: u8,
    gfx_bank: u8,
    show_bitmap: bool,
    nmi_mask: bool,
    flip_screen: bool,
    vblank: bool,
    pb_irq_pending: bool,
    z80_reset_held: bool,
    z80_reset_pending: bool,

    // MCU communication
    from_mcu: u8,
    from_z80: u8,
    z80_has_written: bool,
    mcu_has_written: bool,
    // 8751 / 8031 state
    port2_raw: u8,
    bl_port1: u8,
    bl_fake_port2: u8,
    bl_port3_out: u8,
    // 68705 (Prebillian / Hot Smash) state
    m6805_porta_in: u8,
    m6805_portb_out: u8,
    m6805_portc_out: u8,
    m6805_irq: bool,
    dial_pos: [u8; 2],

    // Audio
    ay1: Ym2149,
    ay2: Ym2149,
    ay1_addr: u8,
    ay2_addr: u8,
    sample_pos: usize,
    sample_end: usize,
    sample_frac: u32,

    // Inputs
    p1: u8,
    p2: u8,
    system: u8,
    dsw1: u8,
    dsw2: u8,
    pb_buttons: u8,
}

impl SuperQixHw {
    fn new(rom_set: &LoadedRomSet) -> Result<Self, String> {
        let variant = SuperQixVariant::from_shortname(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let mcu_rom = rom_set.region("mcu").map_or_else(Vec::new, <[u8]>::to_vec);
        let has_mcu_rom = (variant.has_mcs51() || variant.has_m6805())
            && !mcu_rom.is_empty()
            && mcu_rom.iter().any(|&b| b != 0 && b != 0xFF);
        let gfx1 = rom_set.region("gfx1").map_or_else(Vec::new, <[u8]>::to_vec);
        let gfx2 = rom_set.region("gfx2").map_or_else(Vec::new, <[u8]>::to_vec);
        let gfx3 = rom_set.region("gfx3").map_or_else(Vec::new, <[u8]>::to_vec);
        let samples_rom = rom_set.region("samples").map_or_else(Vec::new, <[u8]>::to_vec);

        let (dsw1, dsw2) = if variant.is_pbillian_hw() { (0xBF, 0x9F) } else { (0xF6, 0xFF) };

        let palette_rgba = [[0u8, 0, 0, 0xFF]; 0x0200];

        Ok(Self {
            variant,
            main_rom,
            mcu_rom,
            has_mcu_rom,
            gfx1,
            gfx2,
            gfx3,
            samples_rom,
            spr_ram: [0; 0x0100],
            extra_vram: [0; 0x0700],
            video_ram: [0; 0x0800],
            work_ram: [0; 0x1000],
            palette_ram: [0; 0x0200],
            palette_rgba,
            bitmap0: vec![0; 0x7000],
            bitmap1: vec![0; 0x7000],
            rom_bank: 0,
            gfx_bank: 0,
            show_bitmap: false,
            nmi_mask: false,
            flip_screen: false,
            vblank: false,
            pb_irq_pending: false,
            z80_reset_held: false,
            z80_reset_pending: false,
            from_mcu: 0,
            from_z80: 0,
            z80_has_written: false,
            mcu_has_written: false,
            port2_raw: 0xFF,
            bl_port1: 0xFF,
            bl_fake_port2: 0xFF,
            bl_port3_out: 0xFF,
            m6805_porta_in: 0xFF,
            m6805_portb_out: 0xFF,
            m6805_portc_out: 0xFF,
            m6805_irq: false,
            dial_pos: [0x38, 0x38],
            ay1: Ym2149::ay38910(),
            ay2: Ym2149::ay38910(),
            ay1_addr: 0,
            ay2_addr: 0,
            sample_pos: 0,
            sample_end: 0,
            sample_frac: 0,
            p1: 0xFF,
            p2: 0xFF,
            system: 0xFF,
            dsw1,
            dsw2,
            pb_buttons: 0xFF,
        })
    }

    fn reset(&mut self) {
        self.spr_ram.fill(0);
        self.extra_vram.fill(0);
        self.video_ram.fill(0);
        self.work_ram.fill(0);
        self.palette_ram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.bitmap0.fill(0);
        self.bitmap1.fill(0);
        self.rom_bank = 0;
        self.gfx_bank = 0;
        self.show_bitmap = false;
        self.nmi_mask = false;
        self.flip_screen = false;
        self.vblank = false;
        self.pb_irq_pending = false;
        self.z80_reset_held = false;
        self.z80_reset_pending = false;
        self.from_mcu = 0;
        self.from_z80 = 0;
        self.z80_has_written = false;
        self.mcu_has_written = false;
        self.port2_raw = 0xFF;
        self.bl_port1 = 0xFF;
        self.bl_fake_port2 = 0xFF;
        self.bl_port3_out = 0xFF;
        self.m6805_porta_in = 0xFF;
        self.m6805_portb_out = 0xFF;
        self.m6805_portc_out = 0xFF;
        self.m6805_irq = false;
        self.dial_pos = [0x38, 0x38];
        self.ay1 = Ym2149::ay38910();
        self.ay2 = Ym2149::ay38910();
        self.ay1_addr = 0;
        self.ay2_addr = 0;
        self.sample_pos = 0;
        self.sample_end = 0;
        self.sample_frac = 0;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let pad1 = input.pads[0];
        let pad2 = input.pads[1];

        let mut p1 = 0xFFu8;
        if pad1.has(ArcadePad::UP) {
            p1 &= !0x01;
        }
        if pad1.has(ArcadePad::DOWN) {
            p1 &= !0x02;
        }
        if pad1.has(ArcadePad::LEFT) {
            p1 &= !0x04;
        }
        if pad1.has(ArcadePad::RIGHT) {
            p1 &= !0x08;
        }
        if pad1.has(ArcadePad::BTN1) {
            p1 &= !0x10;
        }
        if pad1.has(ArcadePad::BTN2) {
            p1 &= !0x20;
        }
        if input.service_active || pad1.has(ArcadePad::TEST) {
            p1 &= !0x80;
        }
        self.p1 = p1;

        let mut p2 = 0xFFu8;
        if pad2.has(ArcadePad::UP) {
            p2 &= !0x01;
        }
        if pad2.has(ArcadePad::DOWN) {
            p2 &= !0x02;
        }
        if pad2.has(ArcadePad::LEFT) {
            p2 &= !0x04;
        }
        if pad2.has(ArcadePad::RIGHT) {
            p2 &= !0x08;
        }
        if pad2.has(ArcadePad::BTN1) {
            p2 &= !0x10;
        }
        if pad2.has(ArcadePad::BTN2) {
            p2 &= !0x20;
        }
        self.p2 = p2;

        if self.variant.is_pbillian_hw() {
            let mut sys = 0x7Fu8;
            if pad1.has(ArcadePad::SERVICE) || input.service_active {
                sys &= !0x02;
            }
            if pad2.has(ArcadePad::START) {
                sys &= !0x04;
            }
            if pad1.has(ArcadePad::START) {
                sys &= !0x08;
            }
            if pad2.has(ArcadePad::COIN) {
                sys &= !0x10;
            }
            if pad1.has(ArcadePad::COIN) {
                sys &= !0x20;
            }
            self.system = sys;

            let mut btns = 0x3Fu8;
            if pad1.has(ArcadePad::BTN1) || input.pointer.left {
                btns &= !0x01;
            }
            if pad1.has(ArcadePad::BTN2) || input.pointer.right {
                btns &= !0x02;
            }
            self.pb_buttons = btns;

            let mut dx = input.pointer.dx as i32 + input.axis_turn(0, 0, 5);
            if pad1.has(ArcadePad::LEFT) {
                dx -= 3;
            }
            if pad1.has(ArcadePad::RIGHT) {
                dx += 3;
            }
            self.dial_pos[0] = self.dial_pos[0].wrapping_add(dx as u8);
        } else {
            let mut sys = 0x7Fu8;
            if pad1.has(ArcadePad::COIN) {
                sys &= !0x01;
            }
            if pad2.has(ArcadePad::COIN) {
                sys &= !0x02;
            }
            if pad1.has(ArcadePad::START) {
                sys &= !0x04;
            }
            if pad2.has(ArcadePad::START) {
                sys &= !0x08;
            }
            if pad1.has(ArcadePad::SERVICE) {
                sys &= !0x10;
            }
            if input.service_active || pad1.has(ArcadePad::TEST) {
                sys &= !0x40;
            }
            self.system = sys;
        }
    }

    fn sqix_system_port(&self) -> u8 {
        let mut v = self.system & 0x7F;
        if self.z80_has_written {
            v |= 0x80;
        }
        v
    }

    fn sqix_p1_port(&self) -> u8 {
        let mut v = self.p1;
        if self.vblank {
            v &= !0x40;
        } else {
            v |= 0x40;
        }
        v
    }

    fn sqix_p2_port(&self) -> u8 {
        let mut v = self.p2 & 0x3F;
        if self.mcu_has_written {
            v |= 0x40;
        }
        if self.z80_has_written {
            v |= 0x80;
        }
        v
    }

    fn pb_ay_porta(&self) -> u8 {
        let mut v = self.pb_buttons & 0x3F;
        if !self.has_mcu_rom {
            // Bootleg without MCU ties bit 6 high (Z80->MCU free) and bit 7 low (MCU ready).
            v |= 0x40;
        } else {
            if !self.z80_has_written {
                v |= 0x40;
            }
            if !self.mcu_has_written {
                v |= 0x80;
            }
        }
        v
    }

    fn pb_ay_portb(&self) -> u8 {
        let mut v = self.system & 0x7F;
        if !self.vblank {
            v |= 0x80;
        }
        v
    }

    fn mcu_port2_w(&mut self, data: u8) {
        let changed = self.port2_raw ^ data;
        self.port2_raw = data;
        // Falling edge of bit 0 clocks 74LS174 @1J.
        if (changed & 0x01) != 0 && (data & 0x01) == 0 {
            self.flip_screen = (data & 0x10) != 0;
            let new_reset_held = (data & 0x20) == 0;
            if self.z80_reset_held && !new_reset_held {
                self.z80_reset_pending = true;
            }
            self.z80_reset_held = new_reset_held;
            self.mcu_has_written = (data & 0x40) != 0;
        }
        // Falling edge of bit 7 clears z80->mcu semaphore.
        if (changed & 0x80) != 0 && (data & 0x80) == 0 {
            self.z80_has_written = false;
        }
    }

    fn main_read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => read_byte(&self.main_rom, usize::from(addr)),
            0x8000..=0xBFFF => {
                let bank_mask = if self.variant.is_pbillian_hw() { 1 } else { 3 };
                let bank = usize::from(self.rom_bank & bank_mask);
                let off = 0x10000 + bank * 0x4000 + usize::from(addr - 0x8000);
                read_byte(&self.main_rom, off)
            }
            0xE000..=0xE0FF => self.spr_ram[usize::from(addr - 0xE000)],
            0xE100..=0xE7FF => self.extra_vram[usize::from(addr - 0xE100)],
            0xE800..=0xEFFF => self.video_ram[usize::from(addr - 0xE800)],
            0xF000..=0xFFFF => self.work_ram[usize::from(addr - 0xF000)],
            _ => 0xFF,
        }
    }

    fn main_write(&mut self, addr: u16, val: u8) {
        match addr {
            0xE000..=0xE0FF => self.spr_ram[usize::from(addr - 0xE000)] = val,
            0xE100..=0xE7FF => self.extra_vram[usize::from(addr - 0xE100)] = val,
            0xE800..=0xEFFF => self.video_ram[usize::from(addr - 0xE800)] = val,
            0xF000..=0xFFFF => self.work_ram[usize::from(addr - 0xF000)] = val,
            _ => {}
        }
    }

    fn main_in(&mut self, port: u16) -> u8 {
        if self.variant.is_pbillian_hw() {
            match port {
                0x0000..=0x01FF => self.palette_ram[usize::from(port)],
                0x0401 => {
                    self.ay1.set_port_a(self.pb_ay_porta());
                    self.ay1.set_port_b(self.pb_ay_portb());
                    self.ay1.read(self.ay1_addr)
                }
                0x0408 if self.has_mcu_rom => {
                    self.mcu_has_written = false;
                    self.from_mcu
                }
                0x0418 => {
                    self.pb_irq_pending = false;
                    if self.has_mcu_rom { 0xFF } else { self.pb_ay_portb() }
                }
                0x0C00 if self.variant == SuperQixVariant::PbillianNoMcu => self.dsw1,
                0x0C01 if self.variant == SuperQixVariant::PbillianNoMcu => self.dsw2,
                0x0C06 if self.variant == SuperQixVariant::PbillianNoMcu => self.p1,
                0x0C07 if self.variant == SuperQixVariant::PbillianNoMcu => self.p2,
                _ => 0xFF,
            }
        } else {
            match port {
                0x0000..=0x00FF => self.palette_ram[usize::from(port)],
                0x0401 => {
                    self.ay1.set_port_a(self.sqix_p1_port());
                    self.ay1.set_port_b(self.sqix_p2_port());
                    self.ay1.read(self.ay1_addr)
                }
                0x0405 => {
                    self.ay2.set_port_a(self.dsw2);
                    let pb =
                        if self.has_mcu_rom { self.from_mcu } else { self.dsw1.reverse_bits() };
                    self.ay2.set_port_b(pb);
                    self.ay2.read(self.ay2_addr)
                }
                0x0408 => {
                    if self.has_mcu_rom {
                        self.z80_has_written = true;
                    }
                    0x00
                }
                0x0418 => {
                    if self.has_mcu_rom {
                        0xFF
                    } else {
                        self.sqix_system_port()
                    }
                }
                0x0800..=0x77FF => self.bitmap0[usize::from(port - 0x0800)],
                0x8800..=0xF7FF => self.bitmap1[usize::from(port - 0x8800)],
                _ => 0xFF,
            }
        }
    }

    fn main_out(&mut self, port: u16, val: u8) {
        if self.variant.is_pbillian_hw() {
            match port {
                0x0000..=0x01FF => {
                    let idx = usize::from(port);
                    self.palette_ram[idx] = val;
                    self.palette_rgba[idx] = sqix_bbggrrii_to_rgba(val);
                }
                0x0402 => self.ay1.write(self.ay1_addr, val),
                0x0403 => self.ay1_addr = val & 0x0F,
                0x0408 if self.has_mcu_rom => {
                    self.from_z80 = val;
                    self.z80_has_written = true;
                    self.m6805_irq = true;
                }
                0x0410 => {
                    self.rom_bank = (val >> 3) & 1;
                    self.nmi_mask = (val & 0x10) != 0;
                    self.flip_screen = (val & 0x20) != 0;
                }
                0x041A => {
                    let start = usize::from(val) << 7;
                    if start < self.samples_rom.len() {
                        let mut end = start;
                        while end < self.samples_rom.len() && self.samples_rom[end] != 0xFF {
                            end += 1;
                        }
                        self.sample_pos = start;
                        self.sample_end = end;
                    }
                }
                _ => {}
            }
        } else {
            match port {
                0x0000..=0x00FF => {
                    let idx = usize::from(port);
                    self.palette_ram[idx] = val;
                    self.palette_rgba[idx] = sqix_bbggrrii_to_rgba(val);
                }
                0x0402 => self.ay1.write(self.ay1_addr, val),
                0x0403 => self.ay1_addr = val & 0x0F,
                0x0406 => {
                    self.ay2.write(self.ay2_addr, val);
                    if self.ay2_addr == 15 && self.has_mcu_rom {
                        self.from_z80 = val;
                    }
                }
                0x0407 => self.ay2_addr = val & 0x0F,
                0x0410 => {
                    self.gfx_bank = val & 0x03;
                    self.show_bitmap = (val & 0x04) != 0;
                    self.nmi_mask = (val & 0x08) != 0;
                    self.rom_bank = (val >> 4) & 0x03;
                }
                0x0800..=0x77FF => self.bitmap0[usize::from(port - 0x0800)] = val,
                0x8800..=0xF7FF => self.bitmap1[usize::from(port - 0x8800)] = val,
                _ => {}
            }
        }
    }

    #[inline]
    fn packed_4bpp_8x8(rom: &[u8], code: usize, px: usize, py: usize) -> u8 {
        let byte = read_byte(rom, code * 32 + py * 4 + (px >> 1));
        if (px & 1) == 0 { byte >> 4 } else { byte & 0x0F }
    }

    #[inline]
    fn packed_4bpp_16x16(rom: &[u8], code: usize, px: usize, py: usize) -> u8 {
        // MAME spritelayout: x >= 8 adds 32 bytes; y >= 8 adds 64 bytes (16*4)
        let off = code * 128 + (py >> 3) * 64 + (px >> 3) * 32 + (py & 7) * 4 + ((px & 7) >> 1);
        let byte = read_byte(rom, off);
        if (px & 1) == 0 { byte >> 4 } else { byte & 0x0F }
    }

    fn render_frame(&self, fb: &mut Framebuffer) {
        let dst = fb.rgba_mut();

        if self.variant.is_pbillian_hw() {
            // Background tilemap (palette base 256).
            for sy in 0..SCREEN_H {
                let raw_y = if self.flip_screen { 255 - (sy + 16) } else { sy + 16 };
                let row_start = sy * SCREEN_W * 4;
                for sx in 0..SCREEN_W {
                    let raw_x = if self.flip_screen { 255 - sx } else { sx };
                    let tile_idx = (raw_y >> 3) * 32 + (raw_x >> 3);
                    let attr = self.video_ram[tile_idx + 0x400];
                    let code = usize::from(self.video_ram[tile_idx]) + 256 * usize::from(attr & 7);
                    let color = usize::from(attr >> 4);
                    let pen = Self::packed_4bpp_8x8(&self.gfx1, code, raw_x & 7, raw_y & 7);
                    let rgba = self.palette_rgba[(256 + color * 16 + usize::from(pen)) & 0x1FF];
                    let p = row_start + sx * 4;
                    dst[p..p + 4].copy_from_slice(&rgba);
                }
            }
            // Sprites (palette base 0).
            for offs in (0..0x100).step_by(4) {
                let s0 = self.spr_ram[offs];
                let s1 = self.spr_ram[offs + 1];
                let s2 = self.spr_ram[offs + 2];
                let s3 = self.spr_ram[offs + 3];
                let code = usize::from((s0 & 0xFC) >> 2) + 64 * usize::from(s3 & 0x0F);
                let color = usize::from(s3 >> 4);
                let mut sx = i32::from(s1) + 256 * i32::from(s0 & 1);
                let mut sy = i32::from(s2);
                if self.flip_screen {
                    sx = 240 - sx;
                    sy = 240 - sy;
                }
                for dy in 0..16i32 {
                    let py = sy + dy - 16;
                    if !(0..SCREEN_H as i32).contains(&py) {
                        continue;
                    }
                    let ty = if self.flip_screen { 15 - dy } else { dy } as usize;
                    for dx in 0..16i32 {
                        let px = sx + dx;
                        if !(0..SCREEN_W as i32).contains(&px) {
                            continue;
                        }
                        let tx = if self.flip_screen { 15 - dx } else { dx } as usize;
                        let pen = Self::packed_4bpp_16x16(&self.gfx1, code, tx, ty);
                        if pen != 0 {
                            let rgba = self.palette_rgba[(color * 16 + usize::from(pen)) & 0x1FF];
                            let p = (py as usize * SCREEN_W + px as usize) * 4;
                            dst[p..p + 4].copy_from_slice(&rgba);
                        }
                    }
                }
            }
            return;
        }

        // Super Qix rendering:
        // 1. BG tilemap layer 1 (group 0 tiles, or all background pixels).
        let draw_bg = |want_group: u8, transparent: bool, dst: &mut [u8]| {
            for sy in 0..SCREEN_H {
                let raw_y = if self.flip_screen { 255 - (sy + 16) } else { sy + 16 };
                let row_start = sy * SCREEN_W * 4;
                for sx in 0..SCREEN_W {
                    let raw_x = if self.flip_screen { 255 - sx } else { sx };
                    let tile_idx = (raw_y >> 3) * 32 + (raw_x >> 3);
                    let attr = self.video_ram[tile_idx + 0x400];
                    let group = (attr & 0x08) >> 3;
                    if transparent && group != want_group {
                        continue;
                    }
                    let bank = if (attr & 0x04) != 0 { 0 } else { 1 };
                    let mut code =
                        usize::from(self.video_ram[tile_idx]) + 256 * usize::from(attr & 3);
                    let rom = if bank == 0 {
                        &self.gfx1
                    } else {
                        code += 1024 * usize::from(self.gfx_bank);
                        &self.gfx2
                    };
                    let pen = Self::packed_4bpp_8x8(rom, code, raw_x & 7, raw_y & 7);
                    if !transparent || pen != 0 {
                        let color = usize::from(attr >> 4);
                        let rgba = self.palette_rgba[(color * 16 + usize::from(pen)) & 0xFF];
                        let p = row_start + sx * 4;
                        dst[p..p + 4].copy_from_slice(&rgba);
                    }
                }
            }
        };

        draw_bg(0, false, dst);

        // 2. Foreground 4bpp bitmap (active page).
        let bmp = if self.show_bitmap { &self.bitmap1 } else { &self.bitmap0 };
        for sy in 0..SCREEN_H {
            let src_y = if self.flip_screen { SCREEN_H - 1 - sy } else { sy };
            let row_start = sy * SCREEN_W * 4;
            for sx in 0..SCREEN_W {
                let src_x = if self.flip_screen { SCREEN_W - 1 - sx } else { sx };
                let byte = bmp[src_y * 128 + (src_x >> 1)];
                let pen = if (src_x & 1) == 0 { byte >> 4 } else { byte & 0x0F };
                if pen != 0 {
                    let rgba = self.palette_rgba[usize::from(pen)];
                    let p = row_start + sx * 4;
                    dst[p..p + 4].copy_from_slice(&rgba);
                }
            }
        }

        // 3. Sprites (64 entries of 16x16).
        for offs in (0..0x100).step_by(4) {
            let s0 = self.spr_ram[offs];
            let s1 = self.spr_ram[offs + 1];
            let s2 = self.spr_ram[offs + 2];
            let s3 = self.spr_ram[offs + 3];
            let code = usize::from(s0) + 256 * usize::from(s3 & 1);
            let color = usize::from(s3 >> 4);
            let mut fx = (s3 & 0x04) != 0;
            let mut fy = (s3 & 0x08) != 0;
            let mut sx = i32::from(s1);
            let mut sy = i32::from(s2);
            if self.flip_screen {
                sx = 240 - sx;
                sy = 240 - sy;
                fx = !fx;
                fy = !fy;
            }
            for dy in 0..16i32 {
                let py = sy + dy - 16;
                if !(0..SCREEN_H as i32).contains(&py) {
                    continue;
                }
                let ty = if fy { 15 - dy } else { dy } as usize;
                for dx in 0..16i32 {
                    let px = sx + dx;
                    if !(0..SCREEN_W as i32).contains(&px) {
                        continue;
                    }
                    let tx = if fx { 15 - dx } else { dx } as usize;
                    let pen = Self::packed_4bpp_16x16(&self.gfx3, code, tx, ty);
                    if pen != 0 {
                        let rgba = self.palette_rgba[(color * 16 + usize::from(pen)) & 0xFF];
                        let p = (py as usize * SCREEN_W + px as usize) * 4;
                        dst[p..p + 4].copy_from_slice(&rgba);
                    }
                }
            }
        }

        // 4. High-priority BG tiles (group 1) drawn over bitmap and sprites.
        draw_bg(1, true, dst);
    }

    fn step_sample_pcm(&mut self) -> i16 {
        if self.sample_pos < self.sample_end {
            let raw = self.samples_rom[self.sample_pos];
            // Advance at 3906.25 Hz relative to 44100 Hz output
            self.sample_frac += 3906;
            while self.sample_frac >= DEFAULT_SAMPLE_RATE {
                self.sample_frac -= DEFAULT_SAMPLE_RATE;
                self.sample_pos += 1;
            }
            ((i32::from(raw) - 128) * 256) as i16
        } else {
            0
        }
    }
}

impl Stateful for SuperQixHw {
    fn state(&mut self, io: &mut StateIo) {
        self.spr_ram.state(io);
        self.extra_vram.state(io);
        self.video_ram.state(io);
        self.work_ram.state(io);
        self.palette_ram.state(io);
        if io.loading() {
            for i in 0..0x0200 {
                self.palette_rgba[i] = sqix_bbggrrii_to_rgba(self.palette_ram[i]);
            }
        }
        self.bitmap0.state(io);
        self.bitmap1.state(io);
        self.rom_bank.state(io);
        self.gfx_bank.state(io);
        self.show_bitmap.state(io);
        self.nmi_mask.state(io);
        self.flip_screen.state(io);
        self.vblank.state(io);
        self.z80_reset_held.state(io);
        self.z80_reset_pending.state(io);
        self.from_mcu.state(io);
        self.from_z80.state(io);
        self.z80_has_written.state(io);
        self.mcu_has_written.state(io);
        self.port2_raw.state(io);
        self.bl_port1.state(io);
        self.bl_fake_port2.state(io);
        self.bl_port3_out.state(io);
        self.m6805_porta_in.state(io);
        self.m6805_portb_out.state(io);
        self.m6805_portc_out.state(io);
        self.m6805_irq.state(io);
        self.dial_pos.state(io);
        self.ay1.state(io);
        self.ay2.state(io);
        self.ay1_addr.state(io);
        self.ay2_addr.state(io);
        let mut sp = self.sample_pos as u32;
        let mut se = self.sample_end as u32;
        sp.state(io);
        se.state(io);
        if io.loading() {
            self.sample_pos = sp as usize;
            self.sample_end = se as usize;
        }
        self.sample_frac.state(io);
    }
}

struct SuperQixZ80Bus<'a>(&'a mut SuperQixHw);
impl BusZ80 for SuperQixZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.main_read(address)
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.0.main_write(address, value);
    }
    fn input(&mut self, port: u16, _at: u64) -> u8 {
        self.0.main_in(port)
    }
    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        self.0.main_out(port, value);
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.pb_irq_pending
    }
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.pb_irq_pending { at } else { u64::MAX }
    }
}

struct SuperQixMcs51Bus<'a>(&'a mut SuperQixHw);
impl Bus8051 for SuperQixMcs51Bus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        if self.0.mcu_rom.is_empty() {
            0xFF
        } else {
            self.0.mcu_rom[usize::from(address) % self.0.mcu_rom.len()]
        }
    }
    fn read_port(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        if self.0.variant == SuperQixVariant::Sqix8031 {
            match port {
                3 => {
                    if (self.0.bl_port1 & 0x10) == 0 {
                        self.0.dsw1
                    } else if (self.0.bl_port1 & 0x20) == 0 {
                        self.0.sqix_system_port()
                    } else if (self.0.bl_port1 & 0x40) == 0 {
                        self.0.from_z80
                    } else {
                        0xFF
                    }
                }
                _ => latch,
            }
        } else {
            match port {
                0 => self.0.sqix_system_port(),
                1 => self.0.dsw1,
                3 => self.0.from_z80,
                _ => latch,
            }
        }
    }
    fn write_port(&mut self, port: u8, value: u8, _at: u64) {
        if self.0.variant == SuperQixVariant::Sqix8031 {
            match port {
                1 => {
                    let changed = self.0.bl_port1 ^ value;
                    self.0.bl_port1 = value;
                    let bit_idx = (value & 0x0E) >> 1;
                    self.0.bl_fake_port2 &= !(1 << bit_idx);
                    self.0.bl_fake_port2 |= (value & 1) << bit_idx;
                    if (changed & 0x80) != 0 && (value & 0x80) != 0 {
                        self.0.from_mcu = self.0.bl_port3_out;
                    }
                    let fake = self.0.bl_fake_port2;
                    self.0.mcu_port2_w(fake);
                }
                3 => self.0.bl_port3_out = value,
                _ => {}
            }
        } else {
            match port {
                2 => self.0.mcu_port2_w(value),
                3 => self.0.from_mcu = value,
                _ => {}
            }
        }
    }
}

struct SuperQixM6805Bus<'a>(&'a mut SuperQixHw);
impl Bus6805 for SuperQixM6805Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        read_byte(&self.0.mcu_rom, usize::from(address))
    }
    fn read_port(&mut self, port: u8, _at: u64) -> u8 {
        match port {
            port6805::A => self.0.m6805_porta_in,
            _ => 0xFF,
        }
    }
    fn write_port(&mut self, port: u8, value: u8, _ddr: u8, _at: u64) {
        match port {
            port6805::B => self.0.m6805_portb_out = value,
            port6805::C => {
                let changed = self.0.m6805_portc_out ^ value;
                self.0.m6805_portc_out = value;
                if (changed & 0x08) != 0 && (value & 0x08) == 0 {
                    match value & 0x07 {
                        0 => self.0.m6805_porta_in = self.0.dsw1,
                        1 => self.0.m6805_porta_in = self.0.dsw2,
                        3 => {
                            self.0.m6805_irq = false;
                            self.0.m6805_porta_in = self.0.from_z80;
                            self.0.z80_has_written = false;
                        }
                        5 => {
                            self.0.from_mcu = self.0.m6805_portb_out;
                            self.0.mcu_has_written = true;
                            self.0.m6805_porta_in = 0xFF;
                        }
                        6 => {
                            // P1 dial quadrature bits + launch
                            self.0.m6805_porta_in = (self.0.dial_pos[0] & 0x0C) | 0xF3;
                        }
                        7 => {
                            self.0.m6805_porta_in = (self.0.dial_pos[1] & 0x0C) | 0xF3;
                        }
                        _ => self.0.m6805_porta_in = 0xFF,
                    }
                }
            }
            _ => {}
        }
    }
    fn irq(&mut self, _at: u64) -> bool {
        self.0.m6805_irq
    }
}

/// Complete Taito Super Qix / Prebillian / Vs. Hot Smash board driver.
pub struct SuperQixDriver {
    desc: &'static RomSetDesc,
    main_cpu: CpuZ80,
    mcs51_cpu: Cpu8051,
    m6805_cpu: Cpu6805,
    hw: SuperQixHw,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_buf: Vec<i16>,
    dc_prev_x: f32,
    dc_prev_y: f32,
    cpu_speed_pct: u32,
}

impl SuperQixDriver {
    /// Creates a new Taito Super Qix / Prebillian board instance.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let hw = SuperQixHw::new(rom_set)?;
        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: crate::z80::power_on(),
            mcs51_cpu: Cpu8051::new(Model8051::I8051),
            m6805_cpu: Cpu6805::new(Model6805::Mc68705P3),
            hw,
            fb: Framebuffer::new(SCREEN_W as u32, SCREEN_H as u32),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_buf: Vec::with_capacity(SAMPLES_PER_FRAME_60),
            dc_prev_x: 0.0,
            dc_prev_y: 0.0,
            cpu_speed_pct: config.cpu_speed_percent.clamp(25, 400),
        };
        drv.reset();
        Ok(drv)
    }
}

impl ArcadeDriver for SuperQixDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.hw.variant.is_pbillian_hw() {
            "Z80 @ 6 MHz + MC68705P5 MCU + AY-3-8910 + PCM Samples + 256x224".to_owned()
        } else if self.hw.has_mcu_rom {
            "Z80 @ 6 MHz + i8751/8031 MCU + 2x AY-3-8910 + Dual 4bpp Bitmap + Tilemap".to_owned()
        } else {
            "Z80 @ 6 MHz + 2x AY-3-8910 + Dual 4bpp Bitmap + Tilemap".to_owned()
        }
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.mcs51_cpu.reset();
        self.hw.reset();
        self.mixer.reset();
        self.dc_prev_x = 0.0;
        self.dc_prev_y = 0.0;
        if self.hw.variant.has_m6805() && self.hw.has_mcu_rom {
            let mut bus = SuperQixM6805Bus(&mut self.hw);
            self.m6805_cpu.reset(&mut bus);
        }
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_pct = config.cpu_speed_percent.clamp(25, 400);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.update_inputs(input);
        self.audio_buf.clear();

        // Main Z80 @ 6 MHz -> 100,000 cycles/frame.
        let main_cycles = ((100_000u64 * u64::from(self.cpu_speed_pct)) / 100).max(1000);
        // i8751 @ 6 MHz / 12 = 500 kHz -> 8,333 machine cycles/frame.
        let mcs51_cycles = 8_333u64;
        // MC68705P5 @ 3 MHz / 4 = 750 kHz -> 12,500 E-cycles/frame.
        let m6805_cycles = 12_500u64;
        // AY-3-8910 @ 1.5 MHz -> 25,000 clocks/frame.
        let ay_clocks = 25_000u32;
        let slices = 120u64;

        let mut ay_acc = 0u32;
        let mut smp_acc = 0u32;
        let mut mcs_acc = 0u64;
        let mut m05_acc = 0u64;

        for s in 0..slices {
            self.hw.vblank = s >= 108;

            if self.hw.variant.is_pbillian_hw() {
                if (s == 29 || s == 59 || s == 89 || s == 108) && self.hw.nmi_mask {
                    if self.hw.variant == SuperQixVariant::PbillianNoMcu {
                        self.hw.pb_irq_pending = true;
                    } else {
                        self.main_cpu.nmi();
                    }
                }
            } else if (s == 29 || s == 59 || s == 89 || s == 119) && self.hw.nmi_mask {
                // Super Qix runs 4 NMIs per frame (240 Hz timer NMI).
                self.main_cpu.nmi();
            }

            if self.hw.z80_reset_pending {
                self.hw.z80_reset_pending = false;
                self.main_cpu.reset();
            }
            if !self.hw.z80_reset_held {
                let target = self.main_cpu.cycles() + (main_cycles / slices);
                let mut bus = SuperQixZ80Bus(&mut self.hw);
                self.main_cpu.run(&mut bus, target);
            }

            if self.hw.variant.has_mcs51() && self.hw.has_mcu_rom {
                mcs_acc += mcs51_cycles;
                let step = mcs_acc / slices;
                mcs_acc %= slices;
                if step > 0 {
                    let target = self.mcs51_cpu.cycles() + step;
                    let mut bus = SuperQixMcs51Bus(&mut self.hw);
                    self.mcs51_cpu.run(&mut bus, target);
                }
            } else if self.hw.variant.has_m6805() && self.hw.has_mcu_rom {
                m05_acc += m6805_cycles;
                let step = m05_acc / slices;
                m05_acc %= slices;
                if step > 0 {
                    let target = self.m6805_cpu.cycles() + step;
                    let mut bus = SuperQixM6805Bus(&mut self.hw);
                    self.m6805_cpu.run(&mut bus, target);
                }
            }

            ay_acc += ay_clocks;
            let ticks = ay_acc / (slices as u32);
            ay_acc %= slices as u32;
            self.hw.ay1.clock_many(ticks);
            if !self.hw.variant.is_pbillian_hw() {
                self.hw.ay2.clock_many(ticks);
            }

            if render_audio {
                smp_acc += SAMPLES_PER_FRAME_60 as u32;
                while smp_acc >= slices as u32 {
                    smp_acc -= slices as u32;
                    let at = |ay: &Ym2149, r: f32| ay.output() * r * SSG as f32;
                    let raw = 0.5
                        * if self.hw.variant.is_pbillian_hw() {
                            at(&self.hw.ay1, 0.30) + 0.50 * f32::from(self.hw.step_sample_pcm())
                        } else {
                            (self.hw.ay1.output_tied() + self.hw.ay2.output_tied())
                                * 0.25
                                * SSG as f32
                        };
                    let y = raw - self.dc_prev_x + 0.995 * self.dc_prev_y;
                    self.dc_prev_x = raw;
                    self.dc_prev_y = y;
                    self.audio_buf.push(y.clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16);
                }
            }
        }

        if render_video {
            self.hw.render_frame(&mut self.fb);
        }
        if render_audio {
            self.mixer.begin_frame(SAMPLES_PER_FRAME_60);
            self.mixer.mix_resampled_mono(&self.audio_buf, DOUBLE);
            self.mixer.finish_frame(false);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SQIX", 2, |io, ver| {
            self.main_cpu.state(io);
            self.mcs51_cpu.state(io);
            self.m6805_cpu.state(io);
            self.hw.state(io);
            self.mixer.state(io);
            if ver >= 2 {
                self.hw.pb_irq_pending.state(io);
                self.dc_prev_x.state(io);
                self.dc_prev_y.state(io);
            } else if io.loading() {
                self.hw.pb_irq_pending = false;
                self.dc_prev_x = 0.0;
                self.dc_prev_y = 0.0;
            }
        });
    }
}

/// Constructs a Taito Super Qix board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing or invalid.
pub fn create_superqix_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SuperQixDriver::new(rom_set, config)?))
}

// ============================================================================
// 4. Taito Legend of Kage / Bygone (`lkage`)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LkageVariant {
    Standard,
    Msm5232,
    Bootleg,
}

impl LkageVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "lkagem" => Self::Msm5232,
            "lkagebl1" | "lkagebl2" | "lkagebl3" | "lkagebl4" => Self::Bootleg,
            _ => Self::Standard,
        }
    }
}

struct LkageHw {
    variant: LkageVariant,
    main_rom: Vec<u8>,
    data_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    gfx_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    has_mcu_rom: bool,
    exrom: Vec<u8>,

    main_ram: [u8; 0x0800],
    palette_ram: [u8; 0x0800],
    palette_rgba: [[u8; 4]; 0x0400],
    vreg: [u8; 4],
    scroll: [u8; 6],
    spr_ram: [u8; 0x0060],
    video_ram: [u8; 0x0C00],
    audio_ram: [u8; 0x0800],

    main_irq: bool,
    audio_irq: bool,
    sound_latch: u8,
    sound_latch_pending: bool,
    sound_nmi_enable: bool,
    sound_nmi_edge: bool,

    // Taito 68705 MCU interface (PB1 host latch, PB2 mcu latch, PC0/PC1 semaphores)
    host_flag: bool,
    mcu_flag: bool,
    host_latch: u8,
    mcu_latch: u8,
    pa_output: u8,
    pb_output: u8,
    latch_driven: bool,
    fake_mcu_val: u8,

    // lkagem exrom offset
    exrom_offs: [u8; 2],

    // Audio chips
    ym1: Ym2203,
    ym2: Ym2203,
    ay1: Ym2149,
    ay2: Ym2149,
    ay1_addr: u8,
    ay2_addr: u8,

    // Inputs
    p1: u8,
    p2: u8,
    sys: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

impl LkageHw {
    fn new(rom_set: &LoadedRomSet) -> Result<Self, String> {
        let variant = LkageVariant::from_shortname(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let data_rom = rom_set.region("data").map_or_else(Vec::new, <[u8]>::to_vec);
        let audio_rom = rom_set.region("audiocpu").map_or_else(Vec::new, <[u8]>::to_vec);
        let gfx_rom = rom_set.require_region("gfx")?.to_vec();
        let mcu_rom = rom_set.region("bmcu:mcu").map_or_else(Vec::new, <[u8]>::to_vec);
        let has_mcu_rom = variant != LkageVariant::Bootleg
            && mcu_rom.len() >= 0x800
            && mcu_rom.iter().any(|&b| b != 0 && b != 0xFF);
        let exrom = rom_set.region("exrom").map_or_else(Vec::new, <[u8]>::to_vec);

        let palette_rgba = [[0u8, 0, 0, 0xFF]; 0x0400];

        let mut hw = Self {
            variant,
            main_rom,
            data_rom,
            audio_rom,
            gfx_rom,
            mcu_rom,
            has_mcu_rom,
            exrom,
            main_ram: [0; 0x0800],
            palette_ram: [0; 0x0800],
            palette_rgba,
            vreg: [0; 4],
            scroll: [0; 6],
            spr_ram: [0; 0x0060],
            video_ram: [0xFF; 0x0C00],
            audio_ram: [0; 0x0800],
            main_irq: false,
            audio_irq: false,
            sound_latch: 0,
            sound_latch_pending: false,
            sound_nmi_enable: false,
            sound_nmi_edge: false,
            host_flag: false,
            mcu_flag: false,
            host_latch: 0xFF,
            mcu_latch: 0xFF,
            pa_output: 0xFF,
            pb_output: 0xFF,
            latch_driven: false,
            fake_mcu_val: 0,
            exrom_offs: [0; 2],
            ym1: Ym2203::new(),
            ym2: Ym2203::new(),
            ay1: Ym2149::new(),
            ay2: Ym2149::new(),
            ay1_addr: 0,
            ay2_addr: 0,
            p1: 0xFF,
            p2: 0xFF,
            sys: 0x0B,
            dsw1: 0x7F,
            dsw2: 0x00,
            dsw3: 0xFF,
        };
        hw.reset();
        Ok(hw)
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.palette_ram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.vreg = [0; 4];
        self.scroll = [0; 6];
        self.spr_ram.fill(0);
        self.video_ram.fill(0xFF);
        self.audio_ram.fill(0);
        self.main_irq = false;
        self.audio_irq = false;
        self.sound_latch = 0;
        self.sound_latch_pending = false;
        self.sound_nmi_enable = false;
        self.sound_nmi_edge = false;
        self.host_flag = false;
        self.mcu_flag = false;
        self.host_latch = 0xFF;
        self.mcu_latch = 0xFF;
        self.pa_output = 0xFF;
        self.pb_output = 0xFF;
        self.latch_driven = false;
        self.fake_mcu_val = 0;
        self.exrom_offs = [0; 2];
        self.ym1.reset();
        self.ym2.reset();
        self.ay1 = Ym2149::new();
        self.ay2 = Ym2149::new();
        self.ay1_addr = 0;
        self.ay2_addr = 0;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let pad1 = input.pads[0];
        let pad2 = input.pads[1];
        let mut p1 = 0xFFu8;
        if pad1.has(ArcadePad::BTN1) {
            p1 &= !0x01;
        }
        if pad1.has(ArcadePad::BTN2) {
            p1 &= !0x02;
        }
        if pad1.has(ArcadePad::LEFT) {
            p1 &= !0x04;
        }
        if pad1.has(ArcadePad::RIGHT) {
            p1 &= !0x08;
        }
        if pad1.has(ArcadePad::DOWN) {
            p1 &= !0x10;
        }
        if pad1.has(ArcadePad::UP) {
            p1 &= !0x20;
        }
        self.p1 = p1;

        let mut p2 = 0xFFu8;
        if pad2.has(ArcadePad::BTN1) {
            p2 &= !0x01;
        }
        if pad2.has(ArcadePad::BTN2) {
            p2 &= !0x02;
        }
        if pad2.has(ArcadePad::LEFT) {
            p2 &= !0x04;
        }
        if pad2.has(ArcadePad::RIGHT) {
            p2 &= !0x08;
        }
        if pad2.has(ArcadePad::DOWN) {
            p2 &= !0x10;
        }
        if pad2.has(ArcadePad::UP) {
            p2 &= !0x20;
        }
        self.p2 = p2;

        // SYSTEM (0xF083):
        // 0x01 = START1 (ACTIVE_LOW), 0x02 = START2 (ACTIVE_LOW),
        // 0x04 = SERVICE1 (ACTIVE_HIGH), 0x08 = TILT (ACTIVE_LOW),
        // 0x10 = COIN1 (ACTIVE_HIGH), 0x20 = COIN2 (ACTIVE_HIGH).
        let mut sys = 0x0Bu8;
        if pad1.has(ArcadePad::START) {
            sys &= !0x01;
        }
        if pad2.has(ArcadePad::START) {
            sys &= !0x02;
        }
        if pad1.has(ArcadePad::SERVICE) || input.service_active {
            sys |= 0x04;
        }
        if pad1.has(ArcadePad::COIN) {
            sys |= 0x10;
        }
        if pad2.has(ArcadePad::COIN) {
            sys |= 0x20;
        }
        self.sys = sys;
    }

    fn update_palette_entry(&mut self, offset: usize) {
        let idx = offset >> 1;
        let lo = u16::from(self.palette_ram[idx * 2]);
        let hi = u16::from(self.palette_ram[idx * 2 + 1]);
        let word = (hi << 8) | lo;
        let r = pal4bit(((word >> 8) & 0x0F) as u8);
        let g = pal4bit(((word >> 4) & 0x0F) as u8);
        let b = pal4bit((word & 0x0F) as u8);
        self.palette_rgba[idx] = [r, g, b, 0xFF];
    }

    fn mcu_data_r(&mut self) -> u8 {
        if self.has_mcu_rom {
            self.mcu_flag = false;
            self.mcu_latch
        } else {
            match self.fake_mcu_val {
                0x01 => self.fake_mcu_val.wrapping_sub(1),
                0x90 => self.fake_mcu_val.wrapping_add(0x43),
                0xA6 => self.fake_mcu_val.wrapping_add(0x27),
                0x34 => self.fake_mcu_val.wrapping_add(0x7F),
                0x48 => self.fake_mcu_val.wrapping_add(0xB7),
                v => v,
            }
        }
    }

    fn mcu_data_w(&mut self, val: u8) {
        if self.has_mcu_rom {
            self.host_flag = true;
            self.host_latch = val;
        } else {
            self.fake_mcu_val = val;
        }
    }

    fn mcu_status_r(&self) -> u8 {
        if self.has_mcu_rom {
            let mut s = 0u8;
            if !self.host_flag {
                s |= 0x01;
            }
            if self.mcu_flag {
                s |= 0x02;
            }
            s
        } else {
            0x03
        }
    }

    fn update_sound_nmi(&mut self, was_active: bool) {
        let now_active = self.sound_latch_pending && self.sound_nmi_enable;
        if !was_active && now_active {
            self.sound_nmi_edge = true;
        }
    }

    fn main_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0xDFFF => read_byte(&self.main_rom, usize::from(addr)),
            0xE000..=0xE7FF => self.main_ram[usize::from(addr - 0xE000)],
            0xE800..=0xEFFF => self.palette_ram[usize::from(addr - 0xE800)],
            0xF000..=0xF003 => self.vreg[usize::from(addr - 0xF000)],
            0xF061 => 0xFF, // sound status ready
            0xF062 if self.variant != LkageVariant::Msm5232 => self.mcu_data_r(),
            0xF080 => self.dsw1,
            0xF081 => self.dsw2,
            0xF082 => self.dsw3,
            0xF083 => self.sys,
            0xF084 => self.p1,
            0xF086 => self.p2,
            0xF087 if self.variant != LkageVariant::Msm5232 => self.mcu_status_r(),
            0xF0A0 if self.variant == LkageVariant::Msm5232 => {
                let off =
                    (usize::from(self.exrom_offs[1] & 0x3F) << 8) | usize::from(self.exrom_offs[0]);
                read_byte(&self.exrom, off)
            }
            0xF0A3 => 0xFF, // watchdog
            0xF0C0..=0xF0C5 => self.scroll[usize::from(addr - 0xF0C0)],
            0xF0E0 if self.variant == LkageVariant::Msm5232 => self.mcu_data_r(),
            0xF0E1 if self.variant == LkageVariant::Msm5232 => self.mcu_status_r(),
            0xF400..=0xFFFF => self.video_ram[usize::from(addr - 0xF400)],
            _ => 0xFF,
        }
    }

    fn main_write(&mut self, addr: u16, val: u8) {
        match addr {
            0xE000..=0xE7FF => self.main_ram[usize::from(addr - 0xE000)] = val,
            0xE800..=0xEFFF => {
                let off = usize::from(addr - 0xE800);
                self.palette_ram[off] = val;
                self.update_palette_entry(off);
            }
            0xF000..=0xF003 => self.vreg[usize::from(addr - 0xF000)] = val,
            0xF060 => {
                let was = self.sound_latch_pending && self.sound_nmi_enable;
                self.sound_latch = val;
                self.sound_latch_pending = true;
                self.update_sound_nmi(was);
            }
            0xF062 if self.variant != LkageVariant::Msm5232 => self.mcu_data_w(val),
            0xF0A0..=0xF0A1 if self.variant == LkageVariant::Msm5232 => {
                self.exrom_offs[usize::from(addr & 1)] = val;
            }
            0xF0C0..=0xF0C5 => self.scroll[usize::from(addr - 0xF0C0)] = val,
            0xF0E0 if self.variant == LkageVariant::Msm5232 => self.mcu_data_w(val),
            0xF100..=0xF15F => {
                if self.variant != LkageVariant::Msm5232 || addr < 0xF140 {
                    self.spr_ram[usize::from(addr - 0xF100)] = val;
                }
            }
            0xF160..=0xF17F if self.variant == LkageVariant::Msm5232 => {
                self.spr_ram[0x40 | usize::from(addr - 0xF160)] = val;
            }
            0xF400..=0xFFFF => self.video_ram[usize::from(addr - 0xF400)] = val,
            _ => {}
        }
    }

    #[inline]
    fn tile_pixel(&self, code: usize, px: usize, py: usize) -> u8 {
        if self.gfx_rom.len() < 4 {
            return 0;
        }
        let q = self.gfx_rom.len() / 4;
        let off = code * 8 + py;
        // MAME lkage: planes = { RGN_FRAC(1,4), RGN_FRAC(0,4), RGN_FRAC(3,4), RGN_FRAC(2,4) }, x = 7..0 (LSB first)
        let shift = px;
        let b3 = (read_byte(&self.gfx_rom, q + off) >> shift) & 1;
        let b2 = (read_byte(&self.gfx_rom, off) >> shift) & 1;
        let b1 = (read_byte(&self.gfx_rom, 3 * q + off) >> shift) & 1;
        let b0 = (read_byte(&self.gfx_rom, 2 * q + off) >> shift) & 1;
        (b3 << 3) | (b2 << 2) | (b1 << 1) | b0
    }

    #[inline]
    fn sprite_pixel(&self, code: usize, px: usize, py: usize) -> u8 {
        if self.gfx_rom.len() < 4 {
            return 0;
        }
        let q = self.gfx_rom.len() / 4;
        let off = code * 32 + (py >> 3) * 16 + (px >> 3) * 8 + (py & 7);
        let shift = px & 7;
        let b3 = (read_byte(&self.gfx_rom, q + off) >> shift) & 1;
        let b2 = (read_byte(&self.gfx_rom, off) >> shift) & 1;
        let b1 = (read_byte(&self.gfx_rom, 3 * q + off) >> shift) & 1;
        let b0 = (read_byte(&self.gfx_rom, 2 * q + off) >> shift) & 1;
        (b3 << 3) | (b2 << 2) | (b1 << 1) | b0
    }

    fn render_frame(&self, fb: &mut Framebuffer) {
        let flip_x = (self.vreg[2] & 0x01) == 0;
        let flip_y = (self.vreg[2] & 0x02) == 0;
        let pal_hi = usize::from(self.vreg[1] & 0xF0);
        let bg_pal = 0x300 + pal_hi;
        let fg_pal = 0x200 + pal_hi;
        let tx_pal = 0x100 + pal_hi;
        let bg_bank = if (self.vreg[1] & 0x08) != 0 { 5 } else { 1 };
        let fg_bank = if (self.vreg[0] & 0x04) != 0 { 1 } else { 0 };
        let tx_bank = if (self.vreg[0] & 0x02) != 0 { 4 } else { 0 };

        let mut prio_buf = [0u8; SCREEN_W * SCREEN_H];
        let dst = fb.rgba_mut();
        let bg_fill = self.palette_rgba[bg_pal & 0x3FF];
        for px in dst.as_chunks_mut::<4>().0 {
            px.copy_from_slice(&bg_fill);
        }

        let draw_layer = |vram_base: usize,
                          bank_mul: usize,
                          pal_base: usize,
                          scroll_x: u8,
                          scroll_y: u8,
                          dx_off: i32,
                          transparent: bool,
                          prio_val: u8,
                          dst: &mut [u8],
                          prio_buf: &mut [u8]| {
            for sy in 0..SCREEN_H {
                let raw_y = if flip_y { 255 - (sy + 16) } else { sy + 16 };
                let eff_y = raw_y.wrapping_add(usize::from(scroll_y)) & 0xFF;
                let row_start = sy * SCREEN_W;
                for sx in 0..SCREEN_W {
                    let raw_x = if flip_x { 255 - sx } else { sx };
                    let eff_x =
                        (raw_x as i32 + i32::from(scroll_x) + dx_off).rem_euclid(256) as usize;
                    let tile_idx = (eff_y >> 3) * 32 + (eff_x >> 3);
                    let code = usize::from(self.video_ram[vram_base + tile_idx]) + 256 * bank_mul;
                    let pen = self.tile_pixel(code, eff_x & 7, eff_y & 7);
                    if !transparent || pen != 0 {
                        let idx = row_start + sx;
                        prio_buf[idx] |= prio_val;
                        let rgba = self.palette_rgba[(pal_base + usize::from(pen)) & 0x3FF];
                        let p = idx * 4;
                        dst[p..p + 4].copy_from_slice(&rgba);
                    }
                }
            }
        };

        if (self.vreg[2] & 0x40) != 0 {
            draw_layer(
                0x800,
                bg_bank,
                bg_pal,
                self.scroll[4],
                self.scroll[5],
                if flip_x { 27 } else { -5 },
                false,
                1,
                dst,
                &mut prio_buf,
            );
        }
        if (self.vreg[2] & 0x20) != 0 {
            let fg_prio = if (self.vreg[1] & 0x02) != 0 { 2 } else { 4 };
            draw_layer(
                0x400,
                fg_bank,
                fg_pal,
                self.scroll[2],
                self.scroll[3],
                if flip_x { 25 } else { -3 },
                true,
                fg_prio,
                dst,
                &mut prio_buf,
            );
        }
        if (self.vreg[2] & 0x10) != 0 {
            draw_layer(
                0x000,
                tx_bank,
                tx_pal,
                self.scroll[0],
                self.scroll[1],
                if flip_x { 23 } else { -1 },
                true,
                4,
                dst,
                &mut prio_buf,
            );
        }

        if (self.vreg[2] & 0x80) != 0 {
            let (dx0, dx1) =
                if self.variant == LkageVariant::Msm5232 { (8, -4) } else { (-14, -14) };
            for offs in (0..0x60).step_by(4) {
                let s0 = self.spr_ram[offs];
                let s1 = self.spr_ram[offs + 1];
                let attr = self.spr_ram[offs + 2];
                let s3 = self.spr_ram[offs + 3];
                let color = usize::from((attr >> 4) & 7);
                let mut fx = (attr & 0x01) != 0;
                let mut fy = (attr & 0x02) != 0;
                let height = if (attr & 0x08) != 0 { 2 } else { 1 };
                let mut sx = i32::from(s0) + dx0;
                let mut sy = 255 - (16 * height) - i32::from(s1);
                let mut sprite_num = usize::from(s3) + (usize::from(attr & 0x04) << 6);
                let behind_fg = (attr & 0x80) != 0;
                if flip_x {
                    sx = 256 - i32::from(s0) + dx1;
                    fx = !fx;
                }
                if flip_y {
                    sy = 254 - (16 * height) - sy;
                    fy = !fy;
                }
                if height == 2 && !fy {
                    sprite_num ^= 1;
                }
                let base_x = sx.rem_euclid(256);
                for tile_y in 0..height {
                    let code = sprite_num ^ (tile_y as usize);
                    for dy in 0..16i32 {
                        let py = sy + tile_y * 16 + dy - 16;
                        if !(0..SCREEN_H as i32).contains(&py) {
                            continue;
                        }
                        let ty = if fy { 15 - dy } else { dy } as usize;
                        for dx in 0..16i32 {
                            let px = base_x + dx;
                            if !(0..SCREEN_W as i32).contains(&px) {
                                continue;
                            }
                            let idx = py as usize * SCREEN_W + px as usize;
                            let pr = prio_buf[idx];
                            // Behind TX (prio 4), and behind FG (prio 2) if behind_fg set.
                            if (pr & 4) != 0 || (behind_fg && (pr & 2) != 0) {
                                continue;
                            }
                            let tx = if fx { 15 - dx } else { dx } as usize;
                            let pen = self.sprite_pixel(code, tx, ty);
                            if pen != 0 {
                                let rgba =
                                    self.palette_rgba[(color * 16 + usize::from(pen)) & 0x3FF];
                                let p = idx * 4;
                                dst[p..p + 4].copy_from_slice(&rgba);
                            }
                        }
                    }
                }
            }
        }
    }
}

impl Stateful for LkageHw {
    fn state(&mut self, io: &mut StateIo) {
        self.main_ram.state(io);
        self.palette_ram.state(io);
        if io.loading() {
            for i in (0..0x0800).step_by(2) {
                self.update_palette_entry(i);
            }
        }
        self.vreg.state(io);
        self.scroll.state(io);
        self.spr_ram.state(io);
        self.video_ram.state(io);
        self.audio_ram.state(io);
        self.main_irq.state(io);
        self.audio_irq.state(io);
        self.sound_latch.state(io);
        self.sound_latch_pending.state(io);
        self.sound_nmi_enable.state(io);
        self.sound_nmi_edge.state(io);
        self.host_flag.state(io);
        self.mcu_flag.state(io);
        self.host_latch.state(io);
        self.mcu_latch.state(io);
        self.pa_output.state(io);
        self.pb_output.state(io);
        self.latch_driven.state(io);
        self.fake_mcu_val.state(io);
        self.exrom_offs.state(io);
        self.ym1.state(io);
        self.ym2.state(io);
        self.ay1.state(io);
        self.ay2.state(io);
        self.ay1_addr.state(io);
        self.ay2_addr.state(io);
    }
}

struct LkageMainBus<'a>(&'a mut LkageHw);
impl BusZ80 for LkageMainBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.main_read(address)
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.0.main_write(address, value);
    }
    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if (0x4000..=0x7FFF).contains(&port) {
            read_byte(&self.0.data_rom, usize::from(port - 0x4000))
        } else {
            0xFF
        }
    }
    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.main_irq
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.main_irq = false;
        0xFF
    }
}

struct LkageAudioBus<'a>(&'a mut LkageHw);
impl BusZ80 for LkageAudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if self.0.variant == LkageVariant::Msm5232 {
            match address {
                0x0000..=0x3FFF => read_byte(&self.0.audio_rom, usize::from(address)),
                0x4000..=0x47FF => self.0.audio_ram[usize::from(address - 0x4000)],
                0xC000 => {
                    self.0.sound_latch_pending = false;
                    self.0.sound_latch
                }
                0xE000..=0xEFFF => read_byte(&self.0.audio_rom, usize::from(address)),
                _ => 0xFF,
            }
        } else {
            match address {
                0x0000..=0x7FFF => read_byte(&self.0.audio_rom, usize::from(address)),
                0x8000..=0x87FF => self.0.audio_ram[usize::from(address - 0x8000)],
                0x9000..=0x9001 => self.0.ym1.read_port((address & 1) as u8),
                0xA000..=0xA001 => self.0.ym2.read_port((address & 1) as u8),
                0xB000 => {
                    self.0.sound_latch_pending = false;
                    self.0.sound_latch
                }
                0xE000..=0xEFFF => read_byte(&self.0.audio_rom, usize::from(address)),
                _ => 0xFF,
            }
        }
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if self.0.variant == LkageVariant::Msm5232 {
            match address {
                0x4000..=0x47FF => self.0.audio_ram[usize::from(address - 0x4000)] = value,
                0x8000 => self.0.ay1_addr = value & 0x0F,
                0x8001 => self.0.ay1.write(self.0.ay1_addr, value),
                0x8002 => self.0.ay2_addr = value & 0x0F,
                0x8003 => self.0.ay2.write(self.0.ay2_addr, value),
                0xC001 => {
                    let was = self.0.sound_latch_pending && self.0.sound_nmi_enable;
                    self.0.sound_nmi_enable = true;
                    self.0.update_sound_nmi(was);
                }
                0xC002 => self.0.sound_nmi_enable = false,
                _ => {}
            }
        } else {
            match address {
                0x8000..=0x87FF => self.0.audio_ram[usize::from(address - 0x8000)] = value,
                0x9000..=0x9001 => self.0.ym1.write_port((address & 1) as u8, value),
                0xA000..=0xA001 => self.0.ym2.write_port((address & 1) as u8, value),
                0xB001 => {
                    let was = self.0.sound_latch_pending && self.0.sound_nmi_enable;
                    self.0.sound_nmi_enable = true;
                    self.0.update_sound_nmi(was);
                }
                0xB002 => self.0.sound_nmi_enable = false,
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
        if self.0.variant == LkageVariant::Msm5232 {
            self.0.audio_irq
        } else {
            (self.0.ym1.status & 0x03) != 0
        }
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.audio_irq = false;
        0xFF
    }
    fn nmi(&mut self, _at: u64) -> bool {
        if self.0.sound_nmi_edge {
            self.0.sound_nmi_edge = false;
            true
        } else {
            false
        }
    }
}

struct LkageMcuBus<'a>(&'a mut LkageHw);
impl Bus6805 for LkageMcuBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        read_byte(&self.0.mcu_rom, usize::from(address))
    }
    fn read_port(&mut self, port: u8, _at: u64) -> u8 {
        match port {
            port6805::A => {
                if self.0.latch_driven {
                    self.0.host_latch
                } else {
                    0xFF
                }
            }
            port6805::C => {
                let mut v = 0xFCu8;
                if self.0.host_flag {
                    v |= 0x01;
                }
                if !self.0.mcu_flag {
                    v |= 0x02;
                }
                v
            }
            _ => 0xFF,
        }
    }
    fn write_port(&mut self, port: u8, value: u8, _ddr: u8, _at: u64) {
        match port {
            port6805::A => self.0.pa_output = value,
            port6805::B => {
                let old_pa = self.0.pa_output;
                let old_pb = self.0.pb_output;
                // PB1 rising edge clears host semaphore; low drives host_latch onto Port A.
                if (value & 0x02) != 0 {
                    self.0.latch_driven = false;
                    if (old_pb & 0x02) == 0 {
                        self.0.host_flag = false;
                    }
                } else {
                    self.0.latch_driven = true;
                }
                // PB2 low sets MCU semaphore; falling edge latches Port A into mcu_latch.
                if (value & 0x04) == 0 {
                    self.0.mcu_flag = true;
                    if (old_pb & 0x04) != 0 {
                        self.0.mcu_latch = old_pa;
                    }
                }
                self.0.pb_output = value;
            }
            _ => {}
        }
    }
    fn irq(&mut self, _at: u64) -> bool {
        self.0.host_flag
    }
}

/// Complete Taito Legend of Kage / Bygone board driver.
pub struct LkageDriver {
    desc: &'static RomSetDesc,
    main_cpu: CpuZ80,
    audio_cpu: CpuZ80,
    mcu_cpu: Cpu6805,
    hw: LkageHw,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_buf: Vec<i16>,
    cpu_speed_pct: u32,
}

impl LkageDriver {
    /// Creates a new Taito Legend of Kage board instance.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let hw = LkageHw::new(rom_set)?;
        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: crate::z80::power_on(),
            audio_cpu: crate::z80::power_on(),
            mcu_cpu: Cpu6805::new(Model6805::Mc68705P3),
            hw,
            fb: Framebuffer::new(SCREEN_W as u32, SCREEN_H as u32),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_buf: Vec::with_capacity(1024),
            cpu_speed_pct: config.cpu_speed_percent.clamp(25, 400),
        };
        drv.reset();
        Ok(drv)
    }
}

impl ArcadeDriver for LkageDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.hw.variant == LkageVariant::Msm5232 {
            "Dual Z80 (6 MHz + 4 MHz) + MC68705P5 + 2x YM2149 + 3 Tilemaps".to_owned()
        } else {
            "Dual Z80 (6 MHz + 4 MHz) + MC68705P5 + 2x YM2203 + 3 Tilemaps".to_owned()
        }
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.audio_cpu.reset();
        self.hw.reset();
        self.mixer.reset();
        if self.hw.has_mcu_rom {
            let mut bus = LkageMcuBus(&mut self.hw);
            self.mcu_cpu.reset(&mut bus);
        }
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_pct = config.cpu_speed_percent.clamp(25, 400);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.update_inputs(input);
        self.audio_buf.clear();

        // Main Z80 @ 6 MHz -> 100,000 cycles/frame; Audio Z80 @ 4 MHz -> 66,667 cycles/frame.
        // MC68705P5 @ 3 MHz / 4 = 750 kHz -> 12,500 E-cycles/frame.
        // YM2203 @ 4 MHz / 72 = ~55,556 Hz -> ~926 native FM samples/frame.
        let main_cycles = ((100_000u64 * u64::from(self.cpu_speed_pct)) / 100).max(1000);
        let audio_cycles = 66_667u64;
        let mcu_cycles = 12_500u64;
        let slices = 100u64;
        let fm_samples_per_frame = 926u32;

        let mut audio_acc = 0u64;
        let mut mcu_acc = 0u64;
        let mut fm_acc = 0u32;

        for s in 0..slices {
            if s == 90 {
                self.hw.main_irq = true;
                if self.hw.variant == LkageVariant::Msm5232 {
                    self.hw.audio_irq = true;
                }
            }

            {
                let target = self.main_cpu.cycles() + (main_cycles / slices);
                let mut bus = LkageMainBus(&mut self.hw);
                self.main_cpu.run(&mut bus, target);
            }

            if self.hw.has_mcu_rom {
                mcu_acc += mcu_cycles;
                let step = mcu_acc / slices;
                mcu_acc %= slices;
                if step > 0 {
                    let target = self.mcu_cpu.cycles() + step;
                    let mut bus = LkageMcuBus(&mut self.hw);
                    self.mcu_cpu.run(&mut bus, target);
                }
            }

            if !self.hw.audio_rom.is_empty() {
                audio_acc += audio_cycles;
                let step = audio_acc / slices;
                audio_acc %= slices;
                if step > 0 {
                    let target = self.audio_cpu.cycles() + step;
                    let mut bus = LkageAudioBus(&mut self.hw);
                    self.audio_cpu.run(&mut bus, target);
                }
            }

            fm_acc += fm_samples_per_frame;
            let n_smp = fm_acc / (slices as u32);
            fm_acc %= slices as u32;
            if self.hw.variant == LkageVariant::Msm5232 {
                // 2 MHz YM2149 clocks
                self.hw.ay1.clock_many(333);
                self.hw.ay2.clock_many(333);
                if render_audio {
                    for _ in 0..n_smp {
                        let s = self.hw.ay1.output() + self.hw.ay2.output();
                        self.audio_buf.push(half((f64::from(s) * 0.20 * SSG) as i32));
                    }
                }
            } else if render_audio {
                for _ in 0..n_smp {
                    let (fm, ssg) = (route(0.40, YM2203_FM), route(0.15, YM2203_SSG));
                    let s1 = self.hw.ym1.step_sample_mixed(fm, ssg);
                    let s2 = self.hw.ym2.step_sample_mixed(fm, ssg);
                    self.audio_buf.push(half(s1 + s2));
                }
            } else if n_smp > 0 {
                self.hw.ym1.step_timers_only(n_smp);
                self.hw.ym2.step_timers_only(n_smp);
            }
        }

        if render_video {
            self.hw.render_frame(&mut self.fb);
        }
        if render_audio {
            self.mixer.begin_frame(SAMPLES_PER_FRAME_60);
            self.mixer.mix_resampled_mono(&self.audio_buf, DOUBLE);
            self.mixer.finish_frame(false);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.main_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"LKAG", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.mcu_cpu.state(io);
            self.hw.state(io);
            self.mixer.state(io);
        });
    }
}

/// Constructs a Taito Legend of Kage board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing or invalid.
pub fn create_lkage_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(LkageDriver::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::taito::classic_mod::classic_misc_roms;
    use cab_rom::{EmptyRomSource, build_stored_zip, load_rom_set};

    fn make_synthetic_zip(desc: &'static RomSetDesc) -> LoadedRomSet {
        let mut storage: Vec<(String, Vec<u8>)> = Vec::new();
        for reg in desc.regions {
            for e in reg.entries {
                let mut data = vec![0x00u8; e.size.max(1)];
                if reg.name == "maincpu" && e.offset == 0 && data.len() >= 3 {
                    // Z80: JR -2 (infinite loop)
                    data[0] = 0x18;
                    data[1] = 0xFE;
                }
                if reg.name == "proms" {
                    data.fill(0xFF);
                }
                storage.push((e.name.to_owned(), data));
            }
        }
        let pairs: Vec<(&str, &[u8])> =
            storage.iter().map(|(n, d)| (n.as_str(), d.as_slice())).collect();
        let zip = build_stored_zip(&pairs);
        load_rom_set(desc, &zip, &EmptyRomSource).unwrap()
    }

    fn check_savestate_roundtrip(drv: &mut dyn ArcadeDriver) {
        let input = FrameInput::default();
        drv.step_frame(&input, true, true);
        let mut saver = StateIo::save();
        drv.state(&mut saver);
        assert!(saver.failed().is_none());
        let bytes = saver.into_bytes();

        drv.step_frame(&input, true, true);
        let ref_fb = drv.video_frame().rgba.to_vec();
        let ref_snd = drv.audio_samples().to_vec();

        let mut loader = StateIo::load(bytes);
        drv.state(&mut loader);
        assert!(loader.failed().is_none());

        drv.step_frame(&input, true, true);
        assert_eq!(drv.video_frame().rgba, ref_fb.as_slice());
        assert_eq!(drv.audio_samples(), ref_snd.as_slice());
    }

    #[test]
    fn classic_misc_catalog_counts_and_flagships() {
        assert_eq!(classic_misc_roms::ROM_SETS.len(), 60);
        for expected in [
            "roundup", "thepit", "tsamurai", "vsgongf", "m660", "sqix", "pbillian", "lkage",
            "bygone",
        ] {
            assert!(
                classic_misc_roms::ROM_SETS.iter().any(|d| d.shortname == expected),
                "missing classic_misc parent {expected}"
            );
        }
    }

    #[test]
    fn roundup_synthetic_boot_and_savestate() {
        let loaded = make_synthetic_zip(&classic_misc_roms::ROUNDUP_DESC);
        let mut drv = create_roundup_driver(&loaded, &DriverConfig::default()).unwrap();
        check_savestate_roundtrip(drv.as_mut());
    }

    #[test]
    fn tsamurai_synthetic_boot_and_savestate() {
        let loaded = make_synthetic_zip(&classic_misc_roms::TSAMURAI_DESC);
        let mut drv = create_tsamurai_driver(&loaded, &DriverConfig::default()).unwrap();
        check_savestate_roundtrip(drv.as_mut());
    }

    #[test]
    fn tsamurai_planar_3bpp_plane_order_and_prom_weights() {
        // Plane 0 (offset 0) is LSB (bit 0), plane 1 (offset 8) is bit 1, plane 2 (offset 16) is MSB (bit 2).
        let mut rom = [0u8; 24];
        rom[0] = 0x80; // plane 0, pixel (0,0) -> pen 1
        rom[9] = 0x40; // plane 1, pixel (1,1) -> pen 2
        rom[18] = 0x20; // plane 2, pixel (2,2) -> pen 4
        assert_eq!(TsamuraiHw::planar_8x8_3bpp(&rom, 0, 0, 0), 1);
        assert_eq!(TsamuraiHw::planar_8x8_3bpp(&rom, 0, 1, 1), 2);
        assert_eq!(TsamuraiHw::planar_8x8_3bpp(&rom, 0, 2, 2), 4);
        assert_eq!(pal4bit_prom(0x00), 0x00);
        assert_eq!(pal4bit_prom(0x08), 0x8F);
        assert_eq!(pal4bit_prom(0x0F), 0xFF);
    }

    #[test]
    fn superqix_synthetic_boot_and_savestate() {
        let loaded = make_synthetic_zip(&classic_misc_roms::SQIX_DESC);
        let mut drv = create_superqix_driver(&loaded, &DriverConfig::default()).unwrap();
        check_savestate_roundtrip(drv.as_mut());
    }

    #[test]
    fn lkage_synthetic_boot_and_savestate() {
        let loaded = make_synthetic_zip(&classic_misc_roms::LKAGE_DESC);
        let mut drv = create_lkage_driver(&loaded, &DriverConfig::default()).unwrap();
        check_savestate_roundtrip(drv.as_mut());
    }
}
