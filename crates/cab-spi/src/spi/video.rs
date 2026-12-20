//! The CRTC, the video DMA, and the picture: three 16x16 scrolling layers, an 8x8 text layer and
//! 512 sprites, with half-transparent pens.
//!
//! Registers, layer order and the pens that blend follow MAME's `seibu/seibuspi_v.cpp`,
//! `seibu/seibu_crtc.cpp` and `seibu/sei25x_rise1x_spr.cpp` (BSD-3-Clause).

use cab_sched::Framebuffer;
use forge_state::{StateIo, Stateful};

use super::graphics::{Cover, Graphics};

/// The visible picture.
pub const WIDTH: usize = 320;
/// Lines of the visible picture.
pub const HEIGHT: usize = 240;

/// Words of the CRTC's registers, at 400h.
const CRTC_WORDS: usize = 0x20;
/// Words of the tilemap RAM.
const TILE_WORDS: usize = 0x2000;
/// Colours.
const COLORS: usize = 6144;
/// Sprites, of four words.
const SPRITES: usize = 512;

/// Where each group of pens starts: sprites, the three layers and the text.
const BACK_PENS: usize = 4096;
const FORE_PENS: usize = 4096 + 512;
const MIDDLE_PENS: usize = 4096 + 1024;
const TEXT_PENS: usize = 5632;

/// A sprite pixel where no sprite is.
const NO_SPRITE: u16 = 0xffff;

/// The groups of 16 pens that mix half and half with what is behind them.
const BLENDS: [bool; COLORS / 16] = {
    const SPANS: [(usize, usize); 11] = [
        (0x730, 1),
        (0x780, 2),
        (0xfc0, 4),
        (FORE_PENS + 0x160, 2),
        (FORE_PENS + 0x1b0, 1),
        (FORE_PENS + 0x1f0, 1),
        (MIDDLE_PENS + 0x1b0, 1),
        (MIDDLE_PENS + 0x1f0, 1),
        (TEXT_PENS + 0x170, 1),
        (TEXT_PENS + 0x1f0, 1),
        (0, 0),
    ];
    let mut out = [false; COLORS / 16];
    let mut n = 0;
    while n < SPANS.len() {
        let mut k = 0;
        while k < SPANS[n].1 {
            out[SPANS[n].0 / 16 + k] = true;
            k += 1;
        }
        n += 1;
    }
    out
};

/// Bits of the layer enable register, which are set to turn a layer off.
mod off {
    pub const BACK: u16 = 1;
    pub const MIDDLE: u16 = 2;
    pub const FORE: u16 = 4;
    pub const TEXT: u16 = 8;
    pub const SPRITES: u16 = 16;
}

/// One 16x16 layer as the picture draws it.
#[derive(Clone, Copy)]
struct Layer {
    /// Its map in the tilemap RAM, in words, and its line scroll when there is one.
    map: usize,
    lines: Option<usize>,
    /// Bits added to its tile codes.
    bank: usize,
    pens: usize,
    scroll: [u16; 2],
}

/// The video hardware.
pub struct Video {
    crtc: [u16; CRTC_WORDS],
    dma_length: u32,
    dma_address: u32,
    /// The register at 68Eh: the layers' tile bank bits, d14.
    tile_banks: u8,
    tile_ram: Box<[u16; TILE_WORDS]>,
    palette_ram: Box<[u16; COLORS]>,
    sprite_ram: Box<[u16; SPRITES * 4]>,
    /// The palette as the framebuffer holds it: derived.
    colors: Box<[u32; COLORS]>,
    /// Bits of the front layer's tiles, by the size of the tile ROM.
    fore_base: usize,
    /// Sprite tiles, and whether their codes have a bit 16.
    sprite_pixels: Box<[[u16; WIDTH]; HEIGHT]>,
    /// For each line, the sprite priorities on it.
    sprite_lines: [u8; HEIGHT],
}

/// A half and half mix, as `(s * 127 + d * 129) / 256` for each channel.
#[inline(always)]
fn blend(d: u32, s: u32) -> u32 {
    const A: u32 = 0x00ff_00ff;
    let even = (((s & A) * 0x7f + (d & A) * 0x81) >> 8) & A;
    let odd = ((s >> 8 & 0xff) * 0x7f + (d >> 8 & 0xff) * 0x81) & 0xff00;
    0xff00_0000 | even & 0xff_ffff | odd
}

/// A 15-bit colour (red lowest) as RGBA bytes.
#[inline(always)]
fn rgba(val: u16) -> u32 {
    let wide = |n: u32| {
        let c = u32::from(val) >> n & 31;
        c << 3 | c >> 2
    };
    u32::from_le_bytes([wide(0) as u8, wide(5) as u8, wide(10) as u8, 0xff])
}

fn zeroed<const N: usize>() -> Box<[u16; N]> {
    let Ok(out) = vec![0; N].into_boxed_slice().try_into() else {
        unreachable!("made with its own length")
    };
    out
}

impl Video {
    /// The hardware at power on, for a set with `tiles` background tiles.
    #[must_use]
    pub fn new(tiles: usize) -> Self {
        let fore_base = match tiles {
            0..=0x4000 => 0x2000,
            0x4001..=0x8000 => 0x4000,
            _ => 0x8000,
        };
        Self {
            crtc: [0; CRTC_WORDS],
            dma_length: 0,
            dma_address: 0,
            tile_banks: 0,
            tile_ram: zeroed(),
            palette_ram: zeroed(),
            sprite_ram: zeroed(),
            colors: Box::new([rgba(0); COLORS]),
            fore_base,
            sprite_pixels: Box::new([[NO_SPRITE; WIDTH]; HEIGHT]),
            sprite_lines: [0; HEIGHT],
        }
    }

    /// Reads a CRTC word.
    #[must_use]
    pub fn read_crtc(&self, word: usize) -> u16 {
        self.crtc[word % CRTC_WORDS]
    }

    /// Writes a CRTC word under `mask`.
    pub fn write_crtc(&mut self, word: usize, val: u16, mask: u16) {
        let r = &mut self.crtc[word % CRTC_WORDS];
        *r = *r & !mask | val & mask;
    }

    /// The register at 68Eh.
    pub fn set_tile_banks(&mut self, val: u8) {
        self.tile_banks = val;
    }

    /// The register at 490h.
    pub fn set_dma_length(&mut self, val: u32, mask: u32) {
        self.dma_length = self.dma_length & !mask | val & mask;
    }

    /// The register at 494h.
    pub fn set_dma_address(&mut self, val: u32, mask: u32) {
        self.dma_address = self.dma_address & !mask | val & mask;
    }

    /// Whether the layers have line scroll: bit 15 of the register at 41Ah.
    fn line_scroll(&self) -> bool {
        self.crtc[0x1a / 2] & 0x8000 != 0
    }

    /// Copies the tilemaps (with their line scroll, when it is on) from main RAM.
    pub fn tile_dma(&mut self, ram: &[u8]) {
        let words = if self.line_scroll() { 0x2000 } else { 0x1400 };
        let from = self.dma_address as usize & !3;
        // In RAM: back, front, middle, each with its line scroll after it, then text; the chip
        // keeps the three line scrolls in other places.
        let (parts, count): ([(usize, usize); 7], usize) = if self.line_scroll() {
            let parts = [
                (0x0000, 0x400),
                (0x0400, 0x400),
                (0x0800, 0x400),
                (0x1400, 0x400),
                (0x1000, 0x400),
                (0x0c00, 0x400),
                (0x1800, 0x800),
            ];
            (parts, 7)
        } else {
            let none = (0, 0);
            let parts = [
                (0x0000, 0x400),
                (0x0400, 0x400),
                (0x0800, 0x400),
                (0x0c00, 0x800),
                none,
                none,
                none,
            ];
            (parts, 4)
        };
        let Some(data) = ram.get(from..from + words * 2) else { return };
        let mut data = data.as_chunks::<2>().0.iter();
        for &(to, len) in &parts[..count] {
            for (slot, &word) in self.tile_ram[to..to + len].iter_mut().zip(&mut data) {
                *slot = u16::from_le_bytes(word);
            }
        }
    }

    /// Copies colours from main RAM.
    pub fn palette_dma(&mut self, ram: &[u8]) {
        let from = self.dma_address as usize & !3;
        let words = ((self.dma_length as usize + 1) & !1).min(COLORS);
        let Some(data) = ram.get(from..from + words * 2) else { return };
        for (n, &word) in data.as_chunks::<2>().0.iter().enumerate() {
            let val = u16::from_le_bytes(word);
            if self.palette_ram[n] != val {
                self.palette_ram[n] = val;
                self.colors[n] = rgba(val);
            }
        }
    }

    /// Copies the sprite list from main RAM.
    pub fn sprite_dma(&mut self, ram: &[u8]) {
        let from = self.dma_address as usize & !3;
        let Some(data) = ram.get(from..from + SPRITES * 8) else { return };
        for (slot, &word) in self.sprite_ram.iter_mut().zip(data.as_chunks::<2>().0) {
            *slot = u16::from_le_bytes(word);
        }
    }

    /// Draws the sprites into their own picture: pens with the priority in bits 14 and 15. The
    /// first sprite in the list is in front.
    fn draw_sprites(&mut self, graphics: &Graphics) {
        let sheet = &graphics.sprites;
        let tiles = sheet.len();
        for (line, seen) in self.sprite_pixels.iter_mut().zip(&mut self.sprite_lines) {
            if *seen != 0 {
                line.fill(NO_SPRITE);
                *seen = 0;
            }
        }
        if tiles == 0 {
            return;
        }
        for sprite in self.sprite_ram.as_chunks::<4>().0.iter().rev() {
            let &[attr, code, x, y] = sprite;
            if usize::from(code) % tiles == 0 {
                continue;
            }
            let (flip_y, flip_x) = (attr & 0x8000 != 0, attr & 0x0800 != 0);
            let high = usize::from(attr >> 12 & 7) + 1;
            let wide = usize::from(attr >> 8 & 7) + 1;
            let priority = attr >> 6 & 3;
            let pens = (attr & 63) << 6 | priority << 14;
            let place = |v: u16| {
                let v = i32::from(v & 0x1ff);
                if v >= 0x180 { v - 0x200 } else { v }
            };
            let (left, top) = (place(x), place(y));
            let bank = if x & 0x1000 != 0 && tiles > 0x1_0000 { 0x1_0000 } else { 0 };
            let first = usize::from(code) | bank;
            for column in 0..wide {
                let at = if flip_x { wide - 1 - column } else { column };
                let sx = left + 16 * at as i32;
                if sx <= -16 || sx >= WIDTH as i32 {
                    continue;
                }
                // Columns that are on the screen, from the tile's first pixel on it.
                let skip = (-sx).max(0) as usize;
                let to = sx.max(0) as usize;
                let n = (16 - skip).min(WIDTH - to);
                for row in 0..high {
                    let at = if flip_y { high - 1 - row } else { row };
                    let sy = top + 16 * at as i32;
                    if sy <= -16 || sy >= HEIGHT as i32 {
                        continue;
                    }
                    let code = (first + column * high + row) % tiles;
                    let Some((tile, _)) = sheet.tile(code) else { continue };
                    let lines = tile.as_chunks::<16>().0;
                    for py in (-sy).max(0)..16.min(HEIGHT as i32 - sy) {
                        let y = (sy + py) as usize;
                        let line = &lines[(if flip_y { 15 - py } else { py }) as usize];
                        let out = &mut self.sprite_pixels[y][to..to + n];
                        self.sprite_lines[y] |= 1 << priority;
                        if flip_x {
                            for (slot, &p) in out.iter_mut().zip(line.iter().rev().skip(skip)) {
                                if p != 63 {
                                    *slot = pens | u16::from(p);
                                }
                            }
                        } else {
                            for (slot, &p) in out.iter_mut().zip(&line[skip..]) {
                                if p != 63 {
                                    *slot = pens | u16::from(p);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// Mixes the sprites of one priority into a line.
    #[inline(always)]
    fn mix_sprites(&self, out: &mut [u32; WIDTH], y: usize, priority: u8) {
        if self.sprite_lines[y] & 1 << priority == 0 {
            return;
        }
        for (slot, &pen) in out.iter_mut().zip(&self.sprite_pixels[y]) {
            if pen >> 14 == u16::from(priority) && pen != NO_SPRITE {
                let pen = usize::from(pen & 0x0fff);
                let color = self.colors[pen];
                *slot = if BLENDS[pen >> 4] { blend(*slot, color) } else { color };
            }
        }
    }

    /// Draws a line of a 16x16 layer; an opaque one draws its transparent pen too.
    #[inline(always)]
    fn mix_layer<const OPAQUE: bool>(
        &self,
        out: &mut [u32; WIDTH],
        y: usize,
        layer: &Layer,
        graphics: &Graphics,
    ) {
        let mut from = usize::from(layer.scroll[0]);
        if let Some(lines) = layer.lines {
            // The line scroll is counted from the CRTC's first line, 19 above the picture.
            let line = (y + 19) & 0x1ff;
            from = from.wrapping_add(self.tile_ram[lines + line] as i16 as usize);
        }
        let ty = (y + usize::from(layer.scroll[1])) & 0x1ff;
        let mut x = 0;
        while x < WIDTH {
            let tx = from.wrapping_add(x) & 0x1ff;
            let skip = tx & 15;
            let n = (16 - skip).min(WIDTH - x);
            let entry = usize::from(self.tile_ram[layer.map + (tx >> 4 << 5 | ty >> 4)]);
            let out = &mut out[x..x + n];
            x += n;
            let code = entry & 0x1fff | layer.bank;
            let pens = layer.pens + (entry >> 13) * 64;
            let colors: &[u32; 64] = self.colors[pens..].first_chunk().expect("64 pens");
            let Some((tile, cover)) = graphics.tiles.tile(code) else {
                if OPAQUE {
                    out.fill(colors[63]);
                }
                continue;
            };
            let line = &tile[(ty & 15) << 4..][skip..skip + n];
            let blends = &BLENDS[pens / 16..pens / 16 + 4];
            if blends.contains(&true) {
                for (slot, &p) in out.iter_mut().zip(line) {
                    let p = usize::from(p & 63);
                    if p != 63 {
                        let color = colors[p];
                        *slot = if blends[p >> 4] { blend(*slot, color) } else { color };
                    }
                }
            } else if OPAQUE || cover == Cover::Solid {
                for (slot, &p) in out.iter_mut().zip(line) {
                    *slot = colors[usize::from(p & 63)];
                }
            } else {
                for (slot, &p) in out.iter_mut().zip(line) {
                    if p != 63 {
                        *slot = colors[usize::from(p & 63)];
                    }
                }
            }
        }
    }

    /// Draws a line of the text layer.
    #[inline(always)]
    fn mix_text(&self, out: &mut [u32; WIDTH], y: usize, map: usize, graphics: &Graphics) {
        let row: &[u16] = &self.tile_ram[map + (y >> 3 << 6)..][..WIDTH / 8];
        for (&entry, out) in row.iter().zip(out.as_chunks_mut::<8>().0) {
            let Some((tile, _)) = graphics.chars.tile(usize::from(entry & 0xfff)) else {
                continue;
            };
            let pens = TEXT_PENS + usize::from(entry >> 12) * 32;
            for (slot, &p) in out.iter_mut().zip(&tile[(y & 7) << 3..][..8]) {
                if p != 31 {
                    let pen = pens + usize::from(p & 31);
                    let color = self.colors[pen];
                    *slot = if BLENDS[pen >> 4] { blend(*slot, color) } else { color };
                }
            }
        }
    }

    /// Draws the picture.
    pub fn render(&mut self, graphics: &Graphics, picture: &mut Framebuffer) {
        let disabled = self.crtc[0x1c / 2];
        let on = |bit: u16| disabled & bit == 0;
        if on(off::SPRITES) {
            self.draw_sprites(graphics);
        }
        let sprites = on(off::SPRITES);
        let line_scroll = self.line_scroll();
        let scroll = |n: usize| [self.crtc[0x10 + n], self.crtc[0x11 + n]];
        let banks = usize::from(self.tile_banks);
        let maps = if line_scroll { [0, 0x800, 0x1000, 0x1800] } else { [0, 0x400, 0x800, 0xc00] };
        let lines = |at: usize| line_scroll.then_some(at);
        let back = Layer {
            map: maps[0],
            lines: lines(0x400),
            bank: (banks & 1) << 14,
            pens: BACK_PENS,
            scroll: scroll(0),
        };
        let middle = Layer {
            map: maps[2],
            lines: lines(0xc00),
            bank: 0x2000 | (banks & 2) << 13,
            pens: MIDDLE_PENS,
            scroll: scroll(2),
        };
        let fore_d13 = usize::from(self.crtc[0x1a / 2] >> 11 & 1) << 13;
        let fore = Layer {
            map: maps[1],
            lines: lines(0x1400),
            bank: self.fore_base | fore_d13 | (banks & 4) << 12,
            pens: FORE_PENS,
            scroll: scroll(4),
        };
        let pixels = picture.rgba_mut().as_chunks_mut::<4>().0;
        for (y, line) in pixels.as_chunks_mut::<WIDTH>().0.iter_mut().enumerate().take(HEIGHT) {
            let mut out = [0xff00_0000; WIDTH];
            let mixed = |out: &mut [u32; WIDTH], priority| {
                if sprites {
                    self.mix_sprites(out, y, priority);
                }
            };
            if on(off::BACK) {
                self.mix_layer::<true>(&mut out, y, &back, graphics);
            }
            mixed(&mut out, 0);
            // With the front layer on, the lowest sprites are behind the back layer and the next
            // behind the middle one. Without a sprite on the line the back layer is there already.
            let behind = sprites && self.sprite_lines[y] & 1 != 0;
            if behind && on(off::BACK) && on(off::FORE) {
                self.mix_layer::<false>(&mut out, y, &back, graphics);
            }
            if on(off::FORE) {
                mixed(&mut out, 1);
            }
            if on(off::MIDDLE) {
                self.mix_layer::<false>(&mut out, y, &middle, graphics);
            }
            if !on(off::FORE) {
                mixed(&mut out, 1);
            }
            mixed(&mut out, 2);
            if on(off::FORE) {
                self.mix_layer::<false>(&mut out, y, &fore, graphics);
            }
            mixed(&mut out, 3);
            if on(off::TEXT) {
                self.mix_text(&mut out, y, maps[3], graphics);
            }
            for (slot, val) in line.iter_mut().zip(out) {
                *slot = val.to_le_bytes();
            }
        }
    }
}

impl Stateful for Video {
    fn state(&mut self, io: &mut StateIo) {
        self.crtc.state(io);
        self.dma_length.state(io);
        self.dma_address.state(io);
        self.tile_banks.state(io);
        self.tile_ram.state(io);
        self.palette_ram.state(io);
        self.sprite_ram.state(io);
        if io.loading() {
            for (slot, &val) in self.colors.iter_mut().zip(self.palette_ram.iter()) {
                *slot = rgba(val);
            }
            // What the last picture left is drawn again.
            self.sprite_lines = [0xff; HEIGHT];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blend_is_half_of_each() {
        assert_eq!(blend(0xff00_0000, 0xffff_ffff), 0xff7e_7e7e);
        assert_eq!(blend(0xffff_ffff, 0xff00_0000), 0xff80_8080);
        assert_eq!(blend(0xff12_3456, 0xff65_4321), 0xff3b_3b3b);
    }

    #[test]
    fn the_tile_dma_puts_each_map_where_the_layers_read_it() {
        let ram: Vec<u8> = (0..0x2000u16).flat_map(u16::to_le_bytes).collect();
        let mut v = Video::new(0x4000);
        v.tile_dma(&ram);
        assert_eq!(
            [v.tile_ram[0x400], v.tile_ram[0x800], v.tile_ram[0xc00]],
            [0x400, 0x800, 0xc00]
        );
        assert_eq!((v.tile_ram[0x13ff], v.tile_ram[0x1400]), (0x13ff, 0));
        v.write_crtc(0x1a / 2, 0x8000, 0xffff);
        v.tile_dma(&ram);
        // The front map, the front line scroll, the middle map, its line scroll and the text.
        let at = [0x800, 0x1400, 0x1000, 0xc00, 0x1800].map(|n: usize| v.tile_ram[n]);
        assert_eq!(at, [0x800, 0xc00, 0x1000, 0x1400, 0x1800]);
    }
}
