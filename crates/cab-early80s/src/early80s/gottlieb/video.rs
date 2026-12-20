//! Gottlieb's video: a 32x32 map of 8x8 tiles from RAM or ROM, 64 sprites of 16x16, and 16
//! colours from a palette RAM, 256x240 shown of 318x256.

use forge_state::{StateIo, Stateful};

/// Pixels across.
pub const WIDTH: usize = 256;
/// Lines shown.
pub const HEIGHT: usize = 240;

/// The resistors behind the four bits of a colour, bit 0 first, and the one to ground.
const LADDER: [f64; 4] = [2000.0, 1000.0, 470.0, 240.0];
const PULL_DOWN: f64 = 180.0;

/// Which half of the tile codes the RAM draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileSource {
    /// All from ROM.
    Rom,
    /// All from RAM.
    Ram,
    /// Codes below 0x40 from RAM, the others from ROM (Screw Loose).
    RamBelow40,
    /// Codes from 0x80 from RAM, the others from ROM (Video Vince).
    RamFrom80,
}

/// The video board.
#[derive(Clone, Debug)]
pub struct Video {
    source: TileSource,
    /// The map.
    pub map: Box<[u8; 0x400]>,
    /// The tile RAM as the CPU sees it.
    pub chars: Box<[u8; 0x1000]>,
    sprites: Box<[u8; 0x100]>,
    palette: [u8; 0x20],
    /// The map is in front of the sprites.
    map_in_front: bool,
    flip: [bool; 2],
    sprite_bank: u8,
    rgba: [[u8; 4]; 16],
    /// Tiles as a pixel a byte: 256 of ROM, then 128 of RAM.
    tiles: Box<[[u8; 64]]>,
    /// Sprites as a pixel a byte, and the rows of each with anything in them.
    sprite_pixels: Box<[[u8; 16]]>,
    frame: Vec<u8>,
    /// Lines of this frame drawn so far.
    drawn: usize,
}

/// The level of a colour's four bits, 0 to 255: the ladder's share of full scale.
fn level(bits: u8) -> u8 {
    let on: f64 = (0..4).filter(|i| bits >> i & 1 != 0).map(|i| 1.0 / LADDER[i]).sum();
    let all: f64 = LADDER.iter().map(|r| 1.0 / r).sum();
    // The pull-down loads every combination alike, so only the proportions are left.
    let total = all + 1.0 / PULL_DOWN;
    ((on / total) / (all / total) * 255.0 + 0.5) as u8
}

impl Video {
    /// The board with its tile and sprite ROMs.
    #[must_use]
    pub fn new(tile_rom: &[u8], sprite_rom: &[u8], source: TileSource) -> Self {
        let mut tiles = vec![[0; 64]; 256 + 128].into_boxed_slice();
        for (i, &b) in tile_rom.iter().take(0x2000).enumerate() {
            let t = &mut tiles[i / 32];
            t[i % 32 * 2] = b >> 4;
            t[i % 32 * 2 + 1] = b & 15;
        }
        let plane = sprite_rom.len() / 4;
        let count = (plane / 32).next_power_of_two().max(256);
        let mut sprite_pixels = vec![[0; 16]; count * 16].into_boxed_slice();
        for (row, out) in sprite_pixels.iter_mut().enumerate().take(plane / 2) {
            for (x, px) in out.iter_mut().enumerate() {
                for p in 0..4 {
                    let b = sprite_rom[p * plane + row * 2 + x / 8];
                    *px = *px << 1 | (b >> (7 - x % 8) & 1);
                }
            }
        }
        Self {
            source,
            map: Box::new([0; 0x400]),
            chars: Box::new([0; 0x1000]),
            sprites: Box::new([0; 0x100]),
            palette: [0; 0x20],
            map_in_front: false,
            flip: [false; 2],
            sprite_bank: 0,
            rgba: [[0, 0, 0, 255]; 16],
            tiles,
            sprite_pixels,
            frame: vec![0; WIDTH * HEIGHT * 4],
            drawn: 0,
        }
    }

    /// A write to the tile RAM.
    pub fn write_char(&mut self, at: usize, value: u8) {
        self.chars[at] = value;
        let t = &mut self.tiles[256 + at / 32];
        t[at % 32 * 2] = value >> 4;
        t[at % 32 * 2 + 1] = value & 15;
    }

    /// A write to the sprite RAM, which the CPU cannot read.
    pub fn write_sprite(&mut self, at: usize, value: u8) {
        self.sprites[at] = value;
    }

    /// A write to the palette: green and blue in the even byte, red in the odd one.
    pub fn write_palette(&mut self, at: usize, value: u8) {
        self.palette[at] = value;
        let (gb, r) = (self.palette[at & !1], self.palette[at | 1]);
        self.rgba[at / 2] = [level(r & 15), level(gb >> 4), level(gb & 15), 255];
    }

    /// The control latch: bit 0 puts the map in front, bits 1 and 2 turn the picture.
    /// `true` when the lines above must be drawn first ([`Self::draw_to`]).
    #[must_use]
    pub fn control_changes_order(&self, value: u8) -> bool {
        self.map_in_front != (value & 1 != 0)
    }

    /// Sets the control latch.
    pub fn set_control(&mut self, value: u8) {
        self.map_in_front = value & 1 != 0;
        self.flip = [value & 2 != 0, value & 4 != 0];
    }

    /// Chooses the sprites' ROM half (Q*bert's Qubes).
    pub fn set_sprite_bank(&mut self, bank: u8) {
        self.sprite_bank = bank & 1;
    }

    /// Starts a frame.
    pub fn begin_frame(&mut self) {
        self.drawn = 0;
    }

    /// The picture.
    #[must_use]
    pub fn frame(&self) -> &[u8] {
        &self.frame
    }

    /// Draws the lines up to `line` that are not drawn yet.
    pub fn draw_to(&mut self, line: usize) {
        let (from, to) = (self.drawn, line.min(HEIGHT));
        if from >= to {
            return;
        }
        self.drawn = to;
        // Most sprites are parked off the lines drawn: their list is made once, in order.
        let mut list = [(0i32, 0i32, 0usize); 64];
        let mut n = 0;
        for s in self.sprites.as_chunks::<4>().0 {
            let code = usize::from(!s[2]) + 256 * usize::from(self.sprite_bank);
            let mut x = i32::from(s[1]) - 4;
            let mut y = i32::from(s[0]) - 13;
            if self.flip[0] {
                x = 233 - x;
            }
            if self.flip[1] {
                y = 228 - y;
            }
            if y < to as i32 && y + 16 > from as i32 && x + 16 > 8 {
                list[n] = (x, y, code & (self.sprite_pixels.len() / 16 - 1));
                n += 1;
            }
        }
        for y in from..to {
            let mut pens = [0u8; WIDTH];
            if !self.map_in_front {
                self.map_line(y, |x, row: &[u8; 8]| pens[x..x + 8].copy_from_slice(row));
            }
            for &(sx, sy, code) in &list[..n] {
                let dy = y as i32 - sy;
                if !(0..16).contains(&dy) {
                    continue;
                }
                let dy = if self.flip[1] { 15 - dy } else { dy } as usize;
                let row = self.sprite_pixels[code * 16 + dy];
                if row == [0; 16] {
                    continue;
                }
                // The hardware shows no sprite in the first eight pixels.
                let first = (8 - sx).max(0);
                let end = (WIDTH as i32 - sx).min(16);
                for i in first..end {
                    let pen = row[if self.flip[0] { 15 - i } else { i } as usize];
                    if pen != 0 {
                        pens[(sx + i) as usize] = pen;
                    }
                }
            }
            if self.map_in_front {
                self.map_line(y, |x, row: &[u8; 8]| {
                    if *row != [0; 8] {
                        for (p, &v) in pens[x..x + 8].iter_mut().zip(row) {
                            if v != 0 {
                                *p = v;
                            }
                        }
                    }
                });
            }
            let out = &mut self.frame[y * WIDTH * 4..(y + 1) * WIDTH * 4];
            for (px, pen) in out.as_chunks_mut::<4>().0.iter_mut().zip(pens) {
                *px = self.rgba[usize::from(pen & 15)];
            }
        }
    }

    /// Gives `put` the map's 32 tile rows on line `y` with where each starts.
    #[inline(always)]
    fn map_line(&self, y: usize, mut put: impl FnMut(usize, &[u8; 8])) {
        let y = if self.flip[1] { HEIGHT - 1 - y } else { y };
        let codes: &[u8] = &self.map[y / 8 * 32..y / 8 * 32 + 32];
        for (col, &code) in codes.iter().enumerate() {
            let in_ram = match self.source {
                TileSource::Rom => false,
                TileSource::Ram => true,
                TileSource::RamBelow40 => code < 0x40,
                TileSource::RamFrom80 => code >= 0x80,
            };
            let tile = if in_ram { 256 + usize::from(code & 0x7F) } else { usize::from(code) };
            let mut row: [u8; 8] = self.tiles[tile].as_chunks::<8>().0[y % 8];
            if self.flip[0] {
                row.reverse();
                put((31 - col) * 8, &row);
            } else {
                put(col * 8, &row);
            }
        }
    }
}

impl Stateful for Video {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GVID", 1, |io, _| {
            self.map.state(io);
            self.chars.state(io);
            self.sprites.state(io);
            self.palette.state(io);
            self.map_in_front.state(io);
            self.flip.state(io);
            self.sprite_bank.state(io);
        });
        if io.loading() {
            for at in 0..self.chars.len() {
                self.write_char(at, self.chars[at]);
            }
            for at in 0..self.palette.len() {
                self.write_palette(at, self.palette[at]);
            }
            self.drawn = HEIGHT;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_follow_the_resistors() {
        assert_eq!([level(0), level(15)], [0, 255]);
        // 1/240 of 1/2000 + 1/1000 + 1/470 + 1/240.
        assert_eq!(level(8), 136);
        assert!(level(1) < level(2) && level(2) < level(4) && level(7) < level(8));
    }

    /// A board with tile 1 all pen 5 and sprite 0 all pen 9, and grey colours.
    fn board() -> Video {
        let mut tiles = vec![0; 0x2000];
        tiles[32..64].fill(0x55);
        let mut sprites = vec![0; 0x8000];
        sprites[..32].fill(0xFF);
        sprites[0x6000..0x6020].fill(0xFF);
        let mut v = Video::new(&tiles, &sprites, TileSource::Rom);
        for pen in 0..16 {
            v.write_palette(pen * 2 + 1, pen as u8);
        }
        v
    }

    fn red(v: &Video, x: usize, y: usize) -> u8 {
        v.frame()[(y * WIDTH + x) * 4]
    }

    #[test]
    fn sprites_are_clipped_at_eight_pixels_and_go_behind_the_map_when_told() {
        let mut v = board();
        v.map.fill(1);
        for (at, b) in [23, 4, 0xFF].into_iter().enumerate() {
            v.write_sprite(at, b);
        }
        v.begin_frame();
        v.draw_to(HEIGHT);
        assert_eq!(red(&v, 7, 10), level(5));
        assert_eq!(red(&v, 8, 10), level(9));
        assert_eq!(red(&v, 15, 25), level(9));
        assert_eq!(red(&v, 16, 10), level(5));
        v.set_control(1);
        v.begin_frame();
        v.draw_to(HEIGHT);
        assert_eq!(red(&v, 8, 10), level(5));
    }

    #[test]
    fn the_order_can_change_in_the_middle_of_the_picture() {
        let mut v = board();
        v.map.fill(1);
        for (at, b) in [23, 4, 0xFF].into_iter().enumerate() {
            v.write_sprite(at, b);
        }
        v.begin_frame();
        assert!(v.control_changes_order(1));
        v.draw_to(15);
        v.set_control(1);
        v.draw_to(HEIGHT);
        assert_eq!(red(&v, 8, 14), level(9));
        assert_eq!(red(&v, 8, 15), level(5));
    }
}
