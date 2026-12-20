//! Data East Pocket Gal Deluxe (`DE-0378-2` / `DE-102` / `DE-104`) and Data West bootleg driver.
//!
//! Hardware:
//! - Original (`pktgaldx`, `pktgaldxj`, `pktgaldxa`): DECO 102 encrypted M68000 at `14 MHz`,
//!   DECO 104 protection/I/O with custom address scramble, DECO 56 dual playfield (`Deco16Ic`,
//!   DECO 56 encrypted tiles), DECO 52/71 sprites (`DecoSpr`), 24-bit `xBGR_888` palette
//!   (1024 entries), 2x OKIM6295 (`1.006875 MHz` and banked `2.01375 MHz`, pin 7 high)
//! - Bootleg (`pktgaldxb`): unencrypted M68000 at `16 MHz`, custom 16x16 4bpp sprite list
//!   renderer, 768-entry `xBGR_888` palette, direct I/O, 2x OKIM6295
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `pktgaldx.cpp`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};

use crate::dataeast::shared::{
    Deco16Ic, Deco16Size, DecoProtChip, DecoScreen, DecoSpr, DecodedGfx, DrawFlags,
    deco56_decrypt_gfx, deco102_decrypt_cpu,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

use super::common::{
    Deco16Palette, OkiChipRunner, frame_grid, optional_region, read_rom_u8, read_rom_u16,
    read_word_ram, require_region, stereo_frames_per_video_frame, vblank_span, write_word_ram,
};

/// Registered driver ID for the `pktgaldx` board family.
pub const DRIVER_ID: &str = "deco_pktgaldx";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Data East Pocket Gal Deluxe (DE-102 / DE-104)";

const SCREEN_W: u32 = 320;
const SCREEN_H: u32 = 240;
const TOTAL_SCANLINES: u32 = 256;
const VIS_TOP: u32 = 8;
const M68K_ORIG_CLOCK_HZ: u32 = 14_000_000;
const M68K_BOOT_CLOCK_HZ: u32 = 16_000_000;
const OKI1_CLOCK_HZ: u32 = 32_220_000 / 32;
const OKI2_CLOCK_HZ: u32 = 32_220_000 / 16;
const REFRESH_HZ: f64 = 58.0;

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
                pixels[dst_row + x] = (((p3 >> shift) & 1) << 3)
                    | (((p2 >> shift) & 1) << 2)
                    | (((p1 >> shift) & 1) << 1)
                    | ((p0 >> shift) & 1);
            }
        }
    }
    DecodedGfx { width: 8, height: 8, count, pixels }
}

fn decode_tile_16x16(rom: &[u8]) -> DecodedGfx {
    let half_bytes = rom.len() / 2;
    let count = half_bytes / 64;
    let mut pixels = vec![0u8; count * 256];
    for tile in 0..count {
        let base = tile * 64;
        let dst_base = tile * 256;
        for y in 0..16 {
            let dst_row = dst_base + y * 16;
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

/// Decodes `pktgaldxb` 16x16 4bpp packed sprites (`bootleg_spritelayout`).
fn decode_bootleg_16x16(rom: &[u8]) -> DecodedGfx {
    let count = rom.len() / 128;
    let mut pixels = vec![0u8; count * 256];
    const BYTE_ORDER: [usize; 8] = [6, 7, 4, 5, 2, 3, 0, 1];
    for tile in 0..count {
        let base = tile * 128;
        let dst_base = tile * 256;
        for y in 0..16 {
            let src_row = base + y * 8;
            let dst_row = dst_base + y * 16;
            for (pair, &boff) in BYTE_ORDER.iter().enumerate() {
                let b = rom[src_row + boff];
                pixels[dst_row + pair * 2] = (b >> 4) & 0x0F;
                pixels[dst_row + pair * 2 + 1] = b & 0x0F;
            }
        }
    }
    DecodedGfx { width: 16, height: 16, count, pixels }
}

struct PktgaldxBoard {
    desc: &'static RomSetDesc,
    is_bootleg: bool,
    config: DriverConfig,
    main_cpu: M68kCpu,
    main_data_rom: Vec<u8>,
    main_opcode_rom: Vec<u8>,
    work_ram: Vec<u8>,
    spriteram: Vec<u16>,
    rowscroll0: Vec<u16>,
    rowscroll1: Vec<u16>,
    bootleg_fgram: Vec<u8>,
    bootleg_bgram: Vec<u8>,
    bootleg_pal_unused: Vec<u8>,
    bootleg_300000: [u8; 16],
    tilegen: Deco16Ic,
    sprgen: DecoSpr,
    deco104: DecoProtChip,
    palette: Deco16Palette,
    gfx_8x8: DecodedGfx,
    gfx_16x16: DecodedGfx,
    gfx_spr: DecodedGfx,
    oki1: OkiChipRunner,
    oki2: OkiChipRunner,
    mixer: AudioMixer,
    screen: DecoScreen,
    vblank_irq: bool,
    in_vblank: bool,
    frame_number: u64,
}

impl PktgaldxBoard {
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
        if p1.has(ArcadePad::BTN3) {
            inputs &= !0x0040;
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
        if p2.has(ArcadePad::BTN3) {
            inputs &= !0x4000;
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

        let dsw_lo = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            0xFF
        };
        let mut dsw_hi = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            0x7F // Demo Sounds ON (bit 15 = 0)
        };

        if self.config.free_play {
            dsw_hi &= !0x20;
        }
        if self.config.difficulty != Difficulty::Default {
            let bits: u8 = match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x08,
                Difficulty::Normal => 0x0C,
                Difficulty::Hard => 0x04,
                Difficulty::Hardest => 0x00,
                Difficulty::Default => 0x0C,
            };
            dsw_hi = (dsw_hi & !0x0C) | bits;
        }

        let dsw = (u16::from(dsw_hi) << 8) | u16::from(dsw_lo);
        (inputs, system, dsw)
    }

    fn blit_bootleg_tile(&mut self, tileno: usize, colour: usize, x0: i32, y0: i32) {
        if self.gfx_spr.count == 0
            || x0 >= SCREEN_W as i32
            || x0 + 16 <= 0
            || y0 >= SCREEN_H as i32
            || y0 + 16 <= 0
        {
            return;
        }
        let tile = self.gfx_spr.tile(tileno);
        let col_base = (colour & 0x3F) << 4;
        for py in 0..16i32 {
            let sy = y0 + py;
            if sy < 0 || sy >= SCREEN_H as i32 {
                continue;
            }
            let row = (py as usize) * 16;
            for px in 0..16i32 {
                let sx = x0 + px;
                if sx < 0 || sx >= SCREEN_W as i32 {
                    continue;
                }
                let pen = tile[row + px as usize];
                if pen != 0 {
                    let rgba = self.palette.palette.get(col_base | usize::from(pen));
                    self.screen.set_pixel(sx as u32, sy as u32, rgba);
                }
            }
        }
    }

    fn render_bootleg(&mut self) {
        self.screen.clear([0, 0, 0, 255]);
        let spr_count = self.spriteram.len();

        let mut offset = 0usize;
        while offset + 4 < (0x1600 / 2).min(spr_count) {
            let tileno = (usize::from(self.spriteram[offset + 3])
                | (usize::from(self.spriteram[offset + 2]) << 16))
                ^ 0x1000;
            let colour = usize::from(self.spriteram[offset + 1] >> 1);
            let x = i32::from(self.spriteram[offset]) - 0xC2;
            let y = i32::from(self.spriteram[offset + 4] & 0x1FF) - 8;
            self.blit_bootleg_tile(tileno, colour, x, y);
            offset += 8;
        }

        let mut offset = 0x1600 / 2;
        while offset + 4 < (0x2000 / 2).min(spr_count) {
            let tileno = (usize::from(self.spriteram[offset + 3])
                | (usize::from(self.spriteram[offset + 2]) << 16))
                ^ 0x4000;
            let colour = usize::from(self.spriteram[offset + 1] >> 1);
            let x = i32::from(self.spriteram[offset] & 0x1FF) - 0xC2;
            let y = i32::from(self.spriteram[offset + 4] & 0xFF) - 8;
            self.blit_bootleg_tile(tileno, colour, x, y);
            offset += 8;
        }

        let mut offset = 0x2000 / 2;
        while offset + 4 < (0x4000 / 2).min(spr_count) {
            let tileno = (usize::from(self.spriteram[offset + 3])
                | (usize::from(self.spriteram[offset + 2]) << 16))
                ^ 0x3000;
            let colour = usize::from(self.spriteram[offset + 1] >> 1);
            let x = i32::from(self.spriteram[offset] & 0x1FF) - 0xC2;
            let y = i32::from(self.spriteram[offset + 4] & 0xFF) - 8;
            self.blit_bootleg_tile(tileno, colour, x, y);
            offset += 8;
        }
    }

    fn render_frame(&mut self) {
        if self.is_bootleg {
            self.render_bootleg();
            return;
        }

        // Sprites are flipped relative to tilemaps on Pocket Gal Deluxe.
        let flip = self.tilegen.flip_screen();
        self.sprgen.flip_screen = !flip;
        self.screen.clear(self.palette.palette.get(0));

        let bank0 = (u32::from(self.tilegen.layers[0].bankval) & 0x70) << 8;
        let bank1 = (u32::from(self.tilegen.layers[1].bankval) & 0x70) << 8;
        let no_cb = |_: &mut u32, _: &mut u32, _: usize, _: bool| {};

        self.tilegen.draw_playfield(
            1,
            &mut self.screen,
            &self.palette.palette,
            &self.gfx_8x8,
            &self.gfx_16x16,
            Some(&self.rowscroll1),
            bank1,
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
            0x200,
            |word2, _| (word2 >> 9) & 0x1F,
            None::<fn(u16, bool) -> u8>,
        );
        self.tilegen.draw_playfield(
            0,
            &mut self.screen,
            &self.palette.palette,
            &self.gfx_8x8,
            &self.gfx_16x16,
            Some(&self.rowscroll0),
            bank0,
            VIS_TOP as i32,
            DrawFlags::TRANSPARENT,
            0,
            0xFF,
            no_cb,
        );
    }
}

struct PktgaldxBus<'a> {
    board: &'a mut PktgaldxBoard,
    inputs: u16,
    system: u16,
    dsw: u16,
}

impl PktgaldxBus<'_> {
    fn read_w(&mut self, a: u32) -> u16 {
        if self.board.is_bootleg {
            match a {
                0x000000..=0x0FFFFE => read_rom_u16(&self.board.main_data_rom, a as usize),
                0x100000..=0x100FFE => {
                    let off = (a - 0x100000) as usize;
                    u16::from_be_bytes([
                        self.board.bootleg_fgram[off],
                        self.board.bootleg_fgram[off + 1],
                    ])
                }
                0x102000..=0x102FFE => {
                    let off = (a - 0x102000) as usize;
                    u16::from_be_bytes([
                        self.board.bootleg_bgram[off],
                        self.board.bootleg_bgram[off + 1],
                    ])
                }
                0x120000..=0x123FFE => {
                    read_word_ram(&self.board.spriteram, ((a - 0x120000) >> 1) as usize)
                }
                0x130000..=0x130FFE => {
                    let off = (a - 0x130000) as usize;
                    u16::from_be_bytes([
                        self.board.bootleg_pal_unused[off],
                        self.board.bootleg_pal_unused[off + 1],
                    ])
                }
                0x140000..=0x14000E => 0xFF00 | u16::from(self.board.oki1.read_status()),
                0x150000..=0x15000E => 0xFF00 | u16::from(self.board.oki2.read_status()),
                0x16500A => 0xFFFF,
                0x167842 => self.inputs,
                0x167C4C => self.dsw,
                0x167D10 | 0x167D1A => 0xFFFF,
                0x167DB2 => self.system,
                0x170000..=0x17FFFE => {
                    let off = (a - 0x170000) as usize;
                    u16::from_be_bytes([self.board.work_ram[off], self.board.work_ram[off + 1]])
                }
                0x300000..=0x30000E => {
                    let off = (a - 0x300000) as usize;
                    u16::from_be_bytes([
                        self.board.bootleg_300000[off],
                        self.board.bootleg_300000[off + 1],
                    ])
                }
                0x330000..=0x330BFE => {
                    self.board.palette.read_32_half(((a - 0x330000) >> 1) as usize, true)
                }
                _ => 0xFFFF,
            }
        } else {
            match a {
                0x000000..=0x07FFFE => read_rom_u16(&self.board.main_data_rom, a as usize),
                0x100000..=0x100FFE => self.board.tilegen.vram_r(0, ((a - 0x100000) >> 1) as usize),
                0x102000..=0x102FFE => self.board.tilegen.vram_r(1, ((a - 0x102000) >> 1) as usize),
                0x110000..=0x1107FE => {
                    read_word_ram(&self.board.rowscroll0, ((a - 0x110000) >> 1) as usize)
                }
                0x112000..=0x1127FE => {
                    read_word_ram(&self.board.rowscroll1, ((a - 0x112000) >> 1) as usize)
                }
                0x120000..=0x1207FE => {
                    read_word_ram(&self.board.spriteram, ((a - 0x120000) >> 1) as usize)
                }
                0x130000..=0x130FFE => {
                    self.board.palette.read_32_half(((a - 0x130000) >> 1) as usize, true)
                }
                0x140000..=0x14000E => 0xFF00 | u16::from(self.board.oki1.read_status()),
                0x150000..=0x15000E => 0xFF00 | u16::from(self.board.oki2.read_status()),
                0x161800..=0x16180E => self.board.tilegen.control_r(((a - 0x161800) >> 1) as usize),
                0x167800..=0x167FFE => {
                    let addr = ((a - 0x167800) & 0x7FFF) as u16;
                    let (val, _) =
                        self.board.deco104.read_data(addr, self.inputs, self.system, self.dsw);
                    val
                }
                0x170000..=0x17FFFE => {
                    let off = (a - 0x170000) as usize;
                    u16::from_be_bytes([self.board.work_ram[off], self.board.work_ram[off + 1]])
                }
                _ => 0xFFFF,
            }
        }
    }

    fn write_w(&mut self, a: u32, val: u16, mask: u16) {
        if self.board.is_bootleg {
            match a {
                0x100000..=0x100FFE => {
                    let off = (a - 0x100000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.board.bootleg_fgram[off] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.board.bootleg_fgram[off + 1] = (val & 0xFF) as u8;
                    }
                }
                0x102000..=0x102FFE => {
                    let off = (a - 0x102000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.board.bootleg_bgram[off] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.board.bootleg_bgram[off + 1] = (val & 0xFF) as u8;
                    }
                }
                0x120000..=0x123FFE => {
                    write_word_ram(
                        &mut self.board.spriteram,
                        ((a - 0x120000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x130000..=0x130FFE => {
                    let off = (a - 0x130000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.board.bootleg_pal_unused[off] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.board.bootleg_pal_unused[off + 1] = (val & 0xFF) as u8;
                    }
                }
                0x140000..=0x14000E if (mask & 0x00FF) != 0 => {
                    self.board.oki1.write((val & 0xFF) as u8);
                }
                0x150000..=0x15000E if (mask & 0x00FF) != 0 => {
                    self.board.oki2.write((val & 0xFF) as u8);
                }
                0x164800 => {
                    self.board.oki2.bank = usize::from(val & 3);
                }
                0x166800 => {
                    self.board.vblank_irq = false;
                }
                0x170000..=0x17FFFE => {
                    let off = (a - 0x170000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.board.work_ram[off] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.board.work_ram[off + 1] = (val & 0xFF) as u8;
                    }
                }
                0x300000..=0x30000E => {
                    let off = (a - 0x300000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.board.bootleg_300000[off] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.board.bootleg_300000[off + 1] = (val & 0xFF) as u8;
                    }
                }
                0x330000..=0x330BFE => {
                    self.board.palette.write_32_half(
                        ((a - 0x330000) >> 1) as usize,
                        val,
                        mask,
                        true,
                    );
                }
                _ => {}
            }
        } else {
            match a {
                0x100000..=0x100FFE => {
                    self.board.tilegen.vram_w(0, ((a - 0x100000) >> 1) as usize, val, mask);
                }
                0x102000..=0x102FFE => {
                    self.board.tilegen.vram_w(1, ((a - 0x102000) >> 1) as usize, val, mask);
                }
                0x110000..=0x1107FE => {
                    write_word_ram(
                        &mut self.board.rowscroll0,
                        ((a - 0x110000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x112000..=0x1127FE => {
                    write_word_ram(
                        &mut self.board.rowscroll1,
                        ((a - 0x112000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x120000..=0x1207FE => {
                    write_word_ram(
                        &mut self.board.spriteram,
                        ((a - 0x120000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x130000..=0x130FFE => {
                    self.board.palette.write_32_half(
                        ((a - 0x130000) >> 1) as usize,
                        val,
                        mask,
                        true,
                    );
                }
                0x140000..=0x14000E if (mask & 0x00FF) != 0 => {
                    self.board.oki1.write((val & 0xFF) as u8);
                }
                0x150000..=0x15000E if (mask & 0x00FF) != 0 => {
                    self.board.oki2.write((val & 0xFF) as u8);
                }
                0x161800..=0x16180E => {
                    self.board.tilegen.control_w(((a - 0x161800) >> 1) as usize, val, mask);
                }
                0x164800 => {
                    self.board.oki2.bank = usize::from(val & 3);
                }
                0x166800 => {
                    self.board.vblank_irq = false;
                }
                0x167800..=0x167FFE => {
                    let addr = ((a - 0x167800) & 0x7FFF) as u16;
                    let _ = self.board.deco104.write_data(addr, val, mask);
                }
                0x170000..=0x17FFFE => {
                    let off = (a - 0x170000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.board.work_ram[off] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.board.work_ram[off + 1] = (val & 0xFF) as u8;
                    }
                }
                _ => {}
            }
        }
    }
}

impl M68kBus for PktgaldxBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        if a < self.board.main_data_rom.len() as u32 {
            return read_rom_u8(&self.board.main_data_rom, a as usize);
        }
        let w = self.read_w(a & !1);
        if (a & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn fetch_byte(&mut self, addr: u32, at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        if a < self.board.main_opcode_rom.len() as u32 {
            return read_rom_u8(&self.board.main_opcode_rom, a as usize);
        }
        self.read_byte(addr, at)
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_w(addr & 0xFF_FFFE)
    }

    fn fetch_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0xFF_FFFE;
        if a < self.board.main_opcode_rom.len() as u32 {
            return read_rom_u16(&self.board.main_opcode_rom, a as usize);
        }
        self.read_word(addr, at)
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

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.board.vblank_irq { 6 } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.vblank_irq { at } else { u64::MAX }
    }
}

impl ArcadeDriver for PktgaldxBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.is_bootleg {
            "Data West Pocket Gal Deluxe Bootleg: M68000 16MHz + 2x OKI6295".into()
        } else {
            "Data East DE-0378: DECO102 14MHz + DECO104 + DECO56 + DECO52 + 2x OKI6295".into()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let clock = if self.is_bootleg { M68K_BOOT_CLOCK_HZ } else { M68K_ORIG_CLOCK_HZ };
        // 58 Hz frames start at VBLANK, which lasts 2500 us (`pktgaldx.cpp`), with the vblank
        // interrupt; none at power on.
        let (start, span) =
            frame_grid(self.main_cpu.cycles(), clock, self.config.cpu_speed_percent, 58, 1);
        let vblank = vblank_span(span, 2500, 58, 1);
        let lines = i64::from(TOTAL_SCANLINES);

        for line in 0..TOTAL_SCANLINES {
            let l = i64::from(line);
            self.in_vblank = span * l / lines < vblank;
            if line == 0 && start >= 0 {
                self.vblank_irq = true;
                self.main_cpu.invalidate_irq_cache();
            }
            let (inputs, system, dsw) = self.build_inputs(input);
            let target = (start + span * (l + 1) / lines) as u64;
            let mut cpu = core::mem::replace(&mut self.main_cpu, M68kCpu::new());
            {
                let mut bus = PktgaldxBus { board: self, inputs, system, dsw };
                cpu.run(&mut bus, target);
            }
            self.main_cpu = cpu;
        }

        if render_video {
            self.render_frame();
        }

        let audio_frames = stereo_frames_per_video_frame(DEFAULT_SAMPLE_RATE, REFRESH_HZ);
        self.mixer.begin_frame(audio_frames);
        self.oki1.step_frame(REFRESH_HZ, render_audio, &mut self.mixer, route(0.75, MSM6295));
        self.oki2.step_frame(REFRESH_HZ, render_audio, &mut self.mixer, route(0.60, MSM6295));
        let _ = self.mixer.finish_frame(false);

        self.frame_number = self.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.spriteram.fill(0);
        self.rowscroll0.fill(0);
        self.rowscroll1.fill(0);
        self.bootleg_fgram.fill(0);
        self.bootleg_bgram.fill(0);
        self.bootleg_pal_unused.fill(0);
        self.bootleg_300000.fill(0);
        self.tilegen.reset();
        self.sprgen.reset();
        self.deco104.reset();
        self.palette.reset();
        self.oki1.reset();
        self.oki2.reset();
        self.mixer.reset();
        self.vblank_irq = false;
        self.in_vblank = false;
        self.frame_number = 0;

        let mut cpu = core::mem::replace(&mut self.main_cpu, M68kCpu::new());
        {
            let mut bus = PktgaldxBus { board: self, inputs: 0xFFFF, system: 0xFFF7, dsw: 0x7FFF };
            cpu.reset(&mut bus);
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
        io.section(*b"DPGD", 1, |io, _| {
            self.main_cpu.state(io);
            io.bytes(&mut self.work_ram);
            self.spriteram.state(io);
            self.rowscroll0.state(io);
            self.rowscroll1.state(io);
            io.bytes(&mut self.bootleg_fgram);
            io.bytes(&mut self.bootleg_bgram);
            io.bytes(&mut self.bootleg_pal_unused);
            io.bytes(&mut self.bootleg_300000);
            self.tilegen.state(io);
            self.sprgen.state(io);
            self.deco104.state(io);
            self.palette.state(io);
            self.oki1.state(io);
            self.oki2.state(io);
            self.mixer.state(io);
            self.vblank_irq.state(io);
            self.in_vblank.state(io);
            self.frame_number.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Instantiates a `pktgaldx` board driver from a loaded ROM set.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let is_bootleg = rom_set.desc.shortname == "pktgaldxb";
    let raw_main = require_region(rom_set, "maincpu")?;
    let mut tiles_rom = require_region(rom_set, "tiles")?;
    let sprites_rom = optional_region(rom_set, "sprites");
    let oki1_rom = require_region(rom_set, "oki1")?;
    let oki2_rom = require_region(rom_set, "oki2")?;

    let (main_data_rom, main_opcode_rom, gfx_8x8, gfx_16x16, gfx_spr, spr_words, pal_entries) =
        if is_bootleg {
            let spr = decode_bootleg_16x16(&tiles_rom);
            (
                raw_main.clone(),
                raw_main,
                DecodedGfx::default(),
                DecodedGfx::default(),
                spr,
                0x2000usize,
                768usize,
            )
        } else {
            deco56_decrypt_gfx(&mut tiles_rom);
            let (data_rom, op_rom) = deco102_decrypt_cpu(&raw_main, 0x42BA, 0x00, 0x00);
            let g8 = decode_tile_8x8(&tiles_rom);
            let g16 = decode_tile_16x16(&tiles_rom);
            let gspr = decode_tile_16x16(&sprites_rom);
            (data_rom, op_rom, g8, g16, gspr, 0x400usize, 1024usize)
        };

    let mut deco104 = DecoProtChip::new_deco104();
    deco104.set_interface_scramble([8, 9, 4, 5, 6, 7, 1, 0, 3, 2]);
    deco104.set_use_magic_read_address_xor(false);

    let mut board = PktgaldxBoard {
        desc: rom_set.desc,
        is_bootleg,
        config: *config,
        main_cpu: M68kCpu::new(),
        main_data_rom,
        main_opcode_rom,
        work_ram: vec![0u8; 0x10000],
        spriteram: vec![0u16; spr_words],
        rowscroll0: vec![0u16; 0x400],
        rowscroll1: vec![0u16; 0x400],
        bootleg_fgram: vec![0u8; 0x1000],
        bootleg_bgram: vec![0u8; 0x1000],
        bootleg_pal_unused: vec![0u8; 0x1000],
        bootleg_300000: [0u8; 16],
        tilegen: Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, 0x00, 0x10),
        sprgen: DecoSpr::new(),
        deco104,
        palette: Deco16Palette::new(pal_entries),
        gfx_8x8,
        gfx_16x16,
        gfx_spr,
        oki1: OkiChipRunner::new(OKI1_CLOCK_HZ, true, oki1_rom),
        oki2: OkiChipRunner::new(OKI2_CLOCK_HZ, true, oki2_rom),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        vblank_irq: false,
        in_vblank: false,
        frame_number: 0,
    };
    board.reset();
    Ok(Box::new(board))
}
