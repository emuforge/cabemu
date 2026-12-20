//! Namco C355 / 186 / 187 zooming sprite generator.
//!
//! Shared across Namco System NB-1/NB-2 (`namconb1`) and later Namco System 2 boards
//! (`sgunner`, `sgunner2`, `luckywld`, `suzuka8h`, `suzuk8h2`).
//!
//! Uses pre-allocated persistent scratch buffers (zero per-frame heap allocations),
//! stack-allocated X zoom lookup tables (`tx_lut`), off-screen culling before decoding,
//! and an active priority bitmask so unused priority passes skip cleanly in O(1).
//!
//! Hardware details derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/shared/namco_c355spr.h` / `namco_c355spr.cpp`

use forge_state::{StateIo, Stateful};

use super::c116::ClipRect;

/// Sign-extends the low `bits` of `val` into a signed `i32`.
#[inline]
const fn sext(val: u32, bits: u32) -> i32 {
    let shift = 32 - bits;
    ((val << shift) as i32) >> shift
}

/// Decoded intermediate entry for one multi-tile C355 sprite.
#[derive(Clone, Debug)]
struct C355Sprite {
    disable: bool,
    pri: u8,
    offset: u16,
    color: u16,
    flipx: bool,
    flipy: bool,
    size: usize,
    clip: ClipRect,
    tile: [u16; 256],
    x: [i32; 256],
    y: [i32; 256],
    zoomx: [u32; 256],
    zoomy: [u32; 256],
}

impl Default for C355Sprite {
    fn default() -> Self {
        Self {
            disable: true,
            pri: 0,
            offset: 0,
            color: 0,
            flipx: false,
            flipy: false,
            size: 0,
            clip: ClipRect::default(),
            tile: [0; 256],
            x: [0; 256],
            y: [0; 256],
            zoomx: [0; 256],
            zoomy: [0; 256],
        }
    }
}

/// Namco C355 / 186 / 187 zooming sprite generator.
#[derive(Clone, Debug)]
pub struct NamcoC355 {
    /// Two 128 KiB (`0x10000` words each) sprite RAM banks for optional double-buffering.
    pub spriteram: [Vec<u16>; 2],
    /// Global sprite scroll position registers (`[yscroll, xscroll, ...]`).
    pub position: [u16; 4],
    /// Board-specific scroll offset `[x, y]`.
    pub scrolloffs: [i32; 2],
    /// Double-buffer mode (`0` = direct, `1` = VBLANK render, `2` = VBLANK copy + render).
    pub buffer_mode: u8,
    /// Alternate zoom rounding mode (`true` on NB-1/NB-2).
    pub alt_precision: bool,
    /// Base palette pen offset configured by the host board.
    pub colbase: u16,
    /// Number of sprite palette banks (`16` standard).
    pub colors: u16,
    /// Pen bits below the palette bank in a pixel (`8` standard, `4` for 16-colour banks).
    pub color_shift: u32,
    /// Transparent pen value (`0xFF` standard).
    pub transpen: u8,
    /// Persistent intermediate sprite render buffer (`width * height`, `0xFFFF` = empty).
    render_buf: Vec<u16>,
    /// Bitmask of priorities (`0..=15`) written into `render_buf` this frame.
    active_pri_mask: u16,
    /// Persistent decoded sprite list (256 entries, zero per-frame allocation).
    sprite_list: Vec<C355Sprite>,
    /// Active count in `sprite_list`.
    sprite_count: usize,
    /// Dimensions of `render_buf`.
    buf_width: usize,
    buf_height: usize,
}

impl NamcoC355 {
    /// Creates a new Namco C355 sprite generator sized for `width x height`.
    #[must_use]
    pub fn new(
        width: usize,
        height: usize,
        colbase: u16,
        scrolloffs: [i32; 2],
        buffer_mode: u8,
        alt_precision: bool,
    ) -> Self {
        Self {
            spriteram: [vec![0; 0x10000], vec![0; 0x10000]],
            position: [0; 4],
            scrolloffs,
            buffer_mode,
            alt_precision,
            colbase,
            colors: 16,
            color_shift: 8,
            transpen: 0xFF,
            render_buf: vec![0xFFFF; width * height],
            active_pri_mask: 0,
            sprite_list: vec![C355Sprite::default(); 256],
            sprite_count: 0,
            buf_width: width,
            buf_height: height,
        }
    }

    /// Resets sprite RAM, position registers, and cached sprite buffers.
    pub fn reset(&mut self) {
        self.spriteram[0].fill(0);
        self.spriteram[1].fill(0);
        self.position.fill(0);
        self.render_buf.fill(0xFFFF);
        self.active_pri_mask = 0;
        self.sprite_count = 0;
    }

    /// Reads a 16-bit position register (`word_offset & 3`).
    #[inline]
    #[must_use]
    pub fn read_position_u16(&self, word_offset: usize) -> u16 {
        self.position[word_offset & 3]
    }

    /// Writes a 16-bit position register (`word_offset & 3`) with write mask.
    #[inline]
    pub fn write_position_u16(&mut self, word_offset: usize, data: u16, mask: u16) {
        let off = word_offset & 3;
        self.position[off] = (self.position[off] & !mask) | (data & mask);
    }

    /// Reads a 16-bit word from sprite RAM (`word_offset & 0xFFFF`).
    #[inline]
    #[must_use]
    pub fn read_ram_u16(&self, word_offset: usize) -> u16 {
        self.spriteram[0][word_offset & 0xFFFF]
    }

    /// Writes a 16-bit word to sprite RAM (`word_offset & 0xFFFF`) with page 1 -> page 0 mirroring.
    #[inline]
    pub fn write_ram_u16(&mut self, word_offset: usize, data: u16, mask: u16) {
        let off = word_offset & 0xFFFF;
        let val = (self.spriteram[0][off] & !mask) | (data & mask);
        self.spriteram[0][off] = val;

        // Hardware mirrors page 1 sprite attributes and list into page 0.
        if (0x8000..0x9000).contains(&off) {
            let dst = off - 0x8000;
            self.spriteram[0][dst] = (self.spriteram[0][dst] & !mask) | (data & mask);
        } else if (0xA000..0xA200).contains(&off) {
            let dst = off - 0x9000;
            self.spriteram[0][dst] = (self.spriteram[0][dst] & !mask) | (data & mask);
        }
    }

    /// Copies page 0 sprite RAM into the double-buffered render bank (called on VBLANK when `buffer_mode > 1`).
    pub fn copy_buffer_on_vblank(&mut self) {
        if self.buffer_mode > 1 {
            let (src, dst) = self.spriteram.split_at_mut(1);
            dst[0].copy_from_slice(&src[0]);
        }
    }

    /// Builds the sprite list from the active RAM bank and renders all sprites into `render_buf`.
    ///
    /// - `gfx_rom`: 16x16x8bpp sprite ROM (256 bytes per tile).
    /// - `pri_cb`: maps sprite word 6 (`palette/priority`) -> `Option<u8>` (`None` disables sprite).
    /// - `code2tile`: maps a 15-bit sprite tile word to its ROM tile index.
    pub fn prepare_frame<FPri, FTile>(
        &mut self,
        gfx_rom: &[u8],
        clip: ClipRect,
        pri_cb: FPri,
        code2tile: FTile,
    ) where
        FPri: Fn(u16) -> Option<u8>,
        FTile: Fn(u16) -> usize,
    {
        self.render_buf.fill(0xFFFF);
        self.active_pri_mask = 0;
        self.sprite_count = 0;

        if clip.is_empty() || gfx_rom.len() < 256 {
            return;
        }

        let bank = usize::from(self.buffer_mode.saturating_sub(1)).min(1);
        let ram = &self.spriteram[bank];

        let mut xscroll =
            sext(u32::from(self.position[1]), if self.buf_height > 384 { 10 } else { 9 });
        let mut yscroll = sext(u32::from(self.position[0]), 9);
        xscroll += self.scrolloffs[0];
        yscroll += self.scrolloffs[1];

        let colors_mask = self.colors.saturating_sub(1);

        let mut count = 0usize;
        for i in 0..256usize {
            let list_word = ram[0x1000 + i];
            let which = usize::from(list_word & 0xFF);
            let dst = &mut self.sprite_list[count];
            dst.disable = true;

            let tab_base = which << 3;
            let palette = ram[tab_base + 6];
            if let Some(pri) = pri_cb(palette) {
                let fmt_off = usize::from(ram[tab_base] & 0x7FF);
                let offset = ram[tab_base + 1];
                let hpos_raw = i32::from(ram[tab_base + 2]);
                let vpos_raw = i32::from(ram[tab_base + 3]);
                let hsize_raw = ram[tab_base + 4];
                let vsize_raw = ram[tab_base + 5];

                let hsize = u32::from(hsize_raw & 0x3FF);
                let vsize = u32::from(vsize_raw & 0x3FF);
                if hsize != 0 && vsize != 0 {
                    let clip_idx = usize::from((palette >> 8) & 0x0F);
                    let clip_base = 0x1200 + (clip_idx << 2);
                    let spr_clip = ClipRect {
                        min_x: i32::from(ram[clip_base] as i16) - xscroll,
                        max_x: i32::from(ram[clip_base + 1] as i16) - xscroll,
                        min_y: i32::from(ram[clip_base + 2] as i16) - yscroll,
                        max_y: i32::from(ram[clip_base + 3] as i16) - yscroll,
                    }
                    .intersect(clip);

                    if !spr_clip.is_empty() {
                        let mut hpos = sext(((hpos_raw - xscroll) & 0x7FF) as u32, 11);
                        let mut vpos = sext(((vpos_raw - yscroll) & 0x7FF) as u32, 11);

                        let fmt_base = 0x2000 + (fmt_off << 2);
                        let mut tile_index = usize::from(ram[fmt_base]);
                        let format = ram[fmt_base + 1];
                        let dx = i32::from(ram[fmt_base + 2] & 0x1FF);
                        let dy = i32::from(ram[fmt_base + 3] & 0x1FF);
                        let num_cols = match (format >> 4) & 0x0F {
                            0 => 16usize,
                            n => usize::from(n),
                        };
                        let num_rows = match format & 0x0F {
                            0 => 16usize,
                            n => usize::from(n),
                        };

                        let flipx = (hsize_raw & 0x8000) != 0;
                        let flipy = (vsize_raw & 0x8000) != 0;

                        let zoomx_init = (hsize << 16) / ((num_cols as u32) * 16);
                        let mut dx_zoomed =
                            ((((dx & 0xFF) as u32) * zoomx_init + 0x8000) >> 16) as i32;
                        if (dx & 0x100) != 0 {
                            dx_zoomed = -dx_zoomed;
                        }
                        if flipx {
                            hpos += dx_zoomed;
                        } else {
                            hpos -= dx_zoomed;
                        }

                        let zoomy_init = (vsize << 16) / ((num_rows as u32) * 16);
                        let mut dy_zoomed =
                            ((((dy & 0xFF) as u32) * zoomy_init + 0x8000) >> 16) as i32;
                        if (dy & 0x100) != 0 {
                            dy_zoomed = -dy_zoomed;
                        }
                        if flipy {
                            vpos += dy_zoomed;
                        } else {
                            vpos -= dy_zoomed;
                        }

                        dst.disable = false;
                        dst.pri = pri & 0x0F;
                        dst.offset = offset;
                        dst.color = palette & colors_mask;
                        dst.flipx = flipx;
                        dst.flipy = flipy;
                        dst.size = num_rows * num_cols;
                        dst.clip = spr_clip;

                        let mut src_h_rem = (num_rows as u32) * 16;
                        let mut scr_h_rem = vsize;
                        let mut y = vpos;
                        let mut ind = 0usize;

                        for _ in 0..num_rows {
                            let tile_scr_h = ((16 * scr_h_rem) / src_h_rem) as i32;
                            let zoomy = (scr_h_rem << 16) / src_h_rem;
                            if flipy {
                                y -= tile_scr_h;
                            }
                            let mut src_w_rem = (num_cols as u32) * 16;
                            let mut scr_w_rem = hsize;
                            let mut x = hpos;

                            for _ in 0..num_cols {
                                let tile_scr_w = ((16 * scr_w_rem) / src_w_rem) as i32;
                                let zoomx = (scr_w_rem << 16) / src_w_rem;
                                if flipx {
                                    x -= tile_scr_w;
                                }
                                let tile_word = ram[0x4000 + (tile_index & 0x3FFF)];
                                tile_index = tile_index.wrapping_add(1);
                                dst.tile[ind] = tile_word;
                                if (tile_word & 0x8000) == 0 {
                                    dst.x[ind] = x << 16;
                                    dst.y[ind] = y << 16;
                                    dst.zoomx[ind] = zoomx;
                                    dst.zoomy[ind] = zoomy;
                                }
                                if !flipx {
                                    x += tile_scr_w;
                                }
                                scr_w_rem = scr_w_rem.saturating_sub(tile_scr_w as u32);
                                src_w_rem -= 16;
                                ind += 1;
                            }
                            if !flipy {
                                y += tile_scr_h;
                            }
                            scr_h_rem = scr_h_rem.saturating_sub(tile_scr_h as u32);
                            src_h_rem -= 16;
                        }
                    }
                }
            }

            count += 1;
            if (list_word & 0x100) != 0 {
                break;
            }
        }
        self.sprite_count = count;

        // Rasterize all active sprites into render_buf.
        let tile_count = gfx_rom.len() >> 8;
        let tile_pow2 = tile_count.is_power_of_two();
        let tile_mask = tile_count.wrapping_sub(1);
        let transpen = self.transpen;
        let alt_prec = self.alt_precision;
        let buf_w = self.buf_width;

        for idx in 0..self.sprite_count {
            let spr = &self.sprite_list[idx];
            if spr.disable {
                continue;
            }
            let sclip = spr.clip;
            let pri_bits = u16::from(spr.pri & 0x0F) << 12;
            let pal = (spr.color & (0xFFF >> self.color_shift)) << self.color_shift;
            let mut drew_any = false;

            for ind in 0..spr.size {
                let raw_tile = spr.tile[ind];
                if (raw_tile & 0x8000) != 0 {
                    continue;
                }
                let zx = spr.zoomx[ind];
                let zy = spr.zoomy[ind];
                if zx == 0 || zy == 0 {
                    continue;
                }

                let scr_w = if alt_prec {
                    (((spr.x[ind] as i64) + ((i64::from(zx)) << 4)) >> 16)
                        - (i64::from(spr.x[ind]) >> 16)
                } else {
                    i64::from((zx * 16 + 0x8000) >> 16)
                } as i32;
                let scr_h = if alt_prec {
                    (((spr.y[ind] as i64) + ((i64::from(zy)) << 4)) >> 16)
                        - (i64::from(spr.y[ind]) >> 16)
                } else {
                    i64::from((zy * 16 + 0x8000) >> 16)
                } as i32;

                if scr_w <= 0 || scr_h <= 0 {
                    continue;
                }

                let mut hpos = spr.x[ind] >> 16;
                let mut vpos = spr.y[ind] >> 16;
                let mut ex = hpos + scr_w;
                let mut ey = vpos + scr_h;

                // Cull off-screen before tile lookup or zoom LUT.
                if ex <= sclip.min_x
                    || hpos > sclip.max_x
                    || ey <= sclip.min_y
                    || vpos > sclip.max_y
                {
                    continue;
                }

                let mut dx = (16 << 16) / scr_w;
                let mut dy = (16 << 16) / scr_h;
                let mut x_index_base = if spr.flipx {
                    let b = (scr_w - 1) * dx;
                    dx = -dx;
                    b
                } else {
                    0
                };
                let mut y_index = if spr.flipy {
                    let b = (scr_h - 1) * dy;
                    dy = -dy;
                    b
                } else {
                    0
                };

                if hpos < sclip.min_x {
                    let skip = sclip.min_x - hpos;
                    hpos += skip;
                    x_index_base += skip * dx;
                }
                if vpos < sclip.min_y {
                    let skip = sclip.min_y - vpos;
                    vpos += skip;
                    y_index += skip * dy;
                }
                if ex > sclip.max_x + 1 {
                    ex = sclip.max_x + 1;
                }
                if ey > sclip.max_y + 1 {
                    ey = sclip.max_y + 1;
                }

                let span_w = (ex - hpos) as usize;
                if span_w == 0 || ey <= vpos {
                    continue;
                }

                let code = code2tile(raw_tile).wrapping_add(usize::from(spr.offset));
                let tile_idx = if tile_pow2 { code & tile_mask } else { code % tile_count };
                let tile_base = tile_idx << 8;

                // Stack-allocated X source-pixel LUT avoids per-pixel fixed-point stepping.
                let mut tx_lut = [0u8; 512];
                let use_lut = span_w <= tx_lut.len();
                if use_lut {
                    let mut xi = x_index_base;
                    for slot in &mut tx_lut[..span_w] {
                        *slot = ((xi >> 16) & 15) as u8;
                        xi += dx;
                    }
                }

                let hpos_u = hpos as usize;
                for y in vpos..ey {
                    let sy = ((y_index >> 16) & 15) as usize;
                    let src_row = &gfx_rom[tile_base + (sy << 4)..tile_base + (sy << 4) + 16];
                    let dst_row = &mut self.render_buf
                        [(y as usize) * buf_w + hpos_u..(y as usize) * buf_w + hpos_u + span_w];

                    if use_lut {
                        for i in 0..span_w {
                            let c = src_row[usize::from(tx_lut[i])];
                            if c != transpen {
                                dst_row[i] = pri_bits | ((pal + u16::from(c)) & 0x0FFF);
                            }
                        }
                    } else {
                        let mut xi = x_index_base;
                        for slot in dst_row.iter_mut() {
                            let c = src_row[((xi >> 16) & 15) as usize];
                            if c != transpen {
                                *slot = pri_bits | ((pal + u16::from(c)) & 0x0FFF);
                            }
                            xi += dx;
                        }
                    }
                    y_index += dy;
                }
                drew_any = true;
            }

            if drew_any {
                self.active_pri_mask |= 1u16 << (spr.pri & 0x0F);
            }
        }
    }

    /// The sprites as [`Self::prepare_frame`] drew them, `width` pixels a line: the priority in bits
    /// 12 to 15 and the palette bank and pen below, or `0xFFFF` for none.
    #[must_use]
    pub fn pixels(&self) -> &[u16] {
        &self.render_buf
    }

    /// Composites rendered sprites into `pen_buf` and `pri_buf` for System 2 C355 boards
    /// (`sgunner`, `sgunner2`, `luckywld`, `suzuka8h`, `suzuk8h2`).
    pub fn composite_s2(&self, clip: ClipRect, pen_buf: &mut [u16], pri_buf: &mut [u8]) {
        if self.active_pri_mask == 0 || clip.is_empty() {
            return;
        }
        let colbase = self.colbase;
        let w = self.buf_width;
        let min_x = clip.min_x as usize;
        let max_x_excl = (clip.max_x + 1) as usize;

        for y in (clip.min_y as usize)..=(clip.max_y as usize) {
            let row = y * w;
            let src = &self.render_buf[row + min_x..row + max_x_excl];
            let dst = &mut pen_buf[row + min_x..row + max_x_excl];
            let dpri = &mut pri_buf[row + min_x..row + max_x_excl];
            for i in 0..src.len() {
                let px = src[i];
                if px != 0xFFFF {
                    let srcpri = ((px >> 12) & 0x0F) as u8;
                    let c = px & 0x0FFF;
                    if dpri[i] <= srcpri && (c & 0xFF) != 0xFF {
                        if c == 0x0FFE {
                            dst[i] |= 0x0800;
                        } else {
                            dst[i] = colbase.wrapping_add(c);
                        }
                        dpri[i] = srcpri;
                    }
                }
            }
        }
    }

    /// Composites rendered sprites matching exact priority `pri` into `pen_buf` and `pri_buf`
    /// for Namco NB-1 / NB-2 (`namconb1`).
    pub fn composite_nb1(&self, clip: ClipRect, pri: u8, pen_buf: &mut [u16], pri_buf: &mut [u8]) {
        if (self.active_pri_mask & (1u16 << (pri & 0x0F))) == 0 || clip.is_empty() {
            return;
        }
        let colbase = self.colbase;
        let w = self.buf_width;
        let min_x = clip.min_x as usize;
        let max_x_excl = (clip.max_x + 1) as usize;

        for y in (clip.min_y as usize)..=(clip.max_y as usize) {
            let row = y * w;
            let src = &self.render_buf[row + min_x..row + max_x_excl];
            let dst = &mut pen_buf[row + min_x..row + max_x_excl];
            let dpri = &mut pri_buf[row + min_x..row + max_x_excl];
            for i in 0..src.len() {
                let px = src[i];
                if px != 0xFFFF {
                    let srcpri = ((px >> 12) & 0x0F) as u8;
                    if srcpri == pri {
                        let c = px & 0x0FFF;
                        if (c & 0xFF) != 0xFF {
                            if c == 0x0FFE {
                                dst[i] |= 0x0800;
                            } else {
                                dst[i] = colbase.wrapping_add(c);
                            }
                            dpri[i] = pri;
                        }
                    }
                }
            }
        }
    }
}

impl Stateful for NamcoC355 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"C355", 1, |io, _| {
            for bank in &mut self.spriteram {
                for w in bank.iter_mut() {
                    w.state(io);
                }
            }
            for p in &mut self.position {
                p.state(io);
            }
        });
    }
}
