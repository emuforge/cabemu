//! Kaneko EXPRO-02 and Comad / ACE / Barko arcade board driver (`kaneko/expro02.cpp`).
//!
//! Covers all 34 sets from MAME `kaneko/expro02.cpp`:
//! - **Kaneko EXPRO-02 (`galsnew*`)**: M68000 @ 12 MHz, OKI M6295 @ 2 MHz (PIN7_LOW, banked
//!   `0x30000..0x3FFFF`), Kaneko VIEW2 with scrambled tile ROMs, Kaneko VU-002 sprites,
//!   CALC1 hit-detection chip, 256x256 15bpp BG + 11-bit indexed FG bitmaps.
//! - **Comad early (`fantasia`, `fantasiaa`, `fantasiab`)**: EXPRO-02 clone with VIEW2 and
//!   relocated OKI M6295, no CALC1.
//! - **Comad later (`fantasian`, `supmodel`, `newfant*`, `hotnight`, `fantsy95`, `missw96*`,
//!   `missmw96`, `smissw`, `fantsia2*`, `supmodl2`, `wownfant*`, `missw02*`)**: VIEW2 removed,
//!   10-12 MHz M68000, VPOS timer readback, deterministic OKI status handling.
//! - **ACE International / Barko (`pgalvip*`, `galhustl*`, `zipzap*`)**: bootleg VU-002 sprite
//!   rendering and 1.056 MHz OKI M6295 (PIN7_HIGH).

#![forbid(unsafe_code)]

use std::sync::Arc;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};

use super::chips::{
    KanekoHit, KanekoSprite, KanekoSpriteKind, KanekoView2, grbx555_to_rgba, pal5bit,
    state_u16_slice,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Driver identifier registered for the Kaneko EXPRO-02 / Comad hardware family.
pub const DRIVER_ID: &str = "expro02";

/// Constructs an EXPRO-02 / Comad board instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Expro02Board::new(rom_set, config)?))
}

const WIDTH: usize = 256;
const HEIGHT: usize = 224;
const TOTAL_LINES: usize = 262;
const REFRESH_HZ: f64 = 16_000_000.0 / 3.0 / (341.0 * 262.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExproVariant {
    Expro02,
    ComadView2,
    Fantasia,
    SupModel,
    SMissW,
    Fantsia2,
    SupModl2,
    GalHustl,
    ZipZap,
}

#[derive(Debug, Clone, Copy)]
struct ExproConfig {
    variant: ExproVariant,
    m68k_hz: u64,
    oki_hz: u64,
    oki_div: f64,
    has_view2: bool,
    bootleg_sprites: bool,
}

impl ExproConfig {
    fn for_shortname(name: &str) -> Self {
        let variant = match name {
            "galsnew" | "galsnewu" | "galsnewj" | "galsnewk" | "galsnewt" => ExproVariant::Expro02,
            "fantasia" | "fantasiab" | "fantasiaa" => ExproVariant::ComadView2,
            "supmodel" => ExproVariant::SupModel,
            "smissw" => ExproVariant::SMissW,
            "fantsia2" | "fantsia2a" | "fantsia2n" | "wownfant" | "wownfanta" | "missw02"
            | "missw02d" => ExproVariant::Fantsia2,
            "supmodl2" => ExproVariant::SupModl2,
            "pgalvip" | "pgalvipa" | "galhustl" | "galhustla" => ExproVariant::GalHustl,
            "zipzap" | "zipzapa" => ExproVariant::ZipZap,
            _ => ExproVariant::Fantasia,
        };

        let m68k_hz = if variant == ExproVariant::Fantasia { 10_000_000 } else { 12_000_000 };
        let (oki_hz, oki_div) = match variant {
            ExproVariant::SupModel => (1_584_000, 132.0),
            ExproVariant::GalHustl | ExproVariant::ZipZap => (1_056_000, 132.0),
            _ => (2_000_000, 165.0),
        };

        Self {
            variant,
            m68k_hz,
            oki_hz,
            oki_div,
            has_view2: matches!(variant, ExproVariant::Expro02 | ExproVariant::ComadView2),
            bootleg_sprites: matches!(variant, ExproVariant::GalHustl | ExproVariant::ZipZap),
        }
    }
}

fn unscramble_expro02_view2(gfx3: &[u8]) -> Vec<u8> {
    if gfx3.len() < 0x200000 {
        return Vec::new();
    }
    let mut dst = vec![0u8; 0x200000];
    for x in 0..0x80000usize {
        let b = |v: usize, bit: usize| (v >> bit) & 1;
        let mut off = (x & 0xFC_0007)
            | (b(x, 15) << 17)
            | (b(x, 9) << 16)
            | (b(x, 10) << 15)
            | (b(x, 8) << 14)
            | (b(x, 7) << 13)
            | (b(x, 12) << 12)
            | (b(x, 13) << 11)
            | (b(x, 16) << 10)
            | (b(x, 17) << 9)
            | (b(x, 6) << 8)
            | (b(x, 5) << 7)
            | (b(x, 4) << 6)
            | (b(x, 3) << 5)
            | (b(x, 14) << 4)
            | (b(x, 11) << 3);

        off ^= 0x0528F;
        off = (off & !0x001FF) | ((off.wrapping_add(0x00043)) & 0x001FF);
        off = (off & !0x1FE00) | ((off.wrapping_sub(0x09600)) & 0x1FE00);

        let src_idx = (off & 0xFC_0007)
            | (b(off, 9) << 17)
            | (b(off, 10) << 16)
            | (b(off, 17) << 15)
            | (b(off, 4) << 14)
            | (b(off, 11) << 13)
            | (b(off, 12) << 12)
            | (b(off, 3) << 11)
            | (b(off, 15) << 10)
            | (b(off, 16) << 9)
            | (b(off, 14) << 8)
            | (b(off, 13) << 7)
            | (b(off, 8) << 6)
            | (b(off, 7) << 5)
            | (b(off, 6) << 4)
            | (b(off, 5) << 3);

        let s = src_idx * 4;
        let d = x * 4;
        dst[d..d + 4].copy_from_slice(&gfx3[s..s + 4]);
    }
    dst
}

#[inline]
const fn bg_rgb555_to_rgba(raw: u16) -> [u8; 4] {
    let dat = (raw & 0xFFFE) >> 1;
    [pal5bit(dat >> 5), pal5bit(dat >> 10), pal5bit(dat), 0xFF]
}

struct ExproState {
    cfg: ExproConfig,
    main_rom: Arc<[u8]>,
    user1_rom: Arc<[u8]>,
    user2_rom: Arc<[u8]>,
    maincpudata_rom: Arc<[u8]>,
    oki_rom_full: Arc<[u8]>,
    oki_window: Vec<u8>,

    ram_c8: Vec<u16>,
    ram_c0: Vec<u16>,
    ram_f8: Vec<u16>,
    ram_e8: Vec<u16>,
    zipzap_extra_ram: Vec<u16>,

    fg_ind8_ram: Vec<u16>,
    bg_rgb555_ram: Vec<u16>,
    palette_ram: [u16; 0x800],
    palette_rgba: [[u8; 4]; 0x800],
    spriteram: [u16; 0x800],

    view2: KanekoView2,
    spr: KanekoSprite,
    calc1: KanekoHit,
    oki: Oki6295,
    oki_bank: u8,

    irq_mask: u8,
    current_scanline: u16,
    rng_state: u32,
    input: FrameInput,
}

impl ExproState {
    fn rebuild_oki_window(&mut self) {
        self.oki_window.resize(0x40000, 0);
        if self.oki_rom_full.is_empty() {
            self.oki_window.fill(0);
            return;
        }
        let fixed_len = 0x30000usize.min(self.oki_rom_full.len());
        self.oki_window[..fixed_len].copy_from_slice(&self.oki_rom_full[..fixed_len]);
        let bank_off = (usize::from(self.oki_bank & 0x0F) * 0x10000) % self.oki_rom_full.len();
        let copy_len = 0x10000usize.min(self.oki_rom_full.len() - bank_off);
        self.oki_window[0x30000..0x30000 + copy_len]
            .copy_from_slice(&self.oki_rom_full[bank_off..bank_off + copy_len]);
        if copy_len < 0x10000 {
            self.oki_window[0x30000 + copy_len..].fill(0);
        }
    }

    fn reset(&mut self) {
        self.ram_c8.fill(0);
        self.ram_c0.fill(0);
        self.ram_f8.fill(0);
        self.ram_e8.fill(0);
        self.zipzap_extra_ram.fill(0);
        self.fg_ind8_ram.fill(0);
        self.bg_rgb555_ram.fill(0);
        self.palette_ram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.spriteram.fill(0);
        self.view2.reset();
        self.view2.tile_code_add = [0, 0];
        self.spr.reset();
        self.calc1.reset();
        self.oki.reset();
        self.oki_bank = 0;
        self.rebuild_oki_window();
        self.irq_mask = 0;
        self.current_scanline = 0;
        self.rng_state = 0x1357_9BDF;
    }

    #[inline]
    fn next_rand_byte(&mut self) -> u8 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        (x & 0xFF) as u8
    }

    fn read_dsw1(&self) -> u16 {
        let mut lo = 0xFFu8;
        if self.input.service_active && self.cfg.variant == ExproVariant::GalHustl {
            lo &= !0x80;
        }
        let p1 = self.input.pads[0];
        let mut hi = 0xFFu8;
        if p1.has(ArcadePad::UP) {
            hi &= !0x01;
        }
        if p1.has(ArcadePad::DOWN) {
            hi &= !0x02;
        }
        if p1.has(ArcadePad::LEFT) {
            hi &= !0x04;
        }
        if p1.has(ArcadePad::RIGHT) {
            hi &= !0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            hi &= !0x10;
        }
        if p1.has(ArcadePad::BTN2) {
            hi &= !0x20;
        }
        (u16::from(hi) << 8) | u16::from(lo)
    }

    fn read_dsw2(&self) -> u16 {
        let mut lo = 0xFFu8;
        if self.input.service_active && self.cfg.variant != ExproVariant::GalHustl {
            lo &= !0x04;
        }
        let p2 = self.input.pads[1];
        let mut hi = 0xFFu8;
        if p2.has(ArcadePad::UP) {
            hi &= !0x01;
        }
        if p2.has(ArcadePad::DOWN) {
            hi &= !0x02;
        }
        if p2.has(ArcadePad::LEFT) {
            hi &= !0x04;
        }
        if p2.has(ArcadePad::RIGHT) {
            hi &= !0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            hi &= !0x10;
        }
        if p2.has(ArcadePad::BTN2) {
            hi &= !0x20;
        }
        (u16::from(hi) << 8) | u16::from(lo)
    }

    fn read_system(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut hi = 0xFFu8;
        if p1.has(ArcadePad::START) {
            hi &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            hi &= !0x02;
        }
        if p1.has(ArcadePad::COIN) {
            hi &= !0x04;
        }
        if p2.has(ArcadePad::COIN) {
            hi &= !0x08;
        }
        (u16::from(hi) << 8) | 0xFF
    }

    #[inline]
    fn comad_timer_r(&self) -> u16 {
        (self.current_scanline & 0x07) << 8
    }

    fn read_rom_slice(rom: &[u8], off: usize) -> u16 {
        if off + 1 < rom.len() { u16::from_be_bytes([rom[off], rom[off + 1]]) } else { 0xFFFF }
    }

    fn read_word_inner(&mut self, addr: u32) -> u16 {
        let a = addr & 0xFF_FFFE;
        match a {
            0x50_0000..=0x51_FFFE => {
                return self.fg_ind8_ram.get(((a - 0x50_0000) >> 1) as usize).copied().unwrap_or(0);
            }
            0x52_0000..=0x53_FFFE => {
                return self
                    .bg_rgb555_ram
                    .get(((a - 0x52_0000) >> 1) as usize)
                    .copied()
                    .unwrap_or(0);
            }
            0x58_0000..=0x58_3FFE if self.cfg.has_view2 => {
                return self.view2.vram_read16((a - 0x58_0000) as usize);
            }
            0x60_0000..=0x60_0FFE => {
                return self.palette_ram[((a - 0x60_0000) >> 1) as usize];
            }
            0x68_0000..=0x68_001E if self.cfg.has_view2 => {
                return self.view2.regs_read16((a - 0x68_0000) as usize);
            }
            0x70_0000..=0x70_0FFE => {
                return self.spriteram[((a - 0x70_0000) >> 1) as usize];
            }
            0x70_1000..=0x71_FFFE if self.cfg.variant == ExproVariant::ZipZap => {
                return self
                    .zipzap_extra_ram
                    .get(((a - 0x70_1000) >> 1) as usize)
                    .copied()
                    .unwrap_or(0);
            }
            0x78_0000..=0x78_001E if !self.cfg.bootleg_sprites => {
                return self.spr.regs_read16((a - 0x78_0000) as usize);
            }
            0x80_0000 => return self.read_dsw1(),
            0x80_0002 => return self.read_dsw2(),
            0x80_0004 => return self.read_system(),
            _ => {}
        }

        match self.cfg.variant {
            ExproVariant::Expro02 => match a {
                0x00_0000..=0x03_FFFE => Self::read_rom_slice(&self.main_rom, a as usize),
                0x08_0000..=0x0F_FFFE => {
                    Self::read_rom_slice(&self.user2_rom, (a - 0x08_0000) as usize)
                }
                0x10_0000..=0x3F_FFFE => {
                    Self::read_rom_slice(&self.user1_rom, (a - 0x10_0000) as usize)
                }
                0x40_0000 => u16::from(self.oki.read_status()),
                0xC8_0000..=0xC8_FFFE => {
                    self.ram_c8.get(((a - 0xC8_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                0xE0_0000..=0xE0_0014 => self.calc1.read16(((a - 0xE0_0000) >> 1) as usize),
                _ => 0,
            },
            ExproVariant::ComadView2 => match a {
                0x00_0000..=0x4F_FFFE => Self::read_rom_slice(&self.main_rom, a as usize),
                0xC8_0000..=0xC8_FFFE => {
                    self.ram_c8.get(((a - 0xC8_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                0xF0_0000 => u16::from(self.oki.read_status()) << 8,
                _ => 0,
            },
            ExproVariant::Fantasia => match a {
                0x00_0000..=0x4F_FFFE => Self::read_rom_slice(&self.main_rom, a as usize),
                0x80_000A | 0x80_000C => self.comad_timer_r(),
                0xC0_0000..=0xC0_FFFE => {
                    self.ram_c0.get(((a - 0xC0_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                0xC8_0000..=0xC8_FFFE => {
                    self.ram_c8.get(((a - 0xC8_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                0xF0_0000 | 0xF8_0000 => u16::from(self.next_rand_byte()) << 8,
                _ => 0,
            },
            ExproVariant::SupModel => match a {
                0x00_0000..=0x4F_FFFE => Self::read_rom_slice(&self.main_rom, a as usize),
                0x80_0006 | 0x80_0008 => self.comad_timer_r(),
                0xC8_0000..=0xC8_FFFE => {
                    self.ram_c8.get(((a - 0xC8_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                0xF8_0000 => u16::from(self.next_rand_byte()) << 8,
                _ => 0,
            },
            ExproVariant::SMissW => match a {
                0x00_0000..=0x4F_FFFE => Self::read_rom_slice(&self.main_rom, a as usize),
                0x80_0006 | 0x80_000E => self.comad_timer_r(),
                0xC0_0000..=0xC0_FFFE => {
                    self.ram_c0.get(((a - 0xC0_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                0xF0_0000 => u16::from(self.next_rand_byte()) << 8,
                _ => 0,
            },
            ExproVariant::Fantsia2 | ExproVariant::SupModl2 => match a {
                0x00_0000..=0x4F_FFFE => Self::read_rom_slice(&self.main_rom, a as usize),
                0x80_0008 => self.comad_timer_r(),
                0x80_0006 | 0x80_000A if self.cfg.variant == ExproVariant::SupModl2 => {
                    self.comad_timer_r()
                }
                0xC8_0000 => u16::from(self.next_rand_byte()) << 8,
                0xF8_0000..=0xF8_FFFE => {
                    self.ram_f8.get(((a - 0xF8_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                _ => 0,
            },
            ExproVariant::GalHustl => match a {
                0x00_0000..=0x0F_FFFE => Self::read_rom_slice(&self.main_rom, a as usize),
                0x20_0000..=0x2F_FFFE => {
                    Self::read_rom_slice(&self.maincpudata_rom, (a - 0x20_0000) as usize)
                }
                0xD0_0000 => u16::from(self.oki.read_status()) << 8,
                0xE8_0000..=0xE8_FFFE => {
                    self.ram_e8.get(((a - 0xE8_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                _ => 0,
            },
            ExproVariant::ZipZap => match a {
                0x00_0000..=0x4F_FFFE => Self::read_rom_slice(&self.main_rom, a as usize),
                0xC0_0000 => u16::from(self.next_rand_byte()) << 8,
                0xC8_0000..=0xC8_FFFE => {
                    self.ram_c8.get(((a - 0xC8_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                _ => 0,
            },
        }
    }

    fn write_word_inner(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0xFF_FFFE;
        match a {
            0x50_0000..=0x51_FFFE => {
                let idx = ((a - 0x50_0000) >> 1) as usize;
                if idx < self.fg_ind8_ram.len() {
                    self.fg_ind8_ram[idx] = (self.fg_ind8_ram[idx] & !mask) | (val & mask);
                }
                return;
            }
            0x52_0000..=0x53_FFFE => {
                let idx = ((a - 0x52_0000) >> 1) as usize;
                if idx < self.bg_rgb555_ram.len() {
                    self.bg_rgb555_ram[idx] = (self.bg_rgb555_ram[idx] & !mask) | (val & mask);
                }
                return;
            }
            0x58_0000..=0x58_3FFE if self.cfg.has_view2 => {
                self.view2.vram_write16((a - 0x58_0000) as usize, val, mask);
                return;
            }
            0x60_0000..=0x60_0FFE => {
                let idx = ((a - 0x60_0000) >> 1) as usize;
                let next = (self.palette_ram[idx] & !mask) | (val & mask);
                self.palette_ram[idx] = next;
                self.palette_rgba[idx] = grbx555_to_rgba(next);
                return;
            }
            0x68_0000..=0x68_001E if self.cfg.has_view2 => {
                self.view2.regs_write16((a - 0x68_0000) as usize, val, mask);
                return;
            }
            0x70_0000..=0x70_0FFE => {
                let idx = ((a - 0x70_0000) >> 1) as usize;
                self.spriteram[idx] = (self.spriteram[idx] & !mask) | (val & mask);
                return;
            }
            0x70_1000..=0x71_FFFE if self.cfg.variant == ExproVariant::ZipZap => {
                let idx = ((a - 0x70_1000) >> 1) as usize;
                if idx < self.zipzap_extra_ram.len() {
                    self.zipzap_extra_ram[idx] =
                        (self.zipzap_extra_ram[idx] & !mask) | (val & mask);
                }
                return;
            }
            0x78_0000..=0x78_001E if !self.cfg.bootleg_sprites => {
                self.spr.regs_write16((a - 0x78_0000) as usize, val, mask);
                return;
            }
            0x90_0000 if (mask & 0xFF00) != 0 => {
                self.oki_bank = ((val >> 8) & 0x0F) as u8;
                self.rebuild_oki_window();
                return;
            }
            0xD8_0000 if self.cfg.has_view2 && (mask & 0x00FF) != 0 => {
                self.view2.tile_code_add[1] = u32::from(val & 0xFF) << 8;
                return;
            }
            0xE8_0000 if self.cfg.has_view2 && (mask & 0x00FF) != 0 => {
                self.view2.tile_code_add[0] = u32::from(val & 0xFF) << 8;
                return;
            }
            _ => {}
        }

        match self.cfg.variant {
            ExproVariant::Expro02 => match a {
                0x40_0000 if (mask & 0x00FF) != 0 => {
                    self.oki.write((val & 0xFF) as u8, &self.oki_window);
                }
                0xC8_0000..=0xC8_FFFE => {
                    let idx = ((a - 0xC8_0000) >> 1) as usize;
                    if idx < self.ram_c8.len() {
                        self.ram_c8[idx] = (self.ram_c8[idx] & !mask) | (val & mask);
                    }
                }
                0xE0_0000..=0xE0_0014 => {
                    self.calc1.write16(((a - 0xE0_0000) >> 1) as usize, val, mask);
                }
                _ => {}
            },
            ExproVariant::ComadView2 => match a {
                0xC8_0000..=0xC8_FFFE => {
                    let idx = ((a - 0xC8_0000) >> 1) as usize;
                    if idx < self.ram_c8.len() {
                        self.ram_c8[idx] = (self.ram_c8[idx] & !mask) | (val & mask);
                    }
                }
                0xF0_0000 if (mask & 0xFF00) != 0 => {
                    self.oki.write((val >> 8) as u8, &self.oki_window);
                }
                _ => {}
            },
            ExproVariant::Fantasia => match a {
                0xC0_0000..=0xC0_FFFE => {
                    let idx = ((a - 0xC0_0000) >> 1) as usize;
                    if idx < self.ram_c0.len() {
                        self.ram_c0[idx] = (self.ram_c0[idx] & !mask) | (val & mask);
                    }
                }
                0xC8_0000..=0xC8_FFFE => {
                    let idx = ((a - 0xC8_0000) >> 1) as usize;
                    if idx < self.ram_c8.len() {
                        self.ram_c8[idx] = (self.ram_c8[idx] & !mask) | (val & mask);
                    }
                }
                0xF0_0000 | 0xF8_0000 if (mask & 0xFF00) != 0 => {
                    self.oki.write((val >> 8) as u8, &self.oki_window);
                }
                _ => {}
            },
            ExproVariant::SupModel => match a {
                0xC8_0000..=0xC8_FFFE => {
                    let idx = ((a - 0xC8_0000) >> 1) as usize;
                    if idx < self.ram_c8.len() {
                        self.ram_c8[idx] = (self.ram_c8[idx] & !mask) | (val & mask);
                    }
                }
                0xF8_0000 if (mask & 0xFF00) != 0 => {
                    self.oki.write((val >> 8) as u8, &self.oki_window);
                }
                _ => {}
            },
            ExproVariant::SMissW => match a {
                0xC0_0000..=0xC0_FFFE => {
                    let idx = ((a - 0xC0_0000) >> 1) as usize;
                    if idx < self.ram_c0.len() {
                        self.ram_c0[idx] = (self.ram_c0[idx] & !mask) | (val & mask);
                    }
                }
                0xF0_0000 if (mask & 0xFF00) != 0 => {
                    self.oki.write((val >> 8) as u8, &self.oki_window);
                }
                _ => {}
            },
            ExproVariant::Fantsia2 | ExproVariant::SupModl2 => match a {
                0xC8_0000 if (mask & 0xFF00) != 0 => {
                    self.oki.write((val >> 8) as u8, &self.oki_window);
                }
                0xF8_0000..=0xF8_FFFE => {
                    let idx = ((a - 0xF8_0000) >> 1) as usize;
                    if idx < self.ram_f8.len() {
                        self.ram_f8[idx] = (self.ram_f8[idx] & !mask) | (val & mask);
                    }
                }
                _ => {}
            },
            ExproVariant::GalHustl => match a {
                0xD0_0000 if (mask & 0xFF00) != 0 => {
                    self.oki.write((val >> 8) as u8, &self.oki_window);
                }
                0xE8_0000..=0xE8_FFFE => {
                    let idx = ((a - 0xE8_0000) >> 1) as usize;
                    if idx < self.ram_e8.len() {
                        self.ram_e8[idx] = (self.ram_e8[idx] & !mask) | (val & mask);
                    }
                }
                _ => {}
            },
            ExproVariant::ZipZap => match a {
                0xC0_0000 if (mask & 0xFF00) != 0 => {
                    self.oki.write((val >> 8) as u8, &self.oki_window);
                }
                0xC8_0000..=0xC8_FFFE => {
                    let idx = ((a - 0xC8_0000) >> 1) as usize;
                    if idx < self.ram_c8.len() {
                        self.ram_c8[idx] = (self.ram_c8[idx] & !mask) | (val & mask);
                    }
                }
                _ => {}
            },
        }
    }
}

impl M68kBus for ExproState {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let word = self.read_word_inner(addr);
        if (addr & 1) == 0 { (word >> 8) as u8 } else { (word & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_word_inner(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.write_word_inner(addr, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_word_inner(addr, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_word_inner(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if (self.irq_mask & (1 << 5)) != 0 {
            5
        } else if (self.irq_mask & (1 << 4)) != 0 {
            4
        } else if (self.irq_mask & (1 << 3)) != 0 {
            3
        } else {
            0
        }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level < 8 {
            self.irq_mask &= !(1 << level);
        }
        None
    }
}

/// Kaneko EXPRO-02 / Comad arcade board driver.
pub struct Expro02Board {
    rom_set: &'static RomSetDesc,
    cpu_speed_percent: u32,
    m68k: M68kCpu,
    st: ExproState,
    mixer: AudioMixer,
    oki_buf: Vec<i16>,
    oki_frac: f64,
    m68k_frac: f64,
    pri_buf: Vec<u8>,
    fb: Framebuffer,
}

impl Expro02Board {
    /// Constructs an `Expro02Board` from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(loaded: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let rom_set = loaded.desc;
        let cfg = ExproConfig::for_shortname(rom_set.shortname);

        let main_rom = loaded.region("maincpu").map(<[u8]>::to_vec).unwrap_or_default();
        let user1_rom = loaded.region("user1").map(<[u8]>::to_vec).unwrap_or_default();
        let user2_rom = loaded.region("user2").map(<[u8]>::to_vec).unwrap_or_default();
        let maincpudata_rom = loaded.region("maincpudata").map(<[u8]>::to_vec).unwrap_or_default();
        let oki_rom = loaded.region("oki").map(<[u8]>::to_vec).unwrap_or_default();
        let spr_raw = loaded.region("kan_spr").map(<[u8]>::to_vec).unwrap_or_default();
        let gfx3_raw = loaded.region("gfx3").map(<[u8]>::to_vec).unwrap_or_default();

        let view2_rom = if cfg.has_view2 && !gfx3_raw.is_empty() {
            unscramble_expro02_view2(&gfx3_raw)
        } else {
            Vec::new()
        };

        let mut view2 = KanekoView2::new(
            view2_rom,
            0x400,
            if cfg.variant == ExproVariant::ComadView2 { -256 } else { 0x5B },
            if cfg.variant == ExproVariant::ComadView2 { -216 } else { 0x08 },
            WIDTH as i32,
            HEIGHT as i32,
            cfg.variant == ExproVariant::ComadView2,
        );
        view2.reset();

        let mut spr = KanekoSprite::new(KanekoSpriteKind::Vu002, spr_raw, 0x100);
        spr.pri_table = [8, 8, 8, 8];
        spr.xoffs = 0;
        spr.yoffs = -0x40;
        spr.reset();

        let mut st = ExproState {
            cfg,
            main_rom: Arc::from(main_rom),
            user1_rom: Arc::from(user1_rom),
            user2_rom: Arc::from(user2_rom),
            maincpudata_rom: Arc::from(maincpudata_rom),
            oki_rom_full: Arc::from(oki_rom),
            oki_window: vec![0; 0x40000],
            ram_c8: vec![0; 0x8000],
            ram_c0: vec![0; 0x8000],
            ram_f8: vec![0; 0x8000],
            ram_e8: vec![0; 0x8000],
            zipzap_extra_ram: if cfg.variant == ExproVariant::ZipZap {
                vec![0; 0xF800]
            } else {
                Vec::new()
            },
            fg_ind8_ram: vec![0; 0x10000],
            bg_rgb555_ram: vec![0; 0x10000],
            palette_ram: [0; 0x800],
            palette_rgba: [[0, 0, 0, 0xFF]; 0x800],
            spriteram: [0; 0x800],
            view2,
            spr,
            calc1: KanekoHit::new(0),
            oki: Oki6295::new(cfg.oki_div < 150.0),
            oki_bank: 0,
            irq_mask: 0,
            current_scanline: 0,
            rng_state: 0x1357_9BDF,
            input: FrameInput::default(),
        };

        let mut m68k = M68kCpu::new();
        st.reset();
        m68k.reset(&mut st);

        Ok(Self {
            rom_set,
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
            m68k,
            st,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            oki_buf: Vec::with_capacity(512),
            oki_frac: 0.0,
            m68k_frac: 0.0,
            pri_buf: vec![0; WIDTH * HEIGHT],
            fb: Framebuffer::new(WIDTH as u32, HEIGHT as u32),
        })
    }

    fn render_video(&mut self) {
        let rgba = self.fb.rgba_mut();
        for y in 0..HEIGHT {
            let row = y * WIDTH;
            for x in 0..WIDTH {
                let fg_idx = usize::from(self.st.fg_ind8_ram[row + x] & 0x7FF);
                let px = if (self.st.palette_ram[fg_idx] & 0x0001) == 0 {
                    self.st.palette_rgba[fg_idx]
                } else {
                    bg_rgb555_to_rgba(self.st.bg_rgb555_ram[row + x])
                };
                let dst = (row + x) * 4;
                rgba[dst..dst + 4].copy_from_slice(&px);
            }
        }

        self.pri_buf.fill(0);
        if self.st.cfg.has_view2 {
            for pri in 0..8u8 {
                self.st.view2.render_tilemap(
                    pri,
                    pri,
                    0,
                    0,
                    WIDTH,
                    HEIGHT,
                    &self.st.palette_rgba,
                    rgba,
                    &mut self.pri_buf,
                );
            }
        }

        if self.st.cfg.bootleg_sprites {
            self.st.spr.draw_bootleg_sprites(
                &self.st.spriteram,
                0,
                0,
                WIDTH,
                HEIGHT,
                &self.st.palette_rgba,
                rgba,
            );
        } else {
            self.st.spr.render_sprites(&self.st.spriteram, 0, 0, WIDTH, HEIGHT);
            self.st.spr.copy_to_fb(0, 0, WIDTH, HEIGHT, &self.st.palette_rgba, rgba, &self.pri_buf);
        }
    }
}

impl ArcadeDriver for Expro02Board {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Kaneko EXPRO-02 / Comad (M68000 @ {} MHz, OKI M6295)",
            self.st.cfg.m68k_hz / 1_000_000
        )
    }

    fn reset(&mut self) {
        self.st.reset();
        self.m68k.reset(&mut self.st);
        self.mixer.reset();
        self.oki_frac = 0.0;
        self.m68k_frac = 0.0;
        for px in self.fb.rgba_mut().as_chunks_mut::<4>().0 {
            *px = [0, 0, 0, 0xFF];
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.st.input = *input;
        let line_hz = REFRESH_HZ * TOTAL_LINES as f64;
        let speed_scale = f64::from(self.cpu_speed_percent) / 100.0;
        let m68k_per_line = (self.st.cfg.m68k_hz as f64 * speed_scale) / line_hz;
        let oki_per_line = (self.st.cfg.oki_hz as f64 / self.st.cfg.oki_div) / line_hz;

        self.oki_buf.clear();

        for line in 0..TOTAL_LINES {
            self.st.current_scanline = line as u16;
            if line == 0 {
                self.st.irq_mask |= 1 << 5;
                self.m68k.invalidate_irq_cache();
            } else if line == 112 {
                self.st.irq_mask |= 1 << 4;
                self.m68k.invalidate_irq_cache();
            } else if line == 224 {
                self.st.irq_mask |= 1 << 3;
                self.m68k.invalidate_irq_cache();
            }

            self.m68k_frac += m68k_per_line;
            let m68k_step = self.m68k_frac as u64;
            self.m68k_frac -= m68k_step as f64;
            if m68k_step > 0 {
                let target = self.m68k.cycles().saturating_add(m68k_step);
                self.m68k.run(&mut self.st, target);
            }

            self.oki_frac += oki_per_line;
            let n = self.oki_frac as usize;
            self.oki_frac -= n as f64;
            for _ in 0..n {
                let s = self.st.oki.step_sample(&self.st.oki_window);
                if render_audio {
                    self.oki_buf.push(s);
                }
            }
        }

        if render_video {
            self.render_video();
        }

        if render_audio {
            let out_frames = ((DEFAULT_SAMPLE_RATE as f64) / REFRESH_HZ).round() as usize;
            self.mixer.begin_frame(out_frames);
            if !self.oki_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.oki_buf, route(1.0, MSM6295));
            }
            self.mixer.finish_frame(false);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"EXPR", 1, |io, _| {
            self.m68k.state(io);
            self.mixer.state(io);
            state_u16_slice(io, &mut self.st.ram_c8);
            state_u16_slice(io, &mut self.st.ram_c0);
            state_u16_slice(io, &mut self.st.ram_f8);
            state_u16_slice(io, &mut self.st.ram_e8);
            state_u16_slice(io, &mut self.st.zipzap_extra_ram);
            state_u16_slice(io, &mut self.st.fg_ind8_ram);
            state_u16_slice(io, &mut self.st.bg_rgb555_ram);
            state_u16_slice(io, &mut self.st.palette_ram);
            state_u16_slice(io, &mut self.st.spriteram);
            self.st.view2.state(io);
            self.st.spr.state(io);
            self.st.calc1.state(io);
            self.st.oki.state(io);
            self.st.oki_bank.state(io);
            self.st.irq_mask.state(io);
            self.st.current_scanline.state(io);
            self.st.rng_state.state(io);
            self.oki_frac.state(io);
            self.m68k_frac.state(io);
        });
        if io.loading() {
            for (i, &w) in self.st.palette_ram.iter().enumerate() {
                self.st.palette_rgba[i] = grbx555_to_rgba(w);
            }
            self.st.rebuild_oki_window();
            self.m68k.invalidate_irq_cache();
        }
    }
}

#[cfg(test)]
pub(crate) fn synthetic_board() -> Expro02Board {
    use cab_rom::{
        EmptyRomSource, Orientation, RomEntry, RomFlags, RomRegionDesc, ScreenSpec,
        build_stored_zip, load_rom_set,
    };
    let mut main = vec![0u8; 0x4000];
    main[0..4].copy_from_slice(&0x00C8_FFFEu32.to_be_bytes());
    main[4..8].copy_from_slice(&0x0000_0400u32.to_be_bytes());
    main[0x400..0x402].copy_from_slice(&0x60FEu16.to_be_bytes());
    let spr = vec![0u8; 0x1000];
    let oki = vec![0u8; 0x1000];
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
            name: "kan_spr",
            total_size: 0x1000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "spr.rom",
                size: 0x1000,
                crc32: 0,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "oki",
            total_size: 0x1000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "oki.rom",
                size: 0x1000,
                crc32: 0,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
    ];
    static DESC: RomSetDesc = RomSetDesc {
        shortname: "galsnew",
        parent: None,
        bios: None,
        description: "Synthetic Expro02 Test",
        year: "1996",
        manufacturer: "Kaneko",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REGIONS,
    };
    let zip = build_stored_zip(&[("main.rom", &main), ("spr.rom", &spr), ("oki.rom", &oki)]);
    let loaded = load_rom_set(&DESC, &zip, &EmptyRomSource).expect("load synthetic expro02");
    Expro02Board::new(&loaded, &DriverConfig::default()).expect("synthetic expro02")
}
