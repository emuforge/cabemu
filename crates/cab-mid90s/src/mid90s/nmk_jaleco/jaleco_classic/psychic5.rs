//! Jaleco / NMK Psychic 5 hardware driver (`psychic5`, `psychic5j`, `bombsa`).
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! `src/mame/jaleco/psychic5.cpp` and `src/mame/jaleco/jalblend.cpp`
//! (BSD-3-Clause; Jarek Parchanski, David Haywood, Luca Elia):
//! - Main CPU: Z80 at 6 MHz (`12 MHz / 2`), banked 16 KiB ROM at `$8000..=$BFFF`,
//!   paged VRAM/IO bank, IM0 `RST 08h` (scanline 0) and `RST 10h` (scanline 240).
//! - Audio CPU: Z80 at 5 MHz (IM1 driven by YM2203 #1 IRQ).
//! - Sound: 2x YM2203 at 1.5 MHz (`12 MHz / 8`).
//! - Video: 256x224 (`ROT270`, ~54.00 Hz), scrolling 16x16 BG tilemap (64x32 on
//!   `psychic5`, 128x32 on `bombsa`), 16x16 / 32x32 sprites (with Jaleco color
//!   blending on `psychic5`), 8x8 foreground tilemap, BG palette intensity,
//!   greyscale effect, and title-screen clip wipe (`psychic5`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::DOUBLE;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

use super::common::{
    DecodedGfx, GfxLayout, Ym2203Runner, blit_tile, blit_tile_blend, frame_audio_samples,
    jaleco_blend, pal4bit, read_pad_with_stick, scale_cycles,
};

/// Driver identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "psychic5";

const MAIN_CLOCK_HZ: u64 = 12_000_000 / 2; // 6_000_000 Hz
const AUDIO_CLOCK_HZ: u64 = 5_000_000;
const YM2203_CLOCK_HZ: u64 = 12_000_000 / 8; // 1_500_000 Hz
const HTOTAL: u64 = 394;
const VTOTAL: u32 = 282;
const REFRESH_HZ: f64 = (MAIN_CLOCK_HZ as f64) / ((HTOTAL as f64) * (VTOTAL as f64)); // 54.001512 Hz
const BASE_MAIN_FRAME_CYCLES: u64 = HTOTAL * (VTOTAL as u64); // 111_108
const BASE_AUDIO_FRAME_CYCLES: u64 = 92_590; // 5_000_000 / 54.001512
const VIS_Y_OFFSET: i32 = 16;
const VIS_W: u32 = 256;
const VIS_H: u32 = 224;

const CHAR_LAYOUT: GfxLayout<'static> = GfxLayout {
    width: 8,
    height: 8,
    plane_offsets: &[0, 1, 2, 3],
    x_offsets: &[0, 4, 8, 12, 16, 20, 24, 28],
    y_offsets: &[0, 32, 64, 96, 128, 160, 192, 224],
    char_increment: 32 * 8,
};

const SPRITE_LAYOUT: GfxLayout<'static> = GfxLayout {
    width: 16,
    height: 16,
    plane_offsets: &[0, 1, 2, 3],
    x_offsets: &[0, 4, 8, 12, 16, 20, 24, 28, 512, 516, 520, 524, 528, 532, 536, 540],
    y_offsets: &[0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480],
    char_increment: 128 * 8,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Psychic5Variant {
    Psychic5,
    Bombsa,
}

impl Psychic5Variant {
    fn from_shortname(name: &str) -> Self {
        if name == "bombsa" { Self::Bombsa } else { Self::Psychic5 }
    }
}

/// Psychic 5 / Bombs Away arcade board state.
pub struct Psychic5Driver {
    desc: &'static RomSetDesc,
    variant: Psychic5Variant,

    main_rom: Vec<u8>,
    bank_rom: Vec<u8>,
    bank_mask: u8,
    audio_rom: Vec<u8>,

    spr_gfx: DecodedGfx,
    bg_gfx: DecodedGfx,
    fg_gfx: DecodedGfx,

    main_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,

    bank_latch: u8,
    vram_page: u8,
    flip_screen: bool,
    title_screen: u8,
    bombsa_unknown: u8,
    palette_intensity: u16,

    // Psychic 5 title-screen background wipe state machine
    bg_clip_mode: u8,
    sx1: i32,
    sy1: i32,
    sy2: i32,

    main_irq_pending: bool,
    main_irq_vector: u8,

    bg_videoram: [u8; 0x2000], // 0x1000 on psychic5, 0x2000 on bombsa
    dummy_ram: [u8; 0x1000],   // psychic5 bank 0 $D000..=$DFFF
    fg_videoram: [u8; 0x800],
    bg_control: [u8; 5],
    palette_ram_sp: [u8; 0x200],
    palette_ram_bg: [u8; 0x200],
    palette_ram_tx: [u8; 0x200],
    work_ram_lo: [u8; 0x1000], // psychic5 $E000..=$EFFF, bombsa $C000..=$CFFF
    bombsa_io_ram: [u8; 0x200], // bombsa $D000..=$D1FF
    spriteram: [u8; 0x600],
    work_ram_hi: [u8; 0x800], // psychic5 $F800..=$FFFF, bombsa $D800..=$DFFF
    audio_ram: [u8; 0x800],

    // Derived palette caches (768 entries)
    palette_rgb: [[u8; 4]; 768],
    palette_alpha: [u8; 768],

    soundlatch: u8,
    ym1: Ym2203Runner,
    ym2: Ym2203Runner,
    mixer: AudioMixer,
    fb: Framebuffer,

    config: DriverConfig,
    audio_frac: u64,
}

/// Constructs a [`Psychic5Driver`] from a loaded ROM set and configuration.
///
/// # Errors
/// Returns an error if any required ROM region is missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let variant = Psychic5Variant::from_shortname(rom_set.desc.shortname);
    let (fm, ssg) = if variant == Psychic5Variant::Bombsa { (1.0, 0.30) } else { (0.50, 0.15) };
    let main_rom = rom_set.require_region("maincpu")?.to_vec();
    let bank_rom = rom_set.require_region("bankrom")?.to_vec();
    let audio_rom = rom_set.require_region("audiocpu")?.to_vec();

    let bank_count = (bank_rom.len() / 0x4000).max(1);
    let bank_mask = (bank_count.saturating_sub(1)) as u8;

    let spr_gfx = DecodedGfx::decode(rom_set.require_region("gfx1")?, &SPRITE_LAYOUT);
    let bg_gfx = DecodedGfx::decode(rom_set.require_region("gfx2")?, &SPRITE_LAYOUT);
    let fg_gfx = DecodedGfx::decode(rom_set.require_region("gfx3")?, &CHAR_LAYOUT);

    let mut driver = Psychic5Driver {
        desc: rom_set.desc,
        variant,
        main_rom,
        bank_rom,
        bank_mask,
        audio_rom,
        spr_gfx,
        bg_gfx,
        fg_gfx,
        main_cpu: crate::z80::power_on(),
        audio_cpu: crate::z80::power_on(),
        bank_latch: 0xFF,
        vram_page: 0,
        flip_screen: false,
        title_screen: 0,
        bombsa_unknown: 0,
        palette_intensity: 0,
        bg_clip_mode: 0,
        sx1: 0,
        sy1: 0,
        sy2: 0,
        main_irq_pending: false,
        main_irq_vector: 0xCF,
        bg_videoram: [0; 0x2000],
        dummy_ram: [0; 0x1000],
        fg_videoram: [0; 0x800],
        bg_control: [0; 5],
        palette_ram_sp: [0; 0x200],
        palette_ram_bg: [0; 0x200],
        palette_ram_tx: [0; 0x200],
        work_ram_lo: [0; 0x1000],
        bombsa_io_ram: [0; 0x200],
        spriteram: [0; 0x600],
        work_ram_hi: [0; 0x800],
        audio_ram: [0; 0x800],
        palette_rgb: [[0, 0, 0, 0xFF]; 768],
        palette_alpha: [0; 768],
        soundlatch: 0,
        ym1: Ym2203Runner::new(YM2203_CLOCK_HZ, fm, ssg),
        ym2: Ym2203Runner::new(YM2203_CLOCK_HZ, fm, ssg),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        fb: Framebuffer::new(VIS_W, VIS_H),
        config: *config,
        audio_frac: 0,
    };
    driver.reset();
    Ok(Box::new(driver))
}

impl Psychic5Driver {
    #[inline]
    fn change_palette_entry(&mut self, offset: usize, bank: u8) {
        let (lo, hi, palbase) = match bank {
            0 => (self.palette_ram_sp[offset & !1], self.palette_ram_sp[offset | 1], 0x000),
            1 => (self.palette_ram_bg[offset & !1], self.palette_ram_bg[offset | 1], 0x100),
            _ => (self.palette_ram_tx[offset & !1], self.palette_ram_tx[offset | 1], 0x200),
        };
        let color = palbase + (offset >> 1);
        self.palette_rgb[color] = [pal4bit(lo >> 4), pal4bit(lo), pal4bit(hi >> 4), 0xFF];
        self.palette_alpha[color] = hi & 0x0F;
    }

    fn rebuild_all_palettes(&mut self) {
        for off in (0..0x200).step_by(2) {
            self.change_palette_entry(off, 0);
            self.change_palette_entry(off, 1);
            self.change_palette_entry(off, 2);
        }
    }

    fn set_background_palette_intensity(&mut self) {
        self.palette_intensity =
            u16::from(self.palette_ram_sp[0x1FF]) | (u16::from(self.palette_ram_sp[0x1FE]) << 8);

        let ir = pal4bit((self.palette_intensity >> 12) as u8);
        let ig = pal4bit((self.palette_intensity >> 8) as u8);
        let ib = pal4bit((self.palette_intensity >> 4) as u8);
        let ix = (self.palette_intensity & 0x0F) as u8;
        let irgb = [ir, ig, ib, 0xFF];
        let grey = (self.bg_control[4] & 2) != 0;
        let title = (self.title_screen & 1) != 0;

        for i in 0..0x100usize {
            let lo = self.palette_ram_bg[i * 2];
            let hi = self.palette_ram_bg[i * 2 + 1];
            let r = pal4bit(lo >> 4);
            let g = pal4bit(lo);
            let b = pal4bit(hi >> 4);
            if grey {
                let val = ((u16::from(r) + u16::from(g) + u16::from(b)) / 3) as u8;
                self.palette_rgb[0x100 + i] = jaleco_blend([val, val, val, 0xFF], irgb, ix | 0x08);
            } else if !title {
                self.palette_rgb[0x100 + i] = jaleco_blend([r, g, b, 0xFF], irgb, ix | 0x08);
            }
        }
    }

    fn read_system(&self, input: &FrameInput) -> u8 {
        let p1 = read_pad_with_stick(input, 0);
        let p2 = read_pad_with_stick(input, 1);
        let mut v = 0xFFu8;
        if (p1 & ArcadePad::START) != 0 {
            v &= !0x01;
        }
        if (p2 & ArcadePad::START) != 0 {
            v &= !0x02;
        }
        if self.variant == Psychic5Variant::Bombsa
            && (input.service_active
                || (p1 & (ArcadePad::SERVICE | ArcadePad::TEST)) != 0
                || (p2 & (ArcadePad::SERVICE | ArcadePad::TEST)) != 0)
        {
            v &= !0x20;
        }
        if (p1 & ArcadePad::COIN) != 0 {
            v &= !0x40;
        }
        if (p2 & ArcadePad::COIN) != 0 {
            v &= !0x80;
        }
        v
    }

    fn read_player(&self, input: &FrameInput, player: usize) -> u8 {
        let pad = read_pad_with_stick(input, player);
        let mut v = 0xFFu8;
        if (pad & ArcadePad::RIGHT) != 0 {
            v &= !0x01;
        }
        if (pad & ArcadePad::LEFT) != 0 {
            v &= !0x02;
        }
        if (pad & ArcadePad::DOWN) != 0 {
            v &= !0x04;
        }
        if (pad & ArcadePad::UP) != 0 {
            v &= !0x08;
        }
        // Psychic 5 swaps P1 button bits (0x10 = BTN2, 0x20 = BTN1); P2 and Bombs Away are standard.
        if self.variant == Psychic5Variant::Psychic5 && player == 0 {
            if (pad & ArcadePad::BTN2) != 0 {
                v &= !0x10;
            }
            if (pad & ArcadePad::BTN1) != 0 {
                v &= !0x20;
            }
        } else {
            if (pad & ArcadePad::BTN1) != 0 {
                v &= !0x10;
            }
            if (pad & ArcadePad::BTN2) != 0 {
                v &= !0x20;
            }
        }
        v
    }

    fn read_dsw1(&self, input: &FrameInput) -> u8 {
        if input.dip_a != 0 {
            return input.dip_a;
        }
        if self.config.dip_a != 0 {
            return self.config.dip_a;
        }
        match self.variant {
            Psychic5Variant::Psychic5 => {
                // Default: Flip Off (0x01), Unused (0x06), Normal (0x08),
                // Upright (0x00), Demo Sounds On (0x20), Lives 3 (0xC0) -> 0xEF
                let mut v = 0xEFu8;
                if matches!(self.config.difficulty, Difficulty::Hard | Difficulty::Hardest) {
                    v &= !0x08;
                }
                v
            }
            Psychic5Variant::Bombsa => {
                // Default: Coin A 1C/1C (0x00), unknown bits 0x3F
                0x3F
            }
        }
    }

    fn read_dsw2(&self, input: &FrameInput) -> u8 {
        if input.dip_b != 0 {
            return input.dip_b;
        }
        if self.config.dip_b != 0 {
            return self.config.dip_b;
        }
        0xFF
    }

    fn render_bg_tilemap(&mut self, pal_base: usize, cols: usize, clip: (i32, i32, i32, i32)) {
        let (min_x, max_x, min_y, max_y) = clip;
        if min_x > max_x || min_y > max_y {
            return;
        }
        let scrollx = i32::from(self.bg_control[0]) | (i32::from(self.bg_control[1]) << 8);
        let scrolly = i32::from(self.bg_control[2]) | (i32::from(self.bg_control[3]) << 8);
        let map_w_mask = (cols * 16 - 1) as i32;
        let flip = self.flip_screen;
        let rgba = self.fb.rgba_mut();

        let y_start = (min_y - VIS_Y_OFFSET).max(0) as usize;
        let y_end = ((max_y + 1) - VIS_Y_OFFSET).clamp(0, VIS_H as i32) as usize;
        let x_start = min_x.max(0) as usize;
        let x_end = (max_x + 1).clamp(0, VIS_W as i32) as usize;

        for sy in y_start..y_end {
            let screen_y = sy as i32 + VIS_Y_OFFSET;
            let eff_y = if flip { 255 - screen_y } else { screen_y };
            let wy = (eff_y + scrolly) & 0x1FF;
            let tile_row = (wy >> 4) as usize;
            let py_in_tile = (wy & 15) as usize;
            let row_off = sy * 256 * 4;
            for sx in x_start..x_end {
                let eff_x = if flip { 255 - sx as i32 } else { sx as i32 };
                let wx = (eff_x + scrollx) & map_w_mask;
                let tile_col = (wx >> 4) as usize;
                let px_in_tile = (wx & 15) as usize;

                let ti = (tile_col * 32 + tile_row) << 1;
                let lo = self.bg_videoram[ti];
                let attr = self.bg_videoram[ti + 1];
                let code = usize::from(lo) | (usize::from(attr & 0xC0) << 2);
                let color = usize::from(attr & 0x0F);
                let tx = if (attr & 0x10) != 0 { 15 - px_in_tile } else { px_in_tile };
                let ty = if (attr & 0x20) != 0 { 15 - py_in_tile } else { py_in_tile };
                let pen = self.bg_gfx.pixel(code, tx, ty);
                let col = self.palette_rgb[pal_base + color * 16 + usize::from(pen)];
                let dst = row_off + sx * 4;
                rgba[dst..dst + 4].copy_from_slice(&col);
            }
        }
    }

    fn render_fg_tilemap(&mut self, pal_base: usize) {
        let flip = self.flip_screen;
        let rgba = self.fb.rgba_mut();
        for sy in 0..(VIS_H as usize) {
            let screen_y = sy as i32 + VIS_Y_OFFSET;
            let eff_y = if flip { 255 - screen_y } else { screen_y };
            let tile_row = ((eff_y >> 3) & 31) as usize;
            let py_in_tile = (eff_y & 7) as usize;
            let row_off = sy * 256 * 4;
            for sx in 0..256usize {
                let eff_x = if flip { 255 - sx as i32 } else { sx as i32 };
                let tile_col = ((eff_x >> 3) & 31) as usize;
                let px_in_tile = (eff_x & 7) as usize;

                let ti = (tile_col * 32 + tile_row) << 1;
                let lo = self.fg_videoram[ti];
                let attr = self.fg_videoram[ti + 1];
                let code = usize::from(lo) | (usize::from(attr & 0xC0) << 2);
                let color = usize::from(attr & 0x0F);
                let tx = if (attr & 0x10) != 0 { 7 - px_in_tile } else { px_in_tile };
                let ty = if (attr & 0x20) != 0 { 7 - py_in_tile } else { py_in_tile };
                let pen = self.fg_gfx.pixel(code, tx, ty);
                if pen != 15 {
                    let col = self.palette_rgb[pal_base + color * 16 + usize::from(pen)];
                    let dst = row_off + sx * 4;
                    rgba[dst..dst + 4].copy_from_slice(&col);
                }
            }
        }
    }

    fn render_sprites(&mut self, pal_base_offset: usize, use_blend: bool) {
        let flip = self.flip_screen;
        for offs in (0..0x600).step_by(16) {
            let attr = self.spriteram[offs + 13];
            if (attr & 0x02) != 0 {
                continue;
            }
            let code = usize::from(self.spriteram[offs + 14]) | (usize::from(attr & 0xC0) << 2);
            let color = usize::from(self.spriteram[offs + 15] & 0x0F);
            let mut flipx = (attr & 0x10) != 0;
            let mut flipy = (attr & 0x20) != 0;
            let mut sx = i32::from(self.spriteram[offs + 12]);
            let mut sy = i32::from(self.spriteram[offs + 11]);
            let is_32 = (attr & 0x08) != 0;

            if (attr & 0x01) != 0 {
                sx -= 256;
            }
            if (attr & 0x04) != 0 {
                sy -= 256;
            }

            if flip {
                sx = 224 - sx;
                sy = 224 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            let pal_base = pal_base_offset + color * 16;
            let pal_rgb = &self.palette_rgb;
            let pal_alpha = &self.palette_alpha;

            let draw_one = |fb: &mut Framebuffer, c: usize, dx: i32, dy: i32| {
                if use_blend {
                    blit_tile_blend(
                        fb,
                        &self.spr_gfx,
                        c,
                        dx,
                        dy - VIS_Y_OFFSET,
                        flipx,
                        flipy,
                        Some(15),
                        |px| {
                            let idx = pal_base + usize::from(px);
                            (pal_rgb[idx], pal_alpha[idx])
                        },
                    );
                } else {
                    blit_tile(
                        fb,
                        &self.spr_gfx,
                        c,
                        dx,
                        dy - VIS_Y_OFFSET,
                        flipx,
                        flipy,
                        Some(15),
                        |px| pal_rgb[pal_base + usize::from(px)],
                    );
                }
            };

            if is_32 {
                let (x0, x1) = if flipx { (2, 0) } else { (0, 2) };
                let (y0, y1) = if flipy { (1, 0) } else { (0, 1) };
                draw_one(&mut self.fb, code + x0 + y0, sx, sy);
                draw_one(&mut self.fb, code + x0 + y1, sx, sy + 16);
                draw_one(&mut self.fb, code + x1 + y0, sx + 16, sy);
                draw_one(&mut self.fb, code + x1 + y1, sx + 16, sy + 16);
            } else if flip {
                draw_one(&mut self.fb, code, sx + 16, sy + 16);
            } else {
                draw_one(&mut self.fb, code, sx, sy);
            }
        }
    }

    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);
        match self.variant {
            Psychic5Variant::Psychic5 => {
                if (self.bg_control[4] & 1) != 0 {
                    self.set_background_palette_intensity();
                    let mut min_x = 0i32;
                    let mut max_x = 255i32;
                    let mut min_y = VIS_Y_OFFSET;
                    let mut max_y = VIS_Y_OFFSET + (VIS_H as i32) - 1;

                    if (self.title_screen & 1) == 0 {
                        self.bg_clip_mode = 0;
                        self.sx1 = 0;
                        self.sy1 = 0;
                        self.sy2 = 0;
                    } else {
                        let sy1_old = self.sy1;
                        let sx1_old = self.sx1;
                        let sy2_old = self.sy2;

                        self.sy1 = i32::from(self.spriteram[11]);
                        self.sx1 = i32::from(self.spriteram[12]);
                        self.sy2 = i32::from(self.spriteram[11 + 128]);

                        match self.bg_clip_mode {
                            0 | 4 => {
                                if sy1_old != self.sy1 {
                                    self.bg_clip_mode += 1;
                                }
                            }
                            2 | 6 => {
                                if sy2_old != self.sy2 {
                                    self.bg_clip_mode += 1;
                                }
                            }
                            8 | 10 | 12 | 14 => {
                                if sx1_old != self.sx1 {
                                    self.bg_clip_mode += 1;
                                }
                            }
                            1 | 5 => {
                                if self.sy1 == 0xF0 {
                                    self.bg_clip_mode += 1;
                                }
                            }
                            3 | 7 => {
                                if self.sy2 == 0xF0 {
                                    self.bg_clip_mode += 1;
                                }
                            }
                            9 | 11 => {
                                if self.sx1 == 0xF0 {
                                    self.bg_clip_mode += 1;
                                }
                            }
                            13 | 15 => {
                                if sx1_old == 0xF0 {
                                    self.bg_clip_mode += 1;
                                }
                                if self.sy1 != 0x00 {
                                    self.bg_clip_mode = 0;
                                }
                            }
                            16 if self.sy1 != 0x00 => {
                                self.bg_clip_mode = 0;
                            }
                            _ => {}
                        }

                        match self.bg_clip_mode {
                            0 | 4 | 8 | 12 | 16 => {
                                min_x = 0;
                                max_x = 0;
                                min_y = 0;
                                max_y = 0;
                            }
                            1 => min_y = min_y.max(self.sy1),
                            3 => max_y = max_y.min(self.sy2),
                            5 => max_y = max_y.min(self.sy1),
                            7 => min_y = min_y.max(self.sy2),
                            9 | 15 => min_x = min_x.max(self.sx1),
                            11 | 13 => max_x = max_x.min(self.sx1),
                            _ => {}
                        }

                        if self.flip_screen {
                            let (nmin_x, nmax_x) = (255 - max_x, 255 - min_x);
                            let (nmin_y, nmax_y) = (255 - max_y, 255 - min_y);
                            min_x = nmin_x;
                            max_x = nmax_x;
                            min_y = nmin_y;
                            max_y = nmax_y;
                        }
                    }

                    self.render_bg_tilemap(0x100, 64, (min_x, max_x, min_y, max_y));
                }

                if (self.title_screen & 1) == 0 {
                    self.render_sprites(0x000, true);
                }
                self.render_fg_tilemap(0x200);
            }
            Psychic5Variant::Bombsa => {
                // Bombs Away palette bases: BG = 0x000, FG = 0x100, Sprites = 0x200
                if (self.bg_control[4] & 1) != 0 {
                    self.render_bg_tilemap(
                        0x000,
                        128,
                        (0, 255, VIS_Y_OFFSET, VIS_Y_OFFSET + (VIS_H as i32) - 1),
                    );
                } else {
                    self.fb.clear(self.palette_rgb[0x0FF]);
                }
                self.render_sprites(0x200, false);
                self.render_fg_tilemap(0x100);
            }
        }
    }
}

struct MainBus<'a> {
    drv: &'a mut Psychic5Driver,
    input: &'a FrameInput,
}

impl Z80Bus for MainBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => *self.drv.main_rom.get(usize::from(address)).unwrap_or(&0xFF),
            0x8000..=0xBFFF => {
                let bank = usize::from(self.drv.bank_latch & self.drv.bank_mask);
                let off = bank * 0x4000 + usize::from(address - 0x8000);
                *self.drv.bank_rom.get(off).unwrap_or(&0xFF)
            }
            _ => match self.drv.variant {
                Psychic5Variant::Psychic5 => match address {
                    0xC000..=0xDFFF => {
                        if (self.drv.vram_page & 1) == 0 {
                            if address <= 0xCFFF {
                                self.drv.bg_videoram[usize::from(address - 0xC000)]
                            } else {
                                self.drv.dummy_ram[usize::from(address - 0xD000)]
                            }
                        } else {
                            match address {
                                0xC000 => self.drv.read_system(self.input),
                                0xC001 => self.drv.read_player(self.input, 0),
                                0xC002 => self.drv.read_player(self.input, 1),
                                0xC003 => self.drv.read_dsw1(self.input),
                                0xC004 => self.drv.read_dsw2(self.input),
                                0xC308..=0xC30C => {
                                    self.drv.bg_control[usize::from(address - 0xC308)]
                                }
                                0xC400..=0xC5FF => {
                                    self.drv.palette_ram_sp[usize::from(address - 0xC400)]
                                }
                                0xC800..=0xC9FF => {
                                    self.drv.palette_ram_bg[usize::from(address - 0xC800)]
                                }
                                0xCA00..=0xCBFF => {
                                    self.drv.palette_ram_tx[usize::from(address - 0xCA00)]
                                }
                                0xD000..=0xD7FF => {
                                    self.drv.fg_videoram[usize::from(address - 0xD000)]
                                }
                                _ => 0xFF,
                            }
                        }
                    }
                    0xE000..=0xEFFF => self.drv.work_ram_lo[usize::from(address - 0xE000)],
                    0xF001 | 0xF004..=0xF1FF => 0x00,
                    0xF002 => self.drv.bank_latch,
                    0xF003 => self.drv.vram_page & 1,
                    0xF200..=0xF7FF => self.drv.spriteram[usize::from(address - 0xF200)],
                    0xF800..=0xFFFF => self.drv.work_ram_hi[usize::from(address - 0xF800)],
                    _ => 0xFF,
                },
                Psychic5Variant::Bombsa => match address {
                    0xC000..=0xCFFF => self.drv.work_ram_lo[usize::from(address - 0xC000)],
                    0xD002 => self.drv.bank_latch,
                    0xD003 => self.drv.vram_page & 1,
                    0xD000..=0xD1FF => self.drv.bombsa_io_ram[usize::from(address - 0xD000)],
                    0xD200..=0xD7FF => self.drv.spriteram[usize::from(address - 0xD200)],
                    0xD800..=0xDFFF => self.drv.work_ram_hi[usize::from(address - 0xD800)],
                    0xE000..=0xFFFF => {
                        if (self.drv.vram_page & 1) == 0 {
                            self.drv.bg_videoram[usize::from(address - 0xE000)]
                        } else {
                            match address {
                                0xE000 => self.drv.read_system(self.input),
                                0xE001 => self.drv.read_player(self.input, 0),
                                0xE002 => self.drv.read_player(self.input, 1),
                                0xE003 => self.drv.read_dsw1(self.input),
                                0xE004 => self.drv.read_dsw2(self.input),
                                0xE308..=0xE30C => {
                                    self.drv.bg_control[usize::from(address - 0xE308)]
                                }
                                0xE800..=0xEFFF => {
                                    self.drv.fg_videoram[usize::from(address - 0xE800)]
                                }
                                0xF000..=0xF1FF => {
                                    self.drv.palette_ram_sp[usize::from(address - 0xF000)]
                                }
                                0xF200..=0xF3FF => {
                                    self.drv.palette_ram_bg[usize::from(address - 0xF200)]
                                }
                                0xF400..=0xF5FF => {
                                    self.drv.palette_ram_tx[usize::from(address - 0xF400)]
                                }
                                _ => 0xFF,
                            }
                        }
                    }
                    _ => 0xFF,
                },
            },
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match self.drv.variant {
            Psychic5Variant::Psychic5 => match address {
                0xC000..=0xDFFF => {
                    if (self.drv.vram_page & 1) == 0 {
                        if address <= 0xCFFF {
                            self.drv.bg_videoram[usize::from(address - 0xC000)] = value;
                        } else {
                            self.drv.dummy_ram[usize::from(address - 0xD000)] = value;
                        }
                    } else {
                        match address {
                            0xC308..=0xC30C => {
                                self.drv.bg_control[usize::from(address - 0xC308)] = value;
                            }
                            0xC400..=0xC5FF => {
                                let off = usize::from(address - 0xC400);
                                self.drv.palette_ram_sp[off] = value;
                                self.drv.change_palette_entry(off, 0);
                            }
                            0xC800..=0xC9FF => {
                                let off = usize::from(address - 0xC800);
                                self.drv.palette_ram_bg[off] = value;
                                self.drv.change_palette_entry(off, 1);
                            }
                            0xCA00..=0xCBFF => {
                                let off = usize::from(address - 0xCA00);
                                self.drv.palette_ram_tx[off] = value;
                                self.drv.change_palette_entry(off, 2);
                            }
                            0xD000..=0xD7FF => {
                                self.drv.fg_videoram[usize::from(address - 0xD000)] = value;
                            }
                            _ => {}
                        }
                    }
                }
                0xE000..=0xEFFF => self.drv.work_ram_lo[usize::from(address - 0xE000)] = value,
                0xF000 => self.drv.soundlatch = value,
                0xF001 => {
                    if (value & 0x80) != 0 {
                        self.drv.flip_screen = !self.drv.flip_screen;
                    }
                }
                0xF002 => self.drv.bank_latch = value,
                0xF003 => self.drv.vram_page = value & 1,
                0xF005 => self.drv.title_screen = value,
                0xF200..=0xF7FF => self.drv.spriteram[usize::from(address - 0xF200)] = value,
                0xF800..=0xFFFF => self.drv.work_ram_hi[usize::from(address - 0xF800)] = value,
                _ => {}
            },
            Psychic5Variant::Bombsa => match address {
                0xC000..=0xCFFF => self.drv.work_ram_lo[usize::from(address - 0xC000)] = value,
                0xD000..=0xD1FF => {
                    self.drv.bombsa_io_ram[usize::from(address - 0xD000)] = value;
                    match address {
                        0xD000 => self.drv.soundlatch = value,
                        0xD001 => {
                            if (value & 0x80) != 0 {
                                self.drv.flip_screen = !self.drv.flip_screen;
                            }
                        }
                        0xD002 => self.drv.bank_latch = value,
                        0xD003 => self.drv.vram_page = value & 1,
                        0xD005 => self.drv.bombsa_unknown = value,
                        _ => {}
                    }
                }
                0xD200..=0xD7FF => self.drv.spriteram[usize::from(address - 0xD200)] = value,
                0xD800..=0xDFFF => self.drv.work_ram_hi[usize::from(address - 0xD800)] = value,
                0xE000..=0xFFFF => {
                    if (self.drv.vram_page & 1) == 0 {
                        self.drv.bg_videoram[usize::from(address - 0xE000)] = value;
                    } else {
                        match address {
                            0xE308..=0xE30C => {
                                self.drv.bg_control[usize::from(address - 0xE308)] = value;
                            }
                            0xE800..=0xEFFF => {
                                self.drv.fg_videoram[usize::from(address - 0xE800)] = value;
                            }
                            0xF000..=0xF1FF => {
                                let off = usize::from(address - 0xF000);
                                self.drv.palette_ram_sp[off] = value;
                                self.drv.change_palette_entry(off, 0);
                            }
                            0xF200..=0xF3FF => {
                                let off = usize::from(address - 0xF200);
                                self.drv.palette_ram_bg[off] = value;
                                self.drv.change_palette_entry(off, 1);
                            }
                            0xF400..=0xF5FF => {
                                let off = usize::from(address - 0xF400);
                                self.drv.palette_ram_tx[off] = value;
                                self.drv.change_palette_entry(off, 2);
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            },
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.drv.main_irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.drv.main_irq_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.drv.main_irq_pending = false;
        self.drv.main_irq_vector
    }
}

struct AudioBus<'a> {
    variant: Psychic5Variant,
    audio_rom: &'a [u8],
    audio_ram: &'a mut [u8; 0x800],
    soundlatch: u8,
    ym1: &'a mut Ym2203Runner,
    ym2: &'a mut Ym2203Runner,
    last_sync_cycle: u64,
    render_audio: bool,
}

impl AudioBus<'_> {
    #[inline]
    fn sync_audio(&mut self, at: u64) {
        if at > self.last_sync_cycle {
            let delta = at - self.last_sync_cycle;
            self.last_sync_cycle = at;
            self.ym1.step_cpu_cycles(delta, AUDIO_CLOCK_HZ, self.render_audio);
            self.ym2.step_cpu_cycles(delta, AUDIO_CLOCK_HZ, self.render_audio);
        }
    }
}

impl Z80Bus for AudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let rom_end = if self.variant == Psychic5Variant::Bombsa { 0xBFFF } else { 0x7FFF };
        if address <= rom_end {
            *self.audio_rom.get(usize::from(address)).unwrap_or(&0xFF)
        } else if (0xC000..=0xC7FF).contains(&address) {
            self.audio_ram[usize::from(address - 0xC000)]
        } else if address == 0xE000 {
            self.soundlatch
        } else {
            0xFF
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if (0xC000..=0xC7FF).contains(&address) {
            self.audio_ram[usize::from(address - 0xC000)] = value;
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        self.sync_audio(at);
        if self.variant == Psychic5Variant::Bombsa {
            match (port & 0xFF) as u8 {
                0x00..=0x01 => self.ym1.chip.read_port((port & 1) as u8),
                0x80..=0x81 => self.ym2.chip.read_port((port & 1) as u8),
                _ => 0xFF,
            }
        } else {
            0xFF
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        self.sync_audio(at);
        match (port & 0xFF) as u8 {
            0x00..=0x01 => self.ym1.chip.write_port((port & 1) as u8, value),
            0x80..=0x81 => self.ym2.chip.write_port((port & 1) as u8, value),
            _ => {}
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.sync_audio(at);
        self.ym1.chip.irq()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        at.saturating_add(128)
    }
}

impl ArcadeDriver for Psychic5Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Z80 @ 6 MHz + Z80 @ 5 MHz, 2x YM2203 @ 1.5 MHz, 256x224 (ROT270, {})",
            if self.variant == Psychic5Variant::Bombsa { "Bombs Away" } else { "Psychic 5" }
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.ym1.begin_frame();
        self.ym2.begin_frame();

        let main_total = scale_cycles(BASE_MAIN_FRAME_CYCLES, self.config.cpu_speed_percent);
        let audio_total = BASE_AUDIO_FRAME_CYCLES;
        let main_start = self.main_cpu.cycles();
        let audio_start = self.audio_cpu.cycles();

        // 47 slices of 6 scanlines = 282 scanlines (hits scanline 0 and scanline 240 = 40*6 exactly).
        const SLICES: u32 = 47;
        for slice in 0..SLICES {
            let line = slice * 6;
            if line == 0 {
                self.main_irq_pending = true;
                self.main_irq_vector = 0xCF; // RST 08h
            } else if line == 240 {
                self.main_irq_pending = true;
                self.main_irq_vector = 0xD7; // RST 10h
            }

            let main_target = main_start + (main_total * u64::from(slice + 1)) / u64::from(SLICES);
            let mut main_cpu = self.main_cpu;
            {
                let mut bus = MainBus { drv: self, input };
                main_cpu.run(&mut bus, main_target);
            }
            self.main_cpu = main_cpu;

            let audio_target =
                audio_start + (audio_total * u64::from(slice + 1)) / u64::from(SLICES);
            let sync_start = self.audio_cpu.cycles();
            let mut audio_cpu = self.audio_cpu;
            let mut bus = AudioBus {
                variant: self.variant,
                audio_rom: &self.audio_rom,
                audio_ram: &mut self.audio_ram,
                soundlatch: self.soundlatch,
                ym1: &mut self.ym1,
                ym2: &mut self.ym2,
                last_sync_cycle: sync_start,
                render_audio,
            };
            audio_cpu.run(&mut bus, audio_target);
            bus.sync_audio(audio_cpu.cycles());
            self.audio_cpu = audio_cpu;
        }

        if render_video {
            self.render_frame();
        }

        let out_frames = frame_audio_samples(DEFAULT_SAMPLE_RATE, REFRESH_HZ, &mut self.audio_frac);
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.ym1.buf, DOUBLE);
            self.mixer.mix_resampled_mono(&self.ym2.buf, DOUBLE);
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.audio_cpu.reset();
        self.bank_latch = 0xFF;
        self.vram_page = 0;
        self.flip_screen = false;
        self.title_screen = 0;
        self.bombsa_unknown = 0;
        self.palette_intensity = 0;
        self.bg_clip_mode = 0;
        self.sx1 = 0;
        self.sy1 = 0;
        self.sy2 = 0;
        self.main_irq_pending = false;
        self.main_irq_vector = 0xCF;
        self.bg_videoram.fill(0);
        self.dummy_ram.fill(0);
        self.fg_videoram.fill(0);
        self.bg_control.fill(0);
        self.palette_ram_sp.fill(0);
        self.palette_ram_bg.fill(0);
        self.palette_ram_tx.fill(0);
        self.work_ram_lo.fill(0);
        self.bombsa_io_ram.fill(0);
        self.spriteram.fill(0);
        self.work_ram_hi.fill(0);
        self.audio_ram.fill(0);
        self.palette_rgb.fill([0, 0, 0, 0xFF]);
        self.palette_alpha.fill(0);
        self.soundlatch = 0;
        self.ym1.reset();
        self.ym2.reset();
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.audio_frac = 0;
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
        io.section(*b"PSY5", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.bank_latch.state(io);
            self.vram_page.state(io);
            self.flip_screen.state(io);
            self.title_screen.state(io);
            self.bombsa_unknown.state(io);
            self.palette_intensity.state(io);
            self.bg_clip_mode.state(io);
            self.sx1.state(io);
            self.sy1.state(io);
            self.sy2.state(io);
            self.main_irq_pending.state(io);
            self.main_irq_vector.state(io);
            self.bg_videoram.state(io);
            self.dummy_ram.state(io);
            self.fg_videoram.state(io);
            self.bg_control.state(io);
            self.palette_ram_sp.state(io);
            self.palette_ram_bg.state(io);
            self.palette_ram_tx.state(io);
            self.work_ram_lo.state(io);
            self.bombsa_io_ram.state(io);
            self.spriteram.state(io);
            self.work_ram_hi.state(io);
            self.audio_ram.state(io);
            self.soundlatch.state(io);
            self.ym1.state(io);
            self.ym2.state(io);
            self.mixer.state(io);
            self.audio_frac.state(io);
        });
        if io.loading() {
            self.rebuild_all_palettes();
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram_lo)
    }
}
