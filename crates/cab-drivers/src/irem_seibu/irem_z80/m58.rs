//! Irem M58 arcade board driver (`10yard` / 10-Yard Fight, Vs. 10-Yard Fight, and clones).
//!
//! Hardware modeled from MAME `mame0289` (`src/mame/irem/m58.cpp`, BSD-3-Clause):
//! - Main CPU: Zilog Z80 at `3.072 MHz` (`18.432 MHz / 6`, `54,144` T-states/frame).
//! - Interrupts: VBlank asserts Z80 `/INT` (`irq0_line_hold`, cleared on acknowledge).
//! - Sound: Irem M52 Large board (`IremAudioVariant::M52Large`: MC6803 at `3.579545 / 4 MHz`,
//!   2x AY-3-8910, 2x MSM5205 ADPCM, 4 discrete drums) driven via `0xD000`.
//! - Video: `256x224` visible raster (`384x282` total at `6.144 MHz`, `56.7376 Hz`,
//!   `Orientation::Horizontal`):
//!   - 64x32 8x8 3bpp planar scrolling background tilemap with split 32-column VRAM layout and
//!     26-line vertical offset (`scrolldy = 26`).
//!   - 24 stacked 16x32 (dual 16x16) 3bpp planar sprites (`0xC820..=0xC87F`) with lookup-PROM
//!     transparency (`indirect == 512`).
//!   - 48x224 2bpp radar/score side panel (`0x9000..=0x9FFF`) with dedicated 256-color PROM
//!     palette and disable register (`0xA800`).
//!   - Resistor-network (RESNET) color PROM decoding (`470/220` ohm R, `1000/470/220` ohm G/B,
//!     with `470` ohm sprite pull-down).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::Framebuffer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::irem_audio::{IremAudio, IremAudioVariant};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Irem M58 (10-Yard Fight) hardware.
pub const DRIVER_ID: &str = "irem_m58";

/// Visible native framebuffer width (`x = 0..256`).
const SCREEN_W: u32 = 256;
/// Visible native framebuffer height (`y = 42..266`).
const SCREEN_H: u32 = 224;
/// Exact vertical refresh rate (`6,144,000 / (384 * 282)` Hz).
const REFRESH_HZ: f64 = 56.737_588_652_482_27;
/// Stock Z80 clock frequency (`18.432 MHz / 6`).
const MAIN_CPU_HZ: u64 = 3_072_000;
/// Z80 T-states per frame (`3,072,000 * 384 * 282 / 6,144,000`).
const CYCLES_PER_FRAME: u64 = 54_144;
/// Z80 T-states from frame start until VBlank (`266 * 192`).
const VBLANK_CYCLES: u64 = 51_072;

/// Computes exact resistor DAC bit weights matching MAME `compute_resistor_weights`.
fn resistor_weights<const N: usize>(resistors: [f64; N], r_pulldown: f64, scale: f64) -> [f64; N] {
    let mut g_total = if r_pulldown > 0.0 { 1.0 / r_pulldown } else { 0.0 };
    for r in resistors {
        g_total += 1.0 / r;
    }
    let mut out = [0.0; N];
    for (slot, r) in out.iter_mut().zip(resistors) {
        *slot = ((1.0 / r) / g_total) * 255.0 * scale;
    }
    out
}

/// Combines 2-bit resistor weights and rounds to `0..=255` (MAME `combine_weights`).
#[inline]
fn combine_2(w: [f64; 2], b0: u8, b1: u8) -> u8 {
    let sum = w[0] * f64::from(b0 & 1) + w[1] * f64::from(b1 & 1);
    (sum + 0.5).clamp(0.0, 255.0) as u8
}

/// Combines 3-bit resistor weights and rounds to `0..=255` (MAME `combine_weights`).
#[inline]
fn combine_3(w: [f64; 3], b0: u8, b1: u8, b2: u8) -> u8 {
    let sum = w[0] * f64::from(b0 & 1) + w[1] * f64::from(b1 & 1) + w[2] * f64::from(b2 & 1);
    (sum + 0.5).clamp(0.0, 255.0) as u8
}

/// Decoded M58 palettes and sprite lookup table.
struct M58Palette {
    /// 256 character RGBA8888 colors (32 palettes x 8 pens).
    chars: [[u8; 4]; 256],
    /// 256 radar/score panel RGBA8888 colors.
    radar: [[u8; 4]; 256],
    /// 16 base sprite RGBA8888 colors (entry 0 is transparent).
    sprite_colors: [[u8; 4]; 16],
    /// 256-entry sprite pen-to-color lookup table (low 4 bits).
    sprite_lut: [u8; 256],
}

/// Decodes M58 character, radar, and sprite palettes from the `0x520`-byte PROM region.
fn decode_palette(proms: &[u8], reverse_sprite_prom: bool) -> M58Palette {
    let get = |idx: usize| -> u8 { proms.get(idx).copied().unwrap_or(0) };

    // Characters and radar have no pull-down resistor (max voltage = 1.0 -> scale = 1.0).
    let wr_bg = resistor_weights([470.0, 220.0], 0.0, 1.0);
    let wg_bg = resistor_weights([1000.0, 470.0, 220.0], 0.0, 1.0);
    let wb_bg = resistor_weights([1000.0, 470.0, 220.0], 0.0, 1.0);

    // Sprites share the same global scale (1.0) with a 470 ohm pull-down on each channel.
    let wr_sp = resistor_weights([470.0, 220.0], 470.0, 1.0);
    let wg_sp = resistor_weights([1000.0, 470.0, 220.0], 470.0, 1.0);
    let wb_sp = resistor_weights([1000.0, 470.0, 220.0], 470.0, 1.0);

    let mut chars = [[0u8, 0, 0, 0xFF]; 256];
    for (i, slot) in chars.iter_mut().enumerate() {
        let promval = (get(i) & 0x0F) | (get(0x100 + i) << 4);
        let r = combine_2(wr_bg, promval >> 6, promval >> 7);
        let g = combine_3(wg_bg, promval >> 3, promval >> 4, promval >> 5);
        let b = combine_3(wb_bg, promval, promval >> 1, promval >> 2);
        *slot = [r, g, b, 0xFF];
    }

    let mut radar = [[0u8, 0, 0, 0xFF]; 256];
    for (i, slot) in radar.iter_mut().enumerate() {
        let promval = (get(0x320 + i) & 0x0F) | (get(0x420 + i) << 4);
        let r = combine_2(wr_bg, promval >> 6, promval >> 7);
        let g = combine_3(wg_bg, promval >> 3, promval >> 4, promval >> 5);
        let b = combine_3(wb_bg, promval, promval >> 1, promval >> 2);
        *slot = [r, g, b, 0xFF];
    }

    // Apply MAME `ROM_GROUPSIZE(16) | ROM_REVERSE` to sprite palette PROM on Taito US sets.
    let mut sprite_prom = [0u8; 32];
    for (i, slot) in sprite_prom.iter_mut().enumerate() {
        *slot = get(0x200 + i);
    }
    if reverse_sprite_prom {
        sprite_prom[..16].reverse();
        sprite_prom[16..32].reverse();
    }

    let mut sprite_colors = [[0u8, 0, 0, 0xFF]; 16];
    for (i, slot) in sprite_colors.iter_mut().enumerate() {
        let promval = sprite_prom[i];
        let r = combine_2(wr_sp, promval >> 6, promval >> 7);
        let g = combine_3(wg_sp, promval >> 3, promval >> 4, promval >> 5);
        let b = combine_3(wb_sp, promval, promval >> 1, promval >> 2);
        *slot = [r, g, b, 0xFF];
    }

    let mut sprite_lut = [0u8; 256];
    for (i, slot) in sprite_lut.iter_mut().enumerate() {
        *slot = get(0x220 + i) & 0x0F;
    }

    M58Palette { chars, radar, sprite_colors, sprite_lut }
}

/// Decodes 8x8 3bpp planar background tiles (`gfx_8x8x3_planar`).
fn decode_tiles(rom: &[u8]) -> Vec<[u8; 64]> {
    let plane_sz = rom.len() / 3;
    let count = (plane_sz / 8).max(1);
    let mut tiles = vec![[0u8; 64]; count];
    for (t, tile) in tiles.iter_mut().enumerate() {
        let base = t * 8;
        if base + 8 > plane_sz {
            break;
        }
        for y in 0..8usize {
            let p2 = rom[plane_sz * 2 + base + y];
            let p1 = rom[plane_sz + base + y];
            let p0 = rom[base + y];
            for x in 0..8usize {
                let bit = 7 - x;
                tile[y * 8 + x] =
                    (((p2 >> bit) & 1) << 2) | (((p1 >> bit) & 1) << 1) | ((p0 >> bit) & 1);
            }
        }
    }
    tiles
}

/// Decodes 16x16 3bpp planar sprites matching MAME `m58` `spritelayout`.
fn decode_sprites(rom: &[u8]) -> Vec<[u8; 256]> {
    let plane_sz = rom.len() / 3;
    let count = (plane_sz / 32).max(1);
    let mut sprites = vec![[0u8; 256]; count];
    for (s, sprite) in sprites.iter_mut().enumerate() {
        let base = s * 32;
        if base + 32 > plane_sz {
            break;
        }
        for y in 0..16usize {
            for x in 0..16usize {
                let byte_off = y + if x < 8 { 0 } else { 16 };
                let bit = 7 - (x & 7);
                let p2 = (rom[plane_sz * 2 + base + byte_off] >> bit) & 1;
                let p1 = (rom[plane_sz + base + byte_off] >> bit) & 1;
                let p0 = (rom[base + byte_off] >> bit) & 1;
                sprite[y * 16 + x] = (p2 << 2) | (p1 << 1) | p0;
            }
        }
    }
    sprites
}

/// Temporary Z80 bus view during M58 frame execution.
struct M58Bus<'a> {
    rom: &'a [u8],
    vram: &'a mut [u8; 0x1000],
    panel_ram: &'a mut [u8; 0x1000],
    spriteram: &'a mut [u8; 0x0060],
    work_ram: &'a mut [u8; 0x1000],
    scroll_x_low: &'a mut u8,
    scroll_x_high: &'a mut u8,
    scroll_y_low: &'a mut u8,
    score_panel_disabled: &'a mut u8,
    flipscreen_reg: &'a mut u8,
    irq_pending: &'a mut bool,
    audio: &'a mut IremAudio,
    audio_synced_at: &'a mut u64,
    main_clock_hz: u64,
    render_audio: bool,
    in0: u8,
    in1: u8,
    in2: u8,
    dsw1: u8,
    dsw2: u8,
}

impl Z80Bus for M58Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x5FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0x8FFF => self.vram[usize::from(address - 0x8000)],
            0xA000 => *self.scroll_x_low,
            0xA200 => *self.scroll_x_high,
            0xA400 => *self.scroll_y_low,
            0xA800 => *self.score_panel_disabled,
            0xC820..=0xC87F => self.spriteram[usize::from(address - 0xC820)],
            0xD000 => self.in0,
            0xD001 => self.in1,
            0xD002 => self.in2,
            0xD003 => self.dsw1,
            0xD004 => self.dsw2,
            0xE000..=0xEFFF => self.work_ram[usize::from(address - 0xE000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x8000..=0x8FFF => self.vram[usize::from(address - 0x8000)] = value,
            0x9000..=0x9FFF => self.panel_ram[usize::from(address - 0x9000)] = value,
            0xA000 => *self.scroll_x_low = value,
            0xA200 => *self.scroll_x_high = value,
            0xA400 => *self.scroll_y_low = value,
            0xA800 => *self.score_panel_disabled = value,
            0xC820..=0xC87F => self.spriteram[usize::from(address - 0xC820)] = value,
            0xD000 => {
                if at > *self.audio_synced_at {
                    let delta = at - *self.audio_synced_at;
                    self.audio.step_for_main_cycles(delta, self.main_clock_hz, self.render_audio);
                    *self.audio_synced_at = at;
                }
                self.audio.write_cmd(value);
            }
            0xD001 => *self.flipscreen_reg = value,
            0xE000..=0xEFFF => self.work_ram[usize::from(address - 0xE000)] = value,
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
        *self.irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if *self.irq_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

/// Irem M58 (10-Yard Fight / Vs. 10-Yard Fight) arcade board driver.
pub struct M58Driver {
    desc: &'static RomSetDesc,
    /// `true` on `vs10yard` and `vs10yardu`, where `IN1` bit 4 (`0x10`) must read `0`.
    vs_in1_bit4_low: bool,
    rom: Vec<u8>,
    tiles: Vec<[u8; 64]>,
    sprites: Vec<[u8; 256]>,
    palette: M58Palette,
    cpu: Z80Cpu,
    vram: [u8; 0x1000],
    panel_ram: [u8; 0x1000],
    spriteram: [u8; 0x0060],
    work_ram: [u8; 0x1000],
    scroll_x_low: u8,
    scroll_x_high: u8,
    scroll_y_low: u8,
    score_panel_disabled: u8,
    flipscreen_reg: u8,
    last_dsw2: u8,
    irq_pending: bool,
    audio: IremAudio,
    fb: Framebuffer,
    config: DriverConfig,
}

impl M58Driver {
    /// Creates a new Irem M58 driver from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if any required ROM region (`maincpu`, `soundcpu`, `tiles`, `sprites`,
    /// `proms`) is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let sound_rom = rom_set.require_region("soundcpu")?.to_vec();
        let tiles_rom = rom_set.require_region("tiles")?;
        let sprites_rom = rom_set.require_region("sprites")?;
        let proms = rom_set.require_region("proms")?;

        let shortname = rom_set.desc.shortname;
        let reverse_sprite_prom = matches!(shortname, "vs10yardu" | "10yard85");
        let vs_in1_bit4_low = matches!(shortname, "vs10yard" | "vs10yardu");

        let tiles = decode_tiles(tiles_rom);
        let sprites = decode_sprites(sprites_rom);
        let palette = decode_palette(proms, reverse_sprite_prom);
        let audio = IremAudio::new(IremAudioVariant::M52Large, sound_rom);

        Ok(Self {
            desc: rom_set.desc,
            vs_in1_bit4_low,
            rom: main_rom,
            tiles,
            sprites,
            palette,
            cpu: crate::z80::power_on(),
            vram: [0; 0x1000],
            panel_ram: [0; 0x1000],
            spriteram: [0; 0x0060],
            work_ram: [0; 0x1000],
            scroll_x_low: 0,
            scroll_x_high: 0,
            scroll_y_low: 0,
            score_panel_disabled: 0,
            flipscreen_reg: 0,
            last_dsw2: 0xFD,
            irq_pending: false,
            audio,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            config: *config,
        })
    }

    fn build_inputs(&self, input: &FrameInput) -> (u8, u8, u8, u8, u8) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let dip_a = if input.dip_a != 0 { input.dip_a } else { self.config.dip_a };
        let dip_b = if input.dip_b != 0 { input.dip_b } else { self.config.dip_b };

        let mut in0 = 0xFFu8;
        if p1.has(ArcadePad::START) {
            in0 &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            in0 &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            in0 &= !0x04;
        }
        if p1.has(ArcadePad::COIN) {
            in0 &= !0x08;
        }

        let mut in1 = if self.vs_in1_bit4_low { 0xEFu8 } else { 0xFFu8 };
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
        if p2.has(ArcadePad::COIN) {
            in2 &= !0x10;
        }
        if p2.has(ArcadePad::BTN2) {
            in2 &= !0x20;
        }
        if p2.has(ArcadePad::BTN1) {
            in2 &= !0x80;
        }

        // DSW1 default: bits 0..1 off (0x03), ball-dead time Normal (0x0C), 1C/1C (0xF0) = 0xFF.
        let mut dsw1 = if dip_a != 0 { dip_a } else { 0xFF };
        match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => {
                dsw1 = (dsw1 & !0x0C) | 0x0C;
            }
            Difficulty::Hard => dsw1 = (dsw1 & !0x0C) | 0x04,
            Difficulty::Hardest => dsw1 &= !0x0C,
            Difficulty::Default => {}
        }
        if self.config.free_play {
            dsw1 &= !0xF0;
        }

        // DSW2 default: flip off (0x01), upright (0x00), coin mode 1 (0x04), cheats/test off = 0xFD.
        let mut dsw2 = if dip_b != 0 { dip_b } else { 0xFD };
        if input.service_active || p1.has(ArcadePad::TEST) {
            dsw2 &= !0x80;
        }

        (in0, in1, in2, dsw1, dsw2)
    }

    #[inline]
    fn effective_flip(&self) -> bool {
        ((self.flipscreen_reg & 1) ^ ((!self.last_dsw2) & 1)) != 0
    }

    fn render_video(&mut self) {
        let flip = self.effective_flip();
        let scroll_x = usize::from(self.scroll_x_high) * 0x100 + usize::from(self.scroll_x_low);
        let scroll_y = usize::from(self.scroll_y_low);
        let rgba = self.fb.rgba_mut();
        let w = SCREEN_W as usize;
        let h = SCREEN_H as usize;
        let tile_count = self.tiles.len();

        // 1. Background 64x32 tilemap with split 32-column VRAM mapping and scrolldy = 26
        //    (visible MAME rows 42..266 map to unflipped tilemap rows 16..240 + scroll_y).
        for fb_y in 0..h {
            let uy = if flip { (h - 1) - fb_y } else { fb_y };
            let map_y = (uy + 16 + scroll_y) & 0xFF;
            let tile_row = map_y >> 3;
            let py_in_tile = map_y & 7;
            let row_base = fb_y * w * 4;

            for fb_x in 0..w {
                let ux = if flip { (w - 1) - fb_x } else { fb_x };
                let map_x = (ux + scroll_x) & 0x1FF;
                let tile_col = map_x >> 3;
                let px_in_tile = map_x & 7;

                let tile_idx = if tile_col >= 32 {
                    (tile_row + 32) * 32 + (tile_col - 32)
                } else {
                    tile_row * 32 + tile_col
                };
                let offs = tile_idx * 2;
                let attr = self.vram[offs + 1];
                let code =
                    (usize::from(self.vram[offs]) | (usize::from(attr & 0xC0) << 2)) % tile_count;
                let color = usize::from(attr & 0x1F);
                let tx = if (attr & 0x20) != 0 { 7 - px_in_tile } else { px_in_tile };
                let pen = usize::from(self.tiles[code][py_in_tile * 8 + tx]);
                let px = self.palette.chars[color * 8 + pen];
                let off = row_base + fb_x * 4;
                rgba[off..off + 4].copy_from_slice(&px);
            }
        }

        // 2. 24 stacked 16x32 sprites (two 16x16 halves each, back-to-front).
        let sprite_count = self.sprites.len();
        for idx in (0..24usize).rev() {
            let offs = idx * 4;
            let attr = self.spriteram[offs + 1];
            let bank = usize::from((attr & 0x20) >> 5);
            let mut code1 = usize::from(self.spriteram[offs + 2] & 0xBF);
            let code2;
            let color = usize::from(attr & 0x1F);
            let mut flipx = (attr & 0x40) != 0;
            let mut flipy = (attr & 0x80) != 0;
            let mut sx = i32::from(self.spriteram[offs + 3]);
            let mut sy1 = 210 - i32::from(self.spriteram[offs]);
            let sy2;

            if flipy {
                code2 = code1;
                code1 += 0x40;
            } else {
                code2 = code1 + 0x40;
            }

            if flip {
                sx = 240 - sx;
                sy2 = 192 - sy1;
                sy1 = sy2 + 0x10;
                flipx = !flipx;
                flipy = !flipy;
            } else {
                sy2 = sy1 + 0x10;
            }

            let lut_base = color * 8;
            for (code, sy) in [(code1 + 256 * bank, sy1), (code2 + 256 * bank, sy2)] {
                let sprite = &self.sprites[code % sprite_count];
                for py in 0..16usize {
                    let dy = sy + py as i32;
                    if !(0..h as i32).contains(&dy) {
                        continue;
                    }
                    let src_y = if flipy { 15 - py } else { py };
                    let row_base = (dy as usize) * w * 4;
                    for px_i in 0..16usize {
                        let dx = sx + px_i as i32;
                        if !(0..w as i32).contains(&dx) {
                            continue;
                        }
                        let src_x = if flipx { 15 - px_i } else { px_i };
                        let pen = usize::from(sprite[src_y * 16 + src_x]);
                        let pal_entry = usize::from(self.palette.sprite_lut[lut_base + pen]);
                        if pal_entry == 0 {
                            continue;
                        }
                        let px = self.palette.sprite_colors[pal_entry];
                        let off = row_base + (dx as usize) * 4;
                        rgba[off..off + 4].copy_from_slice(&px);
                    }
                }
            }
        }

        // 3. Radar / score panel overlay (48x224 on right side, or left side when flipped).
        if self.score_panel_disabled == 0 {
            let x_range = if flip { 0..48usize } else { 208..256usize };
            for fb_y in 0..h {
                let panel_y = if flip { 239 - fb_y } else { fb_y + 16 };
                let row_base = fb_y * w * 4;
                for fb_x in x_range.clone() {
                    let panel_x = if flip { 55 - fb_x } else { fb_x - 200 };
                    let byte_col = (panel_x >> 2) + 1;
                    let bit_idx = panel_x & 3;
                    let data = self.panel_ram[panel_y * 16 + byte_col];
                    let raw = (data >> bit_idx) & 0x11;
                    let col = usize::from(((raw >> 3) | raw) & 3);
                    let radar_idx = (panel_y & 0xFC) + col;
                    let px = self.palette.radar[radar_idx];
                    let off = row_base + fb_x * 4;
                    rgba[off..off + 4].copy_from_slice(&px);
                }
            }
        }
    }
}

/// Registry constructor for [`M58Driver`].
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(M58Driver::new(rom_set, config)?))
}

impl ArcadeDriver for M58Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Irem M58 (Z80 @ 3.072 MHz, M52 Large Audio, 256x224 Horizontal)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (in0, in1, in2, dsw1, dsw2) = self.build_inputs(input);
        self.last_dsw2 = dsw2;

        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let main_clock_hz = (MAIN_CPU_HZ * speed) / 100;
        let frame_cycles = (CYCLES_PER_FRAME * speed) / 100;
        let vblank_cycles = (VBLANK_CYCLES * speed) / 100;

        self.audio.begin_frame();
        let start = self.cpu.cycles();
        let mut audio_synced_at = start;

        {
            let mut bus = M58Bus {
                rom: &self.rom,
                vram: &mut self.vram,
                panel_ram: &mut self.panel_ram,
                spriteram: &mut self.spriteram,
                work_ram: &mut self.work_ram,
                scroll_x_low: &mut self.scroll_x_low,
                scroll_x_high: &mut self.scroll_x_high,
                scroll_y_low: &mut self.scroll_y_low,
                score_panel_disabled: &mut self.score_panel_disabled,
                flipscreen_reg: &mut self.flipscreen_reg,
                irq_pending: &mut self.irq_pending,
                audio: &mut self.audio,
                audio_synced_at: &mut audio_synced_at,
                main_clock_hz,
                render_audio,
                in0,
                in1,
                in2,
                dsw1,
                dsw2,
            };
            self.cpu.run(&mut bus, start + vblank_cycles);
            *bus.irq_pending = true;
            self.cpu.run(&mut bus, start + frame_cycles);
        }

        let end = self.cpu.cycles();
        if end > audio_synced_at {
            self.audio.step_for_main_cycles(end - audio_synced_at, main_clock_hz, render_audio);
        }
        let _ = self.audio.finish_frame(REFRESH_HZ, render_audio);

        if render_video {
            self.render_video();
        }
    }

    fn reset(&mut self) {
        self.cpu = crate::z80::power_on();
        self.vram.fill(0);
        self.panel_ram.fill(0);
        self.spriteram.fill(0);
        self.work_ram.fill(0);
        self.scroll_x_low = 0;
        self.scroll_x_high = 0;
        self.scroll_y_low = 0;
        self.score_panel_disabled = 0;
        self.flipscreen_reg = 0;
        self.last_dsw2 = 0xFD;
        self.irq_pending = false;
        self.audio.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"IM58", 1, |io, _| {
            self.cpu.state(io);
            self.vram.state(io);
            self.panel_ram.state(io);
            self.spriteram.state(io);
            self.work_ram.state(io);
            self.scroll_x_low.state(io);
            self.scroll_x_high.state(io);
            self.scroll_y_low.state(io);
            self.score_panel_disabled.state(io);
            self.flipscreen_reg.state(io);
            self.last_dsw2.state(io);
            self.irq_pending.state(io);
            self.audio.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

#[cfg(test)]
mod tests {
    use cab_rom::{
        EmptyRomSource, Orientation, RomEntry, RomFlags, RomRegionDesc, ScreenSpec,
        build_stored_zip, load_rom_set,
    };

    use super::*;

    #[test]
    fn m58_resnet_palette_and_16_byte_sprite_prom_reversal() {
        let mut proms = vec![0u8; 0x0520];
        proms[0x000] = 0x0F;
        proms[0x100] = 0x0F;
        proms[0x200] = 0xFF;
        proms[0x20F] = 0xC0;

        let pal_std = decode_palette(&proms, false);
        assert_eq!(pal_std.chars[0], [255, 255, 255, 255]);
        // Sprite pulldown reduces max channel below 255.
        assert!(pal_std.sprite_colors[0][0] < 220);
        assert!(pal_std.sprite_colors[0][0] > 180);

        let pal_rev = decode_palette(&proms, true);
        // Reversing first 16 bytes moves index 15 (0xC0 = pure red) to index 0.
        assert_eq!(pal_rev.sprite_colors[0], pal_std.sprite_colors[15]);
        assert_eq!(pal_rev.sprite_colors[15], pal_std.sprite_colors[0]);
    }

    #[test]
    fn m58_synthetic_step_and_savestate_roundtrip() {
        static REGIONS: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x10000,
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
                name: "soundcpu",
                total_size: 0x10000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "snd.bin",
                    size: 0x2000,
                    crc32: 0,
                    offset: 0xE000,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "tiles",
                total_size: 0x6000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "tiles.bin",
                    size: 0x6000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "sprites",
                total_size: 0xC000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "spr.bin",
                    size: 0xC000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "proms",
                total_size: 0x0520,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "proms.bin",
                    size: 0x0520,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
        ];
        static DESC: RomSetDesc = RomSetDesc {
            shortname: "10yard",
            parent: None,
            bios: None,
            description: "Synthetic 10-Yard Fight",
            year: "1983",
            manufacturer: "Irem",
            driver_id: DRIVER_ID,
            screen: ScreenSpec {
                width: SCREEN_W,
                height: SCREEN_H,
                refresh_hz: REFRESH_HZ,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 2,
            uses_pointer: false,
            uses_analog: false,
            regions: REGIONS,
        };

        let mut main = vec![0u8; 0x2000];
        // Write radar pixel, trigger sound command, then loop.
        main[..12].copy_from_slice(&[
            0x3E, 0xFF, 0x32, 0x03, 0x91, // LD A, 0xFF; LD (0x9103), A
            0x3E, 0x02, 0x32, 0x00, 0xD0, // LD A, 0x02; LD (0xD000), A
            0x18, 0xFE, // JR -2
        ]);
        let mut snd = vec![0u8; 0x2000];
        snd[0x0000] = 0x20;
        snd[0x0001] = 0xFE;
        snd[0x1FFE] = 0xE0;
        snd[0x1FFF] = 0x00;

        let zip = build_stored_zip(&[
            ("main.bin", &main),
            ("snd.bin", &snd),
            ("tiles.bin", &vec![0u8; 0x6000]),
            ("spr.bin", &vec![0u8; 0xC000]),
            ("proms.bin", &vec![0xFFu8; 0x0520]),
        ]);
        let loaded = load_rom_set(&DESC, &zip, &EmptyRomSource).expect("load m58 synth");
        let cfg = DriverConfig::default();
        let mut a = create(&loaded, &cfg).expect("create A");
        let mut b = create(&loaded, &cfg).expect("create B");
        let input = FrameInput::default();

        for _ in 0..3 {
            a.step_frame(&input, true, true);
        }
        let mut save_io = StateIo::save();
        a.state(&mut save_io);
        assert!(save_io.failed().is_none());

        let mut load_io = StateIo::load(save_io.into_bytes());
        b.state(&mut load_io);
        assert!(load_io.failed().is_none());

        for _ in 0..3 {
            a.step_frame(&input, true, true);
            b.step_frame(&input, true, true);
        }
        assert_eq!(a.video_frame().rgba, b.video_frame().rgba);
        assert_eq!(a.audio_samples(), b.audio_samples());
    }
}
