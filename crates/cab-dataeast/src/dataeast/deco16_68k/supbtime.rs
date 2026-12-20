//! Data East Super Burger Time / China Town / Tumble Pop (`DE-0343`) driver.
//!
//! Hardware:
//! - Main CPU: M68000 (Data East 59) at `21.477272 MHz / 2` (`10.738636 MHz`)
//! - Sound CPU: HuC6280 (Data East 45) at `32.22 MHz / 4` master clock
//! - Sound chips: YM2151 (`3.58 MHz`) + OKIM6295 (`1.006875 MHz` or `1.073864 MHz`, pin 7 high)
//! - Video: DECO 55 / DECO 56 dual playfield (`Deco16Ic`) + DECO 52 sprites (`DecoSpr`) +
//!   12-bit `xBGR_444` palette (1024 entries)
//! - Decryption: DECO 56 tile ROM decryption (`deco56_decrypt_gfx`) on `tumblep` / `tumblepj`
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `supbtime.cpp`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_huc6280::irq as huc_irq;
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};

use crate::dataeast::shared::{
    Deco16Ic, Deco16Size, DecoHucSoundBoard, DecoHucSoundConfig, DecoMix, DecoScreen, DecoSpr,
    DecodedGfx, DrawFlags, deco56_decrypt_gfx,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

use super::common::{
    Deco16Palette, read_rom_u8, read_rom_u16, read_word_ram, require_region,
    stereo_frames_per_video_frame, write_word_ram,
};

/// Registered driver ID for the `supbtime` board family.
pub const DRIVER_ID: &str = "deco_supbtime";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Data East Super Burger Time / Tumble Pop (DE-0343)";

const SCREEN_W: u32 = 320;
const SCREEN_H: u32 = 240;
const TOTAL_SCANLINES: u32 = 274;
const VIS_TOP: u32 = 8;
const VIS_BOTTOM: u32 = 248;
const M68K_CLOCK_HZ: u32 = 10_738_636;
const REFRESH_HZ: f64 = 28_000_000.0 / 4.0 / (442.0 * 274.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SupbtimeVariant {
    Supbtime,
    Chinatwn,
    Tumblep,
}

impl SupbtimeVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "chinatwn" => Self::Chinatwn,
            "tumblep" | "tumblepj" => Self::Tumblep,
            _ => Self::Supbtime,
        }
    }
}

/// Decodes Data East DECO16 8x8 4bpp tiles with planes `[half + 8, half, 8, 0]`.
fn decode_tile_8x8(rom: &[u8]) -> DecodedGfx {
    let half_bytes = rom.len() / 2;
    let count = half_bytes / 16;
    let mut pixels = vec![0u8; count * 64];
    for tile in 0..count {
        let base = tile * 16;
        let dst_base = tile * 64;
        for y in 0..8 {
            let row = base + y * 2;
            let p0 = rom[row];
            let p1 = rom[row + 1];
            let p2 = rom[half_bytes + row];
            let p3 = rom[half_bytes + row + 1];
            let dst_row = dst_base + y * 8;
            for x in 0..8 {
                let shift = 7 - x;
                let pix = (((p3 >> shift) & 1) << 3)
                    | (((p2 >> shift) & 1) << 2)
                    | (((p1 >> shift) & 1) << 1)
                    | ((p0 >> shift) & 1);
                pixels[dst_row + x] = pix;
            }
        }
    }
    DecodedGfx { width: 8, height: 8, count, pixels }
}

/// Decodes Data East DECO16 16x16 4bpp tiles/sprites with planes `[half + 8, half, 8, 0]`
/// and X offsets `[256..263, 0..7]`.
fn decode_tile_16x16(rom: &[u8]) -> DecodedGfx {
    let half_bytes = rom.len() / 2;
    let count = half_bytes / 64;
    let mut pixels = vec![0u8; count * 256];
    for tile in 0..count {
        let base = tile * 64;
        let dst_base = tile * 256;
        for y in 0..16 {
            let dst_row = dst_base + y * 16;
            // Left half (x = 0..8) comes from byte offset +32 (bit offset 256).
            let row_l = base + 32 + y * 2;
            let lp0 = rom[row_l];
            let lp1 = rom[row_l + 1];
            let lp2 = rom[half_bytes + row_l];
            let lp3 = rom[half_bytes + row_l + 1];
            for x in 0..8 {
                let shift = 7 - x;
                pixels[dst_row + x] = (((lp3 >> shift) & 1) << 3)
                    | (((lp2 >> shift) & 1) << 2)
                    | (((lp1 >> shift) & 1) << 1)
                    | ((lp0 >> shift) & 1);
            }
            // Right half (x = 8..16) comes from byte offset +0.
            let row_r = base + y * 2;
            let rp0 = rom[row_r];
            let rp1 = rom[row_r + 1];
            let rp2 = rom[half_bytes + row_r];
            let rp3 = rom[half_bytes + row_r + 1];
            for x in 0..8 {
                let shift = 7 - x;
                pixels[dst_row + 8 + x] = (((rp3 >> shift) & 1) << 3)
                    | (((rp2 >> shift) & 1) << 2)
                    | (((rp1 >> shift) & 1) << 1)
                    | ((rp0 >> shift) & 1);
            }
        }
    }
    DecodedGfx { width: 16, height: 16, count, pixels }
}

struct SupbtimeBoard {
    desc: &'static RomSetDesc,
    variant: SupbtimeVariant,
    config: DriverConfig,
    main_cpu: M68kCpu,
    main_rom: Vec<u8>,
    work_ram: Vec<u8>,
    spriteram: Vec<u16>,
    rowscroll0: Vec<u16>,
    rowscroll1: Vec<u16>,
    tilegen: Deco16Ic,
    sprgen: DecoSpr,
    palette: Deco16Palette,
    gfx_8x8: DecodedGfx,
    gfx_16x16: DecodedGfx,
    gfx_spr: DecodedGfx,
    sound: DecoHucSoundBoard,
    mixer: AudioMixer,
    screen: DecoScreen,
    vblank_irq: bool,
    /// The cycle `vblank_irq` was raised at (`crate::m68k::Irqs` timing).
    vblank_at: u64,
    in_vblank: bool,
    /// The cycle this frame's VBLANK ends at.
    vblank_until: u64,
    /// The cycle this frame ends at.
    frame_until: u64,
    frame_number: u64,
}

impl SupbtimeBoard {
    /// The held IRQ6, as the 68000 latches it.
    fn irqs(&self) -> crate::m68k::Irqs {
        let mut irqs = crate::m68k::Irqs::default();
        if self.vblank_irq {
            irqs.raise(6, self.vblank_at);
        }
        irqs
    }

    fn build_inputs(&self, input: &FrameInput) -> (u16, u16, u16) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut inputs = 0xFFFFu16;
        if p1.has(ArcadePad::UP) {
            inputs &= !0x0001;
        }
        if p1.has(ArcadePad::DOWN) {
            inputs &= !0x0002;
        }
        if p1.has(ArcadePad::LEFT) {
            inputs &= !0x0004;
        }
        if p1.has(ArcadePad::RIGHT) {
            inputs &= !0x0008;
        }
        if p1.has(ArcadePad::BTN1) {
            inputs &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) {
            inputs &= !0x0020;
        }
        if p1.has(ArcadePad::START) {
            inputs &= !0x0080;
        }
        if p2.has(ArcadePad::UP) {
            inputs &= !0x0100;
        }
        if p2.has(ArcadePad::DOWN) {
            inputs &= !0x0200;
        }
        if p2.has(ArcadePad::LEFT) {
            inputs &= !0x0400;
        }
        if p2.has(ArcadePad::RIGHT) {
            inputs &= !0x0800;
        }
        if p2.has(ArcadePad::BTN1) {
            inputs &= !0x1000;
        }
        if p2.has(ArcadePad::BTN2) {
            inputs &= !0x2000;
        }
        if p2.has(ArcadePad::START) {
            inputs &= !0x8000;
        }

        let mut system = 0xFFF7u16;
        if p1.has(ArcadePad::COIN) {
            system &= !0x0001;
        }
        if p2.has(ArcadePad::COIN) {
            system &= !0x0002;
        }
        if p1.has(ArcadePad::SERVICE) || input.service_active {
            system &= !0x0004;
        }
        if self.in_vblank {
            system |= 0x0008;
        }

        let default_lo: u8 = match self.variant {
            SupbtimeVariant::Tumblep => 0xFF,
            SupbtimeVariant::Supbtime | SupbtimeVariant::Chinatwn => 0xFE,
        };
        let mut dsw_lo = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            default_lo
        };
        let mut dsw_hi = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            0xFE // Demo Sounds ON (bit 8 = 0), Normal difficulty, 3 lives
        };

        if self.config.difficulty != Difficulty::Default {
            let bits: u8 = match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x10,
                Difficulty::Normal => 0x30,
                Difficulty::Hard => 0x20,
                Difficulty::Hardest => 0x00,
                Difficulty::Default => 0x30,
            };
            dsw_hi = (dsw_hi & !0x30) | bits;
        }
        if self.variant == SupbtimeVariant::Tumblep && self.config.free_play {
            dsw_lo |= 0x01;
        }
        let dsw = (u16::from(dsw_hi) << 8) | u16::from(dsw_lo);
        (inputs, system, dsw)
    }

    fn render_frame(&mut self) {
        let flip = self.tilegen.flip_screen();
        self.sprgen.flip_screen = flip;
        self.screen.clear(self.palette.palette.get(768));

        let no_cb = |_: &mut u32, _: &mut u32, _: usize, _: bool| {};
        match self.variant {
            SupbtimeVariant::Supbtime | SupbtimeVariant::Chinatwn => {
                self.tilegen.draw_playfield(
                    1,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.gfx_8x8,
                    &self.gfx_16x16,
                    Some(&self.rowscroll1),
                    0,
                    VIS_TOP as i32,
                    DrawFlags::TRANSPARENT,
                    0,
                    0xFF,
                    no_cb,
                );
                self.sprgen.draw_sprites(
                    &mut self.screen,
                    &self.palette.palette,
                    &self.gfx_spr,
                    &self.spriteram,
                    self.frame_number,
                    VIS_TOP as i32,
                    0,
                    |word2, _| (word2 >> 9) & 0x0F,
                    None::<fn(u16, bool) -> u8>,
                );
                self.tilegen.draw_playfield(
                    0,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.gfx_8x8,
                    &self.gfx_16x16,
                    Some(&self.rowscroll0),
                    0,
                    VIS_TOP as i32,
                    DrawFlags::TRANSPARENT,
                    0,
                    0xFF,
                    no_cb,
                );
            }
            SupbtimeVariant::Tumblep => {
                self.tilegen.draw_playfield(
                    1,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.gfx_8x8,
                    &self.gfx_16x16,
                    Some(&self.rowscroll1),
                    0,
                    VIS_TOP as i32,
                    DrawFlags::OPAQUE,
                    0,
                    0xFF,
                    no_cb,
                );
                self.tilegen.draw_playfield(
                    0,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.gfx_8x8,
                    &self.gfx_16x16,
                    Some(&self.rowscroll0),
                    0,
                    VIS_TOP as i32,
                    DrawFlags::TRANSPARENT,
                    0,
                    0xFF,
                    no_cb,
                );
                self.sprgen.draw_sprites(
                    &mut self.screen,
                    &self.palette.palette,
                    &self.gfx_spr,
                    &self.spriteram,
                    self.frame_number,
                    VIS_TOP as i32,
                    0,
                    |word2, _| (word2 >> 9) & 0x0F,
                    None::<fn(u16, bool) -> u8>,
                );
            }
        }
    }
}

struct SupbtimeBus<'a> {
    board: &'a mut SupbtimeBoard,
    inputs: u16,
    system: u16,
    dsw: u16,
}

impl SupbtimeBus<'_> {
    /// The SYSTEM port's VBLANK bit at the cycle `at` of the access: MAME's screen answers
    /// for the time of the read, not of the line.
    fn vblank_bit(&mut self, at: u64) {
        let vblank = at < self.board.vblank_until || at >= self.board.frame_until;
        self.system = (self.system & !0x0008) | if vblank { 0x0008 } else { 0 };
    }

    fn read_w(&mut self, a: u32) -> u16 {
        match self.board.variant {
            SupbtimeVariant::Supbtime => match a {
                0x000000..=0x03FFFE => read_rom_u16(&self.board.main_rom, a as usize),
                0x100000..=0x103FFE => {
                    let off = (a - 0x100000) as usize;
                    u16::from_be_bytes([self.board.work_ram[off], self.board.work_ram[off + 1]])
                }
                0x120000..=0x1207FE => {
                    read_word_ram(&self.board.spriteram, ((a - 0x120000) >> 1) as usize)
                }
                0x140000..=0x1407FE => self.board.palette.read_lo(((a - 0x140000) >> 1) as usize),
                0x180000 => self.inputs,
                0x180002 => self.dsw,
                0x180008 => self.system,
                0x18000A => {
                    self.board.vblank_irq = false;
                    0xFFFF
                }
                0x300000..=0x30000E => self.board.tilegen.control_r(((a - 0x300000) >> 1) as usize),
                0x320000..=0x321FFE => self.board.tilegen.vram_r(0, ((a - 0x320000) >> 1) as usize),
                0x322000..=0x323FFE => self.board.tilegen.vram_r(1, ((a - 0x322000) >> 1) as usize),
                0x340000..=0x3407FE => {
                    read_word_ram(&self.board.rowscroll0, ((a - 0x340000) >> 1) as usize)
                }
                0x342000..=0x3427FE => {
                    read_word_ram(&self.board.rowscroll1, ((a - 0x342000) >> 1) as usize)
                }
                _ => 0,
            },
            SupbtimeVariant::Chinatwn => match a {
                0x000000..=0x03FFFE => read_rom_u16(&self.board.main_rom, a as usize),
                0x120000..=0x1207FE => {
                    read_word_ram(&self.board.spriteram, ((a - 0x120000) >> 1) as usize)
                }
                0x140000..=0x1407FE => self.board.palette.read_lo(((a - 0x140000) >> 1) as usize),
                0x180000 => self.inputs,
                0x180002 => self.dsw,
                0x180008 => self.system,
                0x18000A => {
                    self.board.vblank_irq = false;
                    0xFFFF
                }
                0x1A0000..=0x1A3FFE => {
                    let off = (a - 0x1A0000) as usize;
                    u16::from_be_bytes([self.board.work_ram[off], self.board.work_ram[off + 1]])
                }
                0x300000..=0x30000E => self.board.tilegen.control_r(((a - 0x300000) >> 1) as usize),
                0x320000..=0x321FFE => self.board.tilegen.vram_r(0, ((a - 0x320000) >> 1) as usize),
                0x322000..=0x323FFE => self.board.tilegen.vram_r(1, ((a - 0x322000) >> 1) as usize),
                0x340000..=0x3407FE => {
                    read_word_ram(&self.board.rowscroll0, ((a - 0x340000) >> 1) as usize)
                }
                0x342000..=0x3427FE => {
                    read_word_ram(&self.board.rowscroll1, ((a - 0x342000) >> 1) as usize)
                }
                _ => 0,
            },
            SupbtimeVariant::Tumblep => match a {
                0x000000..=0x07FFFE => read_rom_u16(&self.board.main_rom, a as usize),
                0x120000..=0x123FFE => {
                    let off = (a - 0x120000) as usize;
                    u16::from_be_bytes([self.board.work_ram[off], self.board.work_ram[off + 1]])
                }
                0x140000..=0x1407FE => self.board.palette.read_lo(((a - 0x140000) >> 1) as usize),
                0x180000 => self.inputs,
                0x180002 => self.dsw,
                0x180008 => self.system,
                0x18000A => {
                    self.board.vblank_irq = false;
                    0xFFFF
                }
                0x1A0000..=0x1A07FE => {
                    read_word_ram(&self.board.spriteram, ((a - 0x1A0000) >> 1) as usize)
                }
                0x300000..=0x30000E => self.board.tilegen.control_r(((a - 0x300000) >> 1) as usize),
                0x320000..=0x320FFE => self.board.tilegen.vram_r(0, ((a - 0x320000) >> 1) as usize),
                0x322000..=0x322FFE => self.board.tilegen.vram_r(1, ((a - 0x322000) >> 1) as usize),
                0x340000..=0x3407FE => {
                    read_word_ram(&self.board.rowscroll0, ((a - 0x340000) >> 1) as usize)
                }
                0x342000..=0x3427FE => {
                    read_word_ram(&self.board.rowscroll1, ((a - 0x342000) >> 1) as usize)
                }
                // Unmapped: MAME's address space reads 0 there.
                _ => 0,
            },
        }
    }

    fn write_w(&mut self, a: u32, val: u16, mask: u16) {
        match self.board.variant {
            SupbtimeVariant::Supbtime => match a {
                0x100000..=0x103FFE => {
                    let off = (a - 0x100000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.board.work_ram[off] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.board.work_ram[off + 1] = (val & 0xFF) as u8;
                    }
                }
                0x120000..=0x1207FE => {
                    write_word_ram(
                        &mut self.board.spriteram,
                        ((a - 0x120000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x140000..=0x1407FE => {
                    self.board.palette.write_xbgr444(((a - 0x140000) >> 1) as usize, val, mask);
                }
                0x1A0000 if (mask & 0x00FF) != 0 => {
                    self.board.sound.write_soundlatch((val & 0xFF) as u8);
                }
                0x300000..=0x30000E => {
                    self.board.tilegen.control_w(((a - 0x300000) >> 1) as usize, val, mask);
                }
                0x320000..=0x321FFE => {
                    self.board.tilegen.vram_w(0, ((a - 0x320000) >> 1) as usize, val, mask);
                }
                0x322000..=0x323FFE => {
                    self.board.tilegen.vram_w(1, ((a - 0x322000) >> 1) as usize, val, mask);
                }
                0x340000..=0x3407FE => {
                    write_word_ram(
                        &mut self.board.rowscroll0,
                        ((a - 0x340000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x342000..=0x3427FE => {
                    write_word_ram(
                        &mut self.board.rowscroll1,
                        ((a - 0x342000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                _ => {}
            },
            SupbtimeVariant::Chinatwn => match a {
                0x100000 if (mask & 0x00FF) != 0 => {
                    self.board.sound.write_soundlatch((val & 0xFF) as u8);
                }
                0x120000..=0x1207FE => {
                    write_word_ram(
                        &mut self.board.spriteram,
                        ((a - 0x120000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x140000..=0x1407FE => {
                    self.board.palette.write_xbgr444(((a - 0x140000) >> 1) as usize, val, mask);
                }
                0x1A0000..=0x1A3FFE => {
                    let off = (a - 0x1A0000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.board.work_ram[off] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.board.work_ram[off + 1] = (val & 0xFF) as u8;
                    }
                }
                0x300000..=0x30000E => {
                    self.board.tilegen.control_w(((a - 0x300000) >> 1) as usize, val, mask);
                }
                0x320000..=0x321FFE => {
                    self.board.tilegen.vram_w(0, ((a - 0x320000) >> 1) as usize, val, mask);
                }
                0x322000..=0x323FFE => {
                    self.board.tilegen.vram_w(1, ((a - 0x322000) >> 1) as usize, val, mask);
                }
                0x340000..=0x3407FE => {
                    write_word_ram(
                        &mut self.board.rowscroll0,
                        ((a - 0x340000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x342000..=0x3427FE => {
                    write_word_ram(
                        &mut self.board.rowscroll1,
                        ((a - 0x342000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                _ => {}
            },
            SupbtimeVariant::Tumblep => match a {
                0x100000 if (mask & 0x00FF) != 0 => {
                    self.board.sound.write_soundlatch((val & 0xFF) as u8);
                }
                0x120000..=0x123FFE => {
                    let off = (a - 0x120000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.board.work_ram[off] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.board.work_ram[off + 1] = (val & 0xFF) as u8;
                    }
                }
                0x140000..=0x1407FE => {
                    self.board.palette.write_xbgr444(((a - 0x140000) >> 1) as usize, val, mask);
                }
                0x1A0000..=0x1A07FE => {
                    write_word_ram(
                        &mut self.board.spriteram,
                        ((a - 0x1A0000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x300000..=0x30000E => {
                    self.board.tilegen.control_w(((a - 0x300000) >> 1) as usize, val, mask);
                }
                0x320000..=0x320FFE => {
                    self.board.tilegen.vram_w(0, ((a - 0x320000) >> 1) as usize, val, mask);
                }
                0x322000..=0x322FFE => {
                    self.board.tilegen.vram_w(1, ((a - 0x322000) >> 1) as usize, val, mask);
                }
                0x340000..=0x3407FE => {
                    write_word_ram(
                        &mut self.board.rowscroll0,
                        ((a - 0x340000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x342000..=0x3427FE => {
                    write_word_ram(
                        &mut self.board.rowscroll1,
                        ((a - 0x342000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                _ => {}
            },
        }
    }
}

impl M68kBus for SupbtimeBus<'_> {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        if a < self.board.main_rom.len() as u32 {
            return read_rom_u8(&self.board.main_rom, a as usize);
        }
        self.vblank_bit(at);
        let w = self.read_w(a & !1);
        if (a & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        self.vblank_bit(at);
        self.read_w(addr & 0xFF_FFFE)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0xFF_FFFF;
        if (a & 1) == 0 {
            self.write_w(a & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_w(a & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_w(addr & 0xFF_FFFE, val, 0xFFFF);
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.board.irqs().ipl(at.saturating_sub(4))
    }

    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        self.board.irqs().ipl(sample)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.board.irqs().next(at)
    }
}

impl ArcadeDriver for SupbtimeBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Data East DE-0343: M68000 10.74MHz + HuC6280 + YM2151 + OKI6295 + DECO16IC + DecoSpr"
            .into()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        // 442x274 at 7 MHz (`supbtime.cpp` `set_raw`): frames start at VBLANK (line 248), on the
        // 68000's clock; at power on no edge has reached `/IRQ6` yet.
        let clock = u64::from(M68K_CLOCK_HZ)
            * u64::from(self.config.cpu_speed_percent.clamp(25, 400))
            / 100;
        let (start, end) = crate::frame::bounds_rate(
            self.main_cpu.cycles(),
            clock,
            7_000_000,
            442 * u64::from(TOTAL_SCANLINES),
        );
        let span = end as i64 - start;
        // 34 lines of 274 are VBLANK (lines 248 to 7).
        self.vblank_until = (start + span * 34 / i64::from(TOTAL_SCANLINES)).max(0) as u64;
        self.frame_until = end;

        for l in 0..TOTAL_SCANLINES {
            let line = (VIS_BOTTOM + l) % TOTAL_SCANLINES;
            self.in_vblank = !(VIS_TOP..VIS_BOTTOM).contains(&line);
            if l == 0 && start >= 0 {
                self.vblank_irq = true;
                self.vblank_at = start as u64;
                self.main_cpu.invalidate_irq_cache();
            }
            let (inputs, system, dsw) = self.build_inputs(input);
            let target = (start + span * i64::from(l + 1) / i64::from(TOTAL_SCANLINES)) as u64;
            let mut cpu = core::mem::replace(&mut self.main_cpu, M68kCpu::new());
            {
                let mut bus = SupbtimeBus { board: self, inputs, system, dsw };
                crate::trace::run_m68k(&mut cpu, &mut bus, target, |_| true);
            }
            self.main_cpu = cpu;
        }

        if render_video {
            self.render_frame();
        }

        let audio_frames = stereo_frames_per_video_frame(DEFAULT_SAMPLE_RATE, REFRESH_HZ);
        self.mixer.begin_frame(audio_frames);
        self.sound.step_frame(REFRESH_HZ, render_audio, &mut self.mixer);
        let _ = self.mixer.finish_frame(false);

        self.frame_number = self.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.spriteram.fill(0);
        self.rowscroll0.fill(0);
        self.rowscroll1.fill(0);
        self.tilegen.reset();
        self.sprgen.reset();
        self.palette.reset();
        self.sound.reset();
        self.mixer.reset();
        self.vblank_irq = false;
        self.in_vblank = false;
        self.frame_number = 0;

        let mut cpu = core::mem::replace(&mut self.main_cpu, M68kCpu::new());
        {
            let mut bus = SupbtimeBus { board: self, inputs: 0xFFFF, system: 0xFFF7, dsw: 0xFEFF };
            crate::m68k::reset(&mut cpu, &mut bus);
        }
        self.main_cpu = cpu;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DSBT", 2, |io, v| {
            self.main_cpu.state(io);
            io.bytes(&mut self.work_ram);
            self.spriteram.state(io);
            self.rowscroll0.state(io);
            self.rowscroll1.state(io);
            self.tilegen.state(io);
            self.sprgen.state(io);
            self.palette.state(io);
            if io.loading() {
                self.palette.refresh_all_xbgr444();
            }
            self.sound.state(io);
            self.mixer.state(io);
            self.vblank_irq.state(io);
            if v >= 2 {
                self.vblank_at.state(io);
            }
            self.in_vblank.state(io);
            self.frame_number.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Instantiates a `supbtime` / `chinatwn` / `tumblep` board driver from a loaded ROM set.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let variant = SupbtimeVariant::from_shortname(rom_set.desc.shortname);
    let main_rom = require_region(rom_set, "maincpu")?;
    let audio_rom = require_region(rom_set, "audiocpu")?;
    let mut tiles_rom = require_region(rom_set, "tiles")?;
    let sprites_rom = require_region(rom_set, "sprites")?;
    let oki_rom = require_region(rom_set, "oki")?;

    if variant == SupbtimeVariant::Tumblep {
        deco56_decrypt_gfx(&mut tiles_rom);
    }

    let gfx_8x8 = decode_tile_8x8(&tiles_rom);
    let gfx_16x16 = decode_tile_16x16(&tiles_rom);
    let gfx_spr = decode_tile_16x16(&sprites_rom);

    // Tilemap GFX base is palette index 256 (0x10 banks): PF1 = 0x10, PF2 = 0x20.
    let mut tilegen = Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, 0x10, 0x20);
    if matches!(variant, SupbtimeVariant::Chinatwn | SupbtimeVariant::Tumblep) {
        tilegen.layers[0].scrolldx_8 = (1, -1);
        tilegen.layers[0].scrolldx_16 = (1, -1);
        tilegen.layers[1].scrolldx_8 = (1, -1);
        tilegen.layers[1].scrolldx_16 = (1, -1);
    }

    let oki_clock = match variant {
        SupbtimeVariant::Tumblep => 21_477_272 / 20,
        SupbtimeVariant::Supbtime | SupbtimeVariant::Chinatwn => 32_220_000 / 32,
    };
    let sound_cfg = DecoHucSoundConfig {
        huc_clock_hz: 32_220_000 / 12,
        ym2151_clock_hz: 32_220_000 / 9,
        ym2203_clock_hz: 0,
        oki1_clock_hz: oki_clock,
        oki1_pin7: true,
        oki2_clock_hz: 0,
        oki2_pin7: true,
        ym2151_irq_mask: huc_irq::IRQ2,
        ym2203_irq_mask: 0,
        soundlatch_irq_mask: huc_irq::IRQ1,
        soundlatch_triggers_nmi: false,
        enable_psg: false,
        mix: DecoMix { mono: true, ym2203: 0.00, ym2151: 0.25, oki: [0.50, 0.00] },
        ym2203_base: 0,
        ym2151_base: 0x11_0000,
        oki1_base: 0x12_0000,
        oki2_base: 0,
        latch_base: 0x14_0000,
        ram_base: 0x1F_0000,
        ct2_switches_oki1_bank: false,
        ct1_switches_oki2_bank: false,
    };
    let sound = DecoHucSoundBoard::new(sound_cfg, audio_rom, oki_rom, Vec::new());

    let mut board = SupbtimeBoard {
        desc: rom_set.desc,
        variant,
        config: *config,
        main_cpu: M68kCpu::new(),
        main_rom,
        work_ram: vec![0u8; 0x4000],
        spriteram: vec![0u16; 0x400],
        rowscroll0: vec![0u16; 0x400],
        rowscroll1: vec![0u16; 0x400],
        tilegen,
        sprgen: DecoSpr::new(),
        palette: Deco16Palette::new(1024),
        gfx_8x8,
        gfx_16x16,
        gfx_spr,
        sound,
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        vblank_irq: false,
        vblank_at: 0,
        in_vblank: false,
        vblank_until: 0,
        frame_until: 0,
        frame_number: 0,
    };
    board.reset();
    Ok(Box::new(board))
}
