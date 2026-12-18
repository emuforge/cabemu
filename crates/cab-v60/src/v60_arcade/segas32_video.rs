//! Sega System 32 / Multi 32 VDP renderer (315-5386A / 315-5387 / 315-5388 / 315-5242).
//!
//! Implements the full System 32 video pipeline audited from MAME `mame0289` `sega/segas32_v.cpp`:
//! - 4 NBG 16x16 4bpp tilemap layers (zooming NBG0/NBG1, rowscroll/rowselect NBG2/NBG3) with
//!   5-rectangle clipping extents, external/internal tile banking, and per-layer/global flip;
//! - 8x8 4bpp text layer backed directly by `videoram`;
//! - 4bpp and 8bpp scrollable bitmap layer with clipping;
//! - Screen/line backdrop color layer;
//! - Double-buffered System 32 sprite processor (4bpp/8bpp, ROM/RAM sources, zooming, alignment,
//!   inclusive/exclusive cliprects, direct/indirect/inline palettes, shadow sprites, Multi 32
//!   dual sprite banks);
//! - Priority mixer with 16 sprite priority groups, alpha blending, RGB color offsets, shadow
//!   halving, dual-format palette RAM (`xBBBBBGGGGGRRRRR` and `xBGRBBBBGGGGRRRR`), and dynamic
//!   `320x224` / `416x224` output into persistent zero-allocation buffers.
#![forbid(unsafe_code)]

use forge_state::{StateIo, Stateful};

/// Maximum active framebuffer width in pixels (`416` in wide mode, `320` in standard mode).
pub const MAX_WIDTH: usize = 416;
/// Active framebuffer height in pixels (`28 * 8 = 224`).
pub const SCREEN_HEIGHT: usize = 224;
/// Pixels per layer scanline buffer.
const LAYER_PIXELS: usize = MAX_WIDTH * SCREEN_HEIGHT;

const LAYER_TEXT: usize = 0;
const LAYER_NBG0: usize = 1;
const LAYER_NBG1: usize = 2;
const LAYER_NBG2: usize = 3;
const LAYER_NBG3: usize = 4;
const LAYER_BITMAP: usize = 5;
const LAYER_SPRITES: usize = 6;
const LAYER_BACKGROUND: usize = 7;

#[derive(Clone, Copy, Default)]
struct Rect {
    min_x: i32,
    max_x: i32,
    min_y: i32,
    max_y: i32,
}

impl Rect {
    #[inline]
    fn intersect(self, other: Self) -> Self {
        Self {
            min_x: self.min_x.max(other.min_x),
            max_x: self.max_x.min(other.max_x),
            min_y: self.min_y.max(other.min_y),
            max_y: self.max_y.min(other.max_y),
        }
    }
}

struct ExtentsList {
    scan_extent: [u8; SCREEN_HEIGHT],
    extent: [[u16; 16]; 32],
}

impl Default for ExtentsList {
    fn default() -> Self {
        Self { scan_extent: [0; SCREEN_HEIGHT], extent: [[0; 16]; 32] }
    }
}

#[derive(Clone, Copy, Default)]
struct MixerLayerInfo {
    palbase: u16,
    sprblendmask: u16,
    blendmask: u8,
    index: u8,
    effpri: u8,
    mixshift: u8,
    coloroffs: u8,
}

/// Sign-extends the lowest `bits` bits of `val` into an `i32`.
#[inline]
const fn sext(val: u16, bits: u32) -> i32 {
    let shift = 32 - bits;
    ((val as i32) << shift) >> shift
}

/// Converts `xBBBBBGGGGGRRRRR` to `xBGRBBBBGGGGRRRR`.
#[inline]
pub const fn rgb555_to_alt(value: u16) -> u16 {
    let r = value & 0x1F;
    let g = (value >> 5) & 0x1F;
    let b = (value >> 10) & 0x1F;
    (value & 0x8000)
        | ((b & 0x01) << 14)
        | ((g & 0x01) << 13)
        | ((r & 0x01) << 12)
        | ((b & 0x1E) << 7)
        | ((g & 0x1E) << 3)
        | ((r & 0x1E) >> 1)
}

/// Converts `xBGRBBBBGGGGRRRR` to `xBBBBBGGGGGRRRRR`.
#[inline]
pub const fn alt_to_rgb555(value: u16) -> u16 {
    let r = ((value >> 12) & 0x01) | ((value << 1) & 0x1E);
    let g = ((value >> 13) & 0x01) | ((value >> 3) & 0x1E);
    let b = ((value >> 14) & 0x01) | ((value >> 7) & 0x1E);
    (value & 0x8000) | (b << 10) | (g << 5) | r
}

/// Pre-decodes System 32 16x16 4bpp background tiles (`bgcharlayout`) into a flat
/// `num_tiles * 256` byte array (one palette index `0..=15` per byte).
#[must_use]
pub fn decode_s32_tiles(tile_rom: &[u8]) -> Vec<u8> {
    let num_tiles = tile_rom.len() / 128;
    let mut out = vec![0u8; num_tiles.max(1) * 256];
    for tile in 0..num_tiles {
        let src_base = tile * 128;
        let dst_base = tile * 256;
        for row in 0..16 {
            let s = &tile_rom[src_base + row * 8..src_base + row * 8 + 8];
            let d = &mut out[dst_base + row * 16..dst_base + row * 16 + 16];
            // xoffset = { 0, 4, 16, 20, 8, 12, 24, 28, 32, 36, 48, 52, 40, 44, 56, 60 }
            d[0] = s[0] >> 4;
            d[1] = s[0] & 0x0F;
            d[2] = s[2] >> 4;
            d[3] = s[2] & 0x0F;
            d[4] = s[1] >> 4;
            d[5] = s[1] & 0x0F;
            d[6] = s[3] >> 4;
            d[7] = s[3] & 0x0F;
            d[8] = s[4] >> 4;
            d[9] = s[4] & 0x0F;
            d[10] = s[6] >> 4;
            d[11] = s[6] & 0x0F;
            d[12] = s[5] >> 4;
            d[13] = s[5] & 0x0F;
            d[14] = s[7] >> 4;
            d[15] = s[7] & 0x0F;
        }
    }
    out
}

/// Complete Sega System 32 / Multi 32 video subsystem state and persistent render buffers.
pub struct S32Video {
    /// True for System Multi 32 (dual palette/mixer/sprite buffers).
    pub is_multi32: bool,
    /// True for Holosseum (`ORIENTATION_FLIP_Y`).
    pub flip_y: bool,
    /// 128 KiB video RAM (`0x300000..=0x31FFFF`), stored as 65,536 `u16` words.
    pub videoram: Vec<u16>,
    /// 128 KiB sprite RAM (`0x400000..=0x41FFFF`), stored as 65,536 `u16` words.
    pub spriteram: Vec<u16>,
    /// Big-endian 32-bit view of `spriteram` for `fromram` sprites.
    pub spriteram_32: Vec<u32>,
    /// Palette RAM for screen 0 (and screen 1 on Multi 32), `0x4000` `u16` entries each,
    /// stored canonically in `xBBBBBGGGGGRRRRR` format.
    pub paletteram: [Vec<u16>; 2],
    /// Mixer control registers (`0x610000..=0x61007F` and `0x690000..=0x69007F`), 64 `u16`s each.
    pub mixer_control: [[u16; 64]; 2],
    /// Live sprite control registers (`0x500000..=0x50000F`, 8 bytes).
    pub sprite_control: [u8; 8],
    /// Latched sprite control registers captured on buffer swap.
    pub sprite_control_latched: [u8; 8],
    /// Frame countdown for automatic 30 Hz / 60 Hz sprite buffer swapping.
    pub sprite_render_count: i32,
    /// Display enable bits from 315-5296 CNT1 (screen 0 and screen 1).
    pub display_enable: [bool; 2],
    /// External tile bank bits from 315-5296 Port H.
    pub tilebank_external: u8,
    /// Active sprite front/back buffer index (`0` or `1`) so `sprite_control_r(0)` reports D0.
    pub sprite_front: u8,
    /// Current rendered width (`320` or `416`).
    pub cur_width: u32,
    /// Pre-decoded 16x16 tile pixel data (`num_tiles * 256` bytes).
    tiles: Vec<u8>,
    /// Mask / count of decoded 16x16 tiles.
    tile_count: usize,
    /// Power-of-two mask when `tile_count.is_power_of_two()`.
    tile_count_mask: Option<usize>,
    /// Interleaved big-endian 32-bit sprite ROM words.
    sprite_rom: Vec<u32>,
    /// Number of 4 MiB (`0x10_0000` `u32` words) sprite banks.
    sprite_num_banks: usize,
    /// Persistent scratch buffers for TEXT, NBG0..3, BITMAP, BACKGROUND (7 layers).
    layers: [Vec<u16>; 8],
    /// Per-scanline full-transparency flags for the 8 mixer layers.
    layer_trans: [[bool; SCREEN_HEIGHT]; 8],
    /// Double-buffered sprite planes for monitor 0 (`[0]` and `[1]`).
    spr_buf: [Vec<u16>; 2],
    /// Double-buffered sprite planes for monitor 1 on Multi 32 (`[0]` and `[1]`).
    multispr_buf: [Vec<u16>; 2],
    /// Solid `0x0000` scanline fast path.
    solid_0000: [u16; MAX_WIDTH],
    /// Solid `0xFFFF` scanline fast path.
    solid_ffff: [u16; MAX_WIDTH],
    /// Reusable RGBA8888 output framebuffer (`416 * 224 * 4` bytes max).
    pub fb: Vec<u8>,
}

impl S32Video {
    /// Creates a new System 32 / Multi 32 video subsystem from pre-decoded tiles and sprite ROM.
    #[must_use]
    pub fn new(is_multi32: bool, flip_y: bool, tile_rom: &[u8], sprite_rom: Vec<u32>) -> Self {
        let tiles = decode_s32_tiles(tile_rom);
        let tile_count = (tiles.len() / 256).max(1);
        let tile_count_mask = tile_count.is_power_of_two().then_some(tile_count - 1);
        let sprite_num_banks = sprite_rom.len() >> 20;

        let mut v = Self {
            is_multi32,
            flip_y,
            videoram: vec![0u16; 0x1_0000],
            spriteram: vec![0u16; 0x1_0000],
            spriteram_32: vec![0u32; 0x8000],
            paletteram: [vec![0u16; 0x4000], vec![0u16; 0x4000]],
            mixer_control: [[0xFFFF; 64]; 2],
            sprite_control: [0; 8],
            sprite_control_latched: [0; 8],
            sprite_render_count: 0,
            display_enable: [false; 2],
            tilebank_external: 0,
            sprite_front: 0,
            cur_width: 320,
            tiles,
            tile_count,
            tile_count_mask,
            sprite_rom,
            sprite_num_banks,
            layers: core::array::from_fn(|_| vec![0u16; LAYER_PIXELS]),
            layer_trans: [[false; SCREEN_HEIGHT]; 8],
            spr_buf: [vec![0xFFFFu16; LAYER_PIXELS], vec![0xFFFFu16; LAYER_PIXELS]],
            multispr_buf: [
                vec![0xFFFFu16; if is_multi32 { LAYER_PIXELS } else { 0 }],
                vec![0xFFFFu16; if is_multi32 { LAYER_PIXELS } else { 0 }],
            ],
            solid_0000: [0u16; MAX_WIDTH],
            solid_ffff: [0xFFFFu16; MAX_WIDTH],
            fb: vec![0u8; LAYER_PIXELS * 4],
        };
        v.reset();
        v
    }

    /// Resets volatile video registers and clears VRAM/SPRAM/framebuffers.
    pub fn reset(&mut self) {
        self.videoram.fill(0);
        self.videoram[0x1FF00 / 2] = 0x8000;
        self.spriteram.fill(0);
        self.spriteram_32.fill(0);
        self.paletteram[0].fill(0);
        self.paletteram[1].fill(0);
        self.mixer_control = [[0xFFFF; 64]; 2];
        self.sprite_control = [0; 8];
        self.sprite_control_latched = [0; 8];
        self.sprite_render_count = 0;
        self.display_enable = [false; 2];
        self.tilebank_external = 0;
        self.sprite_front = 0;
        self.cur_width = 416;
        for buf in &mut self.spr_buf {
            buf.fill(0xFFFF);
        }
        for buf in &mut self.multispr_buf {
            buf.fill(0xFFFF);
        }
        self.fb.fill(0);
    }

    /// Writes a 16-bit word to `spriteram` and updates the 32-bit big-endian cache.
    #[inline]
    pub fn write_spriteram_word(&mut self, word_idx: usize, val: u16, mask: u16) {
        let idx = word_idx & 0xFFFF;
        self.spriteram[idx] = (self.spriteram[idx] & !mask) | (val & mask);
        let even = self.spriteram[idx & !1];
        let odd = self.spriteram[idx | 1];
        self.spriteram_32[idx >> 1] = ((u32::from(odd) >> 8) & 0x0000_00FF)
            | ((u32::from(odd) << 8) & 0x0000_FF00)
            | ((u32::from(even) << 8) & 0x00FF_0000)
            | ((u32::from(even) << 24) & 0xFF00_0000);
    }

    /// Rebuilds `spriteram_32` from `spriteram` (after state load).
    pub fn rebuild_spriteram_32(&mut self) {
        for i in 0..0x8000 {
            let even = self.spriteram[i * 2];
            let odd = self.spriteram[i * 2 + 1];
            self.spriteram_32[i] = ((u32::from(odd) >> 8) & 0x0000_00FF)
                | ((u32::from(odd) << 8) & 0x0000_FF00)
                | ((u32::from(even) << 8) & 0x00FF_0000)
                | ((u32::from(even) << 24) & 0xFF00_0000);
        }
    }

    /// Reads palette RAM (`which` = 0 or 1, `word_idx` in `0..0x8000`).
    #[inline]
    #[must_use]
    pub fn read_palette_word(&self, which: usize, word_idx: usize) -> u16 {
        let convert = (word_idx & 0x4000) != 0;
        let off = word_idx & 0x3FFF;
        let raw = self.paletteram[which][off];
        if convert { rgb555_to_alt(raw) } else { raw }
    }

    /// Writes palette RAM (`which` = 0 or 1, `word_idx` in `0..0x8000`) with byte mask.
    #[inline]
    pub fn write_palette_word(&mut self, which: usize, word_idx: usize, data: u16, mask: u16) {
        let convert = (word_idx & 0x4000) != 0;
        let mut off = word_idx & 0x3FFF;
        let update_one = |pal: &mut [u16], o: usize| {
            let mut value = pal[o];
            if convert {
                value = rgb555_to_alt(value);
            }
            value = (value & !mask) | (data & mask);
            if convert {
                value = alt_to_rgb555(value);
            }
            pal[o] = value;
        };
        update_one(&mut self.paletteram[which], off);
        if (self.mixer_control[which][0x4E / 2] & 0x0880) != 0 {
            off ^= 0x2000;
            update_one(&mut self.paletteram[which], off);
        }
    }

    /// Reads a sprite control register (`offset` in `0..8`).
    #[inline]
    #[must_use]
    pub fn read_sprite_control(&self, offset: usize) -> u8 {
        match offset & 7 {
            0 => 0xFC | (self.sprite_front & 1),
            1 => 0xFD,
            2 => 0xFC | (self.sprite_control_latched[2] & 3),
            3 => 0xFC | (self.sprite_control_latched[3] & 3),
            4 => 0xFC | (self.sprite_control_latched[4] & 3),
            5 => 0xFC | (self.sprite_control_latched[5] & 3),
            6 => 0xFC | (self.sprite_control_latched[6] & 1),
            _ => 0xFC,
        }
    }

    /// Writes a sprite control register (`offset` in `0..8`).
    #[inline]
    pub fn write_sprite_control(&mut self, offset: usize, data: u8) {
        self.sprite_control[offset & 7] = data;
    }

    /// Processes automatic/manual sprite buffer erase, swap, and list rendering at VBLANK end.
    pub fn update_sprites(&mut self) {
        if (self.sprite_control[3] & 2) == 0 {
            let cur = self.sprite_render_count;
            self.sprite_render_count -= 1;
            if cur == 0 {
                self.sprite_control[0] = 3;
                self.sprite_render_count = i32::from(self.sprite_control[3] & 1);
            }
        }
        if (self.sprite_control[0] & 2) != 0 {
            self.sprite_erase_buffer();
        }
        if (self.sprite_control[0] & 1) != 0 {
            self.sprite_swap_buffers();
            self.sprite_render_list();
        }
        self.sprite_control[0] = 0;
    }

    fn sprite_erase_buffer(&mut self) {
        let front = usize::from(self.sprite_front & 1);
        self.spr_buf[front].fill(0xFFFF);
        if self.is_multi32 {
            self.multispr_buf[front].fill(0xFFFF);
        }
    }

    fn sprite_swap_buffers(&mut self) {
        self.sprite_front ^= 1;
        self.sprite_control_latched = self.sprite_control;
    }

    fn sprite_render_list(&mut self) {
        let outerclip = Rect {
            min_x: 0,
            min_y: 0,
            max_x: if (self.sprite_control_latched[6] & 1) != 0 { 415 } else { 319 },
            max_y: (SCREEN_HEIGHT - 1) as i32,
        };
        let mut clipin = outerclip;
        let mut clipout = Rect { min_x: 0, max_x: -1, min_y: 0, max_y: -1 };
        let mut xoffs: i32 = 0;
        let mut yoffs: i32 = 0;
        let mut numentries: usize = 0;
        let mut spritenum: usize = 0;

        while numentries < 0x2000 {
            numentries += 1;
            let base = (spritenum & 0x1FFF) * 8;
            let w0 = self.spriteram[base];
            match w0 >> 14 {
                0 => {
                    let skip = self.draw_one_sprite(base, xoffs, yoffs, clipin, clipout);
                    spritenum = spritenum.wrapping_add(1 + skip);
                }
                1 => {
                    if (w0 & 0x1000) != 0 {
                        clipin = Rect {
                            min_y: sext(self.spriteram[base], 12),
                            max_y: sext(self.spriteram[base + 1], 12),
                            min_x: sext(self.spriteram[base + 2], 12),
                            max_x: sext(self.spriteram[base + 3], 12),
                        }
                        .intersect(outerclip);
                    }
                    if (w0 & 0x2000) != 0 {
                        clipout = Rect {
                            min_y: sext(self.spriteram[base + 4], 12),
                            max_y: sext(self.spriteram[base + 5], 12),
                            min_x: sext(self.spriteram[base + 6], 12),
                            max_x: sext(self.spriteram[base + 7], 12),
                        };
                    }
                    spritenum = spritenum.wrapping_add(1);
                }
                2 => {
                    if (w0 & 0x2000) != 0 {
                        yoffs = sext(self.spriteram[base + 1], 12);
                        xoffs = sext(self.spriteram[base + 2], 12);
                    }
                    spritenum = usize::from(w0 & 0x1FFF);
                }
                _ => break,
            }
        }
    }

    fn draw_one_sprite(
        &mut self,
        base: usize,
        xoffs: i32,
        yoffs: i32,
        clipin: Rect,
        clipout: Rect,
    ) -> usize {
        const TRANS_MASKS: [[u16; 4]; 4] = [
            [0x7FFF, 0x3FFF, 0x1FFF, 0x0FFF],
            [0x3FFF, 0x1FFF, 0x0FFF, 0x07FF],
            [0x3FFF, 0x1FFF, 0x0FFF, 0x07FF],
            [0x1FFF, 0x0FFF, 0x07FF, 0x03FF],
        ];

        let d0 = self.spriteram[base];
        let d1 = self.spriteram[base + 1];
        let d2 = self.spriteram[base + 2];
        let d3 = self.spriteram[base + 3];
        let d4 = self.spriteram[base + 4];
        let d5 = self.spriteram[base + 5];
        let d6 = self.spriteram[base + 6];
        let d7 = self.spriteram[base + 7];

        let indirect = (d0 & 0x2000) != 0;
        let indlocal = (d0 & 0x1000) != 0;
        let skip_ret = if indirect && indlocal { 2 } else { 0 };

        let bpp8 = (d0 & 0x0200) != 0;
        let srch = i32::from(d1 >> 8);
        let srcw = i32::from(if bpp8 { d1 & 0x3F } else { (d1 >> 1) & 0x3F });
        let dsth = i32::from(d2 & 0x3FF);
        let dstw = i32::from(d3 & 0x3FF);
        if srcw == 0 || srch == 0 || dstw == 0 || dsth == 0 {
            return skip_ret;
        }
        if clipin.min_x > clipin.max_x || clipin.min_y > clipin.max_y {
            return skip_ret;
        }

        let shadow = (d0 & 0x0800) != 0 && (self.sprite_control_latched[5] & 1) != 0;
        let fromram = (d0 & 0x0400) != 0;
        let transp: u32 = if (d0 & 0x0100) != 0 {
            0
        } else if bpp8 {
            0xFF
        } else {
            0x0F
        };
        let flipy = (d0 & 0x0080) != 0;
        let flipx = (d0 & 0x0040) != 0;
        let offsety = (d0 & 0x0020) != 0;
        let offsetx = (d0 & 0x0010) != 0;
        let adjusty = (d0 >> 2) & 3;
        let adjustx = d0 & 3;

        let mut xpos = sext(d5, 12);
        let mut ypos = sext(d4, 12);
        if offsetx {
            xpos += xoffs;
        }
        match adjustx {
            0 | 3 => xpos -= (dstw - 1) / 2,
            1 => xpos -= dstw - 1,
            _ => {}
        }
        if offsety {
            ypos += yoffs;
        }
        match adjusty {
            0 | 3 => ypos -= (dsth - 1) / 2,
            1 => ypos -= dsth - 1,
            _ => {}
        }

        let mut xdelta = 1i32;
        let mut ydelta = 1i32;
        if flipx {
            xpos += dstw - 1;
            xdelta = -1;
        }
        if flipy {
            ypos += dsth - 1;
            ydelta = -1;
        }

        let mut xtarget = xpos + xdelta * dstw;
        let ytarget = ypos + ydelta * dsth;

        if xdelta > 0 && xtarget > clipin.max_x {
            xtarget = clipin.max_x + 1;
            if xpos >= xtarget {
                return skip_ret;
            }
        }
        if xdelta < 0 && xtarget < clipin.min_x {
            xtarget = clipin.min_x - 1;
            if xpos <= xtarget {
                return skip_ret;
            }
        }
        // Quick vertical offscreen rejection.
        let (y_lo, y_hi) = if ydelta > 0 { (ypos, ytarget - 1) } else { (ytarget + 1, ypos) };
        if y_hi < clipin.min_y || y_lo > clipin.max_y {
            return skip_ret;
        }

        let mut transmask = TRANS_MASKS[usize::from(self.sprite_control_latched[4] & 3)]
            [usize::from(self.sprite_control_latched[5] & 3)];
        if bpp8 {
            transmask &= 0xFFF0;
        }

        let mut indtable = [0u16; 16];
        if indirect {
            let ind_base = if indlocal { base + 8 } else { usize::from(d7 & 0x1FFF) * 8 };
            let shadow_bit = if (self.sprite_control_latched[5] & 1) != 0 { 0x8000 } else { 0 };
            let ind_mask = if bpp8 { 0xFFF0 } else { 0xFFFF };
            for (i, slot) in indtable.iter_mut().enumerate() {
                *slot = (self.spriteram[(ind_base + i) & 0xFFFF] & ind_mask) | shadow_bit;
            }
        }

        let color: u16 = 0x8000 | (d7 & if bpp8 { 0x7F00 } else { 0x7FF0 });
        let mut addr: u32 = u32::from(d6) | (u32::from(d2 & 0xF000) << 4);

        let (spr_base, addrmask, use_rom) = if fromram {
            (0usize, 0x7FFFusize, false)
        } else {
            if self.sprite_rom.is_empty() {
                return skip_ret;
            }
            let mut bank = if self.is_multi32 {
                usize::from(((d3 & 0x2000) >> 13) | ((d3 & 0x8000) >> 14))
            } else {
                usize::from(((d3 & 0x0800) >> 11) | ((d3 & 0x4000) >> 13))
            };
            if self.sprite_num_banks > 0 {
                bank %= self.sprite_num_banks;
            }
            let bank_base = bank << 20;
            let mask =
                (self.sprite_rom.len().saturating_sub(bank_base).min(0x10_0000)).saturating_sub(1);
            (bank_base, mask, true)
        };

        let hzoom = (((if bpp8 { 4 } else { 8 }) * srcw) << 16) / dstw;
        let vzoom = (srch << 16) / dsth;

        let back = usize::from((self.sprite_front ^ 1) & 1);
        let use_multi = self.is_multi32 && (d3 & 0x0800) != 0;
        let dst_buf: &mut [u16] =
            if use_multi { &mut self.multispr_buf[back] } else { &mut self.spr_buf[back] };
        let src_words: &[u32] = if use_rom { &self.sprite_rom } else { &self.spriteram_32 };
        let src_len = src_words.len();
        if src_len == 0 {
            return skip_ret;
        }

        let mut yacc = 0i32;
        let mut y = ypos;
        while y != ytarget {
            if y >= clipin.min_y && y <= clipin.max_y {
                let do_clipout = y >= clipout.min_y && y <= clipout.max_y;
                let row = &mut dst_buf[y as usize * MAX_WIDTH..(y as usize + 1) * MAX_WIDTH];
                let mut xacc = 0i32;
                let mut curaddr = addr.wrapping_sub(1);
                let mut x = xpos;

                if !bpp8 {
                    while x != xtarget {
                        curaddr = curaddr.wrapping_add(1);
                        let word_off = spr_base + ((curaddr as usize) & addrmask);
                        let pixels = src_words[if word_off < src_len { word_off } else { 0 }];

                        let mut last_pix = 0u32;
                        for nibble in 0..8 {
                            let shift = 28 - nibble * 4;
                            let pix = (pixels >> shift) & 0x0F;
                            let tcheck = if nibble == 0 || nibble == 7 { transp } else { 0 };
                            while xacc < 0x10000 && x != xtarget {
                                if x >= clipin.min_x
                                    && x <= clipin.max_x
                                    && (!do_clipout || x < clipout.min_x || x > clipout.max_x)
                                    && pix != tcheck
                                {
                                    if !indirect {
                                        if pix != 0 {
                                            if !shadow {
                                                row[x as usize] = color | (pix as u16);
                                            } else {
                                                row[x as usize] &= 0x7FFF;
                                            }
                                        }
                                    } else {
                                        let indpix = indtable[pix as usize];
                                        if (indpix & transmask) != transmask {
                                            if !shadow {
                                                row[x as usize] = indpix;
                                            } else {
                                                row[x as usize] &= 0x7FFF;
                                            }
                                        }
                                    }
                                }
                                x += xdelta;
                                xacc += hzoom;
                            }
                            xacc -= 0x10000;
                            last_pix = pix;
                        }
                        if transp != 0 && last_pix == 0x0F {
                            break;
                        }
                    }
                } else {
                    while x != xtarget {
                        curaddr = curaddr.wrapping_add(1);
                        let word_off = spr_base + ((curaddr as usize) & addrmask);
                        let pixels = src_words[if word_off < src_len { word_off } else { 0 }];

                        let mut last_pix = 0u32;
                        for byte_i in 0..4 {
                            let shift = 24 - byte_i * 8;
                            let pix = (pixels >> shift) & 0xFF;
                            let tcheck = if byte_i == 0 || byte_i == 3 { transp } else { 0 };
                            while xacc < 0x10000 && x != xtarget {
                                if x >= clipin.min_x
                                    && x <= clipin.max_x
                                    && (!do_clipout || x < clipout.min_x || x > clipout.max_x)
                                    && pix != tcheck
                                {
                                    if !indirect {
                                        if pix != 0 {
                                            if !shadow {
                                                row[x as usize] = color | (pix as u16);
                                            } else {
                                                row[x as usize] &= 0x7FFF;
                                            }
                                        }
                                    } else {
                                        let indpix =
                                            indtable[(pix >> 4) as usize] | ((pix & 0x0F) as u16);
                                        if (indpix & transmask) != transmask {
                                            if !shadow {
                                                row[x as usize] = indpix;
                                            } else {
                                                row[x as usize] &= 0x7FFF;
                                            }
                                        }
                                    }
                                }
                                x += xdelta;
                                xacc += hzoom;
                            }
                            xacc -= 0x10000;
                            last_pix = pix;
                        }
                        if transp != 0 && last_pix == 0xFF {
                            break;
                        }
                    }
                }
            }
            yacc += vzoom;
            addr = addr.wrapping_add((srcw * (yacc >> 16)) as u32);
            yacc &= 0xFFFF;
            y += ydelta;
        }

        skip_ret
    }

    fn compute_clipping_extents(
        &self,
        enable: bool,
        clipout: bool,
        clipmask: u8,
        width: i32,
        list: &mut ExtentsList,
    ) -> bool {
        let flip = (self.videoram[0x1FF00 / 2] & 0x0200) != 0;
        let tempclip = Rect { min_x: 0, max_x: width, min_y: 0, max_y: SCREEN_HEIGHT as i32 };
        list.extent[0][0] = 0;
        list.extent[0][1] = width as u16;

        if !enable {
            list.scan_extent.fill(0);
            return true;
        }

        let mut clips = [Rect::default(); 5];
        let mut sorted = [0usize, 1, 2, 3, 4];
        for (i, clip) in clips.iter_mut().enumerate() {
            let base = 0x1FF60 / 2 + i * 4;
            let r0 = i32::from(self.videoram[base] & 0x1FF);
            let r1 = i32::from(self.videoram[base + 1] & 0x0FF);
            let r2 = i32::from(self.videoram[base + 2] & 0x1FF) + 1;
            let r3 = i32::from(self.videoram[base + 3] & 0x0FF) + 1;
            *clip = if !flip {
                Rect { min_x: r0, min_y: r1, max_x: r2, max_y: r3 }
            } else {
                Rect {
                    min_x: width - r2,
                    min_y: SCREEN_HEIGHT as i32 - r3,
                    max_x: width - r0,
                    max_y: SCREEN_HEIGHT as i32 - r1,
                }
            }
            .intersect(tempclip);
        }

        for i in 0..5 {
            for j in (i + 1)..5 {
                if clips[sorted[i]].min_x > clips[sorted[j]].min_x {
                    sorted.swap(i, j);
                }
            }
        }

        for (i, ext) in list.extent.iter_mut().enumerate().skip(1) {
            if (i as u8 & clipmask) != 0 {
                let mut pos = 0usize;
                ext[pos] = 0;
                pos += 1;
                for &idx in &sorted {
                    if (i & (1 << idx)) != 0 {
                        let cur = clips[idx];
                        if cur.min_x < cur.max_x {
                            if pos > 1 && cur.min_x <= i32::from(ext[pos - 1]) {
                                if cur.max_x > i32::from(ext[pos - 1]) {
                                    ext[pos - 1] = cur.max_x as u16;
                                }
                            } else if pos + 2 < ext.len() {
                                ext[pos] = cur.min_x as u16;
                                ext[pos + 1] = cur.max_x as u16;
                                pos += 2;
                            }
                        }
                    }
                }
                ext[pos] = width as u16;
            }
        }

        for (y, slot) in list.scan_extent.iter_mut().enumerate() {
            let yi = y as i32;
            let mut sect = 0u8;
            for (i, clip) in clips.iter().enumerate() {
                if (clipmask & (1 << i)) != 0 && yi >= clip.min_y && yi < clip.max_y {
                    sect |= 1 << i;
                }
            }
            *slot = sect;
        }

        clipout
    }

    #[inline]
    fn compute_tilemap_flips(&self, bgnum: usize) -> (bool, bool) {
        let ctrl = self.videoram[0x1FF00 / 2];
        let global_flip = (ctrl & 0x0200) != 0;
        let layer_flip = (ctrl & (1 << bgnum)) != 0;
        let prohibit_flipy = (ctrl & 0x0100) != 0;
        let flipx = if layer_flip { !global_flip } else { global_flip };
        let flipy = if layer_flip && !prohibit_flipy { !global_flip } else { global_flip };
        (flipx, flipy)
    }

    #[inline]
    fn get_pages_and_bank(&self, bgnum: usize) -> ([usize; 4], usize) {
        let tilebank = if self.is_multi32 {
            usize::from((self.tilebank_external >> (2 * bgnum)) & 3)
        } else {
            usize::from(
                ((self.tilebank_external & 1) << 1)
                    | (((self.videoram[0x1FF00 / 2] >> 10) & 1) as u8),
            )
        };
        let w0 = self.videoram[0x1FF40 / 2 + 2 * bgnum];
        let w1 = self.videoram[0x1FF40 / 2 + 2 * bgnum + 1];
        let pages = [
            usize::from(w0 & 0x7F),
            usize::from((w0 >> 8) & 0x7F),
            usize::from(w1 & 0x7F),
            usize::from((w1 >> 8) & 0x7F),
        ];
        (pages, tilebank)
    }

    #[inline(always)]
    fn sample_bg_pixel(
        videoram: &[u16],
        tiles: &[u8],
        tile_count: usize,
        page: usize,
        tilebank: usize,
        sx: usize,
        sy: usize,
    ) -> u16 {
        let tx = (sx >> 4) & 31;
        let ty = (sy >> 4) & 15;
        let data = videoram[(page << 9) | (ty << 5) | tx];
        let code = ((tilebank << 13) | usize::from(data & 0x1FFF)) % tile_count;
        let px = if (data & 0x4000) != 0 { 15 - (sx & 15) } else { sx & 15 };
        let py = if (data & 0x8000) != 0 { 15 - (sy & 15) } else { sy & 15 };
        let pen = tiles[(code << 8) | (py << 4) | px];
        if pen == 0 { 0 } else { (data & 0x1FF0) | u16::from(pen) }
    }

    fn update_tilemap_zoom(&mut self, layer_idx: usize, bgnum: usize, width: usize) {
        let (pages, tilebank) = self.get_pages_and_bank(bgnum);
        let (flipx, flipy) = self.compute_tilemap_flips(bgnum);
        let r02 = self.videoram[0x1FF02 / 2];
        let clipenable = (r02 & (1 << (11 + bgnum))) != 0;
        let clipout = (r02 & (1 << (6 + bgnum))) != 0;
        let clips = ((self.videoram[0x1FF06 / 2] >> (4 * bgnum)) & 0x0F) as u8;
        let mut clip_extents = ExtentsList::default();
        let clipdraw_start = self.compute_clipping_extents(
            clipenable,
            clipout,
            clips,
            width as i32,
            &mut clip_extents,
        );

        let mut dstxstep = i32::from(self.videoram[0x1FF50 / 2 + 2 * bgnum] & 0xFFF);
        let mut dstystep = if (self.videoram[0x1FF00 / 2] & 0x4000) != 0 {
            i32::from(self.videoram[0x1FF52 / 2 + 2 * bgnum] & 0xFFF)
        } else {
            dstxstep
        };
        if dstxstep < 0x80 {
            dstxstep = 0x80;
        }
        if dstystep < 0x80 {
            dstystep = 0x80;
        }

        let mut srcxstep = (0x200u32 << 20) / (dstxstep as u32);
        let mut srcystep = (0x200u32 << 20) / (dstystep as u32);

        let mut srcx_start = (u32::from(self.videoram[0x1FF12 / 2 + 4 * bgnum] & 0x3FF) << 20)
            .wrapping_add(u32::from(self.videoram[0x1FF10 / 2 + 4 * bgnum] & 0xFF00) << 4);
        let mut srcy = (u32::from(self.videoram[0x1FF16 / 2 + 4 * bgnum] & 0x1FF) << 20)
            .wrapping_add(u32::from(self.videoram[0x1FF14 / 2 + 4 * bgnum] & 0xFE00) << 4);

        let cx =
            sext(self.videoram[0x1FF30 / 2 + 2 * bgnum], if dstxstep != 0x200 { 10 } else { 9 });
        let cy =
            sext(self.videoram[0x1FF32 / 2 + 2 * bgnum], if dstystep != 0x200 { 10 } else { 9 });
        srcx_start = srcx_start.wrapping_sub((cx as u32).wrapping_mul(srcxstep));
        srcy = srcy.wrapping_sub((cy as u32).wrapping_mul(srcystep));

        if flipy {
            srcy = srcy.wrapping_add(((SCREEN_HEIGHT - 1) as u32).wrapping_mul(srcystep));
            srcystep = srcystep.wrapping_neg();
        }
        if flipx {
            srcx_start = srcx_start.wrapping_add(((width - 1) as u32).wrapping_mul(srcxstep));
            srcxstep = srcxstep.wrapping_neg();
        }

        let is_unit_x = dstxstep == 0x200 && !flipx;
        let max_x = width as u16;
        for y in 0..SCREEN_HEIGHT {
            let ext_idx = usize::from(clip_extents.scan_extent[y]);
            let extents = &clip_extents.extent[ext_idx];
            let mut clipdraw = clipdraw_start;
            let row_start = y * MAX_WIDTH;

            if clipdraw || extents[1] < max_x {
                let sy = ((srcy >> 20) & 0xFF) as usize;
                let page_row = (((srcy >> 27) & 2) as usize) & 2;
                let p0 = pages[page_row];
                let p1 = pages[page_row + 1];
                let ty = sy >> 4;
                let py_base = sy & 15;
                let mut transparent = 0usize;
                let mut srcx = srcx_start;
                let mut ei = 0usize;

                loop {
                    let x0 = usize::from(extents[ei]);
                    let x1 = usize::from(extents[ei + 1]);
                    if clipdraw {
                        if is_unit_x {
                            // Fast horizontal span path for 1:1 unflipped zoom tilemaps.
                            let mut sx = ((srcx >> 20) & 0x3FF) as usize;
                            let mut x = x0;
                            let tile_mask = self.tile_count_mask;
                            let tile_count = self.tile_count;
                            while x < x1 {
                                let page = if (sx & 0x200) != 0 { p1 } else { p0 };
                                let tx = (sx >> 4) & 31;
                                let sub = sx & 15;
                                let span = (16 - sub).min(x1 - x);
                                let data = self.videoram[(page << 9) | (ty << 5) | tx];
                                let raw_code = (tilebank << 13) | usize::from(data & 0x1FFF);
                                let code = match tile_mask {
                                    Some(mask) => raw_code & mask,
                                    None => raw_code % tile_count,
                                };
                                let pal = data & 0x1FF0;
                                let py = if (data & 0x8000) != 0 { 15 - py_base } else { py_base };
                                let row_base = (code << 8) + (py << 4);
                                let tile_row = &self.tiles[row_base..row_base + 16];
                                let dst = &mut self.layers[layer_idx]
                                    [row_start + x..row_start + x + span];
                                if tile_row == [0u8; 16] {
                                    dst.fill(0);
                                    transparent += span;
                                } else if (data & 0x4000) == 0 {
                                    let src_span = &tile_row[sub..sub + span];
                                    for (d, &pen) in dst.iter_mut().zip(src_span) {
                                        if pen == 0 {
                                            *d = 0;
                                            transparent += 1;
                                        } else {
                                            *d = pal | u16::from(pen);
                                        }
                                    }
                                } else {
                                    for (i, d) in dst.iter_mut().enumerate() {
                                        let pen = tile_row[15 - (sub + i)];
                                        if pen == 0 {
                                            *d = 0;
                                            transparent += 1;
                                        } else {
                                            *d = pal | u16::from(pen);
                                        }
                                    }
                                }
                                x += span;
                                sx = (sx + span) & 0x3FF;
                            }
                            srcx = srcx.wrapping_add(((x1 - x0) as u32).wrapping_mul(srcxstep));
                        } else {
                            let videoram = &self.videoram;
                            let tiles = &self.tiles;
                            let tile_count = self.tile_count;
                            let dst = &mut self.layers[layer_idx][row_start..row_start + width];
                            for slot in &mut dst[x0..x1] {
                                let page = if ((srcx >> 29) & 1) != 0 { p1 } else { p0 };
                                let sx = ((srcx >> 20) & 0x1FF) as usize;
                                srcx = srcx.wrapping_add(srcxstep);
                                let pix = Self::sample_bg_pixel(
                                    videoram, tiles, tile_count, page, tilebank, sx, sy,
                                );
                                if pix == 0 {
                                    transparent += 1;
                                }
                                *slot = pix;
                            }
                        }
                    } else {
                        let pixels = x1 - x0;
                        self.layers[layer_idx][row_start + x0..row_start + x1].fill(0);
                        srcx = srcx.wrapping_add((pixels as u32).wrapping_mul(srcxstep));
                        transparent += pixels;
                    }

                    if extents[ei + 1] >= max_x {
                        break;
                    }
                    clipdraw = !clipdraw;
                    ei += 1;
                }
                self.layer_trans[layer_idx][y] = transparent == width;
            } else {
                self.layer_trans[layer_idx][y] = true;
            }

            srcy = srcy.wrapping_add(srcystep);
        }
    }

    fn update_tilemap_rowscroll(&mut self, layer_idx: usize, bgnum: usize, width: usize) {
        let (pages, tilebank) = self.get_pages_and_bank(bgnum);
        let (flipx, flipy) = self.compute_tilemap_flips(bgnum);
        let r02 = self.videoram[0x1FF02 / 2];
        let clipenable = (r02 & (1 << (11 + bgnum))) != 0;
        let clipout = (r02 & (1 << (6 + bgnum))) != 0;
        let clips = ((self.videoram[0x1FF06 / 2] >> (4 * bgnum)) & 0x0F) as u8;
        let mut clip_extents = ExtentsList::default();
        let clipdraw_start = self.compute_clipping_extents(
            clipenable,
            clipout,
            clips,
            width as i32,
            &mut clip_extents,
        );

        let r04 = self.videoram[0x1FF04 / 2];
        let mut rowscroll = (r04 & (1 << (bgnum - 2))) != 0;
        let mut rowselect = (r04 & (1 << bgnum)) != 0;
        if (r04 & (1 << (bgnum + 2))) != 0 {
            rowscroll = false;
            rowselect = false;
        }
        let table_base = usize::from(r04 >> 10) * 0x400;

        let xscroll = i32::from(self.videoram[0x1FF12 / 2 + 4 * bgnum] & 0x3FF)
            - i32::from(self.videoram[0x1FF30 / 2 + 2 * bgnum] & 0x1FF);
        let yscroll = i32::from(self.videoram[0x1FF16 / 2 + 4 * bgnum] & 0x1FF);

        let max_x = width as u16;
        for y in 0..SCREEN_HEIGHT {
            let ext_idx = usize::from(clip_extents.scan_extent[y]);
            let extents = &clip_extents.extent[ext_idx];
            let mut clipdraw = clipdraw_start;
            let row_start = y * MAX_WIDTH;

            if clipdraw || extents[1] < max_x {
                let mut transparent = 0usize;
                let (mut srcx, srcxstep) =
                    if !flipx { (xscroll, 1i32) } else { ((width as i32 - 1) + xscroll, -1i32) };
                let (mut srcy, ylookup) = if !flipy {
                    (yscroll + y as i32, y)
                } else {
                    (yscroll + (SCREEN_HEIGHT - 1 - y) as i32, SCREEN_HEIGHT - 1 - y)
                };

                if rowscroll {
                    let off = (table_base + 0x100 * (bgnum - 2) + ylookup) & 0xFFFF;
                    srcx += i32::from(self.videoram[off] & 0x3FF);
                }
                if rowselect {
                    let off = (table_base + 0x200 + 0x100 * (bgnum - 2) + ylookup) & 0xFFFF;
                    srcy = (yscroll + i32::from(self.videoram[off])) & 0x1FF;
                }

                let page_row = (((srcy >> 7) & 2) as usize) & 2;
                let p0 = pages[page_row];
                let p1 = pages[page_row + 1];
                let sy = (srcy & 0xFF) as usize;
                let ty = sy >> 4;
                let py_base = sy & 15;
                let mut ei = 0usize;

                loop {
                    let x0 = usize::from(extents[ei]);
                    let x1 = usize::from(extents[ei + 1]);
                    if clipdraw {
                        if srcxstep == 1 {
                            let mut sx = (srcx as usize) & 0x3FF;
                            let mut x = x0;
                            let tile_mask = self.tile_count_mask;
                            let tile_count = self.tile_count;
                            while x < x1 {
                                let page = if (sx & 0x200) != 0 { p1 } else { p0 };
                                let tx = (sx >> 4) & 31;
                                let sub = sx & 15;
                                let span = (16 - sub).min(x1 - x);
                                let data = self.videoram[(page << 9) | (ty << 5) | tx];
                                let raw_code = (tilebank << 13) | usize::from(data & 0x1FFF);
                                let code = match tile_mask {
                                    Some(mask) => raw_code & mask,
                                    None => raw_code % tile_count,
                                };
                                let pal = data & 0x1FF0;
                                let py = if (data & 0x8000) != 0 { 15 - py_base } else { py_base };
                                let row_base = (code << 8) + (py << 4);
                                let tile_row = &self.tiles[row_base..row_base + 16];
                                let dst = &mut self.layers[layer_idx]
                                    [row_start + x..row_start + x + span];
                                if tile_row == [0u8; 16] {
                                    dst.fill(0);
                                    transparent += span;
                                } else if (data & 0x4000) == 0 {
                                    let src_span = &tile_row[sub..sub + span];
                                    for (d, &pen) in dst.iter_mut().zip(src_span) {
                                        if pen == 0 {
                                            *d = 0;
                                            transparent += 1;
                                        } else {
                                            *d = pal | u16::from(pen);
                                        }
                                    }
                                } else {
                                    for (i, d) in dst.iter_mut().enumerate() {
                                        let pen = tile_row[15 - (sub + i)];
                                        if pen == 0 {
                                            *d = 0;
                                            transparent += 1;
                                        } else {
                                            *d = pal | u16::from(pen);
                                        }
                                    }
                                }
                                x += span;
                                sx = (sx + span) & 0x3FF;
                            }
                            srcx += (x1 - x0) as i32;
                        } else {
                            let videoram = &self.videoram;
                            let tiles = &self.tiles;
                            let tile_count = self.tile_count;
                            let dst = &mut self.layers[layer_idx][row_start..row_start + width];
                            for slot in &mut dst[x0..x1] {
                                let page = if ((srcx >> 9) & 1) != 0 { p1 } else { p0 };
                                let sx = (srcx & 0x1FF) as usize;
                                srcx += srcxstep;
                                let pix = Self::sample_bg_pixel(
                                    videoram, tiles, tile_count, page, tilebank, sx, sy,
                                );
                                if pix == 0 {
                                    transparent += 1;
                                }
                                *slot = pix;
                            }
                        }
                    } else {
                        let pixels = x1 - x0;
                        self.layers[layer_idx][row_start + x0..row_start + x1].fill(0);
                        srcx += srcxstep * pixels as i32;
                        transparent += pixels;
                    }

                    if extents[ei + 1] >= max_x {
                        break;
                    }
                    clipdraw = !clipdraw;
                    ei += 1;
                }
                self.layer_trans[layer_idx][y] = transparent == width;
            } else {
                self.layer_trans[layer_idx][y] = true;
            }
        }
    }

    fn update_tilemap_text(&mut self, width: usize) {
        let ctrl = self.videoram[0x1FF5C / 2];
        let map_base = usize::from((ctrl >> 4) & 0x1F) << 11;
        let char_bank = usize::from(ctrl & 7) << 9;
        let flip = (self.videoram[0x1FF00 / 2] & 0x0200) != 0;

        for y in 0..SCREEN_HEIGHT {
            let sy = if flip { SCREEN_HEIGHT - 1 - y } else { y };
            let ty = sy >> 3;
            let py = sy & 7;
            let row_start = y * MAX_WIDTH;
            let dst = &mut self.layers[LAYER_TEXT][row_start..row_start + width];
            let mut transparent = 0usize;

            if !flip {
                let cols = width >> 3;
                for tx in 0..cols {
                    let entry = self.videoram[(map_base | (ty << 6) | tx) & 0xFFFF];
                    let code = char_bank | usize::from(entry & 0x1FF);
                    let pal = ((entry >> 9) & 0x7F) << 4;
                    let wbase = (code * 16 + py * 2) & 0xFFFF;
                    let w0 = self.videoram[wbase];
                    let w1 = self.videoram[(wbase + 1) & 0xFFFF];
                    let b0 = (w0 & 0xFF) as u8;
                    let b1 = (w0 >> 8) as u8;
                    let b2 = (w1 & 0xFF) as u8;
                    let b3 = (w1 >> 8) as u8;
                    let pens = [
                        b0 >> 4,
                        b0 & 0x0F,
                        b1 >> 4,
                        b1 & 0x0F,
                        b2 >> 4,
                        b2 & 0x0F,
                        b3 >> 4,
                        b3 & 0x0F,
                    ];
                    let base_x = tx * 8;
                    for (i, &p) in pens.iter().enumerate() {
                        if p == 0 {
                            dst[base_x + i] = 0;
                            transparent += 1;
                        } else {
                            dst[base_x + i] = pal | u16::from(p);
                        }
                    }
                }
            } else {
                for (x, pixel) in dst.iter_mut().enumerate().take(width) {
                    let sx = width - 1 - x;
                    let tx = sx >> 3;
                    let px = sx & 7;
                    let entry = self.videoram[(map_base | (ty << 6) | tx) & 0xFFFF];
                    let code = char_bank | usize::from(entry & 0x1FF);
                    let pal = ((entry >> 9) & 0x7F) << 4;
                    let wbase = (code * 16 + py * 2 + (px >> 2)) & 0xFFFF;
                    let word = self.videoram[wbase];
                    let byte = if (px & 2) != 0 { (word >> 8) as u8 } else { (word & 0xFF) as u8 };
                    let pen = if (px & 1) == 0 { byte >> 4 } else { byte & 0x0F };
                    if pen == 0 {
                        *pixel = 0;
                        transparent += 1;
                    } else {
                        *pixel = pal | u16::from(pen);
                    }
                }
            }
            self.layer_trans[LAYER_TEXT][y] = transparent == width;
        }
    }

    fn update_bitmap(&mut self, width: usize) {
        let bpp8 = (self.videoram[0x1FF00 / 2] & 0x0800) != 0;
        let r02 = self.videoram[0x1FF02 / 2];
        let clipenable = (r02 & 0x8000) != 0;
        let clipout = (r02 & 0x0400) != 0;
        let mut clip_extents = ExtentsList::default();
        let clipdraw_start = self.compute_clipping_extents(
            clipenable,
            clipout,
            0x10,
            width as i32,
            &mut clip_extents,
        );

        let xscroll = usize::from(self.videoram[0x1FF88 / 2] & 0x1FF);
        let yscroll = usize::from(self.videoram[0x1FF8A / 2] & 0x1FF);
        let color_mask = if bpp8 { 0x1FF00u32 } else { 0x1FFF0u32 };
        let color = ((u32::from(self.videoram[0x1FF8C / 2]) << 4) & color_mask) as u16;
        let max_x = width as u16;

        for y in 0..SCREEN_HEIGHT {
            let ext_idx = usize::from(clip_extents.scan_extent[y]);
            let extents = &clip_extents.extent[ext_idx];
            let mut clipdraw = clipdraw_start;
            let row_start = y * MAX_WIDTH;

            if clipdraw || extents[1] < max_x {
                let mut transparent = 0usize;
                let mut ei = 0usize;
                loop {
                    let x0 = usize::from(extents[ei]);
                    let x1 = usize::from(extents[ei + 1]);
                    if clipdraw {
                        let dst = &mut self.layers[LAYER_BITMAP][row_start..row_start + width];
                        if bpp8 {
                            let wrow = 256 * ((y + yscroll) & 0xFF);
                            for (x, slot) in dst[x0..x1].iter_mut().enumerate() {
                                let effx = (x + x0 + xscroll) & 0x1FF;
                                let w = self.videoram[(wrow + (effx >> 1)) & 0xFFFF];
                                let byte =
                                    if (effx & 1) != 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 };
                                if byte == 0 {
                                    *slot = 0;
                                    transparent += 1;
                                } else {
                                    *slot = color.wrapping_add(u16::from(byte));
                                }
                            }
                        } else {
                            let wrow = 128 * ((y + yscroll) & 0x1FF);
                            for (x, slot) in dst[x0..x1].iter_mut().enumerate() {
                                let effx = (x + x0 + xscroll) & 0x1FF;
                                let w = self.videoram[(wrow + (effx >> 2)) & 0xFFFF];
                                let nib = ((w >> (4 * (effx & 3))) & 0x0F) as u8;
                                if nib == 0 {
                                    *slot = 0;
                                    transparent += 1;
                                } else {
                                    *slot = color.wrapping_add(u16::from(nib));
                                }
                            }
                        }
                    } else {
                        self.layers[LAYER_BITMAP][row_start + x0..row_start + x1].fill(0);
                        transparent += x1 - x0;
                    }
                    if extents[ei + 1] >= max_x {
                        break;
                    }
                    clipdraw = !clipdraw;
                    ei += 1;
                }
                self.layer_trans[LAYER_BITMAP][y] = transparent == width;
            } else {
                self.layer_trans[LAYER_BITMAP][y] = true;
            }
        }
    }

    fn update_background(&mut self, width: usize) {
        let reg = self.videoram[0x1FF5E / 2];
        let line_mode = (reg & 0x8000) != 0;
        let base_bank = reg & 0x1E00;
        for y in 0..SCREEN_HEIGHT {
            let color = if line_mode {
                base_bank + ((reg.wrapping_add(y as u16)) & 0x1FF)
            } else {
                base_bank
            };
            let row_start = y * MAX_WIDTH;
            self.layers[LAYER_BACKGROUND][row_start..row_start + width].fill(color);
            self.layer_trans[LAYER_BACKGROUND][y] = false;
        }
    }

    fn update_tilemaps(&mut self, width: usize) -> u8 {
        let r00 = self.videoram[0x1FF00 / 2];
        let r02 = self.videoram[0x1FF02 / 2];
        let r8e = self.videoram[0x1FF8E / 2];

        let enable0 = (r02 & 0x01) == 0 && (r8e & 0x02) == 0;
        let enable1 = (r02 & 0x02) == 0 && (r8e & 0x04) == 0;
        let enable2 = (r02 & 0x04) == 0 && (r8e & 0x08) == 0 && (r00 & 0x1000) == 0;
        let enable3 = (r02 & 0x08) == 0 && (r8e & 0x10) == 0 && (r00 & 0x2000) == 0;
        let enablet = (r02 & 0x10) == 0 && (r8e & 0x01) == 0;
        let enableb = (r02 & 0x20) == 0 && (r8e & 0x20) == 0;

        if enable0 {
            self.update_tilemap_zoom(LAYER_NBG0, 0, width);
        }
        if enable1 {
            self.update_tilemap_zoom(LAYER_NBG1, 1, width);
        }
        if enable2 {
            self.update_tilemap_rowscroll(LAYER_NBG2, 2, width);
        }
        if enable3 {
            self.update_tilemap_rowscroll(LAYER_NBG3, 3, width);
        }
        if enablet {
            self.update_tilemap_text(width);
        }
        if enableb {
            self.update_bitmap(width);
        }
        self.update_background(width);

        u8::from(enablet)
            | (u8::from(enable0) << 1)
            | (u8::from(enable1) << 2)
            | (u8::from(enable2) << 3)
            | (u8::from(enable3) << 4)
            | (u8::from(enableb) << 5)
    }

    #[inline]
    fn compute_color_offsets(&self, which: usize, layerbit: bool, layerflag: bool) -> u8 {
        let mode =
            (((self.mixer_control[which][0x3E / 2] & 0x8000) >> 14) as u8) | u8::from(layerbit);
        match mode {
            1 => 2,
            2 => {
                if !layerflag {
                    2
                } else {
                    0
                }
            }
            _ => u8::from(!layerflag),
        }
    }

    #[inline]
    const fn compute_sprite_blend(encoding: u8) -> u16 {
        let value = (encoding & 0x0F) as u32;
        match (encoding >> 4) & 3 {
            0 => 1u16 << value,
            1 => (1u16 << value) | ((1u16 << value).wrapping_sub(1)),
            2 => !((1u16 << value).wrapping_sub(1)),
            _ => 0xFFFF,
        }
    }

    /// Renders the primary monitor (`which = 0`) into `self.fb` and updates `self.cur_width`.
    pub fn render_frame(&mut self) {
        let width: usize = if (self.videoram[0x1FF00 / 2] & 0x8000) != 0 { 416 } else { 320 };
        self.cur_width = width as u32;
        let which = 0usize;

        if !self.display_enable[which] {
            let pixels = &mut self.fb[..width * SCREEN_HEIGHT * 4];
            for px in pixels.as_chunks_mut::<4>().0 {
                *px = [0, 0, 0, 255];
            }
            return;
        }

        let enablemask = self.update_tilemaps(width);
        self.mix_all_layers(which, width, enablemask);
    }

    fn mix_all_layers(&mut self, which: usize, width: usize, enablemask: u8) {
        let mix = self.mixer_control[which];
        let blendenable = (mix[0x4E / 2] & 0x0800) != 0;
        let blendfactor = i32::from((mix[0x4E / 2] >> 8) & 7);

        let rgboffs: [[i32; 3]; 3] = [
            [sext(mix[0x40 / 2], 6), sext(mix[0x42 / 2], 6), sext(mix[0x44 / 2], 6)],
            [sext(mix[0x46 / 2], 6), sext(mix[0x48 / 2], 6), sext(mix[0x4A / 2], 6)],
            [0, 0, 0],
        ];

        let (sprgroup_shift, sprgroup_mask, sprgroup_or): (u32, usize, usize) =
            match mix[0x4C / 2] & 0x0F {
                0x0 => (14, 0x00, 0x01),
                0x1 => (14, 0x01, 0x02),
                0x2 => (13, 0x03, 0x04),
                0x3 => (12, 0x07, 0x08),
                0x4 => (14, 0x01, 0x00),
                0x5 => (13, 0x03, 0x00),
                0x6 => (12, 0x07, 0x00),
                0x7 => (11, 0x0F, 0x00),
                0x8 => (14, 0x01, 0x00),
                0x9 => (13, 0x03, 0x00),
                0xA => (12, 0x07, 0x00),
                0xB => (11, 0x0F, 0x00),
                0xC => (13, 0x01, 0x00),
                0xD => (12, 0x03, 0x00),
                0xE => (11, 0x07, 0x00),
                _ => (10, 0x0F, 0x00),
            };
        let sprshadowmask: u16 = if (mix[0x4C / 2] & 0x0004) != 0 { 0x8000 } else { 0x0000 };
        let sprpixmask: u16 = (((1u32 << sprgroup_shift) - 1) & 0x3FFF) as u16;
        let sprshadow: u16 = 0x7FFE & sprpixmask;

        let mut layersort = [MixerLayerInfo::default(); 8];
        let mut numlayers = 0usize;
        for laynum in LAYER_TEXT..=LAYER_BITMAP {
            let priority = (mix[0x20 / 2 + laynum] & 0x0F) as u8;
            if (enablemask & (1 << laynum)) != 0 && priority != 0 {
                layersort[numlayers] = MixerLayerInfo {
                    index: laynum as u8,
                    effpri: (priority << 3) | (6 - laynum as u8),
                    palbase: (mix[0x20 / 2 + laynum] & 0x00F0) << 6,
                    mixshift: ((mix[0x20 / 2 + laynum] >> 8) & 3) as u8,
                    blendmask: if blendenable {
                        ((mix[0x30 / 2 + laynum] >> 6) & 0xFF) as u8
                    } else {
                        0
                    },
                    sprblendmask: Self::compute_sprite_blend((mix[0x30 / 2 + laynum] & 0x3F) as u8),
                    coloroffs: self.compute_color_offsets(
                        which,
                        (mix[0x3E / 2] & (1 << laynum)) != 0,
                        (mix[0x30 / 2 + laynum] & 0x4000) != 0,
                    ),
                };
                numlayers += 1;
            }
        }
        // Background layer is always present as fallback.
        layersort[numlayers] = MixerLayerInfo {
            index: LAYER_BACKGROUND as u8,
            effpri: 1 << 3,
            palbase: (mix[0x2C / 2] & 0x00F0) << 6,
            mixshift: ((mix[0x2C / 2] >> 8) & 3) as u8,
            blendmask: 0,
            sprblendmask: 0,
            coloroffs: self.compute_color_offsets(
                which,
                (mix[0x3E / 2] & 0x0100) != 0,
                (mix[0x3E / 2] & 0x4000) != 0,
            ),
        };
        numlayers += 1;

        for i in 0..numlayers {
            for j in (i + 1)..numlayers {
                if layersort[j].effpri > layersort[i].effpri {
                    layersort.swap(i, j);
                }
            }
        }

        let mut layerorder = [[MixerLayerInfo::default(); 8]; 16];
        for (groupnum, group_layers) in layerorder.iter_mut().enumerate().take(sprgroup_mask + 1) {
            let effgroup = sprgroup_or | groupnum;
            let priority = (mix[effgroup] & 0x0F) as u8;
            let effpri = (priority << 3) | 7;
            let mut sprindex = numlayers;
            let mut dstnum = 0usize;
            for lay in &layersort[..numlayers] {
                if effpri > lay.effpri && sprindex == numlayers {
                    sprindex = dstnum;
                    dstnum += 1;
                }
                group_layers[dstnum] = *lay;
                dstnum += 1;
            }
            let spr_palbase = if (mix[0x4C / 2] & 3) != 3 {
                (mix[effgroup] & 0x00F0) << 6
            } else {
                (mix[0x4C / 2] & 0x00F0) << 6
            };
            group_layers[sprindex] = MixerLayerInfo {
                index: LAYER_SPRITES as u8,
                effpri,
                palbase: spr_palbase,
                mixshift: ((mix[effgroup] >> 8) & 3) as u8,
                blendmask: 0,
                sprblendmask: 0,
                coloroffs: self.compute_color_offsets(
                    which,
                    (mix[0x3E / 2] & 0x0040) != 0,
                    (mix[0x4C / 2] & 0x8000) != 0,
                ),
            };
        }

        let (sprx_start, sprdx) = if (self.sprite_control_latched[2] & 1) != 0 {
            ((width - 1) as i32, -1i32)
        } else {
            (0i32, 1i32)
        };
        let (mut spry, sprdy) = if (self.sprite_control_latched[2] & 2) != 0 {
            ((SCREEN_HEIGHT - 1) as i32, -1i32)
        } else {
            (0i32, 1i32)
        };

        let front = usize::from(self.sprite_front & 1);
        let spr_plane = if which == 1 && self.is_multi32 {
            &self.multispr_buf[front]
        } else {
            &self.spr_buf[front]
        };
        let palram = &self.paletteram[which];
        let total_layers = numlayers + 1;

        for y in 0..SCREEN_HEIGHT {
            let out_y = if self.flip_y { SCREEN_HEIGHT - 1 - y } else { y };
            let out_row = &mut self.fb[out_y * width * 4..(out_y + 1) * width * 4];
            let out_px = out_row.as_chunks_mut::<4>().0;

            let row_off = y * MAX_WIDTH;
            let spr_row = &spr_plane[spry as usize * MAX_WIDTH..(spry as usize + 1) * MAX_WIDTH];
            let line_ptrs: [&[u16]; 8] = [
                if self.layer_trans[LAYER_TEXT][y] {
                    &self.solid_0000
                } else {
                    &self.layers[LAYER_TEXT][row_off..row_off + MAX_WIDTH]
                },
                if self.layer_trans[LAYER_NBG0][y] {
                    &self.solid_0000
                } else {
                    &self.layers[LAYER_NBG0][row_off..row_off + MAX_WIDTH]
                },
                if self.layer_trans[LAYER_NBG1][y] {
                    &self.solid_0000
                } else {
                    &self.layers[LAYER_NBG1][row_off..row_off + MAX_WIDTH]
                },
                if self.layer_trans[LAYER_NBG2][y] {
                    &self.solid_0000
                } else {
                    &self.layers[LAYER_NBG2][row_off..row_off + MAX_WIDTH]
                },
                if self.layer_trans[LAYER_NBG3][y] {
                    &self.solid_0000
                } else {
                    &self.layers[LAYER_NBG3][row_off..row_off + MAX_WIDTH]
                },
                if self.layer_trans[LAYER_BITMAP][y] {
                    &self.solid_0000
                } else {
                    &self.layers[LAYER_BITMAP][row_off..row_off + MAX_WIDTH]
                },
                if spr_row.is_empty() { &self.solid_ffff } else { spr_row },
                &self.layers[LAYER_BACKGROUND][row_off..row_off + MAX_WIDTH],
            ];

            // Compact non-transparent non-sprite layers for scanline `y` (typically 1..=4 layers
            // instead of scanning all 8 layers per pixel).
            let mut active_mask: u8 = (1 << LAYER_SPRITES) | (1 << LAYER_BACKGROUND);
            let mut active_bg_rows: [&[u16]; 8] = [&self.solid_0000; 8];
            let mut active_bg_info: [MixerLayerInfo; 8] = [MixerLayerInfo::default(); 8];
            let mut active_bg_count = 0usize;
            for lay in &layersort[..numlayers] {
                let laynum = usize::from(lay.index);
                if laynum == LAYER_BACKGROUND || !self.layer_trans[laynum][y] {
                    active_mask |= 1 << laynum;
                    active_bg_rows[active_bg_count] = line_ptrs[laynum];
                    active_bg_info[active_bg_count] = *lay;
                    active_bg_count += 1;
                }
            }

            let spr_slice = line_ptrs[LAYER_SPRITES];
            let mut sprx = sprx_start;
            for (x, dst_px) in out_px.iter_mut().enumerate() {
                let sprpix = spr_slice[sprx as usize];
                sprx += sprdx;

                if sprpix == 0xFFFF {
                    // Fast path: no sprite or shadow pixel here (80%+ of pixels).
                    let mut first_idx = active_bg_count - 1;
                    let mut firstpix = 0u16;
                    for (i, row) in active_bg_rows[..active_bg_count].iter().enumerate() {
                        let p = row[x] & 0x1FFF;
                        if p != 0 || i == active_bg_count - 1 {
                            first_idx = i;
                            firstpix = p;
                            break;
                        }
                    }

                    let first = &active_bg_info[first_idx];
                    let pal_off = usize::from(
                        first
                            .palbase
                            .wrapping_add((firstpix >> first.mixshift) & 0xFFF0)
                            .wrapping_add(firstpix & 0x000F),
                    ) & 0x3FFF;
                    let raw1 = palram[pal_off];
                    let delta1 = &rgboffs[usize::from(first.coloroffs)];
                    let mut r = i32::from(raw1 & 0x1F) + delta1[0];
                    let mut g = i32::from((raw1 >> 5) & 0x1F) + delta1[1];
                    let mut b = i32::from((raw1 >> 10) & 0x1F) + delta1[2];

                    if first.blendmask != 0 && first_idx + 1 < active_bg_count {
                        let mut second_idx = active_bg_count - 1;
                        let mut secondpix = 0u16;
                        for (i, row) in
                            active_bg_rows[..active_bg_count].iter().enumerate().skip(first_idx + 1)
                        {
                            let p = row[x] & 0x1FFF;
                            if p != 0 || i == active_bg_count - 1 {
                                second_idx = i;
                                secondpix = p;
                                break;
                            }
                        }
                        let second = &active_bg_info[second_idx];
                        let laynum = usize::from(second.index);
                        if (first.blendmask & (1 << laynum)) != 0 {
                            let pal_off2 = usize::from(
                                second
                                    .palbase
                                    .wrapping_add((secondpix >> second.mixshift) & 0xFFF0)
                                    .wrapping_add(secondpix & 0x000F),
                            ) & 0x3FFF;
                            let raw2 = palram[pal_off2];
                            let delta2 = &rgboffs[usize::from(second.coloroffs)];
                            r = (r * (7 - blendfactor)
                                + (i32::from(raw2 & 0x1F) + delta2[0]) * (blendfactor + 1))
                                >> 3;
                            g = (g * (7 - blendfactor)
                                + (i32::from((raw2 >> 5) & 0x1F) + delta2[1]) * (blendfactor + 1))
                                >> 3;
                            b = (b * (7 - blendfactor)
                                + (i32::from((raw2 >> 10) & 0x1F) + delta2[2]) * (blendfactor + 1))
                                >> 3;
                        }
                    }

                    let r5 = r.clamp(0, 31) as u8;
                    let g5 = g.clamp(0, 31) as u8;
                    let b5 = b.clamp(0, 31) as u8;
                    *dst_px =
                        [(r5 << 3) | (r5 >> 2), (g5 << 3) | (g5 >> 2), (b5 << 3) | (b5 >> 2), 255];
                    continue;
                }

                let sprgroup = ((sprpix >> sprgroup_shift) as usize) & sprgroup_mask;
                let order = &layerorder[sprgroup][..total_layers];

                let mut first_idx = 0usize;
                let mut firstpix = 0u16;
                let mut shadow = false;

                for (idx, info) in order.iter().enumerate() {
                    let laynum = usize::from(info.index);
                    if (active_mask & (1 << laynum)) == 0 {
                        continue;
                    }
                    if laynum != LAYER_SPRITES {
                        let p = line_ptrs[laynum][x] & 0x1FFF;
                        if p != 0 || laynum == LAYER_BACKGROUND {
                            first_idx = idx;
                            firstpix = p;
                            break;
                        }
                    } else {
                        shadow = (!sprpix & sprshadowmask) != 0;
                        if (sprpix & 0x7FFF) != 0x7FFF {
                            let sp = sprpix & sprpixmask;
                            if (sp & 0x7FFE) != sprshadow {
                                first_idx = idx;
                                firstpix = sp;
                                break;
                            }
                            shadow = true;
                        }
                    }
                }

                let first = &order[first_idx];
                let pal_off = usize::from(
                    first
                        .palbase
                        .wrapping_add((firstpix >> first.mixshift) & 0xFFF0)
                        .wrapping_add(firstpix & 0x000F),
                ) & 0x3FFF;
                let raw1 = palram[pal_off];
                let delta1 = &rgboffs[usize::from(first.coloroffs)];
                let mut r = i32::from(raw1 & 0x1F) + delta1[0];
                let mut g = i32::from((raw1 >> 5) & 0x1F) + delta1[1];
                let mut b = i32::from((raw1 >> 10) & 0x1F) + delta1[2];

                if first.blendmask != 0 && first_idx + 1 < total_layers {
                    let mut second_idx = total_layers - 1;
                    let mut secondpix = 0u16;
                    for (idx, info) in order.iter().enumerate().skip(first_idx + 1) {
                        let laynum = usize::from(info.index);
                        if (active_mask & (1 << laynum)) == 0 {
                            continue;
                        }
                        if laynum != LAYER_SPRITES {
                            let p = line_ptrs[laynum][x] & 0x1FFF;
                            if p != 0 || laynum == LAYER_BACKGROUND {
                                second_idx = idx;
                                secondpix = p;
                                break;
                            }
                        } else {
                            shadow = (!sprpix & sprshadowmask) != 0;
                            if (sprpix & 0x7FFF) != 0x7FFF {
                                let sp = sprpix & sprpixmask;
                                if (sp & 0x7FFE) != sprshadow {
                                    second_idx = idx;
                                    secondpix = sp;
                                    break;
                                }
                                shadow = true;
                            }
                        }
                    }
                    let second = &order[second_idx];
                    let laynum = usize::from(second.index);
                    if (first.blendmask & (1 << laynum)) != 0
                        && (laynum != LAYER_SPRITES || (first.sprblendmask & (1 << sprgroup)) != 0)
                    {
                        let pal_off2 = usize::from(
                            second
                                .palbase
                                .wrapping_add((secondpix >> second.mixshift) & 0xFFF0)
                                .wrapping_add(secondpix & 0x000F),
                        ) & 0x3FFF;
                        let raw2 = palram[pal_off2];
                        let delta2 = &rgboffs[usize::from(second.coloroffs)];
                        r = (r * (7 - blendfactor)
                            + (i32::from(raw2 & 0x1F) + delta2[0]) * (blendfactor + 1))
                            >> 3;
                        g = (g * (7 - blendfactor)
                            + (i32::from((raw2 >> 5) & 0x1F) + delta2[1]) * (blendfactor + 1))
                            >> 3;
                        b = (b * (7 - blendfactor)
                            + (i32::from((raw2 >> 10) & 0x1F) + delta2[2]) * (blendfactor + 1))
                            >> 3;
                    }
                }

                if shadow {
                    r >>= 1;
                    g >>= 1;
                    b >>= 1;
                }

                let r5 = r.clamp(0, 31) as u8;
                let g5 = g.clamp(0, 31) as u8;
                let b5 = b.clamp(0, 31) as u8;
                *dst_px =
                    [(r5 << 3) | (r5 >> 2), (g5 << 3) | (g5 >> 2), (b5 << 3) | (b5 >> 2), 255];
            }

            spry += sprdy;
        }
    }
}

impl Stateful for S32Video {
    fn state(&mut self, io: &mut StateIo) {
        self.videoram.state(io);
        self.spriteram.state(io);
        self.paletteram[0].state(io);
        self.paletteram[1].state(io);
        for bank in &mut self.mixer_control {
            bank.state(io);
        }
        self.sprite_control.state(io);
        self.sprite_control_latched.state(io);
        self.sprite_render_count.state(io);
        self.display_enable[0].state(io);
        self.display_enable[1].state(io);
        self.tilebank_external.state(io);
        self.sprite_front.state(io);
        self.cur_width.state(io);
        self.spr_buf[0].state(io);
        self.spr_buf[1].state(io);
        if self.is_multi32 {
            self.multispr_buf[0].state(io);
            self.multispr_buf[1].state(io);
        }
        if io.loading() {
            self.rebuild_spriteram_32();
        }
    }
}
