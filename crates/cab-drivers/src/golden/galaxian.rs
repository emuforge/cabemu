//! Galaxian (`galaxian`) arcade board driver and shared Galaxian-derived video helpers
//! reused by Frogger and Scramble.
//!
//! Hardware architecture:
//! - CPU: Zilog Z80 at `3.072 MHz` (`18.432 MHz / 6`), `~60.606061 Hz` frame rate
//!   (`384 x 264` at `6.144 MHz`, `50,688` Z80 T-states per frame).
//! - Interrupts: Vertical blank asserts `/NMI` when `0x7001` (`irq_enable`) is set.
//! - Video: `256 x 224` native (`Orientation::Rotate90`), `32 x 32` tilemap with
//!   per-column vertical scroll and 3-bit color attributes, 8 hardware 16x16 sprites,
//!   7 white shells + 1 yellow missile, 32-byte resistor-weighted color PROM, and
//!   17-bit LFSR hardware starfield.
//! - Audio: Synthesized discrete sound channels (3-tone background hum with 4-bit LFO,
//!   variable-pitch tone generator, LFSR hit noise, and player fire pulse).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Galaxian hardware.
pub const DRIVER_ID: &str = "galaxian";

/// Z80 T-states per frame (`3,072,000 / 60.606061 = 50,688`).
pub(crate) const GALAXIAN_CYCLES_PER_FRAME: u64 = 50_688;
/// Z80 T-states until VBLANK (`224 / 264` of frame).
pub(crate) const GALAXIAN_VBLANK_CYCLES: u64 = 43_008;
/// Stereo audio frames per video frame at `44,100 Hz`.
pub(crate) const GALAXIAN_SAMPLES_PER_FRAME: usize = 728;
/// Period of Galaxian's 17-bit LFSR starfield (`2^17 - 1`).
pub(crate) const STAR_RNG_PERIOD: u32 = (1 << 17) - 1;

/// Bullet rendering mode for Galaxian-family video hardware.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BulletMode {
    /// Galaxian: 4-pixel-wide shells (white) and missile (yellow).
    Galaxian,
    /// Scramble: 2-pixel-wide yellow shells.
    Scramble,
    /// Disabled (Frogger).
    None,
}

/// Decodes a 32-byte Galaxian/Scramble/Frogger resistor-weighted color PROM (`1000/470/220` ohm
/// with 470 ohm pulldown, normalized to `224` headroom matching MAME `galaxian_palette`).
#[must_use]
pub(crate) fn decode_galaxian_palette(prom: &[u8]) -> [[u8; 4]; 32] {
    const W3: [u32; 3] = [29, 62, 133];
    const W2: [u32; 2] = [71, 153];
    let mut out = [[0, 0, 0, 0xFF]; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        let byte = prom.get(i).copied().unwrap_or(0);
        let r = (u32::from(byte & 1) * W3[0]
            + u32::from((byte >> 1) & 1) * W3[1]
            + u32::from((byte >> 2) & 1) * W3[2])
            .min(255) as u8;
        let g = (u32::from((byte >> 3) & 1) * W3[0]
            + u32::from((byte >> 4) & 1) * W3[1]
            + u32::from((byte >> 5) & 1) * W3[2])
            .min(255) as u8;
        let b = (u32::from((byte >> 6) & 1) * W2[0] + u32::from((byte >> 7) & 1) * W2[1]).min(255)
            as u8;
        *slot = [r, g, b, 0xFF];
    }
    out
}

/// Decodes 2-bit planar Galaxian/Scramble/Frogger graphics ROM (`gfx1`) into 8x8 tiles
/// and 16x16 sprites.
#[must_use]
pub(crate) fn decode_galaxian_gfx(gfx: &[u8]) -> (Vec<[u8; 64]>, Vec<[u8; 256]>) {
    let half = gfx.len() / 2;
    let tile_count = (half / 8).max(256);
    let mut tiles = vec![[0u8; 64]; tile_count];
    for (t, tile) in tiles.iter_mut().enumerate() {
        let base = t * 8;
        if base + 8 > half {
            break;
        }
        for y in 0..8usize {
            let p0_byte = gfx[base + y];
            let p1_byte = gfx[half + base + y];
            for x in 0..8usize {
                let bit = 7 - x;
                let p0 = (p0_byte >> bit) & 1;
                let p1 = (p1_byte >> bit) & 1;
                tile[y * 8 + x] = (p0 << 1) | p1;
            }
        }
    }

    let spr_count = (half / 32).max(64);
    let mut sprites = vec![[0u8; 256]; spr_count];
    for (s, sprite) in sprites.iter_mut().enumerate() {
        let base = s * 32;
        if base + 32 > half {
            break;
        }
        for y in 0..16usize {
            let y_off = if y < 8 { y } else { 16 + (y - 8) };
            for x_half in 0..2usize {
                let idx = base + y_off + x_half * 8;
                let p0_byte = gfx[idx];
                let p1_byte = gfx[half + idx];
                for bx in 0..8usize {
                    let bit = 7 - bx;
                    let p0 = (p0_byte >> bit) & 1;
                    let p1 = (p1_byte >> bit) & 1;
                    sprite[y * 16 + x_half * 8 + bx] = (p0 << 1) | p1;
                }
            }
        }
    }

    (tiles, sprites)
}

/// Precomputed 17-bit LFSR starfield table and 64-color star palette for Galaxian and Scramble.
#[derive(Clone, Debug)]
pub(crate) struct GalaxianStarTable {
    /// Entry per LFSR state: bit 7 = star visible, bits 0..5 = 6-bit RGB222 star color.
    pub entries: Vec<u8>,
    /// 64-entry star RGBA palette.
    pub colors: [[u8; 4]; 64],
}

impl GalaxianStarTable {
    #[must_use]
    pub fn build() -> Self {
        let mut entries = vec![0u8; STAR_RNG_PERIOD as usize];
        let mut shiftreg = 0u32;
        for slot in &mut entries {
            let enabled = u8::from((shiftreg & 0x1FE01) == 0x1FE00);
            let color = ((!shiftreg & 0x1F8) >> 3) as u8;
            *slot = color | (enabled << 7);
            let fb = (((shiftreg >> 12) ^ !shiftreg) & 1) << 16;
            shiftreg = (shiftreg >> 1) | fb;
        }

        // Authentic Galaxian 150/100 ohm star resistor levels compressed into 194..=255
        const STARMAP: [u8; 4] = [0, 194, 214, 255];
        let mut colors = [[0, 0, 0, 0xFF]; 64];
        for (i, slot) in colors.iter_mut().enumerate() {
            let r = STARMAP[i & 3];
            let g = STARMAP[(i >> 2) & 3];
            let b = STARMAP[(i >> 4) & 3];
            *slot = [r, g, b, 0xFF];
        }

        Self { entries, colors }
    }
}

/// Shared Galaxian-derived tilemap, sprite, bullet, and starfield renderer.
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_galaxian_frame(
    fb: &mut Framebuffer,
    vram: &[u8; 0x0400],
    objram: &[u8; 0x0100],
    tiles: &[[u8; 64]],
    sprites: &[[u8; 256]],
    palette: &[[u8; 4]; 32],
    stars: Option<(&GalaxianStarTable, bool, u32, u8)>,
    bg_fill: [u8; 4],
    frogger_water_split: bool,
    frogger_adjust: bool,
    frogger_color_rot: bool,
    bullet_mode: BulletMode,
    flip_x: bool,
    flip_y: bool,
) {
    let rgba = fb.rgba_mut();

    // 1. Background fill (black, Scramble blue, or Frogger water/road split)
    for y in 0..224usize {
        let row_ptr = y * 256 * 4;
        for x in 0..256usize {
            let px = if frogger_water_split {
                let in_water = if flip_x { x >= 128 } else { x < 128 };
                if in_water { [0x00, 0x00, 0x47, 0xFF] } else { [0, 0, 0, 0xFF] }
            } else {
                bg_fill
            };
            let off = row_ptr + x * 4;
            rgba[off..off + 4].copy_from_slice(&px);
        }
    }

    // 2. Optional 17-bit LFSR starfield (Galaxian / Scramble)
    if let Some((table, enabled, origin, blink_mask)) = stars
        && enabled
    {
        for fb_y in 0..224usize {
            let mame_y = fb_y + 16;
            let mut star_offs = (origin + (mame_y as u32) * 512) % STAR_RNG_PERIOD;
            let row_ptr = fb_y * 256 * 4;
            for x in 0..256usize {
                let enable_star = ((mame_y ^ (x >> 3)) & 1) != 0;
                let s0 = table.entries[star_offs as usize];
                star_offs += 1;
                if star_offs >= STAR_RNG_PERIOD {
                    star_offs = 0;
                }
                let s1 = table.entries[star_offs as usize];
                star_offs += 1;
                if star_offs >= STAR_RNG_PERIOD {
                    star_offs = 0;
                }
                if enable_star {
                    let chosen = if (s0 & 0x80) != 0 && (s0 & blink_mask) != 0 {
                        Some(s0 & 0x3F)
                    } else if (s1 & 0x80) != 0 && (s1 & blink_mask) != 0 {
                        Some(s1 & 0x3F)
                    } else {
                        None
                    };
                    if let Some(c) = chosen {
                        let off = row_ptr + x * 4;
                        rgba[off..off + 4].copy_from_slice(&table.colors[usize::from(c)]);
                    }
                }
            }
        }
    }

    // 3. Column-scrolled 32x32 tilemap (visible rows correspond to MAME y = 16..240)
    for col in 0..32usize {
        let raw_scroll = objram[col * 2];
        let scroll_y = if frogger_adjust { raw_scroll.rotate_right(4) } else { raw_scroll };
        let raw_color = objram[col * 2 + 1] & 0x07;
        let color = if frogger_color_rot {
            ((raw_color >> 1) & 0x03) | ((raw_color << 2) & 0x04)
        } else {
            raw_color
        };
        let pal_base = usize::from(color) * 4;

        for fb_y in 0..224usize {
            let mame_y = if flip_y { 255 - (fb_y + 16) } else { fb_y + 16 };
            let src_y = (mame_y + usize::from(scroll_y)) & 0xFF;
            let tile_row = src_y >> 3;
            let ty = src_y & 7;
            let tile_col = if flip_x { 31 - col } else { col };
            let code = usize::from(vram[tile_row * 32 + tile_col]);
            let tile = &tiles[code % tiles.len()];
            let row_ptr = fb_y * 256 * 4;
            let base_x = col * 8;
            for tx in 0..8usize {
                let src_tx = if flip_x { 7 - tx } else { tx };
                let pen = usize::from(tile[ty * 8 + src_tx]);
                if pen == 0 {
                    continue;
                }
                let px = palette[(pal_base + pen) & 31];
                let off = row_ptr + (base_x + tx) * 4;
                rgba[off..off + 4].copy_from_slice(&px);
            }
        }
    }

    // 4. Hardware sprites (8 entries at objram[0x40..0x60], drawn back-to-front)
    let clip_min_x: i32 = if flip_x { 0 } else { 17 };
    let clip_max_x: i32 = if flip_x { 256 - 17 } else { 256 };

    for sprnum in (0..8usize).rev() {
        let base = &objram[0x40 + sprnum * 4..0x40 + sprnum * 4 + 4];
        let base0 = if frogger_adjust { base[0].rotate_right(4) } else { base[0] };
        let y_adj = u8::from(sprnum < 3);
        let mut sy = 240u8.wrapping_sub(base0.wrapping_sub(y_adj));
        let mut sx = base[3].wrapping_add(1);
        let code = usize::from(base[1] & 0x3F);
        let mut spr_fx = (base[1] & 0x40) != 0;
        let mut spr_fy = (base[1] & 0x80) != 0;
        let raw_color = base[2] & 0x07;
        let color = if frogger_color_rot {
            ((raw_color >> 1) & 0x03) | ((raw_color << 2) & 0x04)
        } else {
            raw_color
        };

        if flip_x {
            sx = 240u8.wrapping_sub(sx);
            spr_fx = !spr_fx;
        }
        if flip_y {
            sy = 240u8.wrapping_sub(sy);
            spr_fy = !spr_fy;
        }

        let sprite = &sprites[code % sprites.len()];
        let pal_base = usize::from(color) * 4;

        for py in 0..16usize {
            let mame_y = i32::from(sy) + py as i32;
            let fb_y = mame_y - 16;
            if !(0..224).contains(&fb_y) {
                continue;
            }
            let src_y = if spr_fy { 15 - py } else { py };
            let row_ptr = (fb_y as usize) * 256 * 4;
            for px_i in 0..16usize {
                let dx = i32::from(sx) + px_i as i32;
                if dx < clip_min_x || dx >= clip_max_x {
                    continue;
                }
                let src_x = if spr_fx { 15 - px_i } else { px_i };
                let pen = usize::from(sprite[src_y * 16 + src_x]);
                if pen == 0 {
                    continue;
                }
                let px = palette[(pal_base + pen) & 31];
                let off = row_ptr + (dx as usize) * 4;
                rgba[off..off + 4].copy_from_slice(&px);
            }
        }
    }

    // 5. Bullets / shells / missiles (objram[0x60..0x80])
    if bullet_mode != BulletMode::None {
        let base = &objram[0x60..0x80];
        for fb_y in 0..224usize {
            let mame_y = (fb_y + 16) as u8;
            let mut shell: Option<usize> = None;
            let mut missile: Option<usize> = None;

            let effy0 = if flip_y { mame_y.wrapping_sub(1) ^ 0xFF } else { mame_y.wrapping_sub(1) };
            for which in 0..3usize {
                if base[which * 4 + 1].wrapping_add(effy0) == 0xFF {
                    shell = Some(which);
                }
            }
            let effy1 = if flip_y { mame_y ^ 0xFF } else { mame_y };
            for which in 3..8usize {
                if base[which * 4 + 1].wrapping_add(effy1) == 0xFF {
                    if which != 7 {
                        shell = Some(which);
                    } else {
                        missile = Some(which);
                    }
                }
            }

            let row_ptr = fb_y * 256 * 4;
            for item in [shell, missile].into_iter().flatten() {
                let x = 255i32 - i32::from(base[item * 4 + 3]);
                match bullet_mode {
                    BulletMode::Galaxian => {
                        let color = if item == 7 {
                            [0xFF, 0xFF, 0x00, 0xFF] // yellow missile
                        } else {
                            [0xFF, 0xFF, 0xFF, 0xFF] // white shell
                        };
                        for k in 0..4 {
                            let dx = x - 4 + k;
                            if (0..256).contains(&dx) {
                                let off = row_ptr + (dx as usize) * 4;
                                rgba[off..off + 4].copy_from_slice(&color);
                            }
                        }
                    }
                    BulletMode::Scramble => {
                        let color = [0xFF, 0xFF, 0x00, 0xFF];
                        for dx in [x - 5, x - 6] {
                            if (0..256).contains(&dx) {
                                let off = row_ptr + (dx as usize) * 4;
                                rgba[off..off + 4].copy_from_slice(&color);
                            }
                        }
                    }
                    BulletMode::None => {}
                }
            }
        }
    }
}

/// Deterministic discrete sound synthesizer for the Galaxian audio board.
#[derive(Clone, Debug)]
struct GalaxianAudio {
    lfo_bits: u8,
    fs_bits: u8,
    vol_bits: u8,
    pitch: u8,
    hit_enable: bool,
    fire_enable: bool,
    lfo_phase: u32,
    fs_phase: [u32; 3],
    tone_phase: u32,
    fire_timer: u32,
    fire_phase: u32,
    hit_timer: u32,
    lfsr: u32,
    lp_noise: i32,
}

impl GalaxianAudio {
    fn new() -> Self {
        Self {
            lfo_bits: 0,
            fs_bits: 0,
            vol_bits: 0,
            pitch: 0xFF,
            hit_enable: false,
            fire_enable: false,
            lfo_phase: 0,
            fs_phase: [0; 3],
            tone_phase: 0,
            fire_timer: 0,
            fire_phase: 0,
            hit_timer: 0,
            lfsr: 0x1_FFFF,
            lp_noise: 0,
        }
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    fn write_lfo(&mut self, bit: usize, data: u8) {
        if (data & 1) != 0 {
            self.lfo_bits |= 1 << bit;
        } else {
            self.lfo_bits &= !(1 << bit);
        }
    }

    fn write_sound_reg(&mut self, reg: usize, data: u8) {
        let on = (data & 1) != 0;
        match reg {
            0..=2 => {
                if on {
                    self.fs_bits |= 1 << reg;
                } else {
                    self.fs_bits &= !(1 << reg);
                }
            }
            3 => {
                if on && !self.hit_enable {
                    self.hit_timer = DEFAULT_SAMPLE_RATE / 2;
                }
                self.hit_enable = on;
            }
            5 => {
                if on && !self.fire_enable {
                    self.fire_timer = DEFAULT_SAMPLE_RATE / 4;
                    self.fire_phase = 0;
                }
                self.fire_enable = on;
            }
            6 => {
                if on {
                    self.vol_bits |= 1;
                } else {
                    self.vol_bits &= !1;
                }
            }
            7 => {
                if on {
                    self.vol_bits |= 2;
                } else {
                    self.vol_bits &= !2;
                }
            }
            _ => {}
        }
    }

    fn write_pitch(&mut self, data: u8) {
        self.pitch = data;
    }

    fn render_mono(&mut self, dst: &mut [i16]) {
        let sr = DEFAULT_SAMPLE_RATE;
        const FS_BASE: [u32; 3] = [135, 180, 240];

        for slot in dst.iter_mut() {
            let fb = ((self.lfsr ^ (self.lfsr >> 3)) & 1) << 16;
            self.lfsr = (self.lfsr >> 1) | fb;
            if self.lfsr == 0 {
                self.lfsr = 1;
            }
            let noise = if (self.lfsr & 1) != 0 { 1 } else { -1 };
            self.lp_noise = (self.lp_noise * 7 + noise * 4096) >> 3;

            let mut acc = 0i32;

            // Background 3-tone pulsing hum modulated by 4-bit LFO
            let lfo_speed = 1 + u32::from(self.lfo_bits);
            self.lfo_phase = self.lfo_phase.wrapping_add(lfo_speed);
            let lfo_tri = ((self.lfo_phase / 120) & 0x3F) as i32;
            let lfo_mod = if lfo_tri < 32 { lfo_tri } else { 63 - lfo_tri };

            for (ch, &base_hz) in FS_BASE.iter().enumerate() {
                if (self.fs_bits & (1 << ch)) != 0 {
                    let freq = base_hz + (lfo_mod as u32) * 2;
                    self.fs_phase[ch] = (self.fs_phase[ch] + freq) % sr;
                    acc += if self.fs_phase[ch] < sr / 2 { 1100 } else { -1100 };
                }
            }

            // Variable-pitch diving / siren / jingle tone generator (`pitch != 0xFF`)
            if self.pitch != 0xFF && self.vol_bits != 0 {
                let divider = (256 - u32::from(self.pitch)).max(1);
                let freq = (48_000 / divider).clamp(60, 4_000);
                self.tone_phase = (self.tone_phase + freq) % sr;
                let amp = i32::from(self.vol_bits) * 1400;
                acc += if self.tone_phase < sr / 2 { amp } else { -amp };
            }

            // Player shot pulse
            if self.fire_timer > 0 {
                let env = ((self.fire_timer * 256) / (sr / 4)).min(256) as i32;
                let freq = 400 + (self.fire_timer * 1500) / (sr / 4);
                self.fire_phase = (self.fire_phase + freq) % sr;
                let sq = if self.fire_phase < sr / 2 { 2200 } else { -2200 };
                acc += ((sq + noise * 900) * env) >> 8;
                self.fire_timer -= 1;
            }

            // Alien explosion noise
            if self.hit_timer > 0 || self.hit_enable {
                let env = if self.hit_enable {
                    256
                } else {
                    ((self.hit_timer * 256) / (sr / 2)).min(256) as i32
                };
                acc += (self.lp_noise * env) >> 7;
                if self.hit_timer > 0 {
                    self.hit_timer -= 1;
                }
            }

            *slot = acc.clamp(-32_768, 32_767) as i16;
        }
    }
}

impl Stateful for GalaxianAudio {
    fn state(&mut self, io: &mut StateIo) {
        self.lfo_bits.state(io);
        self.fs_bits.state(io);
        self.vol_bits.state(io);
        self.pitch.state(io);
        self.hit_enable.state(io);
        self.fire_enable.state(io);
        self.lfo_phase.state(io);
        self.fs_phase.state(io);
        self.tone_phase.state(io);
        self.fire_timer.state(io);
        self.fire_phase.state(io);
        self.hit_timer.state(io);
        self.lfsr.state(io);
        self.lp_noise.state(io);
    }
}

struct GalaxianBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x0400],
    vram: &'a mut [u8; 0x0400],
    objram: &'a mut [u8; 0x0100],
    audio: &'a mut GalaxianAudio,
    irq_enable: &'a mut bool,
    stars_enable: &'a mut bool,
    star_origin: &'a mut u32,
    flip_x: &'a mut bool,
    flip_y: &'a mut bool,
    in0: u8,
    in1: u8,
    in2: u8,
}

impl Bus for GalaxianBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x3FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x4000..=0x47FF => self.ram[usize::from(address & 0x03FF)],
            0x5000..=0x57FF => self.vram[usize::from(address & 0x03FF)],
            0x5800..=0x5FFF => self.objram[usize::from(address & 0x00FF)],
            0x6000..=0x67FF => self.in0,
            0x6800..=0x6FFF => self.in1,
            0x7000..=0x77FF => self.in2,
            0x7800..=0x7FFF => 0xFF, // watchdog reset
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x4000..=0x47FF => self.ram[usize::from(address & 0x03FF)] = value,
            0x5000..=0x57FF => self.vram[usize::from(address & 0x03FF)] = value,
            0x5800..=0x5FFF => self.objram[usize::from(address & 0x00FF)] = value,
            0x6000..=0x67FF => {
                let reg = usize::from(address & 0x07);
                if (4..=7).contains(&reg) {
                    self.audio.write_lfo(reg - 4, value);
                }
            }
            0x6800..=0x6FFF => {
                self.audio.write_sound_reg(usize::from(address & 0x07), value);
            }
            0x7000..=0x77FF => match address & 0x07 {
                1 => *self.irq_enable = (value & 1) != 0,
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
            0x7800..=0x7FFF => self.audio.write_pitch(value),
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
        false
    }
}

/// Galaxian (`galaxian`) arcade board driver.
pub struct GalaxianDriver {
    desc: &'static RomSetDesc,
    rom: Vec<u8>,
    tiles: Vec<[u8; 64]>,
    sprites: Vec<[u8; 256]>,
    palette: [[u8; 4]; 32],
    star_table: GalaxianStarTable,
    cpu: Cpu,
    ram: [u8; 0x0400],
    vram: [u8; 0x0400],
    objram: [u8; 0x0100],
    audio: GalaxianAudio,
    irq_enable: bool,
    stars_enable: bool,
    star_origin: u32,
    flip_x: bool,
    flip_y: bool,
    fb: Framebuffer,
    mixer: AudioMixer,
    scratch_mono: Vec<i16>,
    config: DriverConfig,
}

impl GalaxianDriver {
    /// Constructs a new Galaxian driver from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions (`maincpu`, `gfx1`, `proms`) are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main = rom_set.require_region("maincpu")?;
        let gfx1 = rom_set.require_region("gfx1")?;
        let proms = rom_set.require_region("proms")?;

        let (tiles, sprites) = decode_galaxian_gfx(gfx1);
        let palette = decode_galaxian_palette(proms);

        Ok(Self {
            desc: rom_set.desc,
            rom: main.to_vec(),
            tiles,
            sprites,
            palette,
            star_table: GalaxianStarTable::build(),
            cpu: Cpu::new(),
            ram: [0; 0x0400],
            vram: [0; 0x0400],
            objram: [0; 0x0100],
            audio: GalaxianAudio::new(),
            irq_enable: false,
            stars_enable: false,
            star_origin: 0,
            flip_x: false,
            flip_y: false,
            fb: Framebuffer::new(256, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            scratch_mono: vec![0; GALAXIAN_SAMPLES_PER_FRAME],
            config: *config,
        })
    }

    fn build_inputs(&self, input: &FrameInput) -> (u8, u8, u8) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        // Galaxian inputs are ACTIVE HIGH
        let mut in0 = 0u8;
        if p1.has(ArcadePad::COIN) {
            in0 |= 0x01;
        }
        if p2.has(ArcadePad::COIN) {
            in0 |= 0x02;
        }
        if p1.has(ArcadePad::LEFT) {
            in0 |= 0x04;
        }
        if p1.has(ArcadePad::RIGHT) {
            in0 |= 0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            in0 |= 0x10;
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            in0 |= 0x40;
        }
        if p1.has(ArcadePad::SERVICE) {
            in0 |= 0x80;
        }

        let mut in1 = 0u8;
        if p1.has(ArcadePad::START) {
            in1 |= 0x01;
        }
        if p2.has(ArcadePad::START) {
            in1 |= 0x02;
        }
        if p2.has(ArcadePad::LEFT) {
            in1 |= 0x04;
        }
        if p2.has(ArcadePad::RIGHT) {
            in1 |= 0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            in1 |= 0x10;
        }
        if self.config.free_play {
            in1 |= 0xC0;
        }

        // IN2: bonus 7000 (0x00), 3 lives (0x04)
        let in2 = if self.config.dip_a != 0 { self.config.dip_a } else { 0x04 };
        (in0, in1, in2)
    }
}

/// Registry constructor for [`GalaxianDriver`].
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(GalaxianDriver::new(rom_set, config)?))
}

impl ArcadeDriver for GalaxianDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Namco Galaxian (Z80 @ 3.072 MHz, LFSR Starfield, 256x224 Rotate90)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (in0, in1, in2) = self.build_inputs(input);
        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let vblank_at = (GALAXIAN_VBLANK_CYCLES * speed) / 100;
        let frame_total = (GALAXIAN_CYCLES_PER_FRAME * speed) / 100;
        let start = self.cpu.cycles();

        let mut bus = GalaxianBus {
            rom: &self.rom,
            ram: &mut self.ram,
            vram: &mut self.vram,
            objram: &mut self.objram,
            audio: &mut self.audio,
            irq_enable: &mut self.irq_enable,
            stars_enable: &mut self.stars_enable,
            star_origin: &mut self.star_origin,
            flip_x: &mut self.flip_x,
            flip_y: &mut self.flip_y,
            in0,
            in1,
            in2,
        };

        self.cpu.run(&mut bus, start + vblank_at);
        if *bus.irq_enable {
            self.cpu.nmi();
        }
        self.cpu.run(&mut bus, start + frame_total);

        // Advance hardware starfield origin by 1 pixel per frame
        if self.flip_x {
            self.star_origin = (self.star_origin + 1) % STAR_RNG_PERIOD;
        } else {
            self.star_origin = (self.star_origin + STAR_RNG_PERIOD - 1) % STAR_RNG_PERIOD;
        }

        if render_video {
            render_galaxian_frame(
                &mut self.fb,
                &self.vram,
                &self.objram,
                &self.tiles,
                &self.sprites,
                &self.palette,
                Some((&self.star_table, self.stars_enable, self.star_origin, 0xFF)),
                [0, 0, 0, 0xFF],
                false,
                false,
                false,
                BulletMode::Galaxian,
                self.flip_x,
                self.flip_y,
            );
        }

        if render_audio {
            self.audio.render_mono(&mut self.scratch_mono);
            self.mixer.begin_frame(GALAXIAN_SAMPLES_PER_FRAME);
            self.mixer.mix_mono(&self.scratch_mono, 256);
            let _ = self.mixer.finish_frame(true);
        } else {
            self.audio.render_mono(&mut self.scratch_mono);
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.cpu = Cpu::new();
        self.ram.fill(0);
        self.vram.fill(0);
        self.objram.fill(0);
        self.audio.reset();
        self.irq_enable = false;
        self.stars_enable = false;
        self.star_origin = 0;
        self.flip_x = false;
        self.flip_y = false;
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
        180
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.ram.state(io);
        self.vram.state(io);
        self.objram.state(io);
        self.audio.state(io);
        self.irq_enable.state(io);
        self.stars_enable.state(io);
        self.star_origin.state(io);
        self.flip_x.state(io);
        self.flip_y.state(io);
        self.mixer.state(io);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram)
    }
}
