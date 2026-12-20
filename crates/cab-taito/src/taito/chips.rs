//! Shared Taito 68000-era custom ASICs, GFX decoders, Z80 sound subsystem, and
//! clean-room Taito C-Chip HLE.
//!
//! Hardware behavior is derived from audited MAME `mame0289` device implementations
//! (`src/mame/taito/tc0100scn.cpp`, `tc0480scp.cpp`, `tc0280grd.cpp`, `tc0110pcr.cpp`,
//! `tc0360pri.cpp`, `taitoio.cpp`, `pc080sn.cpp`, `pc090oj.cpp`, `tc0080vco.cpp`,
//! `tc0150rod.cpp`, `tc0180vcu.cpp`, `taitocchip.cpp`, and `src/mame/shared/taitosnd.cpp`,
//! all `BSD-3-Clause`).

use cab_sched::Framebuffer;
use cab_sched::levels::{YM2203_FM, YM2203_SSG, YM2610_ADPCM_A, YM2610_SSG, half, route};
use forge_msm5205::{BitWidth, Msm5205};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_ym2203::Ym2203;
use forge_ym2610::Ym2610;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

/// Gains in 1/256 from a YM2610's two FM and ADPCM outputs and its SSG to the board's two speakers.
#[derive(Clone, Copy, Debug)]
pub struct OpnbGains {
    /// From the left and the right output to the left speaker.
    pub left: [i32; 2],
    /// From the left and the right output to the right speaker.
    pub right: [i32; 2],
    /// From the SSG to the left and the right speaker.
    pub ssg: [i32; 2],
}

impl OpnbGains {
    /// One sample for the two speakers at half size, to be mixed at `cab_sched::levels::DOUBLE`.
    #[must_use]
    pub fn mix(&self, p: &forge_ym2610::Parts) -> (i16, i16) {
        let side = |i: usize| {
            let a = (p.adpcm_a[i] * route(1.0, YM2610_ADPCM_A)) >> 8;
            (p.fm[i] + a + p.adpcm_b[i]).clamp(-32_768, 32_767)
        };
        let (l, r) = (side(0), side(1));
        let out = |from: [i32; 2], ssg: i32| half((l * from[0] + r * from[1] + p.ssg * ssg) >> 8);
        (out(self.left, self.ssg[0]), out(self.right, self.ssg[1]))
    }
}

/// A YM2610 at MAME's levels, with its SSG routed at `ssg` of the rest: 0.75, but half that on a
/// board with one speaker, where both sides with the SSG in each come together.
#[must_use]
pub fn opnb(ssg: f64) -> Ym2610 {
    let mut ym = Ym2610::new();
    ym.set_ssg_level(route(ssg, YM2610_SSG));
    ym.set_adpcm_a_level(route(1.0, YM2610_ADPCM_A));
    ym
}

/// Serializes or deserializes a slice of `u16` values via `forge-state`.
pub fn state_u16_slice(io: &mut StateIo, data: &mut [u16]) {
    for w in data.iter_mut() {
        w.state(io);
    }
}

#[inline(always)]
const fn wrap_mod(idx: usize, count: usize) -> usize {
    if count.is_power_of_two() { idx & (count - 1) } else { idx % count }
}

// ---------------------------------------------------------------------------
// Palette & TC0110PCR
// ---------------------------------------------------------------------------

/// Color bitfield layout used by Taito palette RAM / `TC0110PCR`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteFormat {
    /// `xBBBB_BGGG_GGRR_RRR` (F2, most Z, Asuka, etc.).
    Xbgr555,
    /// `xRRR_RRGG_GGGB_BBBB` (Contcirc, Taito B, etc.).
    Xrgb555,
    /// `xxxx_BBBB_GGGG_RRRR` (Rastan, early boards).
    Xbgr444,
    /// `xxxx_RRRR_GGGG_BBBB` (Darius, OpWolf, Rainbow Islands).
    Xrgb444,
    /// `xGGG_GGRR_RRRB_BBBB` (selected boards).
    Xgrb555,
    /// `RRRR_GGGG_BBBB_xxxx` (high-nibble RGB444).
    Rgbx444,
    /// `BBBB_GGGG_RRRR_xxxx` (high-nibble BGR444).
    Bgrx444,
    /// `RRRR_GGGG_BBBB_RGBx` (Taito F2 15-bit split LSB format: `metalb`, `growl`, `dinorex`, `deadconx`).
    Rrrrggggbbbbrgbx,
}

/// Converts a 5-bit color channel (`0..=31`) to 8-bit (`0..=255`).
#[inline]
#[must_use]
pub const fn pal5bit(v: u16) -> u8 {
    let c = (v & 0x1F) as u8;
    (c << 3) | (c >> 2)
}

/// Converts a 4-bit color channel (`0..=15`) to 8-bit (`0..=255`).
#[inline]
#[must_use]
pub const fn pal4bit(v: u16) -> u8 {
    let c = (v & 0x0F) as u8;
    (c << 4) | c
}

/// Decodes a raw 16-bit Taito palette entry into packed `0xAABBGGRR` (`[R, G, B, 0xFF]`).
#[inline]
#[must_use]
pub const fn decode_taito_color(val: u16, format: PaletteFormat) -> [u8; 4] {
    match format {
        PaletteFormat::Xbgr555 => [pal5bit(val), pal5bit(val >> 5), pal5bit(val >> 10), 0xFF],
        PaletteFormat::Xrgb555 => [pal5bit(val >> 10), pal5bit(val >> 5), pal5bit(val), 0xFF],
        PaletteFormat::Xbgr444 => [pal4bit(val), pal4bit(val >> 4), pal4bit(val >> 8), 0xFF],
        PaletteFormat::Xrgb444 => [pal4bit(val >> 8), pal4bit(val >> 4), pal4bit(val), 0xFF],
        PaletteFormat::Xgrb555 => [pal5bit(val >> 5), pal5bit(val >> 10), pal5bit(val), 0xFF],
        PaletteFormat::Rgbx444 => [pal4bit(val >> 12), pal4bit(val >> 8), pal4bit(val >> 4), 0xFF],
        PaletteFormat::Bgrx444 => [pal4bit(val >> 4), pal4bit(val >> 8), pal4bit(val >> 12), 0xFF],
        PaletteFormat::Rrrrggggbbbbrgbx => {
            let r = ((val >> 11) & 0x1E) | ((val >> 3) & 1);
            let g = ((val >> 7) & 0x1E) | ((val >> 2) & 1);
            let b = ((val >> 3) & 0x1E) | ((val >> 1) & 1);
            [pal5bit(r), pal5bit(g), pal5bit(b), 0xFF]
        }
    }
}

/// Taito `TC0110PCR` 4096-entry palette RAM controller (and direct palette RAM helper).
#[derive(Clone)]
pub struct Tc0110Pcr {
    /// Raw 16-bit palette words (4096 entries).
    pub ram: Vec<u16>,
    /// Pre-decoded RGBA8888 colors (`[R, G, B, A]` per entry).
    pub rgba: Vec<[u8; 4]>,
    /// Current latched palette entry index (`0..=4095`).
    pub addr: u16,
    /// Right-shift applied to address writes (`1` on F2, `0` on Z/Asuka).
    pub shift: u8,
    /// Bitfield color format.
    pub format: PaletteFormat,
}

impl Tc0110Pcr {
    /// Creates a new `TC0110PCR` with 4096 entries.
    #[must_use]
    pub fn new(shift: u8, format: PaletteFormat) -> Self {
        Self::with_entries(4096, shift, format)
    }

    /// Creates a new `TC0110PCR` / palette RAM with `entries` entries (4096 or 8192).
    #[must_use]
    pub fn with_entries(entries: usize, shift: u8, format: PaletteFormat) -> Self {
        let len = entries.max(4096);
        Self { ram: vec![0; len], rgba: vec![[0, 0, 0, 0xFF]; len], addr: 0, shift, format }
    }

    /// Resets palette RAM and address latch.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.rgba.fill([0, 0, 0, 0xFF]);
        self.addr = 0;
    }

    /// Rebuilds the cached RGBA table from raw `ram`.
    pub fn rebuild(&mut self) {
        for (i, &w) in self.ram.iter().enumerate() {
            self.rgba[i] = decode_taito_color(w, self.format);
        }
    }

    /// Reads a 16-bit register from `TC0110PCR` (`offset` in words: `1` = data).
    #[inline]
    #[must_use]
    pub fn word_r(&self, offset: usize) -> u16 {
        if offset == 1 { self.ram[usize::from(self.addr & 0x0FFF)] } else { 0x00FF }
    }

    /// Writes a 16-bit register to `TC0110PCR` (`offset` in words: `0` = addr, `1` = data).
    #[inline]
    pub fn word_w(&mut self, offset: usize, data: u16) {
        match offset {
            0 => {
                self.addr = (data >> self.shift) & 0x0FFF;
            }
            1 => {
                let idx = usize::from(self.addr & 0x0FFF);
                self.ram[idx] = data;
                self.rgba[idx] = decode_taito_color(data, self.format);
            }
            _ => {}
        }
    }

    /// Directly reads raw palette word `idx` (for boards with direct-mapped palette RAM).
    #[inline]
    #[must_use]
    pub fn direct_r(&self, idx: usize) -> u16 {
        self.ram[wrap_mod(idx, self.ram.len())]
    }

    /// Directly writes palette word `idx` with byte-enable mask (`0xFF00` / `0x00FF` / `0xFFFF`).
    #[inline]
    pub fn direct_w(&mut self, idx: usize, data: u16, mask: u16) {
        let slot = wrap_mod(idx, self.ram.len());
        let val = (self.ram[slot] & !mask) | (data & mask);
        self.ram[slot] = val;
        self.rgba[slot] = decode_taito_color(val, self.format);
    }

    /// Returns the RGBA color for palette entry `idx`.
    #[inline]
    #[must_use]
    pub fn color(&self, idx: usize) -> [u8; 4] {
        self.rgba[wrap_mod(idx, self.rgba.len())]
    }
}

impl Stateful for Tc0110Pcr {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TPCR", 1, |io, _| {
            state_u16_slice(io, &mut self.ram);
            self.addr.state(io);
            if io.loading() {
                self.rebuild();
            }
        });
    }
}

// ---------------------------------------------------------------------------
// GFX Decoding Helpers
// ---------------------------------------------------------------------------

/// Decodes 8x8 4bpp packed MSB-first tiles (`gfx_8x8x4_packed_msb`, 32 bytes/tile -> 64 bytes/tile).
#[must_use]
pub fn decode_8x8_4bpp_packed_msb(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 32;
    let mut out = vec![0u8; tiles * 64];
    for (i, &b) in rom[..tiles * 32].iter().enumerate() {
        out[i * 2] = (b >> 4) & 0x0F;
        out[i * 2 + 1] = b & 0x0F;
    }
    out
}

/// Decodes 8x8 1bpp tiles (`gfx_8x8x1`, 8 bytes/tile -> 64 bytes/tile).
#[must_use]
pub fn decode_8x8_1bpp(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 8;
    let mut out = vec![0u8; tiles * 64];
    for t in 0..tiles {
        for y in 0..8 {
            let b = rom[t * 8 + y];
            let dst = t * 64 + y * 8;
            for x in 0..8 {
                out[dst + x] = (b >> (7 - x)) & 1;
            }
        }
    }
    out
}

/// Decodes 16x16 4bpp packed MSB-first tiles (`gfx_16x16x4_packed_msb`, 128 bytes/tile -> 256 bytes/tile).
#[must_use]
pub fn decode_16x16_4bpp_packed_msb(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 128;
    let mut out = vec![0u8; tiles * 256];
    for (i, &b) in rom[..tiles * 128].iter().enumerate() {
        out[i * 2] = (b >> 4) & 0x0F;
        out[i * 2 + 1] = b & 0x0F;
    }
    out
}

/// Decodes 16x16 4bpp packed LSB-first tiles (`gfx_16x16x4_packed_lsb`, 128 bytes/tile -> 256 bytes/tile).
///
/// Used by `TC0480SCP` background ROMs where each byte stores low nibble first, high nibble second.
#[must_use]
pub fn decode_16x16_4bpp_packed_lsb(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 128;
    let mut out = vec![0u8; tiles * 256];
    for (i, &b) in rom[..tiles * 128].iter().enumerate() {
        out[i * 2] = b & 0x0F;
        out[i * 2 + 1] = (b >> 4) & 0x0F;
    }
    out
}

/// Decodes `TC0080VCO` 16x16 4bpp tiles (128 bytes/tile, 16 nibbles per row in reversed X order).
#[must_use]
pub fn decode_16x16_4bpp_tc0080vco(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 128;
    let mut out = vec![0u8; tiles * 256];
    for t in 0..tiles {
        for y in 0..16 {
            let row_src = t * 128 + y * 8;
            let row_dst = t * 256 + y * 16;
            for bx in 0..8 {
                let b = rom[row_src + (7 - bx)];
                out[row_dst + bx * 2] = b & 0x0F;
                out[row_dst + bx * 2 + 1] = (b >> 4) & 0x0F;
            }
        }
    }
    out
}

/// Decodes `TC0180VCU` 8x8 4bpp split-half planar characters (`tc0180vcu_device::charlayout`).
#[must_use]
pub fn decode_tc0180vcu_8x8(rom: &[u8]) -> Vec<u8> {
    let half = rom.len() / 2;
    let tiles = half / 16;
    let mut out = vec![0u8; tiles * 64];
    for t in 0..tiles {
        for y in 0..8 {
            let p0 = rom[t * 16 + y * 2];
            let p1 = rom[t * 16 + y * 2 + 1];
            let p2 = rom[half + t * 16 + y * 2];
            let p3 = rom[half + t * 16 + y * 2 + 1];
            let dst = t * 64 + y * 8;
            for x in 0..8 {
                let s = 7 - x;
                out[dst + x] = (((p0 >> s) & 1) << 3)
                    | (((p1 >> s) & 1) << 2)
                    | (((p2 >> s) & 1) << 1)
                    | ((p3 >> s) & 1);
            }
        }
    }
    out
}

/// Decodes `TC0180VCU` 16x16 4bpp split-half planar tiles/sprites (`tc0180vcu_device::tilelayout`).
#[must_use]
pub fn decode_tc0180vcu_16x16(rom: &[u8]) -> Vec<u8> {
    let half = rom.len() / 2;
    let tiles = half / 64;
    let mut out = vec![0u8; tiles * 256];
    for t in 0..tiles {
        for qy in 0..2 {
            for qx in 0..2 {
                let quad_off = t * 64 + (qy * 2 + qx) * 16;
                for y in 0..8 {
                    let p0 = rom[quad_off + y * 2];
                    let p1 = rom[quad_off + y * 2 + 1];
                    let p2 = rom[half + quad_off + y * 2];
                    let p3 = rom[half + quad_off + y * 2 + 1];
                    let dst = t * 256 + (qy * 8 + y) * 16 + qx * 8;
                    for x in 0..8 {
                        let s = 7 - x;
                        out[dst + x] = (((p0 >> s) & 1) << 3)
                            | (((p1 >> s) & 1) << 2)
                            | (((p2 >> s) & 1) << 1)
                            | ((p3 >> s) & 1);
                    }
                }
            }
        }
    }
    out
}

/// Decodes 16x16 6bpp F2 sprites (`finalb`): the low 4 bits packed LSB first
/// (`gfx_16x16x4_packed_lsb`), the high 2 from the first pixel in the low bits of each byte
/// (`taito_f2.cpp` `layout_6bpp_hi`).
#[must_use]
pub fn decode_16x16_6bpp_f2(low_rom: &[u8], high_rom: &[u8]) -> Vec<u8> {
    let tiles = (low_rom.len() / 128).min(high_rom.len() / 64);
    let mut out = vec![0u8; tiles * 256];
    for t in 0..tiles {
        for y in 0..16 {
            for x in 0..16 {
                let lo_b = low_rom[t * 128 + y * 8 + (x >> 1)];
                let lo = if (x & 1) == 0 { lo_b & 0x0F } else { (lo_b >> 4) & 0x0F };
                let hi_b = high_rom[t * 64 + y * 4 + (x >> 2)];
                let hi = (hi_b >> ((x & 3) * 2)) & 0x03;
                out[t * 256 + y * 16 + x] = lo | (hi << 4);
            }
        }
    }
    out
}

/// Decodes 16x16 4bpp planar tiles with 2+2 byte-interleaved planes (`PC080SN`/`PC090OJ`/Darius variants).
#[must_use]
pub fn decode_16x16_4bpp_planar_4plane(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 128;
    let mut out = vec![0u8; tiles * 256];
    for t in 0..tiles {
        for y in 0..16 {
            for half_x in 0..2 {
                let base = t * 128 + y * 8 + half_x * 4;
                let p0 = rom[base];
                let p1 = rom[base + 1];
                let p2 = rom[base + 2];
                let p3 = rom[base + 3];
                let dst = t * 256 + y * 16 + half_x * 8;
                for x in 0..8 {
                    let s = 7 - x;
                    out[dst + x] = (((p0 >> s) & 1) << 3)
                        | (((p1 >> s) & 1) << 2)
                        | (((p2 >> s) & 1) << 1)
                        | ((p3 >> s) & 1);
                }
            }
        }
    }
    out
}

/// Combines 4 ROM slices laid out with `ROM_LOAD64_WORD` or `ROM_LOAD64_WORD_SWAP` into one stream.
#[must_use]
pub fn combine_64bit_words(lanes: [&[u8]; 4], swap16: bool) -> Vec<u8> {
    let words = lanes.iter().map(|l| l.len() / 2).max().unwrap_or(0);
    let mut out = vec![0u8; words * 8];
    for w in 0..words {
        for (lane, src) in lanes.iter().enumerate() {
            let off = w * 2;
            let (b0, b1) = if off + 1 < src.len() {
                if swap16 { (src[off + 1], src[off]) } else { (src[off], src[off + 1]) }
            } else {
                (0, 0)
            };
            let dst = w * 8 + lane * 2;
            out[dst] = b0;
            out[dst + 1] = b1;
        }
    }
    out
}

/// Combines 8 ROM slices laid out with `ROM_LOAD64_BYTE` into one contiguous byte stream.
#[must_use]
pub fn combine_64bit_bytes(lanes: [&[u8]; 8]) -> Vec<u8> {
    let len = lanes.iter().map(|l| l.len()).max().unwrap_or(0);
    let mut out = vec![0u8; len * 8];
    for i in 0..len {
        for (lane, src) in lanes.iter().enumerate() {
            if i < src.len() {
                out[i * 8 + lane] = src[i];
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// TC0100SCN (3-layer tilemap generator)
// ---------------------------------------------------------------------------

/// Taito `TC0100SCN` 3-layer tilemap generator (BG0, BG1 with row/colscroll, FG0 RAM text).
#[derive(Clone)]
pub struct Tc0100Scn {
    /// 80 KiB (`0x14000` bytes = `0xA000` words) internal video RAM.
    pub ram: Vec<u16>,
    /// 8 x 16-bit control registers (`0x00..=0x07`).
    pub ctrl: [u16; 8],
    /// Decoded 8x8 BG tile graphics (64 bytes per tile).
    pub gfx_bg: Vec<u8>,
    /// Number of decoded BG tiles.
    pub bg_tile_count: usize,
    /// Per-layer color bank offsets `[BG0, BG1, FG0]`.
    pub colbanks: [u16; 3],
    /// Bits of a pixel under its colour bank: 4, and 6 on the `TC0620SCC`.
    pub color_shift: u32,
    /// Global X display offset (pixels).
    pub x_offset: i32,
    /// Global Y display offset (pixels).
    pub y_offset: i32,
    /// Extra flipped X offset.
    pub flip_xoffs: i32,
    /// Extra flipped Y offset.
    pub flip_yoffs: i32,
    /// Extra flipped X offset of the text layer.
    pub flip_text_xoffs: i32,
    /// Extra flipped Y offset of the text layer.
    pub flip_text_yoffs: i32,
    /// Multi-screen X offset for subsidiary chips.
    pub multiscrn_xoffs: i32,
    /// Thunder Fox's second chip: its single-width layers sit 2 pixels left and 7 lines higher
    /// (`tc0100scn.cpp` `m_multiscrn_hack`).
    pub multiscrn_hack: bool,
    /// Optional bank high-bit for BG tile codes (used by `mjnquest`).
    pub tile_bank_hi: u32,
    /// The bits of a BG tile code that address the graphics: all 16 (MAME `tc0100scn.cpp`),
    /// or 15 where a board bank bit replaces the top one (`mjnquest`).
    pub code_mask: u32,
}

impl Tc0100Scn {
    /// Creates a new `TC0100SCN` backed by decoded 8x8 BG tile graphics.
    #[must_use]
    pub fn new(gfx_bg: Vec<u8>) -> Self {
        let bg_tile_count = (gfx_bg.len() / 64).max(1);
        Self {
            ram: vec![0; 0xA000],
            ctrl: [0; 8],
            gfx_bg,
            bg_tile_count,
            colbanks: [0; 3],
            color_shift: 4,
            x_offset: 0,
            y_offset: 0,
            flip_xoffs: 0,
            flip_yoffs: 0,
            flip_text_xoffs: 0,
            flip_text_yoffs: 0,
            multiscrn_xoffs: 0,
            multiscrn_hack: false,
            tile_bank_hi: 0,
            code_mask: 0xFFFF,
        }
    }

    /// Resets RAM and control registers.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.ctrl = [0; 8];
        self.tile_bank_hi = 0;
    }

    /// Returns `true` when double-width (`128x64`) tilemap mode is enabled.
    #[inline]
    #[must_use]
    pub const fn dblwidth(&self) -> bool {
        (self.ctrl[6] & 0x0010) != 0
    }

    /// Returns the bottom BG layer index (`0` = BG0 below BG1, `1` = BG1 below BG0).
    #[inline]
    #[must_use]
    pub const fn bottom_layer(&self) -> usize {
        ((self.ctrl[6] & 0x0008) >> 3) as usize
    }

    /// Returns `true` when flipscreen bit (`ctrl[7] & 1`) is active.
    #[inline]
    #[must_use]
    pub const fn flipscreen(&self) -> bool {
        (self.ctrl[7] & 0x0001) != 0
    }

    /// Reads a 16-bit word from `TC0100SCN` RAM (`word_offset`).
    #[inline]
    #[must_use]
    pub fn ram_r(&self, word_offset: usize) -> u16 {
        self.ram.get(word_offset).copied().unwrap_or(0)
    }

    /// Writes a 16-bit word to `TC0100SCN` RAM with byte-enable `mask`.
    #[inline]
    pub fn ram_w(&mut self, word_offset: usize, data: u16, mask: u16) {
        if let Some(slot) = self.ram.get_mut(word_offset) {
            *slot = (*slot & !mask) | (data & mask);
        }
    }

    /// Reads a 16-bit control register (`0..=7`).
    #[inline]
    #[must_use]
    pub fn ctrl_r(&self, reg: usize) -> u16 {
        self.ctrl.get(reg).copied().unwrap_or(0)
    }

    /// Writes a 16-bit control register (`0..=7`) with byte-enable `mask`.
    #[inline]
    pub fn ctrl_w(&mut self, reg: usize, data: u16, mask: u16) {
        if let Some(slot) = self.ctrl.get_mut(reg) {
            *slot = (*slot & !mask) | (data & mask);
        }
    }

    /// Draws one `TC0100SCN` layer (`0` = BG0, `1` = BG1, `2` = FG0 text) into a 16-bit pen
    /// framebuffer (`dest`) and 8-bit priority buffer (`pri_buf`).
    ///
    /// `width` and `height` are screen dimensions; `vis_x`/`vis_y` are the visible origin
    /// (typically `x=0, y=16` on 320x224 Taito displays).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_layer(
        &self,
        dest: &mut [u16],
        pri_buf: &mut [u8],
        width: usize,
        height: usize,
        vis_x: i32,
        vis_y: i32,
        layer: usize,
        opaque: bool,
        priority: u8,
        pmask: u8,
    ) {
        let disable = self.ctrl[6];
        match layer {
            0 if (disable & 0x0001) != 0 => return,
            1 if (disable & 0x0002) != 0 => return,
            2 if (disable & 0x0004) != 0 => return,
            0..=2 => {}
            _ => return,
        }

        let dbl = self.dblwidth();
        let flip = self.flipscreen();
        let hack = self.multiscrn_hack && !dbl;
        let xd = -self.x_offset
            - if dbl {
                self.multiscrn_xoffs
            } else if hack {
                2
            } else {
                0
            };
        let yd = if hack { 1 } else { 8 } - self.y_offset;
        let scrolldx = xd - 16;
        let scrolldy = yd;

        if layer == 2 {
            // FG0 text layer: 2bpp 8x8 tiles stored in RAM.
            let cols: usize = if dbl { 128 } else { 64 };
            let rows: usize = if dbl { 32 } else { 64 };
            let w_mask = (cols * 8 - 1) as i32;
            let h_mask = (rows * 8 - 1) as i32;
            let map_base = if dbl { 0x9000usize } else { 0x2000usize };
            let char_base = if dbl { 0x8800usize } else { 0x3000usize };
            let sx_reg = -(self.ctrl[2] as i16) as i32;
            let sy_reg = -(self.ctrl[5] as i16) as i32;
            let x_const = if flip {
                width as i32 - 1 - vis_x + sx_reg + xd + 16 + 7 + self.flip_text_xoffs
            } else {
                vis_x + sx_reg - scrolldx
            };

            for sy in 0..height {
                let raw_y = vis_y + sy as i32;
                let ty_px = if flip {
                    (256 - 1 - raw_y + sy_reg + scrolldy + self.flip_text_yoffs) & h_mask
                } else {
                    (raw_y + sy_reg - scrolldy) & h_mask
                };
                let tile_row = (ty_px as usize) >> 3;
                let fine_y = (ty_px as usize) & 7;
                let dst_row = sy * width;
                let dest_line = &mut dest[dst_row..dst_row + width];
                let pri_line = &mut pri_buf[dst_row..dst_row + width];
                let map_row = map_base + tile_row * cols;

                let mut sx = 0usize;
                while sx < width {
                    let tx_px = if flip {
                        (x_const - sx as i32) & w_mask
                    } else {
                        (x_const + sx as i32) & w_mask
                    } as usize;
                    let fine_x0 = tx_px & 7;
                    let span = if flip {
                        (fine_x0 + 1).min(width - sx)
                    } else {
                        (8 - fine_x0).min(width - sx)
                    };
                    let entry = self.ram[map_row + (tx_px >> 3)];
                    let ch = usize::from(entry & 0x00FF);
                    let fx = (entry & 0x4000) != 0;
                    let fy = (entry & 0x8000) != 0;
                    let py = if fy { 7 - fine_y } else { fine_y };
                    let word = self.ram[char_base + ch * 8 + py];

                    if word != 0 || opaque {
                        let color_hi = ((((entry & 0x3F00) >> 8) + self.colbanks[2]) & 0xFF)
                            << self.color_shift;
                        let px0 = if fx { 7 - fine_x0 } else { fine_x0 };
                        let step_rev = flip ^ fx;
                        if word == 0 {
                            for k in 0..span {
                                dest_line[sx + k] = color_hi;
                                pri_line[sx + k] = (pri_line[sx + k] & pmask) | priority;
                            }
                        } else {
                            for k in 0..span {
                                let px = if step_rev { px0 - k } else { px0 + k };
                                let bit = 7 - px;
                                let p1 = ((word >> 8) >> bit) & 1;
                                let p0 = (word >> bit) & 1;
                                let pen = (p1 << 1) | p0;
                                if pen != 0 || opaque {
                                    dest_line[sx + k] = color_hi | pen;
                                    pri_line[sx + k] = (pri_line[sx + k] & pmask) | priority;
                                }
                            }
                        }
                    }
                    sx += span;
                }
            }
            return;
        }

        // BG0 (layer 0) or BG1 (layer 1): 4bpp 8x8 ROM tiles.
        let cols: usize = if dbl { 128 } else { 64 };
        let rows: usize = 64;
        let w_mask = (cols * 8 - 1) as i32;
        let h_mask = (rows * 8 - 1) as i32;
        let map_base: usize = if layer == 0 { 0x0000 } else { 0x4000 };
        let rowscroll_base: usize = if dbl {
            if layer == 0 { 0x8000 } else { 0x8200 }
        } else if layer == 0 {
            0x6000
        } else {
            0x6200
        };
        let colscroll_base: usize = if dbl { 0x8400 } else { 0x7000 };
        let base_sx = -(self.ctrl[layer] as i16) as i32;
        let base_sy = -(self.ctrl[3 + layer] as i16) as i32;
        let colbank = self.colbanks[layer];
        let tile_count = self.bg_tile_count;

        for sy in 0..height {
            let raw_y = vis_y + sy as i32;
            let row_idx = ((raw_y - scrolldy) & 0xFF) as usize;
            let row_dx = (self.ram[rowscroll_base + row_idx] as i16) as i32;
            let eff_sx = base_sx - row_dx;
            let base_ty = if flip {
                (256 - 1 - raw_y + base_sy + scrolldy + self.flip_yoffs) & h_mask
            } else {
                (raw_y + base_sy - scrolldy) & h_mask
            };
            let x_const = if flip {
                width as i32 - 1 - vis_x + eff_sx + xd + 16 + self.flip_xoffs
            } else {
                vis_x + eff_sx - scrolldx
            };
            let dst_row = sy * width;
            let dest_line = &mut dest[dst_row..dst_row + width];
            let pri_line = &mut pri_buf[dst_row..dst_row + width];

            let mut sx = 0usize;
            while sx < width {
                let tx_px = if flip {
                    (x_const - sx as i32) & w_mask
                } else {
                    (x_const + sx as i32) & w_mask
                } as usize;
                let fine_x0 = tx_px & 7;
                let span = if flip {
                    (fine_x0 + 1).min(width - sx)
                } else {
                    (8 - fine_x0).min(width - sx)
                };
                let ty_px = if layer == 1 {
                    let col_off = (self.ram[colscroll_base + ((tx_px & 0x3FF) >> 3)] as i16) as i32;
                    ((base_ty - col_off) & h_mask) as usize
                } else {
                    base_ty as usize
                };

                let tile_idx = (ty_px >> 3) * cols + (tx_px >> 3);
                let attr = self.ram[map_base + tile_idx * 2];
                let code_lo = u32::from(self.ram[map_base + tile_idx * 2 + 1]);
                let code =
                    wrap_mod(((code_lo & self.code_mask) | self.tile_bank_hi) as usize, tile_count);
                let color_hi =
                    (((attr & 0x00FF).wrapping_add(colbank)) & 0x00FF) << self.color_shift;
                let fx = (attr & 0x4000) != 0;
                let fy = (attr & 0x8000) != 0;
                let py = if fy { 7 - (ty_px & 7) } else { ty_px & 7 };
                let tile_row = &self.gfx_bg[code * 64 + py * 8..code * 64 + py * 8 + 8];
                let px0 = if fx { 7 - fine_x0 } else { fine_x0 };
                let step_rev = flip ^ fx;

                if opaque {
                    for k in 0..span {
                        let px = if step_rev { px0 - k } else { px0 + k };
                        let pen = tile_row[px];
                        dest_line[sx + k] = color_hi | u16::from(pen);
                        pri_line[sx + k] = (pri_line[sx + k] & pmask) | priority;
                    }
                } else {
                    for k in 0..span {
                        let px = if step_rev { px0 - k } else { px0 + k };
                        let pen = tile_row[px];
                        if pen != 0 {
                            dest_line[sx + k] = color_hi | u16::from(pen);
                            pri_line[sx + k] = (pri_line[sx + k] & pmask) | priority;
                        }
                    }
                }
                sx += span;
            }
        }
    }
}

impl Stateful for Tc0100Scn {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"T100", 1, |io, _| {
            state_u16_slice(io, &mut self.ram);
            state_u16_slice(io, &mut self.ctrl);
            self.tile_bank_hi.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// TC0480SCP (5-layer 16x16 BG + 8x8 FG tilemap generator)
// ---------------------------------------------------------------------------

/// Taito `TC0480SCP` 5-layer tilemap generator (4 x 16x16 BG + 1 x 8x8 4bpp FG0).
#[derive(Clone)]
pub struct Tc0480Scp {
    /// 64 KiB (`0x8000` words) video RAM.
    pub ram: Vec<u16>,
    /// 24 x 16-bit control registers.
    pub ctrl: [u16; 24],
    /// Priority/flip/width register (`ctrl[0x0F]`).
    pub pri_reg: u16,
    /// Decoded 16x16 BG tiles (256 bytes/tile).
    pub gfx_bg: Vec<u8>,
    /// Number of decoded 16x16 BG tiles.
    pub bg_tile_count: usize,
    /// Color base offset (in 16-color palettes).
    pub col_base: u16,
    /// Display X offset.
    pub x_offset: i32,
    /// Display Y offset.
    pub y_offset: i32,
    /// Text layer X offset.
    pub text_xoffs: i32,
    /// Text layer Y offset.
    pub text_yoffs: i32,
}

impl Tc0480Scp {
    /// Creates a new `TC0480SCP` backed by decoded 16x16 BG tile graphics.
    #[must_use]
    pub fn new(gfx_bg: Vec<u8>) -> Self {
        let bg_tile_count = (gfx_bg.len() / 256).max(1);
        Self {
            ram: vec![0; 0x8000],
            ctrl: [0; 24],
            pri_reg: 0,
            gfx_bg,
            bg_tile_count,
            col_base: 0,
            x_offset: 0,
            y_offset: 0,
            text_xoffs: 0,
            text_yoffs: 0,
        }
    }

    /// Resets RAM and control registers.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.ctrl = [0; 24];
        self.pri_reg = 0;
    }

    /// Returns `true` when double-width (`64x32`) mode is active.
    #[inline]
    #[must_use]
    pub const fn dblwidth(&self) -> bool {
        (self.pri_reg & 0x80) != 0
    }

    /// Returns the BG layer priority draw order (bottom to top) selected by `pri_reg` bits 2..4.
    #[must_use]
    pub const fn layer_order(&self) -> [usize; 4] {
        match (self.pri_reg >> 2) & 7 {
            0 => [0, 1, 2, 3],
            1 => [1, 2, 3, 0],
            2 => [2, 3, 0, 1],
            3 => [3, 0, 1, 2],
            4 => [3, 2, 1, 0],
            5 => [2, 1, 0, 3],
            6 => [1, 0, 3, 2],
            _ => [0, 3, 2, 1],
        }
    }

    /// Reads RAM word.
    #[inline]
    #[must_use]
    pub fn ram_r(&self, word_offset: usize) -> u16 {
        self.ram.get(word_offset).copied().unwrap_or(0)
    }

    /// Writes RAM word with byte-enable `mask`.
    #[inline]
    pub fn ram_w(&mut self, word_offset: usize, data: u16, mask: u16) {
        if let Some(slot) = self.ram.get_mut(word_offset) {
            *slot = (*slot & !mask) | (data & mask);
        }
    }

    /// Reads control register.
    #[inline]
    #[must_use]
    pub fn ctrl_r(&self, reg: usize) -> u16 {
        self.ctrl.get(reg).copied().unwrap_or(0)
    }

    /// Writes control register with byte-enable `mask`.
    #[inline]
    pub fn ctrl_w(&mut self, reg: usize, data: u16, mask: u16) {
        if let Some(slot) = self.ctrl.get_mut(reg) {
            *slot = (*slot & !mask) | (data & mask);
            if reg == 0x0F {
                self.pri_reg = *slot;
            }
        }
    }

    /// Draws one `TC0480SCP` layer (`0..=3` = BG0..BG3, `4` = FG0 text).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_layer(
        &self,
        dest: &mut [u16],
        pri_buf: &mut [u8],
        width: usize,
        height: usize,
        vis_x: i32,
        vis_y: i32,
        layer: usize,
        opaque: bool,
        priority: u8,
        pmask: u8,
    ) {
        let flip = (self.pri_reg & 0x40) != 0;
        let xd = -self.x_offset;
        let yd = self.y_offset;

        if layer == 4 {
            // 64x64 8x8 4bpp RAM text layer (`0xC000..0xDFFF`, chars at `0xE000..0xFFFF`).
            let raw_tx_x = self.ctrl[0x0C] as i16 as i32;
            let raw_tx_y = self.ctrl[0x0D] as i16 as i32;
            let sx_reg =
                -(if flip { raw_tx_x + self.text_xoffs } else { raw_tx_x - self.text_xoffs });
            let sy_reg =
                -(if flip { raw_tx_y + self.text_yoffs } else { raw_tx_y - self.text_yoffs });
            let scrolldx = xd - 3;
            let x_const = if flip {
                width as i32 - 1 - vis_x + sx_reg + scrolldx
            } else {
                vis_x + sx_reg - scrolldx
            };

            for sy in 0..height {
                let raw_y = vis_y + sy as i32;
                let ty_px = if flip {
                    (256 - 1 - raw_y + sy_reg + yd) & 0x1FF
                } else {
                    (raw_y + sy_reg - yd) & 0x1FF
                };
                let tile_row = (ty_px as usize) >> 3;
                let fine_y = (ty_px as usize) & 7;
                let dst_row = sy * width;
                let dest_line = &mut dest[dst_row..dst_row + width];
                let pri_line = &mut pri_buf[dst_row..dst_row + width];
                let map_row = 0x6000 + tile_row * 64;

                let mut sx = 0usize;
                while sx < width {
                    let tx_px = if flip {
                        (x_const - sx as i32) & 0x1FF
                    } else {
                        (x_const + sx as i32) & 0x1FF
                    } as usize;
                    let fine_x0 = tx_px & 7;
                    let span = if flip {
                        (fine_x0 + 1).min(width - sx)
                    } else {
                        (8 - fine_x0).min(width - sx)
                    };
                    let attr = self.ram[map_row + (tx_px >> 3)];
                    let ch = usize::from(attr & 0x00FF);
                    let fx = (attr & 0x4000) != 0;
                    let fy = (attr & 0x8000) != 0;
                    let py = if fy { 7 - fine_y } else { fine_y };
                    let w0 = self.ram[0x7000 + ch * 16 + py * 2];
                    let w1 = self.ram[0x7000 + ch * 16 + py * 2 + 1];
                    if (w0 | w1) != 0 || opaque {
                        let color_hi = (((attr & 0x3F00) >> 8) + self.col_base) << 4;
                        let px0 = if fx { 7 - fine_x0 } else { fine_x0 };
                        let step_rev = flip ^ fx;
                        for k in 0..span {
                            let px = if step_rev { px0 - k } else { px0 + k };
                            let word = if (px >> 2) == 0 { w0 } else { w1 };
                            let pen = (word >> ((px & 3) * 4)) & 0x000F;
                            if pen != 0 || opaque {
                                dest_line[sx + k] = color_hi | pen;
                                pri_line[sx + k] = (pri_line[sx + k] & pmask) | priority;
                            }
                        }
                    }
                    sx += span;
                }
            }
            return;
        }

        if layer >= 4 {
            return;
        }

        let dbl = self.dblwidth();
        let cols: usize = if dbl { 64 } else { 32 };
        let w_mask = (cols * 16 - 1) as i32;
        let h_mask: i32 = 32 * 16 - 1;
        let map_base = if dbl { layer * 0x1000 } else { layer * 0x0800 };
        let rowscroll_base = (if dbl { 0x4000 } else { 0x2000 }) + layer * 0x0200;

        let raw_x = (self.ctrl[layer].wrapping_add((layer as u16) * 4)) as i16 as i32;
        let base_sx = if flip { raw_x } else { -raw_x };
        let raw_y = self.ctrl[4 + layer] as i16 as i32;
        let base_sy = if flip { -raw_y } else { raw_y };

        let zreg = self.ctrl[0x08 + layer];
        let zoomx = 0x1_0000i32 - i32::from(zreg & 0xFF00);
        let zoomy = 0x1_0000i32 - (i32::from(zreg & 0x00FF) - 0x7F) * 512;
        let tile_count = self.bg_tile_count;

        if layer < 2 && zoomx == 0x1_0000 && zoomy == 0x1_0000 {
            for sy in 0..height {
                let raw_scr_y = vis_y + sy as i32;
                let ty_px = if flip {
                    (256 - 1 - raw_scr_y + base_sy + yd) & h_mask
                } else {
                    (raw_scr_y + base_sy - yd) & h_mask
                };
                let row_idx = (ty_px & 0x1FF) as usize;
                let row_dx = (self.ram[rowscroll_base + row_idx] as i16) as i32;
                let eff_sx = if flip { base_sx + row_dx } else { base_sx - row_dx };
                let x_const =
                    if flip { width as i32 - 1 - vis_x + eff_sx + xd } else { vis_x + eff_sx - xd };
                let tile_row = (ty_px as usize) >> 4;
                let fine_y = (ty_px as usize) & 15;
                let dst_row = sy * width;
                let dest_line = &mut dest[dst_row..dst_row + width];
                let pri_line = &mut pri_buf[dst_row..dst_row + width];
                let map_row = tile_row * cols;

                let mut sx = 0usize;
                while sx < width {
                    let tx_px = if flip {
                        (x_const - sx as i32) & w_mask
                    } else {
                        (x_const + sx as i32) & w_mask
                    } as usize;
                    let fine_x0 = tx_px & 15;
                    let span = if flip {
                        (fine_x0 + 1).min(width - sx)
                    } else {
                        (16 - fine_x0).min(width - sx)
                    };
                    let tile_idx = map_row + (tx_px >> 4);
                    let attr = self.ram[map_base + tile_idx * 2];
                    let code = wrap_mod(
                        usize::from(self.ram[map_base + tile_idx * 2 + 1] & 0x7FFF),
                        tile_count,
                    );
                    let color_hi = ((attr & 0x00FF) + self.col_base) << 4;
                    let fx = (attr & 0x4000) != 0;
                    let fy = (attr & 0x8000) != 0;
                    let py = if fy { 15 - fine_y } else { fine_y };
                    let tile_slice = &self.gfx_bg[code * 256 + py * 16..code * 256 + py * 16 + 16];
                    let px0 = if fx { 15 - fine_x0 } else { fine_x0 };
                    let step_rev = flip ^ fx;

                    if opaque {
                        for k in 0..span {
                            let px = if step_rev { px0 - k } else { px0 + k };
                            let pen = tile_slice[px];
                            dest_line[sx + k] = color_hi | u16::from(pen);
                            pri_line[sx + k] = (pri_line[sx + k] & pmask) | priority;
                        }
                    } else {
                        for k in 0..span {
                            let px = if step_rev { px0 - k } else { px0 + k };
                            let pen = tile_slice[px];
                            if pen != 0 {
                                dest_line[sx + k] = color_hi | u16::from(pen);
                                pri_line[sx + k] = (pri_line[sx + k] & pmask) | priority;
                            }
                        }
                    }
                    sx += span;
                }
            }
        } else {
            let l4 = (layer as i32) * 4;
            let dx_frac = i32::from(255u16.saturating_sub(self.ctrl[0x10 + layer] & 0xFF)) << 8;
            let dy_frac = i32::from(self.ctrl[0x14 + layer] & 0xFF) << 8;
            let sx_start = ((if flip { -base_sx } else { base_sx } + 15 + l4) << 16)
                .wrapping_add(dx_frac)
                .wrapping_add((self.x_offset - 15 - l4).wrapping_mul(zoomx));
            let mut y_index = ((if flip { -base_sy } else { base_sy }) << 16)
                .wrapping_add(dy_frac)
                .wrapping_sub((self.y_offset - vis_y).wrapping_mul(zoomy));

            let is_bg23 = layer >= 2;
            let rowzoom_base =
                (if dbl { 0x5000 } else { 0x3000 }) + layer.saturating_sub(2) * 0x200;
            let colscroll_base =
                (if dbl { 0x5400 } else { 0x3400 }) + layer.saturating_sub(2) * 0x200;
            let rowzoom_en = is_bg23 && (usize::from(self.pri_reg) & (layer - 1)) != 0;

            for sy in 0..height {
                let raw_scr_y = vis_y + sy as i32;
                let ty_px = if is_bg23 {
                    let col_idx = if flip {
                        (0x1FF - ((raw_scr_y - self.y_offset) & 0x1FF)) as usize
                    } else {
                        ((raw_scr_y - self.y_offset) & 0x1FF) as usize
                    };
                    let col_dy = i32::from(self.ram[colscroll_base + col_idx]);
                    ((y_index >> 16).wrapping_add(col_dy)) & h_mask
                } else {
                    (y_index >> 16) & h_mask
                };
                let row_idx = if flip { (0x1FF - ty_px) & 0x1FF } else { ty_px & 0x1FF } as usize;
                let row_dx = (self.ram[rowscroll_base + row_idx] as i16) as i32;
                let row_lo = (i32::from(self.ram[rowscroll_base + 0x0800 + row_idx]) << 8) & 0xFFFF;
                let row_zoom =
                    if rowzoom_en { i32::from(self.ram[rowzoom_base + row_idx]) } else { 0 };
                let x_step = if row_zoom != 0 {
                    zoomx.wrapping_sub(((row_zoom & 0xFF) * 256) & 0xFFFF)
                } else {
                    zoomx
                };
                let mut x_index = sx_start
                    .wrapping_sub(row_dx << 16)
                    .wrapping_sub(row_lo)
                    .wrapping_add(vis_x.wrapping_mul(x_step));
                if is_bg23 && row_zoom != 0 {
                    x_index = x_index.wrapping_sub(
                        (self.x_offset - 0x1F + l4).wrapping_mul((row_zoom & 0xFF) << 8),
                    );
                }
                let tile_row = (ty_px as usize) >> 4;
                let fine_y = (ty_px as usize) & 15;
                let dst_row = sy * width;
                let dest_line = &mut dest[dst_row..dst_row + width];
                let pri_line = &mut pri_buf[dst_row..dst_row + width];
                let map_row = tile_row * cols;
                let mut last_col = usize::MAX;
                let mut cached_color_hi = 0u16;
                let mut cached_fx = false;
                let mut cached_row_off = 0usize;

                for sx in 0..width {
                    let tx_px = ((x_index >> 16) & w_mask) as usize;
                    let tile_col = tx_px >> 4;
                    if tile_col != last_col {
                        last_col = tile_col;
                        let tile_idx = map_row + tile_col;
                        let attr = self.ram[map_base + tile_idx * 2];
                        let code = wrap_mod(
                            usize::from(self.ram[map_base + tile_idx * 2 + 1] & 0x7FFF),
                            tile_count,
                        );
                        cached_color_hi = ((attr & 0x00FF) + self.col_base) << 4;
                        cached_fx = (attr & 0x4000) != 0;
                        let fy = (attr & 0x8000) != 0;
                        let py = if fy { 15 - fine_y } else { fine_y };
                        cached_row_off = code * 256 + py * 16;
                    }
                    let fine_x = tx_px & 15;
                    let px = if cached_fx { 15 - fine_x } else { fine_x };
                    let pen = self.gfx_bg[cached_row_off + px];
                    if pen != 0 || opaque {
                        let dst_x = if flip { width - 1 - sx } else { sx };
                        dest_line[dst_x] = cached_color_hi | u16::from(pen);
                        pri_line[dst_x] = (pri_line[dst_x] & pmask) | priority;
                    }
                    x_index = x_index.wrapping_add(x_step);
                }
                y_index = y_index.wrapping_add(zoomy);
            }
        }
    }
}

impl Stateful for Tc0480Scp {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"T480", 1, |io, _| {
            state_u16_slice(io, &mut self.ram);
            state_u16_slice(io, &mut self.ctrl);
            self.pri_reg.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// TC0280GRD / TC0430GRW (affine rotozoom tilemap)
// ---------------------------------------------------------------------------

/// Taito `TC0280GRD` / `TC0430GRW` affine rotating/zooming 64x64 8x8 tilemap generator.
#[derive(Clone)]
pub struct Tc0280Grd {
    /// 8 KiB (`0x1000` words) tilemap RAM.
    pub ram: Vec<u16>,
    /// 8 control words (`startx_hi`, `startx_lo`, `incxx`, `incyx`, `starty_hi`, `starty_lo`, `incxy`, `incyy`).
    pub ctrl: [u16; 8],
    /// Decoded 8x8 4bpp tiles (64 bytes/tile).
    pub gfx: Vec<u8>,
    /// Number of decoded tiles.
    pub tile_count: usize,
    /// Horizontal increment multiplier (`2` for `TC0280GRD`, `1` for `TC0430GRW`).
    pub x_multiply: i32,
}

impl Tc0280Grd {
    /// Creates a new `TC0280GRD` (`x_multiply = 2`) or `TC0430GRW` (`x_multiply = 1`).
    #[must_use]
    pub fn new(gfx: Vec<u8>, is_tc0430grw: bool) -> Self {
        let tile_count = (gfx.len() / 64).max(1);
        Self {
            ram: vec![0; 0x1000],
            ctrl: [0; 8],
            gfx,
            tile_count,
            x_multiply: if is_tc0430grw { 1 } else { 2 },
        }
    }

    /// Resets RAM and control registers.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.ctrl = [0; 8];
    }

    /// Reads a tilemap RAM word.
    #[inline]
    #[must_use]
    pub fn ram_r(&self, offset: usize) -> u16 {
        self.ram.get(offset & 0x0FFF).copied().unwrap_or(0)
    }

    /// Writes a tilemap RAM word with byte-enable `mask`.
    #[inline]
    pub fn ram_w(&mut self, offset: usize, data: u16, mask: u16) {
        let idx = offset & 0x0FFF;
        self.ram[idx] = (self.ram[idx] & !mask) | (data & mask);
    }

    /// Writes one of the 8 affine control words.
    #[inline]
    pub fn ctrl_w(&mut self, offset: usize, data: u16, mask: u16) {
        if let Some(slot) = self.ctrl.get_mut(offset) {
            *slot = (*slot & !mask) | (data & mask);
        }
    }

    /// Renders the affine rotozoom layer into `dest` and `pri_buf`.
    #[allow(clippy::too_many_arguments)]
    pub fn zoom_draw(
        &self,
        dest: &mut [u16],
        pri_buf: &mut [u8],
        width: usize,
        height: usize,
        vis_x: i32,
        vis_y: i32,
        xoffset: i32,
        yoffset: i32,
        base_color: u16,
        priority: u8,
        pmask: u8,
    ) {
        let mut startx = (i32::from(self.ctrl[0] & 0xFF) << 16) | i32::from(self.ctrl[1]);
        if (startx & 0x0080_0000) != 0 {
            startx -= 0x0100_0000;
        }
        let incxx = i32::from(self.ctrl[2] as i16) * self.x_multiply;
        let incyx = i32::from(self.ctrl[3] as i16);

        let mut starty = (i32::from(self.ctrl[4] & 0xFF) << 16) | i32::from(self.ctrl[5]);
        if (starty & 0x0080_0000) != 0 {
            starty -= 0x0100_0000;
        }
        let incxy = i32::from(self.ctrl[6] as i16) * self.x_multiply;
        let incyy = i32::from(self.ctrl[7] as i16);

        startx = startx.wrapping_sub(xoffset.wrapping_mul(incxx) + yoffset.wrapping_mul(incyx));
        starty = starty.wrapping_sub(xoffset.wrapping_mul(incxy) + yoffset.wrapping_mul(incyy));

        // 16.16 fixed point (MAME shifts start/inc left by 4 from 12-bit fractional format).
        let sx0 = startx << 4;
        let sy0 = starty << 4;
        let dxx = incxx << 4;
        let dxy = incxy << 4;
        let dyx = incyx << 4;
        let dyy = incyy << 4;

        let tile_count = self.tile_count;
        for sy in 0..height {
            let y_screen = vis_y + sy as i32;
            let mut cx =
                sx0.wrapping_add(y_screen.wrapping_mul(dyx)).wrapping_add(vis_x.wrapping_mul(dxx));
            let mut cy =
                sy0.wrapping_add(y_screen.wrapping_mul(dyy)).wrapping_add(vis_x.wrapping_mul(dxy));
            let dst_row = sy * width;
            let dest_line = &mut dest[dst_row..dst_row + width];
            let pri_line = &mut pri_buf[dst_row..dst_row + width];

            for sx in 0..width {
                let tx = ((cx >> 16) & 0x1FF) as usize;
                let ty = ((cy >> 16) & 0x1FF) as usize;
                let attr = self.ram[(ty >> 3) * 64 + (tx >> 3)];
                let code = wrap_mod(usize::from(attr & 0x3FFF), tile_count);
                let pen = self.gfx[code * 64 + (ty & 7) * 8 + (tx & 7)];
                if pen != 0 {
                    let color = (((attr >> 14) & 3) + base_color) & 0xFF;
                    dest_line[sx] = (color << 4) | u16::from(pen);
                    pri_line[sx] = (pri_line[sx] & pmask) | priority;
                }
                cx = cx.wrapping_add(dxx);
                cy = cy.wrapping_add(dxy);
            }
        }
    }
}

impl Stateful for Tc0280Grd {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"T280", 1, |io, _| {
            state_u16_slice(io, &mut self.ram);
            state_u16_slice(io, &mut self.ctrl);
        });
    }
}

// ---------------------------------------------------------------------------
// TC0140SYT / PC060HA (68000 <-> Z80 sound communication controller)
// ---------------------------------------------------------------------------

const SYT_PORT01_FULL: u8 = 0x01;
const SYT_PORT23_FULL: u8 = 0x02;
const SYT_PORT01_FULL_MASTER: u8 = 0x04;
const SYT_PORT23_FULL_MASTER: u8 = 0x08;

/// Taito `TC0140SYT` / `PC060HA` 4-nibble bidirectional main-to-sound CPU comm chip.
#[derive(Clone, Debug, Default)]
pub struct Tc0140Syt {
    main_mode: u8,
    sub_mode: u8,
    status: u8,
    nmi_enabled: bool,
    slave_data: [u8; 4],
    master_data: [u8; 4],
    /// Current sound CPU reset pin level driven by mode 4 writes.
    pub sound_reset: bool,
}

impl Tc0140Syt {
    /// Creates a freshly reset `TC0140SYT`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            main_mode: 0,
            sub_mode: 0,
            status: 0,
            nmi_enabled: false,
            slave_data: [0; 4],
            master_data: [0; 4],
            sound_reset: false,
        }
    }

    /// Resets all latches and flags.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Returns `true` when the slave Z80 NMI line is currently asserted.
    #[inline]
    #[must_use]
    pub const fn nmi_asserted(&self) -> bool {
        self.nmi_enabled && (self.status & (SYT_PORT01_FULL | SYT_PORT23_FULL)) != 0
    }

    /// Master CPU port-select write (`0..=4`).
    #[inline]
    pub fn master_port_w(&mut self, data: u8) {
        self.main_mode = data & 0x0F;
    }

    /// Master CPU data/control write. Returns `true` if the sound CPU should be reset.
    #[inline]
    pub fn master_comm_w(&mut self, data: u8) -> bool {
        let nibble = data & 0x0F;
        match self.main_mode {
            0 => {
                self.slave_data[0] = nibble;
                self.main_mode = 1;
            }
            1 => {
                self.slave_data[1] = nibble;
                self.main_mode = 2;
                self.status |= SYT_PORT01_FULL;
            }
            2 => {
                self.slave_data[2] = nibble;
                self.main_mode = 3;
            }
            3 => {
                self.slave_data[3] = nibble;
                self.main_mode = 4;
                self.status |= SYT_PORT23_FULL;
            }
            4 => {
                let prev = self.sound_reset;
                self.sound_reset = nibble != 0;
                return prev && !self.sound_reset;
            }
            _ => {}
        }
        false
    }

    /// Master CPU data/status read.
    #[inline]
    pub fn master_comm_r(&mut self) -> u8 {
        match self.main_mode {
            0 => {
                self.main_mode = 1;
                self.master_data[0]
            }
            1 => {
                self.main_mode = 2;
                self.status &= !SYT_PORT01_FULL_MASTER;
                self.master_data[1]
            }
            2 => {
                self.main_mode = 3;
                self.master_data[2]
            }
            3 => {
                self.main_mode = 4;
                self.status &= !SYT_PORT23_FULL_MASTER;
                self.master_data[3]
            }
            4 => self.status,
            _ => 0,
        }
    }

    /// Slave Z80 port-select write (`0..=6`).
    #[inline]
    pub fn slave_port_w(&mut self, data: u8) {
        self.sub_mode = data & 0x0F;
    }

    /// Slave Z80 data/NMI-control write.
    #[inline]
    pub fn slave_comm_w(&mut self, data: u8) {
        let nibble = data & 0x0F;
        match self.sub_mode {
            0 => {
                self.master_data[0] = nibble;
                self.sub_mode = 1;
            }
            1 => {
                self.master_data[1] = nibble;
                self.sub_mode = 2;
                self.status |= SYT_PORT01_FULL_MASTER;
            }
            2 => {
                self.master_data[2] = nibble;
                self.sub_mode = 3;
            }
            3 => {
                self.master_data[3] = nibble;
                self.sub_mode = 4;
                self.status |= SYT_PORT23_FULL_MASTER;
            }
            5 => {
                self.nmi_enabled = false;
            }
            6 => {
                self.nmi_enabled = true;
            }
            _ => {}
        }
    }

    /// Slave Z80 data/status read.
    #[inline]
    pub fn slave_comm_r(&mut self) -> u8 {
        match self.sub_mode {
            0 => {
                self.sub_mode = 1;
                self.slave_data[0]
            }
            1 => {
                self.sub_mode = 2;
                self.status &= !SYT_PORT01_FULL;
                self.slave_data[1]
            }
            2 => {
                self.sub_mode = 3;
                self.slave_data[2]
            }
            3 => {
                self.sub_mode = 4;
                self.status &= !SYT_PORT23_FULL;
                self.slave_data[3]
            }
            4 => self.status,
            _ => 0,
        }
    }
}

impl Stateful for Tc0140Syt {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TSYT", 1, |io, _| {
            self.main_mode.state(io);
            self.sub_mode.state(io);
            self.status.state(io);
            self.nmi_enabled.state(io);
            io.bytes(&mut self.slave_data);
            io.bytes(&mut self.master_data);
            self.sound_reset.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// TC0220IOC / TC0510NIO / TC0040IOC & TC0360PRI
// ---------------------------------------------------------------------------

/// Taito `TC0220IOC` / `TC0510NIO` 8-register I/O and coin/watchdog controller.
#[derive(Clone, Debug, Default)]
pub struct Tc0220Ioc {
    /// Latched output registers (`0..=7`).
    pub regs: [u8; 8],
    /// Address port latch (used when operating as `TC0040IOC`).
    pub port: u8,
}

impl Tc0220Ioc {
    /// Creates a new `TC0220IOC` / `TC0510NIO` / `TC0040IOC`.
    #[must_use]
    pub const fn new() -> Self {
        Self { regs: [0; 8], port: 0 }
    }

    /// Resets internal registers.
    pub fn reset(&mut self) {
        self.regs = [0; 8];
        self.port = 0;
    }

    /// Reads register `offset & 7` using supplied external port bytes `[dswa, dswb, p1, p2, coin]`.
    #[inline]
    #[must_use]
    pub fn read(&self, offset: usize, dswa: u8, dswb: u8, p1: u8, p2: u8, coin: u8) -> u8 {
        match offset & 7 {
            0 => dswa,
            1 => dswb,
            2 => p1,
            3 => p2,
            4 => self.regs[4],
            7 => coin,
            _ => 0xFF,
        }
    }

    /// Writes register `offset & 7`.
    #[inline]
    pub fn write(&mut self, offset: usize, data: u8) {
        self.regs[offset & 7] = data;
    }

    /// `TC0040IOC` multiplexed read (`offset & 1 == 1` resets watchdog and returns `0`).
    #[inline]
    #[must_use]
    pub fn read_tc0040(&self, offset: usize, dswa: u8, dswb: u8, p1: u8, p2: u8, coin: u8) -> u8 {
        if (offset & 1) != 0 {
            0
        } else {
            self.read(usize::from(self.port), dswa, dswb, p1, p2, coin)
        }
    }

    /// `TC0040IOC` multiplexed write (`offset & 1 == 1` sets port index; `0` writes data).
    #[inline]
    pub fn write_tc0040(&mut self, offset: usize, data: u8) {
        if (offset & 1) != 0 {
            self.port = data;
        } else {
            self.write(usize::from(self.port), data);
        }
    }
}

impl Stateful for Tc0220Ioc {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TIOC", 1, |io, _| {
            io.bytes(&mut self.regs);
            self.port.state(io);
        });
    }
}

/// Taito `TC0360PRI` 16-byte layer/sprite priority mixer controller.
#[derive(Clone, Debug, Default)]
pub struct Tc0360Pri {
    /// 16 priority control registers.
    pub regs: [u8; 16],
}

impl Tc0360Pri {
    /// Creates a new `TC0360PRI`.
    #[must_use]
    pub const fn new() -> Self {
        Self { regs: [0; 16] }
    }

    /// Resets all priority registers.
    pub fn reset(&mut self) {
        self.regs = [0; 16];
    }

    /// Reads register `offset & 15`.
    #[inline]
    #[must_use]
    pub fn read(&self, offset: usize) -> u8 {
        self.regs[offset & 15]
    }

    /// Writes register `offset & 15`.
    #[inline]
    pub fn write(&mut self, offset: usize, data: u8) {
        self.regs[offset & 15] = data;
    }
}

impl Stateful for Tc0360Pri {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TPRI", 1, |io, _| {
            io.bytes(&mut self.regs);
        });
    }
}

// ---------------------------------------------------------------------------
// PC080SN (dual-layer 8x8 tilemap generator) & PC090OJ (16x16 sprite chip)
// ---------------------------------------------------------------------------

/// Taito `PC080SN` dual-layer 64x64 (or 128x64 double-width) 8x8 tilemap generator.
#[derive(Clone)]
pub struct Pc080Sn {
    /// 64 KiB (`0x8000` words) video RAM.
    pub ram: Vec<u16>,
    /// Control registers: `[scrollx0, scrollx1, scrolly0, scrolly1, ctrl]`.
    pub ctrl: [u16; 8],
    /// Decoded 8x8 4bpp tile graphics (64 bytes/tile).
    pub gfx: Vec<u8>,
    /// Number of decoded tiles.
    pub tile_count: usize,
    /// Double-width (`128x64`, Darius) tilemap mode.
    pub dblwidth: bool,
    /// Invert Y scroll values (used by some boards).
    pub y_invert: bool,
    /// X display offset.
    pub x_offset: i32,
    /// Y display offset.
    pub y_offset: i32,
}

impl Pc080Sn {
    /// Creates a new `PC080SN`.
    #[must_use]
    pub fn new(gfx: Vec<u8>, dblwidth: bool) -> Self {
        let tile_count = (gfx.len() / 64).max(1);
        Self {
            ram: vec![0; 0x8000],
            ctrl: [0; 8],
            gfx,
            tile_count,
            dblwidth,
            y_invert: false,
            x_offset: 0,
            y_offset: 0,
        }
    }

    /// Resets RAM and scroll registers.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.ctrl = [0; 8];
    }

    /// Reads tilemap RAM word.
    #[inline]
    #[must_use]
    pub fn ram_r(&self, offset: usize) -> u16 {
        self.ram.get(offset & 0x7FFF).copied().unwrap_or(0)
    }

    /// Writes tilemap RAM word with byte-enable `mask`.
    #[inline]
    pub fn ram_w(&mut self, offset: usize, data: u16, mask: u16) {
        let idx = offset & 0x7FFF;
        self.ram[idx] = (self.ram[idx] & !mask) | (data & mask);
    }

    /// Writes X scroll register (`offset` 0 or 1).
    #[inline]
    pub fn xscroll_w(&mut self, offset: usize, data: u16, mask: u16) {
        let idx = offset & 1;
        self.ctrl[idx] = (self.ctrl[idx] & !mask) | (data & mask);
    }

    /// Writes Y scroll register (`offset` 0 or 1).
    #[inline]
    pub fn yscroll_w(&mut self, offset: usize, data: u16, mask: u16) {
        let idx = 2 + (offset & 1);
        self.ctrl[idx] = (self.ctrl[idx] & !mask) | (data & mask);
    }

    /// Writes control word (`bit 0` = flipscreen).
    #[inline]
    pub fn ctrl_w(&mut self, offset: usize, data: u16, mask: u16) {
        let idx = 4 + (offset & 3);
        self.ctrl[idx] = (self.ctrl[idx] & !mask) | (data & mask);
    }

    /// Draws layer `0` (BG) or `1` (FG) into `dest` and `pri_buf`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_layer(
        &self,
        dest: &mut [u16],
        pri_buf: &mut [u8],
        width: usize,
        height: usize,
        vis_x: i32,
        vis_y: i32,
        layer: usize,
        opaque: bool,
        priority: u8,
        pmask: u8,
    ) {
        let l = layer & 1;
        let flip = (self.ctrl[4] & 1) != 0;
        let cols: usize = if self.dblwidth { 128 } else { 64 };
        let w_mask = (cols * 8 - 1) as i32;
        let h_mask: i32 = 64 * 8 - 1;
        let map_base = l * 0x4000;
        let rowscroll_base = map_base + 0x2000;

        let base_sx = -(self.ctrl[l] as i16) as i32;
        let raw_sy = self.ctrl[2 + l] as i16 as i32;
        let base_sy = if self.y_invert { raw_sy } else { -raw_sy };
        let scrolldx = -16 + self.x_offset;
        let scrolldy = self.y_offset;

        let tile_count = self.tile_count;
        for sy in 0..height {
            let raw_y = vis_y + sy as i32;
            let row_dx = if self.dblwidth {
                0
            } else {
                (self.ram[rowscroll_base + ((raw_y - scrolldy) & 0xFF) as usize] as i16) as i32
            };
            let eff_sx = base_sx - row_dx;
            let x_const = if flip {
                width as i32 - 1 - vis_x + eff_sx + scrolldx
            } else {
                vis_x + eff_sx - scrolldx
            };
            let ty_px = if flip {
                (256 - 1 - raw_y + base_sy + scrolldy) & h_mask
            } else {
                (raw_y + base_sy - scrolldy) & h_mask
            };
            let tile_row = (ty_px as usize) >> 3;
            let fine_y = (ty_px as usize) & 7;
            let dst_row = sy * width;
            let dest_line = &mut dest[dst_row..dst_row + width];
            let pri_line = &mut pri_buf[dst_row..dst_row + width];
            let map_row = tile_row * cols;

            let mut sx = 0usize;
            while sx < width {
                let tx_px = if flip {
                    (x_const - sx as i32) & w_mask
                } else {
                    (x_const + sx as i32) & w_mask
                } as usize;
                let fine_x0 = tx_px & 7;
                let span = if flip {
                    (fine_x0 + 1).min(width - sx)
                } else {
                    (8 - fine_x0).min(width - sx)
                };
                let tile_idx = map_row + (tx_px >> 3);
                let (attr, code_raw) = if self.dblwidth {
                    (self.ram[map_base + tile_idx], self.ram[map_base + tile_idx + 0x2000])
                } else {
                    (self.ram[map_base + tile_idx * 2], self.ram[map_base + tile_idx * 2 + 1])
                };
                let code = wrap_mod(usize::from(code_raw & 0x3FFF), tile_count);
                let color_hi = ((attr & 0x01FF) << 4) & 0x0FF0;
                let fx = (attr & 0x4000) != 0;
                let fy = (attr & 0x8000) != 0;
                let py = if fy { 7 - fine_y } else { fine_y };
                let tile_slice = &self.gfx[code * 64 + py * 8..code * 64 + py * 8 + 8];
                let px0 = if fx { 7 - fine_x0 } else { fine_x0 };
                let step_rev = flip ^ fx;

                if opaque {
                    for k in 0..span {
                        let px = if step_rev { px0 - k } else { px0 + k };
                        let pen = tile_slice[px];
                        dest_line[sx + k] = color_hi | u16::from(pen);
                        pri_line[sx + k] = (pri_line[sx + k] & pmask) | priority;
                    }
                } else {
                    for k in 0..span {
                        let px = if step_rev { px0 - k } else { px0 + k };
                        let pen = tile_slice[px];
                        if pen != 0 {
                            dest_line[sx + k] = color_hi | u16::from(pen);
                            pri_line[sx + k] = (pri_line[sx + k] & pmask) | priority;
                        }
                    }
                }
                sx += span;
            }
        }
    }
}

impl Stateful for Pc080Sn {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"P080", 1, |io, _| {
            state_u16_slice(io, &mut self.ram);
            state_u16_slice(io, &mut self.ctrl);
        });
    }
}

/// Taito `PC090OJ` 256-entry 16x16 sprite generator.
#[derive(Clone)]
pub struct Pc090Oj {
    /// 16 KiB (`0x2000` words) sprite RAM.
    pub ram: Vec<u16>,
    /// Double-buffered snapshot of active sprite RAM.
    pub ram_buffered: Vec<u16>,
    /// Internal flip control register (`ram[0xDFF]`).
    pub ctrl: u16,
    /// External sprite color/priority control word.
    pub sprite_ctrl: u16,
    /// Decoded 16x16 4bpp sprite graphics (256 bytes/tile).
    pub gfx: Vec<u8>,
    /// Number of decoded sprite tiles.
    pub tile_count: usize,
    /// Whether double buffering on VBlank (`eof_callback`) is used.
    pub use_buffer: bool,
    /// X offset (pixels).
    pub x_offset: i32,
    /// Y offset (pixels).
    pub y_offset: i32,
}

impl Pc090Oj {
    /// Creates a new `PC090OJ`.
    #[must_use]
    pub fn new(gfx: Vec<u8>, use_buffer: bool) -> Self {
        let tile_count = (gfx.len() / 256).max(1);
        Self {
            ram: vec![0; 0x2000],
            ram_buffered: vec![0; 0x2000],
            ctrl: 0,
            sprite_ctrl: 0,
            gfx,
            tile_count,
            use_buffer,
            x_offset: 0,
            y_offset: 0,
        }
    }

    /// Resets sprite RAM and control registers.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.ram_buffered.fill(0);
        self.ctrl = 0;
        self.sprite_ctrl = 0;
    }

    /// Reads sprite RAM word.
    #[inline]
    #[must_use]
    pub fn word_r(&self, offset: usize) -> u16 {
        self.ram.get(offset & 0x1FFF).copied().unwrap_or(0)
    }

    /// Writes sprite RAM word with byte-enable `mask`.
    #[inline]
    pub fn word_w(&mut self, offset: usize, data: u16, mask: u16) {
        let idx = offset & 0x1FFF;
        let val = (self.ram[idx] & !mask) | (data & mask);
        self.ram[idx] = val;
        if !self.use_buffer {
            self.ram_buffered[idx] = val;
        }
        if idx == 0x0DFF {
            self.ctrl = val;
        }
    }

    /// Latches sprite RAM at end-of-frame when double buffering is enabled.
    pub fn eof_callback(&mut self) {
        if self.use_buffer {
            self.ram_buffered[..0x400].copy_from_slice(&self.ram[..0x400]);
        }
    }

    /// Draws all 256 sprites into `dest` using priority mask `pri_mask` against `pri_buf`.
    ///
    /// A sprite pixel is skipped when `(pri_buf[i] & pri_mask) != 0` or a higher-priority
    /// sprite already wrote bit `0x80`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_sprites(
        &self,
        dest: &mut [u16],
        pri_buf: &mut [u8],
        width: usize,
        height: usize,
        vis_x: i32,
        vis_y: i32,
        sprite_colbank: u16,
        pri_mask: u8,
    ) {
        // First sprite in RAM has highest priority -> draw front-to-back with pri bit 7 guard.
        for s in 0..256 {
            let offs = s * 4;
            let data = self.ram_buffered[offs];
            let mut flipy = (data & 0x8000) != 0;
            let mut flipx = (data & 0x4000) != 0;
            let color = (data & 0x000F) | sprite_colbank;
            let code = usize::from(self.ram_buffered[offs + 2] & 0x1FFF);
            if code == 0 {
                continue;
            }
            let code = wrap_mod(code, self.tile_count);
            let mut x = i32::from(self.ram_buffered[offs + 3] & 0x01FF);
            let mut y = i32::from(self.ram_buffered[offs + 1] & 0x01FF);
            if x > 0x140 {
                x -= 0x200;
            }
            if y > 0x140 {
                y -= 0x200;
            }
            if (self.ctrl & 1) == 0 {
                x = 320 - x - 16;
                y = 256 - y - 16;
                flipx = !flipx;
                flipy = !flipy;
            }
            x += self.x_offset - vis_x;
            y += self.y_offset - vis_y;

            for py in 0..16i32 {
                let sy = y + py;
                if sy < 0 || sy >= height as i32 {
                    continue;
                }
                let src_y = if flipy { 15 - py } else { py } as usize;
                let dst_row = (sy as usize) * width;
                for px in 0..16i32 {
                    let sx = x + px;
                    if sx < 0 || sx >= width as i32 {
                        continue;
                    }
                    let src_x = if flipx { 15 - px } else { px } as usize;
                    let pen = self.gfx[code * 256 + src_y * 16 + src_x];
                    if pen != 0 {
                        let idx = dst_row + (sx as usize);
                        let p = pri_buf[idx];
                        if (p & 0x80) == 0 {
                            if (p & pri_mask) == 0 {
                                dest[idx] = ((color << 4) | u16::from(pen)) & 0x0FFF;
                            }
                            pri_buf[idx] = p | 0x80;
                        }
                    }
                }
            }
        }
    }
}

impl Stateful for Pc090Oj {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"P090", 1, |io, _| {
            state_u16_slice(io, &mut self.ram);
            state_u16_slice(io, &mut self.ram_buffered);
            self.ctrl.state(io);
            self.sprite_ctrl.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// TC0080VCO (Taito H / Taito Z combined tilemap & zooming sprite chip)
// ---------------------------------------------------------------------------

const TC0080VCO_ZOOMY_TABLE: [i32; 128] = [
    0x00, 0x01, 0x01, 0x02, 0x02, 0x03, 0x04, 0x05, 0x06, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0A, 0x0B,
    0x0B, 0x0C, 0x0C, 0x0D, 0x0E, 0x0E, 0x0F, 0x10, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x16,
    0x17, 0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F, 0x20, 0x21, 0x22, 0x24, 0x25, 0x26, 0x27,
    0x28, 0x2A, 0x2B, 0x2C, 0x2E, 0x30, 0x31, 0x32, 0x34, 0x36, 0x37, 0x38, 0x3A, 0x3C, 0x3E, 0x3F,
    0x40, 0x41, 0x42, 0x42, 0x43, 0x43, 0x44, 0x44, 0x45, 0x45, 0x46, 0x46, 0x47, 0x47, 0x48, 0x49,
    0x4A, 0x4A, 0x4B, 0x4B, 0x4C, 0x4D, 0x4E, 0x4F, 0x4F, 0x50, 0x51, 0x51, 0x52, 0x53, 0x54, 0x55,
    0x56, 0x57, 0x58, 0x59, 0x5A, 0x5B, 0x5C, 0x5D, 0x5E, 0x5F, 0x60, 0x61, 0x62, 0x63, 0x64, 0x66,
    0x67, 0x68, 0x6A, 0x6B, 0x6C, 0x6E, 0x6F, 0x71, 0x72, 0x74, 0x76, 0x78, 0x80, 0x7B, 0x7D, 0x7F,
];

/// Sprite priority selection mode for [`Tc0080Vco::draw_sprites`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tc0080SpritePriority {
    /// Draw all sprites (Syvalion).
    All,
    /// Record Breaker / Tetris split at sprite word offset `0x01B0`:
    /// `0` draws `offs >= 0x01B0`, `1` draws `offs < 0x01B0`.
    Recordbr(u8),
    /// Dynamite League: `pribit = (spriteram[offs] >> 12) & 1`, forced to `0` when
    /// `zoomx < 63`, and forced to `1` when `scroll_ram[2] & 0x8000 != 0`.
    Dleague(u8),
}

/// Taito `TC0080VCO` combined dual 16x16 tilemap, 3bpp 8x8 FG0, and zooming sprite generator.
#[derive(Clone)]
pub struct Tc0080Vco {
    /// `0x21000` bytes (`0x10800` words) internal RAM.
    pub ram: Vec<u16>,
    /// Decoded 16x16 4bpp tile/sprite graphics (256 bytes/tile).
    pub gfx: Vec<u8>,
    /// Number of decoded tiles.
    pub tile_count: usize,
    /// BG X display offset.
    pub bg_xoffs: i32,
    /// BG Y display offset.
    pub bg_yoffs: i32,
    /// Whether FG0 3bpp text layer is enabled.
    pub has_fg0: bool,
    /// Color base offset (in palette entries).
    pub colbase: u16,
}

impl Tc0080Vco {
    /// Creates a new `TC0080VCO`.
    #[must_use]
    pub fn new(gfx: Vec<u8>, has_fg0: bool) -> Self {
        let tile_count = (gfx.len() / 256).max(1);
        Self {
            ram: vec![0; 0x10800],
            gfx,
            tile_count,
            bg_xoffs: 0,
            bg_yoffs: 0,
            has_fg0,
            colbase: 0,
        }
    }

    /// Resets RAM.
    pub fn reset(&mut self) {
        self.ram.fill(0);
    }

    /// Reads RAM word (`0..0x10800`).
    #[inline]
    #[must_use]
    pub fn word_r(&self, offset: usize) -> u16 {
        self.ram.get(offset).copied().unwrap_or(0)
    }

    /// Writes RAM word (`0..0x10800`) with byte-enable `mask`.
    #[inline]
    pub fn word_w(&mut self, offset: usize, data: u16, mask: u16) {
        if let Some(slot) = self.ram.get_mut(offset) {
            *slot = (*slot & !mask) | (data & mask);
        }
    }

    /// Returns `true` when screen flip (`scroll_ram[0] & 0x0C00 != 0`) is set.
    #[inline]
    #[must_use]
    pub fn flipscreen(&self) -> bool {
        (self.ram[0x10400] & 0x0C00) != 0
    }

    /// Draws BG0 (`layer = 0`), BG1 (`layer = 1`), or FG0 (`layer = 2`).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_tilemap(
        &self,
        dest: &mut [u16],
        pri_buf: &mut [u8],
        width: usize,
        height: usize,
        vis_x: i32,
        vis_y: i32,
        layer: usize,
        opaque: bool,
        priority: u8,
        pmask: u8,
    ) {
        let flip = self.flipscreen();
        if layer == 2 {
            if !self.has_fg0 {
                return;
            }
            // 64x64 8x8 3bpp RAM text layer (two tile indices per word at 0x01000..0x01FFF).
            for sy in 0..height {
                let raw_y = vis_y + sy as i32;
                let ty_px = ((raw_y - 48) & 0x1FF) as usize;
                let tile_row = ty_px >> 3;
                let fine_y = ty_px & 7;
                let dst_row = sy * width;
                let dest_line = &mut dest[dst_row..dst_row + width];
                let pri_line = &mut pri_buf[dst_row..dst_row + width];
                let mut sx = 0usize;
                while sx < width {
                    let raw_x = ((vis_x + sx as i32) & 0x1FF) as usize;
                    let fine_x0 = raw_x & 7;
                    let span = (8 - fine_x0).min(width - sx);
                    let t_idx = tile_row * 64 + (raw_x >> 3);
                    let word = self.ram[0x0800 + (t_idx >> 1)];
                    let ch = usize::from(if (t_idx & 1) == 0 { word >> 8 } else { word & 0xFF });
                    let lo_w = self.ram[ch * 8 + fine_y];
                    let hi_w = self.ram[0x8000 + ch * 8 + fine_y];
                    if (lo_w | (hi_w & 0xFF)) != 0 || opaque {
                        let base = self.colbase + 512;
                        for k in 0..span {
                            let bit = 7 - (fine_x0 + k);
                            let b0 = ((lo_w & 0xFF) >> bit) & 1;
                            let b1 = ((lo_w >> 8) >> bit) & 1;
                            let b2 = ((hi_w & 0xFF) >> bit) & 1;
                            let pen = (b2 << 2) | (b1 << 1) | b0;
                            if pen != 0 || opaque {
                                dest_line[sx + k] = (base + pen) & 0x0FFF;
                                pri_line[sx + k] = (pri_line[sx + k] & pmask) | priority;
                            }
                        }
                    }
                    sx += span;
                }
            }
            return;
        }

        let scroll_ram = &self.ram[0x10400..0x10408];
        let base_sx = i32::from(scroll_ram[1 + layer] & 0x03FF);
        let base_sy = i32::from(scroll_ram[3 + layer] & 0x03FF);
        let bg_code_base = if layer == 0 { 0x6000usize } else { 0x7000usize };
        let bg_attr_base = if layer == 0 { 0xE000usize } else { 0xF000usize };
        let rowscroll_base = 0x10000usize;

        let zoom = scroll_ram[6 + layer];
        let zx_reg = i32::from((zoom >> 8) & 0xFF);
        let zy_reg = i32::from(zoom & 0xFF);
        let tile_count = self.tile_count;

        if zx_reg == 0x3F && zy_reg == 0x7F {
            for sy in 0..height {
                let raw_y = vis_y + sy as i32;
                let ty_px = ((if flip {
                    511 - raw_y - base_sy + 2
                } else {
                    raw_y + base_sy - self.bg_yoffs
                }) & 0x3FF) as usize;
                let row_dx = if layer == 0 {
                    let r = i32::from(self.ram[rowscroll_base + (ty_px & 0x1FF)] as i16);
                    if flip { -r } else { r }
                } else {
                    0
                };
                let x_const = if flip {
                    511 - vis_x - base_sx - row_dx
                } else {
                    vis_x - base_sx - row_dx - self.bg_xoffs
                };
                let tile_row = ty_px >> 4;
                let fine_y = ty_px & 15;
                let dst_row = sy * width;
                let dest_line = &mut dest[dst_row..dst_row + width];
                let pri_line = &mut pri_buf[dst_row..dst_row + width];
                let map_row = tile_row * 64;

                let mut sx = 0usize;
                while sx < width {
                    let tx_px = if flip {
                        (x_const - sx as i32) & 0x3FF
                    } else {
                        (x_const + sx as i32) & 0x3FF
                    } as usize;
                    let fine_x0 = tx_px & 15;
                    let span = if flip {
                        (fine_x0 + 1).min(width - sx)
                    } else {
                        (16 - fine_x0).min(width - sx)
                    };
                    let tile_idx = map_row + (tx_px >> 4);
                    let code = wrap_mod(
                        usize::from(self.ram[bg_code_base + tile_idx] & 0x7FFF),
                        tile_count,
                    );
                    let attr = self.ram[bg_attr_base + tile_idx];
                    let color_base = self.colbase + ((attr & 0x001F) << 4);
                    let fx = (attr & 0x0040) != 0;
                    let fy = (attr & 0x0080) != 0;
                    let py = if fy { 15 - fine_y } else { fine_y };
                    let tile_slice = &self.gfx[code * 256 + py * 16..code * 256 + py * 16 + 16];
                    let px0 = if fx { 15 - fine_x0 } else { fine_x0 };
                    let step_rev = flip ^ fx;

                    if opaque {
                        for k in 0..span {
                            let px = if step_rev { px0 - k } else { px0 + k };
                            let pen = tile_slice[px];
                            dest_line[sx + k] = (color_base + u16::from(pen)) & 0x0FFF;
                            pri_line[sx + k] = (pri_line[sx + k] & pmask) | priority;
                        }
                    } else {
                        for k in 0..span {
                            let px = if step_rev { px0 - k } else { px0 + k };
                            let pen = tile_slice[px];
                            if pen != 0 {
                                dest_line[sx + k] = (color_base + u16::from(pen)) & 0x0FFF;
                                pri_line[sx + k] = (pri_line[sx + k] & pmask) | priority;
                            }
                        }
                    }
                    sx += span;
                }
            }
            return;
        }

        // Zoomed BG0 / BG1 scanline draw (matches MAME tc0080vco bg0/bg1_tilemap_draw).
        let zoomx = if zx_reg < 63 {
            let dx = 16 - (zx_reg + 2) / 8;
            let ex = (zx_reg + 2) % 8;
            ((dx << 3) - ex) << 10
        } else {
            0x10000 - ((zx_reg - 0x3F) * 256)
        };
        let zoomy = if zy_reg < 127 {
            let dy = 16 - (zy_reg + 2) / 16;
            let ey = (zy_reg + 2) % 16;
            ((dy << 4) - ey) << 9
        } else {
            0x10000 - ((zy_reg - 0x7F) * 512)
        };

        let min_x = vis_x;
        let max_x = vis_x + width as i32 - 1;
        let min_y = vis_y;
        let max_y = vis_y + height as i32 - 1;
        let s_raw_x = i32::from(scroll_ram[1 + layer]);
        let s_raw_y = i32::from(scroll_ram[3 + layer]);

        let sx_base = if !flip {
            ((-s_raw_x - 1) << 16).wrapping_add(min_x.wrapping_mul(zoomx))
        } else {
            (((0x200 + s_raw_x) << 16).wrapping_sub((max_x + min_x).wrapping_mul(zoomx - 0x10000)))
                .wrapping_add(min_x.wrapping_mul(zoomx))
        };
        let mut y_index = if !flip {
            ((s_raw_y - 1) << 16).wrapping_add(min_y.wrapping_mul(zoomy))
        } else if layer == 0 {
            ((-s_raw_y - 2) << 16)
                .wrapping_add(min_y.wrapping_mul(zoomy))
                .wrapping_sub((max_y + min_y).wrapping_mul(zoomy - 0x10000))
        } else {
            ((0x3FE - s_raw_y) << 16)
                .wrapping_add(min_y.wrapping_mul(zoomy))
                .wrapping_sub((max_y + min_y).wrapping_mul(zoomy - 0x10000))
        };

        for sy in 0..height {
            let src_y = ((y_index >> 16) & 0x3FF) as usize;
            let row_shift = if layer == 0 {
                let r_idx = if flip { 0x1FF - (src_y & 0x1FF) } else { src_y & 0x1FF };
                i32::from(self.ram[rowscroll_base + r_idx]) << 16
            } else {
                0
            };
            let mut x_index = sx_base.wrapping_sub(row_shift);
            let tile_row = src_y >> 4;
            let fine_y = src_y & 15;
            let dst_row = sy * width;
            let dest_line = &mut dest[dst_row..dst_row + width];
            let pri_line = &mut pri_buf[dst_row..dst_row + width];
            let map_row = tile_row * 64;
            let mut last_col = usize::MAX;
            let mut cached_color_base = 0u16;
            let mut cached_fx = false;
            let mut cached_row_off = 0usize;

            for sx in 0..width {
                let src_x = ((x_index >> 16) & 0x3FF) as usize;
                let tile_col = src_x >> 4;
                if tile_col != last_col {
                    last_col = tile_col;
                    let tile_idx = map_row + tile_col;
                    let code = wrap_mod(
                        usize::from(self.ram[bg_code_base + tile_idx] & 0x7FFF),
                        tile_count,
                    );
                    let attr = self.ram[bg_attr_base + tile_idx];
                    cached_color_base = self.colbase + ((attr & 0x001F) << 4);
                    cached_fx = (attr & 0x0040) != 0;
                    let fy = (attr & 0x0080) != 0;
                    let py = if fy { 15 - fine_y } else { fine_y };
                    cached_row_off = code * 256 + py * 16;
                }
                let fine_x = src_x & 15;
                let px = if cached_fx { 15 - fine_x } else { fine_x };
                let pen = self.gfx[cached_row_off + px];
                if pen != 0 || opaque {
                    dest_line[sx] = (cached_color_base + u16::from(pen)) & 0x0FFF;
                    pri_line[sx] = (pri_line[sx] & pmask) | priority;
                }
                x_index = x_index.wrapping_add(zoomx);
            }
            y_index = y_index.wrapping_add(zoomy);
        }
    }

    /// Draws all `TC0080VCO` sprites (`0x100` entries in `spriteram` at `0x20400..0x207FF`)
    /// matching `priority_mode`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_sprites(
        &self,
        dest: &mut [u16],
        width: usize,
        height: usize,
        vis_x: i32,
        vis_y: i32,
        zoomy_enable: bool,
        priority_mode: Tc0080SpritePriority,
    ) {
        let flip = self.flipscreen();
        let spriteram = &self.ram[0x10200..0x10400];
        let scroll_ram = &self.ram[0x10400..0x10408];
        let sizes = [1usize, 2, 4, 4];

        for i in (0..128).rev() {
            let offs = i * 4;
            match priority_mode {
                Tc0080SpritePriority::All => {}
                Tc0080SpritePriority::Recordbr(want) => {
                    if (offs < 0x01B0 && want == 0) || (offs >= 0x01B0 && want == 1) {
                        continue;
                    }
                }
                Tc0080SpritePriority::Dleague(_) => {}
            }
            let w3 = spriteram[offs + 3];
            let mut tile_offs = usize::from(w3 & 0x1FFF) << 2;
            if tile_offs == 0 {
                continue;
            }
            let zoomx = i32::from((spriteram[offs + 2] >> 8) & 0x7F);
            if let Tc0080SpritePriority::Dleague(want) = priority_mode {
                let mut pribit = ((spriteram[offs] >> 12) & 1) as u8;
                if zoomx < 63 {
                    pribit = 0;
                }
                if (scroll_ram[2] & 0x8000) != 0 {
                    pribit = 1;
                }
                if pribit != want {
                    continue;
                }
            }
            let mut x0 = i32::from(spriteram[offs + 1] & 0x03FF);
            let mut y0 = i32::from(spriteram[offs] & 0x03FF);
            if x0 >= 0x200 {
                x0 -= 0x400;
            }
            if y0 >= 0x200 {
                y0 -= 0x400;
            }
            let zoomy = if zoomy_enable {
                TC0080VCO_ZOOMY_TABLE[usize::from(spriteram[offs + 2] & 0x7F)]
            } else {
                zoomx
            };
            let ysize = sizes[usize::from((spriteram[offs] >> 10) & 3)];

            let (mut dx, zx) = if zoomx < 63 {
                let d = 8 + (zoomx + 2) / 8;
                let e = (zoomx + 2) % 8;
                (d, ((d << 1) + e) << 11)
            } else {
                let d = 16 + (zoomx - 63) / 4;
                let e = (zoomx - 63) % 4;
                (d, (d + e) << 12)
            };
            let (mut dy, zy) = if zoomy < 63 {
                let d = 8 + (zoomy + 2) / 8;
                let e = (zoomy + 2) % 8;
                (d, ((d << 1) + e) << 11)
            } else {
                let d = 16 + (zoomy - 63) / 4;
                let e = (zoomy - 63) % 4;
                (d, (d + e) << 12)
            };

            if flip {
                x0 = 497 - x0;
                y0 = 498 - y0;
                dx = -dx;
                dy = -dy;
            } else {
                x0 += 1;
                y0 += 2;
            }

            let sw = ((zx * 16 + 0x8000) >> 16).max(1);
            let sh = ((zy * 16 + 0x8000) >> 16).max(1);
            let step_x = (16 << 16) / sw;
            let step_y = (16 << 16) / sh;

            let mut cur_y = y0 - vis_y;
            for _ in 0..ysize {
                let mut cur_x = x0 - vis_x;
                for _ in 0..4 {
                    if tile_offs >= 0x1000 && (0x8000 + tile_offs) < self.ram.len() {
                        let code = usize::from(self.ram[tile_offs] & 0x7FFF) % self.tile_count;
                        let attr = self.ram[0x8000 + tile_offs];
                        let color = attr & 0x001F;
                        let fx = ((attr & 0x0040) != 0) ^ flip;
                        let fy = ((attr & 0x0080) != 0) ^ flip;
                        let mut sy_fp = if fy { (sh - 1) * step_y } else { 0 };
                        let dy_fp = if fy { -step_y } else { step_y };

                        for py in 0..sh {
                            let sy = cur_y + py;
                            if sy >= 0 && sy < height as i32 {
                                let src_y = ((sy_fp >> 16) & 15) as usize;
                                let dst_row = (sy as usize) * width;
                                let mut sx_fp = if fx { (sw - 1) * step_x } else { 0 };
                                let dx_fp = if fx { -step_x } else { step_x };
                                for px in 0..sw {
                                    let sx = cur_x + px;
                                    if sx >= 0 && sx < width as i32 {
                                        let src_x = ((sx_fp >> 16) & 15) as usize;
                                        let pen = self.gfx[code * 256 + src_y * 16 + src_x];
                                        if pen != 0 {
                                            dest[dst_row + (sx as usize)] =
                                                (self.colbase + (color << 4) + u16::from(pen))
                                                    & 0x0FFF;
                                        }
                                    }
                                    sx_fp += dx_fp;
                                }
                            }
                            sy_fp += dy_fp;
                        }
                    }
                    tile_offs += 1;
                    cur_x += dx;
                }
                cur_y += dy;
            }
        }
    }
}

impl Stateful for Tc0080Vco {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"T080", 1, |io, _| {
            state_u16_slice(io, &mut self.ram);
        });
    }
}

// ---------------------------------------------------------------------------
// TC0150ROD (Taito Z dual road generator)
// ---------------------------------------------------------------------------

/// Taito `TC0150ROD` dual-road scanline generator (`chasehq`, `sci`, `contcirc`, `dblaxle`, `nightstr`).
#[derive(Clone)]
pub struct Tc0150Rod {
    /// 8 KiB (`0x1000` words) road RAM.
    pub ram: Vec<u16>,
    /// Road graphics ROM as little-endian 16-bit words (2bpp line tiles, 0x100 words per
    /// tile), padded with zeros to a power of two.
    rom: Vec<u16>,
}

impl Tc0150Rod {
    /// Creates a new `TC0150ROD`.
    #[must_use]
    pub fn new(rom: Vec<u8>) -> Self {
        let mut words: Vec<u16> =
            rom.as_chunks::<2>().0.iter().map(|w| u16::from_le_bytes(*w)).collect();
        if !words.is_empty() {
            words.resize(words.len().next_power_of_two(), 0);
        }
        Self { ram: vec![0; 0x1000], rom: words }
    }

    /// Resets road RAM.
    pub fn reset(&mut self) {
        self.ram.fill(0);
    }

    /// Reads a road RAM word.
    #[inline]
    #[must_use]
    pub fn word_r(&self, offset: usize) -> u16 {
        self.ram.get(offset & 0x0FFF).copied().unwrap_or(0)
    }

    /// Writes a road RAM word with byte-enable `mask`.
    #[inline]
    pub fn word_w(&mut self, offset: usize, data: u16, mask: u16) {
        let idx = offset & 0x0FFF;
        self.ram[idx] = (self.ram[idx] & !mask) | (data & mask);
    }

    /// One 2bpp pixel of road line graphics: tile `tile`, pixel `x` of its 2048 (the edge line,
    /// then the body line), each 16-bit word 8 pixels, low byte bit 0 and high byte bit 1, the
    /// leftmost pixel in bit 7 (`tc0150rod.cpp`).
    #[inline]
    fn road_pixel(&self, tile: usize, x: i32) -> u16 {
        let w = self.rom[((tile << 8) + ((x as usize & 0x7FF) >> 3)) & (self.rom.len() - 1)];
        let bit = 7 - (x & 7) as u16;
        (((w >> (bit + 8)) & 1) << 1) | ((w >> bit) & 1)
    }

    /// Draws road A and road B into `dest` (palette indices) for its `height` lines, which are
    /// screen lines `first_y..`. Pixels carry the priority `low_pri` above the control word's
    /// switch line and `high_pri` below it, ORed into `pri_buf`. `kind` and `road_trans` are
    /// MAME's `type` and `road_trans` arguments of `tc0150rod_device::draw`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        dest: &mut [u16],
        pri_buf: &mut [u8],
        width: usize,
        height: usize,
        first_y: i32,
        y_offs: i32,
        palette_offs: i32,
        kind: u8,
        road_trans: bool,
        (low_pri, high_pri): (u8, u8),
    ) {
        const X_OFFS: i32 = 0xA7;
        const CLEAR: u16 = 0x8000;
        if self.rom.is_empty() {
            return;
        }
        let w = width.min(512) as i32;
        let ctrl = i32::from(self.ram[0x0FFF]);
        let road_a = y_offs * 4 + ((ctrl & 0x0300) << 2);
        let road_b = y_offs * 4 + (ctrl & 0x0C00);
        let switch_line = (ctrl & 0xFF) - y_offs;
        let pen_base = if kind != 0 { 1 } else { 4 };
        let mut line_a = [CLEAR; 512];
        let mut line_b = [CLEAR; 512];

        for row in 0..height {
            let y = first_y + row as i32;
            let ram = |base: i32, k: i32| self.ram[((base + y * 4 + k) & 0x0FFF) as usize];
            let (a_clipr, a_clipl, a_body, a_tile) =
                (ram(road_a, 0), ram(road_a, 1), ram(road_a, 2), ram(road_a, 3));
            let (b_clipr, b_clipl, b_body, b_tile) =
                (ram(road_b, 0), ram(road_b, 1), ram(road_b, 2), ram(road_b, 3));
            line_a[..w as usize].fill(CLEAR);
            line_b[..w as usize].fill(CLEAR);

            // Left edge A, right edge A, body A, left edge B, right edge B, body B.
            let mut pri = [1i32, 1, 2, 3, 3, 4];
            if a_body & 0x2000 != 0 {
                pri[2] += 2;
            }
            if b_body & 0x2000 != 0 {
                pri[2] += 1;
            }
            if a_clipl & 0x2000 != 0 {
                pri[3] -= 1;
            }
            if b_clipl & 0x2000 != 0 {
                pri[3] -= 2;
            }
            if a_clipr & 0x2000 != 0 {
                pri[4] -= 1;
            }
            if b_clipr & 0x2000 != 0 {
                pri[4] -= 2;
            }
            if pri[4] == 0 {
                pri[4] = 1;
            }

            let a_drawn = a_clipl != 0 || a_clipr != 0;
            let b_drawn = (b_clipl != 0 || b_clipr != 0) && ((ctrl & 0x0800) != 0 || kind == 2);
            let needs_drawing = a_drawn || b_drawn;
            for (is_b, line, clipr, clipl, body, tile_word, pri_edge_l, pri_edge_r, pri_body) in [
                (false, &mut line_a, a_clipr, a_clipl, a_body, a_tile, pri[0], pri[1], pri[2]),
                (true, &mut line_b, b_clipr, b_clipl, b_body, b_tile, pri[3], pri[4], pri[5]),
            ] {
                let drawn = if is_b { b_drawn } else { a_drawn };
                let pal_r = i32::from((clipr & 0x1000) >> 11);
                let pal_l = i32::from((clipl & 0x1000) >> 11);
                let xoffset = i32::from(body & 0x07FF);
                let pal_body = i32::from((body & 0x1800) >> 11);
                let colbank = i32::from((tile_word & 0xF000) >> 10);
                let tile = usize::from(tile_word & 0x03FF);
                let center = 0x5FF - ((-xoffset + X_OFFS) & 0x7FF);
                let mut left_edge = center - i32::from(clipl & 0x03FF);
                let mut right_edge = center + 1 + i32::from(clipr & 0x03FF);
                let begin = (left_edge + 1).max(0);
                let end = right_edge.min(w);
                let (mut right_over, mut left_over) = (0, 0);
                if right_edge < 0 {
                    right_over = -right_edge;
                    right_edge = 0;
                }
                if left_edge >= w {
                    left_over = left_edge - w + 1;
                    left_edge = w - 1;
                }
                let background_only = center > w - 2 + 512;
                let color = |pal: i32| ((palette_offs + colbank + pal) << 4) + pen_base;
                let shade = |p: u16| if kind != 0 { p.wrapping_sub(1) & 3 } else { p };
                let at = |i: i32| (w - 1 - i) as usize;

                // The body; road B's only from the second half of the line graphics.
                let mut x_index = (-xoffset + X_OFFS + begin) & 0x7FF;
                let body_drawn = if is_b { drawn && tile != 0 && x_index > 0x3FF } else { drawn };
                if body_drawn && begin < end {
                    let (c, p) = (color(pal_body) as u16, (pri_body as u16) << 12);
                    for i in begin..end {
                        if tile != 0 {
                            let px = self.road_pixel(tile, x_index);
                            line[at(i)] =
                                if px != 0 || !road_trans { (c + shade(px)) | p } else { 0xF000 };
                        }
                        x_index = (x_index + 1) & 0x7FF;
                    }
                }

                // The left edge, drawn outwards from the road, or only the background colour
                // when the edge line is off the screen.
                let c = color(pal_l) as u16;
                if background_only {
                    if clipl & 0x8000 != 0 && (drawn || !is_b) {
                        line[..w as usize].fill(c + if kind != 0 { 3 } else { 0 });
                    }
                } else if (0..w).contains(&left_edge) && drawn {
                    let p = (pri_edge_l as u16) << 12;
                    let mut x_index = (512 - 1 - left_over) & 0x7FF;
                    for i in (0..=left_edge).rev() {
                        let px = self.road_pixel(tile, x_index);
                        if px != 0 || clipl & 0x8000 != 0 {
                            line[at(i)] = (c + shade(px)) | if px == 0 { 0 } else { p };
                        }
                        x_index -= 1;
                        if is_b && x_index < 0 {
                            break;
                        }
                        x_index &= 0x7FF;
                    }
                }

                // The right edge.
                if (0..w).contains(&right_edge) && drawn {
                    let (c, p) = (color(pal_r) as u16, (pri_edge_r as u16) << 12);
                    let mut x_index = (512 + right_over) & 0x7FF;
                    for i in right_edge..w {
                        let px = self.road_pixel(tile, x_index);
                        if px != 0 || clipr & 0x8000 != 0 {
                            line[at(i)] = (c + shade(px)) | if px == 0 { 0 } else { p };
                        }
                        x_index += 1;
                        if is_b && x_index > 0x3FF {
                            break;
                        }
                        x_index &= 0x7FF;
                    }
                }
            }

            if !needs_drawing {
                continue;
            }
            let layer_pri = if y > switch_line { high_pri } else { low_pri };
            let dst_row = row * width;
            for i in 0..w as usize {
                let (a, b) = (line_a[i], line_b[i]);
                let px = if a == CLEAR || (b != CLEAR && (b & 0x7000) > (a & 0x7000)) {
                    b & 0x8FFF
                } else {
                    a & 0x8FFF
                };
                if px < 0x7FFF {
                    dest[dst_row + i] = px & 0x0FFF;
                    pri_buf[dst_row + i] |= layer_pri;
                }
            }
        }
    }
}

impl Stateful for Tc0150Rod {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TROD", 1, |io, _| {
            state_u16_slice(io, &mut self.ram);
        });
    }
}

// ---------------------------------------------------------------------------
// TC0180VCU (Taito B tilemap + double-buffered zooming sprite framebuffer)
// ---------------------------------------------------------------------------

/// Taito `TC0180VCU` video controller used by the Taito B-System (`pbobble`, `rambo3`, `nastar`, etc.).
#[derive(Clone)]
pub struct Tc0180Vcu {
    /// 64 KiB (`0x8000` words) VRAM (`0x00000..0x0FFFF`).
    pub vram: Vec<u16>,
    /// Sprite RAM (`0x10000..0x1197F`, `0xCC0` words).
    pub spriteram: Vec<u16>,
    /// Extra RAM (`0x11980..0x137FF`).
    pub extra_ram: Vec<u16>,
    /// Scroll RAM (`0x13800..0x13FFF`, `0x400` words).
    pub scrollram: Vec<u16>,
    /// 16 control words (`0x18000..0x1801F`).
    pub ctrl: [u16; 16],
    /// Two 512x256 sprite framebuffers (`0x40000..0x7FFFF`). Sprites write their colour (0-63)
    /// times 16 plus the pen, so a pixel holds more than 8 bits (`tc0180vcu.cpp`).
    pub fb: [Vec<u16>; 2],
    /// Active displayed framebuffer page (`0` or `1`).
    pub fb_page: u8,
    /// Video control byte (`ctrl[7] >> 8`).
    pub video_control: u8,
    /// BG RAM banks `[tile_bank, attr_bank]` (in words).
    pub bg_rambank: [usize; 2],
    /// FG RAM banks `[tile_bank, attr_bank]` (in words).
    pub fg_rambank: [usize; 2],
    /// TX RAM bank (in words).
    pub tx_rambank: usize,
    /// Decoded 8x8 4bpp text characters (64 bytes/char).
    pub gfx_char: Vec<u8>,
    /// Decoded 16x16 4bpp BG/FG/sprite tiles (256 bytes/tile).
    pub gfx_tile: Vec<u8>,
    /// Character count.
    pub char_count: usize,
    /// Tile count.
    pub tile_count: usize,
    /// Palette base offsets (in 16-color banks for BG/FG/TX, entries for FB).
    pub fb_color_base: u16,
    /// BG color bank base.
    pub bg_color_base: u16,
    /// FG color bank base.
    pub fg_color_base: u16,
    /// TX color bank base.
    pub tx_color_base: u16,
}

impl Tc0180Vcu {
    /// Creates a new `TC0180VCU` from raw split-half GFX ROM bytes.
    #[must_use]
    pub fn new(gfx_rom: &[u8]) -> Self {
        let gfx_char = decode_tc0180vcu_8x8(gfx_rom);
        let gfx_tile = decode_tc0180vcu_16x16(gfx_rom);
        let char_count = (gfx_char.len() / 64).max(1);
        let tile_count = (gfx_tile.len() / 256).max(1);
        Self {
            vram: vec![0; 0x8000],
            spriteram: vec![0; 0x0CC0],
            extra_ram: vec![0; 0x0F40],
            scrollram: vec![0; 0x0400],
            ctrl: [0; 16],
            fb: [vec![0; 512 * 256], vec![0; 512 * 256]],
            fb_page: 0,
            video_control: 0,
            bg_rambank: [0; 2],
            fg_rambank: [0; 2],
            tx_rambank: 0,
            gfx_char,
            gfx_tile,
            char_count,
            tile_count,
            fb_color_base: 0,
            bg_color_base: 0,
            fg_color_base: 0,
            tx_color_base: 0,
        }
    }

    /// Resets RAM, registers, and framebuffers.
    pub fn reset(&mut self) {
        self.vram.fill(0);
        self.spriteram.fill(0);
        self.extra_ram.fill(0);
        self.scrollram.fill(0);
        self.ctrl = [0; 16];
        self.fb[0].fill(0);
        self.fb[1].fill(0);
        self.fb_page = 0;
        self.video_control = 0;
        self.bg_rambank = [0; 2];
        self.fg_rambank = [0; 2];
        self.tx_rambank = 0;
    }

    /// Reads a 16-bit word from the `TC0180VCU` memory space (`byte_offset` `0x00000..0x7FFFF`).
    #[must_use]
    pub fn read_word(&self, byte_offset: u32) -> u16 {
        let a = (byte_offset & 0x7_FFFE) as usize;
        match a {
            0x00000..=0x0FFFF => self.vram[a >> 1],
            0x10000..=0x1197E => self.spriteram[(a - 0x10000) >> 1],
            0x11980..=0x137FE => self.extra_ram[(a - 0x11980) >> 1],
            0x13800..=0x13FFE => self.scrollram[(a - 0x13800) >> 1],
            0x18000..=0x1801E => self.ctrl[(a - 0x18000) >> 1],
            0x40000..=0x7FFFE => {
                let off = (a - 0x40000) >> 1;
                let sy = off >> 8;
                let sx = (off & 0xFF) * 2;
                let page = (sy >> 8) & 1;
                let idx = (sy & 0xFF) * 512 + sx;
                (self.fb[page][idx] << 8) | self.fb[page][idx + 1]
            }
            _ => 0,
        }
    }

    /// Writes a 16-bit word to the `TC0180VCU` memory space with byte-enable `mask`.
    pub fn write_word(&mut self, byte_offset: u32, data: u16, mask: u16) {
        let a = (byte_offset & 0x7_FFFE) as usize;
        match a {
            0x00000..=0x0FFFF => {
                let slot = &mut self.vram[a >> 1];
                *slot = (*slot & !mask) | (data & mask);
            }
            0x10000..=0x1197E => {
                let slot = &mut self.spriteram[(a - 0x10000) >> 1];
                *slot = (*slot & !mask) | (data & mask);
            }
            0x11980..=0x137FE => {
                let slot = &mut self.extra_ram[(a - 0x11980) >> 1];
                *slot = (*slot & !mask) | (data & mask);
            }
            0x13800..=0x13FFE => {
                let slot = &mut self.scrollram[(a - 0x13800) >> 1];
                *slot = (*slot & !mask) | (data & mask);
            }
            0x18000..=0x1801E => {
                let reg = (a - 0x18000) >> 1;
                self.ctrl[reg] = (self.ctrl[reg] & !mask) | (data & mask);
                if (mask & 0xFF00) != 0 {
                    let v = self.ctrl[reg];
                    match reg {
                        0 => {
                            self.fg_rambank[0] = usize::from((v >> 8) & 0x0F) << 12;
                            self.fg_rambank[1] = usize::from((v >> 12) & 0x0F) << 12;
                        }
                        1 => {
                            self.bg_rambank[0] = usize::from((v >> 8) & 0x0F) << 12;
                            self.bg_rambank[1] = usize::from((v >> 12) & 0x0F) << 12;
                        }
                        6 => {
                            self.tx_rambank = usize::from((v >> 8) & 0x0F) << 11;
                        }
                        7 => {
                            self.video_control = (v >> 8) as u8;
                            if (self.video_control & 0x80) != 0 {
                                self.fb_page = u8::from((self.video_control & 0x40) == 0);
                            }
                        }
                        _ => {}
                    }
                }
            }
            0x40000..=0x7FFFE => {
                let off = (a - 0x40000) >> 1;
                let sy = off >> 8;
                let sx = (off & 0xFF) * 2;
                let page = (sy >> 8) & 1;
                let idx = (sy & 0xFF) * 512 + sx;
                if (mask & 0xFF00) != 0 {
                    self.fb[page][idx] = data >> 8;
                }
                if (mask & 0x00FF) != 0 {
                    self.fb[page][idx + 1] = data & 0x00FF;
                }
            }
            _ => {}
        }
    }

    /// Performs VBlank sprite framebuffer swap and renders current `spriteram` into the draw buffer.
    pub fn vblank_update(&mut self, width: usize, height: usize) {
        let cur = usize::from(self.fb_page & 1);
        if (self.video_control & 0x01) == 0 {
            for y in 0..height.min(256) {
                let row = y * 512;
                self.fb[cur][row..row + width.min(512)].fill(0);
            }
        }
        if (self.video_control & 0x80) == 0 {
            self.fb_page ^= 1;
        }
        let draw_page = usize::from(self.fb_page & 1);
        self.render_sprites_to_fb(draw_page, width.min(512), height.min(256));
    }

    fn render_sprites_to_fb(&mut self, page: usize, width: usize, height: usize) {
        let mut xlatch = 0i32;
        let mut ylatch = 0i32;
        let mut x_no = 0i32;
        let mut y_no = 0i32;
        let mut x_num = 0i32;
        let mut y_num = 0i32;
        let mut zoomxlatch = 0i32;
        let mut zoomylatch = 0i32;
        let mut big_sprite = false;

        let mut offs: i32 = (0x1980 / 2) - 8;
        while offs >= 0 {
            let o = offs as usize;
            let code = usize::from(self.spriteram[o] & 0x7FFF) % self.tile_count;
            let col_w = self.spriteram[o + 1];
            let flipx = (col_w & 0x4000) != 0;
            let flipy = (col_w & 0x8000) != 0;
            let color = (col_w & 0x003F) << 4;

            let mut x = i32::from(self.spriteram[o + 2] & 0x03FF);
            let mut y = i32::from(self.spriteram[o + 3] & 0x03FF);
            if x >= 0x200 {
                x -= 0x400;
            }
            if y >= 0x200 {
                y -= 0x400;
            }

            let chain = self.spriteram[o + 5];
            if chain != 0 && !big_sprite {
                x_num = i32::from((chain >> 8) & 0xFF);
                y_num = i32::from(chain & 0xFF);
                x_no = 0;
                y_no = 0;
                xlatch = x;
                ylatch = y;
                let zw = self.spriteram[o + 4];
                zoomxlatch = i32::from((zw >> 8) & 0xFF);
                zoomylatch = i32::from(zw & 0xFF);
                big_sprite = true;
            }

            let zw = self.spriteram[o + 4];
            let mut zoomx = i32::from((zw >> 8) & 0xFF);
            let mut zoomy = i32::from(zw & 0xFF);
            let mut zx = (0x100 - zoomx) / 16;
            let mut zy = (0x100 - zoomy) / 16;

            if big_sprite {
                zoomx = zoomxlatch;
                zoomy = zoomylatch;
                x = xlatch + (x_no * (0xFF - zoomx) + 15) / 16;
                y = ylatch + (y_no * (0xFF - zoomy) + 15) / 16;
                zx = xlatch + ((x_no + 1) * (0xFF - zoomx) + 15) / 16 - x;
                zy = ylatch + ((y_no + 1) * (0xFF - zoomy) + 15) / 16 - y;
                y_no += 1;
                if y_no > y_num {
                    y_no = 0;
                    x_no += 1;
                    if x_no > x_num {
                        big_sprite = false;
                    }
                }
            }

            if zx > 0 && zy > 0 && code != 0 {
                let sw = zx;
                let sh = zy;
                let step_x = (16 << 16) / sw;
                let step_y = (16 << 16) / sh;
                let mut sy_fp = if flipy { (sh - 1) * step_y } else { 0 };
                let dy_fp = if flipy { -step_y } else { step_y };

                for py in 0..sh {
                    let sy = y + py;
                    if sy >= 0 && sy < height as i32 {
                        let src_y = ((sy_fp >> 16) & 15) as usize;
                        let dst_row = (sy as usize) * 512;
                        let mut sx_fp = if flipx { (sw - 1) * step_x } else { 0 };
                        let dx_fp = if flipx { -step_x } else { step_x };
                        for px in 0..sw {
                            let sx = x + px;
                            if sx >= 0 && sx < width as i32 {
                                let src_x = ((sx_fp >> 16) & 15) as usize;
                                let pen = self.gfx_tile[code * 256 + src_y * 16 + src_x];
                                if pen != 0 {
                                    self.fb[page][dst_row + (sx as usize)] = color | u16::from(pen);
                                }
                            }
                            sx_fp += dx_fp;
                        }
                    }
                    sy_fp += dy_fp;
                }
            }
            offs -= 8;
        }
    }

    /// Renders the complete `TC0180VCU` scene (BG, FG, sprite framebuffer, TX) into `dest`.
    pub fn render_screen(&self, dest: &mut [u16], width: usize, height: usize, vis_y: i32) {
        let flip = (self.video_control & 0x10) != 0;
        // 1. BG tilemap (opaque)
        self.draw_tilemap_layer(dest, width, height, vis_y, 0, 1, true, flip);
        // 2. Sprites priority 1 (behind FG when bit 3 == 0)
        if (self.video_control & 0x08) == 0 {
            self.draw_fb_layer(dest, width, height, vis_y, Some(1), flip);
        }
        // 3. FG tilemap (transparent)
        self.draw_tilemap_layer(dest, width, height, vis_y, 1, 0, false, flip);
        // 4. Sprites priority 0 (or all when bit 3 == 1)
        if (self.video_control & 0x08) != 0 {
            self.draw_fb_layer(dest, width, height, vis_y, None, flip);
        } else {
            self.draw_fb_layer(dest, width, height, vis_y, Some(0), flip);
        }
        // 5. TX 8x8 tilemap
        self.draw_tx_layer(dest, width, height, vis_y, flip);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tilemap_layer(
        &self,
        dest: &mut [u16],
        width: usize,
        height: usize,
        vis_y: i32,
        tmap_num: usize,
        plane: usize,
        opaque: bool,
        flip: bool,
    ) {
        let lines_per_block = (256 - i32::from((self.ctrl[2 + plane] >> 8) & 0xFF)).max(1);
        let (code_bank, attr_bank, color_base) = if tmap_num == 0 {
            (self.bg_rambank[0], self.bg_rambank[1], self.bg_color_base)
        } else {
            (self.fg_rambank[0], self.fg_rambank[1], self.fg_color_base)
        };

        let tile_count = self.tile_count;
        for sy in 0..height {
            let raw_y = vis_y + sy as i32;
            let block = (raw_y.clamp(0, 255)) / lines_per_block;
            let scroll_idx = plane * 0x200 + ((block * 2 * lines_per_block) as usize & 0x1FE);
            let scrollx = -(self.scrollram[scroll_idx] as i16 as i32);
            let scrolly = -(self.scrollram[scroll_idx + 1] as i16 as i32);
            let ty_px = ((if flip { 255 - raw_y } else { raw_y }) + scrolly) & 0x3FF;
            let tile_row = (ty_px as usize) >> 4;
            let fine_y = (ty_px as usize) & 15;
            let dst_row = sy * width;
            let dest_line = &mut dest[dst_row..dst_row + width];
            let x_const = if flip { width as i32 - 1 + scrollx } else { scrollx };
            let map_row = tile_row * 64;

            let mut sx = 0usize;
            while sx < width {
                let tx_px = if flip {
                    (x_const - sx as i32) & 0x3FF
                } else {
                    (x_const + sx as i32) & 0x3FF
                } as usize;
                let fine_x0 = tx_px & 15;
                let span = if flip {
                    (fine_x0 + 1).min(width - sx)
                } else {
                    (16 - fine_x0).min(width - sx)
                };
                let tidx = map_row + (tx_px >> 4);
                let code =
                    wrap_mod(usize::from(self.vram[(code_bank + tidx) & 0x7FFF]), tile_count);
                let attr = self.vram[(attr_bank + tidx) & 0x7FFF];
                let color_hi = ((color_base + (attr & 0x003F)) << 4) & 0x0FF0;
                let fx = (attr & 0x0040) != 0;
                let fy = (attr & 0x0080) != 0;
                let py = if fy { 15 - fine_y } else { fine_y };
                let tile_slice = &self.gfx_tile[code * 256 + py * 16..code * 256 + py * 16 + 16];
                let px0 = if fx { 15 - fine_x0 } else { fine_x0 };
                let step_rev = flip ^ fx;

                if opaque {
                    for k in 0..span {
                        let px = if step_rev { px0 - k } else { px0 + k };
                        dest_line[sx + k] = color_hi | u16::from(tile_slice[px]);
                    }
                } else {
                    for k in 0..span {
                        let px = if step_rev { px0 - k } else { px0 + k };
                        let pen = tile_slice[px];
                        if pen != 0 {
                            dest_line[sx + k] = color_hi | u16::from(pen);
                        }
                    }
                }
                sx += span;
            }
        }
    }

    fn draw_tx_layer(&self, dest: &mut [u16], width: usize, height: usize, vis_y: i32, flip: bool) {
        let bank0 = usize::from((self.ctrl[4] >> 8) & 0x3F) << 11;
        let bank1 = usize::from((self.ctrl[5] >> 8) & 0x3F) << 11;
        let char_count = self.char_count;
        for sy in 0..height {
            let raw_y = (if flip { 255 - (vis_y + sy as i32) } else { vis_y + sy as i32 }) & 0xFF;
            let tile_row = (raw_y as usize) >> 3;
            let fine_y = (raw_y as usize) & 7;
            let dst_row = sy * width;
            let dest_line = &mut dest[dst_row..dst_row + width];
            let map_row = tile_row * 64;

            let mut sx = 0usize;
            while sx < width {
                let raw_x =
                    if flip { (width as i32 - 1 - sx as i32) & 0x1FF } else { (sx as i32) & 0x1FF }
                        as usize;
                let fine_x0 = raw_x & 7;
                let span = if flip {
                    (fine_x0 + 1).min(width - sx)
                } else {
                    (8 - fine_x0).min(width - sx)
                };
                let tidx = map_row + (raw_x >> 3);
                let entry = self.vram[(self.tx_rambank + tidx) & 0x7FFF];
                let bank = if (entry & 0x0800) != 0 { bank1 } else { bank0 };
                let ch = wrap_mod((usize::from(entry & 0x07FF)) | bank, char_count);
                let color_hi = ((self.tx_color_base + ((entry >> 12) & 0x0F)) << 4) & 0x0FF0;
                let tile_slice = &self.gfx_char[ch * 64 + fine_y * 8..ch * 64 + fine_y * 8 + 8];
                for k in 0..span {
                    let px = if flip { fine_x0 - k } else { fine_x0 + k };
                    let pen = tile_slice[px];
                    if pen != 0 {
                        dest_line[sx + k] = color_hi | u16::from(pen);
                    }
                }
                sx += span;
            }
        }
    }

    fn draw_fb_layer(
        &self,
        dest: &mut [u16],
        width: usize,
        height: usize,
        vis_y: i32,
        priority: Option<u8>,
        flip: bool,
    ) {
        let fb = &self.fb[usize::from(self.fb_page & 1)];
        let pri_bit = priority.map(|p| p << 4);
        for sy in 0..height {
            let src_y = ((vis_y + sy as i32) & 0xFF) as usize;
            let dst_y = if flip { height - 1 - sy } else { sy };
            let dst_row = dst_y * width;
            let src_row = src_y * 512;
            for sx in 0..width {
                let c = fb[src_row + sx];
                if c != 0 && pri_bit.is_none_or(|want| (c & 0x10) == u16::from(want)) {
                    let dst_x = if flip { width - 1 - sx } else { sx };
                    dest[dst_row + dst_x] = (self.fb_color_base + c) & 0x0FFF;
                }
            }
        }
    }
}

impl Stateful for Tc0180Vcu {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"T180", 2, |io, v| {
            state_u16_slice(io, &mut self.vram);
            state_u16_slice(io, &mut self.spriteram);
            state_u16_slice(io, &mut self.extra_ram);
            state_u16_slice(io, &mut self.scrollram);
            state_u16_slice(io, &mut self.ctrl);
            for page in &mut self.fb {
                if v >= 2 {
                    state_u16_slice(io, page);
                } else {
                    let mut old = vec![0u8; page.len()];
                    io.bytes(&mut old);
                    for (p, b) in page.iter_mut().zip(old) {
                        *p = u16::from(b);
                    }
                }
            }
            self.fb_page.state(io);
            self.video_control.state(io);
            if io.loading() {
                let v0 = self.ctrl[0];
                let v1 = self.ctrl[1];
                let v6 = self.ctrl[6];
                self.fg_rambank[0] = usize::from((v0 >> 8) & 0x0F) << 12;
                self.fg_rambank[1] = usize::from((v0 >> 12) & 0x0F) << 12;
                self.bg_rambank[0] = usize::from((v1 >> 8) & 0x0F) << 12;
                self.bg_rambank[1] = usize::from((v1 >> 12) & 0x0F) << 12;
                self.tx_rambank = usize::from((v6 >> 8) & 0x0F) << 11;
            }
        });
    }
}

// ---------------------------------------------------------------------------
// Clean-room Taito C-Chip (TC0030CMD) HLE
// ---------------------------------------------------------------------------

/// Per-game C-Chip (`TC0030CMD`) HLE personality so zero external `cchip.zip` is needed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CChipGame {
    /// Generic C-Chip (8 KiB banked RAM + ASIC ready bit `0x01`).
    Generic,
    /// *Mega Blast* (`taito_f2`).
    Megablst,
    /// *Bonze Adventure* / *Jigoku Meguri* (`asuka`).
    Bonzeadv,
    /// *Superman* (`taito_x`).
    Superman,
    /// *Operation Wolf* (`opwolf`).
    Opwolf,
    /// *Rainbow Islands* (`rbisland`).
    Rbisland,
    /// *Volfied* (`volfied`).
    Volfied,
}

/// Clean-room HLE of the Taito `TC0030CMD` C-Chip (8 KiB banked SRAM + ASIC control + I/O bridge).
#[derive(Clone)]
pub struct CChipHle {
    /// Active game profile.
    pub game: CChipGame,
    /// 8 KiB (`8 x 1 KiB` banks) shared SRAM (`uPD4464`).
    pub sram: Vec<u8>,
    /// 4-byte ASIC control RAM (`0x400..0x403`).
    pub asic_ram: [u8; 4],
    /// Selected 1 KiB bank (`0..=7`) via offset `0x600`.
    pub bank: u8,
    /// Latched external input ports (Port A, Port B, Port C, AD/DIP inputs).
    pub port_a: u8,
    /// Port B inputs.
    pub port_b: u8,
    /// Port C inputs.
    pub port_c: u8,
    /// DIP/analog byte inputs (e.g. light-gun X/Y for `opwolf`).
    pub analog_x: u8,
    /// Analog Y input.
    pub analog_y: u8,
    /// DIP A/B bytes.
    pub dsw_a: u8,
    /// DIP B byte.
    pub dsw_b: u8,
    /// Frames since the chip's program started (0: not started; `start`), or VBlanks seen by
    /// `vblank_tick`.
    pub tick_count: u32,
}

impl CChipHle {
    /// Creates a new C-Chip HLE for `game`.
    #[must_use]
    pub fn new(game: CChipGame) -> Self {
        let mut s = Self {
            game,
            sram: vec![0; 0x2000],
            asic_ram: [0, 0x01, 0, 0],
            bank: 0,
            port_a: 0xFF,
            port_b: 0xFF,
            port_c: 0xFF,
            analog_x: 0x80,
            analog_y: 0x80,
            dsw_a: 0xFF,
            dsw_b: 0xFF,
            tick_count: 0,
        };
        s.init_ram();
        s
    }

    /// Resets the C-Chip state while initializing ready flags.
    pub fn reset(&mut self) {
        self.sram.fill(0);
        self.asic_ram = [0, 0x01, 0, 0];
        self.bank = 0;
        self.tick_count = 0;
        self.init_ram();
    }

    fn init_ram(&mut self) {
        // ASIC offset 1 bit 0 = ready / self-test OK.
        self.asic_ram[1] = 0x01;
        match self.game {
            CChipGame::Megablst => {
                // Mega Blast checks bank 0 handshake/status and coin/input bytes.
                self.sram[0x000] = 0x01;
            }
            CChipGame::Bonzeadv => {
                // Bonze Adventure reads coin/inputs from bank 0 offsets 0x00..0x0F.
                self.sram[0x000] = 0x01;
            }
            CChipGame::Opwolf => {
                // Operation Wolf reads coins, gun triggers, and gun X/Y via bank 0.
                self.sram[0x000] = 0x01;
            }
            CChipGame::Rbisland => {
                // Rainbow Islands checks ASIC status 0x01 and reads bank 0 inputs + level hooks.
                self.sram[0x000] = 0x01;
            }
            CChipGame::Volfied => {
                self.sram[0x000] = 0x01;
            }
            CChipGame::Superman => {
                self.sram[0x000] = 0x01;
            }
            CChipGame::Generic => {}
        }
    }

    /// Updates external I/O pin snapshot and ticks the HLE once per VBlank (`ext_interrupt`).
    #[allow(clippy::too_many_arguments)]
    pub fn vblank_tick(
        &mut self,
        port_a: u8,
        port_b: u8,
        port_c: u8,
        dsw_a: u8,
        dsw_b: u8,
        analog_x: u8,
        analog_y: u8,
    ) {
        self.port_a = port_a;
        self.port_b = port_b;
        self.port_c = port_c;
        self.dsw_a = dsw_a;
        self.dsw_b = dsw_b;
        self.analog_x = analog_x;
        self.analog_y = analog_y;
        self.tick_count = self.tick_count.wrapping_add(1);
        self.asic_ram[1] = 0x01;

        match self.game {
            CChipGame::Megablst => {
                // Bank 0 mirrors inputs/DIPs for 68000 polling.
                self.sram[0x000] = 0x01;
                self.sram[0x001] = self.port_a;
                self.sram[0x002] = self.port_b;
                self.sram[0x003] = self.port_c;
                self.sram[0x004] = self.dsw_a;
                self.sram[0x005] = self.dsw_b;
            }
            CChipGame::Bonzeadv => {
                self.sram[0x001] = self.port_a;
                self.sram[0x002] = self.port_b;
                self.sram[0x003] = self.port_c;
                self.sram[0x004] = self.dsw_a;
                self.sram[0x005] = self.dsw_b;
            }
            CChipGame::Opwolf => {
                self.sram[0x001] = self.port_a;
                self.sram[0x002] = self.port_b;
                self.sram[0x003] = self.port_c;
                self.sram[0x004] = self.analog_x;
                self.sram[0x005] = self.analog_y;
            }
            CChipGame::Rbisland => {
                // Bank 0 offsets used by Rainbow Islands for inputs/coins & command ack.
                self.sram[0x001] = self.port_a;
                self.sram[0x002] = self.port_b;
                self.sram[0x003] = self.port_c;
                self.sram[0x004] = self.dsw_a;
                self.sram[0x005] = self.dsw_b;
                // Clear pending command mailbox byte so 68000 never hangs waiting for C-Chip ack.
                if self.sram[0x008] != 0 {
                    self.sram[0x008] = 0;
                }
            }
            CChipGame::Volfied => {
                self.sram[0x001] = self.port_a;
                self.sram[0x002] = self.port_b;
                self.sram[0x003] = self.port_c;
            }
            CChipGame::Superman => {
                self.sram[0x001] = self.port_a;
                self.sram[0x002] = self.port_b;
                self.sram[0x003] = self.port_c;
            }
            CChipGame::Generic => {}
        }
    }

    /// Marks the chip's program as started (the 68000 set ASIC byte 1 bit 1).
    pub fn start(&mut self) {
        self.tick_count = 1;
    }

    /// Whether the chip's program has started since the last reset.
    #[must_use]
    pub fn started(&self) -> bool {
        self.tick_count != 0
    }

    /// Reads from the 68000-side 1 KiB shared RAM window (`offset` in `0..=0x3FF`).
    #[inline]
    #[must_use]
    pub fn mem68_r(&self, offset: usize) -> u8 {
        let bank_off = usize::from(self.bank & 7) * 0x400 + (offset & 0x3FF);
        self.sram[bank_off]
    }

    /// Writes to the 68000-side 1 KiB shared RAM window (`offset` in `0..=0x3FF`).
    #[inline]
    pub fn mem68_w(&mut self, offset: usize, data: u8) {
        let bank_off = usize::from(self.bank & 7) * 0x400 + (offset & 0x3FF);
        self.sram[bank_off] = data;
    }

    /// Reads from the 68000-side ASIC register space (`offset` in `0..=0x3FF`, where `0x000..0x1FF` is ASIC RAM).
    #[inline]
    #[must_use]
    pub fn asic_r(&self, offset: usize) -> u8 {
        if offset < 0x200 { self.asic_ram[offset & 3] } else { 0x00 }
    }

    /// Writes to the 68000-side ASIC register space (`offset == 0x200` selects bank `0..=7`).
    #[inline]
    pub fn asic68_w(&mut self, offset: usize, data: u8) {
        if offset == 0x200 {
            self.bank = data & 7;
        } else if offset < 0x200 {
            let idx = offset & 3;
            self.asic_ram[idx] = data;
            // Writing 0x02 to offset 1 triggers self-test -> immediately report OK (0x01).
            if idx == 1 && (data & 0x02) != 0 {
                self.asic_ram[1] = 0x01;
            }
        }
    }
}

impl Stateful for CChipHle {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TCHP", 1, |io, _| {
            io.bytes(&mut self.sram);
            io.bytes(&mut self.asic_ram);
            self.bank.state(io);
            self.tick_count.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// Shared Taito Z80 Sound Board (YM2610 / YM2151 / YM2203 + OKI / MSM5205 + TC0140SYT)
// ---------------------------------------------------------------------------

/// Sound synthesizer configuration on a Taito 68000 board's Z80 audio subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaitoSoundChip {
    /// Yamaha YM2610 (OPNB) at 8 MHz (Taito F2, B, Z, Ninja Warriors, Warrior Blade, OThunder).
    Ym2610,
    /// Yamaha YM2151 (OPM) at 4 MHz (Rastan, OpWolf, Rainbow Islands, Volfied, Asuka, Darius, Taito H).
    Ym2151,
    /// Yamaha YM2203 (OPN) at 3-4 MHz (selected Taito B / X / Z boards).
    Ym2203,
}

/// Reusable Taito Z80 audio subsystem with `TC0140SYT` comm, ROM banking, and FM/ADPCM synthesis.
pub struct TaitoZ80Sound {
    /// Audio Z80 CPU.
    pub z80: Z80Cpu,
    /// Sound CPU clock in Hz (typically `4_000_000` or `6_000_000`).
    pub z80_clock_hz: u64,
    /// Primary synth clock in Hz (`8_000_000` for YM2610, `4_000_000` for YM2151/YM2203).
    pub synth_clock_hz: u64,
    /// Active primary FM synth kind.
    pub chip: TaitoSoundChip,
    /// Whether an optional OKI MSM6295 is fitted (selected F2/X/Asuka boards).
    pub has_oki: bool,
    /// Whether an optional OKI MSM5205 is fitted (Rastan/Asuka/Darius boards).
    pub has_msm5205: bool,
    /// `TC0140SYT` / `PC060HA` 4-nibble sound comm controller.
    pub syt: Tc0140Syt,
    /// Audio program ROM (`0x0000..0x3FFF` fixed, `0x4000..0x7FFF` banked).
    pub rom: Vec<u8>,
    /// 8 KiB Z80 RAM (`0xC000..0xDFFF`, mirrored at `0x8000..0x9FFF` on YM2151/YM2203 boards).
    pub ram: Vec<u8>,
    /// Active 16 KiB ROM bank mapped at `0x4000..0x7FFF`.
    pub bank: u8,
    /// `YM2610` chip state.
    pub ym2610: Ym2610,
    /// `YM2151` chip state.
    pub ym2151: Ym2151,
    /// `YM2203` chip state.
    pub ym2203: Ym2203,
    /// Optional `OKI6295` state.
    pub oki: Oki6295,
    /// Optional `MSM5205` state.
    pub msm: Msm5205,
    /// `YM2610` ADPCM-A ROM.
    pub adpcm_a_rom: Vec<u8>,
    /// `YM2610` ADPCM-B ROM.
    pub adpcm_b_rom: Vec<u8>,
    /// `OKI6295` / `MSM5205` sample ROM.
    pub sample_rom: Vec<u8>,
    /// Optional `OKI6295` clock in Hz (e.g. `1_056_000` on `cameltrya`, `1_000_000` on `driveout`).
    pub oki_clock_hz: u64,
    /// Current synth sample accumulator (numerator in `z80_cycles * synth_clock`).
    synth_cycle_rem: u64,
    /// Current `OKI6295` sample accumulator (numerator in `z80_cycles * oki_clock`).
    oki_cycle_rem: u64,
    /// Last Z80 cycle at which synth was caught up.
    last_z80_cycle: u64,
    /// Board-time Z80 cycle until which the primary FM chip reports BUSY (bit 7) after a data write.
    ym_busy_until: u64,
    /// Board time on the Z80 clock less the Z80's own cycle count: time passes while the Z80 is
    /// held in reset ([`Self::run_until`]).
    z80_skew: u64,
    /// Whether the Z80 is currently generating audio samples.
    render_audio: bool,
    /// Per-frame stereo output scratch buffer (`L, R, L, R, ...`) at primary synth native rate.
    pub stereo_buf: Vec<i16>,
    /// Per-frame mono `OKI6295` output scratch buffer at `oki_clock_hz / oki.clocks_per_sample()`.
    pub oki_buf: Vec<i16>,
    /// Optional separate secondary Z80 memory map (`true` = F2/Z/B YM2610 map; `false` = Rastan/Asuka YM2151 map).
    pub f2_map: bool,
}

impl TaitoZ80Sound {
    /// Creates a new `TaitoZ80Sound` subsystem.
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        chip: TaitoSoundChip,
        z80_clock_hz: u64,
        synth_clock_hz: u64,
        rom: Vec<u8>,
        adpcm_a_rom: Vec<u8>,
        adpcm_b_rom: Vec<u8>,
        sample_rom: Vec<u8>,
        has_oki: bool,
        has_msm5205: bool,
        f2_map: bool,
    ) -> Self {
        let mut s = Self {
            z80: crate::z80::power_on(),
            z80_clock_hz: z80_clock_hz.max(1),
            synth_clock_hz: synth_clock_hz.max(1),
            chip,
            has_oki,
            has_msm5205,
            syt: Tc0140Syt::new(),
            rom,
            ram: vec![0; 0x2000],
            bank: 0,
            ym2610: opnb(0.75),
            ym2151: Ym2151::new(),
            ym2203: Ym2203::new(),
            oki: Oki6295::new(true),
            msm: Msm5205::new(),
            adpcm_a_rom,
            adpcm_b_rom,
            sample_rom,
            oki_clock_hz: 1_000_000,
            synth_cycle_rem: 0,
            oki_cycle_rem: 0,
            last_z80_cycle: 0,
            ym_busy_until: 0,
            z80_skew: 0,
            render_audio: false,
            stereo_buf: Vec::with_capacity(2048),
            oki_buf: Vec::with_capacity(256),
            f2_map,
        };
        s.msm.set_bit_width(BitWidth::Bit4);
        s.reset();
        s
    }

    /// Configures the optional `OKI6295` master clock in Hz and Pin 7 (`SS`) divider mode.
    pub fn configure_oki(&mut self, clock_hz: u64, pin7_high: bool) {
        self.oki_clock_hz = clock_hz.max(1);
        self.oki.set_pin7(pin7_high);
    }

    /// Resets the Z80, `TC0140SYT`, RAM, and sound chips.
    pub fn reset(&mut self) {
        self.z80.reset();
        self.syt.reset();
        self.ram.fill(0);
        // Non-F2 sound maps (such as Cameltry YM2203 + OKI6295) use flat 32 KiB ROM at 0x0000..=0x7FFF.
        self.bank = if self.f2_map { 0 } else { 1 };
        self.ym2610.reset();
        self.ym2151.reset();
        self.ym2203.reset();
        self.oki.reset();
        self.msm.reset();
        self.synth_cycle_rem = 0;
        self.oki_cycle_rem = 0;
        self.last_z80_cycle = self.z80_time();
        self.ym_busy_until = 0;
        self.stereo_buf.clear();
        self.oki_buf.clear();
    }

    /// Resets only the Z80 CPU (called on `TC0140SYT` mode 4 hi->lo transition).
    pub fn pulse_z80_reset(&mut self) {
        self.z80.reset();
        self.bank = if self.f2_map { 0 } else { 1 };
    }

    /// Board time on the Z80's clock: its cycles plus the time it was held in reset.
    #[must_use]
    pub fn z80_time(&self) -> u64 {
        self.z80.cycles() + self.z80_skew
    }

    /// Runs the Z80 to board time `target` on its clock (held in reset, time passes without it)
    /// and catches up the synth chips.
    pub fn run_until(&mut self, target: u64) {
        if self.rom.is_empty() || self.syt.sound_reset {
            let now = self.z80_time();
            if target > now {
                self.z80_skew += target - now;
            }
            self.catch_up_synth(self.z80_time());
            return;
        }
        let until = target.saturating_sub(self.z80_skew);
        let mut z80 = std::mem::replace(&mut self.z80, crate::z80::power_on());
        {
            let mut bus = TaitoSoundZ80Bus { snd: self };
            crate::trace::run_z80_as("audiocpu", &mut z80, &mut bus, until);
        }
        self.z80 = z80;
        self.catch_up_synth(self.z80_time());
    }

    /// Native stereo sample rate in Hz of the primary synth chip.
    #[must_use]
    pub fn native_sample_rate(&self) -> f64 {
        let div = match self.chip {
            TaitoSoundChip::Ym2610 => 144.0,
            TaitoSoundChip::Ym2151 => 64.0,
            TaitoSoundChip::Ym2203 => f64::from(self.ym2203.prescaler.clocks_per_sample()),
        };
        (self.synth_clock_hz as f64) / div
    }

    /// Clears the per-frame stereo and OKI6295 buffers before stepping a frame.
    pub fn begin_frame(&mut self, render_audio: bool) {
        self.render_audio = render_audio;
        self.stereo_buf.clear();
        self.oki_buf.clear();
    }

    /// Advances the Z80 sound CPU by `z80_cycles` T-states and catches up the synth chips.
    pub fn run_cycles(&mut self, z80_cycles: u64) {
        self.run_until(self.z80_time() + z80_cycles);
    }

    fn catch_up_synth(&mut self, z80_at: u64) {
        if z80_at <= self.last_z80_cycle {
            return;
        }
        let dz = z80_at - self.last_z80_cycle;
        self.last_z80_cycle = z80_at;

        let clocks_per_sample: u64 = match self.chip {
            TaitoSoundChip::Ym2610 => 144,
            TaitoSoundChip::Ym2151 => 64,
            TaitoSoundChip::Ym2203 => u64::from(self.ym2203.prescaler.clocks_per_sample()),
        };
        let denom = self.z80_clock_hz * clocks_per_sample;
        let total =
            u128::from(self.synth_cycle_rem) + u128::from(dz) * u128::from(self.synth_clock_hz);
        let samples = (total / u128::from(denom)) as u32;
        self.synth_cycle_rem = (total % u128::from(denom)) as u64;

        if samples > 0 {
            if !self.render_audio {
                match self.chip {
                    TaitoSoundChip::Ym2610 => self.ym2610.step_timers_only(samples),
                    TaitoSoundChip::Ym2151 => self.ym2151.step_timers_only(samples),
                    TaitoSoundChip::Ym2203 => self.ym2203.step_timers_only(samples),
                }
            } else {
                for _ in 0..samples {
                    let (l, r) = match self.chip {
                        TaitoSoundChip::Ym2610 => {
                            let b_rom = if self.adpcm_b_rom.is_empty() {
                                &self.adpcm_a_rom
                            } else {
                                &self.adpcm_b_rom
                            };
                            self.ym2610.step_sample(&self.adpcm_a_rom, b_rom)
                        }
                        TaitoSoundChip::Ym2151 => self.ym2151.step_sample(),
                        TaitoSoundChip::Ym2203 => {
                            let s = half(self.ym2203.step_sample_mixed(
                                route(0.60, YM2203_FM),
                                route(0.20, YM2203_SSG),
                            ));
                            (s, s)
                        }
                    };
                    self.stereo_buf.push(l);
                    self.stereo_buf.push(r);
                }
            }
        }

        // Advance OKIM6295 at its own hardware native sample rate (`oki_clock_hz / divider`).
        if self.has_oki && !self.sample_rom.is_empty() {
            let oki_cps = u64::from(self.oki.clocks_per_sample());
            let oki_denom = self.z80_clock_hz * oki_cps;
            let oki_total =
                u128::from(self.oki_cycle_rem) + u128::from(dz) * u128::from(self.oki_clock_hz);
            let oki_samples = (oki_total / u128::from(oki_denom)) as u32;
            self.oki_cycle_rem = (oki_total % u128::from(oki_denom)) as u64;
            for _ in 0..oki_samples {
                let s = self.oki.step_sample(&self.sample_rom);
                if self.render_audio {
                    self.oki_buf.push(s);
                }
            }
        }
    }

    fn read_rom(&self, addr: u16) -> u8 {
        if self.rom.is_empty() {
            return 0xFF;
        }
        let idx = if addr < 0x4000 {
            usize::from(addr)
        } else {
            let bank_count = (self.rom.len() / 0x4000).max(1);
            let b = usize::from(self.bank) % bank_count;
            b * 0x4000 + usize::from(addr & 0x3FFF)
        };
        self.rom.get(idx % self.rom.len()).copied().unwrap_or(0xFF)
    }

    fn synth_irq(&self) -> bool {
        match self.chip {
            TaitoSoundChip::Ym2610 => self.ym2610.irq(),
            TaitoSoundChip::Ym2151 => self.ym2151.irq(),
            TaitoSoundChip::Ym2203 => self.ym2203.irq(),
        }
    }

    fn read_synth_at(&mut self, port: u8, z80_at: u64) -> u8 {
        self.catch_up_synth(z80_at);
        let busy = if z80_at < self.ym_busy_until { 0x80 } else { 0 };
        match self.chip {
            TaitoSoundChip::Ym2610 => {
                let v = self.ym2610.read_port(port);
                if port == 0 { (v & 0x7F) | busy } else { v }
            }
            TaitoSoundChip::Ym2151 => {
                let p = port & 1;
                let v = self.ym2151.read_port(p);
                if p == 1 { (v & 0x7F) | busy } else { v }
            }
            TaitoSoundChip::Ym2203 => {
                let p = port & 1;
                let v = self.ym2203.read_port(p);
                if p == 0 { (v & 0x7F) | busy } else { v }
            }
        }
    }

    fn write_synth_at(&mut self, port: u8, value: u8, z80_at: u64) {
        self.catch_up_synth(z80_at);
        match self.chip {
            TaitoSoundChip::Ym2610 => self.ym2610.write_port(port, value),
            TaitoSoundChip::Ym2151 => self.ym2151.write_port(port & 1, value),
            TaitoSoundChip::Ym2203 => self.ym2203.write_port(port & 1, value),
        }
        // Data port writes hold BUSY for 32 prescaled FM clocks (MAME ymfm `ymfm_set_busy_end`).
        if (port & 1) == 1 {
            let busy_synth_clocks: u64 = match self.chip {
                TaitoSoundChip::Ym2610 => 32 * 6,
                TaitoSoundChip::Ym2151 => 32 * 2,
                TaitoSoundChip::Ym2203 => {
                    u64::from(self.ym2203.prescaler.clocks_per_sample()) * 32 / 12
                }
            };
            let busy_z80 = (busy_synth_clocks * self.z80_clock_hz + self.synth_clock_hz / 2)
                / self.synth_clock_hz;
            self.ym_busy_until = z80_at + busy_z80;
        }
    }
}

struct TaitoSoundZ80Bus<'a> {
    snd: &'a mut TaitoZ80Sound,
}

impl Z80Bus for TaitoSoundZ80Bus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        if address < 0x8000 {
            return self.snd.read_rom(address);
        }
        if self.snd.f2_map {
            // Standard F2 / B / Z / NinjaW / WarriorB / OThunder Z80 memory map:
            // 0x8000-0x9FFF & 0xC000-0xDFFF: 8 KiB RAM
            // 0xA000-0xA003 & 0xE000-0xE003: YM2610 / YM2151 / YM2203
            // 0xE200-0xE201: TC0140SYT slave
            // 0xE400 / 0xE600: OKI6295 (when fitted)
            match address {
                0x8000..=0x9FFF | 0xC000..=0xDFFF => self.snd.ram[usize::from(address & 0x1FFF)],
                0xA000..=0xA003 | 0xE000..=0xE003 => {
                    self.snd.read_synth_at((address & 3) as u8, at + self.snd.z80_skew)
                }
                0xE201 => self.snd.syt.slave_comm_r(),
                0xE600 if self.snd.has_oki => self.snd.oki.read_status(),
                0xEA00 => 0x00,
                _ => 0xFF,
            }
        } else {
            // Early Taito 68k Z80 map (Rastan, Asuka, OpWolf, Rainbow Islands, Volfied, Taito H, Darius):
            // 0x8000-0x8FFF / 0xC000-0xDFFF: RAM
            // 0x9000-0x9001: YM2151 / YM2203
            // 0xA000-0xA001: TC0140SYT / PC060HA slave
            // 0xB000: OKI6295 / MSM5205
            match address {
                0x8000..=0x8FFF | 0xC000..=0xDFFF => self.snd.ram[usize::from(address & 0x1FFF)],
                0x9000..=0x9003 => {
                    self.snd.read_synth_at((address & 3) as u8, at + self.snd.z80_skew)
                }
                0xA001 => self.snd.syt.slave_comm_r(),
                0xB000..=0xB001 if self.snd.has_oki => {
                    self.snd.catch_up_synth(at + self.snd.z80_skew);
                    self.snd.oki.read_status()
                }
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        if self.snd.f2_map {
            match address {
                0x8000..=0x9FFF | 0xC000..=0xDFFF => {
                    self.snd.ram[usize::from(address & 0x1FFF)] = value;
                }
                0xA000..=0xA003 | 0xE000..=0xE003 => {
                    self.snd.write_synth_at((address & 3) as u8, value, at + self.snd.z80_skew);
                }
                0xE200 => self.snd.syt.slave_port_w(value),
                0xE201 => self.snd.syt.slave_comm_w(value),
                0xE600 if self.snd.has_oki => {
                    self.snd.oki.write(value, &self.snd.sample_rom);
                }
                0xF000 | 0xF200 => {
                    self.snd.bank = value & 0x1F;
                }
                _ => {}
            }
        } else {
            match address {
                0x8000..=0x8FFF | 0xC000..=0xDFFF => {
                    self.snd.ram[usize::from(address & 0x1FFF)] = value;
                }
                0x9000..=0x9003 => {
                    self.snd.write_synth_at((address & 3) as u8, value, at + self.snd.z80_skew);
                }
                0xA000 => self.snd.syt.slave_port_w(value),
                0xA001 => self.snd.syt.slave_comm_w(value),
                0xB000..=0xB001 if self.snd.has_oki => {
                    self.snd.catch_up_synth(at + self.snd.z80_skew);
                    self.snd.oki.write(value, &self.snd.sample_rom);
                }
                0xE000 | 0xF000 => {
                    self.snd.bank = value & 0x1F;
                }
                _ => {}
            }
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match port & 0xFF {
            0x00..=0x03 => self.snd.read_synth_at((port & 3) as u8, at + self.snd.z80_skew),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        if (port & 0xFF) == 0x00 {
            self.snd.bank = value & 0x1F;
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.snd.catch_up_synth(at + self.snd.z80_skew);
        self.snd.synth_irq()
    }

    fn nmi(&mut self, _at: u64) -> bool {
        self.snd.syt.nmi_asserted()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.snd.syt.nmi_asserted() || self.snd.synth_irq() { at } else { (at / 64 + 1) * 64 }
    }
}

impl Stateful for TaitoZ80Sound {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TSND", 4, |io, v| {
            self.z80.state(io);
            self.syt.state(io);
            io.bytes(&mut self.ram);
            self.bank.state(io);
            self.ym2610.state(io);
            self.ym2151.state(io);
            self.ym2203.state(io);
            self.oki.state(io);
            self.msm.state(io);
            self.synth_cycle_rem.state(io);
            self.last_z80_cycle.state(io);
            if v >= 2 {
                self.oki_cycle_rem.state(io);
            } else {
                self.oki_cycle_rem = 0;
            }
            if v >= 3 {
                self.z80_skew.state(io);
            } else {
                self.z80_skew = self.last_z80_cycle.saturating_sub(self.z80.cycles());
            }
            if v >= 4 {
                self.ym_busy_until.state(io);
            } else {
                self.ym_busy_until = 0;
            }
        });
    }
}

// ---------------------------------------------------------------------------
// Palette-indexed -> RGBA8888 Blit Helper
// ---------------------------------------------------------------------------

/// Converts a 16-bit palette-indexed screen buffer into a `cab-sched` RGBA8888 [`Framebuffer`].
pub fn blit_indexed_to_fb(indexed: &[u16], palette: &Tc0110Pcr, fb: &mut Framebuffer) {
    let dst = fb.rgba_mut();
    for (i, &pen) in indexed.iter().enumerate() {
        let c = palette.color(usize::from(pen));
        let off = i * 4;
        if off + 4 <= dst.len() {
            dst[off] = c[0];
            dst[off + 1] = c[1];
            dst[off + 2] = c[2];
            dst[off + 3] = 0xFF;
        }
    }
}

/// Sign-extends an `N`-bit integer (e.g. `12` bits) to `i32`.
#[inline]
#[must_use]
pub const fn sext(val: u16, bits: u32) -> i32 {
    let shift = 32 - bits;
    ((val as u32 as i32) << shift) >> shift
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taito_z80_sound_clocks_oki6295_independently_at_hardware_native_rate() {
        // Build a valid OKI6295 ROM with phrase 1 covering bytes 0x0400..=0x07FF.
        let mut oki_rom = vec![0x77u8; 0x1000];
        oki_rom[8..14].copy_from_slice(&[0x00, 0x04, 0x00, 0x00, 0x07, 0xFF]);

        // Cameltry (YM2203 @ 3 MHz, Z80 @ 6 MHz, OKI6295 @ 1.056 MHz Pin 7 HIGH -> 8,000 Hz).
        let mut snd = TaitoZ80Sound::new(
            TaitoSoundChip::Ym2203,
            6_000_000,
            3_000_000,
            Vec::new(),
            Vec::new(),
            Vec::new(),
            oki_rom.clone(),
            true,
            false,
            false,
        );
        snd.configure_oki(1_056_000, true);
        snd.oki.write(0x81, &snd.sample_rom); // select phrase 1
        snd.oki.write(0x10, &snd.sample_rom); // start ch0 at 0 dB
        snd.begin_frame(true);
        // 1/60 s = 100,000 Z80 cycles @ 6 MHz -> 8,000 / 60 = 133 OKI samples, NOT 694 FM samples.
        snd.run_cycles(100_000);
        assert_eq!(snd.oki_buf.len(), 133);
        assert_eq!(snd.stereo_buf.len() / 2, 694);
        assert!(snd.oki_buf.iter().any(|&s| s != 0), "expected decoded OKI6295 ADPCM samples");

        // Drive Out (Z80 @ 4 MHz, YM2610 @ 8 MHz, OKI6295 @ 1 MHz Pin 7 LOW -> 6,060.6 Hz).
        let mut drv = TaitoZ80Sound::new(
            TaitoSoundChip::Ym2610,
            4_000_000,
            8_000_000,
            Vec::new(),
            Vec::new(),
            Vec::new(),
            oki_rom,
            true,
            false,
            true,
        );
        drv.configure_oki(1_000_000, false);
        drv.begin_frame(true);
        // 1/60 s = 66,667 Z80 cycles @ 4 MHz -> floor(66667 * 1e6 / (4e6 * 165)) = 101 OKI samples.
        drv.run_cycles(66_667);
        assert_eq!(drv.oki_buf.len(), 101);

        // Verify TSND v2 savestate preserves OKI fractional remainder deterministically.
        let mut save_io = StateIo::save();
        drv.state(&mut save_io);
        let blob = save_io.into_bytes();

        drv.begin_frame(true);
        drv.run_cycles(66_667);
        let expected_oki = drv.oki_buf.clone();

        let mut load_io = StateIo::load(blob);
        drv.state(&mut load_io);
        assert!(load_io.failed().is_none());
        drv.begin_frame(true);
        drv.run_cycles(66_667);
        assert_eq!(drv.oki_buf, expected_oki);
    }

    #[test]
    fn taito_z80_sound_holds_ym_busy_window_and_maps_ea00_zero() {
        let mut snd = TaitoZ80Sound::new(
            TaitoSoundChip::Ym2610,
            4_000_000,
            8_000_000,
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            false,
            false,
            true,
        );
        {
            let mut bus = TaitoSoundZ80Bus { snd: &mut snd };
            // 0xEA00 is an unmapped nopr slot that returns 0x00 on F2 boards.
            assert_eq!(bus.read(0xEA00, 10), 0x00);
            // Writing YM2610 data port holds status bit 7 busy for 32*6*4/8 = 96 Z80 cycles.
            bus.write(0xE000, 0x24, 100);
            assert_eq!(bus.read(0xE000, 105) & 0x80, 0x00);
            bus.write(0xE001, 0x70, 110);
            assert_eq!(bus.read(0xE000, 189) & 0x80, 0x80);
            assert_eq!(bus.read(0xE000, 206) & 0x80, 0x00);
        }
    }

    #[test]
    fn tc0480scp_bg2_applies_rowzoom_and_colscroll() {
        // Two 16x16 tiles: tile 0 = all 0, tile 1 = left half pen 1, right half pen 2.
        let mut gfx = vec![0u8; 2 * 256];
        for y in 0..16 {
            for x in 0..16 {
                gfx[256 + y * 16 + x] = if x < 8 { 1 } else { 2 };
            }
        }
        let mut scp = Tc0480Scp::new(gfx);
        scp.x_offset = 0x1F;
        scp.y_offset = 0x08;
        // Put tile 1 across row 1 of BG2 (map_base = 2 * 0x800 = 0x1000).
        for col in 0..32 {
            let idx = 0x1000 + (32 + col) * 2;
            scp.ram[idx] = 0;
            scp.ram[idx + 1] = 1;
        }
        // Enable BG2 rowzoom (pri_reg bit 0) and set zoomx/zoomy to neutral (0x007F).
        scp.ctrl_w(0x0A, 0x007F, 0xFFFF);
        scp.ctrl_w(0x0F, 0x0001, 0xFFFF);
        // Set colscroll for screen y=8 (col_idx = 0) to +16 so it samples tile row 1.
        scp.ram[0x3400] = 16;
        // Set rowzoom for src_y = 16 to 0x80 -> x_step = 0x8000 (2x horizontal zoom).
        scp.ram[0x3000 + 16] = 0x0080;

        let mut dest = vec![0u16; 64];
        let mut pri = vec![0u8; 64];
        scp.draw_layer(&mut dest, &mut pri, 64, 1, 0, 8, 2, true, 1, 0xFF);
        // With 2x zoom, each 8-pixel half of tile 1 stretches to 16 pixels.
        let pen1_count = dest.iter().filter(|&&p| (p & 0xF) == 1).count();
        let pen2_count = dest.iter().filter(|&&p| (p & 0xF) == 2).count();
        assert_eq!(pen1_count, 32);
        assert_eq!(pen2_count, 32);
    }
}
