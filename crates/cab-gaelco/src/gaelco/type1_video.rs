//! Gaelco's first video hardware (two TPC1020 gate arrays): two scrolling layers of 16x16
//! tiles and 16x16 or 8x8 sprites.
//!
//! A port of the pictures of MAME 0.289's `src/mame/gaelco/gaelco_v.cpp`, `thoop2.cpp`,
//! `glass.cpp`, `targeth.cpp`, `wrally.cpp`, `blmbycar.cpp` and `gaelco_wrally_sprites.cpp` (BSD-3-Clause,
//! Manuel Abadia, Mike Coates, Nicola Salmoria, Miguel Angel Horna, Luca Elia, David Haywood).
//!
//! A layer's pixel carries its place in the drawing order above its colour, so that two layers
//! are put together by taking the greater. MAME draws each layer again for each tile priority
//! and, on the boards that split tiles, for pens 8 to 15 and 1 to 7.

use super::common::{Tiles, is_empty, xbgr555};

/// How a layer's two words make a tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileFormat {
    /// Big Karnak to Biomechanical Toy: tiles in the upper half of the ROMs.
    Type1,
    /// TH Strikes Back.
    Thoop2,
    /// Glass.
    Glass,
    /// Target Hits.
    Targeth,
    /// World Rally.
    Wrally,
}

/// What a layer's pixels of one tile priority and half of the pens are drawn over.
#[derive(Clone, Copy, Debug, Default)]
struct Order {
    /// Place in the drawing order in bits 20 and up, and the marks a sprite's priority is
    /// tested against in bits 16 to 19.
    tag: u32,
}

/// One step of the drawing order: layer, tile priority, pens (`None`: all, `Some(0)`: 1 to 7,
/// `Some(1)`: 8 to 15), and the priority mark it leaves.
type Step = (usize, usize, Option<usize>, u32);

/// Big Karnak and TH Strikes Back.
const ORDER_KARNAK: &[Step] = &[
    (1, 3, Some(1), 0),
    (0, 3, Some(1), 0),
    (1, 3, Some(0), 1),
    (0, 3, Some(0), 1),
    (1, 2, Some(1), 1),
    (0, 2, Some(1), 1),
    (1, 2, Some(0), 2),
    (0, 2, Some(0), 2),
    (1, 1, Some(1), 2),
    (0, 1, Some(1), 2),
    (1, 1, Some(0), 4),
    (0, 1, Some(0), 4),
    (1, 0, Some(1), 4),
    (0, 0, Some(1), 4),
    (1, 0, Some(0), 8),
    (0, 0, Some(0), 8),
];

/// Squash and Thunder Hoop.
const ORDER_SQUASH: &[Step] = &[
    (1, 3, Some(1), 0),
    (1, 3, Some(0), 0),
    (0, 3, Some(1), 0),
    (0, 3, Some(0), 0),
    (1, 2, Some(1), 1),
    (1, 2, Some(0), 1),
    (0, 2, Some(1), 1),
    (0, 2, Some(0), 1),
    (1, 1, Some(1), 2),
    (0, 1, Some(1), 2),
    (1, 1, Some(0), 4),
    (0, 1, Some(0), 4),
    (1, 0, Some(1), 8),
    (1, 0, Some(0), 8),
    (0, 0, Some(1), 8),
    (0, 0, Some(0), 8),
];

/// Maniac Square, Biomechanical Toy and Last KM.
const ORDER_MANIACSQ: &[Step] = &[
    (1, 3, None, 0),
    (0, 3, None, 0),
    (1, 2, None, 1),
    (0, 2, None, 1),
    (1, 1, None, 2),
    (0, 1, None, 2),
    (1, 0, None, 4),
    (0, 0, None, 4),
];

/// Glass and Target Hits: the layers, then every sprite.
const ORDER_PLAIN: &[Step] = &[(1, 0, None, 0), (0, 0, None, 0)];

/// World Rally; the sprites behind the last step are those of low priority.
const ORDER_WRALLY: &[Step] = &[
    (1, 0, None, 0),
    (0, 0, Some(0), 0),
    (0, 0, Some(1), 0),
    (1, 1, None, 0),
    (0, 1, Some(0), 0),
    (0, 1, Some(1), 1),
];

/// ABM's copies of World Rally's board.
const ORDER_ABM: &[Step] = &[(1, 0, None, 0), (0, 0, None, 0), (1, 1, None, 1), (0, 1, None, 1)];

/// The marks that hide a sprite, for each sprite priority (4: in front of everything).
const HIDDEN_BY: [u32; 8] = [8, 12, 14, 15, 0, 0, 0, 0];

/// Which of the boards' sprite and mixing rules apply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mixing {
    /// Four sprite priorities; palettes from this number on are in front of everything.
    Priorities {
        /// The first such palette.
        front: u16,
        /// Whether the layers go together as on Big Karnak.
        karnak: bool,
    },
    /// Four sprite priorities, tiles not split.
    Maniacsq,
    /// Sprites in front, over a picture from the blitter.
    Glass,
    /// Sprites in front.
    Targeth,
    /// Shadows and two sprite priorities.
    Wrally,
    /// The same on ABM's boards, whose sprite words are in another order.
    Abm,
}

/// What sets a board's pictures apart.
#[derive(Clone, Copy, Debug)]
pub struct VideoSpec {
    /// Tile words.
    pub tiles: TileFormat,
    /// Sprites and order.
    pub mixing: Mixing,
    /// Columns of a layer (32 or 64).
    pub columns: usize,
    /// First visible column.
    pub left: usize,
    /// First visible line.
    pub top: usize,
    /// What the board adds to each layer's scroll registers, x and y.
    pub offsets: [(usize, usize); 2],
    /// Size of the picture.
    pub size: (usize, usize),
}

/// The memory the picture is made of.
pub struct VideoMemory<'a> {
    /// Both layers' tile words.
    pub vram: &'a [u16],
    /// Scroll registers: y and x of layer 0, y and x of layer 1.
    pub vregs: [u16; 4],
    /// Sprite list.
    pub sprites: &'a [u16],
    /// Colours.
    pub palette: &'a [[u8; 4]],
    /// Glass's blitter picture, 320x200 pens.
    pub blitter: &'a [u8],
}

/// The renderer and its tables.
pub struct Type1Video {
    spec: VideoSpec,
    tiles: Tiles,
    orders: [[[Order; 2]; 4]; 2],
    /// Drawing order place from which World Rally's low priority sprites are hidden.
    sprite_place: u32,
    /// The sprites' pixels of the frame being drawn.
    overlay: Vec<u16>,
}

/// Pixels of a line and room for the tiles cut at its ends.
const LINE: usize = 512;

impl Type1Video {
    /// A renderer for `spec` with the board's tiles.
    #[must_use]
    pub fn new(spec: VideoSpec, tiles: Tiles) -> Self {
        let steps = match spec.mixing {
            Mixing::Priorities { karnak: true, .. } => ORDER_KARNAK,
            Mixing::Priorities { .. } => ORDER_SQUASH,
            Mixing::Maniacsq => ORDER_MANIACSQ,
            Mixing::Glass | Mixing::Targeth => ORDER_PLAIN,
            Mixing::Wrally => ORDER_WRALLY,
            Mixing::Abm => ORDER_ABM,
        };
        let mut orders = [[[Order::default(); 2]; 4]; 2];
        for (place, &(layer, priority, pens, mark)) in (1u32..).zip(steps) {
            let tag = (place << 20) | (mark << 16);
            match pens {
                Some(half) => orders[layer][priority][half].tag = tag,
                None => orders[layer][priority] = [Order { tag }; 2],
            }
        }
        let overlay = vec![0; spec.size.0 * spec.size.1];
        let over = steps.iter().position(|s| s.3 != 0).map_or(0, |n| n as u32 + 1);
        Self { spec, tiles, orders, sprite_place: over << 20, overlay }
    }

    /// One layer's pixels of screen line `y`: order, marks and colour (0: nothing there).
    fn layer_line(&self, mem: &VideoMemory, layer: usize, y: usize, out: &mut [u32; LINE]) {
        let (add_x, add_y) = self.spec.offsets[layer];
        let scroll_y = usize::from(mem.vregs[layer * 2]) + add_y;
        let scroll_x = usize::from(mem.vregs[layer * 2 + 1]) + add_x;
        let y = (y + self.spec.top + scroll_y) & 0x1FF;
        let mut x = (scroll_x + self.spec.left) & (self.spec.columns * 16 - 1);
        let row_words = self.spec.columns * 2;
        let first = layer * row_words * 32 + (y >> 4) * row_words;
        let row = &mem.vram[first..first + row_words];
        let fine = x & 15;
        x >>= 4;
        // The back layer's pen 0 is a colour: on World Rally only in tiles of low priority.
        let solid = match self.spec.mixing {
            _ if layer == 0 => [false; 2],
            Mixing::Targeth | Mixing::Wrally => [true, false],
            Mixing::Abm => [true; 2],
            _ => [false; 2],
        };

        let spans = (self.spec.size.0 + fine).div_ceil(16);
        for span in out.as_chunks_mut::<16>().0.iter_mut().take(spans) {
            let [w0, w1] = [row[x * 2], row[x * 2 + 1]];
            x = (x + 1) & (self.spec.columns - 1);
            let (code, flip, colour, priority) = match self.spec.tiles {
                TileFormat::Type1 => {
                    (0x4000 + usize::from(w0 >> 2), w0 & 3, w1 & 0x3F, (w1 >> 6) & 3)
                }
                TileFormat::Thoop2 => {
                    (usize::from(w0.rotate_right(2)), w1 >> 14, w1 & 0x3F, (w1 >> 6) & 3)
                }
                TileFormat::Glass => {
                    (usize::from(w0.rotate_right(2)), (w1 >> 6) & 3, 0x20 + (w1 & 0x1F), 0)
                }
                TileFormat::Targeth => {
                    let flip = ((w1 >> 6) & 1) | ((w1 >> 4) & 2);
                    (usize::from(w0 & 0x3FFF), flip, w1 & 0x1F, 0)
                }
                TileFormat::Wrally => {
                    (usize::from(w0 & 0x3FFF), (w1 >> 6) & 3, w1 & 0x1F, (w1 >> 5) & 1)
                }
            };
            let pens = self.tiles.row(code, if flip & 2 != 0 { 15 - (y & 15) } else { y & 15 });
            let order = &self.orders[layer][usize::from(priority)];
            let colour = u32::from(colour) << 4;
            let back = if solid[usize::from(priority) & 1] { order[0].tag | colour } else { 0 };
            if is_empty(pens) {
                span.fill(back);
                continue;
            }
            let tags = [order[0].tag | colour, order[1].tag | colour];
            let pixel = |pen: u8| {
                if pen == 0 { back } else { tags[usize::from(pen >> 3) & 1] | u32::from(pen) }
            };
            if flip & 1 == 0 {
                for (to, &pen) in span.iter_mut().zip(pens) {
                    *to = pixel(pen);
                }
            } else {
                for (to, &pen) in span.iter_mut().zip(pens.iter().rev()) {
                    *to = pixel(pen);
                }
            }
        }
        if fine != 0 {
            out.copy_within(fine..fine + self.spec.size.0, 0);
        }
    }

    /// Draws a sprite's square of `size` pixels from (`from_x`, `from_y`) of tile `code` where
    /// no sprite is yet.
    #[allow(clippy::too_many_arguments)]
    fn square(
        &mut self,
        code: usize,
        (from_x, from_y): (usize, usize),
        size: usize,
        (x, y): (i32, i32),
        flip: u16,
        value: u16,
    ) {
        let (w, h) = self.spec.size;
        let x = x - self.spec.left as i32;
        let y = y - self.spec.top as i32;
        if x <= -(size as i32) || x >= w as i32 || y <= -(size as i32) || y >= h as i32 {
            return;
        }
        let cols = (-x).max(0) as usize..size.min((w as i32 - x) as usize);
        for py in (-y).max(0) as usize..size.min((h as i32 - y) as usize) {
            let pens =
                self.tiles.row(code, from_y + if flip & 2 != 0 { size - 1 - py } else { py });
            if is_empty(pens) {
                continue;
            }
            let start = ((y + py as i32) as usize * w) as i32 + x;
            let line = &mut self.overlay
                [(start + cols.start as i32) as usize..(start + cols.end as i32) as usize];
            for (px, to) in cols.clone().zip(line) {
                let pen = pens[from_x + if flip & 1 != 0 { size - 1 - px } else { px }];
                if pen != 0 && *to == 0 {
                    *to = value | u16::from(pen);
                }
            }
        }
    }

    /// The sprites of every board but World Rally: the last of the list in front.
    fn sprites(&mut self, list: &[u16]) {
        for s in (3..0x800 - 4).step_by(4).rev().filter_map(|i| list[i..].first_chunk::<4>()) {
            let &[attr, _, pos, number] = s;
            let y = i32::from((240 - (attr & 0xFF)) & 0xFF);
            let x9 = i32::from(pos & 0x1FF) - 0x0F;
            let flip = (attr >> 14) & 3;
            match self.spec.mixing {
                Mixing::Priorities { .. } | Mixing::Maniacsq => {
                    let front = if let Mixing::Priorities { front, .. } = self.spec.mixing {
                        front
                    } else {
                        0x38
                    };
                    let colour = (pos >> 9) & 0x3F;
                    let priority = if colour >= front { 4 } else { (attr >> 12) & 3 };
                    let value = 0x8000 | (priority << 10) | (colour << 4);
                    let code = if self.spec.tiles == TileFormat::Thoop2 {
                        usize::from(number >> 2) | (usize::from(number & 3) << 14)
                    } else {
                        usize::from(number >> 2)
                    };
                    let quarter = (usize::from(number >> 1 & 1) * 8, usize::from(number & 1) * 8);
                    if attr & 0x0800 != 0 {
                        self.square(code, quarter, 8, (x9, y), flip, value);
                    } else {
                        self.square(code, (0, 0), 16, (x9, y), flip, value);
                    }
                }
                Mixing::Glass => {
                    let value = 0x8000 | ((0x10 + ((pos >> 9) & 0x0F)) << 4);
                    let code = usize::from(number.rotate_right(2));
                    self.square(code, (0, 0), 16, (x9, y), flip, value);
                }
                Mixing::Targeth | Mixing::Wrally | Mixing::Abm => {
                    let value = 0x8000 | ((0x20 + ((pos >> 10) & 0x1F)) << 4);
                    let x = i32::from(pos & 0x3FF) - 0x0F;
                    self.square(usize::from(number & 0x3FFF), (0, 0), 16, (x, y), flip, value);
                }
            }
        }
    }

    /// World Rally's sprites: each pixel is a pen and palette in bits 0 to 7, the priority in
    /// bit 8, a shadow or highlight in bit 9 and its palette in bits 12 to 14.
    fn wrally_sprites(&mut self, list: &[u16]) {
        let (w, h) = self.spec.size;
        for s in (3..0x800 - 4).step_by(4).filter_map(|i| list[i..].first_chunk::<4>()) {
            let abm = self.spec.mixing == Mixing::Abm;
            let (number, colour, pos, flip, y) = if abm {
                let &[y, number, attr, pos] = s;
                if y & 0x8000 != 0 {
                    break;
                }
                let y = 0xF0 - (i32::from(y & 0xFF) - i32::from(y & 0x100));
                (number & 0x3FFF, attr & 0x0F, pos, attr >> 14, y)
            } else {
                let &[attr, _, pos, number] = s;
                let y = i32::from((240 - (attr & 0xFF)) & 0xFF);
                (number & 0x3FFF, (pos >> 10) & 0x0F, pos, attr >> 14, y)
            };
            // World Rally's rule for the priority is not known; this one is MAME's.
            let high = u16::from(if abm { colour < 8 } else { number >= 0x3700 }) << 8;
            let colour = colour << 4;
            let effect = pos & 0x4000 != 0;
            let y = y - self.spec.top as i32;
            let left = (i32::from(pos & 0x3FF) - 0x0F - self.spec.left as i32) & 0x3FF;
            let left = if left > 0x3F0 { left - 0x400 } else { left };
            if left >= w as i32 || y >= h as i32 {
                continue;
            }
            for py in (-y).max(0) as usize..16.min((h as i32 - y) as usize) {
                let pens =
                    self.tiles.row(usize::from(number), if flip & 2 != 0 { 15 - py } else { py });
                if is_empty(pens) {
                    continue;
                }
                let line = &mut self.overlay[(y + py as i32) as usize * w..][..w];
                for px in (-left).max(0) as usize..16.min((w as i32 - left) as usize) {
                    let pen = u16::from(pens[if flip & 1 != 0 { 15 - px } else { px }]);
                    let to = &mut line[(left + px as i32) as usize];
                    if !effect {
                        if pen != 0 {
                            *to = pen | colour | high;
                        }
                    } else if pen >= 8 {
                        let shade = ((pen - 8) << 12) | 0x200;
                        *to = if *to != 0 { *to | shade } else { shade | high };
                    }
                }
            }
        }
    }

    /// Draws the frame into `rgba`.
    pub fn render(&mut self, mem: &VideoMemory, rgba: &mut [u8]) {
        let (w, _) = self.spec.size;
        self.overlay.fill(0);
        if matches!(self.spec.mixing, Mixing::Wrally | Mixing::Abm) {
            self.wrally_sprites(mem.sprites);
        } else {
            self.sprites(mem.sprites);
        }
        let mut lines = [[0u32; LINE]; 2];
        let pixels = rgba.as_chunks_mut::<4>().0;
        for (y, (out, sprites)) in
            pixels.chunks_exact_mut(w).zip(self.overlay.chunks_exact(w)).enumerate()
        {
            let [front, back] = &mut lines;
            self.layer_line(mem, 0, y, front);
            self.layer_line(mem, 1, y, back);
            let under =
                front.iter().zip(back.iter()).map(|(&a, &b)| a.max(b) | ((a | b) & 0xF_0000));
            let pixels = out.iter_mut().zip(sprites).zip(under);
            match self.spec.mixing {
                Mixing::Wrally | Mixing::Abm => {
                    for ((to, &s), under) in pixels {
                        let mut pen = under as usize & 0x3FF;
                        if s != 0 && (s & 0x100 != 0 || under < self.sprite_place) {
                            let own = usize::from(s & 0xFF);
                            if own != 0 || s & 0x200 == 0 {
                                pen = own + 0x200;
                            }
                            pen += usize::from(s >> 12 & 7) << 10;
                        }
                        *to = mem.palette[pen & (mem.palette.len() - 1)];
                    }
                }
                Mixing::Glass => {
                    let picture = y
                        .checked_sub(0x24 - self.spec.top)
                        .and_then(|y| mem.blitter.get(y * 320..(y + 1) * 320))
                        .unwrap_or(&[]);
                    for (x, ((to, &s), under)) in pixels.enumerate() {
                        let pen = if s != 0 {
                            s & 0x3FF
                        } else if under != 0 {
                            under as u16 & 0x3FF
                        } else {
                            match x.checked_sub(0x18).and_then(|x| picture.get(x)) {
                                Some(&pen) => u16::from(pen),
                                None => {
                                    *to = [0, 0, 0, 0xFF];
                                    continue;
                                }
                            }
                        };
                        *to = mem.palette[usize::from(pen)];
                    }
                }
                _ => {
                    for ((to, &s), under) in pixels {
                        let hidden = (under >> 16) & HIDDEN_BY[usize::from(s >> 10) & 7] != 0;
                        let pen = if s != 0 && !hidden { u32::from(s) } else { under };
                        *to = mem.palette[pen as usize & 0x3FF];
                    }
                }
            }
        }
    }
}

/// A palette word of World Rally's, `xBRG_444`.
#[must_use]
pub fn xbrg444(w: u16) -> [u8; 4] {
    let level = |v: u16| ((v & 0xF) as u8) * 17;
    [level(w >> 4), level(w), level(w >> 8), 0xFF]
}

/// The colour decoder for a board's palette words.
#[must_use]
pub fn colour(tiles: TileFormat, w: u16) -> [u8; 4] {
    match tiles {
        TileFormat::Wrally => xbrg444(w),
        _ => xbgr555(w),
    }
}
