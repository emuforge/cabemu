//! The video of Fuuki's FG-2 and FG-3 boards: the FI-002K's three layers, one of them double
//! buffered, and the FI-003K's zooming sprites.
//!
//! A port of MAME 0.289's `src/mame/fuuki/fuukitmap.cpp` and `fuukispr.cpp` (BSD-3-Clause, Luca Elia,
//! David Haywood). The picture is not turned over for a cocktail table.

use cab_gaelco::gaelco::common::{merge, pal5};
use forge_state::{StateIo, Stateful};

use super::kit::{nibbles, rams};
use crate::{ArcadePad, FrameInput};

/// Size of the picture, and the lines of a frame.
pub const SIZE: (usize, usize) = (320, 240);
/// Lines a frame, the picture's first.
pub const LINES: u32 = 256;
/// The line with the level 1 interrupt.
pub const LEVEL_1_LINE: u32 = 248;

/// The order of the layers, front first, by the priority register.
const ORDERS: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
/// The colour behind everything, and where the sprites' and the last layer's colours begin.
const BACKDROP: u16 = 0x1FFF;
const SPRITE_COLOURS: u16 = 0x800;
const LAST_COLOURS: u16 = 0xC00;

/// What differs between the boards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    /// FG-2: 16 colours in the first layer.
    Fg2,
    /// FG-3: 256 colours in both, sprites two frames late with banks of tiles.
    Fg3,
}

/// The tiles, decoded to a pen a byte but for the sprites'.
pub struct Graphics {
    /// The 16x16 tiles of the first two layers and the 8x8 ones of the last.
    layers: [Vec<u8>; 3],
    /// Two pixels a byte, 128 bytes a tile.
    sprites: Vec<u8>,
}

/// Fills `pens` up to a power of two by starting again.
fn whole(mut pens: Vec<u8>, tile: usize) -> Vec<u8> {
    let size = pens.len().max(tile);
    let full = size.next_power_of_two();
    pens.resize(size, 0);
    for i in size..full {
        pens.push(pens[i - size]);
    }
    pens
}

fn packed(rom: &[u8]) -> Vec<u8> {
    rom.as_chunks::<4>().0.iter().flat_map(|b| nibbles(*b)).collect()
}

/// Tiles of 8 bits a pixel: a pixel's high half is in the first word of four and its low half in
/// the second.
fn deep(rom: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(rom.len());
    for b in rom.as_chunks::<4>().0 {
        let n = nibbles(*b);
        out.extend((0..4).map(|x| n[x] << 4 | n[x + 4]));
    }
    out
}

impl Graphics {
    /// Decodes the board's ROMs, their words as the video chips read them.
    #[must_use]
    pub fn new(model: Model, layers: [&[u8]; 3], sprites: Vec<u8>) -> Self {
        let first = if model == Model::Fg2 { packed(layers[0]) } else { deep(layers[0]) };
        Self {
            layers: [whole(first, 256), whole(deep(layers[1]), 256), whole(packed(layers[2]), 64)],
            sprites: whole(sprites, 128),
        }
    }
}

/// The video chips and their RAM.
pub struct Video {
    model: Model,
    graphics: Graphics,
    /// The maps of the first two layers, and both buffers of the last.
    pub vram: Vec<u16>,
    /// The sprites' RAM.
    pub sprites: Vec<u16>,
    /// The sprites a frame and two frames late, the older one second.
    late: [Vec<u16>; 2],
    /// The sprites' bank register, and the same late.
    pub bank: u32,
    late_bank: [u32; 2],
    palette_ram: Vec<u16>,
    palette: Vec<[u8; 4]>,
    /// Scroll y and x of each layer, their offsets, and the interrupt's line at `1C`.
    regs: [u16; 16],
    unknown: [u16; 2],
    priority: u16,
    /// Lines of this frame that are drawn.
    drawn: usize,
    /// Colour numbers, and which layers have a pixel there (bit 0: the last one).
    pixels: Vec<u16>,
    marks: Vec<u8>,
}

impl Video {
    /// The chips of a board.
    #[must_use]
    pub fn new(model: Model, graphics: Graphics) -> Self {
        let late = if model == Model::Fg3 { 0x1000 } else { 0 };
        Self {
            model,
            graphics,
            vram: vec![0; 0x4000],
            sprites: vec![0; 0x1000],
            late: [vec![0; late], vec![0; late]],
            bank: 0,
            late_bank: [0; 2],
            palette_ram: vec![0; 0x2000],
            palette: vec![[0, 0, 0, 0xFF]; 0x2000],
            regs: [0; 16],
            unknown: [0; 2],
            priority: 0,
            drawn: 0,
            pixels: vec![0; SIZE.0 * SIZE.1],
            marks: vec![0; SIZE.0 * SIZE.1],
        }
    }

    /// Power on.
    pub fn reset(&mut self) {
        for words in [&mut self.vram, &mut self.sprites, &mut self.palette_ram] {
            words.fill(0);
        }
        self.late.iter_mut().for_each(|w| w.fill(0));
        self.palette.fill([0, 0, 0, 0xFF]);
        (self.bank, self.late_bank) = (0, [0; 2]);
        (self.regs, self.unknown, self.priority) = ([0; 16], [0; 2], 0);
        self.drawn = 0;
    }

    /// The line whose end interrupts the processor.
    #[must_use]
    pub fn raster_line(&self) -> u32 {
        u32::from(self.regs[14]) % LINES
    }

    /// A word of colour RAM.
    #[must_use]
    pub fn read_palette(&self, word: usize) -> u16 {
        self.palette_ram[word & 0x1FFF]
    }

    /// Writes a word of colour RAM.
    pub fn write_palette(&mut self, word: usize, val: u16, mask: u16) {
        let w = &mut self.palette_ram[word & 0x1FFF];
        merge(w, val, mask);
        self.palette[word & 0x1FFF] = rgb(*w);
    }

    /// Reads the registers: `addr` counts from the first (`8C0000`).
    #[must_use]
    pub fn read_reg(&self, addr: u32) -> u16 {
        match addr {
            0..=0x1F => self.regs[addr as usize >> 1],
            0x1_0000..=0x1_0003 => self.unknown[addr as usize >> 1 & 1],
            0x2_0000..=0x2_0001 => self.priority,
            _ => 0,
        }
    }

    /// Writes the registers: `addr` counts from the first.
    pub fn write_reg(&mut self, addr: u32, val: u16, mask: u16) {
        match addr {
            0..=0x1F => merge(&mut self.regs[addr as usize >> 1], val, mask),
            0x1_0000..=0x1_0003 => merge(&mut self.unknown[addr as usize >> 1 & 1], val, mask),
            0x2_0000..=0x2_0001 => merge(&mut self.priority, val, mask),
            _ => {}
        }
    }

    /// Vertical blank: the sprites and their banks move on.
    pub fn blank(&mut self) {
        if self.model == Model::Fg3 {
            let [young, old] = &mut self.late;
            std::mem::swap(young, old);
            young.copy_from_slice(&self.sprites);
            self.late_bank = [self.bank, self.late_bank[0]];
        }
    }

    /// Draws the layers up to and with line `line`, as the registers are now.
    pub fn draw_to(&mut self, line: usize) {
        let end = (line + 1).min(SIZE.1);
        if self.drawn >= end {
            return;
        }
        let order = ORDERS[usize::from(self.priority & 15).min(5)];
        let mut pixels = std::mem::take(&mut self.pixels);
        let mut marks = std::mem::take(&mut self.marks);
        let lines = pixels.as_chunks_mut::<{ SIZE.0 }>().0.iter_mut();
        for (y, (line, marks)) in
            lines.zip(marks.as_chunks_mut::<{ SIZE.0 }>().0).enumerate().take(end).skip(self.drawn)
        {
            line.fill(BACKDROP);
            marks.fill(0);
            for (n, &layer) in order.iter().rev().enumerate() {
                self.layer(layer, y, line, marks, 1 << n);
            }
        }
        (self.pixels, self.marks) = (pixels, marks);
        self.drawn = end;
    }

    /// Where layer `layer` starts on the screen: x and y.
    fn scroll(&self, layer: usize) -> (usize, usize) {
        let r = &self.regs;
        let reg = |n: usize| r[layer * 2 + n];
        if layer == 2 {
            let x = reg(1).wrapping_add(if self.model == Model::Fg2 { 0x10 } else { 0 });
            return (usize::from(x), usize::from(reg(0)));
        }
        let (dy, dx) = (r[6].wrapping_sub(0x1F3), r[7].wrapping_sub(0x3F6));
        (usize::from(reg(1).wrapping_add(dx)), usize::from(reg(0).wrapping_add(dy)))
    }

    fn layer(
        &self,
        layer: usize,
        y: usize,
        line: &mut [u16; SIZE.0],
        marks: &mut [u8; SIZE.0],
        mark: u8,
    ) {
        let (x, scroll_y) = self.scroll(layer);
        let y = y + scroll_y;
        let size: usize = if layer == 2 { 8 } else { 16 };
        let shift = size.trailing_zeros();
        let buffer = if layer == 2 { usize::from(self.regs[15] >> 6 & 1) } else { 0 };
        let row = (y >> shift & 31) * 128;
        let map = &self.vram[(layer + buffer) * 0x1000 + row..][..128];
        let tiles = &self.graphics.layers[layer];
        let last = tiles.len() - 1;
        let clear = if layer == 1 || layer == 0 && self.model == Model::Fg3 { 0xFF } else { 0x0F };
        let fine = y & (size - 1);
        let mut at = 0;
        let mut x = x & ((size * 64) - 1);
        while at < SIZE.0 {
            let cell = x >> shift & 63;
            let (code, attr) = (usize::from(map[cell * 2]), map[cell * 2 + 1]);
            let skip = x & (size - 1);
            let run = (size - skip).min(SIZE.0 - at);
            let y = if attr & 0x80 != 0 { size - 1 - fine } else { fine };
            let first = (code * size * size + y * size) & last;
            let pens = &tiles[first..first + size];
            let colour = attr & 0x3F;
            let base = match (layer, self.model) {
                (0, Model::Fg2) => colour << 4,
                (1, Model::Fg2) => 0x400 + (colour << 4),
                (2, _) => LAST_COLOURS + (colour << 4),
                _ => (layer as u16) << 10 | (colour >> 4) << 8,
            };
            let out = line[at..at + run].iter_mut().zip(&mut marks[at..at + run]);
            if attr & 0x40 != 0 {
                put(out, pens[..size - skip].iter().rev(), clear, base, mark);
            } else {
                put(out, pens[skip..].iter(), clear, base, mark);
            }
            at += run;
            x += run;
        }
    }

    /// Ends the picture: the rest of the layers, the sprites, and the colours as they are now.
    pub fn finish(&mut self, rgba: &mut [u8]) {
        self.draw_to(SIZE.1 - 1);
        self.draw_sprites();
        self.drawn = 0;
        let Some(palette) = self.palette.first_chunk::<0x2000>() else { return };
        for (to, &pen) in rgba.as_chunks_mut::<4>().0.iter_mut().zip(&self.pixels) {
            *to = palette[usize::from(pen & 0x1FFF)];
        }
    }

    /// A frame without its picture.
    pub fn skip(&mut self) {
        self.drawn = 0;
    }

    /// Draws the list from its last sprite on: what is drawn first stays in front.
    fn draw_sprites(&mut self) {
        let late = self.model == Model::Fg3;
        let list = std::mem::take(if late { &mut self.late[1] } else { &mut self.sprites });
        for s in list.as_chunks::<4>().0.iter().rev() {
            if s[0] & 0x400 == 0 {
                self.sprite(*s);
            }
        }
        *(if late { &mut self.late[1] } else { &mut self.sprites }) = list;
    }

    fn sprite(&mut self, [head_x, head_y, attr, code]: [u16; 4]) {
        let mut code = usize::from(code);
        if self.model == Model::Fg3 {
            let bank = self.late_bank[1] >> (16 + (code >> 14) * 4) & 15;
            code = code & 0x3FFF | (bank as usize) << 14;
        }
        let place = |w: u16| i32::from(w & 0x1FF) - i32::from(w & 0x200);
        let (sx, sy) = (place(head_x), place(head_y));
        let across = i32::from(head_x >> 12) + 1;
        let down = i32::from(head_y >> 12) + 1;
        let (flip_x, flip_y) = (head_x & 0x800 != 0, head_y & 0x800 != 0);
        let zoom = |z: u16| 128 - i32::from(z & 15) * 4;
        let (zoom_x, zoom_y) = (zoom(attr >> 12), zoom(attr >> 8));
        // Zoomed tiles are half a pixel wider each way than their steps, so that no gaps show.
        let size = |z: i32| if zoom_x == 128 && zoom_y == 128 { 16 } else { (z + 12) >> 3 };
        let (w, h) = (size(zoom_x), size(zoom_y));
        // Marks of the layers that hide it, by its priority.
        let hidden = [0u8, 0b100, 0b110, 0b111][usize::from(attr >> 6 & 3)];
        let colour = SPRITE_COLOURS + ((attr & 0x3F) << 4);
        for row in 0..down {
            let y = sy + (if flip_y { down - 1 - row } else { row }) * zoom_y / 8;
            if y >= SIZE.1 as i32 || y + h <= 0 {
                code += across as usize;
                continue;
            }
            for column in 0..across {
                let x = sx + (if flip_x { across - 1 - column } else { column }) * zoom_x / 8;
                if x < SIZE.0 as i32 && x + w > 0 {
                    self.tile(code, (x, y), (w, h), (flip_x, flip_y), colour, hidden);
                }
                code += 1;
            }
        }
    }

    fn tile(
        &mut self,
        code: usize,
        (x, y): (i32, i32),
        (w, h): (i32, i32),
        (flip_x, flip_y): (bool, bool),
        colour: u16,
        hidden: u8,
    ) {
        let first = (code * 128) & (self.graphics.sprites.len() - 1);
        let Some(tile) = self.graphics.sprites[first..].first_chunk::<128>() else { return };
        if tile.iter().all(|&b| b == 0xFF) {
            return;
        }
        let (step_x, step_y) = ((16 << 16) / w, (16 << 16) / h);
        let columns = (-x).max(0)..w.min(SIZE.0 as i32 - x);
        for line in (-y).max(0)..h.min(SIZE.1 as i32 - y) {
            let line_from = if flip_y { h - 1 - line } else { line };
            let from = (line_from * step_y) >> 16;
            let Some(pens) = tile[from as usize * 8..].first_chunk::<8>() else { return };
            if u64::from_ne_bytes(*pens) == u64::MAX {
                continue;
            }
            let start = ((y + line) * SIZE.0 as i32 + x + columns.start) as usize;
            let len = columns.len();
            let pixels = self.pixels[start..start + len].iter_mut();
            for (column, (to, mark)) in
                columns.clone().zip(pixels.zip(&mut self.marks[start..start + len]))
            {
                let from = if flip_x { w - 1 - column } else { column };
                let from = ((from * step_x) >> 16) as usize;
                let two = pens[from >> 1];
                let pen = if from & 1 == 0 { two >> 4 } else { two & 15 };
                if pen != 15 && *mark & 0x80 == 0 {
                    if *mark & hidden == 0 {
                        *to = colour | u16::from(pen);
                    }
                    // A hidden sprite hides those behind it too.
                    *mark |= 0x80;
                }
            }
        }
    }
}

/// Puts a run of pens over `out` where they are not `clear`.
#[inline(always)]
fn put<'a>(
    out: impl Iterator<Item = (&'a mut u16, &'a mut u8)>,
    pens: impl Iterator<Item = &'a u8>,
    clear: u8,
    base: u16,
    mark: u8,
) {
    for ((to, marks), &pen) in out.zip(pens) {
        let seen = pen != clear;
        *to = if seen { base + u16::from(pen) } else { *to };
        *marks |= if seen { mark } else { 0 };
    }
}

/// The system and stick words of either board; `slots` has the bits of the two coin switches and the
/// service coin, which the games place in their own way.
#[must_use]
pub fn controls(input: &FrameInput, buttons: usize, slots: [u16; 3]) -> (u16, u16) {
    const KEYS: [u16; 8] = [
        ArcadePad::UP,
        ArcadePad::DOWN,
        ArcadePad::LEFT,
        ArcadePad::RIGHT,
        ArcadePad::BTN1,
        ArcadePad::BTN2,
        ArcadePad::BTN3,
        ArcadePad::BTN4,
    ];
    let stick = |pad: ArcadePad| {
        KEYS.iter()
            .take(4 + buttons)
            .enumerate()
            .fold(0xFFu16, |held, (bit, &key)| if pad.has(key) { held & !(1 << bit) } else { held })
    };
    let [p1, p2] = [input.pads[0], input.pads[1]];
    let system = [
        (slots[0], p1.has(ArcadePad::COIN)),
        (slots[1], p2.has(ArcadePad::COIN)),
        (0x010, p1.has(ArcadePad::START)),
        (0x020, p2.has(ArcadePad::START)),
        (slots[2], p1.has(ArcadePad::SERVICE)),
    ];
    let system = system.iter().fold(0xFFFF, |w, &(bit, on)| if on { w & !bit } else { w });
    (system, stick(p1) | stick(p2) << 8)
}

/// Opaque RGBA for an `xRGB_555` word.
const fn rgb(w: u16) -> [u8; 4] {
    [pal5(w >> 10), pal5(w >> 5), pal5(w), 0xFF]
}

impl Stateful for Video {
    fn state(&mut self, io: &mut StateIo) {
        let [young, old] = &mut self.late;
        let parts = &mut [&mut self.vram, &mut self.sprites, &mut self.palette_ram, young, old];
        if !rams(io, parts) {
            return;
        }
        self.bank.state(io);
        self.late_bank.state(io);
        self.regs.state(io);
        self.unknown.state(io);
        self.priority.state(io);
        if io.loading() {
            self.drawn = 0;
            for (to, &w) in self.palette.iter_mut().zip(&self.palette_ram) {
                *to = rgb(w);
            }
        }
    }
}
