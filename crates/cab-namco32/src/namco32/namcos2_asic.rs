//! Namco System 2 custom video and I/O ASICs (`C106`/`C134`/`C135`/`C146` sprites,
//! `C102` ROZ layer, `C139` serial I/F stub, and clean-room `C65`/`C68` I/O MCU HLE).
//!
//! Hardware facts audited from MAME 0.289 (`BSD-3-Clause`):
//! - `src/mame/namco/namcos2_sprite.cpp`
//! - `src/mame/namco/namcos2_roz.cpp`
//! - `src/mame/namco/namco65.cpp`
//! - `src/mame/namco/namco68.cpp`
//! - `src/mame/namco/namco_c139.cpp`
//! - `src/mame/namco/namcos2.cpp`

use cab_board::{ArcadePad, FrameInput};
use forge_state::{StateIo, Stateful};

use super::c116::ClipRect;

/// Visible horizontal resolution of Namco System 2 (`36 * 8 = 288`).
pub const S2_WIDTH: usize = 288;
/// Visible vertical resolution of Namco System 2 (`28 * 8 = 224`).
pub const S2_HEIGHT: usize = 224;

/// System 2 sprite hardware revision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S2SpriteKind {
    /// Standard System 2 sprite generator (`C106`/`C134`/`C135`/`C146`).
    Standard,
    /// Early Final Lap sprite generator (`is_32` flag in word 1 bit 13).
    FinalLap,
    /// Metal Hawk sprite generator (8-word entries, dual normal/transposed GFX decode).
    MetalHawk,
}

/// Decodes System 2 `obj_layout` sprite ROM (`32x32` 8bpp tiles) into linear row-major
/// `32x32` bytes per tile.
///
/// Layout (from MAME 0.289 `namcos2.cpp::obj_layout`):
/// - Each 4-pixel horizontal group occupies 4 bytes (32 bits); bitplane `p` (`0..8`)
///   is at bit offset `p * 4 + (x & 3)` within that 32-bit big-endian word.
#[must_use]
pub fn decode_s2_sprite_rom(raw: &[u8]) -> Vec<u8> {
    let tile_count = raw.len() / 1024;
    let mut out = vec![0u8; tile_count * 1024];
    for tile in 0..tile_count {
        let src_base = tile * 1024;
        let dst_base = tile * 1024;
        for row in 0..32 {
            let row_src = src_base + row * 32;
            let row_dst = dst_base + row * 32;
            for group in 0..8 {
                let g_off = row_src + group * 4;
                let word = u32::from_be_bytes([
                    raw[g_off],
                    raw[g_off + 1],
                    raw[g_off + 2],
                    raw[g_off + 3],
                ]);
                // Bitplane p (0..8) is at bit offset p*4 from MSB of the 32-bit word:
                // MAME STEP8(0,4) + STEP4(0,1) means plane 0 = MSB nibble (bits 31..28),
                // plane 7 = LSB nibble (bits 3..0), and within each nibble pixel 0 is bit 3.
                for px in 0..4 {
                    let bit_in_nibble = 3 - px;
                    let mut color = 0u8;
                    for plane in 0..8 {
                        let shift = (7 - plane) * 4 + bit_in_nibble;
                        let bit = ((word >> shift) & 1) as u8;
                        color |= bit << (7 - plane);
                    }
                    out[row_dst + group * 4 + px] = color;
                }
            }
        }
    }
    out
}

/// Unscrambles Metal Hawk's sprite ROM in-place matching `namcos2.cpp::init_metlhawk`,
/// returning `(normal_32x32, swapped_32x32)` linear tile buffers.
#[must_use]
pub fn decode_metlhawk_sprite_rom(raw: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let mut data = raw.to_vec();
    let size = data.len() & !1023;
    let mut i = 0usize;
    while i < size {
        let mut j = 0usize;
        while j < 32 * 32 {
            let mut k = 0usize;
            while k < 32 {
                let mut a = i + j + k + 32;
                let v = data[a];
                data[a] = data[a + 3];
                data[a + 3] = data[a + 2];
                data[a + 2] = data[a + 1];
                data[a + 1] = v;

                a += 32;
                data.swap(a, a + 2);
                data.swap(a + 1, a + 3);

                a += 32;
                let v = data[a];
                data[a] = data[a + 1];
                data[a + 1] = data[a + 2];
                data[a + 2] = data[a + 3];
                data[a + 3] = v;

                let base = i + j + k;
                for l in 0..4 {
                    data.swap(base + l + 32, base + l + 32 * 3);
                }
                k += 4;
            }
            j += 32 * 4;
        }
        i += 32 * 32;
    }

    // Build transposed (x/y swapped) copy for Metal Hawk GFX bank 1.
    let tile_count = size / 1024;
    let mut swapped = vec![0u8; size];
    for tile in 0..tile_count {
        let base = tile * 1024;
        for y in 0..32 {
            for x in 0..32 {
                swapped[base + y * 32 + x] = data[base + x * 32 + y];
            }
        }
    }
    (data, swapped)
}

/// Namco System 2 sprite generator (`C106`/`C134`/`C135`/`C146` and Metal Hawk / Final Lap variants).
pub struct NamcoS2Sprites {
    /// Hardware revision selector.
    pub kind: S2SpriteKind,
    /// Sprite RAM (`0x2000` words on Standard/MetalHawk; `0x8000` words on FinalLap).
    pub ram: Vec<u16>,
    /// Linear decoded 32x32 8bpp tiles (primary bank).
    gfx: Vec<u8>,
    /// Linear decoded 32x32 8bpp tiles (transposed bank for Metal Hawk).
    gfx_swapped: Vec<u8>,
    /// Total 32x32 tile count (power of two masked or modulo wrapped).
    tile_count: usize,
    /// Optional 8 KiB zoom LUT ROM (reserved for diagnostics; zoom uses analytic fixed point).
    _zoom_lut_present: bool,
    /// Persistent sprite render buffer (`S2_WIDTH * S2_HEIGHT`, `0xFFFF` = transparent).
    /// High nibble holds `spr_pri` (`0..=15`); low 12 bits hold `(color << 8) | pen`.
    render_buf: Vec<u16>,
    /// Sprite priority keeps all four bits (`0..=15`), as on the Final Lap boards, whose
    /// screen interleaves road and tilemap levels 0..15; the other boards use three bits
    /// (MAME 0.289 `namcos2_v.cpp`, `metlhawk_state::sprite_pri_callback_ns2`).
    pub full_priority: bool,
}

impl NamcoS2Sprites {
    /// Creates a System 2 sprite generator from raw sprite ROM bytes.
    #[must_use]
    pub fn new(kind: S2SpriteKind, raw_rom: &[u8], ram_words: usize) -> Self {
        let (gfx, gfx_swapped) = match kind {
            S2SpriteKind::MetalHawk => decode_metlhawk_sprite_rom(raw_rom),
            S2SpriteKind::Standard | S2SpriteKind::FinalLap => {
                (decode_s2_sprite_rom(raw_rom), Vec::new())
            }
        };
        let tile_count = (gfx.len() / 1024).max(1);
        Self {
            kind,
            ram: vec![0u16; ram_words.max(0x2000)],
            gfx,
            gfx_swapped,
            tile_count,
            _zoom_lut_present: false,
            render_buf: vec![0xFFFFu16; S2_WIDTH * S2_HEIGHT],
            full_priority: kind == S2SpriteKind::FinalLap,
        }
    }

    /// Resets sprite RAM to zero.
    pub fn reset(&mut self) {
        self.ram.fill(0);
    }

    /// Reads one 16-bit word from sprite RAM.
    #[inline(always)]
    #[must_use]
    pub fn read_word(&self, word_offset: usize) -> u16 {
        let mask = self.ram.len().saturating_sub(1);
        self.ram[word_offset & mask]
    }

    /// Writes one 16-bit word to sprite RAM with byte-lane mask.
    #[inline(always)]
    pub fn write_word(&mut self, word_offset: usize, data: u16, mask: u16) {
        let idx = word_offset & self.ram.len().saturating_sub(1);
        self.ram[idx] = (self.ram[idx] & !mask) | (data & mask);
    }

    /// Draws all sprites for `pri` (`0..=7`) into `dest` / `pri_buf` clipped to `clip`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        dest: &mut [u16],
        pri_buf: &mut [u8],
        stride: usize,
        clip: ClipRect,
        pri: u8,
        sprite_bank: u8,
        flip_screen: bool,
    ) {
        if self.gfx.is_empty() || clip.is_empty() {
            return;
        }
        match self.kind {
            S2SpriteKind::Standard => {
                self.draw_standard(
                    dest,
                    pri_buf,
                    stride,
                    clip,
                    pri,
                    sprite_bank,
                    flip_screen,
                    false,
                );
            }
            S2SpriteKind::FinalLap => {
                self.draw_standard(
                    dest,
                    pri_buf,
                    stride,
                    clip,
                    pri,
                    sprite_bank,
                    flip_screen,
                    true,
                );
            }
            S2SpriteKind::MetalHawk => {
                self.draw_metlhawk(dest, pri_buf, stride, clip, pri, flip_screen);
            }
        }
    }

    /// Draws all 128 sprites for the active `sprite_bank` into the internal render buffer
    /// (preserving OAM order where later sprites overwrite earlier ones regardless of priority)
    /// and composites them against `dest` / `pri_buf` clipped to `clip`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_all(
        &mut self,
        dest: &mut [u16],
        pri_buf: &mut [u8],
        stride: usize,
        clip: ClipRect,
        sprite_bank: u8,
        flip_screen: bool,
    ) {
        if self.gfx.is_empty() || clip.is_empty() {
            return;
        }
        match self.kind {
            S2SpriteKind::Standard => {
                self.draw_standard_all(
                    dest,
                    pri_buf,
                    stride,
                    clip,
                    sprite_bank,
                    flip_screen,
                    false,
                );
            }
            S2SpriteKind::FinalLap => {
                self.draw_standard_all(dest, pri_buf, stride, clip, sprite_bank, flip_screen, true);
            }
            S2SpriteKind::MetalHawk => {
                for pri in 0..8u8 {
                    self.draw_metlhawk(dest, pri_buf, stride, clip, pri, flip_screen);
                }
            }
        }
    }

    /// Standard System 2 / Final Lap sprite list renderer (128 sprites per bank, 4 words each)
    /// matching MAME 0.289 `namcos2_sprite.cpp::draw_sprites` and `namcos2_v.cpp::sprite_mix_callback_ns2`.
    #[allow(clippy::too_many_arguments)]
    fn draw_standard_all(
        &mut self,
        dest: &mut [u16],
        pri_buf: &mut [u8],
        stride: usize,
        clip: ClipRect,
        sprite_bank: u8,
        flip_screen: bool,
        is_finallap: bool,
    ) {
        let bank_base = usize::from(sprite_bank & 0x0F) * (128 * 4);
        if bank_base + 128 * 4 > self.ram.len() {
            return;
        }

        // Clear render buffer within cliprect to 0xFFFF (transparent).
        for y in clip.min_y..=clip.max_y {
            let row_start = y as usize * stride + clip.min_x as usize;
            let row_len = (clip.max_x - clip.min_x + 1) as usize;
            self.render_buf[row_start..row_start + row_len].fill(0xFFFF);
        }

        let mut tx_lut = [0u8; 64];
        for i in 0..128 {
            let base = bank_base + i * 4;
            let word0 = self.ram[base];
            let word1 = self.ram[base + 1];
            let word2 = self.ram[base + 2];
            let word3 = self.ram[base + 3];

            let sizey = (((word0 >> 10) & 0x3F) + 1) as i32;
            let (sprn, is_32) = if is_finallap {
                ((word1 >> 2) & 0x07FF, (word1 & 0x2000) != 0)
            } else {
                ((word1 >> 2) & 0x0FFF, (word0 & 0x0200) != 0)
            };

            let mut sizex = ((word3 >> 10) & 0x3F) as i32;
            if !is_32 {
                sizex >>= 1;
            }
            if (sizey - 1) == 0 || sizex == 0 {
                continue;
            }

            let spr_pri = if self.full_priority { word3 & 0x0F } else { word3 & 0x07 };
            let color = (word3 >> 4) & 0x000F;
            let entry_base = (spr_pri << 12) | (color << 8);

            let mut flipx = (word1 & 0x4000) != 0;
            let mut flipy = (word1 & 0x8000) != 0;

            let mut ypos = (0x1FF - i32::from(word0 & 0x01FF)) - 0x50 + 0x02;
            let mut xpos = i32::from(word2 & 0x07FF) - 0x50 + 0x07;

            let (src_w, src_h, sub_x, sub_y) = if is_32 {
                (32i32, 32i32, 0usize, 0usize)
            } else {
                let sx = if (word1 & 0x0001) != 0 { 16 } else { 0 };
                let sy = if (word1 & 0x0002) != 0 { 16 } else { 0 };
                (16i32, 16i32, sx, sy)
            };

            if flip_screen {
                flipx = !flipx;
                flipy = !flipy;
                xpos = S2_WIDTH as i32 - xpos - sizex;
                ypos = S2_HEIGHT as i32 - ypos - sizey;
            }

            let x0 = xpos.max(clip.min_x);
            let x1 = (xpos + sizex - 1).min(clip.max_x);
            let y0 = ypos.max(clip.min_y);
            let y1 = (ypos + sizey - 1).min(clip.max_y);
            if x0 > x1 || y0 > y1 {
                continue;
            }

            let tile_idx = usize::from(sprn) % self.tile_count;
            let tile_base = tile_idx * 1024;

            let dx = ((src_w as u32) << 16) / (sizex as u32);
            let vis_w = (x1 - x0 + 1) as usize;
            let mut sx_acc = ((x0 - xpos) as u32).wrapping_mul(dx);
            for slot in tx_lut.iter_mut().take(vis_w) {
                let mut tx = (sx_acc >> 16) as usize;
                if tx >= src_w as usize {
                    tx = (src_w - 1) as usize;
                }
                if flipx {
                    tx = (src_w as usize - 1) - tx;
                }
                *slot = (sub_x + tx) as u8;
                sx_acc = sx_acc.wrapping_add(dx);
            }

            let dy = ((src_h as u32) << 16) / (sizey as u32);
            let mut sy_acc = ((y0 - ypos) as u32).wrapping_mul(dy);
            let x0_u = x0 as usize;

            for sy in y0..=y1 {
                let mut ty = (sy_acc >> 16) as usize;
                if ty >= src_h as usize {
                    ty = (src_h - 1) as usize;
                }
                if flipy {
                    ty = (src_h as usize - 1) - ty;
                }
                let src_row =
                    &self.gfx[tile_base + (sub_y + ty) * 32..tile_base + (sub_y + ty) * 32 + 32];
                let dst_row = sy as usize * stride + x0_u;
                let rbuf_slice = &mut self.render_buf[dst_row..dst_row + vis_w];

                for x in 0..vis_w {
                    let pen = src_row[tx_lut[x] as usize];
                    if pen != 0xFF {
                        rbuf_slice[x] = entry_base | u16::from(pen);
                    }
                }
                sy_acc = sy_acc.wrapping_add(dy);
            }
        }

        // Composite sprite render buffer onto dest / pri_buf.
        for y in clip.min_y..=clip.max_y {
            let row_start = y as usize * stride + clip.min_x as usize;
            let row_len = (clip.max_x - clip.min_x + 1) as usize;
            let rbuf_slice = &self.render_buf[row_start..row_start + row_len];
            let dest_slice = &mut dest[row_start..row_start + row_len];
            let pri_slice = &mut pri_buf[row_start..row_start + row_len];
            for x in 0..row_len {
                let packed = rbuf_slice[x];
                if packed != 0xFFFF {
                    let spr_pri = (packed >> 12) as u8;
                    if pri_slice[x] <= spr_pri {
                        let src = packed & 0x0FFF;
                        if src == 0x0FFE {
                            // Shadow pen (color 0xF, pen 0xFE).
                            if (dest_slice[x] & 0x1000) != 0 {
                                dest_slice[x] |= 0x0800;
                            } else {
                                dest_slice[x] = 0x1FFF;
                            }
                        } else {
                            dest_slice[x] = src;
                        }
                        pri_slice[x] = spr_pri;
                    }
                }
            }
        }
    }

    /// Standard System 2 / Final Lap sprite list renderer (per-priority compatibility helper).
    #[allow(clippy::too_many_arguments)]
    fn draw_standard(
        &self,
        dest: &mut [u16],
        pri_buf: &mut [u8],
        stride: usize,
        clip: ClipRect,
        pri: u8,
        sprite_bank: u8,
        flip_screen: bool,
        is_finallap: bool,
    ) {
        let bank_base = usize::from(sprite_bank & 0x0F) * (128 * 4);
        if bank_base + 128 * 4 > self.ram.len() {
            return;
        }
        let entries = &self.ram[bank_base..bank_base + 128 * 4];
        let mut tx_lut = [0u8; 64];

        for i in 0..128 {
            let base = i * 4;
            let word3 = entries[base + 3];
            let spr_pri =
                if self.full_priority { (word3 & 0x0F) as u8 } else { (word3 & 0x07) as u8 };
            if spr_pri != pri {
                continue;
            }

            let word0 = entries[base];
            let word1 = entries[base + 1];
            let word2 = entries[base + 2];

            let sizey = (((word0 >> 10) & 0x3F) + 1) as i32;
            let (sprn, is_32) = if is_finallap {
                ((word1 >> 2) & 0x07FF, (word1 & 0x2000) != 0)
            } else {
                ((word1 >> 2) & 0x0FFF, (word0 & 0x0200) != 0)
            };
            let mut sizex = ((word3 >> 10) & 0x3F) as i32;
            if !is_32 {
                sizex >>= 1;
            }
            if (sizey - 1) == 0 || sizex == 0 {
                continue;
            }

            let color = usize::from((word3 >> 4) & 0x000F);
            let use_shadow = color == 0x000F;
            let col_base = (color << 8) as u16;

            let mut flipx = (word1 & 0x4000) != 0;
            let mut flipy = (word1 & 0x8000) != 0;

            let mut ypos = (0x1FF - i32::from(word0 & 0x01FF)) - 0x50 + 0x02;
            let mut xpos = i32::from(word2 & 0x07FF) - 0x50 + 0x07;

            // 16x16 sub-tile offset within a 32x32 sprite tile.
            let (src_w, src_h, sub_x, sub_y) = if is_32 {
                (32i32, 32i32, 0usize, 0usize)
            } else {
                let sx = if (word1 & 0x0001) != 0 { 16 } else { 0 };
                let sy = if (word1 & 0x0002) != 0 { 16 } else { 0 };
                (16i32, 16i32, sx, sy)
            };

            if flip_screen {
                flipx = !flipx;
                flipy = !flipy;
                xpos = S2_WIDTH as i32 - xpos - sizex;
                ypos = S2_HEIGHT as i32 - ypos - sizey;
            }

            let x0 = xpos.max(clip.min_x);
            let x1 = (xpos + sizex - 1).min(clip.max_x);
            let y0 = ypos.max(clip.min_y);
            let y1 = (ypos + sizey - 1).min(clip.max_y);
            if x0 > x1 || y0 > y1 {
                continue;
            }

            let tile_idx = usize::from(sprn) % self.tile_count;
            let tile_base = tile_idx * 1024;

            // Precompute horizontal source coordinate table on stack (sizex <= 63).
            let dx = ((src_w as u32) << 16) / (sizex as u32);
            let vis_w = (x1 - x0 + 1) as usize;
            let mut sx_acc = ((x0 - xpos) as u32).wrapping_mul(dx);
            for slot in tx_lut.iter_mut().take(vis_w) {
                let mut tx = (sx_acc >> 16) as usize;
                if tx >= src_w as usize {
                    tx = (src_w - 1) as usize;
                }
                if flipx {
                    tx = (src_w as usize - 1) - tx;
                }
                *slot = (sub_x + tx) as u8;
                sx_acc = sx_acc.wrapping_add(dx);
            }

            let dy = ((src_h as u32) << 16) / (sizey as u32);
            let mut sy_acc = ((y0 - ypos) as u32).wrapping_mul(dy);
            let x0_u = x0 as usize;

            for sy in y0..=y1 {
                let mut ty = (sy_acc >> 16) as usize;
                if ty >= src_h as usize {
                    ty = (src_h - 1) as usize;
                }
                if flipy {
                    ty = (src_h as usize - 1) - ty;
                }
                let src_row =
                    &self.gfx[tile_base + (sub_y + ty) * 32..tile_base + (sub_y + ty) * 32 + 32];
                let dst_row = sy as usize * stride + x0_u;
                let dest_slice = &mut dest[dst_row..dst_row + vis_w];
                let pri_slice = &mut pri_buf[dst_row..dst_row + vis_w];

                if use_shadow {
                    for x in 0..vis_w {
                        let pen = src_row[tx_lut[x] as usize];
                        if pen != 0xFF && pri >= pri_slice[x] {
                            if pen == 0xFE {
                                if (dest_slice[x] & 0x1000) != 0 {
                                    dest_slice[x] |= 0x0800;
                                } else {
                                    dest_slice[x] = 0x1FFF;
                                }
                            } else {
                                dest_slice[x] = col_base | u16::from(pen);
                            }
                            pri_slice[x] = pri;
                        }
                    }
                } else {
                    for x in 0..vis_w {
                        let pen = src_row[tx_lut[x] as usize];
                        if pen != 0xFF && pri >= pri_slice[x] {
                            dest_slice[x] = col_base | u16::from(pen);
                            pri_slice[x] = pri;
                        }
                    }
                }
                sy_acc = sy_acc.wrapping_add(dy);
            }
        }
    }

    /// Metal Hawk sprite renderer (128 sprites of 8 words each with zoom and transpose).
    fn draw_metlhawk(
        &self,
        dest: &mut [u16],
        pri_buf: &mut [u8],
        stride: usize,
        clip: ClipRect,
        pri: u8,
        flip_screen: bool,
    ) {
        if self.ram.len() < 128 * 8 {
            return;
        }
        let mut tx_lut = [0u16; 256];

        for i in 0..128 {
            let base = i * 8;
            let word0 = self.ram[base];
            let spr_pri = ((word0 >> 1) & 0x07) as u8;
            if spr_pri != pri {
                continue;
            }

            let word1 = self.ram[base + 1];
            let word2 = self.ram[base + 2];
            let word3 = self.ram[base + 3];
            let word4 = self.ram[base + 4];
            let word5 = self.ram[base + 5];
            let word6 = self.ram[base + 6];
            let word7 = self.ram[base + 7];

            let zoomy = word4 & 0x03FF;
            let zoomx = word5 & 0x03FF;
            if zoomx == 0 || zoomy == 0 {
                continue;
            }

            let height = (usize::from((word6 >> 4) & 0x07) + 1) * 32;
            let width = (usize::from(word6 & 0x07) + 1) * 32;
            let dst_w = ((width * usize::from(zoomx)) >> 8).min(256);
            let dst_h = (height * usize::from(zoomy)) >> 8;
            if dst_w == 0 || dst_h == 0 {
                continue;
            }

            let color = usize::from((word7 >> 4) & 0x0F);
            let col_base = (color << 8) as u16;
            let use_shadow = color == 0x0F;
            let flipx = ((word1 & 0x0001) != 0) ^ flip_screen;
            let flipy = ((word1 & 0x0002) != 0) ^ flip_screen;
            let swapped = (word1 & 0x0004) != 0;

            let mut ypos = i32::from(word2 as i16) - 0x40;
            let mut xpos = i32::from(word3 as i16) - 0x40;
            if flip_screen {
                xpos = S2_WIDTH as i32 - xpos - dst_w as i32;
                ypos = S2_HEIGHT as i32 - ypos - dst_h as i32;
            }

            let x0 = xpos.max(clip.min_x);
            let x1 = (xpos + dst_w as i32 - 1).min(clip.max_x);
            let y0 = ypos.max(clip.min_y);
            let y1 = (ypos + dst_h as i32 - 1).min(clip.max_y);
            if x0 > x1 || y0 > y1 {
                continue;
            }

            let vis_w = (x1 - x0 + 1) as usize;
            let dx = ((width as u32) << 16) / (dst_w as u32);
            let mut sx_acc = ((x0 - xpos) as u32).wrapping_mul(dx);
            for slot in tx_lut.iter_mut().take(vis_w) {
                let mut tx = ((sx_acc >> 16) as usize).min(width - 1);
                if flipx {
                    tx = (width - 1) - tx;
                }
                *slot = tx as u16;
                sx_acc = sx_acc.wrapping_add(dx);
            }

            let dy = ((height as u32) << 16) / (dst_h as u32);
            let mut sy_acc = ((y0 - ypos) as u32).wrapping_mul(dy);
            let base_code = usize::from(word0 >> 4);
            let cols = width / 32;
            let bank_rom =
                if swapped && !self.gfx_swapped.is_empty() { &self.gfx_swapped } else { &self.gfx };
            let x0_u = x0 as usize;

            for sy in y0..=y1 {
                let mut ty = ((sy_acc >> 16) as usize).min(height - 1);
                if flipy {
                    ty = (height - 1) - ty;
                }
                let tile_row = ty >> 5;
                let py = ty & 31;
                let dst_row = sy as usize * stride + x0_u;
                let dest_slice = &mut dest[dst_row..dst_row + vis_w];
                let pri_slice = &mut pri_buf[dst_row..dst_row + vis_w];

                for x in 0..vis_w {
                    let tx = usize::from(tx_lut[x]);
                    let tile_col = tx >> 5;
                    let px = tx & 31;
                    let code = (base_code + tile_row * cols + tile_col) % self.tile_count;
                    let pen = bank_rom[code * 1024 + py * 32 + px];
                    if pen != 0xFF && pri >= pri_slice[x] {
                        if use_shadow && pen == 0xFE {
                            dest_slice[x] |= 0x0800;
                        } else {
                            dest_slice[x] = col_base | u16::from(pen);
                        }
                        pri_slice[x] = pri;
                    }
                }
                sy_acc = sy_acc.wrapping_add(dy);
            }
        }
    }
}

impl Stateful for NamcoS2Sprites {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"S2SP", 1, |io, _| {
            self.ram.state(io);
        });
    }
}

/// Namco System 2 `C102` ROZ layer (256x256 tilemap of 8x8 8bpp tiles, 2048x2048 virtual space).
pub struct NamcoS2Roz {
    /// ROZ tilemap RAM (`0x10000` words = 128 KiB, 256x256 entries).
    pub ram: Vec<u16>,
    /// ROZ affine matrix and origin registers (`8` words at `0xCC0000..0xCC000F`).
    pub ctrl: [u16; 8],
    /// Raw 8x8x8bpp ROZ tile ROM (`s2roz` region, linear 64 bytes per tile).
    rom: Vec<u8>,
    /// Number of 8x8 tiles in `rom` (at least 1).
    tile_count: usize,
    /// Power-of-two tile mask when `tile_count` is a power of two.
    tile_mask: usize,
}

impl NamcoS2Roz {
    /// Creates a new `C102` ROZ controller from raw `s2roz` ROM bytes.
    #[must_use]
    pub fn new(rom: Vec<u8>) -> Self {
        let tile_count = (rom.len() / 64).max(1);
        let tile_mask = if tile_count.is_power_of_two() { tile_count - 1 } else { 0 };
        Self { ram: vec![0u16; 0x10000], ctrl: [0u16; 8], rom, tile_count, tile_mask }
    }

    /// Resets ROZ RAM and control registers.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.ctrl = [0; 8];
    }

    /// Reads one 16-bit word from ROZ RAM (`0xC80000..0xC9FFFF`).
    #[inline(always)]
    #[must_use]
    pub fn read_ram(&self, word_offset: usize) -> u16 {
        self.ram[word_offset & 0xFFFF]
    }

    /// Writes one 16-bit word to ROZ RAM (`0xC80000..0xC9FFFF`).
    #[inline(always)]
    pub fn write_ram(&mut self, word_offset: usize, data: u16, mask: u16) {
        let idx = word_offset & 0xFFFF;
        self.ram[idx] = (self.ram[idx] & !mask) | (data & mask);
    }

    /// Reads one 16-bit ROZ control register (`0..8`).
    #[inline(always)]
    #[must_use]
    pub fn read_ctrl(&self, reg: usize) -> u16 {
        self.ctrl[reg & 7]
    }

    /// Writes one 16-bit ROZ control register (`0..8`).
    #[inline(always)]
    pub fn write_ctrl(&mut self, reg: usize, data: u16, mask: u16) {
        let idx = reg & 7;
        self.ctrl[idx] = (self.ctrl[idx] & !mask) | (data & mask);
    }

    /// Draws the System 2 ROZ layer into `dest` / `pri_buf` clipped to `clip`.
    ///
    /// Uses MAME 0.289 `namcos2_roz.cpp` coordinate conventions:
    /// - `ctrl[0]` = `incxx`, `ctrl[1]` = `incxy`, `ctrl[2]` = `incyx`, `ctrl[3]` = `incyy` (signed 8.8)
    /// - `ctrl[4]` = `startx`, `ctrl[5]` = `starty` (signed 12.4)
    /// - `ctrl[7]` selects wrap/size mode (`0x4400` wrap 2048, `0x4488`/`0x44CC` clamp 2048, `0x44EE` clamp 256).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        dest: &mut [u16],
        pri_buf: &mut [u8],
        stride: usize,
        clip: ClipRect,
        color_bank: u8,
        pri: u8,
        flip_screen: bool,
    ) {
        if self.rom.is_empty() || clip.is_empty() {
            return;
        }
        let incxx_raw = i32::from(self.ctrl[0] as i16);
        let incxy_raw = i32::from(self.ctrl[1] as i16);
        let incyx_raw = i32::from(self.ctrl[2] as i16);
        let incyy_raw = i32::from(self.ctrl[3] as i16);
        if incxx_raw == 0 && incxy_raw == 0 && incyx_raw == 0 && incyy_raw == 0 {
            return;
        }

        let (size, wrap) = match self.ctrl[7] {
            0x4488 | 0x44CC => (2048u32, false),
            0x44EE => (256u32, false),
            _ => (2048u32, true),
        };
        let size_mask = size - 1;

        const XOFFSET: i32 = 38;
        const YOFFSET: i32 = 0;

        let startx = ((i32::from(self.ctrl[4] as i16) << 4)
            .wrapping_add(XOFFSET.wrapping_mul(incxx_raw))
            .wrapping_add(YOFFSET.wrapping_mul(incyx_raw)))
            << 8;
        let starty = ((i32::from(self.ctrl[5] as i16) << 4)
            .wrapping_add(XOFFSET.wrapping_mul(incxy_raw))
            .wrapping_add(YOFFSET.wrapping_mul(incyy_raw)))
            << 8;
        let incxx = incxx_raw << 8;
        let incxy = incxy_raw << 8;
        let incyx = incyx_raw << 8;
        let incyy = incyy_raw << 8;

        let col_base = (u16::from(color_bank & 0x0F)) << 8;
        let tile_mask = self.tile_mask;
        let tile_count = self.tile_count;
        let x0 = clip.min_x;
        let x1 = clip.max_x;
        let y0 = clip.min_y;
        let y1 = clip.max_y;

        // 1:1 unrotated wrapping fast path (common on title/status screens).
        if wrap
            && !flip_screen
            && incxy == 0
            && incyx == 0
            && incxx == 0x1_0000
            && incyy == 0x1_0000
        {
            let base_tx = (startx >> 16).wrapping_add(x0);
            let base_ty = (starty >> 16).wrapping_add(y0);
            let vis_w = (x1 - x0 + 1) as usize;
            let x0_u = x0 as usize;

            for (row_off, sy) in (y0..=y1).enumerate() {
                let ty = (base_ty.wrapping_add(row_off as i32) as u32) & size_mask;
                let map_row = ((ty >> 3) as usize) << 8;
                let py_off = ((ty & 7) as usize) << 3;
                let dst_row = sy as usize * stride + x0_u;
                let dest_slice = &mut dest[dst_row..dst_row + vis_w];
                let pri_slice = &mut pri_buf[dst_row..dst_row + vis_w];

                let mut last_cell = usize::MAX;
                let mut tile_off = 0usize;
                for x in 0..vis_w {
                    let tx = (base_tx.wrapping_add(x as i32) as u32) & size_mask;
                    let cell = map_row | ((tx >> 3) as usize);
                    if cell != last_cell {
                        last_cell = cell;
                        let raw_code = usize::from(self.ram[cell]);
                        let code = if tile_mask != 0 {
                            raw_code & tile_mask
                        } else {
                            raw_code % tile_count
                        };
                        tile_off = (code << 6) | py_off;
                    }
                    let pen = self.rom[tile_off | ((tx & 7) as usize)];
                    if pen != 0xFF && pri >= pri_slice[x] {
                        dest_slice[x] = col_base | u16::from(pen);
                        pri_slice[x] = pri;
                    }
                }
            }
            return;
        }

        // General affine rotation/zoom scanline loop with active-cell cache.
        let vis_w = (x1 - x0 + 1) as usize;
        let x0_u = x0 as usize;
        for sy in y0..=y1 {
            let eff_y = if flip_screen { S2_HEIGHT as i32 - 1 - sy } else { sy };
            let eff_x0 = if flip_screen { S2_WIDTH as i32 - 1 - x0 } else { x0 };
            let step_x = if flip_screen { -incxx } else { incxx };
            let step_y = if flip_screen { -incxy } else { incxy };

            let mut cur_x = startx
                .wrapping_add(eff_y.wrapping_mul(incyx))
                .wrapping_add(eff_x0.wrapping_mul(incxx));
            let mut cur_y = starty
                .wrapping_add(eff_y.wrapping_mul(incyy))
                .wrapping_add(eff_x0.wrapping_mul(incxy));

            let dst_row = sy as usize * stride + x0_u;
            let dest_slice = &mut dest[dst_row..dst_row + vis_w];
            let pri_slice = &mut pri_buf[dst_row..dst_row + vis_w];

            let mut last_cell = usize::MAX;
            let mut tile_base = 0usize;

            for x in 0..vis_w {
                let mut tx = (cur_x >> 16) as u32;
                let mut ty = (cur_y >> 16) as u32;
                if wrap {
                    tx &= size_mask;
                    ty &= size_mask;
                } else if tx >= size || ty >= size {
                    cur_x = cur_x.wrapping_add(step_x);
                    cur_y = cur_y.wrapping_add(step_y);
                    continue;
                }
                let cell = (((ty >> 3) as usize) << 8) | ((tx >> 3) as usize);
                if cell != last_cell {
                    last_cell = cell;
                    let raw_code = usize::from(self.ram[cell]);
                    let code =
                        if tile_mask != 0 { raw_code & tile_mask } else { raw_code % tile_count };
                    tile_base = code << 6;
                }
                let pen = self.rom[tile_base | (((ty & 7) as usize) << 3) | ((tx & 7) as usize)];
                if pen != 0xFF && pri >= pri_slice[x] {
                    dest_slice[x] = col_base | u16::from(pen);
                    pri_slice[x] = pri;
                }
                cur_x = cur_x.wrapping_add(step_x);
                cur_y = cur_y.wrapping_add(step_y);
            }
        }
    }
}

impl Stateful for NamcoS2Roz {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"S2RZ", 1, |io, _| {
            self.ram.state(io);
            self.ctrl.state(io);
        });
    }
}

/// Namco `C139` Serial Interface Controller stub (16 KiB shared RAM + status register).
pub struct NamcoC139Sci {
    /// 16 KiB shared serial comms RAM (`0x480000..0x483FFF`, 8192 words).
    pub ram: Vec<u16>,
}

impl Default for NamcoC139Sci {
    fn default() -> Self {
        Self::new()
    }
}

impl NamcoC139Sci {
    /// Creates a cleared C139 serial interface stub.
    #[must_use]
    pub fn new() -> Self {
        Self { ram: vec![0u16; 0x2000] }
    }

    /// Resets serial RAM to zero.
    pub fn reset(&mut self) {
        self.ram.fill(0);
    }

    /// Reads a word from C139 shared RAM (`0x480000..0x483FFF`).
    #[inline(always)]
    #[must_use]
    pub fn read_ram(&self, word_offset: usize) -> u16 {
        self.ram[word_offset & 0x1FFF]
    }

    /// Writes a word to C139 shared RAM (`0x480000..0x483FFF`).
    #[inline(always)]
    pub fn write_ram(&mut self, word_offset: usize, data: u16, mask: u16) {
        let idx = word_offset & 0x1FFF;
        self.ram[idx] = (self.ram[idx] & !mask) | (data & mask);
    }

    /// Reads C139 control register (`0x4A0000..0x4A000F`). Offset 0 returns status `4`.
    #[inline(always)]
    #[must_use]
    pub const fn read_reg(&self, reg: usize) -> u16 {
        if (reg & 7) == 0 { 4 } else { 0 }
    }
}

impl Stateful for NamcoC139Sci {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"C139", 1, |io, _| {
            self.ram.state(io);
        });
    }
}

/// Input control profile for Namco System 2 games.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S2InputProfile {
    /// Standard 2-player 8-way joystick + 3 buttons.
    Standard,
    /// Kyuukai Douchuuki (DIP bit 5 low for proper C140 sound output).
    Kyukaidk,
    /// Assault / Assault Plus twin-stick tank controls (right stick in `DI0` + `MCUH`).
    Assault,
    /// Final Lap 1/2/3 steering wheel (`AN5`), brake (`AN6`), gas (`AN7`), shift toggle (`MCUH` bit 5).
    FinalLap,
    /// Four Trax steering wheel (`AN5`), brake (`AN6`), gas (`AN7`), gear shift (`MCUH` bit 5).
    FourTrax,
    /// Dirt Fox steering wheel (`AN5`), brake (`AN6`), gas (`AN7`), gear up/down (`MCUB`).
    DirtFox,
    /// Suzuka 8 Hours 1/2 handlebar lean (`AN5`), brake (`AN6`), throttle (`AN7`).
    Suzuka,
    /// Metal Hawk 3-axis analog flight stick (`AN5` Y, `AN6` X, `AN7` altitude lever) + 2 buttons.
    MetalHawk,
    /// Steel Gunner 1/2 dual light guns (`AN4`/`AN5` X, `AN6`/`AN7` Y) + trigger/missile buttons.
    SteelGunner,
    /// Golly! Ghost! dual reversed light guns (`AN0`..`AN3`) + triggers + diorama outputs.
    GollyGhost,
    /// Bubble Trouble dual light guns (`AN0`..`AN3`) + triggers + diorama outputs.
    BubbleTrouble,
    /// Lucky & Wild hybrid driving (`AN5`..`AN7`) + dual light guns (`AN1`..`AN4`) + triggers.
    LuckyWild,
}

/// Clean-room built-in Namco `C65` / `C68` I/O MCU High-Level Emulation (HLE).
///
/// Replaces the Hitachi HD63705Z0 (`C65`) and Mitsubishi M37450 (`C68`) I/O MCUs
/// without requiring any `namcoc65` (`sys2mcpu.bin`) or `namcoc68` (`c68.bin`) BIOS ROM.
/// Services the shared 2 KiB Dual-Port RAM (`0x000..0x0FF`, leaving `0x100..0x7FF`
/// exclusively for 68000 <-> 6809 sound communication).
pub struct NamcoC65C68Hle {
    /// Game-specific input layout profile.
    pub profile: S2InputProfile,
    /// Whether this PCB uses the newer C68 MCU (for documentation/status parity).
    pub is_c68: bool,
    /// DIP switch register (`DSW`, active-low bits; bit 7 = test mode).
    pub dsw: u8,
    /// Current latched gear-shift toggle for driving games (`false` = Low, `true` = High).
    pub gear_high: bool,
    /// Previous gear button state for edge-triggered toggle.
    prev_gear_btn: bool,
    /// Previous P1/P2 switch state for edge detection.
    prev_p1: u8,
    prev_p2: u8,
    /// Previous coin/service byte (`0x02`), for the edges posted at `0x05`.
    prev_sys: u8,
    /// Accumulated coin/credit counters managed by the I/O MCU.
    pub credits: u8,
    /// Frame heartbeat counter incremented every scanline-200 MCU tick.
    pub tick_counter: u8,
    /// Persistent smooth steering / crosshair / flight-stick positions (`0x00..=0xFF`).
    pub analog: [u8; 8],
    /// Cabinet output latches written by 68000 at DPRAM `0x60..0x65` (Golly Ghost / Bubble Trouble).
    pub out_diorama: [bool; 6],
    /// Gun recoil solenoid latches (`[p1, p2]`).
    pub out_recoil: [bool; 2],
    /// 7-segment display digits (8 digits from DPRAM `0x62..0x65`).
    pub out_digits: [u8; 8],
    /// Service ticks left before the MCU posts its ready byte after a reset release.
    boot_ticks: u8,
    /// Coins counted and not yet taken by the 68000 (`[coin 1, coin 2]`), posted at `0x19`/`0x1B`.
    coin_count: [u8; 2],
}

impl NamcoC65C68Hle {
    /// Creates a freshly reset C65/C68 I/O MCU HLE for the given input profile.
    #[must_use]
    pub fn new(profile: S2InputProfile, is_c68: bool) -> Self {
        let dsw = match profile {
            S2InputProfile::Kyukaidk => 0xDF, // Bit 5 low required for C140 output
            _ => 0xFF,
        };
        let mut hle = Self {
            profile,
            is_c68,
            dsw,
            gear_high: false,
            prev_gear_btn: false,
            prev_p1: 0,
            prev_p2: 0,
            prev_sys: 0,
            credits: 0,
            tick_counter: 0,
            analog: [0x80; 8],
            out_diorama: [false; 6],
            out_recoil: [false; 2],
            out_digits: [0; 8],
            boot_ticks: 0,
            coin_count: [0; 2],
        };
        hle.reset_analog_defaults();
        hle
    }

    /// Resets transient MCU state while preserving DIP switch configuration.
    pub fn reset(&mut self) {
        self.gear_high = false;
        self.prev_gear_btn = false;
        self.prev_p1 = 0;
        self.prev_p2 = 0;
        self.prev_sys = 0;
        self.credits = 0;
        self.tick_counter = 0;
        self.out_diorama = [false; 6];
        self.out_recoil = [false; 2];
        self.out_digits = [0; 8];
        self.boot_ticks = 0;
        self.coin_count = [0; 2];
        self.reset_analog_defaults();
    }

    fn reset_analog_defaults(&mut self) {
        self.analog = [0xFF; 8];
        match self.profile {
            S2InputProfile::FinalLap
            | S2InputProfile::FourTrax
            | S2InputProfile::DirtFox
            | S2InputProfile::Suzuka => {
                self.analog[5] = 0x80; // Steering centered
                self.analog[6] = 0x00; // Brake released
                self.analog[7] = 0x00; // Gas released
            }
            S2InputProfile::MetalHawk => {
                self.analog[5] = 0x80;
                self.analog[6] = 0x80;
                self.analog[7] = 0x80;
            }
            S2InputProfile::SteelGunner => {
                self.analog[4] = 0x80;
                self.analog[5] = 0x80;
                self.analog[6] = 0x80;
                self.analog[7] = 0x80;
            }
            S2InputProfile::GollyGhost | S2InputProfile::BubbleTrouble => {
                self.analog[0] = 0x80;
                self.analog[1] = 0x80;
                self.analog[2] = 0x80;
                self.analog[3] = 0x80;
            }
            S2InputProfile::LuckyWild => {
                self.analog[1] = 0x80;
                self.analog[2] = 0x80;
                self.analog[3] = 0x80;
                self.analog[4] = 0x80;
                self.analog[5] = 0x80;
                self.analog[6] = 0x00;
                self.analog[7] = 0x00;
            }
            S2InputProfile::Standard | S2InputProfile::Kyukaidk | S2InputProfile::Assault => {}
        }
    }

    /// Initializes the MCU region of DPRAM (`0x000..0x0FF`) when sub-CPU reset is released.
    ///
    /// The ready byte (`0xA6` at `0x3A`) reads `0x00` until the MCU has run its start-up:
    /// Final Lap's 68000 waits for `0x3A` to clear after the reset and only then for `0xA6`,
    /// and reports "I/O CPU RESET ERROR" when the byte never clears.
    pub fn on_reset_release(&mut self, dpram: &mut [u8; 0x800]) {
        self.reset();
        dpram[0x00..0x100].fill(0);
        dpram[0x08..0x10].copy_from_slice(&self.analog);
        self.boot_ticks = 1;
    }

    /// Observes a 68000 write into DPRAM (`offset < 0x800`) to capture cabinet outputs and commands.
    pub fn observe_dpram_write(&mut self, offset: usize, data: u8) {
        if matches!(self.profile, S2InputProfile::GollyGhost | S2InputProfile::BubbleTrouble) {
            match offset {
                0x60 => {
                    let on = (data & 0x80) != 0;
                    for (i, slot) in self.out_diorama.iter_mut().enumerate().take(5) {
                        *slot = on && ((data >> i) & 1) != 0;
                    }
                    self.out_diorama[5] = on;
                    self.out_recoil[0] = on && (data & 0x20) != 0;
                    self.out_recoil[1] = on && (data & 0x40) != 0;
                }
                0x62..=0x65 => {
                    const LS48_MAP: [u8; 16] = [
                        0x3F, 0x06, 0x5B, 0x4F, 0x66, 0x6D, 0x7C, 0x07, 0x7F, 0x67, 0x58, 0x4C,
                        0x62, 0x69, 0x78, 0x00,
                    ];
                    let group = (offset - 0x62) * 2;
                    self.out_digits[group] = LS48_MAP[usize::from((data >> 4) & 0x0F)];
                    self.out_digits[group + 1] = LS48_MAP[usize::from(data & 0x0F)];
                }
                _ => {}
            }
        }
    }

    /// Runs one scanline-200 I/O MCU service tick, refreshing DPRAM (`0x000..0x0FF`)
    /// from the current player inputs.
    pub fn tick_frame(&mut self, input: &FrameInput, dpram: &mut [u8; 0x800]) {
        if self.boot_ticks > 0 {
            self.boot_ticks -= 1;
            return;
        }
        self.tick_counter = self.tick_counter.wrapping_add(1);

        let p1_pad = input.pads[0];
        let p2_pad = input.pads[1];
        let p1_axes = input.axes[0]; // [left_x, left_y, right_x, right_y], right > 0, up > 0
        let p2_axes = input.axes[1];
        let p1_trig = input.triggers[0]; // [L2, R2]
        let ptr = input.pointer;

        let mut p1_bits = 0u8;
        let mut p2_bits = 0u8;
        let mut dial0 = 0xFFu8;

        // Map signed axis (-32767..=32767) into 0x01..=0xFF centered at 0x80.
        let axis_to_u8 = |v: i16| -> u8 {
            let scaled = (i32::from(v) + 32768) >> 8;
            scaled.clamp(1, 255) as u8
        };

        // Map normalized pointer (0.0..=1.0), analog stick, or digital buttons to 0x00..=0xFF.
        let aim_axis = |cur: u8,
                        use_ptr: bool,
                        ptr_norm: f32,
                        stick_axis: i16,
                        dec_btn: bool,
                        inc_btn: bool,
                        reverse: bool|
         -> u8 {
            let raw = if use_ptr {
                (ptr_norm.clamp(0.0, 1.0) * 255.0).round() as u8
            } else if stick_axis.abs() > 2048 {
                let delta = i32::from(stick_axis) / 4096;
                (i32::from(cur) + delta).clamp(0, 255) as u8
            } else {
                let delta = i32::from(inc_btn) * 6 - i32::from(dec_btn) * 6;
                (i32::from(cur) + delta).clamp(0, 255) as u8
            };
            if reverse { 255 - raw } else { raw }
        };

        match self.profile {
            S2InputProfile::Standard | S2InputProfile::Kyukaidk => {
                p1_bits = pack_std_player(p1_pad);
                p2_bits = pack_std_player(p2_pad);
            }
            S2InputProfile::Assault => {
                // Twin-stick tank controls:
                // Left stick (D-pad / left analog) -> P1 Up/Down/Left/Right
                // Right stick (Button2/3/4/5 or right analog X/Y, up > 0) -> Right track U/D/L/R
                // Fire -> Button 1 or R2
                let lx_left = p1_pad.has(ArcadePad::LEFT) || p1_axes[0] < -8192;
                let lx_right = p1_pad.has(ArcadePad::RIGHT) || p1_axes[0] > 8192;
                let ly_up = p1_pad.has(ArcadePad::UP) || p1_axes[1] > 8192;
                let ly_down = p1_pad.has(ArcadePad::DOWN) || p1_axes[1] < -8192;

                let rx_left = p1_pad.has(ArcadePad::BTN4) || p1_axes[2] < -8192;
                let rx_right = p1_pad.has(ArcadePad::BTN5) || p1_axes[2] > 8192;
                let ry_up = p1_pad.has(ArcadePad::BTN2) || p1_axes[3] > 8192;
                let ry_down = p1_pad.has(ArcadePad::BTN3) || p1_axes[3] < -8192;

                if p1_pad.has(ArcadePad::START) {
                    p1_bits |= 0x80;
                }
                if ry_down {
                    p1_bits |= 0x40;
                }
                if ry_up {
                    p1_bits |= 0x20;
                }
                if p1_pad.has(ArcadePad::BTN1) || p1_trig[1] > 64 {
                    p1_bits |= 0x10;
                }
                if ly_up {
                    p1_bits |= 0x08;
                }
                if ly_down {
                    p1_bits |= 0x04;
                }
                if lx_left {
                    p1_bits |= 0x02;
                }
                if lx_right {
                    p1_bits |= 0x01;
                }

                // Active-low DI0 bits: bit 1 = P1 R-Right, bit 3 = P1 R-Left.
                if rx_right {
                    dial0 &= !0x02;
                }
                if rx_left {
                    dial0 &= !0x08;
                }

                p2_bits = pack_std_player(p2_pad);
            }
            S2InputProfile::FinalLap | S2InputProfile::FourTrax | S2InputProfile::Suzuka => {
                if p1_pad.has(ArcadePad::START) {
                    p1_bits |= 0x80;
                }
                if p2_pad.has(ArcadePad::START) {
                    p2_bits |= 0x80;
                }
                // Toggle gear on rising edge of BTN3, or direct High/Low on UP/DOWN.
                let gear_btn = p1_pad.has(ArcadePad::BTN3);
                if gear_btn && !self.prev_gear_btn {
                    self.gear_high = !self.gear_high;
                }
                if p1_pad.has(ArcadePad::UP) {
                    self.gear_high = true;
                } else if p1_pad.has(ArcadePad::DOWN) {
                    self.gear_high = false;
                }
                self.prev_gear_btn = gear_btn;
                if self.gear_high {
                    p1_bits |= 0x10;
                }

                // Steering on AN5 (left analog X or Left/Right with smooth self-centering).
                self.analog[5] = if p1_axes[0].abs() > 2048 {
                    axis_to_u8(p1_axes[0])
                } else if p1_pad.has(ArcadePad::LEFT) {
                    self.analog[5].saturating_sub(14).max(0x01)
                } else if p1_pad.has(ArcadePad::RIGHT) {
                    self.analog[5].saturating_add(14)
                } else if self.analog[5] < 0x80 {
                    (self.analog[5] + 10).min(0x80)
                } else if self.analog[5] > 0x80 {
                    (self.analog[5] - 10).max(0x80)
                } else {
                    0x80
                };

                // Brake on AN6 (0x00..=0x40 via L2 trigger or BTN2).
                // Gas on AN7 (0x00..=0x80 via R2 trigger or BTN1).
                self.analog[6] = if p1_trig[0] > 8 {
                    (u16::from(p1_trig[0]) * 0x40 / 255) as u8
                } else if p1_pad.has(ArcadePad::BTN2) {
                    (self.analog[6] + 0x10).min(0x40)
                } else {
                    self.analog[6].saturating_sub(0x10)
                };
                self.analog[7] = if p1_trig[1] > 8 {
                    (u16::from(p1_trig[1]) * 0x80 / 255) as u8
                } else if p1_pad.has(ArcadePad::BTN1) {
                    (self.analog[7] + 0x18).min(0x80)
                } else {
                    self.analog[7].saturating_sub(0x18)
                };
            }
            S2InputProfile::DirtFox => {
                if p1_pad.has(ArcadePad::UP) || p1_pad.has(ArcadePad::BTN3) {
                    p1_bits |= 0x08;
                }
                if p1_pad.has(ArcadePad::DOWN) || p1_pad.has(ArcadePad::BTN4) {
                    p1_bits |= 0x80;
                }
                self.analog[5] = if p1_axes[0].abs() > 2048 {
                    axis_to_u8(p1_axes[0])
                } else if p1_pad.has(ArcadePad::LEFT) {
                    self.analog[5].saturating_sub(12).max(0x01)
                } else if p1_pad.has(ArcadePad::RIGHT) {
                    self.analog[5].saturating_add(12)
                } else if self.analog[5] < 0x80 {
                    (self.analog[5] + 8).min(0x80)
                } else if self.analog[5] > 0x80 {
                    (self.analog[5] - 8).max(0x80)
                } else {
                    0x80
                };
                self.analog[6] = if p1_trig[0] > 8 {
                    (u16::from(p1_trig[0]) * 0x40 / 255) as u8
                } else if p1_pad.has(ArcadePad::BTN2) {
                    0x40
                } else {
                    0x00
                };
                self.analog[7] = if p1_trig[1] > 8 {
                    (u16::from(p1_trig[1]) * 0x80 / 255) as u8
                } else if p1_pad.has(ArcadePad::BTN1) {
                    0x80
                } else {
                    0x00
                };
            }
            S2InputProfile::MetalHawk => {
                if p1_pad.has(ArcadePad::START) {
                    p1_bits |= 0x80;
                }
                if p1_pad.has(ArcadePad::BTN1) || p1_trig[1] > 64 {
                    p1_bits |= 0x10;
                }
                if p1_pad.has(ArcadePad::BTN2) || p1_trig[0] > 64 {
                    p1_bits |= 0x01;
                }
                // AN5 = Stick Y (up is lower), AN6 = Stick X, AN7 = Altitude Lever (0x20..=0xE0).
                let sy = if p1_axes[1].abs() > 2048 {
                    axis_to_u8(p1_axes[1].saturating_neg())
                } else if p1_pad.has(ArcadePad::UP) {
                    0x20
                } else if p1_pad.has(ArcadePad::DOWN) {
                    0xE0
                } else {
                    0x80
                };
                let sx = if p1_axes[0].abs() > 2048 {
                    axis_to_u8(p1_axes[0])
                } else if p1_pad.has(ArcadePad::LEFT) {
                    0x20
                } else if p1_pad.has(ArcadePad::RIGHT) {
                    0xE0
                } else {
                    0x80
                };
                let sz = if p1_axes[3].abs() > 2048 {
                    axis_to_u8(p1_axes[3].saturating_neg())
                } else if p1_pad.has(ArcadePad::BTN3) {
                    0x20
                } else if p1_pad.has(ArcadePad::BTN4) {
                    0xE0
                } else {
                    0x80
                };
                self.analog[5] = sy.clamp(0x20, 0xE0);
                self.analog[6] = sx.clamp(0x20, 0xE0);
                self.analog[7] = sz.clamp(0x20, 0xE0);
            }
            S2InputProfile::SteelGunner => {
                if p1_pad.has(ArcadePad::START) {
                    p1_bits |= 0x80;
                }
                if p1_pad.has(ArcadePad::BTN1) || ptr.left || p1_trig[1] > 64 {
                    p1_bits |= 0x10;
                }
                if p1_pad.has(ArcadePad::BTN2) || ptr.right || p1_trig[0] > 64 {
                    p1_bits |= 0x20;
                }
                if p2_pad.has(ArcadePad::START) {
                    p2_bits |= 0x80;
                }
                if p2_pad.has(ArcadePad::BTN1) {
                    p2_bits |= 0x10;
                }
                if p2_pad.has(ArcadePad::BTN2) {
                    p2_bits |= 0x20;
                }

                // AN4 = P1 X, AN5 = P2 X, AN6 = P1 Y, AN7 = P2 Y
                self.analog[4] = aim_axis(
                    self.analog[4],
                    ptr.on_screen,
                    ptr.x,
                    p1_axes[0],
                    p1_pad.has(ArcadePad::LEFT),
                    p1_pad.has(ArcadePad::RIGHT),
                    false,
                );
                self.analog[6] = aim_axis(
                    self.analog[6],
                    ptr.on_screen,
                    ptr.y,
                    p1_axes[1].saturating_neg(),
                    p1_pad.has(ArcadePad::UP),
                    p1_pad.has(ArcadePad::DOWN),
                    false,
                );
                self.analog[5] = aim_axis(
                    self.analog[5],
                    false,
                    0.5,
                    p2_axes[0],
                    p2_pad.has(ArcadePad::LEFT),
                    p2_pad.has(ArcadePad::RIGHT),
                    false,
                );
                self.analog[7] = aim_axis(
                    self.analog[7],
                    false,
                    0.5,
                    p2_axes[1].saturating_neg(),
                    p2_pad.has(ArcadePad::UP),
                    p2_pad.has(ArcadePad::DOWN),
                    false,
                );
            }
            S2InputProfile::GollyGhost | S2InputProfile::BubbleTrouble => {
                let reverse = self.profile == S2InputProfile::GollyGhost;
                if p1_pad.has(ArcadePad::START) {
                    p1_bits |= 0x80;
                }
                if p1_pad.has(ArcadePad::BTN1) || ptr.left || p1_trig[1] > 64 {
                    p1_bits |= 0x08;
                }
                if p2_pad.has(ArcadePad::START) {
                    p2_bits |= 0x80;
                }
                if p2_pad.has(ArcadePad::BTN1) {
                    p2_bits |= 0x08;
                }

                self.analog[0] = aim_axis(
                    self.analog[0],
                    ptr.on_screen,
                    ptr.x,
                    p1_axes[0],
                    p1_pad.has(ArcadePad::LEFT),
                    p1_pad.has(ArcadePad::RIGHT),
                    reverse,
                );
                self.analog[1] = aim_axis(
                    self.analog[1],
                    ptr.on_screen,
                    ptr.y,
                    p1_axes[1].saturating_neg(),
                    p1_pad.has(ArcadePad::UP),
                    p1_pad.has(ArcadePad::DOWN),
                    reverse,
                );
                self.analog[2] = aim_axis(
                    self.analog[2],
                    false,
                    0.5,
                    p2_axes[0],
                    p2_pad.has(ArcadePad::LEFT),
                    p2_pad.has(ArcadePad::RIGHT),
                    reverse,
                );
                self.analog[3] = aim_axis(
                    self.analog[3],
                    false,
                    0.5,
                    p2_axes[1].saturating_neg(),
                    p2_pad.has(ArcadePad::UP),
                    p2_pad.has(ArcadePad::DOWN),
                    reverse,
                );
            }
            S2InputProfile::LuckyWild => {
                if p1_pad.has(ArcadePad::START) {
                    p1_bits |= 0x80;
                }
                if p1_pad.has(ArcadePad::BTN1) || ptr.left {
                    p1_bits |= 0x10;
                }
                if p2_pad.has(ArcadePad::START) {
                    p2_bits |= 0x80;
                }
                if p2_pad.has(ArcadePad::BTN1) {
                    p2_bits |= 0x10;
                }

                // Driving on left stick / D-pad (AN5 wheel, AN6 brake, AN7 gas).
                self.analog[5] = if p1_axes[0].abs() > 2048 {
                    axis_to_u8(p1_axes[0])
                } else if p1_pad.has(ArcadePad::LEFT) {
                    self.analog[5].saturating_sub(14).max(0x01)
                } else if p1_pad.has(ArcadePad::RIGHT) {
                    self.analog[5].saturating_add(14)
                } else if self.analog[5] < 0x80 {
                    (self.analog[5] + 10).min(0x80)
                } else if self.analog[5] > 0x80 {
                    (self.analog[5] - 10).max(0x80)
                } else {
                    0x80
                };
                self.analog[6] = if p1_trig[0] > 8 {
                    (u16::from(p1_trig[0]) * 0x40 / 255) as u8
                } else if p1_pad.has(ArcadePad::BTN3) {
                    0x40
                } else {
                    0x00
                };
                self.analog[7] = if p1_trig[1] > 8 {
                    (u16::from(p1_trig[1]) * 0x80 / 255) as u8
                } else if p1_pad.has(ArcadePad::BTN2) {
                    0x80
                } else {
                    0x00
                };

                // P1 gun aim on pointer or right stick (AN4 X, AN2 Y); P2 gun on P2 stick (AN3 X, AN1 Y).
                self.analog[4] =
                    aim_axis(self.analog[4], ptr.on_screen, ptr.x, p1_axes[2], false, false, false);
                self.analog[2] = aim_axis(
                    self.analog[2],
                    ptr.on_screen,
                    ptr.y,
                    p1_axes[3].saturating_neg(),
                    false,
                    false,
                    false,
                );
                self.analog[3] = aim_axis(
                    self.analog[3],
                    false,
                    0.5,
                    p2_axes[0],
                    p2_pad.has(ArcadePad::LEFT),
                    p2_pad.has(ArcadePad::RIGHT),
                    false,
                );
                self.analog[1] = aim_axis(
                    self.analog[1],
                    false,
                    0.5,
                    p2_axes[1].saturating_neg(),
                    p2_pad.has(ArcadePad::UP),
                    p2_pad.has(ArcadePad::DOWN),
                    false,
                );
            }
        }

        if p1_pad.has(ArcadePad::TEST) {
            self.dsw &= !0x80;
        } else {
            self.dsw |= 0x80;
        }

        // Coin and service switches as port C shifted down one bit: 6 Service, 4 Coin 1,
        // 3 Coin 2. A coin counts when its switch opens again, as MAME 0.289 shows: the count
        // and its bit in 0x05 appear on the tick after release; service shows in 0x05 on press.
        let mut sys_bits = 0u8;
        if p1_pad.has(ArcadePad::SERVICE) || input.service_active {
            sys_bits |= 0x40;
        }
        if p1_pad.has(ArcadePad::COIN) {
            sys_bits |= 0x10;
        }
        if p2_pad.has(ArcadePad::COIN) {
            sys_bits |= 0x08;
        }
        let coin_released = self.prev_sys & !sys_bits & 0x18;
        let sys_edge = (sys_bits & !self.prev_sys & 0x60) | coin_released;
        self.prev_sys = sys_bits;

        let p1_edge = p1_bits & !self.prev_p1;
        let p2_edge = p2_bits & !self.prev_p2;
        for (i, (bit, pulse)) in [(0x10u8, 0x46usize), (0x08, 0x47)].into_iter().enumerate() {
            if coin_released & bit != 0 {
                self.credits = self.credits.saturating_add(1).min(99);
                dpram[pulse] = dpram[pulse].saturating_add(1);
                self.coin_count[i] = self.coin_count[i].saturating_add(1);
            }
        }
        // Coin counts at 0x19/0x1B: the 68000 writes the number it took to 0x16/0x17 and waits
        // for the MCU to clear that byte (Four Trax, Suzuka 8 Hours, Lucky & Wild, Bubble Trouble).
        for (i, (ack, count)) in [(0x16, 0x19), (0x17, 0x1B)].into_iter().enumerate() {
            if dpram[ack] != 0 {
                self.coin_count[i] = self.coin_count[i].saturating_sub(dpram[ack]);
                dpram[ack] = 0;
            }
            dpram[count] = self.coin_count[i];
        }

        self.prev_p1 = p1_bits;
        self.prev_p2 = p2_bits;

        // Compute digital threshold byte (Port D) from analog channels.
        let mut port_d = 0u8;
        for (i, &val) in self.analog.iter().enumerate() {
            if val > 0x7F {
                port_d |= 1 << i;
            }
        }

        // Populate DPRAM C65/C68 I/O region (0x00..0x4F) without touching 6809 area (0x100..0x7FF).
        // From System 2 68000 game code and the DPRAM bytes MAME 0.289 shows for each switch:
        // - 0x00/0x01: P1/P2 held switches (7 Start, 6..4 Btn3..1, 3 Up, 2 Down, 1 Left, 0 Right);
        // - 0x02: held coin and service switches, port C shifted down one bit (6 Service,
        //   5 second service button, 4 and 3 coins);
        // - 0x03/0x04: P1/P2 switches newly pressed this tick;
        // - 0x05: service switches of 0x02 newly pressed and coins released this tick;
        // - 0x19/0x1B and 0x46/0x47: coin 1 / coin 2 counts (see above);
        // - 0x13: DIP switches, active high (bit 7 = test mode); 0x14/0x15 its high/low nibble;
        // - 0x08..0x0F: 8-channel A/D converter results (AN0..AN7);
        // - 0x10..0x11: dial/paddle counters;
        // - 0x3A = 0xA6, 0x3B = 0x00: MCU ready signature checked by Master 68K & Sound 6809;
        // - 0x43: nonzero once the MCU has posted inputs; Cosmo Gang's VBLANK handler and Super
        //   World Stadium's main loop wait for it and never write it;
        // - 0x44: set to 1 every tick; games clear it and count the ticks they see (MAME 0.289
        //   shows 1 there at each frame end);
        // - 0x46/0x47: also cleared by the 68000 when it takes them;
        // - 0x48: MCU command byte cleared to 0 upon acknowledgement.
        dpram[0x00] = p1_bits;
        dpram[0x01] = p2_bits;
        dpram[0x02] = sys_bits;
        dpram[0x03] = p1_edge;
        dpram[0x04] = p2_edge;
        dpram[0x05] = sys_edge;
        dpram[0x13] = !self.dsw;
        dpram[0x14] = !self.dsw >> 4;
        dpram[0x15] = !self.dsw & 0x0F;
        dpram[0x07] = port_d;
        dpram[0x08..0x10].copy_from_slice(&self.analog);
        dpram[0x10] = dial0;
        dpram[0x3A] = 0xA6;
        dpram[0x3B] = 0x00;
        dpram[0x43] = 0x01;
        dpram[0x44] = 0x01;
        if dpram[0x48] != 0 {
            dpram[0x48] = 0x00;
        }
    }
}

/// Packs standard System 2 player buttons into the C65/C68 8-bit player format:
/// bit 7=Start, 6=Btn3, 5=Btn2, 4=Btn1, 3=Up, 2=Down, 1=Left, 0=Right.
#[inline]
const fn pack_std_player(pad: ArcadePad) -> u8 {
    let mut out = 0u8;
    if pad.has(ArcadePad::START) {
        out |= 0x80;
    }
    if pad.has(ArcadePad::BTN3) {
        out |= 0x40;
    }
    if pad.has(ArcadePad::BTN2) {
        out |= 0x20;
    }
    if pad.has(ArcadePad::BTN1) {
        out |= 0x10;
    }
    if pad.has(ArcadePad::UP) {
        out |= 0x08;
    }
    if pad.has(ArcadePad::DOWN) {
        out |= 0x04;
    }
    if pad.has(ArcadePad::LEFT) {
        out |= 0x02;
    }
    if pad.has(ArcadePad::RIGHT) {
        out |= 0x01;
    }
    out
}

impl Stateful for NamcoC65C68Hle {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"C65H", 2, |io, ver| {
            self.dsw.state(io);
            self.gear_high.state(io);
            self.prev_gear_btn.state(io);
            self.prev_p1.state(io);
            self.prev_p2.state(io);
            self.prev_sys.state(io);
            self.credits.state(io);
            self.tick_counter.state(io);
            self.analog.state(io);
            self.out_diorama.state(io);
            self.out_recoil.state(io);
            self.out_digits.state(io);
            if ver >= 2 {
                self.boot_ticks.state(io);
                self.coin_count.state(io);
            } else {
                self.boot_ticks = 0;
                self.coin_count = [0; 2];
            }
        });
    }
}
