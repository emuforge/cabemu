//! Shared hardware primitives for Pre-CPS 8-bit Capcom and Mitchell arcade boards.
//!
//! Includes:
//! - General Capcom Kabuki Z80 decryption (derived from audited MAME `mame0289`
//!   `src/mame/capcom/kabuki.cpp`, BSD-3-Clause, copyright Nicola Salmoria).
//! - Copyright-free Yamaha YM2413 (OPLL) default instrument patches (derived from
//!   audited MAME `mame0289` `3rdparty/ymfm/src/ymfm_opl.cpp`, BSD-3-Clause).
//! - General MAME-layout planar/chunky tile & sprite decoder (`GfxLayout` / `DecodedGfx`).
//! - Shared Capcom 4-bit resistor/PROM palette builders and RGB444 helpers.
//! - Reusable Capcom dual-YM2203 (OPN) Z80 sound board (`OpnSoundBoard`).
//! - Reusable Capcom dual-AY-3-8910 Z80 sound board (`AySoundBoard`).

use cab_sched::levels::{SN76489, YM2203_FM, YM2203_SSG, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_sn76489::{Kind as SnKind, Psg as Sn76489};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_ym2203::Ym2203;
use forge_ym2413::Patches;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

/// Standard copyright-free Yamaha YM2413 (OPLL) built-in instrument patches
/// (15 melodic voices + 3 rhythm instruments) from audited MAME `mame0289`
/// `3rdparty/ymfm/src/ymfm_opl.cpp` (BSD-3-Clause; David Viens / Hubert Lamontagne).
pub const YM2413_PATCHES: Patches = [
    [0x71, 0x61, 0x1E, 0x17, 0xEF, 0x7F, 0x00, 0x17], // Violin
    [0x13, 0x41, 0x1A, 0x0D, 0xF8, 0xF7, 0x23, 0x13], // Guitar
    [0x13, 0x01, 0x99, 0x00, 0xF2, 0xC4, 0x11, 0x23], // Piano
    [0x31, 0x61, 0x0E, 0x07, 0x98, 0x64, 0x70, 0x27], // Flute
    [0x22, 0x21, 0x1E, 0x06, 0xBF, 0x76, 0x00, 0x28], // Clarinet
    [0x31, 0x22, 0x16, 0x05, 0xE0, 0x71, 0x0F, 0x18], // Oboe
    [0x21, 0x61, 0x1D, 0x07, 0x82, 0x8F, 0x10, 0x07], // Trumpet
    [0x23, 0x21, 0x2D, 0x14, 0xFF, 0x7F, 0x00, 0x07], // Organ
    [0x41, 0x61, 0x1B, 0x06, 0x64, 0x65, 0x10, 0x17], // Horn
    [0x61, 0x61, 0x0B, 0x18, 0x85, 0xFF, 0x81, 0x07], // Synthesizer
    [0x13, 0x01, 0x83, 0x11, 0xFA, 0xE4, 0x10, 0x04], // Harpsichord
    [0x17, 0x81, 0x23, 0x07, 0xF8, 0xF8, 0x22, 0x12], // Vibraphone
    [0x61, 0x50, 0x0C, 0x05, 0xF2, 0xF5, 0x29, 0x42], // Synthesizer Bass
    [0x01, 0x01, 0x54, 0x03, 0xC3, 0x92, 0x03, 0x02], // Acoustic Bass
    [0x41, 0x41, 0x89, 0x03, 0xF1, 0xE5, 0x11, 0x13], // Electric Guitar
    [0x01, 0x01, 0x18, 0x0F, 0xDF, 0xF8, 0x6A, 0x6D], // Rhythm 1 (Bass Drum)
    [0x01, 0x01, 0x00, 0x00, 0xC8, 0xD8, 0xA7, 0x48], // Rhythm 2 (Hi-Hat / Snare)
    [0x05, 0x01, 0x00, 0x00, 0xF8, 0xAA, 0x59, 0x55], // Rhythm 3 (Tom-Tom / Top Cymbal)
];

/// Kabuki Z80 decryption key tuple `(swap_key1, swap_key2, addr_key, xor_key)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KabukiKey {
    /// First 32-bit bit-swap permutation key (low 8 bits of address selector).
    pub swap_key1: u32,
    /// Second 32-bit bit-swap permutation key (high 8 bits of address selector).
    pub swap_key2: u32,
    /// 16-bit address offset key.
    pub addr_key: u16,
    /// 8-bit XOR mask key.
    pub xor_key: u8,
}

impl KabukiKey {
    /// Constructs a new Kabuki key tuple.
    #[must_use]
    pub const fn new(swap_key1: u32, swap_key2: u32, addr_key: u16, xor_key: u8) -> Self {
        Self { swap_key1, swap_key2, addr_key, xor_key }
    }
}

#[inline]
fn kabuki_bitswap1(mut src: u8, key: u16, select: u8) -> u8 {
    if (select & (1 << (key & 7))) != 0 {
        src = (src & 0xFC) | ((src & 0x01) << 1) | ((src & 0x02) >> 1);
    }
    if (select & (1 << ((key >> 4) & 7))) != 0 {
        src = (src & 0xF3) | ((src & 0x04) << 1) | ((src & 0x08) >> 1);
    }
    if (select & (1 << ((key >> 8) & 7))) != 0 {
        src = (src & 0xCF) | ((src & 0x10) << 1) | ((src & 0x20) >> 1);
    }
    if (select & (1 << ((key >> 12) & 7))) != 0 {
        src = (src & 0x3F) | ((src & 0x40) << 1) | ((src & 0x80) >> 1);
    }
    src
}

#[inline]
fn kabuki_bitswap2(mut src: u8, key: u16, select: u8) -> u8 {
    if (select & (1 << ((key >> 12) & 7))) != 0 {
        src = (src & 0xFC) | ((src & 0x01) << 1) | ((src & 0x02) >> 1);
    }
    if (select & (1 << ((key >> 8) & 7))) != 0 {
        src = (src & 0xF3) | ((src & 0x04) << 1) | ((src & 0x08) >> 1);
    }
    if (select & (1 << ((key >> 4) & 7))) != 0 {
        src = (src & 0xCF) | ((src & 0x10) << 1) | ((src & 0x20) >> 1);
    }
    if (select & (1 << (key & 7))) != 0 {
        src = (src & 0x3F) | ((src & 0x40) << 1) | ((src & 0x80) >> 1);
    }
    src
}

#[inline]
fn kabuki_bytedecode(src: u8, key: KabukiKey, select: u16) -> u8 {
    let sel_lo = (select & 0xFF) as u8;
    let sel_hi = (select >> 8) as u8;
    let mut v = kabuki_bitswap1(src, (key.swap_key1 & 0xFFFF) as u16, sel_lo);
    v = v.rotate_left(1);
    v = kabuki_bitswap2(v, (key.swap_key1 >> 16) as u16, sel_lo);
    v ^= key.xor_key;
    v = v.rotate_left(1);
    v = kabuki_bitswap2(v, (key.swap_key2 & 0xFFFF) as u16, sel_hi);
    v = v.rotate_left(1);
    kabuki_bitswap1(v, (key.swap_key2 >> 16) as u16, sel_hi)
}

/// Decodes a single contiguous block of Kabuki-encrypted Z80 ROM into `(opcodes, data)` buffers.
pub fn kabuki_decode_block(
    src: &[u8],
    dest_op: &mut [u8],
    dest_data: &mut [u8],
    base_addr: u16,
    key: KabukiKey,
) {
    let len = src.len().min(dest_op.len()).min(dest_data.len());
    for i in 0..len {
        let byte = src[i];
        let addr = base_addr.wrapping_add(i as u16);
        let sel_op = addr.wrapping_add(key.addr_key);
        dest_op[i] = kabuki_bytedecode(byte, key, sel_op);
        let sel_data = (addr ^ 0x1FC0).wrapping_add(key.addr_key).wrapping_add(1);
        dest_data[i] = kabuki_bytedecode(byte, key, sel_data);
    }
}

/// Decodes a Mitchell-layout Kabuki ROM (`0x0000..0x8000` fixed at `$0000`, plus all 16 KiB
/// banks starting at `0x10000` mapped at `$8000`) into separate `(opcodes, data)` vectors.
#[must_use]
pub fn mitchell_decode(raw: &[u8], key: KabukiKey) -> (Vec<u8>, Vec<u8>) {
    let size = raw.len();
    let mut opcodes = raw.to_vec();
    let mut data = raw.to_vec();

    let fixed_len = size.min(0x8000);
    kabuki_decode_block(
        &raw[..fixed_len],
        &mut opcodes[..fixed_len],
        &mut data[..fixed_len],
        0x0000,
        key,
    );

    if size > 0x10000 {
        let num_banks = (size - 0x10000) / 0x4000;
        for bank in 0..num_banks {
            let off = 0x10000 + bank * 0x4000;
            kabuki_decode_block(
                &raw[off..off + 0x4000],
                &mut opcodes[off..off + 0x4000],
                &mut data[off..off + 0x4000],
                0x8000,
                key,
            );
        }
    }
    (opcodes, data)
}

/// Scales a nominal per-frame cycle budget by `DriverConfig::cpu_speed_percent` (`50..=400`).
#[inline]
#[must_use]
pub fn scale_cycles(base_cycles: u64, speed_percent: u32) -> u64 {
    let pct = u64::from(speed_percent.clamp(25, 400));
    ((base_cycles * pct) / 100).max(1)
}

/// A frame of `lines` scanlines on the main CPU's clock, counted from VBLANK start
/// (`crate::frame`): `frame` cycles long, starting at `start` and ending at `end`.
#[derive(Clone, Copy, Debug)]
pub struct LineGrid {
    /// Cycle the frame starts at (`-1` for the first).
    pub start: i64,
    /// Cycle the frame ends at.
    pub end: u64,
    /// Cycles in a frame.
    pub frame: u64,
    /// Scanlines in a frame.
    pub lines: u32,
    /// The scanline VBLANK starts at (the frame's first).
    pub vblank: u32,
}

impl LineGrid {
    /// The frame a CPU at `cycles` runs next.
    #[must_use]
    pub fn new(cycles: u64, frame: u64, lines: u32, vblank: u32) -> Self {
        let (start, end) = crate::frame::bounds(cycles, frame);
        Self { start, end, frame, lines, vblank }
    }

    /// The scanline that the frame's `i`th line is.
    #[must_use]
    pub const fn scanline(&self, i: u32) -> u32 {
        (self.vblank + i) % self.lines
    }

    /// Whether the frame's `i`th line has been reached since power on: MAME's scanline
    /// timers first fire at their first line after power on, which starts at VBLANK.
    #[must_use]
    pub const fn live(&self, i: u32) -> bool {
        self.start >= 0 || i >= self.lines - self.vblank
    }

    /// The cycle the frame's `i`th line ends at (where line `i + 1` starts).
    #[must_use]
    pub fn line_end(&self, i: u32) -> u64 {
        if i + 1 >= self.lines {
            self.end
        } else {
            crate::frame::at(self.start, self.frame * u64::from(i + 1) / u64::from(self.lines))
        }
    }
}

/// Expands a 4-bit color nibble (`0..=15`) to an 8-bit channel (`0..=255`).
#[inline]
#[must_use]
pub const fn pal4bit(v: u8) -> u8 {
    let c = v & 0x0F;
    (c << 4) | c
}

/// Converts standard Capcom 12-bit RGB444 `(hi = RRRR_GGGG, lo = BBBB_xxxx)` into RGBA8888.
#[inline]
#[must_use]
pub const fn capcom_rgb444_rg_b(rg: u8, b_hi: u8) -> [u8; 4] {
    [pal4bit(rg >> 4), pal4bit(rg), pal4bit(b_hi >> 4), 0xFF]
}

/// Converts standard Capcom 12-bit RGB444 `(hi = xxxx_RRRR, lo = GGGG_BBBB)` into RGBA8888.
#[inline]
#[must_use]
pub const fn capcom_rgb444_r_gb(r_lo: u8, gb: u8) -> [u8; 4] {
    [pal4bit(r_lo), pal4bit(gb >> 4), pal4bit(gb), 0xFF]
}

/// Populates a [`Palette`] from three contiguous 256-byte 4-bit R/G/B PROM banks
/// (`proms[0..256]` = R, `proms[256..512]` = G, `proms[512..768]` = B).
pub fn load_rgb444_proms(palette: &mut Palette, proms: &[u8]) {
    let count = palette.len().min(256);
    for i in 0..count {
        let r = proms.get(i).copied().unwrap_or(0);
        let g = proms.get(256 + i).copied().unwrap_or(0);
        let b = proms.get(512 + i).copied().unwrap_or(0);
        palette.set_rgb(i, pal4bit(r), pal4bit(g), pal4bit(b));
    }
}

/// Populates a [`Palette`] from 3 separate R/G/B PROM slices of length `count`.
pub fn load_rgb444_prom_slices(palette: &mut Palette, r_prom: &[u8], g_prom: &[u8], b_prom: &[u8]) {
    let count = palette.len().min(r_prom.len()).min(g_prom.len()).min(b_prom.len());
    for i in 0..count {
        palette.set_rgb(i, pal4bit(r_prom[i]), pal4bit(g_prom[i]), pal4bit(b_prom[i]));
    }
}

/// MAME-compatible bit-offset graphics layout specification for decoding planar/chunky ROMs.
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

/// Pre-decoded chunky tile/sprite set (`1` byte per pixel, `0..(1 << planes)`).
#[derive(Clone, Debug)]
pub struct DecodedGfx {
    /// Width of one tile in pixels.
    pub width: usize,
    /// Height of one tile in pixels.
    pub height: usize,
    /// Number of decoded tiles.
    pub count: usize,
    /// Contiguous chunky pixel storage (`count * width * height` bytes).
    pixels: Vec<u8>,
}

impl DecodedGfx {
    /// Decodes a ROM slice using a MAME-style bit-offset [`GfxLayout`].
    ///
    /// If `rom` is smaller than one tile or `char_increment == 0`, returns an empty set with
    /// one blank tile so indexing never panics.
    #[must_use]
    pub fn decode(rom: &[u8], layout: &GfxLayout<'_>) -> Self {
        let total_bits = rom.len() * 8;
        let max_plane = layout.plane_offsets.iter().copied().max().unwrap_or(0);
        let max_x = layout.x_offsets.iter().copied().max().unwrap_or(0);
        let max_y = layout.y_offsets.iter().copied().max().unwrap_or(0);
        let tile_span_bits = max_plane + max_x + max_y + 1;

        let count = if layout.char_increment == 0 || total_bits < tile_span_bits {
            0
        } else {
            // Compute how many tiles fit in the ROM (matching RGN_FRAC / total / charincrement).
            let rem = total_bits - max_plane;
            rem / layout.char_increment
        };
        let count = count.max(1);
        let tile_pixels = layout.width * layout.height;
        let mut pixels = vec![0u8; count * tile_pixels];
        let planes = layout.plane_offsets.len();

        for tile_idx in 0..count {
            let tile_base_bit = tile_idx * layout.char_increment;
            let dst_base = tile_idx * tile_pixels;
            for (y, &y_off) in layout.y_offsets.iter().enumerate() {
                let row_dst = dst_base + y * layout.width;
                for (x, &x_off) in layout.x_offsets.iter().enumerate() {
                    let mut color = 0u8;
                    for (p, &p_off) in layout.plane_offsets.iter().enumerate() {
                        let bit = tile_base_bit + p_off + y_off + x_off;
                        let byte_idx = bit >> 3;
                        if byte_idx < rom.len() {
                            let bit_in_byte = 7 - (bit & 7);
                            if ((rom[byte_idx] >> bit_in_byte) & 1) != 0 {
                                color |= 1u8 << (planes - 1 - p);
                            }
                        }
                    }
                    pixels[row_dst + x] = color;
                }
            }
        }

        Self { width: layout.width, height: layout.height, count, pixels }
    }

    /// Decodes a ROM slice with an explicit tile count (matching MAME `total`).
    #[must_use]
    pub fn decode_count(rom: &[u8], layout: &GfxLayout<'_>, total: usize) -> Self {
        let count = total.max(1);
        let tile_pixels = layout.width * layout.height;
        let mut pixels = vec![0u8; count * tile_pixels];
        let planes = layout.plane_offsets.len();

        for tile_idx in 0..count {
            let tile_base_bit = tile_idx * layout.char_increment;
            let dst_base = tile_idx * tile_pixels;
            for (y, &y_off) in layout.y_offsets.iter().enumerate() {
                let row_dst = dst_base + y * layout.width;
                for (x, &x_off) in layout.x_offsets.iter().enumerate() {
                    let mut color = 0u8;
                    for (p, &p_off) in layout.plane_offsets.iter().enumerate() {
                        let bit = tile_base_bit + p_off + y_off + x_off;
                        let byte_idx = bit >> 3;
                        if byte_idx < rom.len() {
                            let bit_in_byte = 7 - (bit & 7);
                            if ((rom[byte_idx] >> bit_in_byte) & 1) != 0 {
                                color |= 1u8 << (planes - 1 - p);
                            }
                        }
                    }
                    pixels[row_dst + x] = color;
                }
            }
        }

        Self { width: layout.width, height: layout.height, count, pixels }
    }

    /// Returns the chunky pixel slice (`width * height` bytes) for tile `code` (wrapped modulo `count`).
    #[inline]
    #[must_use]
    pub fn tile(&self, code: usize) -> &[u8] {
        let idx = code % self.count;
        let sz = self.width * self.height;
        &self.pixels[idx * sz..(idx + 1) * sz]
    }
}

/// Blits a decoded tile/sprite using a color lookup table (PROM) mapping `(color_base + pen)` to palette index.
#[allow(clippy::too_many_arguments)]
pub fn blit_with_clut(
    fb: &mut Framebuffer,
    dst_x: i32,
    dst_y: i32,
    gfx: &DecodedGfx,
    code: usize,
    palette: &Palette,
    clut: &[u8],
    clut_base: usize,
    clut_mask: u8,
    palette_offset: usize,
    transparent: Option<u8>,
    flip_x: bool,
    flip_y: bool,
    prio: u8,
) {
    let pixels = gfx.tile(code);
    let w = gfx.width;
    let h = gfx.height;
    let fb_w = fb.width() as i32;
    let fb_h = fb.height() as i32;
    for ty in 0..h {
        let py = dst_y + ty as i32;
        if py < 0 || py >= fb_h {
            continue;
        }
        let sy = if flip_y { h - 1 - ty } else { ty };
        let src_row = sy * w;
        for tx in 0..w {
            let px = dst_x + tx as i32;
            if px < 0 || px >= fb_w {
                continue;
            }
            let sx = if flip_x { w - 1 - tx } else { tx };
            let pen = pixels[src_row + sx];
            if transparent == Some(pen) {
                continue;
            }
            let entry = clut.get(clut_base + usize::from(pen)).copied().unwrap_or(pen) & clut_mask;
            let color = palette.get(palette_offset + usize::from(entry));
            fb.put_pixel_prio(px, py, color, prio);
        }
    }
}

/// Address map configuration for the Capcom dual-YM2203 (OPN) Z80 sound board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpnMapKind {
    /// Commando: ROM `0000-3FFF`, RAM `4000-47FF`, latch `6000`, YM1 `8000-8001`, YM2 `8002-8003`.
    Commando,
    /// Standard Capcom (GnG, Gun.Smoke, Legendary Wings, 1943, Black Tiger):
    /// ROM `0000-7FFF`, RAM `C000-C7FF`, latch `C800`, YM1 `E000-E001`, YM2 `E002-E003`.
    Standard,
    /// Speed Rumbler: ROM `0000-7FFF`, YM1 `8000-8001`, YM2 `A000-A001`, RAM `C000-C7FF`, latch `E000`.
    Srumbler,
    /// Side Arms: ROM `0000-7FFF`, RAM `C000-C7FF`, latch `D000`, YM1 `F000-F001`, YM2 `F002-F003`.
    Sidearms,
}

/// IRQ mode for the Capcom dual-YM2203 sound Z80.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpnIrqMode {
    /// Periodic IRQ fired `irqs_per_frame` times per video frame (e.g. 4 for ~240 Hz).
    Periodic(u32),
    /// Driven directly by YM2203 #1's Timer A / Timer B IRQ line.
    Ym1Timer,
}

/// Configuration for [`OpnSoundBoard`].
#[derive(Clone, Copy, Debug)]
pub struct OpnSoundConfig {
    /// Z80 CPU clock in Hz.
    pub cpu_clock_hz: u64,
    /// YM2203 master input clock in Hz.
    pub ym_clock_hz: u64,
    /// Video frame refresh rate in Hz.
    pub refresh_hz: f64,
    /// Memory map variant.
    pub map_kind: OpnMapKind,
    /// Sound Z80 IRQ source.
    pub irq_mode: OpnIrqMode,
    /// Whether reads from YM1/YM2 return status/data (needed by Side Arms, Black Tiger, etc.).
    pub ym_readable: bool,
    /// Whether `0xE006` read triggers Avengers soundlatch ack (clears NMI/pending).
    pub avengers_ack: bool,
    /// MAME's route of each YM2203's FM output.
    pub fm_route: f64,
    /// The same for each SSG output.
    pub ssg_route: f64,
}

struct OpnBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x800],
    ym1: &'a mut Ym2203,
    ym2: &'a mut Ym2203,
    soundlatch: &'a mut u8,
    mcu_latch: &'a mut u8,
    latch_ack: &'a mut bool,
    irq_pending: &'a mut bool,
    cfg: OpnSoundConfig,
}

impl Z80Bus for OpnBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match self.cfg.map_kind {
            OpnMapKind::Commando => match addr {
                0x0000..=0x3FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0x4000..=0x47FF => self.ram[usize::from(addr & 0x7FF)],
                0x6000 => *self.soundlatch,
                0x8000..=0x8001 if self.cfg.ym_readable => self.ym1.read_port((addr & 1) as u8),
                0x8002..=0x8003 if self.cfg.ym_readable => self.ym2.read_port((addr & 1) as u8),
                _ => 0xFF,
            },
            OpnMapKind::Standard => match addr {
                0x0000..=0x7FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0xC000..=0xC7FF => self.ram[usize::from(addr & 0x7FF)],
                0xC800 => *self.soundlatch,
                0xD800 => *self.mcu_latch,
                0xE000..=0xE001 if self.cfg.ym_readable => self.ym1.read_port((addr & 1) as u8),
                0xE002..=0xE003 if self.cfg.ym_readable => self.ym2.read_port((addr & 1) as u8),
                0xE006 if self.cfg.avengers_ack => {
                    *self.latch_ack = true;
                    0xFF
                }
                _ => 0xFF,
            },
            OpnMapKind::Srumbler => match addr {
                0x0000..=0x7FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0x8000..=0x8001 if self.cfg.ym_readable => self.ym1.read_port((addr & 1) as u8),
                0xA000..=0xA001 if self.cfg.ym_readable => self.ym2.read_port((addr & 1) as u8),
                0xC000..=0xC7FF => self.ram[usize::from(addr & 0x7FF)],
                0xE000 => *self.soundlatch,
                _ => 0xFF,
            },
            OpnMapKind::Sidearms => match addr {
                0x0000..=0x7FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0xC000..=0xC7FF => self.ram[usize::from(addr & 0x7FF)],
                0xD000 => *self.soundlatch,
                0xF000..=0xF001 => self.ym1.read_port((addr & 1) as u8),
                0xF002..=0xF003 => self.ym2.read_port((addr & 1) as u8),
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match self.cfg.map_kind {
            OpnMapKind::Commando => match addr {
                0x4000..=0x47FF => self.ram[usize::from(addr & 0x7FF)] = val,
                0x8000..=0x8001 => self.ym1.write_port((addr & 1) as u8, val),
                0x8002..=0x8003 => self.ym2.write_port((addr & 1) as u8, val),
                _ => {}
            },
            OpnMapKind::Standard => match addr {
                0xC000..=0xC7FF => self.ram[usize::from(addr & 0x7FF)] = val,
                0xD800 => *self.mcu_latch = val,
                0xE000..=0xE001 => self.ym1.write_port((addr & 1) as u8, val),
                0xE002..=0xE003 => self.ym2.write_port((addr & 1) as u8, val),
                _ => {}
            },
            OpnMapKind::Srumbler => match addr {
                0x8000..=0x8001 => self.ym1.write_port((addr & 1) as u8, val),
                0xA000..=0xA001 => self.ym2.write_port((addr & 1) as u8, val),
                0xC000..=0xC7FF => self.ram[usize::from(addr & 0x7FF)] = val,
                _ => {}
            },
            OpnMapKind::Sidearms => match addr {
                0xC000..=0xC7FF => self.ram[usize::from(addr & 0x7FF)] = val,
                0xF000..=0xF001 => self.ym1.write_port((addr & 1) as u8, val),
                0xF002..=0xF003 => self.ym2.write_port((addr & 1) as u8, val),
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
        match self.cfg.irq_mode {
            OpnIrqMode::Periodic(_) => *self.irq_pending,
            OpnIrqMode::Ym1Timer => self.ym1.irq(),
        }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        if matches!(self.cfg.irq_mode, OpnIrqMode::Periodic(_)) {
            *self.irq_pending = false;
        }
        0xFF
    }
}

/// Reusable Capcom dual-YM2203 Z80 sound subsystem.
#[derive(Clone)]
pub struct OpnSoundBoard {
    cfg: OpnSoundConfig,
    rom: Vec<u8>,
    cpu: Z80Cpu,
    ram: [u8; 0x800],
    ym1: Ym2203,
    ym2: Ym2203,
    soundlatch: u8,
    mcu_latch: u8,
    latch_ack: bool,
    irq_pending: bool,
    reset_held: bool,
    ym_clock_accum: u64,
    sample_frac: u64,
    frame_buf: Vec<i16>,
    mixer: AudioMixer,
}

impl OpnSoundBoard {
    /// Creates a new dual-YM2203 sound board with the given ROM and configuration.
    #[must_use]
    pub fn new(rom: Vec<u8>, cfg: OpnSoundConfig) -> Self {
        Self {
            cfg,
            rom,
            cpu: crate::z80::power_on(),
            ram: [0; 0x800],
            ym1: Ym2203::new(),
            ym2: Ym2203::new(),
            soundlatch: 0,
            mcu_latch: 0,
            latch_ack: false,
            irq_pending: false,
            reset_held: false,
            ym_clock_accum: 0,
            sample_frac: 0,
            frame_buf: Vec::with_capacity(2048),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        }
    }

    /// Resets the sound CPU, RAM, latches, and both YM2203 chips.
    pub fn reset(&mut self) {
        self.cpu.reset();
        self.ram.fill(0);
        self.ym1.reset();
        self.ym2.reset();
        self.soundlatch = 0;
        self.mcu_latch = 0;
        self.latch_ack = false;
        self.irq_pending = false;
        self.reset_held = false;
        self.ym_clock_accum = 0;
        self.sample_frac = 0;
        self.frame_buf.clear();
        self.mixer.reset();
    }

    /// Writes a command byte from the main CPU into the sound latch.
    #[inline]
    pub fn write_latch(&mut self, val: u8) {
        self.soundlatch = val;
    }

    /// Writes a command byte and triggers an NMI on the sound CPU (used by Avengers).
    #[inline]
    pub fn write_latch_nmi(&mut self, val: u8) {
        self.soundlatch = val;
        self.latch_ack = false;
        self.cpu.nmi();
    }

    /// Reads the current sound latch value.
    #[inline]
    #[must_use]
    pub const fn read_latch(&self) -> u8 {
        self.soundlatch
    }

    /// Pulses an NMI on the sound Z80.
    #[inline]
    pub fn pulse_nmi(&mut self) {
        self.cpu.nmi();
    }

    /// Asserts or releases the sound CPU reset line (`true` = held in reset).
    pub fn set_reset(&mut self, held: bool) {
        if held && !self.reset_held {
            self.cpu.reset();
            self.ym1.reset();
            self.ym2.reset();
            self.irq_pending = false;
        }
        self.reset_held = held;
    }

    /// Advances the sound board by one video frame and returns mixed stereo PCM samples.
    pub fn step_frame(&mut self, render_audio: bool) -> &[i16] {
        let out_frames = self.output_frames_this_step();
        self.mixer.begin_frame(out_frames);
        self.frame_buf.clear();

        let total_cpu_cycles =
            ((self.cfg.cpu_clock_hz as f64) / self.cfg.refresh_hz).round() as u64;
        let slices: u64 = match self.cfg.irq_mode {
            OpnIrqMode::Periodic(n) => u64::from(n.max(4) * 4),
            OpnIrqMode::Ym1Timer => 32,
        };
        let irq_interval: u64 = match self.cfg.irq_mode {
            OpnIrqMode::Periodic(n) if n > 0 => slices / u64::from(n),
            _ => 0,
        };

        let fm = route(self.cfg.fm_route, YM2203_FM);
        let ssg = route(self.cfg.ssg_route, YM2203_SSG);
        let mut prev_cpu_cycles = 0u64;
        for slice in 0..slices {
            if irq_interval > 0 && (slice % irq_interval) == 0 {
                self.irq_pending = true;
            }
            let target_rel = total_cpu_cycles * (slice + 1) / slices;
            let delta_cpu = target_rel - prev_cpu_cycles;
            prev_cpu_cycles = target_rel;

            if !self.reset_held {
                let target_abs = self.cpu.cycles().saturating_add(delta_cpu);
                let mut bus = OpnBus {
                    rom: &self.rom,
                    ram: &mut self.ram,
                    ym1: &mut self.ym1,
                    ym2: &mut self.ym2,
                    soundlatch: &mut self.soundlatch,
                    mcu_latch: &mut self.mcu_latch,
                    latch_ack: &mut self.latch_ack,
                    irq_pending: &mut self.irq_pending,
                    cfg: self.cfg,
                };
                self.cpu.run(&mut bus, target_abs);
            }

            // Step both YM2203 chips in lockstep with CPU slice.
            self.ym_clock_accum += delta_cpu * self.cfg.ym_clock_hz;
            let ym_clocks_per_step =
                u64::from(self.ym1.clocks_per_sample()) * self.cfg.cpu_clock_hz;
            while self.ym_clock_accum >= ym_clocks_per_step {
                self.ym_clock_accum -= ym_clocks_per_step;
                if render_audio {
                    let mixed = (self.ym1.step_sample_mixed(fm, ssg)
                        + self.ym2.step_sample_mixed(fm, ssg))
                        >> 1;
                    let mixed = mixed.clamp(-32768, 32767) as i16;
                    self.frame_buf.push(mixed);
                } else {
                    self.ym1.step_timers_only(1);
                    self.ym2.step_timers_only(1);
                }
            }
        }

        if render_audio && !self.frame_buf.is_empty() {
            self.mixer.mix_resampled_mono(&self.frame_buf, 512);
        }
        self.mixer.finish_frame(false)
    }

    /// Returns the last generated interleaved stereo PCM samples.
    #[inline]
    #[must_use]
    pub fn samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn output_frames_this_step(&mut self) -> usize {
        // Exact fixed-point fractional accumulator: rate / refresh_hz.
        let hz_milli = (self.cfg.refresh_hz * 1000.0).round() as u64;
        self.sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * 1000;
        let frames = (self.sample_frac / hz_milli) as usize;
        self.sample_frac %= hz_milli;
        frames.max(1)
    }
}

impl Stateful for OpnSoundBoard {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"OPNB", 1, |io, _| {
            self.cpu.state(io);
            self.ram.state(io);
            self.ym1.state(io);
            self.ym2.state(io);
            self.soundlatch.state(io);
            self.mcu_latch.state(io);
            self.latch_ack.state(io);
            self.irq_pending.state(io);
            self.reset_held.state(io);
            self.ym_clock_accum.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
        });
    }
}

/// Memory map variant for Capcom AY-3-8910 Z80 sound boards (`vulgus`, `1942`, `exedexes`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AyMapKind {
    /// Vulgus / 1942: ROM `0000-3FFF`, RAM `4000-47FF`, latch `6000`, AY1 `8000/8001`, AY2 `C000/C001`.
    Vulgus1942,
    /// Exed Exes: ROM `0000-3FFF`, RAM `4000-47FF`, latch `6000`, AY1 `8000/8001`, SN1 `A000`, SN2 `C000`.
    ExedExes,
}

/// Configuration for [`AySoundBoard`].
#[derive(Clone, Copy, Debug)]
pub struct AySoundConfig {
    /// Sound Z80 clock in Hz.
    pub cpu_clock_hz: u64,
    /// AY-3-8910 input clock in Hz.
    pub ay_clock_hz: u64,
    /// SN76489A input clock in Hz (used only by Exed Exes).
    pub sn_clock_hz: u64,
    /// Video refresh rate in Hz.
    pub refresh_hz: f64,
    /// Sound board memory map variant.
    pub map_kind: AyMapKind,
    /// Periodic IRQ count per video frame (typically `4`, i.e. ~240 Hz).
    pub irqs_per_frame: u32,
    /// Whether latch writes assert NMI on the sound CPU (true for 1942p).
    pub latch_nmi: bool,
}

struct AyBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x800],
    ay1: &'a mut Ym2149,
    ay2: &'a mut Ym2149,
    ay1_addr: &'a mut u8,
    ay2_addr: &'a mut u8,
    sn1: &'a mut Sn76489,
    sn2: &'a mut Sn76489,
    soundlatch: &'a mut u8,
    irq_pending: &'a mut bool,
    nmi_pending: &'a mut bool,
    cfg: AySoundConfig,
}

impl Z80Bus for AyBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x3FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x4000..=0x47FF => self.ram[usize::from(addr & 0x7FF)],
            0x6000 => {
                *self.nmi_pending = false;
                *self.soundlatch
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, at: u64) {
        match addr {
            0x4000..=0x47FF => self.ram[usize::from(addr & 0x7FF)] = val,
            0x8000 => *self.ay1_addr = val & 0x0F,
            0x8001 => self.ay1.write(*self.ay1_addr, val),
            0xA000 if self.cfg.map_kind == AyMapKind::ExedExes => {
                let _ = self.sn1.write(val, at);
            }
            0xC000 if self.cfg.map_kind == AyMapKind::ExedExes => {
                let _ = self.sn2.write(val, at);
            }
            0xC000 if self.cfg.map_kind == AyMapKind::Vulgus1942 => {
                *self.ay2_addr = val & 0x0F;
            }
            0xC001 if self.cfg.map_kind == AyMapKind::Vulgus1942 => {
                self.ay2.write(*self.ay2_addr, val);
            }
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

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

/// Reusable Capcom AY-3-8910 (+ optional SN76489A) Z80 sound board.
#[derive(Clone)]
pub struct AySoundBoard {
    cfg: AySoundConfig,
    rom: Vec<u8>,
    cpu: Z80Cpu,
    ram: [u8; 0x800],
    ay1: Ym2149,
    ay2: Ym2149,
    ay1_addr: u8,
    ay2_addr: u8,
    sn1: Sn76489,
    sn2: Sn76489,
    soundlatch: u8,
    irq_pending: bool,
    nmi_pending: bool,
    reset_held: bool,
    ay_clock_accum: u64,
    sample_frac: u64,
    ay_buf: Vec<i16>,
    mixer: AudioMixer,
}

impl AySoundBoard {
    /// Creates a new AY-3-8910 Z80 sound board.
    #[must_use]
    pub fn new(rom: Vec<u8>, cfg: AySoundConfig) -> Self {
        Self {
            cfg,
            rom,
            cpu: crate::z80::power_on(),
            ram: [0; 0x800],
            ay1: Ym2149::ay38910(),
            ay2: Ym2149::ay38910(),
            ay1_addr: 0,
            ay2_addr: 0,
            sn1: Sn76489::new(SnKind::Ti),
            sn2: Sn76489::new(SnKind::Ti),
            soundlatch: 0,
            irq_pending: false,
            nmi_pending: false,
            reset_held: false,
            ay_clock_accum: 0,
            sample_frac: 0,
            ay_buf: Vec::with_capacity(1024),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        }
    }

    /// Resets the sound CPU, RAM, AY chips, and SN76489 chips.
    pub fn reset(&mut self) {
        self.cpu.reset();
        self.ram.fill(0);
        self.ay1 = Ym2149::ay38910();
        self.ay2 = Ym2149::ay38910();
        self.ay1_addr = 0;
        self.ay2_addr = 0;
        self.sn1 = Sn76489::new(SnKind::Ti);
        self.sn2 = Sn76489::new(SnKind::Ti);
        self.soundlatch = 0;
        self.irq_pending = false;
        self.nmi_pending = false;
        self.reset_held = false;
        self.ay_clock_accum = 0;
        self.sample_frac = 0;
        self.ay_buf.clear();
        self.mixer.reset();
    }

    /// Writes a sound command byte from the main CPU.
    pub fn write_latch(&mut self, val: u8) {
        self.soundlatch = val;
        if self.cfg.latch_nmi {
            self.nmi_pending = true;
            self.cpu.nmi();
        }
    }

    /// Holds or releases the sound CPU reset line (`true` = held in reset).
    pub fn set_reset(&mut self, held: bool) {
        if held && !self.reset_held {
            self.cpu.reset();
            self.ay1 = Ym2149::ay38910();
            self.ay2 = Ym2149::ay38910();
            self.irq_pending = false;
        }
        self.reset_held = held;
    }

    /// Steps the sound board by one video frame and returns interleaved stereo PCM samples.
    pub fn step_frame(&mut self, render_audio: bool) -> &[i16] {
        let hz_milli = (self.cfg.refresh_hz * 1000.0).round() as u64;
        self.sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * 1000;
        let out_frames = ((self.sample_frac / hz_milli) as usize).max(1);
        self.sample_frac %= hz_milli;

        self.mixer.begin_frame(out_frames);
        self.ay_buf.clear();

        let total_cpu_cycles =
            ((self.cfg.cpu_clock_hz as f64) / self.cfg.refresh_hz).round() as u64;
        let slices = u64::from(self.cfg.irqs_per_frame.max(4) * 8);
        let irq_interval = if self.cfg.irqs_per_frame > 0 {
            slices / u64::from(self.cfg.irqs_per_frame)
        } else {
            0
        };

        let mut prev_cpu = 0u64;
        for slice in 0..slices {
            if irq_interval > 0 && (slice % irq_interval) == 0 {
                self.irq_pending = true;
            }
            let target_rel = total_cpu_cycles * (slice + 1) / slices;
            let delta_cpu = target_rel - prev_cpu;
            prev_cpu = target_rel;

            if !self.reset_held {
                let target_abs = self.cpu.cycles().saturating_add(delta_cpu);
                let mut bus = AyBus {
                    rom: &self.rom,
                    ram: &mut self.ram,
                    ay1: &mut self.ay1,
                    ay2: &mut self.ay2,
                    ay1_addr: &mut self.ay1_addr,
                    ay2_addr: &mut self.ay2_addr,
                    sn1: &mut self.sn1,
                    sn2: &mut self.sn2,
                    soundlatch: &mut self.soundlatch,
                    irq_pending: &mut self.irq_pending,
                    nmi_pending: &mut self.nmi_pending,
                    cfg: self.cfg,
                };
                self.cpu.run(&mut bus, target_abs);
            }

            // Generate AY samples at ~44.1 kHz per slice.
            let slice_samples = ((out_frames as u64 * (slice + 1)) / slices)
                - ((out_frames as u64 * slice) / slices);
            for _ in 0..slice_samples {
                self.ay_clock_accum += self.cfg.ay_clock_hz;
                let clocks = (self.ay_clock_accum / u64::from(DEFAULT_SAMPLE_RATE)) as u32;
                self.ay_clock_accum %= u64::from(DEFAULT_SAMPLE_RATE);
                self.ay1.clock_many(clocks);
                if self.cfg.map_kind == AyMapKind::Vulgus1942 {
                    self.ay2.clock_many(clocks);
                }
                if render_audio {
                    let v1 = self.ay1.output();
                    let v2 = if self.cfg.map_kind == AyMapKind::Vulgus1942 {
                        self.ay2.output()
                    } else {
                        0.0
                    };
                    let sum = ((v1 + v2) * 8_000.0).clamp(-32_768.0, 32_767.0) as i16;
                    self.ay_buf.push(sum);
                }
            }
        }

        if self.cfg.map_kind == AyMapKind::ExedExes {
            let now = self.cpu.cycles();
            self.sn1.run_to(now);
            self.sn2.run_to(now);
            if render_audio {
                self.mixer.mix_resampled_stereo(self.sn1.samples(), route(0.36, SN76489));
                self.mixer.mix_resampled_stereo(self.sn2.samples(), route(0.36, SN76489));
            }
            self.sn1.clear();
            self.sn2.clear();
        }
        if render_audio && !self.ay_buf.is_empty() {
            self.mixer.mix_resampled_mono(&self.ay_buf, 256);
        }
        self.mixer.finish_frame(false)
    }

    /// Returns the last generated interleaved stereo PCM samples.
    #[inline]
    #[must_use]
    pub fn samples(&self) -> &[i16] {
        self.mixer.samples()
    }
}

impl Stateful for AySoundBoard {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"AYSB", 1, |io, _| {
            self.cpu.state(io);
            self.ram.state(io);
            self.ay1.state(io);
            self.ay2.state(io);
            self.ay1_addr.state(io);
            self.ay2_addr.state(io);
            self.sn1.state(io);
            self.sn2.state(io);
            self.soundlatch.state(io);
            self.irq_pending.state(io);
            self.nmi_pending.state(io);
            self.reset_held.state(io);
            self.ay_clock_accum.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::LineGrid;

    #[test]
    fn frames_start_at_vblank_and_lines_end_on_the_clock_grid() {
        let first = LineGrid::new(0, 50_304, 262, 240);
        assert_eq!((first.start, first.end), (-1, 50_303));
        assert_eq!(first.scanline(0), 240);
        assert_eq!(first.scanline(22), 0);
        assert_eq!(first.line_end(0), 191);
        assert_eq!(first.line_end(261), 50_303);
        // A CPU that overshot the last frame's end still starts on the grid.
        let next = LineGrid::new(50_310, 50_304, 262, 240);
        assert_eq!(next.line_end(0), 50_303 + 192);
    }

    #[test]
    fn no_line_interrupt_fires_before_line_zero_after_power_on() {
        let first = LineGrid::new(0, 50_304, 262, 240);
        assert!(!first.live(0));
        assert!(!first.live(21));
        assert!(first.live(22));
        assert!(LineGrid::new(50_303, 50_304, 262, 240).live(0));
    }
}
