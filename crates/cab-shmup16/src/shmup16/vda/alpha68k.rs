//! Alpha Denshi 68000 arcade board drivers (`alpha68k`, `alpha68k_i`,
//! `alpha68k_n`, `meijinsn`).
//!
//! Hardware documentation, memory maps, graphics layouts, palette resistor
//! networks, MCU communication protocols, and ROM manifests derive from
//! audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/alpha/alpha68k.cpp`
//! - `src/mame/alpha/alpha68k.h`
//! - `src/mame/alpha/alpha68k_v.cpp`
//! - `src/mame/alpha/alpha68k_i.cpp`
//! - `src/mame/alpha/alpha68k_n.cpp`
//! - `src/mame/alpha/meijinsn.cpp`
//! - `src/mame/shared/alpha68k_palette.cpp`
//! - `src/mame/shared/alpha68k_spr.cpp`
//!
//! Supported board families (11 parents, 27 ROM sets):
//! - `alpha68k` (Alpha 68K-96 II / III / V): Time Soldiers, Battle Field,
//!   Sky Soldiers, Gold Medalist, Sky Adventure, Gang Wars, Super Champion
//!   Baseball.
//! - `alpha68k_i` (Alpha 68K-96 I): Paddle Mania, The Next Space.
//! - `alpha68k_n` (Alpha 68K-96 N): Kyros, Super Stingray (with dumped I8748
//!   ALPHA-8511 MCU executed via `forge-mcs48`).
//! - `meijinsn`: Meijinsen (direct 232x224 bitmap framebuffer + Z80 AY8910/DAC).

#[path = "alpha68k_roms.rs"]
mod alpha68k_roms;

use std::sync::Arc;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DAC, DOUBLE, YM2203_FM, YM2203_SSG, YM2413, half, route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_mcs48::{Bus as Mcs48Bus, Cpu as Mcs48Cpu, Model as Mcs48Model};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_ym2203::Ym2203;
use forge_ym2413::Opll;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::capcom::precps_8bit::common::YM2413_PATCHES;
use crate::registry::DriverFactory;
use crate::{
    ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, PointerInput, VideoFrame,
};

/// Board driver identifier for Alpha 68K-96 II / III / V boards.
pub const DRIVER_ID_ALPHA68K: &str = "alpha68k";
/// Board driver identifier for Alpha 68K-96 I boards.
pub const DRIVER_ID_ALPHA68K_I: &str = "alpha68k_i";
/// Board driver identifier for Alpha 68K-96 N boards.
pub const DRIVER_ID_ALPHA68K_N: &str = "alpha68k_n";
/// Board driver identifier for Meijinsen boards.
pub const DRIVER_ID_MEIJINSN: &str = "meijinsn";

/// Registered Alpha Denshi 68000 driver factories.
static ALPHA68K_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: DRIVER_ID_ALPHA68K,
        family_name: "Alpha Denshi 68K-96 II / III / V",
        create: create_alpha68k_driver,
    },
    DriverFactory {
        driver_id: DRIVER_ID_ALPHA68K_I,
        family_name: "Alpha Denshi 68K-96 I",
        create: create_alpha68k_i_driver,
    },
    DriverFactory {
        driver_id: DRIVER_ID_ALPHA68K_N,
        family_name: "Alpha Denshi 68K-96 N",
        create: create_alpha68k_n_driver,
    },
    DriverFactory {
        driver_id: DRIVER_ID_MEIJINSN,
        family_name: "Alpha Denshi / SNK Meijinsen",
        create: create_meijinsn_driver,
    },
];

/// Returns all registered Alpha Denshi 68000 driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    ALPHA68K_DRIVERS
}

/// Returns all static ROM set descriptors for Alpha Denshi 68000 boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    alpha68k_roms::ROM_SETS.to_vec()
}

// ============================================================================
// Common Constants, Video/Palette Decoders, Audio Helpers, and Input Adapters
// ============================================================================

/// Visible width for Alpha 68K I / II / III / V / N boards.
const ALPHA_SCREEN_W: usize = 256;
/// Visible height for Alpha 68K I / II / III / V / N boards (`Y = 16..240`).
const ALPHA_SCREEN_H: usize = 224;
/// Top visible scanline offset on Alpha 68K CRTC (`16..240`).
const ALPHA_VIS_Y_OFFSET: i32 = 16;
/// Total CRTC scanlines per frame (`264`).
const ALPHA_VTOTAL: usize = 264;
/// Total CRTC pixel clocks per frame (`384 * 264 = 101_376` at 6 MHz).
const ALPHA_FRAME_PIXELS: u64 = 384 * 264;

/// Visible width for Meijinsen (`X = 12..=243`).
const MEIJINSN_SCREEN_W: usize = 232;
/// Visible height for Meijinsen (`Y = 16..=239`).
const MEIJINSN_SCREEN_H: usize = 224;

/// Analog stick digital threshold for 8-way joystick fallback.
const STICK_DIGITAL_DEADZONE: i16 = 10_000;
/// Right Stick radial deadzone for 12-way rotary aim.
const ROTARY_STICK_DEADZONE: i32 = 8_192;
/// Frames between repeated steps while holding L1 or R1 on a rotary stick.
const ROTARY_HOLD_REPEAT_FRAMES: u8 = 6;

/// Pre-decoded planar/chunky tile atlas (1 byte per pixel, row-major).
#[derive(Clone, Debug)]
struct DecodedGfx {
    width: usize,
    height: usize,
    count: usize,
    pixels: Vec<u8>,
}

impl DecodedGfx {
    /// Decodes a MAME-style `gfx_layout` into flat 1-byte-per-pixel tiles.
    #[allow(clippy::too_many_arguments)]
    fn decode(
        rom: &[u8],
        base_byte_offset: usize,
        width: usize,
        height: usize,
        tile_count: usize,
        plane_offsets: &[usize],
        x_offsets: &[usize],
        y_offsets: &[usize],
        char_inc_bits: usize,
    ) -> Self {
        let tile_pixels = width * height;
        let mut pixels = vec![0u8; tile_count * tile_pixels];
        let base_bits = base_byte_offset * 8;
        let rom_len = rom.len();

        for t in 0..tile_count {
            let tile_bit_base = base_bits + t * char_inc_bits;
            let dst_base = t * tile_pixels;
            for (y, &y_bit) in y_offsets.iter().enumerate().take(height) {
                let row_bit = tile_bit_base + y_bit;
                let row_dst = dst_base + y * width;
                for (x, &x_bit) in x_offsets.iter().enumerate().take(width) {
                    let pix_bit = row_bit + x_bit;
                    let mut color = 0u8;
                    for &p_bit in plane_offsets {
                        let bit_pos = pix_bit + p_bit;
                        let byte_idx = bit_pos >> 3;
                        let bit = if byte_idx < rom_len {
                            (rom[byte_idx] >> (7 - (bit_pos & 7))) & 1
                        } else {
                            0
                        };
                        color = (color << 1) | bit;
                    }
                    pixels[row_dst + x] = color;
                }
            }
        }

        Self { width, height, count: tile_count, pixels }
    }

    /// Returns the pixel slice for tile `code` (masked to available tiles).
    #[inline]
    fn tile(&self, code: usize) -> &[u8] {
        if self.count == 0 {
            return &[];
        }
        let idx = code % self.count;
        let stride = self.width * self.height;
        &self.pixels[idx * stride..(idx + 1) * stride]
    }
}

/// Blits a decoded tile onto a `width x height` RGBA8888 framebuffer.
#[allow(clippy::too_many_arguments)]
#[inline]
fn blit_tile(
    fb: &mut [u8],
    fb_w: usize,
    fb_h: usize,
    tile: &[u8],
    tw: usize,
    th: usize,
    dx: i32,
    dy: i32,
    palette: &[[u8; 4]],
    pal_base: usize,
    trans_pen: Option<u8>,
    flip_x: bool,
    flip_y: bool,
) {
    if tile.len() < tw * th {
        return;
    }
    let fb_w_i = fb_w as i32;
    let fb_h_i = fb_h as i32;
    if dx >= fb_w_i || dy >= fb_h_i || dx + (tw as i32) <= 0 || dy + (th as i32) <= 0 {
        return;
    }

    let y_start = (-dy).max(0) as usize;
    let y_end = (fb_h_i - dy).min(th as i32) as usize;
    let x_start = (-dx).max(0) as usize;
    let x_end = (fb_w_i - dx).min(tw as i32) as usize;

    let pal_len = palette.len();
    for ty in y_start..y_end {
        let sy = if flip_y { th - 1 - ty } else { ty };
        let src_row = sy * tw;
        let dst_y = (dy + ty as i32) as usize;
        let dst_row = dst_y * fb_w;
        for tx in x_start..x_end {
            let sx = if flip_x { tw - 1 - tx } else { tx };
            let pen = tile[src_row + sx];
            if trans_pen == Some(pen) {
                continue;
            }
            let pal_idx = pal_base + usize::from(pen);
            let rgba = if pal_idx < pal_len { palette[pal_idx] } else { [0, 0, 0, 0xFF] };
            let dst_off = (dst_row + (dx + tx as i32) as usize) * 4;
            fb[dst_off..dst_off + 4].copy_from_slice(&rgba);
        }
    }
}

/// Fills an RGBA8888 framebuffer with a single solid color.
#[inline]
fn fill_fb(fb: &mut [u8], rgba: [u8; 4]) {
    fb.as_chunks_mut::<4>().0.fill(rgba);
}

/// Computes resistor-weighted 5-bit Neo Geo / Alpha68k RGB lookup tables.
///
/// Matches `alpha68k_palette_device::create_rgb_lookups` (`3900, 2200, 1000,
/// 470, 220` ohm ladder with `8200` ohm dark pulldown).
fn build_alpha68k_rgb_tables() -> [[u8; 2]; 32] {
    const RES: [f64; 5] = [3900.0, 2200.0, 1000.0, 470.0, 220.0];
    let mut g_sum = 0.0;
    let mut g = [0.0f64; 5];
    for (i, &r) in RES.iter().enumerate() {
        g[i] = 1.0 / r;
        g_sum += g[i];
    }
    let g_dark_sum = g_sum + (1.0 / 8200.0);

    let mut w_norm = [0.0f64; 5];
    let mut w_dark = [0.0f64; 5];
    for i in 0..5 {
        w_norm[i] = 255.0 * (g[i] / g_sum);
        w_dark[i] = 255.0 * (g[i] / g_dark_sum);
    }

    let mut lut = [[0u8; 2]; 32];
    for (i, slot) in lut.iter_mut().enumerate() {
        let mut vn = 0.0;
        let mut vd = 0.0;
        for b in 0..5 {
            if ((i >> b) & 1) != 0 {
                vn += w_norm[b];
                vd += w_dark[b];
            }
        }
        slot[0] = vn.round().clamp(0.0, 255.0) as u8;
        slot[1] = vd.round().clamp(0.0, 255.0) as u8;
    }
    lut
}

/// Alpha Denshi 68K II / III / V 16-bit palette device (`alpha68k_palette`).
#[derive(Clone, Debug)]
struct Alpha68kPalette {
    ram: Vec<u16>,
    rgba: Vec<[u8; 4]>,
    lut: [[u8; 2]; 32],
}

impl Alpha68kPalette {
    fn new(entries: usize) -> Self {
        let lut = build_alpha68k_rgb_tables();
        Self { ram: vec![0; entries], rgba: vec![[0, 0, 0, 0xFF]; entries], lut }
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        self.rgba.fill([0, 0, 0, 0xFF]);
    }

    #[inline]
    fn read(&self, offset: usize) -> u16 {
        self.ram.get(offset).copied().unwrap_or(0)
    }

    #[inline]
    fn decode_entry(&self, pal_data: u16, shift: u8) -> [u8; 4] {
        let dark = usize::from((pal_data >> 15) & 1);
        let r = ((((pal_data >> 14) & 1) | ((pal_data >> 7) & 0x1E)) >> shift) as usize;
        let g = ((((pal_data >> 13) & 1) | ((pal_data >> 3) & 0x1E)) >> shift) as usize;
        let b = ((((pal_data >> 12) & 1) | ((pal_data << 1) & 0x1E)) >> shift) as usize;
        [self.lut[r & 31][dark], self.lut[g & 31][dark], self.lut[b & 31][dark], 0xFF]
    }

    fn rebuild_all(&mut self) {
        let shift = if (self.ram.first().copied().unwrap_or(0) & 0x7FFF) == 0 { 0 } else { 2 };
        for i in 0..self.ram.len() {
            self.rgba[i] = self.decode_entry(self.ram[i], shift);
        }
    }

    fn write_word(&mut self, offset: usize, data: u16) {
        if offset >= self.ram.len() {
            return;
        }
        self.ram[offset] = data;
        if offset == 0 {
            self.rebuild_all();
        } else {
            let shift = if (self.ram[0] & 0x7FFF) == 0 { 0 } else { 2 };
            self.rgba[offset] = self.decode_entry(data, shift);
        }
    }

    fn write_byte(&mut self, byte_offset: usize, val: u8) {
        let word_idx = byte_offset >> 1;
        if word_idx >= self.ram.len() {
            return;
        }
        let cur = self.ram[word_idx];
        let next = if (byte_offset & 1) == 0 {
            (cur & 0x00FF) | (u16::from(val) << 8)
        } else {
            (cur & 0xFF00) | u16::from(val)
        };
        self.write_word(word_idx, next);
    }

    #[inline]
    fn backdrop_rgba(&self) -> [u8; 4] {
        self.rgba.last().copied().unwrap_or([0, 0, 0, 0xFF])
    }
}

impl Stateful for Alpha68kPalette {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"APAL", 1, |io, _| {
            self.ram.state(io);
            if io.loading() {
                self.rebuild_all();
            }
        });
    }
}

/// Builds indirect 256-color RGB PROM table and CLUT-mapped RGBA palette for
/// `alpha68k_i` and `alpha68k_n`.
fn build_prom_clut_palette(proms: &[u8], clut_proms: &[u8]) -> (Vec<[u8; 4]>, Vec<[u8; 4]>) {
    let mut indirect = vec![[0, 0, 0, 0xFF]; 256];
    for (i, slot) in indirect.iter_mut().enumerate() {
        let r4 = proms.get(i).copied().unwrap_or(0) & 0x0F;
        let g4 = proms.get(i + 0x100).copied().unwrap_or(0) & 0x0F;
        let b4 = proms.get(i + 0x200).copied().unwrap_or(0) & 0x0F;
        *slot = [(r4 << 4) | r4, (g4 << 4) | g4, (b4 << 4) | b4, 0xFF];
    }

    let clut_half = clut_proms.len() / 2;
    let mut pens = vec![[0, 0, 0, 0xFF]; clut_half];
    for (i, slot) in pens.iter_mut().enumerate() {
        let lo = clut_proms.get(i).copied().unwrap_or(0) & 0x0F;
        let hi = clut_proms.get(i + clut_half).copied().unwrap_or(0) & 0x0F;
        let idx = usize::from((hi << 4) | lo);
        *slot = indirect[idx];
    }
    (indirect, pens)
}

/// Builds the 32-entry resistor-weighted RGB PROM palette for Meijinsen.
fn build_meijinsn_palette(prom: &[u8]) -> Vec<[u8; 4]> {
    const RG_RES: [f64; 3] = [1000.0, 470.0, 220.0];
    const B_RES: [f64; 2] = [470.0, 220.0];
    const PULLUP: f64 = 2000.0;

    let rg_g: [f64; 3] = [1.0 / RG_RES[0], 1.0 / RG_RES[1], 1.0 / RG_RES[2]];
    let rg_total = rg_g[0] + rg_g[1] + rg_g[2] + (1.0 / PULLUP);
    let rg_max = (rg_g[0] + rg_g[1] + rg_g[2]) / rg_total;

    let b_g: [f64; 2] = [1.0 / B_RES[0], 1.0 / B_RES[1]];
    let b_total = b_g[0] + b_g[1] + (1.0 / PULLUP);
    let b_max = (b_g[0] + b_g[1]) / b_total;

    let scale = 255.0 / rg_max.max(b_max);
    let wr: [f64; 3] =
        [rg_g[0] / rg_total * scale, rg_g[1] / rg_total * scale, rg_g[2] / rg_total * scale];
    let wb: [f64; 2] = [b_g[0] / b_total * scale, b_g[1] / b_total * scale];

    let mut out = vec![[0, 0, 0, 0xFF]; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        let v = prom.get(i).copied().unwrap_or(0);
        let r = (f64::from(v & 1) * wr[0]
            + f64::from((v >> 1) & 1) * wr[1]
            + f64::from((v >> 2) & 1) * wr[2])
            .round()
            .clamp(0.0, 255.0) as u8;
        let g = (f64::from((v >> 3) & 1) * wr[0]
            + f64::from((v >> 4) & 1) * wr[1]
            + f64::from((v >> 5) & 1) * wr[2])
            .round()
            .clamp(0.0, 255.0) as u8;
        let b = (f64::from((v >> 6) & 1) * wb[0] + f64::from((v >> 7) & 1) * wb[1])
            .round()
            .clamp(0.0, 255.0) as u8;
        *slot = [r, g, b, 0xFF];
    }
    out
}

/// Simple deterministic integer DC blocker for DAC and unipolar PSG streams.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct DcBlocker {
    dc: i32,
}

impl DcBlocker {
    fn reset(&mut self) {
        self.dc = 0;
    }

    #[inline]
    fn process(&mut self, sample: i32) -> i16 {
        self.dc += (sample - self.dc) >> 7;
        (sample - self.dc).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
    }
}

impl Stateful for DcBlocker {
    fn state(&mut self, io: &mut StateIo) {
        self.dc.state(io);
    }
}

/// 12-way LS-30 rotary stick state with modern gamepad adaptation.
///
/// Hardware encoding matches `alpha68k.cpp` (`PORT_POSITIONS(12)` with
/// `PORT_REVERSE`):
/// - `0` = Up (12 o'clock)
/// - `11` -> `10` -> `9` (Right / 3 o'clock) -> `6` (Down) -> `3` (Left) when
///   rotating clockwise (`R1` / `ArcadePad::BTN6`).
/// - `0` -> `1` -> `2` -> `3` (Left) when rotating counter-clockwise
///   (`L1` / `ArcadePad::BTN5`).
/// - Right Stick (`axes[p][2..4]`, `+X` = right, `+Y` = up) sets direct 12-way
///   heading whenever deflected outside [`ROTARY_STICK_DEADZONE`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct RotaryStick {
    /// Current hardware 12-way position (`0..12`).
    pos: u8,
    /// Auto-repeat countdown while L1 (`BTN5`) is held (`0` = not held).
    ccw_hold: u8,
    /// Auto-repeat countdown while R1 (`BTN6`) is held (`0` = not held).
    cw_hold: u8,
}

impl RotaryStick {
    fn reset(&mut self) {
        self.pos = 0;
        self.ccw_hold = 0;
        self.cw_hold = 0;
    }

    /// Updates rotary position from `pad` (`BTN5` = L1 CCW, `BTN6` = R1 CW) and
    /// Right Stick `axes` (`[right_x, right_y]`, right and up positive).
    fn update(&mut self, pad: ArcadePad, right_x: i16, right_y: i16) {
        // Right Stick direct 12-way heading takes immediate priority when deflected.
        let rx = i32::from(right_x);
        let ry = i32::from(right_y);
        if rx * rx + ry * ry >= ROTARY_STICK_DEADZONE * ROTARY_STICK_DEADZONE {
            // Clockwise angle from North (+Y): 0 = Up, pi/2 = Right, pi = Down, 3pi/2 = Left.
            let mut angle_cw = f64::from(rx).atan2(f64::from(ry));
            if angle_cw < 0.0 {
                angle_cw += std::f64::consts::TAU;
            }
            let cw_sector =
                ((angle_cw * (12.0 / std::f64::consts::TAU)).round() as i32).rem_euclid(12);
            // Hardware uses PORT_REVERSE: CW rotation decreases position index.
            self.pos = ((12 - cw_sector) % 12) as u8;
            self.ccw_hold = 0;
            self.cw_hold = 0;
            return;
        }

        // L1 (BTN5) = rotate counter-clockwise (+1 in hardware index).
        if pad.has(ArcadePad::BTN5) {
            if self.ccw_hold == 0 {
                self.pos = (self.pos + 1) % 12;
                self.ccw_hold = ROTARY_HOLD_REPEAT_FRAMES;
            } else {
                self.ccw_hold -= 1;
            }
        } else {
            self.ccw_hold = 0;
        }

        // R1 (BTN6) = rotate clockwise (-1 in hardware index).
        if pad.has(ArcadePad::BTN6) {
            if self.cw_hold == 0 {
                self.pos = (self.pos + 11) % 12;
                self.cw_hold = ROTARY_HOLD_REPEAT_FRAMES;
            } else {
                self.cw_hold -= 1;
            }
        } else {
            self.cw_hold = 0;
        }
    }

    /// Returns the 12-bit active-low switch mask (`!(1 << pos)`).
    #[inline]
    fn active_low_mask(self) -> u16 {
        !(1u16 << (self.pos % 12))
    }
}

impl Stateful for RotaryStick {
    fn state(&mut self, io: &mut StateIo) {
        self.pos.state(io);
        self.ccw_hold.state(io);
        self.cw_hold.state(io);
    }
}

/// Combines digital D-pad bits with Left Stick (`axes[0..2]`, `+X` right, `+Y` up).
#[inline]
fn pad_with_left_stick(pad: ArcadePad, axes: [i16; 4]) -> ArcadePad {
    let mut bits = pad.0;
    if axes[0] <= -STICK_DIGITAL_DEADZONE {
        bits |= ArcadePad::LEFT;
    } else if axes[0] >= STICK_DIGITAL_DEADZONE {
        bits |= ArcadePad::RIGHT;
    }
    if axes[1] >= STICK_DIGITAL_DEADZONE {
        bits |= ArcadePad::UP;
    } else if axes[1] <= -STICK_DIGITAL_DEADZONE {
        bits |= ArcadePad::DOWN;
    }
    ArcadePad(bits)
}

/// Adapts modern gamepad (D-pad, Left Stick, Right Stick, L1/R1) and
/// Mouse/Pointer inputs to Paddle Mania player 1 controls.
#[inline]
fn paddlema_p1_pad(pad: ArcadePad, axes: [i16; 4], pointer: PointerInput) -> ArcadePad {
    let mut bits = pad_with_left_stick(pad, axes).0;
    // Right Stick fallback (also drives movement).
    if axes[2] <= -STICK_DIGITAL_DEADZONE {
        bits |= ArcadePad::LEFT;
    } else if axes[2] >= STICK_DIGITAL_DEADZONE {
        bits |= ArcadePad::RIGHT;
    }
    if axes[3] >= STICK_DIGITAL_DEADZONE {
        bits |= ArcadePad::UP;
    } else if axes[3] <= -STICK_DIGITAL_DEADZONE {
        bits |= ArcadePad::DOWN;
    }
    // L1/R1 shoulder fallback for horizontal paddle movement.
    if pad.has(ArcadePad::BTN5) {
        bits |= ArcadePad::LEFT;
    }
    if pad.has(ArcadePad::BTN6) {
        bits |= ArcadePad::RIGHT;
    }
    // Mouse/Pointer delta fallback + left/right click -> BTN1/BTN2.
    const PTR_DEADZONE: f32 = 0.002;
    if pointer.dx <= -PTR_DEADZONE {
        bits |= ArcadePad::LEFT;
    } else if pointer.dx >= PTR_DEADZONE {
        bits |= ArcadePad::RIGHT;
    }
    if pointer.dy <= -PTR_DEADZONE {
        bits |= ArcadePad::UP;
    } else if pointer.dy >= PTR_DEADZONE {
        bits |= ArcadePad::DOWN;
    }
    if pointer.left {
        bits |= ArcadePad::BTN1;
    }
    if pointer.right {
        bits |= ArcadePad::BTN2;
    }
    ArcadePad(bits)
}

/// Encodes a standard active-low Alpha68k player input byte (`UDLR B1 B2 B3 START`).
#[inline]
fn encode_alpha_player_active_low(pad: ArcadePad, has_btn3: bool) -> u8 {
    let mut v = 0xFFu8;
    if pad.has(ArcadePad::UP) {
        v &= !0x01;
    }
    if pad.has(ArcadePad::DOWN) {
        v &= !0x02;
    }
    if pad.has(ArcadePad::LEFT) {
        v &= !0x04;
    }
    if pad.has(ArcadePad::RIGHT) {
        v &= !0x08;
    }
    if pad.has(ArcadePad::BTN1) {
        v &= !0x10;
    }
    if pad.has(ArcadePad::BTN2) {
        v &= !0x20;
    }
    if has_btn3 && pad.has(ArcadePad::BTN3) {
        v &= !0x40;
    }
    if pad.has(ArcadePad::START) {
        v &= !0x80;
    }
    v
}

/// Encodes active-high player input byte with swapped L/R (`alpha68k_n`: U D R L B1 B2 - START).
#[inline]
fn encode_alpha_n_player_active_high(pad: ArcadePad) -> u8 {
    let mut v = 0x00u8;
    if pad.has(ArcadePad::UP) {
        v |= 0x01;
    }
    if pad.has(ArcadePad::DOWN) {
        v |= 0x02;
    }
    if pad.has(ArcadePad::RIGHT) {
        v |= 0x04;
    }
    if pad.has(ArcadePad::LEFT) {
        v |= 0x08;
    }
    if pad.has(ArcadePad::BTN1) {
        v |= 0x10;
    }
    if pad.has(ArcadePad::BTN2) {
        v |= 0x20;
    }
    if pad.has(ArcadePad::START) {
        v |= 0x80;
    }
    v
}

/// Unpacks `skysoldr` split-`ROM_CONTINUE` `maincpu_raw` into a 512 KiB 68k ROM image.
fn unpack_skysoldr_rom(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0xFFu8; 0x80000];
    // Order in maincpu_raw: ss.3 (0x20000), ss.4 (0x20000), ss.1 (0x20000), ss.2 (0x20000).
    let mappings: [(usize, usize, usize); 4] = [
        (0x00000, 0x00000, 0x40000), // ss.3 even bytes
        (0x20000, 0x00001, 0x40001), // ss.4 odd bytes
        (0x40000, 0x20000, 0x60000), // ss.1 even bytes
        (0x60000, 0x20001, 0x60001), // ss.2 odd bytes
    ];
    for (src_base, dst_lo, dst_hi) in mappings {
        for i in 0..0x10000 {
            if src_base + i < raw.len() {
                out[dst_lo + i * 2] = raw[src_base + i];
            }
            if src_base + 0x10000 + i < raw.len() {
                out[dst_hi + i * 2] = raw[src_base + 0x10000 + i];
            }
        }
    }
    out
}

/// Unpacks `kyros` / `kyrosj` split-`ROM_CONTINUE` `maincpu_raw` into a 128 KiB 68k ROM image.
fn unpack_kyros_rom(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0xFFu8; 0x20000];
    // Order in maincpu_raw: 2.10c, 1.13c, 4.10b, 3.13b (each 0x8000 bytes).
    let mappings: [(usize, usize, usize); 4] = [
        (0x00000, 0x00000, 0x10000),
        (0x08000, 0x00001, 0x10001),
        (0x10000, 0x08000, 0x18000),
        (0x18000, 0x08001, 0x18001),
    ];
    for (src_base, dst_lo, dst_hi) in mappings {
        for i in 0..0x4000 {
            if src_base + i < raw.len() {
                out[dst_lo + i * 2] = raw[src_base + i];
            }
            if src_base + 0x4000 + i < raw.len() {
                out[dst_hi + i * 2] = raw[src_base + 0x4000 + i];
            }
        }
    }
    out
}

/// Unpacks `meijinsn` / `meijinsna` split-`ROM_CONTINUE` `maincpu_raw` into a 256 KiB 68k ROM image.
fn unpack_meijinsn_rom(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0xFFu8; 0x40000];
    // Order in maincpu_raw: p1..p8 (each 0x8000 bytes).
    for pair in 0..4usize {
        let even_src = pair * 2 * 0x8000;
        let odd_src = (pair * 2 + 1) * 0x8000;
        let dst_lo = pair * 0x8000;
        let dst_hi = 0x20000 + pair * 0x8000;
        for i in 0..0x4000 {
            if even_src + i < raw.len() {
                out[dst_lo + i * 2] = raw[even_src + i];
            }
            if even_src + 0x4000 + i < raw.len() {
                out[dst_hi + i * 2] = raw[even_src + 0x4000 + i];
            }
            if odd_src + i < raw.len() {
                out[dst_lo + 1 + i * 2] = raw[odd_src + i];
            }
            if odd_src + 0x4000 + i < raw.len() {
                out[dst_hi + 1 + i * 2] = raw[odd_src + 0x4000 + i];
            }
        }
    }
    out
}

/// Computes `alpha68k` 8x8 fix char layout (`charlayout`, Alpha68k I & II).
fn decode_alpha_char8(rom: &[u8]) -> DecodedGfx {
    let tile_count = rom.len() / 32;
    let plane_offs = [0, 4, 8, 12];
    let x_offs = [131, 130, 129, 128, 3, 2, 1, 0];
    let y_offs = [0, 16, 32, 48, 64, 80, 96, 112];
    DecodedGfx::decode(rom, 0, 8, 8, tile_count, &plane_offs, &x_offs, &y_offs, 32 * 8)
}

/// Computes `alpha68k` V-board 8x8 fix char layout (`charlayout_V`, Neo Geo fix format).
fn decode_alpha_char8_v(rom: &[u8]) -> DecodedGfx {
    let tile_count = rom.len() / 32;
    let plane_offs = [0, 1, 2, 3];
    let x_offs = [16 * 8 + 4, 16 * 8, 24 * 8 + 4, 24 * 8, 4, 0, 8 * 8 + 4, 8 * 8];
    let y_offs = [0, 8, 16, 24, 32, 40, 48, 56];
    DecodedGfx::decode(rom, 0, 8, 8, tile_count, &plane_offs, &x_offs, &y_offs, 32 * 8)
}

/// Computes `alpha68k` II/III/V 16x16 4bpp sprite layout (`spritelayout`).
fn decode_alpha_spr16(rom: &[u8]) -> DecodedGfx {
    let tile_count = rom.len() / 128;
    let plane_offs = [0, 8, 16, 24];
    let x_offs = [519, 518, 517, 516, 515, 514, 513, 512, 7, 6, 5, 4, 3, 2, 1, 0];
    let y_offs = [0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480];
    DecodedGfx::decode(rom, 0, 16, 16, tile_count, &plane_offs, &x_offs, &y_offs, 16 * 16 * 4)
}

// ============================================================================
// Driver 1: Alpha 68K-96 II / III / V (`alpha68k`)
// ============================================================================

/// Hardware generation within `alpha68k.cpp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Alpha68kGen {
    /// 8 MHz 68k, 4 KiB shared RAM, 2048-pen palette, LS259 fix bank, 7614 Hz sound NMI.
    BoardII,
    /// 10 MHz 68k, 16 KiB shared RAM, 4096-pen palette, V fix layout, Alpha II MCU trigger.
    BoardIII,
    /// 10 MHz 68k, 16 KiB shared RAM, 4096-pen palette, V fix layout, Alpha V MCU trigger.
    BoardV,
}

/// Sprite tile attribute callback mode for Alpha 68K II/III/V.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AlphaSpriteCb {
    /// Bit 14 = flip X, bit 15 = flip Y, tile &= 0x3FFF.
    Standard,
    /// No flip X, bit 15 = flip Y, tile &= 0x7FFF (`skyadvnt`).
    NoFlipX,
    /// Bit 15 = flip X, no flip Y, tile &= 0x7FFF (`gangwars`).
    NoFlipY,
}

/// Input layout variant for Alpha 68K II/III/V boards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AlphaInputMode {
    /// Standard 2-player 2-button + 12-way rotary (`timesold`, `timesold1`, `btlfield`).
    Rotary2Btn,
    /// Standard 2-player 2-button (`btlfieldb`, `skysoldr`, `skysoldrbl`).
    Standard2Btn,
    /// 4-player 3-button track-and-field (`goldmedl`, `goldmedla`, `goldmedlb`).
    GoldMedalist,
    /// Standard 2-player 3-button (`skyadvnt*`, `gangwars*`, `sbasebal*`).
    Standard3Btn,
}

/// Static per-game hardware profile for `alpha68k`.
#[derive(Clone, Copy, Debug)]
struct Alpha68kProfile {
    board_gen: Alpha68kGen,
    sprite_cb: AlphaSpriteCb,
    input_mode: AlphaInputMode,
    invert_controls: bool,
    microcontroller_id: u16,
    coin_id: u16,
    is_btlfieldb: bool,
    is_sbasebal_us: bool,
    copy_goldmedl_hi: bool,
    vblank_ipl: u8,
    mcu_irq_hz: u32,
    default_in3: u8,
    default_in4: u8,
}

impl Alpha68kProfile {
    fn for_shortname(shortname: &str) -> Self {
        match shortname {
            "timesold" => Self {
                board_gen: Alpha68kGen::BoardII,
                sprite_cb: AlphaSpriteCb::Standard,
                input_mode: AlphaInputMode::Rotary2Btn,
                invert_controls: false,
                microcontroller_id: 0,
                coin_id: 0x2222,
                is_btlfieldb: false,
                is_sbasebal_us: false,
                copy_goldmedl_hi: false,
                vblank_ipl: 3,
                mcu_irq_hz: 0,
                default_in3: 0xDF,
                default_in4: 0xF7,
            },
            "timesold1" => Self {
                board_gen: Alpha68kGen::BoardII,
                sprite_cb: AlphaSpriteCb::Standard,
                input_mode: AlphaInputMode::Rotary2Btn,
                invert_controls: true,
                microcontroller_id: 0,
                coin_id: 0x2222,
                is_btlfieldb: false,
                is_sbasebal_us: false,
                copy_goldmedl_hi: false,
                vblank_ipl: 3,
                mcu_irq_hz: 0,
                default_in3: 0xDF,
                default_in4: 0xF7,
            },
            "btlfield" => Self {
                board_gen: Alpha68kGen::BoardII,
                sprite_cb: AlphaSpriteCb::Standard,
                input_mode: AlphaInputMode::Rotary2Btn,
                invert_controls: true,
                microcontroller_id: 0,
                coin_id: 0x2222,
                is_btlfieldb: false,
                is_sbasebal_us: false,
                copy_goldmedl_hi: false,
                vblank_ipl: 3,
                mcu_irq_hz: 0,
                default_in3: 0xFF,
                default_in4: 0xF7,
            },
            "btlfieldb" => Self {
                board_gen: Alpha68kGen::BoardII,
                sprite_cb: AlphaSpriteCb::Standard,
                input_mode: AlphaInputMode::Standard2Btn,
                invert_controls: true,
                microcontroller_id: 0,
                coin_id: 0x2222,
                is_btlfieldb: true,
                is_sbasebal_us: false,
                copy_goldmedl_hi: false,
                vblank_ipl: 1,
                mcu_irq_hz: 240,
                default_in3: 0xFF,
                default_in4: 0xF8,
            },
            "skysoldr" | "skysoldrbl" => Self {
                board_gen: Alpha68kGen::BoardII,
                sprite_cb: AlphaSpriteCb::Standard,
                input_mode: AlphaInputMode::Standard2Btn,
                invert_controls: false,
                microcontroller_id: 0,
                coin_id: 0x2222,
                is_btlfieldb: false,
                is_sbasebal_us: false,
                copy_goldmedl_hi: false,
                vblank_ipl: 3,
                mcu_irq_hz: 0,
                default_in3: 0xDF,
                default_in4: 0xF7,
            },
            "goldmedl" => Self {
                board_gen: Alpha68kGen::BoardII,
                sprite_cb: AlphaSpriteCb::Standard,
                input_mode: AlphaInputMode::GoldMedalist,
                invert_controls: false,
                microcontroller_id: 0x8803,
                coin_id: 0x2423,
                is_btlfieldb: false,
                is_sbasebal_us: false,
                copy_goldmedl_hi: false,
                vblank_ipl: 1,
                mcu_irq_hz: 100,
                default_in3: 0x97,
                default_in4: 0xDE,
            },
            "goldmedla" | "goldmedlb" => Self {
                board_gen: Alpha68kGen::BoardIII,
                sprite_cb: AlphaSpriteCb::Standard,
                input_mode: AlphaInputMode::GoldMedalist,
                invert_controls: false,
                microcontroller_id: 0x8803,
                coin_id: 0x2423,
                is_btlfieldb: false,
                is_sbasebal_us: false,
                copy_goldmedl_hi: true,
                vblank_ipl: 1,
                mcu_irq_hz: 100,
                default_in3: 0x97,
                default_in4: 0xDE,
            },
            "skyadvnt" | "skyadvntj" => Self {
                board_gen: Alpha68kGen::BoardV,
                sprite_cb: AlphaSpriteCb::NoFlipX,
                input_mode: AlphaInputMode::Standard3Btn,
                invert_controls: false,
                microcontroller_id: 0x8814,
                coin_id: 0x2222,
                is_btlfieldb: false,
                is_sbasebal_us: false,
                copy_goldmedl_hi: false,
                vblank_ipl: 3,
                mcu_irq_hz: 0,
                default_in3: 0xFF,
                default_in4: 0xFF,
            },
            "skyadvntu" => Self {
                board_gen: Alpha68kGen::BoardV,
                sprite_cb: AlphaSpriteCb::NoFlipX,
                input_mode: AlphaInputMode::Standard3Btn,
                invert_controls: false,
                microcontroller_id: 0x8814,
                coin_id: 0x2423,
                is_btlfieldb: false,
                is_sbasebal_us: false,
                copy_goldmedl_hi: false,
                vblank_ipl: 3,
                mcu_irq_hz: 0,
                default_in3: 0xFF,
                default_in4: 0xFE,
            },
            "gangwars" | "gangwarsb" | "gangwarsj" | "gangwarsu" => Self {
                board_gen: Alpha68kGen::BoardV,
                sprite_cb: AlphaSpriteCb::NoFlipY,
                input_mode: AlphaInputMode::Standard3Btn,
                invert_controls: false,
                microcontroller_id: 0x8512,
                coin_id: 0x2423,
                is_btlfieldb: false,
                is_sbasebal_us: false,
                copy_goldmedl_hi: false,
                vblank_ipl: 3,
                mcu_irq_hz: 0,
                default_in3: 0xEF,
                default_in4: 0xFE,
            },
            "sbasebal" => Self {
                board_gen: Alpha68kGen::BoardV,
                sprite_cb: AlphaSpriteCb::Standard,
                input_mode: AlphaInputMode::Standard3Btn,
                invert_controls: false,
                microcontroller_id: 0x8512,
                coin_id: 0x2423,
                is_btlfieldb: false,
                is_sbasebal_us: true,
                copy_goldmedl_hi: false,
                vblank_ipl: 3,
                mcu_irq_hz: 0,
                default_in3: 0xBF,
                default_in4: 0xEF,
            },
            _ => Self {
                // sbasebalj and fallback
                board_gen: Alpha68kGen::BoardV,
                sprite_cb: AlphaSpriteCb::Standard,
                input_mode: AlphaInputMode::Standard3Btn,
                invert_controls: false,
                microcontroller_id: 0x8512,
                coin_id: 0x2423,
                is_btlfieldb: false,
                is_sbasebal_us: false,
                copy_goldmedl_hi: false,
                vblank_ipl: 3,
                mcu_irq_hz: 0,
                default_in3: 0xBF,
                default_in4: 0xFF,
            },
        }
    }
}

/// Shared hardware state for `alpha68k` (II / III / V boards).
struct Alpha68kBoard {
    profile: Alpha68kProfile,
    main_rom: Arc<Vec<u8>>,
    audio_rom: Arc<Vec<u8>>,
    fix_gfx: Arc<DecodedGfx>,
    spr_gfx: Arc<DecodedGfx>,

    /// Shared 68k / MCU RAM (`0x040000..=0x040FFF` on II, `0x040000..=0x043FFF` on III/V).
    shared_ram: Vec<u16>,
    /// Fix tilemap RAM (`0x100000..=0x100FFF`, 2048 bytes stored in low byte of each word).
    videoram: Vec<u8>,
    /// Sprite RAM (`0x200000..=0x207FFF`, 16384 words).
    spriteram: Vec<u16>,
    /// 16-bit Alpha68k resistor-weighted palette RAM.
    palette: Alpha68kPalette,

    /// 74LS259 output latch byte (drives `bank_base` on Board II).
    outlatch: u8,
    /// Fix tilemap bank base (`0..7` on Board II, `0..15` on III/V).
    bank_base: u8,
    /// Screen flip latch from MCU write offset `0x2D`.
    flipscreen: bool,
    /// Pending M68000 interrupt bitmask (`1 << level`).
    m68k_irq_mask: u8,

    // MCU simulation state.
    deposits1: u32,
    deposits2: u32,
    credits: u32,
    coinvalue: u32,
    microcontroller_data: u32,
    latch: bool,

    // Sound subsystem state.
    z80_ram: Vec<u8>,
    sound_bank: u8,
    sound_latch: u8,
    sound_nmi_mask: u8,
    sound_pa_latch: u8,
    ym1: Ym2203,
    ym2: Opll,
    dac_val: u8,
    dac_dc: DcBlocker,
    z80_frame_start_cycle: u64,
    opll_frame_start_clock: u64,

    // Latched per-frame inputs.
    in0: u8,
    in1: u8,
    in2: u8,
    in3: u8,
    in4: u8,
    rotary: [RotaryStick; 2],
    free_play: bool,
    difficulty: Difficulty,
    cpu_speed_percent: u32,

    // Per-frame native sound sample buffers (pre-allocated).
    ym1_buf: Vec<i16>,
    dac_buf: Vec<i16>,
    nmi_accum: u64,
    mcu_irq_accum: u64,
    ym1_clk_accum: u64,
}

impl Alpha68kBoard {
    fn reset(&mut self) {
        self.shared_ram.fill(0);
        self.videoram.fill(0);
        self.spriteram.fill(0);
        self.palette.reset();
        self.outlatch = 0;
        self.bank_base = 0;
        self.flipscreen = false;
        self.m68k_irq_mask = 0;

        self.deposits1 = 0;
        self.deposits2 = 0;
        self.credits = 0;
        self.coinvalue = 0;
        self.microcontroller_data = 0;
        self.latch = false;

        self.z80_ram.fill(0);
        self.sound_bank = 0;
        self.sound_latch = 0;
        self.sound_nmi_mask = 0;
        self.sound_pa_latch = 0;
        self.ym1.reset();
        self.ym2 = Opll::new(&YM2413_PATCHES);
        self.dac_val = 0x80;
        self.dac_dc.reset();
        self.z80_frame_start_cycle = 0;
        self.opll_frame_start_clock = 0;

        self.in0 = 0xFF;
        self.in1 = 0xFF;
        self.in2 = 0x03;
        self.in3 = self.profile.default_in3;
        self.in4 = self.profile.default_in4;
        self.rotary[0].reset();
        self.rotary[1].reset();
        self.nmi_accum = 0;
        self.mcu_irq_accum = 0;
        self.ym1_clk_accum = 0;
    }

    #[inline]
    fn opll_time_at(&self, z80_cycle: u64) -> u64 {
        let delta = z80_cycle.saturating_sub(self.z80_frame_start_cycle);
        self.opll_frame_start_clock + (delta * 3_579_545) / 6_000_000
    }

    fn latch_inputs(&mut self, input: &FrameInput) {
        let p0 = pad_with_left_stick(input.pads[0], input.axes[0]);
        let p1 = pad_with_left_stick(input.pads[1], input.axes[1]);
        let p2 = pad_with_left_stick(input.pads[2], input.axes[2]);
        let p3 = pad_with_left_stick(input.pads[3], input.axes[3]);

        if self.profile.input_mode == AlphaInputMode::Rotary2Btn {
            self.rotary[0].update(input.pads[0], input.axes[0][2], input.axes[0][3]);
            self.rotary[1].update(input.pads[1], input.axes[1][2], input.axes[1][3]);
        }

        match self.profile.input_mode {
            AlphaInputMode::GoldMedalist => {
                let mut v0 = 0xFFu8;
                if p0.has(ArcadePad::BTN1) {
                    v0 &= !0x01;
                }
                if p0.has(ArcadePad::BTN3) {
                    v0 &= !0x02;
                }
                if p1.has(ArcadePad::BTN1) {
                    v0 &= !0x04;
                }
                if p1.has(ArcadePad::BTN3) {
                    v0 &= !0x08;
                }
                if p0.has(ArcadePad::BTN2) {
                    v0 &= !0x10;
                }
                if p1.has(ArcadePad::BTN2) {
                    v0 &= !0x20;
                }
                if p0.has(ArcadePad::START) {
                    v0 &= !0x80;
                }

                let mut v1 = 0xFFu8;
                if p2.has(ArcadePad::BTN1) {
                    v1 &= !0x01;
                }
                if p2.has(ArcadePad::BTN3) {
                    v1 &= !0x02;
                }
                if p3.has(ArcadePad::BTN1) {
                    v1 &= !0x04;
                }
                if p3.has(ArcadePad::BTN3) {
                    v1 &= !0x08;
                }
                if p2.has(ArcadePad::BTN2) {
                    v1 &= !0x10;
                }
                if p3.has(ArcadePad::BTN2) {
                    v1 &= !0x20;
                }
                if p3.has(ArcadePad::START) {
                    v1 &= !0x40;
                }
                if p1.has(ArcadePad::START) {
                    v1 &= !0x80;
                }

                self.in0 = v0;
                self.in1 = v1;
            }
            AlphaInputMode::Rotary2Btn | AlphaInputMode::Standard2Btn => {
                self.in0 = encode_alpha_player_active_low(p0, false);
                self.in1 = encode_alpha_player_active_low(p1, false);
            }
            AlphaInputMode::Standard3Btn => {
                self.in0 = encode_alpha_player_active_low(p0, true);
                self.in1 = encode_alpha_player_active_low(p1, true);
            }
        }

        // Coin input to microcontroller (active low: bit 0 = Coin 1, bit 1 = Coin 2).
        let mut coin = 0x03u8;
        if input.pads[0].has(ArcadePad::COIN) {
            coin &= !0x01;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            coin &= !0x02;
        }
        self.in2 = coin;

        // IN3: Service + Test + DIP bank 1.
        let mut in3 = if input.dip_a != 0 { input.dip_a } else { self.profile.default_in3 };
        if input.pads[0].has(ArcadePad::SERVICE) {
            in3 &= !0x01;
        }
        if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            in3 &= !0x02;
        }
        if self.profile.input_mode == AlphaInputMode::GoldMedalist && p2.has(ArcadePad::START) {
            in3 &= !0x10;
        }
        if input.dip_a == 0 && self.difficulty != Difficulty::Default {
            match self.profile.input_mode {
                AlphaInputMode::Rotary2Btn => {
                    // Time Soldiers / Battle Field: IN3 bits 3..4 (00=Easy, 18=Normal, 10=Hard).
                    let d = match self.difficulty {
                        Difficulty::Easiest | Difficulty::Easy => 0x00,
                        Difficulty::Hard | Difficulty::Hardest => 0x10,
                        Difficulty::Default | Difficulty::Normal => 0x18,
                    };
                    in3 = (in3 & !0x18) | d;
                }
                AlphaInputMode::Standard3Btn
                    if self.profile.sprite_cb != AlphaSpriteCb::Standard =>
                {
                    // Sky Adventure / Gang Wars: IN3 bits 5..6 (40=Easy, 60=Normal, 20=Hard, 00=Hardest).
                    let d = match self.difficulty {
                        Difficulty::Easiest | Difficulty::Easy => 0x40,
                        Difficulty::Hard => 0x20,
                        Difficulty::Hardest => 0x00,
                        Difficulty::Default | Difficulty::Normal => 0x60,
                    };
                    in3 = (in3 & !0x60) | d;
                }
                _ => {}
            }
        }
        self.in3 = in3;

        // IN4: DIP bank 2 (with optional Free Play override on sets that support it).
        let mut in4 = if input.dip_b != 0 { input.dip_b } else { self.profile.default_in4 };
        if self.free_play && self.profile.board_gen == Alpha68kGen::BoardV {
            // Sky Adventure US, Gang Wars US, Super Champion Baseball US map Free Play to bits 2..3 = 0.
            if self.profile.coin_id == 0x2423 {
                in4 &= !0x0C;
            }
        }
        self.in4 = in4;
    }

    #[inline]
    fn control_1_r(&self) -> u16 {
        let v = u16::from(self.in0) | (u16::from(self.in1) << 8);
        if self.profile.invert_controls { !v } else { v }
    }

    #[inline]
    fn control_2_r(&self) -> u16 {
        let rot1 = if self.profile.input_mode == AlphaInputMode::Rotary2Btn {
            self.rotary[0].active_low_mask()
        } else {
            0xFFFF
        };
        let v = u16::from(self.in3) | ((rot1 & 0x00FF) << 8);
        if self.profile.invert_controls { !v } else { v }
    }

    #[inline]
    fn control_3_r(&self) -> u16 {
        let rot2 = if self.profile.input_mode == AlphaInputMode::Rotary2Btn {
            self.rotary[1].active_low_mask()
        } else {
            0xFFFF
        };
        let v = (rot2 & 0x00FF) << 8;
        if self.profile.invert_controls { !v } else { v }
    }

    #[inline]
    fn control_4_r(&self) -> u16 {
        let (rot1, rot2) = if self.profile.input_mode == AlphaInputMode::Rotary2Btn {
            (self.rotary[0].active_low_mask(), self.rotary[1].active_low_mask())
        } else {
            (0xFFFF, 0xFFFF)
        };
        let v = ((rot2 << 4) & 0xF000) | (rot1 & 0x0F00);
        if self.profile.invert_controls { !v } else { v }
    }

    fn outlatch_w(&mut self, addr: u32) {
        let bit = ((addr >> 3) & 7) as u8;
        let val = ((addr >> 6) & 1) != 0;
        if val {
            self.outlatch |= 1 << bit;
        } else {
            self.outlatch &= !(1 << bit);
        }
        if self.profile.board_gen == Alpha68kGen::BoardII {
            self.bank_base = (self.outlatch >> 4) & 0x07;
        }
    }

    /// Alpha 68K II / III MCU trigger handler (`alpha_II_trigger_r`).
    fn alpha_ii_trigger_r(&mut self, offset: usize) -> u16 {
        const COINAGE1: [[u32; 2]; 8] =
            [[1, 1], [1, 2], [1, 3], [1, 4], [1, 5], [1, 6], [2, 3], [3, 2]];
        const COINAGE2: [[u32; 2]; 8] =
            [[1, 1], [2, 1], [3, 1], [4, 1], [5, 1], [6, 1], [7, 1], [8, 1]];

        if offset >= self.shared_ram.len() {
            return 0;
        }
        let source = self.shared_ram[offset];
        match offset {
            0x00 => {
                self.shared_ram[0] = (source & 0xFF00) | u16::from(self.in4);
            }
            0x22 => {
                self.shared_ram[0x22] = (source & 0xFF00) | ((self.credits & 0xFF) as u16);
            }
            0x29 => {
                if (self.in2 & 0x03) == 0x03 {
                    self.latch = false;
                }
                if (self.in2 & 0x01) == 0 && !self.latch {
                    let cid = self.profile.coin_id & 0xFF;
                    self.shared_ram[0x29] = (source & 0xFF00) | cid;
                    self.shared_ram[0x22] = source & 0xFF00;
                    self.latch = true;
                    if cid == 0x22 {
                        self.coinvalue = if self.profile.is_btlfieldb {
                            u32::from(self.in4 & 7)
                        } else {
                            u32::from((!self.in4) & 7)
                        };
                        self.deposits1 += 1;
                        let idx = (self.coinvalue as usize) & 7;
                        if self.deposits1 == COINAGE1[idx][0] {
                            self.credits = COINAGE1[idx][1];
                            self.deposits1 = 0;
                        } else {
                            self.credits = 0;
                        }
                    }
                } else if (self.in2 & 0x02) == 0 && !self.latch {
                    let cid = self.profile.coin_id >> 8;
                    self.shared_ram[0x29] = (source & 0xFF00) | cid;
                    self.shared_ram[0x22] = source & 0xFF00;
                    self.latch = true;
                    if cid == 0x22 {
                        self.coinvalue = if self.profile.is_btlfieldb {
                            u32::from(self.in4 & 7)
                        } else {
                            u32::from((!self.in4) & 7)
                        };
                        self.deposits2 += 1;
                        let idx = (self.coinvalue as usize) & 7;
                        if self.deposits2 == COINAGE2[idx][0] {
                            self.credits = COINAGE2[idx][1];
                            self.deposits2 = 0;
                        } else {
                            self.credits = 0;
                        }
                    }
                } else {
                    self.microcontroller_data =
                        if self.profile.microcontroller_id == 0x8803 { 0x21 } else { 0x00 };
                    self.shared_ram[0x29] =
                        (source & 0xFF00) | ((self.microcontroller_data & 0xFF) as u16);
                }
            }
            0xFE => {
                self.shared_ram[0xFE] = (source & 0xFF00) | 0x87;
            }
            0xFF => {
                self.shared_ram[0xFF] = (source & 0xFF00) | 0x13;
            }
            _ => {}
        }
        0
    }

    /// Alpha 68K V MCU trigger handler (`alpha_V_trigger_r`).
    fn alpha_v_trigger_r(&mut self, offset: usize) -> u16 {
        const COINAGE1: [[u32; 2]; 8] =
            [[1, 1], [1, 5], [1, 3], [2, 3], [1, 2], [1, 6], [1, 4], [3, 2]];
        const COINAGE2: [[u32; 2]; 8] =
            [[1, 1], [5, 1], [3, 1], [7, 1], [2, 1], [6, 1], [4, 1], [8, 1]];

        if offset >= self.shared_ram.len() {
            return 0;
        }
        let source = self.shared_ram[offset];
        match offset {
            0x00 => {
                self.shared_ram[0] = (source & 0xFF00) | u16::from(self.in4);
            }
            0x22 => {
                self.shared_ram[0x22] = (source & 0xFF00) | ((self.credits & 0xFF) as u16);
            }
            0x29 | 0x1F29 => {
                let is_mirror = offset == 0x1F29;
                let base_22 = if is_mirror { 0x1F22 } else { 0x22 };
                if (self.in2 & 0x03) == 0x03 {
                    self.latch = false;
                }
                if (self.in2 & 0x01) == 0 && !self.latch {
                    let cid = self.profile.coin_id & 0xFF;
                    self.shared_ram[offset] = (source & 0xFF00) | cid;
                    self.shared_ram[base_22] = source & 0xFF00;
                    self.latch = true;
                    if cid == 0x22 {
                        self.coinvalue = u32::from((!self.in4 >> 1) & 7);
                        self.deposits1 += 1;
                        let idx = (self.coinvalue as usize) & 7;
                        if self.deposits1 == COINAGE1[idx][0] {
                            self.credits = COINAGE1[idx][1];
                            self.deposits1 = 0;
                        } else {
                            self.credits = 0;
                        }
                    }
                } else if (self.in2 & 0x02) == 0 && !self.latch {
                    let cid = self.profile.coin_id >> 8;
                    self.shared_ram[offset] = (source & 0xFF00) | cid;
                    self.shared_ram[base_22] = source & 0xFF00;
                    self.latch = true;
                    if cid == 0x22 {
                        self.coinvalue = u32::from((!self.in4 >> 1) & 7);
                        self.deposits2 += 1;
                        let idx = (self.coinvalue as usize) & 7;
                        if self.deposits2 == COINAGE2[idx][0] {
                            self.credits = COINAGE2[idx][1];
                            self.deposits2 = 0;
                        } else {
                            self.credits = 0;
                        }
                    }
                } else {
                    self.microcontroller_data = 0;
                    self.shared_ram[offset] = source & 0xFF00;
                }
                if is_mirror {
                    // Gang Wars expects IN4 supplied to RAM address 0x02C6 (word 0x0163 MSB).
                    let s2 = self.shared_ram[0x0163];
                    self.shared_ram[0x0163] = (s2 & 0x00FF) | (u16::from(self.in4) << 8);
                }
            }
            0xFE | 0x1FFE => {
                self.shared_ram[offset] =
                    (source & 0xFF00) | (self.profile.microcontroller_id >> 8);
            }
            0xFF | 0x1FFF => {
                self.shared_ram[offset] =
                    (source & 0xFF00) | (self.profile.microcontroller_id & 0xFF);
            }
            0x1F00 => {
                self.shared_ram[0x1F00] = (source & 0xFF00) | u16::from(self.in4);
            }
            _ => {}
        }
        0
    }

    fn alpha_mcu_write(&mut self, offset: usize, low_byte: u8) {
        if offset == 0x2D {
            self.flipscreen = (low_byte & 1) != 0;
        }
    }

    /// YM2203 SSG Port A write callback (`porta_w` in `alpha68k.cpp`): gates Z80 NMI.
    fn ym1_porta_w(&mut self, data: u8) {
        if data == 0xFF {
            return;
        }
        if data == 0 && self.sound_pa_latch != 0 {
            self.sound_nmi_mask = 1;
        }
        if data != 0 && self.sound_pa_latch == 0 {
            self.sound_nmi_mask = 0;
        }
        self.sound_pa_latch = data & 1;
    }

    /// Renders Alpha 68K II / III / V sprites (`alpha68k_spr.cpp::draw_sprites_alt`).
    fn draw_sprite_group(&self, fb: &mut [u8], group: usize, start_offs: usize, end_offs: usize) {
        let color_mask = (self.palette.rgba.len() / 16) - 1;
        let flip = self.flipscreen;
        let mut td = 0x800 * group + start_offs;

        let mut offs = start_offs;
        while offs < end_offs {
            let w0 = self.spriteram[offs + 2 * group];
            let w1 = self.spriteram[offs + 2 * group + 1];
            let mut mx = (i32::from(w0 & 0xFF) << 1) | i32::from(w1 >> 15);
            let mut my = i32::from(w1);

            mx = ((mx + 16) & 0x1FF) - 16;
            my = -my;

            // Matches MAME alpha68k_spr.cpp entry 0x7C0 alignment offset.
            if group == 1 && start_offs == 0x7C0 {
                my += 1;
            }
            if flip {
                mx = 240 - mx;
                my = 240 - my;
            }

            for _ in 0..32 {
                my &= 0x1FF;
                if my <= 239 && my + 15 >= 16 {
                    let color = usize::from(self.spriteram[td] & 0xFF) & color_mask;
                    let raw_tile = self.spriteram[td + 1];
                    let (tile_code, mut fx, mut fy) = match self.profile.sprite_cb {
                        AlphaSpriteCb::Standard => (
                            usize::from(raw_tile & 0x3FFF),
                            (raw_tile & 0x4000) != 0,
                            (raw_tile & 0x8000) != 0,
                        ),
                        AlphaSpriteCb::NoFlipX => {
                            (usize::from(raw_tile & 0x7FFF), false, (raw_tile & 0x8000) != 0)
                        }
                        AlphaSpriteCb::NoFlipY => {
                            (usize::from(raw_tile & 0x7FFF), (raw_tile & 0x8000) != 0, false)
                        }
                    };
                    if flip {
                        fx = !fx;
                        fy = !fy;
                    }
                    let pixels = self.spr_gfx.tile(tile_code);
                    blit_tile(
                        fb,
                        ALPHA_SCREEN_W,
                        ALPHA_SCREEN_H,
                        pixels,
                        16,
                        16,
                        mx,
                        my - ALPHA_VIS_Y_OFFSET,
                        &self.palette.rgba,
                        color * 16,
                        Some(0),
                        fx,
                        fy,
                    );
                }
                td += 2;
                if flip {
                    my -= 16;
                } else {
                    my += 16;
                }
            }
            offs += 0x40;
        }
    }

    fn render_frame(&self, fb: &mut [u8]) {
        fill_fb(fb, self.palette.backdrop_rgba());

        // Sprite priority order (`draw_sprites_alt`).
        self.draw_sprite_group(fb, 1, 0x7C0, 0x800);
        self.draw_sprite_group(fb, 2, 0x000, 0x800);
        self.draw_sprite_group(fb, 3, 0x000, 0x800);
        self.draw_sprite_group(fb, 1, 0x000, 0x7C0);

        // Fix tilemap: 32x32 column-major (`TILEMAP_SCAN_COLS`), 8x8 tiles.
        let bank_hi = usize::from(self.bank_base) << 8;
        for col in 0..32usize {
            let dx = (col * 8) as i32;
            for row in 0..32usize {
                let dy = (row * 8) as i32 - ALPHA_VIS_Y_OFFSET;
                if dy + 8 <= 0 || dy >= ALPHA_SCREEN_H as i32 {
                    continue;
                }
                let tile_idx = col * 32 + row;
                let tile_lo = usize::from(self.videoram[tile_idx * 2]);
                let attr = self.videoram[tile_idx * 2 + 1];
                let color = usize::from(attr & 0x0F);
                let opaque = (attr & 0x10) != 0;
                let code = tile_lo | bank_hi;
                let pixels = self.fix_gfx.tile(code);
                blit_tile(
                    fb,
                    ALPHA_SCREEN_W,
                    ALPHA_SCREEN_H,
                    pixels,
                    8,
                    8,
                    dx,
                    dy,
                    &self.palette.rgba,
                    color * 16,
                    if opaque { None } else { Some(0) },
                    false,
                    false,
                );
            }
        }
    }

    #[inline]
    fn read_16_io(&mut self, addr: u32) -> u16 {
        let a = addr & 0xFF_FFFE;
        match a {
            0x000000..=0x03FFFE => {
                let idx = a as usize;
                if idx + 1 < self.main_rom.len() {
                    u16::from_be_bytes([self.main_rom[idx], self.main_rom[idx + 1]])
                } else {
                    0xFFFF
                }
            }
            0x800000..=0x83FFFE => {
                let idx = 0x40000 + ((a - 0x800000) as usize);
                if idx + 1 < self.main_rom.len() {
                    u16::from_be_bytes([self.main_rom[idx], self.main_rom[idx + 1]])
                } else {
                    0xFFFF
                }
            }
            0x040000..=0x043FFE => {
                let mask = self.shared_ram.len() - 1;
                let w = ((a - 0x040000) >> 1) as usize;
                if w <= mask { self.shared_ram[w] } else { 0xFFFF }
            }
            0x080000 => self.control_1_r(),
            0x0C0000 => {
                if self.profile.board_gen == Alpha68kGen::BoardII {
                    self.control_2_r()
                } else {
                    u16::from(self.in3)
                }
            }
            0x0C8000 if self.profile.board_gen == Alpha68kGen::BoardII => self.control_3_r(),
            0x0D0000 if self.profile.board_gen == Alpha68kGen::BoardII => self.control_4_r(),
            0x0D8000 | 0x0E0000 | 0x0E8000 => 0,
            0x100000..=0x100FFE => {
                let w = ((a - 0x100000) >> 1) as usize;
                u16::from(self.videoram[w])
            }
            0x200000..=0x207FFE => {
                let w = ((a - 0x200000) >> 1) as usize;
                let v = self.spriteram[w];
                if (w & 1) == 0 { v | 0xFF00 } else { v }
            }
            0x300000..=0x303FFE => {
                let w = ((a - 0x300000) >> 1) as usize;
                match self.profile.board_gen {
                    Alpha68kGen::BoardII | Alpha68kGen::BoardIII => {
                        if w < 0x100 {
                            self.alpha_ii_trigger_r(w)
                        } else {
                            0
                        }
                    }
                    Alpha68kGen::BoardV => self.alpha_v_trigger_r(w),
                }
            }
            0x400000..=0x401FFE => {
                let w = ((a - 0x400000) >> 1) as usize;
                self.palette.read(w)
            }
            _ => 0xFFFF,
        }
    }
}

struct Alpha68kM68kBus<'a>(&'a mut Alpha68kBoard);

impl M68kBus for Alpha68kM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        match a {
            0x000000..=0x03FFFF => self.0.main_rom.get(a as usize).copied().unwrap_or(0xFF),
            0x800000..=0x83FFFF => {
                let idx = 0x40000 + ((a - 0x800000) as usize);
                self.0.main_rom.get(idx).copied().unwrap_or(0xFF)
            }
            0x040000..=0x043FFF => {
                let w = ((a - 0x040000) >> 1) as usize;
                if w < self.0.shared_ram.len() {
                    let word = self.0.shared_ram[w];
                    if (a & 1) == 0 { (word >> 8) as u8 } else { word as u8 }
                } else {
                    0xFF
                }
            }
            0x100000..=0x100FFF => {
                let w = ((a - 0x100000) >> 1) as usize;
                if (a & 1) == 1 { self.0.videoram[w] } else { 0 }
            }
            _ => {
                let word = self.0.read_16_io(a);
                if (a & 1) == 0 { (word >> 8) as u8 } else { word as u8 }
            }
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_16_io(addr & 0xFF_FFFF)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0xFF_FFFF;
        match a {
            0x040000..=0x043FFF => {
                let w = ((a - 0x040000) >> 1) as usize;
                if w < self.0.shared_ram.len() {
                    let cur = self.0.shared_ram[w];
                    self.0.shared_ram[w] = if (a & 1) == 0 {
                        (cur & 0x00FF) | (u16::from(val) << 8)
                    } else {
                        (cur & 0xFF00) | u16::from(val)
                    };
                }
            }
            0x080000 if self.0.profile.board_gen != Alpha68kGen::BoardII => {
                self.0.bank_base = val & 0x0F;
            }
            0x080001 => {
                self.0.sound_latch = val;
            }
            0x0C0001..=0x0C007F if (a & 1) == 1 => {
                self.0.outlatch_w(a);
            }
            0x100000..=0x100FFF => {
                // M68k byte smearing onto 8-bit VRAM.
                let w = ((a - 0x100000) >> 1) as usize;
                self.0.videoram[w] = val;
            }
            0x200000..=0x207FFF => {
                let w = ((a - 0x200000) >> 1) as usize;
                let cur = self.0.spriteram[w];
                let mut next = if (a & 1) == 0 {
                    (cur & 0x00FF) | (u16::from(val) << 8)
                } else {
                    (cur & 0xFF00) | u16::from(val)
                };
                if (w & 1) == 0 {
                    next |= 0xFF00;
                }
                self.0.spriteram[w] = next;
            }
            0x300000..=0x3001FF if (a & 1) == 1 => {
                let w = ((a - 0x300000) >> 1) as usize;
                self.0.alpha_mcu_write(w, val);
            }
            0x303E00..=0x303FFF
                if self.0.profile.board_gen == Alpha68kGen::BoardV && (a & 1) == 1 =>
            {
                let w = ((a - 0x303E00) >> 1) as usize;
                self.0.alpha_mcu_write(w, val);
            }
            0x400000..=0x401FFF => {
                self.0.palette.write_byte((a - 0x400000) as usize, val);
            }
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0xFF_FFFE;
        match a {
            0x040000..=0x043FFE => {
                let w = ((a - 0x040000) >> 1) as usize;
                if w < self.0.shared_ram.len() {
                    self.0.shared_ram[w] = val;
                }
            }
            0x080000 => {
                if self.0.profile.board_gen != Alpha68kGen::BoardII {
                    self.0.bank_base = ((val >> 8) as u8) & 0x0F;
                }
                self.0.sound_latch = val as u8;
            }
            0x0C0000..=0x0C007E => {
                self.0.outlatch_w(a | 1);
            }
            0x100000..=0x100FFE => {
                let w = ((a - 0x100000) >> 1) as usize;
                self.0.videoram[w] = val as u8;
            }
            0x200000..=0x207FFE => {
                let w = ((a - 0x200000) >> 1) as usize;
                self.0.spriteram[w] = if (w & 1) == 0 { val | 0xFF00 } else { val };
            }
            0x300000..=0x3001FE => {
                let w = ((a - 0x300000) >> 1) as usize;
                self.0.alpha_mcu_write(w, val as u8);
            }
            0x303E00..=0x303FFE if self.0.profile.board_gen == Alpha68kGen::BoardV => {
                let w = ((a - 0x303E00) >> 1) as usize;
                self.0.alpha_mcu_write(w, val as u8);
            }
            0x400000..=0x401FFE => {
                let w = ((a - 0x400000) >> 1) as usize;
                self.0.palette.write_word(w, val);
            }
            _ => {}
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.m68k_irq_mask == 0 { 0 } else { 7 - self.0.m68k_irq_mask.leading_zeros() as u8 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.m68k_irq_mask != 0 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.0.m68k_irq_mask &= !(1u8 << level);
        None
    }

    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }
}

struct Alpha68kZ80Bus<'a>(&'a mut Alpha68kBoard);

impl Z80Bus for Alpha68kZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.0.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.0.z80_ram[usize::from(address & 0x07FF)],
            0xC000..=0xFFFF => {
                let bank_off = usize::from(self.0.sound_bank) * 0x4000;
                let idx = bank_off + usize::from(address & 0x3FFF);
                if self.0.audio_rom.is_empty() {
                    0xFF
                } else {
                    self.0.audio_rom[idx % self.0.audio_rom.len()]
                }
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if (0x8000..=0x87FF).contains(&address) {
            self.0.z80_ram[usize::from(address & 0x07FF)] = value;
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        // Sound port map mirrors soundlatch read across all 0x00..=0x0F.
        self.0.sound_latch
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port & 0x0F {
            0x00 | 0x01 => {
                self.0.sound_latch = 0;
            }
            0x08 | 0x09 => {
                self.0.dac_val = value;
            }
            0x0A => {
                let opll_at = self.0.opll_time_at(at);
                self.0.ym2.write_address(value, opll_at);
            }
            0x0B => {
                let opll_at = self.0.opll_time_at(at);
                self.0.ym2.write_data(value, opll_at);
            }
            0x0C => {
                self.0.ym1.write_address(value);
            }
            0x0D => {
                let reg = self.0.ym1.addr;
                let prev_dir = (self.0.ym1.ssg.read(7) & 0x40) != 0;
                self.0.ym1.write_data(value);
                if reg == 0x0E {
                    if (self.0.ym1.ssg.read(7) & 0x40) != 0 {
                        self.0.ym1_porta_w(value);
                    }
                } else if reg == 0x07 {
                    let cur_dir = (value & 0x40) != 0;
                    if !prev_dir && cur_dir {
                        let pa = self.0.ym1.port_a_out();
                        self.0.ym1_porta_w(pa);
                    }
                }
            }
            0x0E | 0x0F => {
                self.0.sound_bank = value & 0x1F;
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }
}

/// Complete Alpha 68K-96 II / III / V arcade board driver.
struct Alpha68kDriver {
    desc: &'static RomSetDesc,
    maincpu: M68kCpu,
    soundcpu: Z80Cpu,
    board: Alpha68kBoard,
    fb: Vec<u8>,
    mixer: AudioMixer,
    audio_sample_accum: u64,
}

fn create_alpha68k_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let profile = Alpha68kProfile::for_shortname(rom_set.desc.shortname);

    let mut main_rom = if let Some(raw) = rom_set.region("maincpu_raw") {
        unpack_skysoldr_rom(raw)
    } else {
        rom_set.require_region("maincpu")?.to_vec()
    };
    if main_rom.len() < 0x80000 {
        main_rom.resize(0x80000, 0xFF);
    }
    if profile.copy_goldmedl_hi {
        let copy = main_rom[0x40000..0x60000].to_vec();
        main_rom[0x60000..0x80000].copy_from_slice(&copy);
    }
    if profile.is_sbasebal_us {
        // MAME init_sbasebal protection / ROM checksum NOP patches (0x4E71).
        for &byte_off in &[0xB672usize, 0x044E, 0x0450, 0x0458, 0x045A] {
            if byte_off + 1 < main_rom.len() {
                main_rom[byte_off] = 0x4E;
                main_rom[byte_off + 1] = 0x71;
            }
        }
    }

    let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
    let tiles_raw = rom_set.require_region("tiles")?;
    let sprites_raw = rom_set.require_region("sprites")?;

    let fix_gfx = if profile.board_gen == Alpha68kGen::BoardII {
        decode_alpha_char8(tiles_raw)
    } else {
        decode_alpha_char8_v(tiles_raw)
    };
    let spr_gfx = decode_alpha_spr16(sprites_raw);

    let shared_words = if profile.board_gen == Alpha68kGen::BoardII { 0x800 } else { 0x2000 };
    let pal_entries = if profile.board_gen == Alpha68kGen::BoardII { 2048 } else { 4096 };

    let mut board = Alpha68kBoard {
        profile,
        main_rom: Arc::new(main_rom),
        audio_rom: Arc::new(audio_rom),
        fix_gfx: Arc::new(fix_gfx),
        spr_gfx: Arc::new(spr_gfx),
        shared_ram: vec![0; shared_words],
        videoram: vec![0; 0x800],
        spriteram: vec![0; 0x4000],
        palette: Alpha68kPalette::new(pal_entries),
        outlatch: 0,
        bank_base: 0,
        flipscreen: false,
        m68k_irq_mask: 0,
        deposits1: 0,
        deposits2: 0,
        credits: 0,
        coinvalue: 0,
        microcontroller_data: 0,
        latch: false,
        z80_ram: vec![0; 0x800],
        sound_bank: 0,
        sound_latch: 0,
        sound_nmi_mask: 0,
        sound_pa_latch: 0,
        ym1: Ym2203::new(),
        ym2: Opll::new(&YM2413_PATCHES),
        dac_val: 0x80,
        dac_dc: DcBlocker::default(),
        z80_frame_start_cycle: 0,
        opll_frame_start_clock: 0,
        in0: 0xFF,
        in1: 0xFF,
        in2: 0x03,
        in3: profile.default_in3,
        in4: profile.default_in4,
        rotary: [RotaryStick::default(); 2],
        free_play: config.free_play,
        difficulty: config.difficulty,
        cpu_speed_percent: config.cpu_speed_percent.clamp(50, 400),
        ym1_buf: Vec::with_capacity(1024),
        dac_buf: Vec::with_capacity(1024),
        nmi_accum: 0,
        mcu_irq_accum: 0,
        ym1_clk_accum: 0,
    };

    let mut maincpu = M68kCpu::new();
    let mut mbus = Alpha68kM68kBus(&mut board);
    maincpu.reset(&mut mbus);

    let mut soundcpu = crate::z80::power_on();
    soundcpu.reset();

    Ok(Box::new(Alpha68kDriver {
        desc: rom_set.desc,
        maincpu,
        soundcpu,
        board,
        fb: vec![0; ALPHA_SCREEN_W * ALPHA_SCREEN_H * 4],
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        audio_sample_accum: 0,
    }))
}

impl ArcadeDriver for Alpha68kDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn fast_boot_frames(&self) -> usize {
        // Time Soldiers / Battlefield runs an ~820-frame (~13.8 s) hardware POST
        // (PROGRAM ROM, FIX/SPRITE/WORK/PALETTE RAM, CUSTOM MCU) before attract mode.
        match self.desc.shortname {
            "timesold" | "timesold1" | "btlfield" | "btlfieldb" => 840,
            _ => 0,
        }
    }

    fn hardware_summary(&self) -> String {
        match self.board.profile.board_gen {
            Alpha68kGen::BoardII => {
                "Alpha 68K-96 II (MC68000 8 MHz + Z80 6 MHz + YM2203 + YM2413 + 8-bit DAC)"
                    .to_owned()
            }
            Alpha68kGen::BoardIII => {
                "Alpha 68K-96 III (MC68000 10 MHz + Z80 6 MHz + YM2203 + YM2413 + 8-bit DAC)"
                    .to_owned()
            }
            Alpha68kGen::BoardV => {
                "Alpha 68K-96 V (MC68000 10 MHz + Z80 6 MHz + YM2203 + YM2413 + 8-bit DAC)"
                    .to_owned()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.latch_inputs(input);

        let base_m68k_per_line: u64 =
            if self.board.profile.board_gen == Alpha68kGen::BoardII { 512 } else { 640 };
        let m68k_per_line = (base_m68k_per_line * u64::from(self.board.cpu_speed_percent)) / 100;

        // Sub-slices per scanline (3 slices * 128 Z80 cycles = 384, capturing DAC at 46,875 Hz).
        const SUBS_PER_LINE: usize = 3;
        const Z80_PER_SUB: u64 = 128;

        let nmi_hz: u64 = if self.board.profile.board_gen == Alpha68kGen::BoardII {
            7_614 * 2
        } else {
            // 6_000_000 / 384 / 2 = 7812.5 Hz -> numerator 15_625 over denominator 12_000_000
            15_625
        };
        let nmi_den: u64 = 12_000_000;

        self.board.ym1_buf.clear();
        self.board.dac_buf.clear();
        self.board.z80_frame_start_cycle = self.soundcpu.cycles();
        let opll_frame_cycles = (ALPHA_FRAME_PIXELS * 3_579_545) / 6_000_000;

        for line in 0..ALPHA_VTOTAL {
            // 1. Step M68000 for one scanline.
            if line == 240 {
                self.board.m68k_irq_mask |= 1u8 << self.board.profile.vblank_ipl;
                self.maincpu.invalidate_irq_cache();
            }
            if self.board.profile.mcu_irq_hz > 0 {
                self.board.mcu_irq_accum += u64::from(self.board.profile.mcu_irq_hz) * 384;
                if self.board.mcu_irq_accum >= 6_000_000 {
                    self.board.mcu_irq_accum -= 6_000_000;
                    self.board.m68k_irq_mask |= 1u8 << 2;
                    self.maincpu.invalidate_irq_cache();
                }
            }

            let m68k_target = self.maincpu.cycles() + m68k_per_line;
            {
                let mut mbus = Alpha68kM68kBus(&mut self.board);
                self.maincpu.run(&mut mbus, m68k_target);
            }

            // 2. Step Z80 + YM2203 + DAC in 128-cycle sub-slices.
            for _ in 0..SUBS_PER_LINE {
                self.board.nmi_accum += nmi_hz * Z80_PER_SUB;
                if self.board.nmi_accum >= nmi_den {
                    self.board.nmi_accum -= nmi_den;
                    if self.board.sound_nmi_mask != 0 {
                        self.soundcpu.nmi();
                    }
                }
                let z80_target = self.soundcpu.cycles() + Z80_PER_SUB;
                {
                    let mut zbus = Alpha68kZ80Bus(&mut self.board);
                    self.soundcpu.run(&mut zbus, z80_target);
                }

                // YM2203 runs at 3 MHz = Z80 / 2 -> 64 YM2203 clocks per 128 Z80 cycles.
                self.board.ym1_clk_accum += Z80_PER_SUB / 2;
                let step_clks = u64::from(self.board.ym1.clocks_per_sample());
                while self.board.ym1_clk_accum >= step_clks {
                    self.board.ym1_clk_accum -= step_clks;
                    if render_audio {
                        let s = half(
                            self.board
                                .ym1
                                .step_sample_mixed(route(0.65, YM2203_FM), route(0.65, YM2203_SSG)),
                        );
                        self.board.ym1_buf.push(s);
                    } else {
                        self.board.ym1.step_timers_only(1);
                    }
                }

                if render_audio {
                    let raw = (i32::from(self.board.dac_val) - 128) * 256;
                    let s = self.board.dac_dc.process(raw);
                    self.board.dac_buf.push(s);
                }
            }
        }

        // Advance YM2413 to exact end of frame.
        let opll_end = self.board.opll_frame_start_clock + opll_frame_cycles;
        self.board.ym2.run_to(opll_end);
        self.board.opll_frame_start_clock = opll_end;

        // Exact rational output sample count per frame (`44_100 * 101_376 / 6_000_000`).
        self.audio_sample_accum += u64::from(DEFAULT_SAMPLE_RATE) * ALPHA_FRAME_PIXELS;
        let out_frames = (self.audio_sample_accum / 6_000_000) as usize;
        self.audio_sample_accum %= 6_000_000;

        if render_audio {
            self.mixer.begin_frame(out_frames);
            self.mixer.mix_resampled_mono(&self.board.ym1_buf, DOUBLE);
            self.mixer.mix_resampled_mono(self.board.ym2.samples(), route(1.0, YM2413));
            self.mixer.mix_resampled_mono(&self.board.dac_buf, route(0.75, DAC));
            self.mixer.finish_frame(false);
        }
        self.board.ym2.clear();

        if render_video {
            self.board.render_frame(&mut self.fb);
        }
    }

    fn reset(&mut self) {
        self.board.reset();
        let mut mbus = Alpha68kM68kBus(&mut self.board);
        self.maincpu.reset(&mut mbus);
        self.soundcpu.reset();
        self.mixer.reset();
        self.audio_sample_accum = 0;
        self.fb.fill(0);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: ALPHA_SCREEN_W as u32, height: ALPHA_SCREEN_H as u32, rgba: &self.fb }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.board.free_play = config.free_play;
        self.board.difficulty = config.difficulty;
        self.board.cpu_speed_percent = config.cpu_speed_percent.clamp(50, 400);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"A68K", 1, |io, _| {
            self.maincpu.state(io);
            self.soundcpu.state(io);
            self.board.shared_ram.state(io);
            self.board.videoram.state(io);
            self.board.spriteram.state(io);
            self.board.palette.state(io);
            self.board.outlatch.state(io);
            self.board.bank_base.state(io);
            self.board.flipscreen.state(io);
            self.board.m68k_irq_mask.state(io);
            self.board.deposits1.state(io);
            self.board.deposits2.state(io);
            self.board.credits.state(io);
            self.board.coinvalue.state(io);
            self.board.microcontroller_data.state(io);
            self.board.latch.state(io);
            self.board.z80_ram.state(io);
            self.board.sound_bank.state(io);
            self.board.sound_latch.state(io);
            self.board.sound_nmi_mask.state(io);
            self.board.sound_pa_latch.state(io);
            self.board.ym1.state(io);
            self.board.ym2.state(io);
            self.board.dac_val.state(io);
            self.board.dac_dc.state(io);
            self.board.z80_frame_start_cycle.state(io);
            self.board.opll_frame_start_clock.state(io);
            self.board.rotary[0].state(io);
            self.board.rotary[1].state(io);
            self.board.nmi_accum.state(io);
            self.board.mcu_irq_accum.state(io);
            self.board.ym1_clk_accum.state(io);
            self.audio_sample_accum.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.shared_ram)
    }
}

// ============================================================================
// Driver 2: Alpha 68K-96 I (`alpha68k_i`: Paddle Mania, The Next Space)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Alpha68kIVariant {
    PaddleMania,
    TheNextSpace,
}

struct Alpha68kIBoard {
    variant: Alpha68kIVariant,
    main_rom: Arc<Vec<u8>>,
    audio_rom: Arc<Vec<u8>>,
    spr_gfx: Arc<DecodedGfx>,
    color_proms: Arc<Vec<u8>>,
    palette: Vec<[u8; 4]>,

    work_ram: Vec<u16>,
    spriteram: Vec<u16>,
    z80_ram: Vec<u8>,
    paddlema_fc00: u8,
    flipscreen: bool,
    m68k_irq_mask: u8,
    sound_latch: u8,
    z80_irq_hold: bool,
    z80_nmi_pending: bool,
    ym3812: Opl,
    opl_clk_accum: u64,
    opl_buf: Vec<i16>,

    // Latched inputs.
    in0: u16,
    in1: u16,
    in2: u16,
    dsw0: u16,
    dsw1: u16,
    cpu_speed_percent: u32,
}

impl Alpha68kIBoard {
    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.spriteram.fill(0);
        self.z80_ram.fill(0);
        self.paddlema_fc00 = 0;
        self.flipscreen = false;
        self.m68k_irq_mask = 0;
        self.sound_latch = 0;
        self.z80_irq_hold = false;
        self.z80_nmi_pending = false;
        self.ym3812.reset();
        self.opl_clk_accum = 0;
    }

    fn latch_inputs(&mut self, input: &FrameInput) {
        match self.variant {
            Alpha68kIVariant::PaddleMania => {
                let p1 = paddlema_p1_pad(input.pads[0], input.axes[0], input.pointer);
                let p2 = pad_with_left_stick(input.pads[1], input.axes[1]);
                let p3 = pad_with_left_stick(input.pads[2], input.axes[2]);
                let p4 = pad_with_left_stick(input.pads[3], input.axes[3]);

                let p1_b = encode_alpha_player_active_low(p1, false) | 0xC0;
                let p2_b = encode_alpha_player_active_low(p2, false) | 0xC0;
                let p3_b = encode_alpha_player_active_low(p3, false) | 0xC0;
                let p4_b = encode_alpha_player_active_low(p4, false) | 0xC0;
                self.in0 = u16::from(p1_b) | (u16::from(p2_b) << 8);
                self.in2 = u16::from(p3_b) | (u16::from(p4_b) << 8);

                let mut sys = 0xFFFFu16;
                if input.pads[0].has(ArcadePad::COIN) {
                    sys &= !0x0001;
                }
                if input.pads[1].has(ArcadePad::COIN) {
                    sys &= !0x0002;
                }
                if input.pads[0].has(ArcadePad::START) {
                    sys &= !0x0100;
                }
                if input.pads[1].has(ArcadePad::START) {
                    sys &= !0x0200;
                }
                if input.pads[0].has(ArcadePad::SERVICE) {
                    sys &= !0x4000;
                }
                self.in1 = sys;

                self.dsw0 = u16::from(if input.dip_a != 0 { input.dip_a } else { 0x73 });
                let mut d1 = if input.dip_b != 0 { input.dip_b } else { 0x0E };
                if input.service_active || input.pads[0].has(ArcadePad::TEST) {
                    d1 |= 0x01;
                }
                self.dsw1 = u16::from(d1);
            }
            Alpha68kIVariant::TheNextSpace => {
                let p1 = pad_with_left_stick(input.pads[0], input.axes[0]);
                let p2 = pad_with_left_stick(input.pads[1], input.axes[1]);
                self.in0 = u16::from(encode_alpha_player_active_low(p1, false)) | 0xFF00;
                self.in1 = u16::from(encode_alpha_player_active_low(p2, false)) | 0xFF00;

                let mut sys = 0xFFFFu16;
                if input.pads[0].has(ArcadePad::COIN) {
                    sys &= !0x0001;
                }
                if input.pads[1].has(ArcadePad::COIN) {
                    sys &= !0x0002;
                }
                if input.pads[0].has(ArcadePad::SERVICE) {
                    sys &= !0x0004;
                }
                self.in2 = sys;

                self.dsw0 = u16::from(if input.dip_a != 0 { input.dip_a } else { 0xBF }) | 0xFF00;
                let mut d2 = if input.dip_b != 0 { input.dip_b } else { 0xFF };
                if input.service_active || input.pads[0].has(ArcadePad::TEST) {
                    d2 &= !0x80;
                }
                self.dsw1 = u16::from(d2) | 0xFF00;
            }
        }
    }

    fn draw_sprites(&self, fb: &mut [u8], c: usize, d: usize) {
        let yshift: i32 = match self.variant {
            Alpha68kIVariant::PaddleMania => 0,
            Alpha68kIVariant::TheNextSpace => 1,
        };
        let mut offs = 0usize;
        while offs < 0x400 {
            let val = self.spriteram[offs + c];
            let mx = i32::from(val & 0xFF);
            let mut my = (yshift - i32::from(val >> 8)) & 0xFF;

            for i in 0..32usize {
                let data = self.spriteram[offs + d + i];
                let tile = usize::from(data & 0x3FFF);
                let fy = (data & 0x4000) != 0;
                let cp_idx = (tile << 1) | usize::from(data >> 15);
                let color = usize::from(self.color_proms.get(cp_idx).copied().unwrap_or(0) & 0x3F);
                let pixels = self.spr_gfx.tile(tile);
                blit_tile(
                    fb,
                    ALPHA_SCREEN_W,
                    ALPHA_SCREEN_H,
                    pixels,
                    8,
                    8,
                    mx,
                    my - ALPHA_VIS_Y_OFFSET,
                    &self.palette,
                    color * 16,
                    Some(0),
                    false,
                    fy,
                );
                my = (my + 8) & 0xFF;
            }
            offs += 0x20;
        }
    }

    fn render_frame(&self, fb: &mut [u8]) {
        fill_fb(fb, [0, 0, 0, 0xFF]);
        self.draw_sprites(fb, 2, 0x0800);
        self.draw_sprites(fb, 3, 0x0C00);
        self.draw_sprites(fb, 1, 0x0400);
    }

    fn read_word_io(&self, addr: u32) -> u16 {
        let a = addr & 0xFF_FFFE;
        match self.variant {
            Alpha68kIVariant::PaddleMania => match a {
                0x000000..=0x03FFFE => {
                    let i = a as usize;
                    u16::from_be_bytes([self.main_rom[i], self.main_rom[i + 1]])
                }
                0x080000..=0x083FFE => self.work_ram[((a - 0x080000) >> 1) as usize],
                0x100000..=0x103FFE => self.spriteram[((a - 0x100000) >> 1) as usize],
                0x180000 => self.dsw0,
                0x180008 => self.dsw1,
                0x300000 => self.in0,
                0x340000 => self.in1,
                0x380000 => self.in2,
                _ => 0xFFFF,
            },
            Alpha68kIVariant::TheNextSpace => match a {
                0x000000..=0x03FFFE => {
                    let i = a as usize;
                    u16::from_be_bytes([self.main_rom[i], self.main_rom[i + 1]])
                }
                0x070000..=0x073FFE => self.work_ram[((a - 0x070000) >> 1) as usize],
                0x0A0000..=0x0A3FFE => self.spriteram[((a - 0x0A0000) >> 1) as usize],
                0x0E0000 => self.in0,
                0x0E0002 => self.in1,
                0x0E0004 => self.in2,
                0x0E0008 => self.dsw0,
                0x0E000A => self.dsw1,
                0x0E0018 => 1, // sound_cpu_r
                _ => 0xFFFF,
            },
        }
    }
}

struct Alpha68kIM68kBus<'a>(&'a mut Alpha68kIBoard);

impl M68kBus for Alpha68kIM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        let w = self.0.read_word_io(a);
        if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_word_io(addr & 0xFF_FFFF)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0xFF_FFFF;
        match self.0.variant {
            Alpha68kIVariant::PaddleMania => match a {
                0x080000..=0x083FFF => {
                    let w = ((a - 0x080000) >> 1) as usize;
                    let cur = self.0.work_ram[w];
                    self.0.work_ram[w] = if (a & 1) == 0 {
                        (cur & 0x00FF) | (u16::from(val) << 8)
                    } else {
                        (cur & 0xFF00) | u16::from(val)
                    };
                }
                0x100000..=0x103FFF => {
                    let w = ((a - 0x100000) >> 1) as usize;
                    let cur = self.0.spriteram[w];
                    self.0.spriteram[w] = if (a & 1) == 0 {
                        (cur & 0x00FF) | (u16::from(val) << 8)
                    } else {
                        (cur & 0xFF00) | u16::from(val)
                    };
                }
                0x380001 => {
                    self.0.sound_latch = val;
                    self.0.z80_irq_hold = true;
                }
                _ => {}
            },
            Alpha68kIVariant::TheNextSpace => match a {
                0x070000..=0x073FFF => {
                    let w = ((a - 0x070000) >> 1) as usize;
                    let cur = self.0.work_ram[w];
                    self.0.work_ram[w] = if (a & 1) == 0 {
                        (cur & 0x00FF) | (u16::from(val) << 8)
                    } else {
                        (cur & 0xFF00) | u16::from(val)
                    };
                }
                0x0A0000..=0x0A3FFF => {
                    let w = ((a - 0x0A0000) >> 1) as usize;
                    let cur = self.0.spriteram[w];
                    self.0.spriteram[w] = if (a & 1) == 0 {
                        (cur & 0x00FF) | (u16::from(val) << 8)
                    } else {
                        (cur & 0xFF00) | u16::from(val)
                    };
                }
                0x0F0000 => {
                    self.0.flipscreen = (val & 1) != 0;
                }
                0x0F0009 => {
                    self.0.sound_latch = val;
                    self.0.z80_nmi_pending = true;
                }
                _ => {}
            },
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0xFF_FFFE;
        match self.0.variant {
            Alpha68kIVariant::PaddleMania => match a {
                0x080000..=0x083FFE => self.0.work_ram[((a - 0x080000) >> 1) as usize] = val,
                0x100000..=0x103FFE => self.0.spriteram[((a - 0x100000) >> 1) as usize] = val,
                0x380000 => {
                    self.0.sound_latch = val as u8;
                    self.0.z80_irq_hold = true;
                }
                _ => {}
            },
            Alpha68kIVariant::TheNextSpace => match a {
                0x070000..=0x073FFE => self.0.work_ram[((a - 0x070000) >> 1) as usize] = val,
                0x0A0000..=0x0A3FFE => self.0.spriteram[((a - 0x0A0000) >> 1) as usize] = val,
                0x0F0000 => self.0.flipscreen = ((val >> 8) & 1) != 0,
                0x0F0008 => {
                    self.0.sound_latch = val as u8;
                    self.0.z80_nmi_pending = true;
                }
                _ => {}
            },
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.m68k_irq_mask == 0 { 0 } else { 7 - self.0.m68k_irq_mask.leading_zeros() as u8 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.m68k_irq_mask != 0 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.0.m68k_irq_mask &= !(1u8 << level);
        None
    }

    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }
}

struct Alpha68kIZ80Bus<'a>(&'a mut Alpha68kIBoard);

impl Z80Bus for Alpha68kIZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match self.0.variant {
            Alpha68kIVariant::PaddleMania => match address {
                0x0000..=0x9FFF => {
                    self.0.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0xE000 => self.0.sound_latch,
                0xE800 => self.0.ym3812.read_status(),
                0xF000..=0xF7FF => self.0.z80_ram[usize::from(address & 0x07FF)],
                0xFC00 => self.0.paddlema_fc00,
                _ => 0xFF,
            },
            Alpha68kIVariant::TheNextSpace => match address {
                0x0000..=0xEFFF => {
                    self.0.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0xF000..=0xF7FF => self.0.z80_ram[usize::from(address & 0x07FF)],
                0xF800 => self.0.sound_latch,
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match self.0.variant {
            Alpha68kIVariant::PaddleMania => match address {
                0xE000 => self.0.sound_latch = 0,
                0xE800 => self.0.ym3812.write_port(0, value),
                0xEC00 => self.0.ym3812.write_port(1, value),
                0xF000..=0xF7FF => self.0.z80_ram[usize::from(address & 0x07FF)] = value,
                0xFC00 => self.0.paddlema_fc00 = value,
                _ => {}
            },
            Alpha68kIVariant::TheNextSpace => match address {
                0xF000..=0xF7FF => self.0.z80_ram[usize::from(address & 0x07FF)] = value,
                0xF800 => self.0.sound_latch = 0,
                _ => {}
            },
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if self.0.variant == Alpha68kIVariant::TheNextSpace && (port & 0xFF) == 0x00 {
            self.0.ym3812.read_status()
        } else {
            0xFF
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        if self.0.variant == Alpha68kIVariant::TheNextSpace {
            match port & 0xFF {
                0x00 => self.0.ym3812.write_port(0, value),
                0x20 => self.0.ym3812.write_port(1, value),
                _ => {}
            }
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.z80_irq_hold || self.0.ym3812.irq()
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.z80_irq_hold = false;
        0xFF
    }
}

struct Alpha68kIDriver {
    desc: &'static RomSetDesc,
    maincpu: M68kCpu,
    soundcpu: Z80Cpu,
    board: Alpha68kIBoard,
    fb: Vec<u8>,
    mixer: AudioMixer,
    audio_sample_accum: u64,
}

fn create_alpha68k_i_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let variant = if rom_set.desc.shortname == "paddlema" {
        Alpha68kIVariant::PaddleMania
    } else {
        Alpha68kIVariant::TheNextSpace
    };
    let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
    if main_rom.len() < 0x40000 {
        main_rom.resize(0x40000, 0xFF);
    }
    let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
    let spr_gfx = decode_alpha_char8(rom_set.require_region("sprites")?);
    let proms = rom_set.require_region("proms")?;
    let clut_proms = rom_set.require_region("clut_proms")?;
    let color_proms = rom_set.require_region("color_proms")?.to_vec();
    let (_, palette) = build_prom_clut_palette(proms, clut_proms);

    let mut board = Alpha68kIBoard {
        variant,
        main_rom: Arc::new(main_rom),
        audio_rom: Arc::new(audio_rom),
        spr_gfx: Arc::new(spr_gfx),
        color_proms: Arc::new(color_proms),
        palette,
        work_ram: vec![0; 0x2000],
        spriteram: vec![0; 0x2000],
        z80_ram: vec![0; 0x800],
        paddlema_fc00: 0,
        flipscreen: false,
        m68k_irq_mask: 0,
        sound_latch: 0,
        z80_irq_hold: false,
        z80_nmi_pending: false,
        ym3812: Opl::ym3812(),
        opl_clk_accum: 0,
        opl_buf: Vec::with_capacity(1024),
        in0: 0xFFFF,
        in1: 0xFFFF,
        in2: 0xFFFF,
        dsw0: 0xFF,
        dsw1: 0xFF,
        cpu_speed_percent: config.cpu_speed_percent.clamp(50, 400),
    };

    let mut maincpu = M68kCpu::new();
    let mut mbus = Alpha68kIM68kBus(&mut board);
    maincpu.reset(&mut mbus);
    let mut soundcpu = crate::z80::power_on();
    soundcpu.reset();

    Ok(Box::new(Alpha68kIDriver {
        desc: rom_set.desc,
        maincpu,
        soundcpu,
        board,
        fb: vec![0; ALPHA_SCREEN_W * ALPHA_SCREEN_H * 4],
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        audio_sample_accum: 0,
    }))
}

impl ArcadeDriver for Alpha68kIDriver {
    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.work_ram)
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.board.variant {
            Alpha68kIVariant::PaddleMania => {
                "Alpha 68K-96 I (MC68000 6 MHz + Z80 4 MHz + YM3812 4 MHz)".to_owned()
            }
            Alpha68kIVariant::TheNextSpace => {
                "Alpha 68K-96 I / A8004 (MC68000 9 MHz + Z80 4 MHz + YM3812 4 MHz)".to_owned()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.latch_inputs(input);
        let base_m68k: u64 = match self.board.variant {
            Alpha68kIVariant::PaddleMania => 384,  // 6 MHz / (6 MHz / 384)
            Alpha68kIVariant::TheNextSpace => 576, // 9 MHz / (6 MHz / 384)
        };
        let m68k_per_line = (base_m68k * u64::from(self.board.cpu_speed_percent)) / 100;
        let z80_per_line: u64 = 256; // 4 MHz / (6 MHz / 384) = 256 exact

        self.board.opl_buf.clear();

        // The frame starts at VBLANK (line 240) with its interrupt, on the 68000's clock; none at
        // power on (`crate::frame`).
        let (start, _) =
            crate::frame::bounds(self.maincpu.cycles(), m68k_per_line * ALPHA_VTOTAL as u64);
        if start >= 0 {
            self.board.m68k_irq_mask |= 1u8 << 1;
            self.maincpu.invalidate_irq_cache();
        }
        for line in 0..ALPHA_VTOTAL {
            let m68k_target = crate::frame::at(start, m68k_per_line * (line as u64 + 1));
            {
                let mut mbus = Alpha68kIM68kBus(&mut self.board);
                self.maincpu.run(&mut mbus, m68k_target);
            }

            if self.board.z80_nmi_pending {
                self.board.z80_nmi_pending = false;
                self.soundcpu.nmi();
            }

            // Step Z80 + YM3812 (both 4 MHz) in 64-cycle sub-slices so timer IRQs are prompt.
            for _ in 0..4 {
                let z_target = self.soundcpu.cycles() + (z80_per_line / 4);
                {
                    let mut zbus = Alpha68kIZ80Bus(&mut self.board);
                    self.soundcpu.run(&mut zbus, z_target);
                }
                self.board.opl_clk_accum += z80_per_line / 4;
                while self.board.opl_clk_accum >= 72 {
                    self.board.opl_clk_accum -= 72;
                    if render_audio {
                        let s = self.board.ym3812.step_sample();
                        self.board.opl_buf.push(s);
                    } else {
                        self.board.ym3812.step_timers_only(1);
                    }
                }
            }
        }

        self.audio_sample_accum += u64::from(DEFAULT_SAMPLE_RATE) * ALPHA_FRAME_PIXELS;
        let out_frames = (self.audio_sample_accum / 6_000_000) as usize;
        self.audio_sample_accum %= 6_000_000;

        if render_audio {
            self.mixer.begin_frame(out_frames);
            self.mixer.mix_resampled_mono(&self.board.opl_buf, 256);
            self.mixer.finish_frame(false);
        }
        if render_video {
            self.board.render_frame(&mut self.fb);
        }
    }

    fn reset(&mut self) {
        self.board.reset();
        let mut mbus = Alpha68kIM68kBus(&mut self.board);
        self.maincpu.reset(&mut mbus);
        self.soundcpu.reset();
        self.mixer.reset();
        self.audio_sample_accum = 0;
        self.fb.fill(0);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: ALPHA_SCREEN_W as u32, height: ALPHA_SCREEN_H as u32, rgba: &self.fb }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.board.cpu_speed_percent = config.cpu_speed_percent.clamp(50, 400);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"A68I", 1, |io, _| {
            self.maincpu.state(io);
            self.soundcpu.state(io);
            self.board.work_ram.state(io);
            self.board.spriteram.state(io);
            self.board.z80_ram.state(io);
            self.board.paddlema_fc00.state(io);
            self.board.flipscreen.state(io);
            self.board.m68k_irq_mask.state(io);
            self.board.sound_latch.state(io);
            self.board.z80_irq_hold.state(io);
            self.board.z80_nmi_pending.state(io);
            self.board.ym3812.state(io);
            self.board.opl_clk_accum.state(io);
            self.audio_sample_accum.state(io);
            self.mixer.state(io);
        });
    }
}

// ============================================================================
// Driver 3: Alpha 68K-96 N (`alpha68k_n`: Kyros, Super Stingray)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Alpha68kNVariant {
    Kyros,
    SuperStingray,
}

fn decode_sstingry_banks(rom: &[u8]) -> Vec<DecodedGfx> {
    let x_offs = [8 * 8 + 3, 8 * 8 + 2, 8 * 8 + 1, 8 * 8, 3, 2, 1, 0];
    let y_offs = [0, 8, 16, 24, 32, 40, 48, 56];
    let p1 = [4, 0x10000 * 4, 4 + 0x8000 * 8];
    let p2 = [0, 0x28000 * 8, 4 + 0x28000 * 8];
    let p3 = [0, 0x10000 * 8, 4 + 0x10000 * 8];
    vec![
        DecodedGfx::decode(rom, 0x00000, 8, 8, 1024, &p1, &x_offs, &y_offs, 16 * 8),
        DecodedGfx::decode(rom, 0x00000, 8, 8, 1024, &p2, &x_offs, &y_offs, 16 * 8),
        DecodedGfx::decode(rom, 0x10000, 8, 8, 1024, &p1, &x_offs, &y_offs, 16 * 8),
        DecodedGfx::decode(rom, 0x10000, 8, 8, 1024, &p3, &x_offs, &y_offs, 16 * 8),
    ]
}

fn decode_kyros_banks(rom: &[u8]) -> Vec<DecodedGfx> {
    let x_offs = [8 * 8 + 3, 8 * 8 + 2, 8 * 8 + 1, 8 * 8, 3, 2, 1, 0];
    let y_offs = [0, 8, 16, 24, 32, 40, 48, 56];
    let p1 = [4, 0x8000 * 8, 0x8000 * 8 + 4];
    let p2 = [0, 0x10000 * 8, 0x10000 * 8 + 4];
    let mut out = Vec::with_capacity(8);
    for base in [0x00000usize, 0x18000, 0x30000, 0x48000] {
        out.push(DecodedGfx::decode(rom, base, 8, 8, 2048, &p1, &x_offs, &y_offs, 16 * 8));
        out.push(DecodedGfx::decode(rom, base, 8, 8, 2048, &p2, &x_offs, &y_offs, 16 * 8));
    }
    out
}

struct Alpha68kNBoard {
    variant: Alpha68kNVariant,
    main_rom: Arc<Vec<u8>>,
    audio_rom: Arc<Vec<u8>>,
    mcu_rom: Arc<Vec<u8>>,
    gfx_banks: Arc<Vec<DecodedGfx>>,
    color_proms: Arc<Vec<u8>>,
    indirect_palette: Vec<[u8; 4]>,
    clut_palette: Vec<[u8; 4]>,

    shared_ram: Vec<u16>,
    spriteram: Vec<u16>,
    videoram_bgc: u16,
    flipscreen: bool,
    m68k_irq_mask: u8,
    m68k_halted: bool,

    // Kyros MCU simulation state.
    trigstate: u32,
    deposits1: u32,
    deposits2: u32,
    credits: u32,
    coinvalue: u32,
    mcu_data: u8,
    latch: bool,

    // Super Stingray ALPHA-8511 (I8748) interface state.
    alpha8511_addr: u8,
    alpha8511_ctrl: u8,
    alpha8511_read_mode: bool,
    alpha8511_irq: bool,

    // Audio subsystem (Z80 + YM2203 + 2x AY-3-8910 + 8-bit DAC).
    z80_ram: Vec<u8>,
    sound_latch: u8,
    z80_irq_hold: bool,
    ym: Ym2203,
    ay1: Ym2149,
    ay2: Ym2149,
    ay1_addr: u8,
    ay2_addr: u8,
    dac_val: u8,
    dac_dc: DcBlocker,
    ay1_dc: DcBlocker,
    ay2_dc: DcBlocker,
    ym_buf: Vec<i16>,
    ay1_buf: Vec<i16>,
    ay2_buf: Vec<i16>,
    dac_buf: Vec<i16>,
    nmi_accum: u64,
    ym_clk_accum: u64,
    ay_clk_accum: u64,
    mcu_clk_accum: u64,

    // Latched inputs.
    in0: u16,
    in1: u8,
    in2: u8,
    cpu_speed_percent: u32,
}

impl Alpha68kNBoard {
    fn reset(&mut self) {
        self.shared_ram.fill(0);
        self.spriteram.fill(0);
        self.videoram_bgc = 0;
        self.flipscreen = false;
        self.m68k_irq_mask = 0;
        self.m68k_halted = false;
        self.trigstate = 0;
        self.deposits1 = 0;
        self.deposits2 = 0;
        self.credits = 0;
        self.coinvalue = 0;
        self.mcu_data = 0;
        self.latch = false;
        self.alpha8511_addr = 0;
        self.alpha8511_ctrl = 0;
        self.alpha8511_read_mode = false;
        self.alpha8511_irq = false;
        self.z80_ram.fill(0);
        self.sound_latch = 0;
        self.z80_irq_hold = false;
        self.ym.reset();
        self.ay1 = Ym2149::ay38910();
        self.ay2 = Ym2149::ay38910();
        self.ay1_addr = 0;
        self.ay2_addr = 0;
        self.dac_val = 0x80;
        self.dac_dc.reset();
        self.ay1_dc.reset();
        self.ay2_dc.reset();
        self.nmi_accum = 0;
        self.ym_clk_accum = 0;
        self.ay_clk_accum = 0;
        self.mcu_clk_accum = 0;
    }

    fn latch_inputs(&mut self, input: &FrameInput) {
        let p1 = pad_with_left_stick(input.pads[0], input.axes[0]);
        let p2 = pad_with_left_stick(input.pads[1], input.axes[1]);
        self.in0 = u16::from(encode_alpha_n_player_active_high(p1))
            | (u16::from(encode_alpha_n_player_active_high(p2)) << 8);

        let default_dsw = match self.variant {
            Alpha68kNVariant::SuperStingray => 0x01,
            Alpha68kNVariant::Kyros => 0x8E,
        };
        self.in1 = if input.dip_a != 0 { input.dip_a } else { default_dsw };

        let mut coin = 0x03u8;
        if input.pads[0].has(ArcadePad::COIN) {
            coin &= !0x01;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            coin &= !0x02;
        }
        self.in2 = coin;
    }

    fn kyros_trigger_r(&mut self, offset: usize) -> u16 {
        const COINAGE1: [[u32; 2]; 8] =
            [[1, 1], [1, 5], [1, 3], [2, 3], [1, 2], [1, 6], [1, 4], [3, 2]];
        const COINAGE2: [[u32; 2]; 8] =
            [[1, 1], [5, 1], [3, 1], [7, 1], [2, 1], [6, 1], [4, 1], [8, 1]];

        if offset >= self.shared_ram.len() {
            return 0;
        }
        let source = self.shared_ram[offset];
        match offset {
            0x22 => {
                self.shared_ram[0x22] = (source & 0xFF00) | ((self.credits & 0xFF) as u16);
            }
            0x29 => {
                self.trigstate = self.trigstate.wrapping_add(1);
                if (self.in2 & 0x03) == 0x03 {
                    self.latch = false;
                }
                if (self.in2 & 0x01) == 0 && !self.latch {
                    self.shared_ram[0x29] = (source & 0xFF00) | 0x22;
                    self.shared_ram[0x22] = source & 0xFF00;
                    self.latch = true;
                    self.coinvalue = u32::from((!self.in1 >> 1) & 7);
                    self.deposits1 += 1;
                    let idx = (self.coinvalue as usize) & 7;
                    if self.deposits1 == COINAGE1[idx][0] {
                        self.credits = COINAGE1[idx][1];
                        self.deposits1 = 0;
                    } else {
                        self.credits = 0;
                    }
                } else if (self.in2 & 0x02) == 0 && !self.latch {
                    self.shared_ram[0x29] = (source & 0xFF00) | 0x22;
                    self.shared_ram[0x22] = source & 0xFF00;
                    self.latch = true;
                    self.coinvalue = u32::from((!self.in1 >> 1) & 7);
                    self.deposits2 += 1;
                    let idx = (self.coinvalue as usize) & 7;
                    if self.deposits2 == COINAGE2[idx][0] {
                        self.credits = COINAGE2[idx][1];
                        self.deposits2 = 0;
                    } else {
                        self.credits = 0;
                    }
                } else {
                    self.shared_ram[0x29] = source & 0xFF00;
                }
            }
            0xFF => {
                self.shared_ram[0xFF] = (source & 0xFF00) | 0x0012;
            }
            _ => {}
        }
        0
    }

    fn alpha8511_command(&mut self, offset: u8, data: u8, is_read: bool) {
        self.mcu_data = data;
        self.alpha8511_addr = offset;
        self.alpha8511_read_mode = is_read;
        if (self.alpha8511_ctrl & 0x10) != 0 {
            self.alpha8511_irq = true;
            self.m68k_halted = true;
        }
    }

    fn alpha8511_control_w(&mut self, data: u8) {
        if (data & 0x10) == 0 {
            self.alpha8511_irq = false;
            self.m68k_halted = false;
        }
        if (data & 0x20) != 0 {
            self.m68k_irq_mask |= 1u8 << 2;
        }
        if (data & 0x40) == 0 {
            let idx = usize::from(self.alpha8511_addr);
            if idx < self.shared_ram.len() {
                self.shared_ram[idx] = (self.shared_ram[idx] & 0xFF00) | u16::from(self.mcu_data);
            }
        }
        self.flipscreen = (data & 0x80) == 0;
        self.alpha8511_ctrl = data;
    }

    fn draw_sprites(&self, fb: &mut [u8], c: usize, d: usize) {
        let is_ss = self.variant == Alpha68kNVariant::SuperStingray;
        let transchar: u16 = if is_ss { 0x40 } else { 0x20 };

        let mut offs = 0usize;
        while offs < 0x400 {
            let val = self.spriteram[offs + c];
            let mut mx = i32::from(val & 0xFF);
            let mut my = (-i32::from(val >> 8)) & 0xFF;

            if is_ss && mx > 0xF8 {
                mx -= 0x100;
            }
            if self.flipscreen {
                my = 249 - my;
            }

            for i in 0..32usize {
                let data = self.spriteram[offs + d + i];
                if data != transchar {
                    let mut bank = usize::from((data >> 10) & 3);
                    let mut tile = usize::from(data & 0x3FF);
                    let color = if is_ss {
                        usize::from(((data >> 7) & 0x18) | ((data >> 13) & 7))
                    } else {
                        let cp_idx = usize::from(
                            ((data >> 1) & 0x1000) | (data & 0x0FFC) | ((data >> 14) & 3),
                        );
                        bank += usize::from((data >> 13) & 4);
                        tile += usize::from((data >> 3) & 0x400);
                        usize::from(self.color_proms.get(cp_idx).copied().unwrap_or(0))
                    };
                    if color != 0xFF || !is_ss {
                        let fy = ((data & 0x1000) != 0) ^ self.flipscreen;
                        let fx = self.flipscreen;
                        if let Some(gfx) = self.gfx_banks.get(bank) {
                            let pixels = gfx.tile(tile);
                            blit_tile(
                                fb,
                                ALPHA_SCREEN_W,
                                ALPHA_SCREEN_H,
                                pixels,
                                8,
                                8,
                                mx,
                                my - ALPHA_VIS_Y_OFFSET,
                                &self.clut_palette,
                                (color & 0x1F) * 8,
                                Some(0),
                                fx,
                                fy,
                            );
                        }
                    }
                }
                my = if self.flipscreen { (my - 8) & 0xFF } else { (my + 8) & 0xFF };
            }
            offs += 0x20;
        }
    }

    fn render_frame(&self, fb: &mut [u8]) {
        let bg = self.indirect_palette[usize::from((self.videoram_bgc & 0xFF) as u8)];
        fill_fb(fb, bg);
        self.draw_sprites(fb, 2, 0x0800);
        self.draw_sprites(fb, 3, 0x0C00);
        self.draw_sprites(fb, 1, 0x0400);
    }
}

struct Alpha68kNM68kBus<'a>(&'a mut Alpha68kNBoard);

impl M68kBus for Alpha68kNM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        match a {
            0x000000..=0x01FFFF => self.0.main_rom.get(a as usize).copied().unwrap_or(0xFF),
            0x020000..=0x020FFF => {
                let w = self.0.shared_ram[((a - 0x020000) >> 1) as usize];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x040000..=0x041FFF => {
                let w = self.0.spriteram[((a - 0x040000) >> 1) as usize];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x060000 => (self.0.videoram_bgc >> 8) as u8,
            0x060001 => self.0.videoram_bgc as u8,
            0x080000..=0x0801FF => {
                let w_off = ((a - 0x080000) >> 1) as usize;
                match self.0.variant {
                    Alpha68kNVariant::Kyros => {
                        let _ = self.0.kyros_trigger_r(w_off);
                        0
                    }
                    Alpha68kNVariant::SuperStingray => {
                        if (a & 1) == 1 {
                            self.0.alpha8511_command(w_off as u8, 0xFF, true);
                        }
                        0
                    }
                }
            }
            0x0C0000 => (self.0.in0 >> 8) as u8,
            0x0C0001 => self.0.in0 as u8,
            0x0E0000 => self.0.in1,
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0xFF_FFFE;
        match a {
            0x000000..=0x01FFFE => {
                let i = a as usize;
                u16::from_be_bytes([self.0.main_rom[i], self.0.main_rom[i + 1]])
            }
            0x020000..=0x020FFE => self.0.shared_ram[((a - 0x020000) >> 1) as usize],
            0x040000..=0x041FFE => self.0.spriteram[((a - 0x040000) >> 1) as usize],
            0x060000 => self.0.videoram_bgc,
            0x080000..=0x0801FE => {
                let w_off = ((a - 0x080000) >> 1) as usize;
                match self.0.variant {
                    Alpha68kNVariant::Kyros => self.0.kyros_trigger_r(w_off),
                    Alpha68kNVariant::SuperStingray => {
                        self.0.alpha8511_command(w_off as u8, 0xFF, true);
                        0
                    }
                }
            }
            0x0C0000 => self.0.in0,
            0x0E0000 => (u16::from(self.0.in1) << 8) | 0xFF,
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0xFF_FFFF;
        match a {
            0x020000..=0x020FFF => {
                let w = ((a - 0x020000) >> 1) as usize;
                let cur = self.0.shared_ram[w];
                self.0.shared_ram[w] = if (a & 1) == 0 {
                    (cur & 0x00FF) | (u16::from(val) << 8)
                } else {
                    (cur & 0xFF00) | u16::from(val)
                };
            }
            0x040000..=0x041FFF => {
                let w = ((a - 0x040000) >> 1) as usize;
                let cur = self.0.spriteram[w];
                self.0.spriteram[w] = if (a & 1) == 0 {
                    (cur & 0x00FF) | (u16::from(val) << 8)
                } else {
                    (cur & 0xFF00) | u16::from(val)
                };
            }
            0x060000 => {
                self.0.videoram_bgc = (self.0.videoram_bgc & 0x00FF) | (u16::from(val) << 8)
            }
            0x060001 => self.0.videoram_bgc = (self.0.videoram_bgc & 0xFF00) | u16::from(val),
            0x080000..=0x0801FF if (a & 1) == 1 => {
                let w_off = ((a - 0x080000) >> 1) as usize;
                match self.0.variant {
                    Alpha68kNVariant::Kyros => {
                        if w_off == 0x2D {
                            self.0.flipscreen = (val & 1) != 0;
                        }
                    }
                    Alpha68kNVariant::SuperStingray => {
                        self.0.alpha8511_command(w_off as u8, val, false);
                    }
                }
            }
            0x0E0000 => {
                self.0.sound_latch = val;
            }
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0xFF_FFFE;
        match a {
            0x020000..=0x020FFE => self.0.shared_ram[((a - 0x020000) >> 1) as usize] = val,
            0x040000..=0x041FFE => self.0.spriteram[((a - 0x040000) >> 1) as usize] = val,
            0x060000 => self.0.videoram_bgc = val,
            0x080000..=0x0801FE => {
                let w_off = ((a - 0x080000) >> 1) as usize;
                match self.0.variant {
                    Alpha68kNVariant::Kyros => {
                        if w_off == 0x2D {
                            self.0.flipscreen = (val & 1) != 0;
                        }
                    }
                    Alpha68kNVariant::SuperStingray => {
                        self.0.alpha8511_command(w_off as u8, val as u8, false);
                    }
                }
            }
            0x0E0000 => {
                self.0.sound_latch = (val >> 8) as u8;
            }
            _ => {}
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.m68k_irq_mask == 0 { 0 } else { 7 - self.0.m68k_irq_mask.leading_zeros() as u8 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.m68k_irq_mask != 0 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.0.m68k_irq_mask &= !(1u8 << level);
        None
    }

    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }
}

struct Alpha8511Bus<'a>(&'a mut Alpha68kNBoard);

impl Mcs48Bus for Alpha8511Bus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.0.mcu_rom.get(usize::from(address & 0x3FF)).copied().unwrap_or(0)
    }

    fn input(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        match port {
            1 => self.0.alpha8511_addr & latch,
            2 => (if self.0.alpha8511_read_mode { 0xFF } else { 0xF7 }) & latch,
            _ => latch,
        }
    }

    fn output(&mut self, port: u8, value: u8, _at: u64) {
        if port == 2 {
            self.0.alpha8511_control_w(value);
        }
    }

    fn bus_input(&mut self, _at: u64) -> u8 {
        self.0.mcu_data
    }

    fn bus_output(&mut self, value: u8, _at: u64) {
        self.0.mcu_data = value;
    }

    fn t0(&mut self, _at: u64) -> bool {
        (self.0.in2 & 0x01) != 0
    }

    fn t1(&mut self, _at: u64) -> bool {
        (self.0.in2 & 0x02) != 0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.alpha8511_irq
    }
}

struct Alpha68kNZ80Bus<'a>(&'a mut Alpha68kNBoard);

impl Z80Bus for Alpha68kNZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match self.0.variant {
            Alpha68kNVariant::Kyros => match address {
                0x0000..=0xBFFF => {
                    self.0.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0xC000..=0xC7FF => self.0.z80_ram[usize::from(address & 0x07FF)],
                0xE000 => self.0.sound_latch,
                _ => 0xFF,
            },
            Alpha68kNVariant::SuperStingray => match address {
                0x0000..=0x7FFF => {
                    self.0.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0x8000..=0x87FF => self.0.z80_ram[usize::from(address & 0x07FF)],
                0xC100 => self.0.sound_latch,
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match self.0.variant {
            Alpha68kNVariant::Kyros => match address {
                0xC000..=0xC7FF => self.0.z80_ram[usize::from(address & 0x07FF)] = value,
                0xE002 => self.0.sound_latch = 0,
                0xE004 => self.0.dac_val = value,
                _ => {}
            },
            Alpha68kNVariant::SuperStingray => match address {
                0x8000..=0x87FF => self.0.z80_ram[usize::from(address & 0x07FF)] = value,
                0xC102 => self.0.sound_latch = 0,
                0xC104 => self.0.dac_val = value,
                _ => {}
            },
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x10 => self.0.ym.write_address(value),
            0x11 => self.0.ym.write_data(value),
            0x80 => self.0.ay1.write(self.0.ay1_addr, value),
            0x81 => self.0.ay1_addr = value & 0x0F,
            0x90 => self.0.ay2.write(self.0.ay2_addr, value),
            0x91 => self.0.ay2_addr = value & 0x0F,
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.z80_irq_hold
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.z80_irq_hold = false;
        0xFF
    }
}

struct Alpha68kNDriver {
    desc: &'static RomSetDesc,
    maincpu: M68kCpu,
    soundcpu: Z80Cpu,
    alpha8511: Mcs48Cpu,
    board: Alpha68kNBoard,
    fb: Vec<u8>,
    mixer: AudioMixer,
    audio_sample_accum: u64,
}

fn create_alpha68k_n_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let variant = if rom_set.desc.shortname == "sstingry" {
        Alpha68kNVariant::SuperStingray
    } else {
        Alpha68kNVariant::Kyros
    };

    let mut main_rom = if let Some(raw) = rom_set.region("maincpu_raw") {
        unpack_kyros_rom(raw)
    } else {
        rom_set.require_region("maincpu")?.to_vec()
    };
    if main_rom.len() < 0x20000 {
        main_rom.resize(0x20000, 0xFF);
    }
    let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
    let mcu_rom = rom_set.region("alpha8511").map_or_else(|| vec![0; 0x400], |s| s.to_vec());
    let sprites_raw = rom_set.require_region("sprites")?;
    let gfx_banks = match variant {
        Alpha68kNVariant::SuperStingray => decode_sstingry_banks(sprites_raw),
        Alpha68kNVariant::Kyros => decode_kyros_banks(sprites_raw),
    };
    let color_proms = rom_set.region("color_proms").map_or_else(Vec::new, |s| s.to_vec());
    let proms = rom_set.require_region("proms")?;
    let clut_proms = rom_set.require_region("clut_proms")?;
    let (indirect_palette, clut_palette) = build_prom_clut_palette(proms, clut_proms);

    let mut board = Alpha68kNBoard {
        variant,
        main_rom: Arc::new(main_rom),
        audio_rom: Arc::new(audio_rom),
        mcu_rom: Arc::new(mcu_rom),
        gfx_banks: Arc::new(gfx_banks),
        color_proms: Arc::new(color_proms),
        indirect_palette,
        clut_palette,
        shared_ram: vec![0; 0x800],
        spriteram: vec![0; 0x1000],
        videoram_bgc: 0,
        flipscreen: false,
        m68k_irq_mask: 0,
        m68k_halted: false,
        trigstate: 0,
        deposits1: 0,
        deposits2: 0,
        credits: 0,
        coinvalue: 0,
        mcu_data: 0,
        latch: false,
        alpha8511_addr: 0,
        alpha8511_ctrl: 0,
        alpha8511_read_mode: false,
        alpha8511_irq: false,
        z80_ram: vec![0; 0x800],
        sound_latch: 0,
        z80_irq_hold: false,
        ym: Ym2203::new(),
        ay1: Ym2149::ay38910(),
        ay2: Ym2149::ay38910(),
        ay1_addr: 0,
        ay2_addr: 0,
        dac_val: 0x80,
        dac_dc: DcBlocker::default(),
        ay1_dc: DcBlocker::default(),
        ay2_dc: DcBlocker::default(),
        ym_buf: Vec::with_capacity(1024),
        ay1_buf: Vec::with_capacity(1200),
        ay2_buf: Vec::with_capacity(1200),
        dac_buf: Vec::with_capacity(1200),
        nmi_accum: 0,
        ym_clk_accum: 0,
        ay_clk_accum: 0,
        mcu_clk_accum: 0,
        in0: 0,
        in1: 0,
        in2: 0x03,
        cpu_speed_percent: config.cpu_speed_percent.clamp(50, 400),
    };

    let mut maincpu = M68kCpu::new();
    let mut mbus = Alpha68kNM68kBus(&mut board);
    maincpu.reset(&mut mbus);
    let mut soundcpu = crate::z80::power_on();
    soundcpu.reset();
    let mut alpha8511 = Mcs48Cpu::new(Mcs48Model::I8048);
    alpha8511.reset();

    Ok(Box::new(Alpha68kNDriver {
        desc: rom_set.desc,
        maincpu,
        soundcpu,
        alpha8511,
        board,
        fb: vec![0; ALPHA_SCREEN_W * ALPHA_SCREEN_H * 4],
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        audio_sample_accum: 0,
    }))
}

impl ArcadeDriver for Alpha68kNDriver {
    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.shared_ram)
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.board.variant {
            Alpha68kNVariant::Kyros => {
                "Alpha 68K-96 N (MC68000 6 MHz + Z80 4 MHz + YM2203 + 2x AY-3-8910 + DAC)".to_owned()
            }
            Alpha68kNVariant::SuperStingray => {
                "Alpha 68K-96 N (MC68000 6 MHz + I8748 MCU + Z80 3.58 MHz + YM2203 + 2x AY-3-8910 + DAC)"
                    .to_owned()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.latch_inputs(input);

        let m68k_per_line = (384 * u64::from(self.board.cpu_speed_percent)) / 100;
        let z80_clock: u64 = match self.board.variant {
            Alpha68kNVariant::Kyros => 4_000_000,
            Alpha68kNVariant::SuperStingray => 3_579_545,
        };
        let z80_per_line: u64 = match self.board.variant {
            Alpha68kNVariant::Kyros => 256,
            Alpha68kNVariant::SuperStingray => 229,
        };

        self.board.ym_buf.clear();
        self.board.ay1_buf.clear();
        self.board.ay2_buf.clear();
        self.board.dac_buf.clear();

        // The frame starts at VBLANK (line 240) with its interrupts; none at power on. Kyros's
        // MCU interrupt is a 60 Hz timer from power on (MAME `alpha68k_n.cpp` `set_periodic_int`).
        let first = self.maincpu.cycles() < m68k_per_line * ALPHA_VTOTAL as u64;
        for i in 0..ALPHA_VTOTAL {
            if i == 0 && !first {
                self.board.m68k_irq_mask |= 1u8 << 1;
                self.maincpu.invalidate_irq_cache();
                self.board.z80_irq_hold = true;
            }
            let now = self.maincpu.cycles();
            if self.board.variant == Alpha68kNVariant::Kyros
                && (now + m68k_per_line) / 100_000 > now / 100_000
            {
                self.board.m68k_irq_mask |= 1u8 << 2;
                self.maincpu.invalidate_irq_cache();
            }

            // 1. Step M68000 + ALPHA-8511 (for Super Stingray).
            if self.board.variant == Alpha68kNVariant::SuperStingray {
                let m68k_end = self.maincpu.cycles() + m68k_per_line;
                // Interleave M68k (6 MHz) and ALPHA-8511 I8748 (9.263750 MHz / 15 = 617.583 kHz)
                // in cycle-proportional lockstep so HALT handshakes and the MCU's post-unhalt
                // epilogue (re-arming P2.4 before the 68k's follow-up $080045 read) stay in sync.
                while self.maincpu.cycles() < m68k_end {
                    let m_before = self.maincpu.cycles();
                    if !self.board.m68k_halted {
                        let mut mbus = Alpha68kNM68kBus(&mut self.board);
                        let _ = self.maincpu.step(&mut mbus);
                        let m_delta = self.maincpu.cycles().saturating_sub(m_before).max(4);
                        self.board.mcu_clk_accum += m_delta * 9_263_750;
                        let mcu_step_cycles = self.board.mcu_clk_accum / (6_000_000 * 15);
                        self.board.mcu_clk_accum %= 6_000_000 * 15;
                        if mcu_step_cycles > 0 {
                            let mcu_target = self.alpha8511.cycles() + mcu_step_cycles;
                            let mut abus = Alpha8511Bus(&mut self.board);
                            self.alpha8511.run(&mut abus, mcu_target);
                            if self.board.m68k_irq_mask != 0 {
                                self.maincpu.invalidate_irq_cache();
                            }
                        }
                    } else {
                        // Run MCU until it clears M68k halt (bounded to avoid infinite loop).
                        let mut ran = 0u32;
                        let mcu_before = self.alpha8511.cycles();
                        while self.board.m68k_halted && ran < 256 {
                            let mut abus = Alpha8511Bus(&mut self.board);
                            let _ = self.alpha8511.step(&mut abus);
                            ran += 1;
                        }
                        let mcu_delta = self.alpha8511.cycles().saturating_sub(mcu_before).max(1);
                        let m68k_equiv = (mcu_delta * (6_000_000 * 15)) / 9_263_750;
                        let new_m68k = (m_before + m68k_equiv.max(1)).min(m68k_end);
                        self.maincpu.set_cycles(new_m68k);
                        if self.board.m68k_irq_mask != 0 {
                            self.maincpu.invalidate_irq_cache();
                        }
                        if self.board.m68k_halted {
                            self.maincpu.set_cycles(m68k_end);
                            break;
                        }
                    }
                }
            } else {
                let m68k_end = self.maincpu.cycles() + m68k_per_line;
                let mut mbus = Alpha68kNM68kBus(&mut self.board);
                self.maincpu.run(&mut mbus, m68k_end);
            }

            // 2. Step Z80 + YM2203 + 2x AY-3-8910 + DAC (4 sub-slices per scanline).
            let sub_z80 = z80_per_line / 4;
            for s_idx in 0..4usize {
                let step_z = if s_idx == 3 { z80_per_line - sub_z80 * 3 } else { sub_z80 };
                self.board.nmi_accum += 4_000 * step_z;
                if self.board.nmi_accum >= z80_clock {
                    self.board.nmi_accum -= z80_clock;
                    self.soundcpu.nmi();
                }

                let z_target = self.soundcpu.cycles() + step_z;
                {
                    let mut zbus = Alpha68kNZ80Bus(&mut self.board);
                    self.soundcpu.run(&mut zbus, z_target);
                }

                // YM2203 & AY-3-8910 all clocked at 2 MHz (128 clocks per scanline = 32 per sub-slice).
                self.board.ym_clk_accum += 32;
                let ym_step = u64::from(self.board.ym.clocks_per_sample());
                while self.board.ym_clk_accum >= ym_step {
                    self.board.ym_clk_accum -= ym_step;
                    if render_audio {
                        let s = half(
                            self.board
                                .ym
                                .step_sample_mixed(route(0.30, YM2203_FM), route(0.30, YM2203_SSG)),
                        );
                        self.board.ym_buf.push(s);
                    } else {
                        self.board.ym.step_timers_only(1);
                    }
                }

                self.board.ay_clk_accum += 32;
                while self.board.ay_clk_accum >= 32 {
                    self.board.ay_clk_accum -= 32;
                    self.board.ay1.clock_many(32);
                    self.board.ay2.clock_many(32);
                    if render_audio {
                        let a1 =
                            self.board.ay1_dc.process((self.board.ay1.output() * 10_000.0) as i32);
                        let a2 =
                            self.board.ay2_dc.process((self.board.ay2.output() * 10_000.0) as i32);
                        let d =
                            self.board.dac_dc.process((i32::from(self.board.dac_val) - 128) * 256);
                        self.board.ay1_buf.push(a1);
                        self.board.ay2_buf.push(a2);
                        self.board.dac_buf.push(d);
                    }
                }
            }
        }

        self.audio_sample_accum += u64::from(DEFAULT_SAMPLE_RATE) * ALPHA_FRAME_PIXELS;
        let out_frames = (self.audio_sample_accum / 6_000_000) as usize;
        self.audio_sample_accum %= 6_000_000;

        if render_audio {
            self.mixer.begin_frame(out_frames);
            // MAME route balance: ym=0.30, ay1=0.30, ay2=0.45..0.60, dac=0.50.
            self.mixer.mix_resampled_mono(&self.board.ym_buf, DOUBLE);
            self.mixer.mix_resampled_mono(&self.board.ay1_buf, route(0.30, ssg(10_000.0)));
            let ay2 = match self.board.variant {
                Alpha68kNVariant::SuperStingray => 0.45,
                _ => 0.60,
            };
            self.mixer.mix_resampled_mono(&self.board.ay2_buf, route(ay2, ssg(10_000.0)));
            self.mixer.mix_resampled_mono(&self.board.dac_buf, route(0.50, DAC));
            self.mixer.finish_frame(false);
        }
        if render_video {
            self.board.render_frame(&mut self.fb);
        }
    }

    fn reset(&mut self) {
        self.board.reset();
        let mut mbus = Alpha68kNM68kBus(&mut self.board);
        self.maincpu.reset(&mut mbus);
        self.soundcpu.reset();
        self.alpha8511.reset();
        self.mixer.reset();
        self.audio_sample_accum = 0;
        self.fb.fill(0);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: ALPHA_SCREEN_W as u32, height: ALPHA_SCREEN_H as u32, rgba: &self.fb }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.board.cpu_speed_percent = config.cpu_speed_percent.clamp(50, 400);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"A68N", 1, |io, _| {
            self.maincpu.state(io);
            self.soundcpu.state(io);
            self.alpha8511.state(io);
            self.board.shared_ram.state(io);
            self.board.spriteram.state(io);
            self.board.videoram_bgc.state(io);
            self.board.flipscreen.state(io);
            self.board.m68k_irq_mask.state(io);
            self.board.m68k_halted.state(io);
            self.board.trigstate.state(io);
            self.board.deposits1.state(io);
            self.board.deposits2.state(io);
            self.board.credits.state(io);
            self.board.coinvalue.state(io);
            self.board.mcu_data.state(io);
            self.board.latch.state(io);
            self.board.alpha8511_addr.state(io);
            self.board.alpha8511_ctrl.state(io);
            self.board.alpha8511_read_mode.state(io);
            self.board.alpha8511_irq.state(io);
            self.board.z80_ram.state(io);
            self.board.sound_latch.state(io);
            self.board.z80_irq_hold.state(io);
            self.board.ym.state(io);
            self.board.ay1.state(io);
            self.board.ay2.state(io);
            self.board.ay1_addr.state(io);
            self.board.ay2_addr.state(io);
            self.board.dac_val.state(io);
            self.board.dac_dc.state(io);
            self.board.ay1_dc.state(io);
            self.board.ay2_dc.state(io);
            self.board.nmi_accum.state(io);
            self.board.ym_clk_accum.state(io);
            self.board.ay_clk_accum.state(io);
            self.board.mcu_clk_accum.state(io);
            self.audio_sample_accum.state(io);
            self.mixer.state(io);
        });
    }
}

// ============================================================================
// Driver 4: Meijinsen (`meijinsn`)
// ============================================================================

struct MeijinsnBoard {
    main_rom: Arc<Vec<u8>>,
    audio_rom: Arc<Vec<u8>>,
    palette: Vec<[u8; 4]>,

    videoram: Vec<u16>,
    work_ram: Vec<u16>, // 0x180000..=0x181FFF (4096 words; shared_ram = 0x700..0x800)
    m68k_irq_mask: u8,

    // MCU simulation state.
    deposits1: u8,
    deposits2: u8,
    credits: u8,
    coinvalue: u8,
    mcu_latch: u8,

    // Sound subsystem (Z80 @ 4 MHz + AY-3-8910 @ 2 MHz + 6-bit R2R DAC).
    z80_ram: Vec<u8>,
    sound_latch: u8,
    z80_irq_hold: bool,
    ay: Ym2149,
    ay_addr: u8,
    dac_val: u8,
    ay_dc: DcBlocker,
    dac_dc: DcBlocker,
    ay_buf: Vec<i16>,
    dac_buf: Vec<i16>,
    z80_irq_accum: u64,

    // Latched inputs.
    p1: u16,
    p2: u16,
    dsw: u8,
    coins: u8,
    cpu_speed_percent: u32,
}

impl MeijinsnBoard {
    fn reset(&mut self) {
        self.videoram.fill(0);
        self.work_ram.fill(0);
        self.m68k_irq_mask = 0;
        self.deposits1 = 0;
        self.deposits2 = 0;
        self.credits = 0;
        self.coinvalue = 0;
        self.mcu_latch = 0;
        self.z80_ram.fill(0);
        self.sound_latch = 0;
        self.z80_irq_hold = false;
        self.ay = Ym2149::ay38910();
        self.ay_addr = 0;
        self.dac_val = 0x20;
        self.ay_dc.reset();
        self.dac_dc.reset();
        self.z80_irq_accum = 0;
    }

    fn latch_inputs(&mut self, input: &FrameInput) {
        let p1_pad = pad_with_left_stick(input.pads[0], input.axes[0]);
        let p2_pad = pad_with_left_stick(input.pads[1], input.axes[1]);

        let mut p1 = 0u16;
        if p1_pad.has(ArcadePad::UP) {
            p1 |= 0x0001;
        }
        if p1_pad.has(ArcadePad::DOWN) {
            p1 |= 0x0002;
        }
        if p1_pad.has(ArcadePad::RIGHT) {
            p1 |= 0x0004;
        }
        if p1_pad.has(ArcadePad::LEFT) {
            p1 |= 0x0008;
        }
        if p1_pad.has(ArcadePad::BTN1) {
            p1 |= 0x0010;
        }
        if p1_pad.has(ArcadePad::BTN2) {
            p1 |= 0x0020;
        }
        if input.pads[0].has(ArcadePad::START) {
            p1 |= 0x0100;
        }
        if input.pads[1].has(ArcadePad::START) {
            p1 |= 0x0200;
        }
        if input.service_active || input.pads[0].has(ArcadePad::SERVICE) {
            p1 |= 0x8000;
        }
        self.p1 = p1;

        let mut p2 = 0u16;
        if p2_pad.has(ArcadePad::UP) {
            p2 |= 0x0100;
        }
        if p2_pad.has(ArcadePad::DOWN) {
            p2 |= 0x0200;
        }
        if p2_pad.has(ArcadePad::RIGHT) {
            p2 |= 0x0400;
        }
        if p2_pad.has(ArcadePad::LEFT) {
            p2 |= 0x0800;
        }
        if p2_pad.has(ArcadePad::BTN1) {
            p2 |= 0x1000;
        }
        if p2_pad.has(ArcadePad::BTN2) {
            p2 |= 0x2000;
        }
        self.p2 = p2;

        self.dsw = if input.dip_a != 0 { input.dip_a } else { 0x08 };
        let mut c = 0x03u8;
        if input.pads[0].has(ArcadePad::COIN) {
            c &= !0x01;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            c &= !0x02;
        }
        self.coins = c;
    }

    fn alpha_mcu_r(&mut self, offset: usize) -> u16 {
        const COINAGE1: [[u8; 2]; 2] = [[1, 1], [1, 2]];
        const COINAGE2: [[u8; 2]; 2] = [[1, 5], [2, 1]];

        if offset >= 0x100 {
            return 0;
        }
        let base = 0x700usize;
        let source = self.work_ram[base + offset];
        match offset {
            0x00 => {
                self.work_ram[base] = (source & 0xFF00) | u16::from(self.dsw);
            }
            0x22 => {
                self.work_ram[base + 0x22] = (source & 0xFF00) | u16::from(self.credits);
            }
            0x29 => {
                self.credits = 0;
                if (self.coins & 0x03) == 0x03 {
                    self.mcu_latch = 0;
                }
                if (self.coins & 0x01) == 0 && self.mcu_latch == 0 {
                    self.work_ram[base + 0x29] = (source & 0xFF00) | 0x22;
                    self.work_ram[base + 0x22] = source & 0xFF00;
                    self.mcu_latch = 1;
                    self.coinvalue = (!self.dsw >> 3) & 1;
                    self.deposits1 += 1;
                    let idx = usize::from(self.coinvalue & 1);
                    if self.deposits1 == COINAGE1[idx][0] {
                        self.credits = COINAGE1[idx][1];
                        self.deposits1 = 0;
                    }
                } else if (self.coins & 0x02) == 0 && self.mcu_latch == 0 {
                    self.work_ram[base + 0x29] = (source & 0xFF00) | 0x22;
                    self.work_ram[base + 0x22] = source & 0xFF00;
                    self.mcu_latch = 1;
                    self.coinvalue = (!self.dsw >> 3) & 1;
                    self.deposits2 += 1;
                    let idx = usize::from(self.coinvalue & 1);
                    if self.deposits2 == COINAGE2[idx][0] {
                        self.credits = COINAGE2[idx][1];
                        self.deposits2 = 0;
                    }
                } else {
                    self.work_ram[base + 0x29] = (source & 0xFF00) | 0x22;
                }
            }
            _ => {}
        }
        0
    }

    fn render_frame(&self, fb: &mut [u8]) {
        for offs in 0..0x4000usize {
            let sx = offs >> 8;
            let sy = offs & 0xFF;
            if !(16..240).contains(&sy) {
                continue;
            }
            let w = self.videoram[offs];
            let data1 = (w >> 8) as u8;
            let data2 = w as u8;
            let dst_y = sy - 16;
            for x in 0..4usize {
                let px = sx * 4 + (3 - x);
                if !(12..=243).contains(&px) {
                    continue;
                }
                let color = ((data1 >> x) & 1) | (((data1 >> (x + 4)) & 1) << 1);
                let data = ((data2 >> x) & 1) | (((data2 >> (x + 4)) & 1) << 1);
                let pen = usize::from(color * 4 + data);
                let rgba = self.palette.get(pen).copied().unwrap_or([0, 0, 0, 0xFF]);
                let dst = (dst_y * MEIJINSN_SCREEN_W + (px - 12)) * 4;
                fb[dst..dst + 4].copy_from_slice(&rgba);
            }
        }
    }
}

struct MeijinsnM68kBus<'a>(&'a mut MeijinsnBoard);

impl M68kBus for MeijinsnM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        match a {
            0x000000..=0x03FFFF => self.0.main_rom.get(a as usize).copied().unwrap_or(0xFF),
            0x080E00..=0x080FFF => {
                let _ = self.0.alpha_mcu_r(((a - 0x080E00) >> 1) as usize);
                0
            }
            0x100000..=0x107FFF => {
                let w = self.0.videoram[((a - 0x100000) >> 1) as usize];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x180000..=0x181FFF => {
                let w = self.0.work_ram[((a - 0x180000) >> 1) as usize];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x1A0000 => (self.0.p1 >> 8) as u8,
            0x1A0001 => self.0.p1 as u8,
            0x1C0000 => (self.0.p2 >> 8) as u8,
            0x1C0001 => self.0.p2 as u8,
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0xFF_FFFE;
        match a {
            0x000000..=0x03FFFE => {
                let i = a as usize;
                u16::from_be_bytes([self.0.main_rom[i], self.0.main_rom[i + 1]])
            }
            0x080E00..=0x080FFE => self.0.alpha_mcu_r(((a - 0x080E00) >> 1) as usize),
            0x100000..=0x107FFE => self.0.videoram[((a - 0x100000) >> 1) as usize],
            0x180000..=0x181FFE => self.0.work_ram[((a - 0x180000) >> 1) as usize],
            0x1A0000 => self.0.p1,
            0x1C0000 => self.0.p2,
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0xFF_FFFF;
        match a {
            0x100000..=0x107FFF => {
                let w = ((a - 0x100000) >> 1) as usize;
                let cur = self.0.videoram[w];
                self.0.videoram[w] = if (a & 1) == 0 {
                    (cur & 0x00FF) | (u16::from(val) << 8)
                } else {
                    (cur & 0xFF00) | u16::from(val)
                };
            }
            0x180000..=0x181FFF => {
                let w = ((a - 0x180000) >> 1) as usize;
                let cur = self.0.work_ram[w];
                self.0.work_ram[w] = if (a & 1) == 0 {
                    (cur & 0x00FF) | (u16::from(val) << 8)
                } else {
                    (cur & 0xFF00) | u16::from(val)
                };
            }
            0x1A0001 => {
                self.0.sound_latch = val;
            }
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0xFF_FFFE;
        match a {
            0x100000..=0x107FFE => self.0.videoram[((a - 0x100000) >> 1) as usize] = val,
            0x180000..=0x181FFE => self.0.work_ram[((a - 0x180000) >> 1) as usize] = val,
            0x1A0000 => self.0.sound_latch = val as u8,
            _ => {}
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.m68k_irq_mask == 0 { 0 } else { 7 - self.0.m68k_irq_mask.leading_zeros() as u8 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.m68k_irq_mask != 0 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.0.m68k_irq_mask &= !(1u8 << level);
        None
    }

    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }
}

struct MeijinsnZ80Bus<'a>(&'a mut MeijinsnBoard);

impl Z80Bus for MeijinsnZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.0.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.0.z80_ram[usize::from(address & 0x07FF)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if (0x8000..=0x87FF).contains(&address) {
            self.0.z80_ram[usize::from(address & 0x07FF)] = value;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if (port & 0xFF) == 0x01 {
            self.0.ay.set_port_a(self.0.sound_latch);
            self.0.ay.read(self.0.ay_addr)
        } else {
            0xFF
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x00 => self.0.ay_addr = value & 0x0F,
            0x01 => self.0.ay.write(self.0.ay_addr, value),
            0x02 => self.0.sound_latch = 0,
            0x04 => self.0.dac_val = value & 0x3F,
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.z80_irq_hold
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.z80_irq_hold = false;
        0xFF
    }
}

struct MeijinsnDriver {
    desc: &'static RomSetDesc,
    maincpu: M68kCpu,
    soundcpu: Z80Cpu,
    board: MeijinsnBoard,
    fb: Vec<u8>,
    mixer: AudioMixer,
}

fn create_meijinsn_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut main_rom = if let Some(raw) = rom_set.region("maincpu_raw") {
        unpack_meijinsn_rom(raw)
    } else {
        rom_set.require_region("maincpu")?.to_vec()
    };
    if main_rom.len() < 0x40000 {
        main_rom.resize(0x40000, 0xFF);
    }
    let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
    let palette = build_meijinsn_palette(rom_set.require_region("proms")?);

    let mut board = MeijinsnBoard {
        main_rom: Arc::new(main_rom),
        audio_rom: Arc::new(audio_rom),
        palette,
        videoram: vec![0; 0x4000],
        work_ram: vec![0; 0x1000],
        m68k_irq_mask: 0,
        deposits1: 0,
        deposits2: 0,
        credits: 0,
        coinvalue: 0,
        mcu_latch: 0,
        z80_ram: vec![0; 0x800],
        sound_latch: 0,
        z80_irq_hold: false,
        ay: Ym2149::ay38910(),
        ay_addr: 0,
        dac_val: 0x20,
        ay_dc: DcBlocker::default(),
        dac_dc: DcBlocker::default(),
        ay_buf: Vec::with_capacity(1200),
        dac_buf: Vec::with_capacity(1200),
        z80_irq_accum: 0,
        p1: 0,
        p2: 0,
        dsw: 0x08,
        coins: 0x03,
        cpu_speed_percent: config.cpu_speed_percent.clamp(50, 400),
    };

    let mut maincpu = M68kCpu::new();
    let mut mbus = MeijinsnM68kBus(&mut board);
    maincpu.reset(&mut mbus);
    let mut soundcpu = crate::z80::power_on();
    soundcpu.reset();

    Ok(Box::new(MeijinsnDriver {
        desc: rom_set.desc,
        maincpu,
        soundcpu,
        board,
        fb: vec![0; MEIJINSN_SCREEN_W * MEIJINSN_SCREEN_H * 4],
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    }))
}

impl ArcadeDriver for MeijinsnDriver {
    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.work_ram)
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Alpha Denshi / SNK Meijinsen (MC68000 8 MHz + Z80 4 MHz + AY-3-8910 + 6-bit DAC)"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.latch_inputs(input);

        // 256 scanlines at 60 Hz: 8 MHz 68k (~521 cycles/line), 4 MHz Z80 (~260 cycles/line).
        let m68k_per_line = (521 * u64::from(self.board.cpu_speed_percent)) / 100;
        let z80_per_line: u64 = 260;

        self.board.ay_buf.clear();
        self.board.dac_buf.clear();

        for line in 0..256usize {
            if line == 0 {
                self.board.m68k_irq_mask |= 1u8 << 2;
                self.maincpu.invalidate_irq_cache();
            } else if line == 240 {
                self.board.m68k_irq_mask |= 1u8 << 1;
                self.maincpu.invalidate_irq_cache();
            }
            let m68k_end = self.maincpu.cycles() + m68k_per_line;
            {
                let mut mbus = MeijinsnM68kBus(&mut self.board);
                self.maincpu.run(&mut mbus, m68k_end);
            }

            // 4 sub-slices per line (65 Z80 cycles each); Z80 periodic IRQ = 16MHz / 0x800 = 7812.5 Hz (every 512 Z80 cycles).
            for _ in 0..4 {
                self.board.z80_irq_accum += z80_per_line / 4;
                if self.board.z80_irq_accum >= 512 {
                    self.board.z80_irq_accum -= 512;
                    self.board.z80_irq_hold = true;
                }
                let z_end = self.soundcpu.cycles() + (z80_per_line / 4);
                {
                    let mut zbus = MeijinsnZ80Bus(&mut self.board);
                    self.soundcpu.run(&mut zbus, z_end);
                }

                // AY-3-8910 @ 2 MHz = Z80 / 2 -> ~32.5 clocks per sub-slice (32 clocks).
                self.board.ay.clock_many(32);
                if render_audio {
                    let ay_s = self.board.ay_dc.process((self.board.ay.output() * 10_000.0) as i32);
                    let dac_s =
                        self.board.dac_dc.process((i32::from(self.board.dac_val) - 32) * 1024);
                    self.board.ay_buf.push(ay_s);
                    self.board.dac_buf.push(dac_s);
                }
            }
        }

        if render_audio {
            // 60.0 Hz exact -> 44_100 / 60 = 735 stereo samples/frame.
            self.mixer.begin_frame((DEFAULT_SAMPLE_RATE / 60) as usize);
            self.mixer.mix_resampled_mono(&self.board.ay_buf, route(0.25, ssg(10_000.0)));
            self.mixer.mix_resampled_mono(&self.board.dac_buf, route(0.50, DAC));
            self.mixer.finish_frame(false);
        }
        if render_video {
            self.board.render_frame(&mut self.fb);
        }
    }

    fn reset(&mut self) {
        self.board.reset();
        let mut mbus = MeijinsnM68kBus(&mut self.board);
        self.maincpu.reset(&mut mbus);
        self.soundcpu.reset();
        self.mixer.reset();
        self.fb.fill(0);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: MEIJINSN_SCREEN_W as u32,
            height: MEIJINSN_SCREEN_H as u32,
            rgba: &self.fb,
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.board.cpu_speed_percent = config.cpu_speed_percent.clamp(50, 400);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MJNS", 1, |io, _| {
            self.maincpu.state(io);
            self.soundcpu.state(io);
            self.board.videoram.state(io);
            self.board.work_ram.state(io);
            self.board.m68k_irq_mask.state(io);
            self.board.deposits1.state(io);
            self.board.deposits2.state(io);
            self.board.credits.state(io);
            self.board.coinvalue.state(io);
            self.board.mcu_latch.state(io);
            self.board.z80_ram.state(io);
            self.board.sound_latch.state(io);
            self.board.z80_irq_hold.state(io);
            self.board.ay.state(io);
            self.board.ay_addr.state(io);
            self.board.dac_val.state(io);
            self.board.ay_dc.state(io);
            self.board.dac_dc.state(io);
            self.board.z80_irq_accum.state(io);
            self.mixer.state(io);
        });
    }
}

// ============================================================================
// Synthetic Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use cab_rom::{EmptyRomSource, Orientation, build_stored_zip, load_rom_set};
    use forge_state::StateIo;

    use super::*;

    #[test]
    fn alpha68k_manifests_cover_all_27_sets_with_exact_orientations_and_no_orphans() {
        let drvs = drivers();
        assert_eq!(drvs.len(), 4);
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert!(drv_ids.contains(DRIVER_ID_ALPHA68K));
        assert!(drv_ids.contains(DRIVER_ID_ALPHA68K_I));
        assert!(drv_ids.contains(DRIVER_ID_ALPHA68K_N));
        assert!(drv_ids.contains(DRIVER_ID_MEIJINSN));

        let sets = rom_sets();
        assert_eq!(sets.len(), 27);
        let parents = sets.iter().filter(|s| s.parent.is_none()).count();
        assert_eq!(parents, 11);

        let mut seen = HashSet::new();
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate shortname {}", s.shortname);
            assert!(drv_ids.contains(s.driver_id), "unknown driver_id {}", s.driver_id);

            let expected_orient = match s.shortname {
                "goldmedl" | "goldmedla" | "goldmedlb" | "gangwars" | "gangwarsb" | "gangwarsj"
                | "gangwarsu" | "sbasebal" | "sbasebalj" | "meijinsn" | "meijinsna" => {
                    Orientation::Horizontal
                }
                _ => Orientation::Rotate90,
            };
            assert_eq!(
                s.screen.orientation, expected_orient,
                "orientation mismatch for {}",
                s.shortname
            );
        }
        for s in &sets {
            if let Some(p) = s.parent {
                assert!(seen.contains(p), "orphan clone {} -> {}", s.shortname, p);
            }
        }
    }

    #[test]
    fn rotary_stick_supports_both_right_stick_heading_and_l1_r1_steps() {
        let mut rot = RotaryStick::default();
        assert_eq!(rot.pos, 0);

        // Right Stick direct 12-way heading (+X = right, +Y = up).
        rot.update(ArcadePad::default(), 0, 32767); // North / Up
        assert_eq!(rot.pos, 0);
        rot.update(ArcadePad::default(), 32767, 0); // East / Right (90 deg CW -> index 9)
        assert_eq!(rot.pos, 9);
        rot.update(ArcadePad::default(), 0, -32767); // South / Down (180 deg -> index 6)
        assert_eq!(rot.pos, 6);
        rot.update(ArcadePad::default(), -32767, 0); // West / Left (270 deg CW -> index 3)
        assert_eq!(rot.pos, 3);

        // Returning Right Stick inside deadzone preserves current heading.
        rot.update(ArcadePad::default(), 1000, -1000);
        assert_eq!(rot.pos, 3);

        // L1 (BTN5) steps counter-clockwise (+1 in hardware PORT_REVERSE index).
        rot.update(ArcadePad(ArcadePad::BTN5), 0, 0);
        assert_eq!(rot.pos, 4);
        // Release L1 and tap R1 (BTN6) to step clockwise (-1).
        rot.update(ArcadePad::default(), 0, 0);
        rot.update(ArcadePad(ArcadePad::BTN6), 0, 0);
        assert_eq!(rot.pos, 3);

        // Wraparound check at 0 with R1 -> 11, then L1 -> 0.
        rot.pos = 0;
        rot.update(ArcadePad::default(), 0, 0);
        rot.update(ArcadePad(ArcadePad::BTN6), 0, 0);
        assert_eq!(rot.pos, 11);
        rot.update(ArcadePad::default(), 0, 0);
        rot.update(ArcadePad(ArcadePad::BTN5), 0, 0);
        assert_eq!(rot.pos, 0);
        assert_eq!(rot.active_low_mask(), !1u16);
    }

    #[test]
    fn paddlema_controls_accept_pointer_sticks_and_shoulders() {
        let ptr_left = PointerInput { dx: -0.05, left: true, ..PointerInput::default() };
        let p = paddlema_p1_pad(ArcadePad::default(), [0; 4], ptr_left);
        assert!(p.has(ArcadePad::LEFT | ArcadePad::BTN1));

        let p_rstick =
            paddlema_p1_pad(ArcadePad::default(), [0, 0, 20_000, 20_000], PointerInput::default());
        assert!(p_rstick.has(ArcadePad::RIGHT | ArcadePad::UP));

        let p_sh = paddlema_p1_pad(ArcadePad(ArcadePad::BTN5), [0; 4], PointerInput::default());
        assert!(p_sh.has(ArcadePad::LEFT));
    }

    /// Builds a synthetic valid ROM archive containing minimal 68k + Z80 idle loops
    /// matching all region sizes of `desc`.
    fn build_synthetic_loaded(desc: &'static RomSetDesc) -> LoadedRomSet {
        let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
        for reg in desc.regions {
            for rom in reg.entries {
                if entries.iter().any(|(n, _)| n == rom.name) {
                    continue;
                }
                let mut data = vec![0u8; rom.size];
                if (reg.name == "maincpu" || reg.name == "maincpu_raw")
                    && rom.offset == 0
                    && data.len() >= 16
                {
                    // Valid 68k reset SP / PC even bytes, BRA.S opcode at 0x10.
                    data[0] = 0x00;
                    data[1] = 0x00;
                    data[2] = 0x00;
                    data[3] = 0x00;
                    data[8] = 0x60; // BRA.S
                } else if ((reg.name == "maincpu" && rom.offset == 1)
                    || (reg.name == "maincpu_raw" && rom.offset == rom.size))
                    && data.len() >= 16
                {
                    data[1] = 0x00;
                    data[3] = 0x10;
                    data[8] = 0xFE; // -2
                } else if reg.name == "audiocpu" && rom.offset == 0 && data.len() >= 4 {
                    data[0] = 0x18; // JR -2
                    data[1] = 0xFE;
                }
                entries.push((rom.name.to_owned(), data));
            }
        }
        let refs: Vec<(&str, &[u8])> =
            entries.iter().map(|(n, d)| (n.as_str(), d.as_slice())).collect();
        let zip = build_stored_zip(&refs);
        load_rom_set(desc, &zip, &EmptyRomSource).expect("synthetic zip should load")
    }

    fn verify_savestate_roundtrip(desc: &'static RomSetDesc) {
        let loaded = build_synthetic_loaded(desc);
        let cfg = DriverConfig::default();
        let mut drv = (drivers()
            .iter()
            .find(|d| d.driver_id == desc.driver_id)
            .expect("driver registered")
            .create)(&loaded, &cfg)
        .expect("driver creation succeeded");

        let inp = FrameInput::default();
        for _ in 0..4 {
            drv.step_frame(&inp, true, true);
        }

        let mut save_io = StateIo::save_into(Vec::new());
        drv.state(&mut save_io);
        assert!(save_io.failed().is_none(), "savestate save failed for {}", desc.shortname);
        let snap = save_io.into_bytes();

        // Advance 3 frames and capture video + audio.
        for _ in 0..3 {
            drv.step_frame(&inp, true, true);
        }
        let expected_fb = drv.video_frame().rgba.to_vec();
        let expected_audio = drv.audio_samples().to_vec();

        // Restore and replay 3 frames; output must be bit-identical.
        let mut load_io = StateIo::load(snap);
        drv.state(&mut load_io);
        assert!(load_io.failed().is_none(), "savestate load failed for {}", desc.shortname);

        for _ in 0..3 {
            drv.step_frame(&inp, true, true);
        }
        assert_eq!(drv.video_frame().rgba, expected_fb.as_slice());
        assert_eq!(drv.audio_samples(), expected_audio.as_slice());
    }

    #[test]
    fn savestate_roundtrip_is_deterministic_across_all_four_alpha_families() {
        verify_savestate_roundtrip(&alpha68k_roms::TIMESOLD_DESC);
        verify_savestate_roundtrip(&alpha68k_roms::GANGWARS_DESC);
        verify_savestate_roundtrip(&alpha68k_roms::PADDLEMA_DESC);
        verify_savestate_roundtrip(&alpha68k_roms::SSTINGRY_DESC);
        verify_savestate_roundtrip(&alpha68k_roms::MEIJINSN_DESC);
    }
}
