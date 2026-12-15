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
//! - Audio: Discrete analog sound board modeled from hardware schematics and MAME's
//!   BSD-3-Clause `galaxian_a.cpp` (4-bit R1 ladder DAC + constant-current 555 LFO
//!   sweeping three CV-modulated 555 background oscillators through a 477 Hz RC low-pass
//!   mixer, 1.536 MHz programmable pitch divider + 74LS393 QA/QC/QD resistor mixer with
//!   VOL1/VOL2 gates, 17-bit LFSR latched at 2V into a 168 Hz resonant MFB op-amp
//!   bandpass explosion filter, and noise-modulated 555 VCO fire pulse with C26/R43
//!   differentiation and C46 output AC coupling).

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

/// Serialize an `f64` deterministically through its IEEE-754 bit representation.
#[inline]
fn state_f64(value: &mut f64, io: &mut StateIo) {
    let mut bits = value.to_bits();
    bits.state(io);
    *value = f64::from_bits(bits);
}

/// Exact sub-sample astable NE555 timer with pin-5 Control Voltage (`v_cv`).
#[derive(Clone, Debug)]
struct Timer555AstableCv {
    r1: f64,
    r2: f64,
    c: f64,
    v_high: f64,
    v_cap: f64,
    flip_flop: bool,
}

impl Timer555AstableCv {
    const VCC: f64 = 5.0;

    fn new(r1: f64, r2: f64, c: f64, v_high: f64) -> Self {
        Self { r1, r2, c, v_high, v_cap: 0.0, flip_flop: false }
    }

    fn reset(&mut self) {
        self.v_cap = 0.0;
        self.flip_flop = false;
    }

    /// Steps the 555 over `dt` seconds and returns `(energy_avg_volts, final_logic_high)`.
    fn step(&mut self, enable: bool, v_cv: f64, dt: f64) -> (f64, bool) {
        if !enable {
            self.v_cap = 0.0;
            self.flip_flop = false;
            return (0.0, false);
        }

        let v_th = v_cv.clamp(0.05, Self::VCC - 0.05);
        let v_tr = 0.5 * v_th;
        let tau_c = (self.r1 + self.r2) * self.c;
        let tau_d = self.r2 * self.c;

        let mut t_rem = dt;
        let mut t_high = 0.0;
        let mut guard = 0u32;

        while t_rem > 1e-12 && guard < 32 {
            guard += 1;
            if self.flip_flop {
                if self.v_cap >= v_th {
                    self.flip_flop = false;
                    continue;
                }
                let ratio = (Self::VCC - v_th) / (Self::VCC - self.v_cap).max(1e-9);
                let t_hit = if ratio > 0.0 && ratio < 1.0 { -tau_c * ratio.ln() } else { 0.0 };
                if t_hit <= t_rem {
                    t_high += t_hit;
                    t_rem -= t_hit;
                    self.v_cap = v_th;
                    self.flip_flop = false;
                } else {
                    self.v_cap = Self::VCC - (Self::VCC - self.v_cap) * (-t_rem / tau_c).exp();
                    t_high += t_rem;
                    t_rem = 0.0;
                }
            } else {
                if self.v_cap <= v_tr {
                    self.flip_flop = true;
                    continue;
                }
                let ratio = v_tr / self.v_cap.max(1e-9);
                let t_hit = if ratio > 0.0 && ratio < 1.0 { -tau_d * ratio.ln() } else { 0.0 };
                if t_hit <= t_rem {
                    t_rem -= t_hit;
                    self.v_cap = v_tr;
                    self.flip_flop = true;
                } else {
                    self.v_cap *= (-t_rem / tau_d).exp();
                    t_rem = 0.0;
                }
            }
        }

        (self.v_high * (t_high / dt), self.flip_flop)
    }

    fn state(&mut self, io: &mut StateIo) {
        state_f64(&mut self.v_cap, io);
        self.flip_flop.state(io);
    }
}

/// Discrete analog sound synthesizer for the Galaxian audio board, ported from
/// audited MAME `mame0289` `galaxian_a.cpp` (BSD-3-Clause, Couriersud).
#[derive(Clone, Debug)]
struct GalaxianAudio {
    // Latched register inputs
    lfo_bits: u8,
    fs_bits: u8,
    vol_bits: u8,
    pitch: u8,
    hit_enable: bool,
    fire_enable: bool,

    // 17-bit LFSR noise (NODE_150) latched at 2V scanline rate (NODE_152)
    lfsr: u32,
    lfsr_out: bool,
    lfsr_phase: f64,
    v2_phase: f64,
    noise_latched: bool,

    // Background LFO 555 constant-current ramp (NODE_105) + 3x 555 VCOs + C20 LPF (NODE_120)
    lfo_cap: f64,
    fs_timers: [Timer555AstableCv; 3],
    bck_cap: f64,

    // Programmable 1.536 MHz pitch divider + 4-bit 74LS393 counter (NODE_132/133)
    pitch_pos: f64,

    // HIT explosion RC discharge (NODE_155) + resonant MFB op-amp bandpass (NODE_157)
    hit_cap: f64,
    bp_x1: f64,
    bp_x2: f64,
    bp_y1: f64,
    bp_y2: f64,

    // FIRE RC ramp (NODE_173) + 555 VCO (NODE_181) + RC discharge (NODE_182) + C26 HPF
    fire_rc_cap: f64,
    fire_timer: Timer555AstableCv,
    fire_cap: f64,
    c26_cap: f64,

    // Output AC coupling capacitor C46 (NODE_280)
    c46_cap: f64,
}

impl GalaxianAudio {
    const MASTER_CLOCK: f64 = 18_432_000.0;
    const SOUND_CLOCK: f64 = Self::MASTER_CLOCK / 6.0 / 2.0; // 1.536 MHz
    const RNG_RATE: f64 = (Self::MASTER_CLOCK / 3.0 * 2.0) / 100.0; // 122.88 kHz (MAME RNG_RATE/100)
    const V2_RATE: f64 = 60.0 * 264.0 / 2.0; // 7920 Hz 2V latch clock
    const TTL_OUT: f64 = 4.0;
    const DIODE_DROP: f64 = 0.5;

    // Background DAC ladder & LFO 555 CC resistors/caps
    const R15: f64 = 100_000.0;
    const R16: f64 = 220_000.0;
    const R17: f64 = 470_000.0;
    const R18: f64 = 1_000_000.0;
    const R19: f64 = 330_000.0;
    const R20: f64 = 15_000.0;
    const R21: f64 = 100_000.0;
    const C15: f64 = 1e-6;

    // Background 3x 555 VCOs + op-amp CV scaler + mixer C20
    const R22: f64 = 100_000.0;
    const R23: f64 = 470_000.0;
    const R24: f64 = 10_000.0;
    const R25: f64 = 100_000.0;
    const R26: f64 = 330_000.0;
    const R27: f64 = 10_000.0;
    const R28: f64 = 100_000.0;
    const R29: f64 = 220_000.0;
    const R30: f64 = 10_000.0;
    const R31: f64 = 47_000.0;
    const R32: f64 = 47_000.0;
    const R33: f64 = 10_000.0;
    const C17: f64 = 0.01e-6;
    const C18: f64 = 0.01e-6;
    const C19: f64 = 0.01e-6;
    const C20: f64 = 0.1e-6;

    // HIT explosion RC discharge + MFB op-amp bandpass filter
    const R35: f64 = 150_000.0;
    const R36: f64 = 22_000.0;
    const R37: f64 = 470_000.0;
    const R38: f64 = 33_000.0;
    const R39: f64 = 22_000.0;
    const C21: f64 = 2.2e-6;
    const C22: f64 = 0.01e-6;
    const C23: f64 = 0.01e-6;
    const HIT_VREF: f64 = 5.0 * Self::R39 / (Self::R38 + Self::R39); // 2.0 V

    // FIRE ramp + 555 VCO + RC discharge + C26/R43 HPF
    const R41: f64 = 100_000.0;
    const R43: f64 = 2_200.0;
    const R44: f64 = 10_000.0;
    const R45: f64 = 22_000.0;
    const R46: f64 = 10_000.0;
    const R47: f64 = 2_200.0;
    const R48: f64 = 2_200.0;
    const C25: f64 = 1e-6;
    const C26: f64 = 0.01e-6;
    const C27: f64 = 0.01e-6;
    const C28: f64 = 47e-6;

    // Pre-mixer and final resistor mixer
    const R34: f64 = 5_100.0;
    const R40: f64 = 2_200.0 * 0.6; // 1.32k volume-adjusted hit mix resistor
    const R49: f64 = 10_000.0; // VOL1 switched resistor on QC
    const R50: f64 = 22_000.0; // fixed resistor on QC
    const R51: f64 = 33_000.0; // fixed resistor on QA
    const R52: f64 = 15_000.0; // VOL2 switched resistor on QD
    const R91: f64 = 10_000.0; // shunt to GND
    const C46: f64 = 0.1e-6; // output AC coupling cap
    const AMP_INPUT_R: f64 = 100_000.0; // amplifier input impedance for C46 HPF

    /// Idle DC voltage on `NODE_280` when all channels are silent (from `HIT_VREF` via `R40`).
    fn idle_mix_dc() -> f64 {
        let g_sum = 1.0 / Self::R34 + 1.0 / Self::R40 + 1.0 / Self::R43 + 1.0 / Self::R91;
        (Self::HIT_VREF / Self::R40) / g_sum
    }

    fn new() -> Self {
        Self {
            lfo_bits: 0,
            fs_bits: 0,
            vol_bits: 0,
            pitch: 0xFF,
            hit_enable: false,
            fire_enable: false,
            lfsr: 0,
            lfsr_out: false,
            lfsr_phase: 0.0,
            v2_phase: 0.0,
            noise_latched: false,
            lfo_cap: 5.0 / 3.0,
            fs_timers: [
                Timer555AstableCv::new(Self::R22, Self::R23, Self::C17, 4.5),
                Timer555AstableCv::new(Self::R25, Self::R26, Self::C18, 4.5),
                Timer555AstableCv::new(Self::R28, Self::R29, Self::C19, 4.5),
            ],
            bck_cap: 0.0,
            pitch_pos: 0.0,
            hit_cap: 0.0,
            bp_x1: 0.0,
            bp_x2: 0.0,
            bp_y1: 0.0,
            bp_y2: 0.0,
            fire_rc_cap: Self::TTL_OUT,
            fire_timer: Timer555AstableCv::new(Self::R44, Self::R45, Self::C27, 1.0),
            fire_cap: 0.0,
            c26_cap: 0.0,
            c46_cap: Self::idle_mix_dc(),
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
                    self.fs_timers[reg].reset();
                }
            }
            3 => {
                if on && !self.hit_enable {
                    self.hit_cap = self.hit_cap.max(Self::TTL_OUT - Self::DIODE_DROP);
                }
                self.hit_enable = on;
            }
            5 => {
                if on && !self.fire_enable {
                    self.fire_cap = self.fire_cap.max(Self::TTL_OUT - Self::DIODE_DROP);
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

    /// Computes exact 4-bit R1 ladder DAC output voltage (`NODE_100`).
    #[inline]
    fn bck_dac_voltage(&self) -> f64 {
        const G_BIAS: f64 = 1.0 / GalaxianAudio::R20;
        const G_GND: f64 = 1.0 / GalaxianAudio::R19;
        const G0: f64 = 1.0 / GalaxianAudio::R18;
        const G1: f64 = 1.0 / GalaxianAudio::R17;
        const G2: f64 = 1.0 / GalaxianAudio::R16;
        const G3: f64 = 1.0 / GalaxianAudio::R15;
        const G_TOTAL: f64 = G_BIAS + G_GND + G0 + G1 + G2 + G3;
        const I_BIAS: f64 = 4.4 * G_BIAS;

        let mut i = I_BIAS;
        if (self.lfo_bits & 1) != 0 {
            i += Self::TTL_OUT * G0;
        }
        if (self.lfo_bits & 2) != 0 {
            i += Self::TTL_OUT * G1;
        }
        if (self.lfo_bits & 4) != 0 {
            i += Self::TTL_OUT * G2;
        }
        if (self.lfo_bits & 8) != 0 {
            i += Self::TTL_OUT * G3;
        }
        i / G_TOTAL
    }

    /// Advances the 17-bit LFSR (`NODE_150`) and 2V D-flip-flop (`NODE_152`) by `dt`.
    #[inline]
    fn step_noise(&mut self, dt: f64) {
        self.lfsr_phase += Self::RNG_RATE * dt;
        while self.lfsr_phase >= 1.0 {
            self.lfsr_phase -= 1.0;
            let in0 = (self.lfsr >> 4) & 1;
            let in1 = ((self.lfsr >> 16) & 1) ^ 1;
            let f0 = in0 ^ in1;
            self.lfsr = ((self.lfsr << 1) | f0) & 0x1_FFFF;
            self.lfsr_out = f0 != 0;
        }

        self.v2_phase += Self::V2_RATE * dt;
        while self.v2_phase >= 1.0 {
            self.v2_phase -= 1.0;
            self.noise_latched = self.lfsr_out;
        }
    }

    /// Exact box-filtered QA/QC/QD voltages from the 1.536 MHz divider + 74LS393 (`NODE_132/133`).
    #[inline]
    fn step_pitch(&mut self, dt: f64) -> (f64, f64, f64) {
        if self.pitch == 0xFF {
            let cnt = (self.pitch_pos as u8) & 0x0F;
            let qa = if (cnt & 1) != 0 { Self::TTL_OUT } else { 0.0 };
            let qc = if (cnt & 4) != 0 { Self::TTL_OUT } else { 0.0 };
            let qd = if (cnt & 8) != 0 { Self::TTL_OUT } else { 0.0 };
            return (qa, qc, qd);
        }

        let div = f64::from(256u16 - u16::from(self.pitch));
        let ticks = (Self::SOUND_CLOCK / div) * dt;
        let full_cycles = (ticks / 16.0).floor();
        let mut rem = ticks - full_cycles * 16.0;

        let mut hi_a = full_cycles * 8.0;
        let mut hi_c = full_cycles * 8.0;
        let mut hi_d = full_cycles * 8.0;

        while rem > 1e-12 {
            let state = (self.pitch_pos as u8) & 0x0F;
            let next_edge = self.pitch_pos.floor() + 1.0;
            let seg = rem.min(next_edge - self.pitch_pos);
            if (state & 1) != 0 {
                hi_a += seg;
            }
            if (state & 4) != 0 {
                hi_c += seg;
            }
            if (state & 8) != 0 {
                hi_d += seg;
            }
            self.pitch_pos += seg;
            if self.pitch_pos >= 16.0 {
                self.pitch_pos -= 16.0;
            }
            rem -= seg;
        }

        let inv = Self::TTL_OUT / ticks;
        (hi_a * inv, hi_c * inv, hi_d * inv)
    }

    fn render_mono(&mut self, dst: &mut [i16]) {
        let sr = f64::from(DEFAULT_SAMPLE_RATE);
        let dt = 1.0 / sr;
        let dt_sub = dt * 0.25;

        // Precompute constants for this frame
        let v_dac = self.bck_dac_voltage();
        let lfo_dv_dt = ((5.0 - 0.7) - v_dac).max(0.0) / (Self::R21 * Self::C15);

        let r_lfo_par = 1.0 / (1.0 / Self::R31 + 1.0 / Self::R32 + 1.0 / Self::R33);
        let lfo_gain = Self::R33 / r_lfo_par;
        let lfo_offset = -5.0 * Self::R33 / Self::R31;

        let r_bck = 1.0 / (1.0 / Self::R24 + 1.0 / Self::R27 + 1.0 / Self::R30);
        let alpha_bck = 1.0 - (-dt / (r_bck * Self::C20)).exp();

        let hit_decay = (-dt / ((Self::R35 + Self::R36) * Self::C21)).exp();

        // Bilinear transform coefficients for MFB op-amp bandpass (galaxian_bandpass_desc)
        let r_bp_par = (Self::R35 * Self::R36) / (Self::R35 + Self::R36);
        let bp_a = (Self::C22 + Self::C23) / (Self::R37 * Self::C22 * Self::C23);
        let bp_b = 1.0 / (r_bp_par * Self::R37 * Self::C22 * Self::C23);
        let bp_g = -1.0 / (Self::R35 * Self::C23);
        let k = 2.0 * sr;
        let d0 = k * k + bp_a * k + bp_b;
        let bp_b0 = (bp_g * k) / d0;
        let bp_a1 = (2.0 * (bp_b - k * k)) / d0;
        let bp_a2 = (k * k - bp_a * k + bp_b) / d0;

        // FIRE 4x oversampled 555/RC constants + 1x C26/R43 mixer coupling cap
        let alpha_fire_rc = 1.0 - (-dt_sub / (Self::R47 * Self::C28)).exp();
        let fire_decay = (-dt_sub / (Self::R41 * Self::C25)).exp();
        let alpha_c26 = 1.0 - (-dt / (Self::R43 * Self::C26)).exp();
        let r_fire_cv_par = 1.0 / (1.0 / Self::R46 + 1.0 / Self::R48);

        // Mixer conductances and C46 output HPF
        let g_r34 = 1.0 / Self::R34;
        let g_r40 = 1.0 / Self::R40;
        let g_r43 = 1.0 / Self::R43;
        let g_r49 = 1.0 / Self::R49;
        let g_r50 = 1.0 / Self::R50;
        let g_r51 = 1.0 / Self::R51;
        let g_r52 = 1.0 / Self::R52;
        let g_r91 = 1.0 / Self::R91;

        let vol1 = (self.vol_bits & 1) != 0;
        let vol2 = (self.vol_bits & 2) != 0;
        let g_pre_sum =
            g_r51 + g_r50 + g_r34 + if vol1 { g_r49 } else { 0.0 } + if vol2 { g_r52 } else { 0.0 };
        let g_mix_sum = g_r34 + g_r40 + g_r43 + g_r91;
        let alpha_c46 = 1.0 - (-dt / (Self::AMP_INPUT_R * Self::C46)).exp();

        let v_hit_charge = if self.hit_enable { Self::TTL_OUT - Self::DIODE_DROP } else { 0.0 };
        let v_fire_charge = if self.fire_enable { Self::TTL_OUT - Self::DIODE_DROP } else { 0.0 };
        let v_172 = if self.fire_enable { 0.0 } else { Self::TTL_OUT };

        for slot in dst.iter_mut() {
            // 1. LFSR noise latched at 2V (7920 Hz)
            self.step_noise(dt);

            // 2. Background LFO sawtooth (555 CC) + 3x 555 VCOs + C20 low-pass mixer
            self.lfo_cap += lfo_dv_dt * dt;
            while self.lfo_cap >= 10.0 / 3.0 {
                self.lfo_cap -= 5.0 / 3.0;
            }
            let v_cv = (self.lfo_cap * lfo_gain + lfo_offset).clamp(0.0, 5.0);

            let (v_fs1, _) = self.fs_timers[0].step((self.fs_bits & 1) != 0, v_cv, dt);
            let (v_fs2, _) = self.fs_timers[1].step((self.fs_bits & 2) != 0, v_cv, dt);
            let (v_fs3, _) = self.fs_timers[2].step((self.fs_bits & 4) != 0, v_cv, dt);
            let v_bck_in = (v_fs1 + v_fs2 + v_fs3) / 3.0;
            self.bck_cap += (v_bck_in - self.bck_cap) * alpha_bck;

            // 3. Programmable pitch divider + 4-bit 74LS393 counter (QA, QC, QD)
            let (qa, qc, qd) = self.step_pitch(dt);

            // 4. HIT explosion RC discharge (NODE_155) + resonant MFB bandpass (NODE_157)
            if v_hit_charge > self.hit_cap {
                self.hit_cap = v_hit_charge;
            }
            let v_hit_in = if self.noise_latched {
                let v = self.hit_cap;
                self.hit_cap *= hit_decay;
                v
            } else {
                0.0
            };
            let bp_y = bp_b0 * (v_hit_in - self.bp_x2) - bp_a1 * self.bp_y1 - bp_a2 * self.bp_y2;
            self.bp_x2 = self.bp_x1;
            self.bp_x1 = v_hit_in;
            self.bp_y2 = self.bp_y1;
            self.bp_y1 = bp_y;
            let v_hit_out = (bp_y + Self::HIT_VREF).clamp(0.0, 5.0);

            // 5. FIRE shot circuit (4x oversampled 555 VCO + RCDISC5 into C26/R43 mixer HPF)
            let noise_v = if self.noise_latched { Self::TTL_OUT } else { 0.0 };
            let mut v_182_sum = 0.0;
            for _ in 0..4 {
                self.fire_rc_cap += (v_172 - self.fire_rc_cap) * alpha_fire_rc;
                let v_178 = r_fire_cv_par * (noise_v / Self::R46 + self.fire_rc_cap / Self::R48);
                let (_, fire_555_hi) = self.fire_timer.step(true, v_178, dt_sub);
                if v_fire_charge > self.fire_cap {
                    self.fire_cap = v_fire_charge;
                }
                if fire_555_hi {
                    v_182_sum += self.fire_cap;
                    self.fire_cap *= fire_decay;
                }
            }
            let v_182 = v_182_sum * 0.25;
            self.c26_cap += (v_182 - self.c26_cap) * alpha_c26;
            let v_fire_ac = v_182 - self.c26_cap;

            // 6. Pre-mixer (NODE_279), final mixer (NODE_280), and C46 output AC coupling
            let mut i_pre = qa * g_r51 + qc * g_r50 + self.bck_cap * g_r34;
            if vol1 {
                i_pre += qc * g_r49;
            }
            if vol2 {
                i_pre += qd * g_r52;
            }
            let v_pre = i_pre / g_pre_sum;
            let v_mix = (v_pre * g_r34 + v_hit_out * g_r40 + v_fire_ac * g_r43) / g_mix_sum;

            self.c46_cap += (v_mix - self.c46_cap) * alpha_c46;
            let v_out = v_mix - self.c46_cap;

            *slot = (v_out * 32_767.0).round().clamp(-32_768.0, 32_767.0) as i16;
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
        self.lfsr.state(io);
        self.lfsr_out.state(io);
        state_f64(&mut self.lfsr_phase, io);
        state_f64(&mut self.v2_phase, io);
        self.noise_latched.state(io);
        state_f64(&mut self.lfo_cap, io);
        for timer in &mut self.fs_timers {
            timer.state(io);
        }
        state_f64(&mut self.bck_cap, io);
        state_f64(&mut self.pitch_pos, io);
        state_f64(&mut self.hit_cap, io);
        state_f64(&mut self.bp_x1, io);
        state_f64(&mut self.bp_x2, io);
        state_f64(&mut self.bp_y1, io);
        state_f64(&mut self.bp_y2, io);
        state_f64(&mut self.fire_rc_cap, io);
        self.fire_timer.state(io);
        state_f64(&mut self.fire_cap, io);
        state_f64(&mut self.c26_cap, io);
        state_f64(&mut self.c46_cap, io);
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
            let _ = self.mixer.finish_frame(false);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn galaxian_audio_attract_idle_is_silent() {
        let mut audio = GalaxianAudio::new();
        // Match Galaxian boot attract register init: LFO=0xF, FS=0, HIT=0, FIRE=0, VOL=0, PITCH=0xFF
        for bit in 0..4 {
            audio.write_lfo(bit, 1);
        }
        for reg in 0..8 {
            audio.write_sound_reg(reg, 0);
        }
        audio.write_pitch(0xFF);

        let mut buf = vec![0i16; DEFAULT_SAMPLE_RATE as usize];
        audio.render_mono(&mut buf);
        let peak = buf.iter().map(|&s| i32::from(s).abs()).max().unwrap_or(0);
        assert_eq!(peak, 0, "attract idle must be completely silent with zero buzz");
    }

    #[test]
    fn galaxian_audio_lfo_rate_and_polarity() {
        // Measure sawtooth wrap counts over 5 seconds at LFO=15 (slowest ~0.80 Hz) vs LFO=0 (fastest ~5.66 Hz)
        let measure_wraps = |lfo_val: u8| -> usize {
            let mut audio = GalaxianAudio::new();
            for bit in 0..4 {
                audio.write_lfo(bit, (lfo_val >> bit) & 1);
            }
            let mut wraps = 0usize;
            let mut prev = audio.lfo_cap;
            let mut buf = [0i16; 64];
            for _ in 0..(DEFAULT_SAMPLE_RATE as usize * 5 / buf.len()) {
                audio.render_mono(&mut buf);
                if audio.lfo_cap < prev {
                    wraps += 1;
                }
                prev = audio.lfo_cap;
            }
            wraps
        };

        let wraps_slow = measure_wraps(0x0F);
        let wraps_fast = measure_wraps(0x00);
        // 5s * 0.80 Hz = 4 wraps; 5s * 5.66 Hz = 28 wraps
        assert!((3..=5).contains(&wraps_slow), "LFO=15 should be ~0.80 Hz, got {wraps_slow}/5s");
        assert!((26..=30).contains(&wraps_fast), "LFO=0 should be ~5.66 Hz, got {wraps_fast}/5s");
        assert!(wraps_fast > wraps_slow * 5, "lower LFO bits must run faster than higher bits");
    }

    #[test]
    fn galaxian_audio_pitch_coin_and_fanfare_levels() {
        let mut audio = GalaxianAudio::new();
        // Coin sound: PITCH active with VOL1=0, VOL2=0 must still output QA (33k) + QC (22k)
        audio.write_pitch(0x40);
        let mut buf = vec![0i16; 4096];
        audio.render_mono(&mut buf);
        let peak_vol0 = buf[1024..].iter().map(|&s| i32::from(s).abs()).max().unwrap_or(0);
        assert!(
            (1_800..=3_200).contains(&peak_vol0),
            "PITCH with VOL=0 should output ~2374 peak (coin SFX), got {peak_vol0}"
        );

        // Start fanfare: VOL2=1 brings in QD (15k) for ~3585 peak
        audio.write_sound_reg(7, 1);
        audio.render_mono(&mut buf);
        let peak_vol2 = buf[1024..].iter().map(|&s| i32::from(s).abs()).max().unwrap_or(0);
        assert!(
            (3_000..=4_500).contains(&peak_vol2),
            "PITCH with VOL2=1 should output ~3585 peak (fanfare), got {peak_vol2}"
        );
        assert!(peak_vol2 > peak_vol0);

        // Returning PITCH=0xFF must settle back to silence
        audio.write_pitch(0xFF);
        let mut settle = vec![0i16; DEFAULT_SAMPLE_RATE as usize];
        audio.render_mono(&mut settle);
        let tail_peak =
            settle[settle.len() - 1024..].iter().map(|&s| i32::from(s).abs()).max().unwrap_or(0);
        assert_eq!(tail_peak, 0, "PITCH=0xFF must settle cleanly to silence");
    }

    #[test]
    fn galaxian_audio_fire_and_hit_envelopes() {
        // Test FIRE pulse and decay
        let mut audio = GalaxianAudio::new();
        audio.write_sound_reg(5, 1);
        let mut shot = vec![0i16; 5000];
        audio.render_mono(&mut shot);
        let fire_peak = shot.iter().map(|&s| i32::from(s).abs()).max().unwrap_or(0);
        assert!(fire_peak > 5_000, "FIRE shot should have crisp transient peak, got {fire_peak}");

        audio.write_sound_reg(5, 0);
        let mut decay = vec![0i16; DEFAULT_SAMPLE_RATE as usize * 2];
        audio.render_mono(&mut decay);
        let fire_tail =
            decay[decay.len() - 2048..].iter().map(|&s| i32::from(s).abs()).max().unwrap_or(0);
        assert!(fire_tail <= 2, "FIRE should decay cleanly to silence, got {fire_tail}");

        // Test HIT explosion peak and decay
        audio.write_sound_reg(3, 1);
        let mut boom = vec![0i16; 10_000];
        audio.render_mono(&mut boom);
        let hit_peak = boom.iter().map(|&s| i32::from(s).abs()).max().unwrap_or(0);
        assert!(
            hit_peak > 12_000,
            "HIT explosion should have strong resonant peak, got {hit_peak}"
        );

        audio.write_sound_reg(3, 0);
        let mut hit_decay = vec![0i16; DEFAULT_SAMPLE_RATE as usize * 5];
        audio.render_mono(&mut hit_decay);
        let hit_tail = hit_decay[hit_decay.len() - 2048..]
            .iter()
            .map(|&s| i32::from(s).abs())
            .max()
            .unwrap_or(0);
        // Effective discharge tau is 2 * (R35 + R36) * C21 ~= 0.757 s (~-57 dB after 5 s)
        assert!(hit_tail <= 60, "HIT explosion should decay cleanly, got {hit_tail}");
    }

    #[test]
    fn galaxian_audio_state_roundtrip_is_deterministic() {
        let mut a = GalaxianAudio::new();
        for bit in 0..4 {
            a.write_lfo(bit, 1);
        }
        a.write_sound_reg(0, 1);
        a.write_sound_reg(1, 1);
        a.write_sound_reg(2, 1);
        a.write_sound_reg(3, 1);
        a.write_sound_reg(5, 1);
        a.write_sound_reg(6, 1);
        a.write_sound_reg(7, 1);
        a.write_pitch(0x68);

        let mut warmup = [0i16; 728];
        a.render_mono(&mut warmup);

        let mut writer = StateIo::save();
        a.state(&mut writer);
        let blob = writer.into_bytes();

        let mut b = GalaxianAudio::new();
        let mut reader = StateIo::load(blob);
        b.state(&mut reader);
        assert!(reader.failed().is_none());

        let mut out_a = [0i16; 728 * 4];
        let mut out_b = [0i16; 728 * 4];
        a.render_mono(&mut out_a);
        b.render_mono(&mut out_b);
        assert_eq!(out_a, out_b, "savestate reload must produce bit-identical audio");
    }
}
