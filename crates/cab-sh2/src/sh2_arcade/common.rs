//! Shared helpers for Wave 4 SH-2 arcade board drivers.

use cab_board::{ArcadePad, FrameInput};
use forge_eeprom::microwire::Eeprom93c66;
use forge_state::{StateIo, Stateful};

/// Analog stick deadzone threshold for modern gamepad D-pad fallback.
pub const STICK_DEADZONE: i16 = 8_192;

/// Combines digital pad buttons with left analog stick directions for player `p`.
///
/// Follows the cabemu host input convention where `+X` is right and `+Y` is up.
#[inline]
#[must_use]
pub fn effective_pad(input: &FrameInput, p: usize) -> ArcadePad {
    let mut bits = input.pads[p].0;
    let lx = input.axes[p][0];
    let ly = input.axes[p][1];
    if lx <= -STICK_DEADZONE {
        bits |= ArcadePad::LEFT;
    } else if lx >= STICK_DEADZONE {
        bits |= ArcadePad::RIGHT;
    }
    if ly >= STICK_DEADZONE {
        bits |= ArcadePad::UP;
    } else if ly <= -STICK_DEADZONE {
        bits |= ArcadePad::DOWN;
    }
    ArcadePad(bits)
}

/// 93C56 (256 x 8-bit) Microwire serial EEPROM adapter backed by [`Eeprom93c66`].
///
/// Both the 93C56 (x8) and 93C66 (x8) use the identical 9-bit Microwire address
/// protocol (1 start bit + 2 opcode bits + 9 address bits, with A8 ignored on
/// 93C56). Mirroring the 256-byte image into both halves of the 512-byte backing
/// store preserves exact 93C56 wraparound while reusing `forge-eeprom`.
#[derive(Clone, Debug)]
pub struct Eeprom93c56x8 {
    inner: Eeprom93c66,
}

impl Default for Eeprom93c56x8 {
    fn default() -> Self {
        Self::new(0x00)
    }
}

impl Eeprom93c56x8 {
    /// Size of a 93C56 EEPROM in bytes (`256`).
    pub const SIZE: usize = 256;

    /// Creates a new 93C56 (x8) EEPROM filled with `default_byte`.
    #[must_use]
    pub fn new(default_byte: u8) -> Self {
        let mut inner = Eeprom93c66::new();
        let init = [default_byte; Eeprom93c66::SIZE];
        inner.load(&init);
        Self { inner }
    }

    /// Drives the Microwire `CS`, `CLK`, and `DI` pins.
    #[inline]
    pub fn wire(&mut self, cs: bool, clk: bool, di: bool) {
        self.inner.wire(cs, clk, di);
    }

    /// Returns the current `DO` pin level.
    #[inline]
    #[must_use]
    pub fn output(&self) -> bool {
        self.inner.output()
    }

    /// Returns the 256-byte EEPROM contents for NVRAM persistence.
    #[inline]
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.inner.data()[..Self::SIZE]
    }

    /// Loads up to 256 bytes into the EEPROM, mirroring into both 256-byte halves.
    pub fn load(&mut self, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        let mut buf = [0u8; Eeprom93c66::SIZE];
        buf[..Self::SIZE].copy_from_slice(&self.inner.data()[..Self::SIZE]);
        let n = bytes.len().min(Self::SIZE);
        buf[..n].copy_from_slice(&bytes[..n]);
        let (lo, hi) = buf.split_at_mut(Self::SIZE);
        hi.copy_from_slice(lo);
        self.inner.load(&buf);
    }
}

impl Stateful for Eeprom93c56x8 {
    fn state(&mut self, io: &mut StateIo) {
        self.inner.state(io);
    }
}

/// Expands a 5-bit color channel (`0..=31`) to 8-bit (`0..=255`).
#[inline(always)]
#[must_use]
pub const fn pal5bit(v: u32) -> u8 {
    let c = (v & 0x1F) as u8;
    (c << 3) | (c >> 2)
}

/// Expands a 6-bit value (`0..=63`) to 8-bit (`0..=255`).
#[inline(always)]
#[must_use]
pub const fn pal6bit(v: u32) -> u8 {
    let c = (v & 0x3F) as u8;
    (c << 2) | (c >> 4)
}

/// Alpha-blends `src` over `dst` (`[r, g, b, 255]`) with 8-bit weight `alpha` (`0..=255`).
///
/// Matches MAME's `alpha_blend_r32(dst, src, alpha)` formula.
#[inline(always)]
#[must_use]
pub const fn alpha_blend_rgba(dst: [u8; 4], src: [u8; 4], alpha: u8) -> [u8; 4] {
    let a = alpha as u32;
    let inv = 256 - a;
    let r = ((dst[0] as u32 * inv + src[0] as u32 * a) >> 8) as u8;
    let g = ((dst[1] as u32 * inv + src[1] as u32 * a) >> 8) as u8;
    let b = ((dst[2] as u32 * inv + src[2] as u32 * a) >> 8) as u8;
    [r, g, b, 0xFF]
}

/// Computes the deterministic per-frame audio sample count for a chip running at
/// `chip_rate_num / chip_rate_den` Hz during a video frame of `frame_hz_num / frame_hz_den` Hz,
/// accumulating fractional remainder into `frac`.
#[inline]
pub fn frame_audio_samples(
    chip_rate_num: u64,
    chip_rate_den: u64,
    frame_hz_num: u64,
    frame_hz_den: u64,
    frac: &mut u64,
) -> usize {
    let num = u128::from(chip_rate_num) * u128::from(frame_hz_den);
    let den = u128::from(chip_rate_den) * u128::from(frame_hz_num);
    let total = num + u128::from(*frac);
    let samples = (total / den) as usize;
    *frac = (total % den) as u64;
    samples
}
