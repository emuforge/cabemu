//! Shared graphics decoders, audio DC-blocker, and bus helpers for the
//! Nichibutsu 16-bit and NB1414M4/NB1412M2 arcade board drivers.
#![forbid(unsafe_code)]

use cab_rom::{RomEntry, RomFlags};
use forge_state::{StateIo, Stateful};

/// Expands a 4-bit color PROM nibble (`0..=15`) to an 8-bit RGB channel (`0..=255`).
#[inline]
#[must_use]
pub const fn pal4bit(v: u8) -> u8 {
    let n = v & 0x0F;
    (n << 4) | n
}

/// Decodes MAME `gfx_8x8x4_packed_lsb` tiles (32 bytes per 8x8 tile -> 64 chunky bytes).
#[must_use]
pub fn decode_8x8_4bpp_lsb(rom: &[u8]) -> (Vec<u8>, usize) {
    let count = rom.len() / 32;
    let mut out = vec![0u8; count * 64];
    for (i, &b) in rom[..count * 32].iter().enumerate() {
        out[i * 2] = b & 0x0F;
        out[i * 2 + 1] = b >> 4;
    }
    (out, count)
}

/// Decodes MAME `gfx_16x16x4_packed_lsb` tiles (128 bytes per 16x16 tile -> 256 chunky bytes).
#[must_use]
pub fn decode_16x16_4bpp_lsb(rom: &[u8]) -> (Vec<u8>, usize) {
    let count = rom.len() / 128;
    let mut out = vec![0u8; count * 256];
    for (i, &b) in rom[..count * 128].iter().enumerate() {
        out[i * 2] = b & 0x0F;
        out[i * 2 + 1] = b >> 4;
    }
    (out, count)
}

/// Decodes Nichibutsu split-half 16x16 4bpp sprites shared by `magmax`, `terracre`, and `galivan`.
///
/// Each 16x16 sprite spans 64 bytes in the first half of the ROM and 64 bytes in the second half.
/// Each 4-pixel horizontal group pulls `[b0 & 0xF, b0 >> 4, b1 & 0xF, b1 >> 4]`.
#[must_use]
pub fn decode_16x16_split_sprites(rom: &[u8]) -> (Vec<u8>, usize) {
    let half = rom.len() / 2;
    let count = half / 64;
    let mut out = vec![0u8; count * 256];
    for t in 0..count {
        let base0 = t * 64;
        let base1 = half + base0;
        let dst = &mut out[t * 256..(t + 1) * 256];
        for y in 0..16 {
            let row_dst = &mut dst[y * 16..(y + 1) * 16];
            for col in 0..4 {
                let b0 = rom[base0 + y * 4 + col];
                let b1 = rom[base1 + y * 4 + col];
                row_dst[col * 4] = b0 & 0x0F;
                row_dst[col * 4 + 1] = b0 >> 4;
                row_dst[col * 4 + 2] = b1 & 0x0F;
                row_dst[col * 4 + 3] = b1 >> 4;
            }
        }
    }
    (out, count)
}

/// Reads a big-endian 16-bit word from `buf` at byte offset `off`.
#[inline]
#[must_use]
pub fn read_be_u16(buf: &[u8], off: usize) -> u16 {
    if off + 1 < buf.len() {
        u16::from_be_bytes([buf[off], buf[off + 1]])
    } else if off < buf.len() {
        u16::from(buf[off]) << 8
    } else {
        0xFFFF
    }
}

/// Writes high byte of a 16-bit word slot.
#[inline]
pub fn write_u16_hi(slot: &mut u16, val: u8) {
    *slot = (*slot & 0x00FF) | (u16::from(val) << 8);
}

/// Writes low byte of a 16-bit word slot.
#[inline]
pub fn write_u16_lo(slot: &mut u16, val: u8) {
    *slot = (*slot & 0xFF00) | u16::from(val);
}

/// Single-pole DC-blocking filter for unipolar 8-bit R2R DACs or AY PSG buses.
///
/// Removes static resting DC offsets (whether the driver rests at `0x00` or `0x80`)
/// while passing audible AC waveforms cleanly with deterministic fixed-point math.
#[derive(Clone, Copy, Debug, Default)]
pub struct DcBlocker {
    prev_in: i32,
    prev_out: i64,
}

impl DcBlocker {
    /// Creates a zero-initialized DC blocker.
    #[must_use]
    pub const fn new() -> Self {
        Self { prev_in: 0, prev_out: 0 }
    }

    /// Resets filter memory to zero.
    pub fn reset(&mut self) {
        self.prev_in = 0;
        self.prev_out = 0;
    }

    /// Processes one signed input sample (`i16` range) and returns the DC-blocked `i16`.
    #[inline]
    pub fn process(&mut self, input: i32) -> i16 {
        // y[n] = (x[n] - x[n-1]) + (254/256) * y[n-1], stored in Q8 fixed point.
        let diff = i64::from(input - self.prev_in) << 8;
        let out_q8 = diff + ((self.prev_out * 254) >> 8);
        self.prev_in = input;
        self.prev_out = out_q8;
        (out_q8 >> 8).clamp(-32768, 32767) as i16
    }
}

impl Stateful for DcBlocker {
    fn state(&mut self, io: &mut StateIo) {
        self.prev_in.state(io);
        self.prev_out.state(io);
    }
}

/// Helper to construct a plain [`RomEntry`] concisely.
#[must_use]
pub const fn rom(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::NONE }
}

/// Helper to construct a `ROM_LOAD16_BYTE` (`SKIP_1`) [`RomEntry`].
#[must_use]
pub const fn rom_b16(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::SKIP_1 }
}

/// Helper to construct an optional / undumped [`RomEntry`].
#[must_use]
pub const fn rom_opt(
    name: &'static str,
    offset: usize,
    size: usize,
    crc32: u32,
    flags: RomFlags,
) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags }
}
