//! Shared helpers for Data East 16-bit M68000 arcade board drivers.
//!
//! Provides big-endian M68000 RAM/ROM accessors, split 24-bit xBGR888 palette RAM
//! management, direct OKI6295 audio stepping, cycle budget calculation, and active-low
//! cabinet input helpers shared across all 18 DECO 16-bit 68000 board families.

use cab_rom::LoadedRomSet;
use cab_sched::{AudioMixer, Palette};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};

use crate::dataeast::shared::{DecodedGfx, deco_xbgr888_rgba, oki_bank_slice};

/// Decodes planar ROM bytes into indexed tiles with an explicit tile `count`.
///
/// Use this whenever bitplanes combine large `RGN_FRAC` offsets with small intra-tile
/// offsets (such as `[half + 8, half, 8, 0]` or `[half + 4, half, 4, 0]`).
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn decode_planar_gfx(
    rom: &[u8],
    width: usize,
    height: usize,
    count: usize,
    plane_offsets: &[usize],
    x_offsets: &[usize],
    y_offsets: &[usize],
    char_inc: usize,
) -> DecodedGfx {
    if rom.is_empty() || count == 0 || char_inc == 0 || plane_offsets.is_empty() {
        return DecodedGfx { width, height, count: 0, pixels: Vec::new() };
    }
    let tile_pixels = width * height;
    let mut pixels = vec![0u8; count * tile_pixels];
    let planes = plane_offsets.len();

    for tile in 0..count {
        let tile_base = tile * char_inc;
        let dst_base = tile * tile_pixels;
        for (y, &yoff) in y_offsets.iter().take(height).enumerate() {
            let row_dst = dst_base + y * width;
            for (x, &xoff) in x_offsets.iter().take(width).enumerate() {
                let mut pix = 0u8;
                for (p, &poff) in plane_offsets.iter().enumerate() {
                    let bit_pos = tile_base + poff + yoff + xoff;
                    let byte_idx = bit_pos >> 3;
                    if byte_idx < rom.len() {
                        let shift = 7 - (bit_pos & 7);
                        let bit = (rom[byte_idx] >> shift) & 1;
                        pix |= bit << (planes - 1 - p);
                    }
                }
                pixels[row_dst + x] = pix;
            }
        }
    }

    DecodedGfx { width, height, count, pixels }
}

/// Reads an 8-bit byte from a big-endian ROM buffer (wrapped modulo length, `0xFF` if empty).
#[inline]
#[must_use]
pub fn read_rom_u8(rom: &[u8], addr: usize) -> u8 {
    if rom.is_empty() { 0xFF } else { rom[addr % rom.len()] }
}

/// Reads a big-endian 16-bit word from a ROM buffer (aligned to `addr & !1`).
#[inline]
#[must_use]
pub fn read_rom_u16(rom: &[u8], addr: usize) -> u16 {
    if rom.len() < 2 {
        return 0xFFFF;
    }
    let idx = (addr & !1) % rom.len();
    let hi = rom[idx];
    let lo = rom[(idx + 1) % rom.len()];
    u16::from_be_bytes([hi, lo])
}

/// Reads a 16-bit word from a word-addressed RAM slice (masked modulo `ram.len()`).
#[inline]
#[must_use]
pub fn read_word_ram(ram: &[u16], word_offset: usize) -> u16 {
    if ram.is_empty() {
        return 0;
    }
    ram[word_offset % ram.len()]
}

/// Writes a 16-bit word to a word-addressed RAM slice using a 16-bit `mem_mask`.
#[inline]
pub fn write_word_ram(ram: &mut [u16], word_offset: usize, val: u16, mem_mask: u16) {
    if ram.is_empty() {
        return;
    }
    let idx = word_offset % ram.len();
    ram[idx] = (ram[idx] & !mem_mask) | (val & mem_mask);
}

/// Reads a byte from a big-endian word-addressed RAM slice (`even = high byte`, `odd = low byte`).
#[inline]
#[must_use]
pub fn read_word_ram_u8(ram: &[u16], byte_offset: usize) -> u8 {
    let w = read_word_ram(ram, byte_offset >> 1);
    if (byte_offset & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
}

/// Writes a byte to a big-endian word-addressed RAM slice (`even = high byte`, `odd = low byte`).
#[inline]
pub fn write_word_ram_u8(ram: &mut [u16], byte_offset: usize, val: u8) {
    if (byte_offset & 1) == 0 {
        write_word_ram(ram, byte_offset >> 1, u16::from(val) << 8, 0xFF00);
    } else {
        write_word_ram(ram, byte_offset >> 1, u16::from(val), 0x00FF);
    }
}

/// Reads a big-endian 16-bit word from a byte-addressed RAM slice.
#[inline]
#[must_use]
pub fn read_byte_ram_u16(ram: &[u8], byte_offset: usize) -> u16 {
    if ram.len() < 2 {
        return 0;
    }
    let idx = (byte_offset & !1) % ram.len();
    u16::from_be_bytes([ram[idx], ram[(idx + 1) % ram.len()]])
}

/// Writes a big-endian 16-bit word to a byte-addressed RAM slice.
#[inline]
pub fn write_byte_ram_u16(ram: &mut [u8], byte_offset: usize, val: u16) {
    if ram.len() < 2 {
        return;
    }
    let idx = (byte_offset & !1) % ram.len();
    let [hi, lo] = val.to_be_bytes();
    ram[idx] = hi;
    ram[(idx + 1) % ram.len()] = lo;
}

/// Computes CPU cycles per frame scaled by `cpu_speed_percent` (`100` = stock clock).
#[inline]
#[must_use]
pub fn cycles_per_frame(clock_hz: u32, refresh_hz: f64, cpu_speed_percent: u32) -> u64 {
    let pct = cpu_speed_percent.clamp(25, 400);
    ((f64::from(clock_hz) * (f64::from(pct) / 100.0)) / refresh_hz).round().max(1.0) as u64
}

/// The frame a CPU at `cycles` runs next on a `clock_hz` clock scaled by `cpu_speed_percent`, for a
/// screen of `num / den` Hz: `(start, span)` in cycles, `start` -1 at power on. Frames start as
/// VBLANK starts (`crate::frame`).
#[must_use]
pub fn frame_grid(
    cycles: u64,
    clock_hz: u32,
    cpu_speed_percent: u32,
    num: u64,
    den: u64,
) -> (i64, i64) {
    let clock = u64::from(clock_hz) * u64::from(cpu_speed_percent.clamp(25, 400)) / 100;
    let (start, end) = crate::frame::bounds_rate(cycles, clock, num, den);
    (start, end as i64 - start)
}

/// The cycles of a frame of `span` cycles at `num / den` Hz that a VBLANK of `vblank_us`
/// microseconds lasts (a screen set by `set_refresh_hz` and `set_vblank_time`).
#[must_use]
pub fn vblank_span(span: i64, vblank_us: u64, num: u64, den: u64) -> i64 {
    (i128::from(span) * i128::from(vblank_us) * i128::from(num) / (i128::from(den) * 1_000_000))
        as i64
}

/// Computes stereo output frames per video frame for `AudioMixer::begin_frame`.
#[inline]
#[must_use]
pub fn stereo_frames_per_video_frame(sample_rate: u32, refresh_hz: f64) -> usize {
    ((f64::from(sample_rate) / refresh_hz).round() as usize).max(1)
}

/// Loads a required ROM region by name, returning a clear error if absent.
///
/// # Errors
/// Returns an error naming the missing region and ROM set shortname.
pub fn require_region(rom_set: &LoadedRomSet, name: &str) -> Result<Vec<u8>, String> {
    rom_set
        .region(name)
        .map(<[u8]>::to_vec)
        .ok_or_else(|| format!("missing ROM region '{name}' for set '{}'", rom_set.desc.shortname))
}

/// Loads an optional ROM region by name, returning an empty vector if absent.
#[must_use]
pub fn optional_region(rom_set: &LoadedRomSet, name: &str) -> Vec<u8> {
    rom_set.region(name).map(<[u8]>::to_vec).unwrap_or_default()
}

/// Data East 16-bit split 24-bit xBGR888 palette RAM (`lo = GG_RR`, `hi = 00_BB`).
#[derive(Clone, Debug)]
pub struct Deco16Palette {
    /// Low 16-bit palette RAM (`bits 0..7 = R`, `bits 8..15 = G`).
    pub ram_lo: Vec<u16>,
    /// Extended 16-bit palette RAM (`bits 0..7 = B`).
    pub ram_hi: Vec<u16>,
    /// Resolved RGBA8888 palette table.
    pub palette: Palette,
}

impl Deco16Palette {
    /// Creates a new split 24-bit palette with `entries` color slots (e.g., `1024` or `2048`).
    #[must_use]
    pub fn new(entries: usize) -> Self {
        Self {
            ram_lo: vec![0u16; entries],
            ram_hi: vec![0u16; entries],
            palette: Palette::new(entries),
        }
    }

    /// Resets palette RAM to black.
    pub fn reset(&mut self) {
        self.ram_lo.fill(0);
        self.ram_hi.fill(0);
        self.refresh_all();
    }

    /// Reads low palette word (`GG_RR`).
    #[inline]
    #[must_use]
    pub fn read_lo(&self, word_offset: usize) -> u16 {
        read_word_ram(&self.ram_lo, word_offset)
    }

    /// Reads extended palette word (`00_BB`).
    #[inline]
    #[must_use]
    pub fn read_hi(&self, word_offset: usize) -> u16 {
        read_word_ram(&self.ram_hi, word_offset)
    }

    /// Writes low palette word (`GG_RR`) with `mem_mask` and updates the RGBA entry.
    #[inline]
    pub fn write_lo(&mut self, word_offset: usize, data: u16, mem_mask: u16) {
        if self.ram_lo.is_empty() {
            return;
        }
        let idx = word_offset % self.ram_lo.len();
        self.ram_lo[idx] = (self.ram_lo[idx] & !mem_mask) | (data & mem_mask);
        self.update_entry(idx);
    }

    /// Writes extended palette word (`00_BB`) with `mem_mask` and updates the RGBA entry.
    #[inline]
    pub fn write_hi(&mut self, word_offset: usize, data: u16, mem_mask: u16) {
        if self.ram_hi.is_empty() {
            return;
        }
        let idx = word_offset % self.ram_hi.len();
        self.ram_hi[idx] = (self.ram_hi[idx] & !mem_mask) | (data & mem_mask);
        self.update_entry(idx);
    }

    /// Writes a non-split 16-bit xBGR888 palette word where `lo_is_odd`:
    /// - when `lo_is_odd == true`: even word = `00_BB` (hi), odd word = `GG_RR` (lo) (big-endian 32-bit `00BBGGRR`)
    /// - when `lo_is_odd == false`: even word = `GG_RR` (lo), odd word = `00_BB` (hi)
    #[inline]
    pub fn write_32_half(&mut self, word_offset: usize, data: u16, mem_mask: u16, lo_is_odd: bool) {
        let entry = word_offset >> 1;
        let is_lo = if lo_is_odd { (word_offset & 1) == 1 } else { (word_offset & 1) == 0 };
        if is_lo {
            self.write_lo(entry, data, mem_mask);
        } else {
            self.write_hi(entry, data, mem_mask);
        }
    }

    /// Reads a non-split 16-bit xBGR888 palette word matching [`Self::write_32_half`].
    #[inline]
    #[must_use]
    pub fn read_32_half(&self, word_offset: usize, lo_is_odd: bool) -> u16 {
        let entry = word_offset >> 1;
        let is_lo = if lo_is_odd { (word_offset & 1) == 1 } else { (word_offset & 1) == 0 };
        if is_lo { self.read_lo(entry) } else { self.read_hi(entry) }
    }

    /// Writes a 12-bit xBGR444 palette word (`bits 0..3 = R`, `4..7 = G`, `8..11 = B`) into `ram_lo`
    /// and updates the RGBA entry (used by `tumbleb` and 12-bit DECO16 bootlegs).
    #[inline]
    pub fn write_xbgr444(&mut self, word_offset: usize, data: u16, mem_mask: u16) {
        if self.ram_lo.is_empty() {
            return;
        }
        let idx = word_offset % self.ram_lo.len();
        let w = (self.ram_lo[idx] & !mem_mask) | (data & mem_mask);
        self.ram_lo[idx] = w;
        let r = ((w & 0x000F) as u8) * 17;
        let g = (((w >> 4) & 0x000F) as u8) * 17;
        let b = (((w >> 8) & 0x000F) as u8) * 17;
        self.palette.set_rgb(idx, r, g, b);
    }

    /// Refreshes all palette entries assuming 12-bit xBGR444 format in `ram_lo`.
    pub fn refresh_all_xbgr444(&mut self) {
        for idx in 0..self.ram_lo.len() {
            let w = self.ram_lo[idx];
            let r = ((w & 0x000F) as u8) * 17;
            let g = (((w >> 4) & 0x000F) as u8) * 17;
            let b = (((w >> 8) & 0x000F) as u8) * 17;
            self.palette.set_rgb(idx, r, g, b);
        }
    }

    /// Refreshes a single 24-bit xBGR888 RGBA entry from `ram_lo` + `ram_hi`.
    #[inline]
    pub fn update_entry(&mut self, idx: usize) {
        let [r, g, b, _] = deco_xbgr888_rgba(self.ram_lo[idx], self.ram_hi[idx]);
        self.palette.set_rgb(idx, r, g, b);
    }

    /// Recomputes every 24-bit xBGR888 entry in `palette` from `ram_lo` + `ram_hi`.
    pub fn refresh_all(&mut self) {
        for idx in 0..self.ram_lo.len() {
            self.update_entry(idx);
        }
    }
}

impl Stateful for Deco16Palette {
    fn state(&mut self, io: &mut StateIo) {
        self.ram_lo.state(io);
        self.ram_hi.state(io);
        if io.loading() {
            self.refresh_all();
        }
    }
}

/// Standalone OKI MSM6295 chip runner with bank switching and native-rate audio resampling.
#[derive(Clone, Debug)]
pub struct OkiChipRunner {
    /// OKI MSM6295 ADPCM synthesizer.
    pub oki: Oki6295,
    /// Full sample ROM bytes.
    pub rom: Vec<u8>,
    /// Active 256 KiB bank index.
    pub bank: usize,
    /// Chip master clock in Hz.
    pub clock_hz: u32,
    /// Fractional sample accumulator (Q16).
    frac: u64,
    /// Reusable mono sample scratch buffer.
    buf: Vec<i16>,
}

impl OkiChipRunner {
    /// Creates a new OKI6295 runner with configured `clock_hz`, `pin7_high`, and `rom`.
    #[must_use]
    pub fn new(clock_hz: u32, pin7_high: bool, rom: Vec<u8>) -> Self {
        Self {
            oki: Oki6295::new(pin7_high),
            rom,
            bank: 0,
            clock_hz,
            frac: 0,
            buf: Vec::with_capacity(1024),
        }
    }

    /// Resets the OKI chip, bank index, and fractional accumulator.
    pub fn reset(&mut self) {
        self.oki.reset();
        self.bank = 0;
        self.frac = 0;
    }

    /// Reads the OKI6295 busy status register.
    #[inline]
    #[must_use]
    pub fn read_status(&self) -> u8 {
        self.oki.read_status()
    }

    /// Writes a command byte to the OKI6295 using the currently selected 256 KiB ROM bank.
    #[inline]
    pub fn write(&mut self, data: u8) {
        let slice = oki_bank_slice(&self.rom, self.bank);
        self.oki.write(data, slice);
    }

    /// Steps the OKI6295 for one video frame (`refresh_hz`) and mixes into `mixer`.
    pub fn step_frame(
        &mut self,
        refresh_hz: f64,
        render_audio: bool,
        mixer: &mut AudioMixer,
        gain_q8: i32,
    ) {
        if self.clock_hz == 0 {
            return;
        }
        let native_rate = f64::from(self.clock_hz) / f64::from(self.oki.clocks_per_sample());
        let step_q16 = ((native_rate / refresh_hz) * 65536.0) as u64;
        self.frac += step_q16;
        let count = (self.frac >> 16) as usize;
        self.frac &= 0xFFFF;

        self.buf.clear();
        let slice = oki_bank_slice(&self.rom, self.bank);
        for _ in 0..count {
            let s = self.oki.step_sample(slice);
            if render_audio {
                self.buf.push(s);
            }
        }
        if render_audio && !self.buf.is_empty() {
            mixer.mix_resampled_mono(&self.buf, gain_q8);
        }
    }
}

impl Stateful for OkiChipRunner {
    fn state(&mut self, io: &mut StateIo) {
        self.oki.state(io);
        let mut b = self.bank as u32;
        b.state(io);
        self.bank = b as usize;
        self.frac.state(io);
    }
}
