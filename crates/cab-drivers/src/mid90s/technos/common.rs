//! Shared primitives for Technos Japan arcade board drivers:
//! palette converters, MAME-layout planar/packed tile decoder, clipped tile/sprite
//! blitters, sound command latches, `Taito68705Mcu` (`taito68705.cpp`),
//! modern gamepad helpers, and `forge-state` slice serialization.
#![forbid(unsafe_code)]

use cab_sched::Framebuffer;
use forge_m6805::{Bus as M6805Bus, Cpu as M6805Cpu, Model as M6805Model, port as m6805_port};
use forge_state::{StateIo, Stateful};

use crate::{ArcadePad, FrameInput};

/// Analog stick digital threshold (`~25%` of full scale).
const STICK_THRESHOLD: i16 = 8192;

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

/// Decodes packed `RRRR_GGGG_BBBB` (12-bit RGB444) to RGBA8888.
#[inline]
#[must_use]
pub const fn rgb444_rgba(v: u16) -> [u8; 4] {
    [
        pal4bit(((v >> 8) & 0x0F) as u8),
        pal4bit(((v >> 4) & 0x0F) as u8),
        pal4bit((v & 0x0F) as u8),
        0xFF,
    ]
}

/// Decodes packed `BBBB_GGGG_RRRR` (12-bit BGR444) to RGBA8888.
#[inline]
#[must_use]
pub const fn bgr444_rgba(v: u16) -> [u8; 4] {
    [
        pal4bit((v & 0x0F) as u8),
        pal4bit(((v >> 4) & 0x0F) as u8),
        pal4bit(((v >> 8) & 0x0F) as u8),
        0xFF,
    ]
}

/// Decodes `xxxx_BBBB_GGGG_RRRR` split byte pair `(hi = 0x0B, lo = 0xGR)` used on
/// Technos `ddragon`/`ddragon3`/`wwfsstar`/`renegade`/`xain` palette RAM.
#[inline]
#[must_use]
pub const fn technos_444_bgr(hi: u8, lo: u8) -> [u8; 4] {
    let r = pal4bit(lo & 0x0F);
    let g = pal4bit((lo >> 4) & 0x0F);
    let b = pal4bit(hi & 0x0F);
    [r, g, b, 0xFF]
}

/// Decodes `xxxx_RRRR_GGGG_BBBB` split byte pair `(hi = 0xRG, lo = 0x0B)` used on
/// Technos `ddragon`/`ddragon2`/`renegade` palette RAM (paletteram_xxxxBBBBGGGGRRRR / RRRRGGGGBBBB).
#[inline]
#[must_use]
pub const fn technos_444_rg_b(rg: u8, b: u8) -> [u8; 4] {
    [pal4bit((rg >> 4) & 0x0F), pal4bit(rg & 0x0F), pal4bit(b & 0x0F), 0xFF]
}

/// Decodes 15-bit `xBBBBBGGGGGRRRRR` (BGR555) to RGBA8888.
#[inline]
#[must_use]
pub const fn bgr555_rgba(v: u16) -> [u8; 4] {
    [
        pal5bit((v & 0x1F) as u8),
        pal5bit(((v >> 5) & 0x1F) as u8),
        pal5bit(((v >> 10) & 0x1F) as u8),
        0xFF,
    ]
}

/// Decodes 15-bit `xRRRRRGGGGGBBBBB` (RGB555) to RGBA8888.
#[inline]
#[must_use]
pub const fn rgb555_rgba(v: u16) -> [u8; 4] {
    [
        pal5bit(((v >> 10) & 0x1F) as u8),
        pal5bit(((v >> 5) & 0x1F) as u8),
        pal5bit((v & 0x1F) as u8),
        0xFF,
    ]
}

/// MAME-compatible bit-plane tile layout descriptor for one-time ROM decode.
#[derive(Clone, Copy, Debug)]
pub struct GfxLayout<'a> {
    /// Tile width in pixels (`8` or `16`).
    pub width: usize,
    /// Tile height in pixels (`8` or `16`).
    pub height: usize,
    /// Bit offsets for each plane (MSB plane first, matching MAME `gfx_layout`).
    pub plane_offsets: &'a [usize],
    /// Bit offsets for each pixel column `0..width`.
    pub x_offsets: &'a [usize],
    /// Bit offsets for each pixel row `0..height`.
    pub y_offsets: &'a [usize],
    /// Bit stride between consecutive tiles.
    pub char_increment: usize,
}

/// Decodes a raw ROM region using `layout` into a flat 1-byte-per-pixel tile atlas.
///
/// Returns `(pixels, tile_count)` where tile `n` occupies
/// `pixels[n * w * h .. (n + 1) * w * h]`.
#[must_use]
pub fn decode_gfx(rom: &[u8], layout: &GfxLayout<'_>) -> (Vec<u8>, usize) {
    if rom.is_empty() || layout.char_increment == 0 {
        return (Vec::new(), 0);
    }
    let total_bits = rom.len() * 8;
    let max_plane = layout.plane_offsets.iter().copied().max().unwrap_or(0);
    let max_x = layout.x_offsets.iter().copied().max().unwrap_or(0);
    let max_y = layout.y_offsets.iter().copied().max().unwrap_or(0);
    let _ = (max_plane, max_x, max_y);

    // MAME RGN_FRAC layouts put planes in separate slices of the same ROM;
    // when plane offsets exceed char_increment, tile count is derived from
    // `rom_bits / (planes * char_increment)` if planes span the ROM, or
    // `total_bits / char_increment` when all planes live inside char_increment.
    let tile_count = if let Some(&max_p) = layout.plane_offsets.iter().max() {
        if max_p >= layout.char_increment {
            // Compute the slice span per plane (smallest non-zero plane delta, or total_bits - max_p).
            let mut sorted: Vec<usize> = layout.plane_offsets.to_vec();
            sorted.sort_unstable();
            let span = total_bits.saturating_sub(max_p);
            (span / layout.char_increment).max(1)
        } else {
            total_bits / layout.char_increment
        }
    } else {
        total_bits / layout.char_increment
    };

    let tile_pixels = layout.width * layout.height;
    let mut out = vec![0u8; tile_count * tile_pixels];
    let planes = layout.plane_offsets.len();

    for tile in 0..tile_count {
        let base_bit = tile * layout.char_increment;
        let dst_base = tile * tile_pixels;
        for (y, &y_off) in layout.y_offsets.iter().enumerate() {
            let row_base = dst_base + y * layout.width;
            for (x, &x_off) in layout.x_offsets.iter().enumerate() {
                let mut pen = 0u8;
                for (p, &p_off) in layout.plane_offsets.iter().enumerate() {
                    let bit_pos = base_bit + p_off + y_off + x_off;
                    let byte_idx = bit_pos >> 3;
                    if byte_idx < rom.len() {
                        let bit = (rom[byte_idx] >> (7 - (bit_pos & 7))) & 1;
                        pen |= bit << (planes - 1 - p);
                    }
                }
                out[row_base + x] = pen;
            }
        }
    }
    (out, tile_count)
}

/// Decodes a `GfxLayout` with explicit `tile_count` (useful for multi-fraction layouts).
#[must_use]
pub fn decode_gfx_count(rom: &[u8], layout: &GfxLayout<'_>, tile_count: usize) -> Vec<u8> {
    let tile_pixels = layout.width * layout.height;
    let mut out = vec![0u8; tile_count * tile_pixels];
    if rom.is_empty() || tile_count == 0 {
        return out;
    }
    let planes = layout.plane_offsets.len();
    for tile in 0..tile_count {
        let base_bit = tile * layout.char_increment;
        let dst_base = tile * tile_pixels;
        for (y, &y_off) in layout.y_offsets.iter().enumerate() {
            let row_base = dst_base + y * layout.width;
            for (x, &x_off) in layout.x_offsets.iter().enumerate() {
                let mut pen = 0u8;
                for (p, &p_off) in layout.plane_offsets.iter().enumerate() {
                    let bit_pos = base_bit + p_off + y_off + x_off;
                    let byte_idx = bit_pos >> 3;
                    if byte_idx < rom.len() {
                        let bit = (rom[byte_idx] >> (7 - (bit_pos & 7))) & 1;
                        pen |= bit << (planes - 1 - p);
                    }
                }
                out[row_base + x] = pen;
            }
        }
    }
    out
}

/// Blits one decoded `w x h` tile at `(dx, dy)` onto `fb` with optional flips and transparency.
#[allow(clippy::too_many_arguments)]
#[inline]
pub fn blit_tile(
    fb: &mut Framebuffer,
    gfx: &[u8],
    tile_count: usize,
    tile_w: usize,
    tile_h: usize,
    tile_idx: usize,
    palette: &[[u8; 4]],
    color_base: usize,
    dx: i32,
    dy: i32,
    flip_x: bool,
    flip_y: bool,
    transparent_pen: Option<u8>,
) {
    if tile_count == 0 {
        return;
    }
    let fw = fb.width() as i32;
    let fh = fb.height() as i32;
    let tw = tile_w as i32;
    let th = tile_h as i32;
    if dx + tw <= 0 || dx >= fw || dy + th <= 0 || dy >= fh {
        return;
    }

    let tile_stride = tile_w * tile_h;
    let src_base = (tile_idx % tile_count) * tile_stride;
    if src_base + tile_stride > gfx.len() {
        return;
    }

    let y0 = 0.max(-dy);
    let y1 = th.min(fh - dy);
    let x0 = 0.max(-dx);
    let x1 = tw.min(fw - dx);
    let fb_w = fb.width() as usize;
    let rgba = fb.rgba_mut();
    let pal_len = palette.len();
    if pal_len == 0 {
        return;
    }

    for py in y0..y1 {
        let sy = if flip_y { tile_h - 1 - py as usize } else { py as usize };
        let src_row = src_base + sy * tile_w;
        let dst_row = ((dy + py) as usize) * fb_w;
        for px in x0..x1 {
            let sx = if flip_x { tile_w - 1 - px as usize } else { px as usize };
            let pen = gfx[src_row + sx];
            if transparent_pen == Some(pen) {
                continue;
            }
            let cidx = color_base + usize::from(pen);
            let col = if cidx < pal_len { palette[cidx] } else { [0, 0, 0, 0xFF] };
            let off = (dst_row + (dx + px) as usize) * 4;
            rgba[off..off + 4].copy_from_slice(&col);
        }
    }
}

/// Blits one decoded `w x h` tile using per-pixel priority (`prio` written when `>=` existing).
#[allow(clippy::too_many_arguments)]
#[inline]
pub fn blit_tile_prio(
    fb: &mut Framebuffer,
    gfx: &[u8],
    tile_count: usize,
    tile_w: usize,
    tile_h: usize,
    tile_idx: usize,
    palette: &[[u8; 4]],
    color_base: usize,
    dx: i32,
    dy: i32,
    flip_x: bool,
    flip_y: bool,
    transparent_pen: Option<u8>,
    prio: u8,
) {
    if tile_count == 0 {
        return;
    }
    let fw = fb.width() as i32;
    let fh = fb.height() as i32;
    let tw = tile_w as i32;
    let th = tile_h as i32;
    if dx + tw <= 0 || dx >= fw || dy + th <= 0 || dy >= fh {
        return;
    }

    let tile_stride = tile_w * tile_h;
    let src_base = (tile_idx % tile_count) * tile_stride;
    if src_base + tile_stride > gfx.len() {
        return;
    }

    let y0 = 0.max(-dy);
    let y1 = th.min(fh - dy);
    let x0 = 0.max(-dx);
    let x1 = tw.min(fw - dx);
    let pal_len = palette.len();
    if pal_len == 0 {
        return;
    }

    for py in y0..y1 {
        let sy = if flip_y { tile_h - 1 - py as usize } else { py as usize };
        let src_row = src_base + sy * tile_w;
        for px in x0..x1 {
            let sx = if flip_x { tile_w - 1 - px as usize } else { px as usize };
            let pen = gfx[src_row + sx];
            if transparent_pen == Some(pen) {
                continue;
            }
            let cidx = color_base + usize::from(pen);
            let col = if cidx < pal_len { palette[cidx] } else { [0, 0, 0, 0xFF] };
            fb.put_pixel_prio(dx + px, dy + py, col, prio);
        }
    }
}

/// Returns `(up, down, left, right)` for `player` (`0..4`), combining digital D-pad
/// and left analog stick (`+X` = right, `+Y` = up).
#[inline]
#[must_use]
pub fn player_dirs(input: &FrameInput, player: usize) -> (bool, bool, bool, bool) {
    let pad = input.pads[player];
    let ax = input.axes[player][0];
    let ay = input.axes[player][1];
    let up = pad.has(ArcadePad::UP) || ay > STICK_THRESHOLD;
    let down = pad.has(ArcadePad::DOWN) || ay < -STICK_THRESHOLD;
    let left = pad.has(ArcadePad::LEFT) || ax < -STICK_THRESHOLD;
    let right = pad.has(ArcadePad::RIGHT) || ax > STICK_THRESHOLD;
    (up, down, left, right)
}

/// Builds an active-low Technos joystick+buttons byte from `input` for `player`.
///
/// Bit layout (active-low): bit 0 = Right, bit 1 = Left, bit 2 = Up, bit 3 = Down,
/// bit 4 = Btn1, bit 5 = Btn2, bit 6 = Btn3, bit 7 = Start (when `include_start` is true).
#[inline]
#[must_use]
pub fn active_low_r_l_u_d_b123(input: &FrameInput, player: usize, bit7_start: bool) -> u8 {
    let pad = input.pads[player];
    let (up, down, left, right) = player_dirs(input, player);
    let mut v = 0xFFu8;
    if right {
        v &= !0x01;
    }
    if left {
        v &= !0x02;
    }
    if up {
        v &= !0x04;
    }
    if down {
        v &= !0x08;
    }
    if pad.has(ArcadePad::BTN1) {
        v &= !0x10;
    }
    if pad.has(ArcadePad::BTN2) {
        v &= !0x20;
    }
    if pad.has(ArcadePad::BTN3) {
        v &= !0x40;
    }
    if bit7_start && pad.has(ArcadePad::START) {
        v &= !0x80;
    }
    v
}

/// Serializes or restores a `u16` slice via `forge-state`.
pub fn state_u16_slice(slice: &mut [u16], io: &mut StateIo) {
    for v in slice.iter_mut() {
        v.state(io);
    }
}

/// Serializes or restores a `u32` slice via `forge-state`.
pub fn state_u32_slice(slice: &mut [u32], io: &mut StateIo) {
    for v in slice.iter_mut() {
        v.state(io);
    }
}

/// Serializes or restores an RGBA palette slice via `forge-state`.
pub fn state_palette(pal: &mut [[u8; 4]], io: &mut StateIo) {
    for c in pal.iter_mut() {
        io.bytes(c);
    }
}

/// Simple 8-bit inter-CPU sound command latch (`generic_latch_8_device`).
#[derive(Clone, Debug, Default)]
pub struct SoundLatch {
    /// Latched command byte.
    pub data: u8,
    /// `true` while an unread command is pending.
    pub pending: bool,
}

impl SoundLatch {
    /// Resets the latch to idle (`data = 0`, `pending = false`).
    pub fn reset(&mut self) {
        self.data = 0;
        self.pending = false;
    }

    /// Writes a new command byte and sets `pending`.
    #[inline]
    pub fn write(&mut self, val: u8) {
        self.data = val;
        self.pending = true;
    }

    /// Reads the latched command byte and clears `pending`.
    #[inline]
    pub fn read(&mut self) -> u8 {
        self.pending = false;
        self.data
    }

    /// Peeks the latched command byte without clearing `pending`.
    #[inline]
    #[must_use]
    pub const fn peek(&self) -> u8 {
        self.data
    }
}

impl Stateful for SoundLatch {
    fn state(&mut self, io: &mut StateIo) {
        self.data.state(io);
        self.pending.state(io);
    }
}

/// Internal bus/latch state for [`Taito68705Mcu`].
#[derive(Clone, Debug)]
struct Taito68705Hw {
    rom: Vec<u8>,
    latch_driven: bool,
    reset_input: bool,
    host_flag: bool,
    mcu_flag: bool,
    host_latch: u8,
    mcu_latch: u8,
    pa_output: u8,
    pb_output: u8,
}

impl Taito68705Hw {
    #[inline]
    const fn pa_value(&self) -> u8 {
        self.pa_output & if self.latch_driven { self.host_latch } else { 0xFF }
    }
}

/// Standard Taito/Technos MC68705P5 protection/input MCU interface
/// (`taito68705_mcu_device`, derived from audited MAME `src/mame/shared/taito68705.cpp`
/// [BSD-3-Clause]).
///
/// Used by `renegade`, `maniach` (`matmania.cpp`), and `xsleena` (`xain.cpp`).
#[derive(Clone, Debug)]
pub struct Taito68705Mcu {
    /// MC68705P5/P3 CPU core.
    pub cpu: M6805Cpu,
    hw: Taito68705Hw,
}

impl Taito68705Mcu {
    /// Creates a new `Taito68705Mcu` with the given 2 KiB MCU ROM slice.
    #[must_use]
    pub fn new(rom: &[u8]) -> Self {
        let mut padded = vec![0xFF; 0x0800];
        let copy_len = rom.len().min(0x0800);
        padded[..copy_len].copy_from_slice(&rom[..copy_len]);
        let mut mcu = Self {
            cpu: M6805Cpu::new(M6805Model::Mc68705P3),
            hw: Taito68705Hw {
                rom: padded,
                latch_driven: false,
                reset_input: false,
                host_flag: false,
                mcu_flag: false,
                host_latch: 0xFF,
                mcu_latch: 0xFF,
                pa_output: 0xFF,
                pb_output: 0xFF,
            },
        };
        mcu.reset();
        mcu
    }

    /// Resets the MCU and clears both semaphore flags.
    pub fn reset(&mut self) {
        self.hw.latch_driven = false;
        self.hw.reset_input = false;
        self.hw.host_flag = false;
        self.hw.mcu_flag = false;
        self.hw.host_latch = 0xFF;
        self.hw.mcu_latch = 0xFF;
        self.hw.pa_output = 0xFF;
        self.hw.pb_output = 0xFF;
        self.cpu = M6805Cpu::new(M6805Model::Mc68705P3);
        self.cpu.reset(&mut self.hw);
    }

    /// Host reads MCU reply byte and clears the MCU semaphore flag.
    pub fn data_r(&mut self) -> u8 {
        self.hw.mcu_flag = false;
        self.hw.mcu_latch
    }

    /// Host writes command byte to MCU, sets host semaphore flag, and asserts MCU IRQ.
    pub fn data_w(&mut self, data: u8) {
        if !self.hw.reset_input {
            self.hw.host_flag = true;
        }
        self.hw.host_latch = data;
        self.cpu.set_irq(self.hw.host_flag);
    }

    /// Host reads host-to-MCU semaphore (`true` = host wrote, MCU not yet acked).
    #[inline]
    #[must_use]
    pub const fn host_semaphore_r(&self) -> bool {
        self.hw.host_flag
    }

    /// Host reads MCU-to-host semaphore (`true` = MCU wrote reply, host not yet read).
    #[inline]
    #[must_use]
    pub const fn mcu_semaphore_r(&self) -> bool {
        self.hw.mcu_flag
    }

    /// Drives the MCU external reset pin (`true` = held in reset).
    pub fn set_reset(&mut self, asserted: bool) {
        let was = self.hw.reset_input;
        self.hw.reset_input = asserted;
        if asserted {
            self.hw.host_flag = false;
            self.hw.mcu_flag = false;
            self.cpu.set_irq(false);
        } else if was {
            self.cpu.reset(&mut self.hw);
        }
    }

    /// Steps the MCU for `cycles` internal machine cycles.
    pub fn step_cycles(&mut self, cycles: u64) {
        if self.hw.reset_input || cycles == 0 {
            return;
        }
        let target = self.cpu.cycles().saturating_add(cycles);
        self.cpu.set_irq(self.hw.host_flag);
        while self.cpu.cycles() < target {
            self.cpu.step(&mut self.hw);
            self.cpu.set_irq(self.hw.host_flag);
        }
    }
}

impl Stateful for Taito68705Mcu {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.hw.latch_driven.state(io);
        self.hw.reset_input.state(io);
        self.hw.host_flag.state(io);
        self.hw.mcu_flag.state(io);
        self.hw.host_latch.state(io);
        self.hw.mcu_latch.state(io);
        self.hw.pa_output.state(io);
        self.hw.pb_output.state(io);
    }
}

impl M6805Bus for Taito68705Hw {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let idx = usize::from(address) & 0x07FF;
        self.rom.get(idx).copied().unwrap_or(0xFF)
    }

    fn read_port(&mut self, port: u8, _at: u64) -> u8 {
        match port {
            m6805_port::A => {
                if self.latch_driven {
                    self.host_latch
                } else {
                    0xFF
                }
            }
            m6805_port::B => 0xFF,
            m6805_port::C => {
                // PC0 = host semaphore (active high), PC1 = MCU semaphore (active low)
                (if self.host_flag { 0x01 } else { 0x00 })
                    | (if self.mcu_flag { 0x00 } else { 0x02 })
                    | 0xFC
            }
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _ddr: u8, _at: u64) {
        match port {
            m6805_port::A => {
                self.pa_output = value;
            }
            m6805_port::B => {
                let old_pa = self.pa_value();
                // PB1 rising edge clears host semaphore flag
                if (value & 0x02) != 0 {
                    self.latch_driven = false;
                    if (self.pb_output & 0x02) == 0 {
                        self.host_flag = false;
                    }
                } else {
                    self.latch_driven = true;
                }
                // PB2 low sets MCU semaphore; falling edge latches Port A -> mcu_latch
                if (value & 0x04) == 0 {
                    if !self.reset_input {
                        self.mcu_flag = true;
                    }
                    if (self.pb_output & 0x04) != 0 {
                        self.mcu_latch = old_pa;
                    }
                }
                self.pb_output = value;
            }
            _ => {}
        }
    }

    fn irq(&mut self, _at: u64) -> bool {
        self.host_flag
    }
}
