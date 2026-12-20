//! Excellent System's sprite chip: 512 sprites of 16x16 tiles in a byte-wide RAM, copied at vertical blank. A
//! sprite is a chain of up to eight tiles across or down.
//!
//! A port of MAME 0.289's `src/mame/excellent/excellent_spr.cpp` (BSD-3-Clause, David Haywood).

use forge_state::{StateIo, Stateful};

use super::canvas::{Canvas, Cell, Layout, Tiles};

/// The chip's RAM and the copy that it draws.
pub struct Sprites {
    /// What the 68000 writes.
    pub ram: Box<[u8; 0x1000]>,
    shown: Box<[u8; 0x1000]>,
    tiles: Tiles,
}

impl Sprites {
    /// The chip with its tiles in `rom`.
    #[must_use]
    pub fn new(rom: &[u8]) -> Self {
        let columns: [usize; 16] = std::array::from_fn(|x| x);
        let lines: [usize; 16] = std::array::from_fn(|y| y * 64);
        let layout =
            Layout { planes: &[48, 16, 32, 0], columns: &columns, lines: &lines, step: 1024 };
        Self {
            ram: Box::new([0; 0x1000]),
            shown: Box::new([0; 0x1000]),
            tiles: Tiles::new(rom, &layout, rom.len() / 128),
        }
    }

    /// Vertical blank: the chip takes what it draws from its RAM.
    pub fn latch(&mut self) {
        *self.shown = *self.ram;
    }

    /// Power on.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.shown.fill(0);
    }

    /// Draws the sprites from the last to the first, so that an earlier one is in front, in colours from `base`.
    /// `hidden` gives the marks that a sprite of a colour is behind. Sprites can turn over across (`flip`), and
    /// show again 256 lines lower (`wrap`).
    pub fn draw(
        &self,
        canvas: &mut Canvas,
        base: u16,
        hidden: impl Fn(u8) -> u32,
        flip: bool,
        wrap: bool,
    ) {
        for e in self.shown.as_chunks::<8>().0.iter().rev() {
            if e[4] & 0x80 != 0 {
                continue;
            }
            let code = usize::from(u16::from_le_bytes([e[5], e[6]]) & 0x3FFF);
            let x = i32::from(i16::from_le_bytes([e[0], e[1]]));
            let y = i32::from(i16::from_le_bytes([e[2], e[3]]));
            let colour = e[7] & 15;
            let chain = i32::from(e[4] & 7);
            let down = e[4] & 8 != 0;
            let turned = (flip && e[4] & 0x20 != 0, e[4] & 0x10 != 0);
            let (mut at_x, mut at_y) = (x, y);
            if down && turned.1 {
                at_y += chain * 16;
            }
            if !down && turned.0 {
                at_x += chain * 16;
            }
            let mask = hidden(colour);
            let pens = base + u16::from(colour) * 16;
            for code in code..=code + chain as usize {
                let tile = Cell { code, pens, flip: turned };
                canvas.sprite(&self.tiles, tile, (at_x, at_y), 0, Some(mask));
                if wrap {
                    canvas.sprite(&self.tiles, tile, (at_x, at_y + 256), 0, Some(mask));
                }
                let step = if (down && turned.1) || (!down && turned.0) { -16 } else { 16 };
                if down {
                    at_y += step;
                } else {
                    at_x += step;
                }
            }
        }
    }
}

impl Stateful for Sprites {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.ram[..]);
        io.bytes(&mut self.shown[..]);
    }
}
