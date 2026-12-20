//! Shared graphics, palette, color-blending, input, and audio helpers for Classic Jaleco boards.
//!
//! Color-blending (`jaleco_blend`) is derived from audited MAME `mame0289`
//! `src/mame/jaleco/jalblend.cpp` and `src/mame/jaleco/jalblend.h`
//! (BSD-3-Clause; David Haywood, Luca Elia).

use cab_sched::Framebuffer;
use cab_sched::levels::{YM2203_FM, YM2203_SSG, half, route};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2149::{AY_CLOCKS_PER_STEP, CLOCKS_PER_STEP, Chip as AyChip, Ym2149};
use forge_ym2203::Ym2203;

use crate::{ArcadePad, FrameInput};

/// Scales a nominal per-frame cycle budget by `DriverConfig::cpu_speed_percent` (`25..=400`).
#[inline]
#[must_use]
pub fn scale_cycles(base_cycles: u64, speed_percent: u32) -> u64 {
    let pct = u64::from(speed_percent.clamp(25, 400));
    ((base_cycles * pct) / 100).max(1)
}

/// Computes the exact integer number of output audio frames for one video frame at
/// `refresh_hz`, carrying sub-sample remainder in `frac_num` (denominator `1_000_000`).
#[inline]
#[must_use]
pub fn frame_audio_samples(sample_rate: u32, refresh_hz: f64, frac_num: &mut u64) -> usize {
    let denom = (refresh_hz * 1_000_000.0).round().max(1.0) as u64;
    let total = u64::from(sample_rate) * 1_000_000 + *frac_num;
    let count = total / denom;
    *frac_num = total % denom;
    count as usize
}

/// Returns player `player`'s digital pad bitmask merged with left analog stick directions
/// (`+X` = right, `+Y` = up) for out-of-the-box modern gamepad support.
#[inline]
#[must_use]
pub fn read_pad_with_stick(input: &FrameInput, player: usize) -> u16 {
    let mut bits = input.pads[player].0;
    let lx = input.axes[player][0];
    let ly = input.axes[player][1];
    const DEADZONE: i16 = 8192;
    if lx < -DEADZONE {
        bits |= ArcadePad::LEFT;
    } else if lx > DEADZONE {
        bits |= ArcadePad::RIGHT;
    }
    if ly > DEADZONE {
        bits |= ArcadePad::UP;
    } else if ly < -DEADZONE {
        bits |= ArcadePad::DOWN;
    }
    bits
}

/// Expands a 1-bit color channel (`0..=1`) to 8-bit (`0` or `255`).
#[inline]
#[must_use]
pub const fn pal1bit(v: u8) -> u8 {
    if (v & 1) != 0 { 0xFF } else { 0x00 }
}

/// Expands a 2-bit color channel (`0..=3`) to 8-bit (`0..=255`).
#[inline]
#[must_use]
pub const fn pal2bit(v: u8) -> u8 {
    let c = v & 0x03;
    (c << 6) | (c << 4) | (c << 2) | c
}

/// Expands a 3-bit color channel (`0..=7`) to 8-bit (`0..=255`).
#[inline]
#[must_use]
pub const fn pal3bit(v: u8) -> u8 {
    let c = v & 0x07;
    (c << 5) | (c << 2) | (c >> 1)
}

/// Expands a 4-bit color channel (`0..=15`) to 8-bit (`0..=255`).
#[inline]
#[must_use]
pub const fn pal4bit(v: u8) -> u8 {
    let c = v & 0x0F;
    (c << 4) | c
}

/// Expands a 5-bit color channel (`0..=31`) to 8-bit (`0..=255`).
#[inline]
#[must_use]
pub const fn pal5bit(v: u8) -> u8 {
    let c = v & 0x1F;
    (c << 3) | (c >> 2)
}

/// Jaleco hardware color blend function (`jalblend.cpp`: additive/subtractive RGB with clamp).
///
/// `alpha` bit layout:
/// - bit 3 (`0x08`): blend enable (if clear, returns `add_me` opaque)
/// - bit 2 (`0x04`): red subtract when set, add when clear
/// - bit 1 (`0x02`): green subtract when set, add when clear
/// - bit 0 (`0x01`): blue subtract when set, add when clear
#[inline]
#[must_use]
pub const fn jaleco_blend(dest: [u8; 4], add_me: [u8; 4], alpha: u8) -> [u8; 4] {
    if (alpha & 0x08) == 0 {
        return [add_me[0], add_me[1], add_me[2], 0xFF];
    }
    let r = if (alpha & 0x04) != 0 {
        dest[0].saturating_sub(add_me[0])
    } else {
        dest[0].saturating_add(add_me[0])
    };
    let g = if (alpha & 0x02) != 0 {
        dest[1].saturating_sub(add_me[1])
    } else {
        dest[1].saturating_add(add_me[1])
    };
    let b = if (alpha & 0x01) != 0 {
        dest[2].saturating_sub(add_me[2])
    } else {
        dest[2].saturating_add(add_me[2])
    };
    [r, g, b, 0xFF]
}

/// MAME-compatible bit-offset graphics layout for decoding planar or chunky ROM tiles.
#[derive(Clone, Copy, Debug)]
pub struct GfxLayout<'a> {
    /// Tile width in pixels.
    pub width: usize,
    /// Tile height in pixels.
    pub height: usize,
    /// Bit offsets for each bitplane from MSB (plane 0) to LSB (last plane).
    pub plane_offsets: &'a [usize],
    /// Bit offsets for each pixel column (`0..width`).
    pub x_offsets: &'a [usize],
    /// Bit offsets for each pixel row (`0..height`).
    pub y_offsets: &'a [usize],
    /// Distance in bits between consecutive tiles in the ROM region.
    pub char_increment: usize,
}

/// Pre-decoded chunky tile/sprite set (`1` byte per pixel).
#[derive(Clone, Debug)]
pub struct DecodedGfx {
    /// Tile width in pixels.
    pub width: usize,
    /// Tile height in pixels.
    pub height: usize,
    /// Number of decoded tiles.
    pub count: usize,
    /// Contiguous pixel storage (`count * width * height` bytes).
    pixels: Vec<u8>,
}

impl DecodedGfx {
    /// Decodes a ROM slice using a MAME-style bit-offset [`GfxLayout`].
    #[must_use]
    pub fn decode(rom: &[u8], layout: &GfxLayout<'_>) -> Self {
        let total_bits = rom.len() * 8;
        if layout.width == 0
            || layout.height == 0
            || layout.plane_offsets.is_empty()
            || layout.char_increment == 0
            || total_bits < layout.char_increment
        {
            let w = layout.width.max(1);
            let h = layout.height.max(1);
            return Self { width: w, height: h, count: 1, pixels: vec![0; w * h] };
        }

        // Compute how many tiles fit in the ROM given the highest bit offset accessed.
        let max_plane = layout.plane_offsets.iter().copied().max().unwrap_or(0);
        let max_x = layout.x_offsets.iter().copied().max().unwrap_or(0);
        let max_y = layout.y_offsets.iter().copied().max().unwrap_or(0);
        let tile_span = max_plane + max_x + max_y + 1;
        let count = if total_bits >= tile_span {
            ((total_bits - tile_span) / layout.char_increment) + 1
        } else {
            1
        };
        let count = count.min(total_bits / layout.char_increment).max(1);

        let planes = layout.plane_offsets.len();
        let stride = layout.width * layout.height;
        let mut pixels = vec![0u8; count * stride];

        for tile in 0..count {
            let base_bit = tile * layout.char_increment;
            let dst_base = tile * stride;
            for (y, &y_off) in layout.y_offsets.iter().enumerate() {
                let row_dst = dst_base + y * layout.width;
                for (x, &x_off) in layout.x_offsets.iter().enumerate() {
                    let mut px = 0u8;
                    for (p, &p_off) in layout.plane_offsets.iter().enumerate() {
                        let bit_pos = base_bit + p_off + y_off + x_off;
                        let byte_idx = bit_pos >> 3;
                        if byte_idx < rom.len() {
                            let bit = (rom[byte_idx] >> (7 - (bit_pos & 7))) & 1;
                            px |= bit << (planes - 1 - p);
                        }
                    }
                    pixels[row_dst + x] = px;
                }
            }
        }

        Self { width: layout.width, height: layout.height, count, pixels }
    }

    /// Decodes a fixed `count` of tiles using a [`GfxLayout`] (useful when planes span
    /// `RGN_FRAC(n, d)` slices of the region).
    #[must_use]
    pub fn decode_count(rom: &[u8], layout: &GfxLayout<'_>, count: usize) -> Self {
        let count = count.max(1);
        let planes = layout.plane_offsets.len();
        let stride = layout.width.max(1) * layout.height.max(1);
        let mut pixels = vec![0u8; count * stride];
        if rom.is_empty() || planes == 0 || layout.width == 0 || layout.height == 0 {
            return Self {
                width: layout.width.max(1),
                height: layout.height.max(1),
                count,
                pixels,
            };
        }

        for tile in 0..count {
            let base_bit = tile * layout.char_increment;
            let dst_base = tile * stride;
            for (y, &y_off) in layout.y_offsets.iter().enumerate() {
                let row_dst = dst_base + y * layout.width;
                for (x, &x_off) in layout.x_offsets.iter().enumerate() {
                    let mut px = 0u8;
                    for (p, &p_off) in layout.plane_offsets.iter().enumerate() {
                        let bit_pos = base_bit + p_off + y_off + x_off;
                        let byte_idx = bit_pos >> 3;
                        if byte_idx < rom.len() {
                            let bit = (rom[byte_idx] >> (7 - (bit_pos & 7))) & 1;
                            px |= bit << (planes - 1 - p);
                        }
                    }
                    pixels[row_dst + x] = px;
                }
            }
        }

        Self { width: layout.width, height: layout.height, count, pixels }
    }

    /// Returns a slice of `width * height` pixels for `code % self.count`.
    #[inline]
    #[must_use]
    pub fn tile(&self, code: usize) -> &[u8] {
        let idx = code % self.count;
        let stride = self.width * self.height;
        &self.pixels[idx * stride..(idx + 1) * stride]
    }

    /// Returns the pixel at `(x, y)` inside tile `code % self.count`.
    #[inline]
    #[must_use]
    pub fn pixel(&self, code: usize, x: usize, y: usize) -> u8 {
        let idx = code % self.count;
        self.pixels[(idx * self.height + y) * self.width + x]
    }
}

/// Writes one RGBA8888 pixel to `fb` at `(x, y)` (unchecked bounds check via `put_pixel_prio`).
#[inline]
pub fn put_pixel(fb: &mut Framebuffer, x: u32, y: u32, color: [u8; 4]) {
    let w = fb.width();
    let h = fb.height();
    if x < w && y < h {
        let off = ((y as usize) * (w as usize) + (x as usize)) * 4;
        fb.rgba_mut()[off..off + 4].copy_from_slice(&color);
    }
}

/// Blits a decoded tile onto `fb` with optional `trans_pen` transparency and X/Y flips.
///
/// `color_fn(px)` maps a pixel pen (`0..16`) to an RGBA8888 color.
#[allow(clippy::too_many_arguments)]
pub fn blit_tile<F>(
    fb: &mut Framebuffer,
    gfx: &DecodedGfx,
    code: usize,
    dst_x: i32,
    dst_y: i32,
    flip_x: bool,
    flip_y: bool,
    trans_pen: Option<u8>,
    mut color_fn: F,
) where
    F: FnMut(u8) -> [u8; 4],
{
    let fb_w = fb.width() as i32;
    let fb_h = fb.height() as i32;
    let tw = gfx.width as i32;
    let th = gfx.height as i32;
    if dst_x >= fb_w || dst_y >= fb_h || dst_x + tw <= 0 || dst_y + th <= 0 {
        return;
    }

    let tile = gfx.tile(code);
    let y_start = (-dst_y).max(0);
    let y_end = (fb_h - dst_y).min(th);
    let x_start = (-dst_x).max(0);
    let x_end = (fb_w - dst_x).min(tw);

    for ty in y_start..y_end {
        let sy = if flip_y { th - 1 - ty } else { ty } as usize;
        let row = &tile[sy * gfx.width..sy * gfx.width + gfx.width];
        let py = (dst_y + ty) as u32;
        for tx in x_start..x_end {
            let sx = if flip_x { tw - 1 - tx } else { tx } as usize;
            let px = row[sx];
            if trans_pen == Some(px) {
                continue;
            }
            put_pixel(fb, (dst_x + tx) as u32, py, color_fn(px));
        }
    }
}

/// Blits a decoded tile onto `fb` using Jaleco additive/subtractive color blending (`jalblend`).
///
/// `color_fn(px)` returns `(rgba, alpha_flags)` where bit 3 of `alpha_flags` enables blending.
#[allow(clippy::too_many_arguments)]
pub fn blit_tile_blend<F>(
    fb: &mut Framebuffer,
    gfx: &DecodedGfx,
    code: usize,
    dst_x: i32,
    dst_y: i32,
    flip_x: bool,
    flip_y: bool,
    trans_pen: Option<u8>,
    mut color_fn: F,
) where
    F: FnMut(u8) -> ([u8; 4], u8),
{
    let fb_w = fb.width() as i32;
    let fb_h = fb.height() as i32;
    let tw = gfx.width as i32;
    let th = gfx.height as i32;
    if dst_x >= fb_w || dst_y >= fb_h || dst_x + tw <= 0 || dst_y + th <= 0 {
        return;
    }

    let tile = gfx.tile(code);
    let y_start = (-dst_y).max(0);
    let y_end = (fb_h - dst_y).min(th);
    let x_start = (-dst_x).max(0);
    let x_end = (fb_w - dst_x).min(tw);
    let width_u = fb.width() as usize;
    let rgba = fb.rgba_mut();

    for ty in y_start..y_end {
        let sy = if flip_y { th - 1 - ty } else { ty } as usize;
        let row = &tile[sy * gfx.width..sy * gfx.width + gfx.width];
        let py = (dst_y + ty) as usize;
        for tx in x_start..x_end {
            let sx = if flip_x { tw - 1 - tx } else { tx } as usize;
            let px = row[sx];
            if trans_pen == Some(px) {
                continue;
            }
            let (col, alpha) = color_fn(px);
            let off = (py * width_u + (dst_x + tx) as usize) * 4;
            let out = if (alpha & 0x08) != 0 {
                let dst = [rgba[off], rgba[off + 1], rgba[off + 2], 0xFF];
                jaleco_blend(dst, col, alpha)
            } else {
                [col[0], col[1], col[2], 0xFF]
            };
            rgba[off..off + 4].copy_from_slice(&out);
        }
    }
}

/// Single-pole AC-coupling DC blocker removing unipolar PSG/DAC bias while keeping
/// idle audio cleanly at zero.
#[derive(Clone, Debug, Default)]
pub struct DcBlocker {
    prev_x: f32,
    prev_y: f32,
}

impl DcBlocker {
    /// Resets filter memory to zero.
    pub fn reset(&mut self) {
        self.prev_x = 0.0;
        self.prev_y = 0.0;
    }

    /// Filters one sample with pole coefficient `0.995`.
    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let mut y = x - self.prev_x + 0.995 * self.prev_y;
        if y.abs() < 1e-6 {
            y = 0.0;
        }
        self.prev_x = x;
        self.prev_y = y;
        y
    }
}

impl Stateful for DcBlocker {
    fn state(&mut self, io: &mut StateIo) {
        self.prev_x.state(io);
        self.prev_y.state(io);
    }
}

/// Native-rate AY-3-8910 / YM2149 sound chip runner producing DC-blocked mono `i16` samples.
#[derive(Clone, Debug)]
pub struct AyRunner {
    /// Underlying `forge-ym2149` PSG chip.
    pub chip: Ym2149,
    /// Latched register address (`0..=15`).
    pub addr: u8,
    /// Master chip clock in Hz.
    clock_hz: u64,
    /// Step divisor (`8` for AY-3-8910, `16` for YM2149).
    step_clocks: u64,
    /// Fractional accumulator for exact chip-to-sample stepping.
    clock_accum: u64,
    /// Decimation counter to keep native buffer sizes compact (`~44.1 kHz` target rate).
    decim_accum: u64,
    /// Sample accumulator for boxcar anti-aliasing during decimation.
    box_sum: f32,
    /// Number of chip steps accumulated into `box_sum`.
    box_count: u32,
    /// AC-coupling DC blocker.
    dc: DcBlocker,
    /// Frame output buffer (mono `i16`).
    pub buf: Vec<i16>,
}

impl AyRunner {
    /// Creates a new AY-3-8910 runner at `clock_hz`.
    #[must_use]
    pub fn ay38910(clock_hz: u64) -> Self {
        Self::with_chip(Ym2149::ay38910(), clock_hz)
    }

    /// Creates a new YM2149 runner at `clock_hz`.
    #[must_use]
    pub fn ym2149(clock_hz: u64) -> Self {
        Self::with_chip(Ym2149::new(), clock_hz)
    }

    fn with_chip(chip: Ym2149, clock_hz: u64) -> Self {
        let step_clocks = match chip.chip() {
            AyChip::Ym2149 => u64::from(CLOCKS_PER_STEP),
            AyChip::Ay38910 | AyChip::Ay38914 => u64::from(AY_CLOCKS_PER_STEP),
        };
        Self {
            chip,
            addr: 0,
            clock_hz: clock_hz.max(1),
            step_clocks,
            clock_accum: 0,
            decim_accum: 0,
            box_sum: 0.0,
            box_count: 0,
            dc: DcBlocker::default(),
            buf: Vec::with_capacity(1024),
        }
    }

    /// Resets the chip, latch, and internal accumulators.
    pub fn reset(&mut self) {
        let chip_kind = self.chip.chip();
        self.chip = Ym2149::with_chip(chip_kind);
        self.addr = 0;
        self.clock_accum = 0;
        self.decim_accum = 0;
        self.box_sum = 0.0;
        self.box_count = 0;
        self.dc.reset();
        self.buf.clear();
    }

    /// Clears the per-frame sample buffer at frame start.
    pub fn begin_frame(&mut self) {
        self.buf.clear();
    }

    /// Latches the active AY register address (`0..=15`).
    #[inline]
    pub fn write_addr(&mut self, val: u8) {
        self.addr = val & 0x0F;
    }

    /// Writes `val` to the currently latched AY register.
    #[inline]
    pub fn write_data(&mut self, val: u8) {
        self.chip.write(self.addr, val);
    }

    /// Reads the currently latched AY register.
    #[inline]
    #[must_use]
    pub fn read_data(&self) -> u8 {
        self.chip.read(self.addr)
    }

    /// Advances the AY chip by `cpu_cycles` of a CPU running at `cpu_clock_hz`, emitting
    /// decimated `~44.1 kHz` DC-blocked samples into `self.buf` when `render_audio` is true.
    pub fn step_cpu_cycles(
        &mut self,
        cpu_cycles: u64,
        cpu_clock_hz: u64,
        out_rate: u64,
        render_audio: bool,
    ) {
        if cpu_cycles == 0 || cpu_clock_hz == 0 {
            return;
        }
        self.clock_accum += cpu_cycles * self.clock_hz;
        let denom = cpu_clock_hz * self.step_clocks;
        let steps = self.clock_accum / denom;
        self.clock_accum %= denom;

        let step_rate = self.clock_hz / self.step_clocks;
        // `Ym2149::clock` is one input clock; a step is `step_clocks` of them.
        let step_clocks = self.step_clocks as u32;
        for _ in 0..steps {
            self.chip.clock_many(step_clocks);
            if render_audio {
                self.box_sum += self.chip.output();
                self.box_count += 1;
                self.decim_accum += out_rate;
                while self.decim_accum >= step_rate {
                    self.decim_accum -= step_rate;
                    let avg = if self.box_count > 0 {
                        self.box_sum / (self.box_count as f32)
                    } else {
                        0.0
                    };
                    self.box_sum = 0.0;
                    self.box_count = 0;
                    // Scale 3-channel sum (0.0..=3.0) to signed i16 after DC removal.
                    let filtered = self.dc.process(avg);
                    let sample = (filtered * 10_000.0).clamp(-32_767.0, 32_767.0) as i16;
                    self.buf.push(sample);
                }
            }
        }
    }
}

impl Stateful for AyRunner {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.addr.state(io);
        self.clock_accum.state(io);
        self.decim_accum.state(io);
        self.box_sum.state(io);
        self.box_count.state(io);
        self.dc.state(io);
    }
}

/// Native-rate YM2203 (OPN) runner with exact cycle-to-sample synchronization for timer IRQs.
#[derive(Clone, Debug)]
pub struct Ym2203Runner {
    /// Underlying `forge-ym2203` chip.
    pub chip: Ym2203,
    /// Master YM2203 clock in Hz.
    clock_hz: u64,
    /// Fractional clock remainder (`cpu_cycles * clock_hz`).
    clock_accum: u64,
    /// MAME's routes of the FM and of each SSG channel.
    routes: (f64, f64),
    /// Native-rate mono samples generated this frame, to be mixed at [`cab_sched::levels::DOUBLE`].
    pub buf: Vec<i16>,
}

impl Ym2203Runner {
    /// Creates a new YM2203 runner clocked at `clock_hz`, with MAME's routes of its FM and SSG.
    #[must_use]
    pub fn new(clock_hz: u64, fm: f64, ssg: f64) -> Self {
        Self {
            chip: Ym2203::new(),
            clock_hz: clock_hz.max(1),
            clock_accum: 0,
            routes: (fm, ssg),
            buf: Vec::with_capacity(1024),
        }
    }

    /// Resets the YM2203 chip and accumulators.
    pub fn reset(&mut self) {
        self.chip.reset();
        self.clock_accum = 0;
        self.buf.clear();
    }

    /// Clears the per-frame sample buffer at frame start.
    pub fn begin_frame(&mut self) {
        self.buf.clear();
    }

    /// Advances the YM2203 by `cpu_cycles` of a CPU running at `cpu_clock_hz`.
    pub fn step_cpu_cycles(&mut self, cpu_cycles: u64, cpu_clock_hz: u64, render_audio: bool) {
        if cpu_cycles == 0 || cpu_clock_hz == 0 {
            return;
        }
        self.clock_accum += cpu_cycles * self.clock_hz;
        let denom = cpu_clock_hz * u64::from(self.chip.clocks_per_sample().max(1));
        let samples = self.clock_accum / denom;
        self.clock_accum %= denom;
        if samples == 0 {
            return;
        }
        if render_audio {
            let (fm, ssg) = (route(self.routes.0, YM2203_FM), route(self.routes.1, YM2203_SSG));
            for _ in 0..samples {
                self.buf.push(half(self.chip.step_sample_mixed(fm, ssg)));
            }
        } else {
            self.chip.step_timers_only(samples as u32);
        }
    }
}

impl Stateful for Ym2203Runner {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.clock_accum.state(io);
    }
}

/// Native-rate OPL (`YM3526` / `Y8950`) runner with optional ADPCM ROM support.
#[derive(Clone, Debug)]
pub struct OplRunner {
    /// Underlying `forge-opl` chip.
    pub chip: Opl,
    /// Master OPL clock in Hz.
    clock_hz: u64,
    /// Fractional clock remainder (`cpu_cycles * clock_hz`).
    clock_accum: u64,
    /// Native-rate mono `i16` samples generated this frame.
    pub buf: Vec<i16>,
}

impl OplRunner {
    /// Creates a new YM3526 (OPL) runner clocked at `clock_hz`.
    #[must_use]
    pub fn ym3526(clock_hz: u64) -> Self {
        Self {
            chip: Opl::ym3526(),
            clock_hz: clock_hz.max(1),
            clock_accum: 0,
            buf: Vec::with_capacity(1024),
        }
    }

    /// Creates a new Y8950 (MSX-Audio: OPL + ADPCM) runner clocked at `clock_hz`.
    #[must_use]
    pub fn y8950(clock_hz: u64) -> Self {
        Self {
            chip: Opl::y8950(),
            clock_hz: clock_hz.max(1),
            clock_accum: 0,
            buf: Vec::with_capacity(1024),
        }
    }

    /// Resets the OPL chip and accumulators.
    pub fn reset(&mut self) {
        self.chip.reset();
        self.clock_accum = 0;
        self.buf.clear();
    }

    /// Clears the per-frame sample buffer at frame start.
    pub fn begin_frame(&mut self) {
        self.buf.clear();
    }

    /// Advances the OPL chip by `cpu_cycles` of a CPU running at `cpu_clock_hz`, using
    /// `adpcm_rom` for Y8950 ADPCM playback when non-empty.
    pub fn step_cpu_cycles(
        &mut self,
        cpu_cycles: u64,
        cpu_clock_hz: u64,
        adpcm_rom: &[u8],
        render_audio: bool,
    ) {
        if cpu_cycles == 0 || cpu_clock_hz == 0 {
            return;
        }
        self.clock_accum += cpu_cycles * self.clock_hz;
        let denom = cpu_clock_hz * u64::from(self.chip.clocks_per_sample().max(1));
        let samples = self.clock_accum / denom;
        self.clock_accum %= denom;
        if samples == 0 {
            return;
        }
        if render_audio {
            if adpcm_rom.is_empty() {
                for _ in 0..samples {
                    self.buf.push(self.chip.step_sample());
                }
            } else {
                for _ in 0..samples {
                    self.buf.push(self.chip.step_sample_with_rom(adpcm_rom));
                }
            }
        } else {
            self.chip.step_timers_only(samples as u32);
        }
    }
}

impl Stateful for OplRunner {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.clock_accum.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::AyRunner;

    #[test]
    fn ay_runner_tone_has_the_data_sheet_pitch() {
        // Tone period 256 at 1.25 MHz: 1_250_000 / (16 * 256) = 305 Hz.
        let mut ay = AyRunner::ay38910(1_250_000);
        for (reg, val) in [(0u8, 0x00u8), (1, 0x01), (7, 0x3E), (8, 0x0F)] {
            ay.write_addr(reg);
            ay.write_data(val);
        }
        ay.step_cpu_cycles(1_250_000, 1_250_000, 44_100, true);
        let rising = ay.buf.windows(2).filter(|w| w[0] < 0 && w[1] >= 0).count();
        assert!((300..=310).contains(&rising), "{rising} rising edges in one second");
    }
}
