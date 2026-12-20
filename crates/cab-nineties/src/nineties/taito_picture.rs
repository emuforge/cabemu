//! The picture of Taito's boards with a TC0480SCP: its five layers with sprites between them, which are
//! drawn from 16x16 tiles of any size.
//!
//! From MAME 0.289's `src/mame/taito/slapshot_v.cpp` (BSD-3-Clause, David Graves) and
//! `gunbustr.cpp` (BSD-3-Clause, Bryan McPhail, David Graves).

use cab_sched::Framebuffer;
use cab_taito::taito::chips::Tc0480Scp;

/// Width of the picture, and its first line in the chip's coordinates.
pub const WIDTH: usize = 320;
pub const TOP: usize = 16;

/// Set in a pixel's priority where a sprite's pixel was.
const TAKEN: u8 = 0x80;

/// A tile of a sprite on the screen.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    /// Its place among the tiles.
    pub code: usize,
    /// The first of its pens.
    pub pens: u16,
    /// Mirrored across and down.
    pub flip: (bool, bool),
    /// Left and top in the chip's coordinates, width and height.
    pub place: (i32, i32),
    pub size: (i32, i32),
    /// A bit for each combination of layers (bit 0 of its number is the lowest one) that hides it.
    pub hidden: u16,
}

/// Pens and priorities of a picture.
pub struct Picture {
    height: usize,
    pens: Vec<u16>,
    priority: Vec<u8>,
}

impl Picture {
    /// A picture `height` lines high.
    #[must_use]
    pub fn new(height: usize) -> Self {
        Self { height, pens: vec![0; WIDTH * height], priority: vec![0; WIDTH * height] }
    }

    /// Starts a picture over with pen 0.
    pub fn clear(&mut self) {
        self.pens.fill(0);
        self.priority.fill(0);
    }

    /// Draws `layer` of `chip` and marks its pixels with `bits`.
    pub fn layer(&mut self, chip: &Tc0480Scp, layer: usize, opaque: bool, bits: u8) {
        let (pens, priority) = (&mut self.pens, &mut self.priority);
        let top = TOP as i32;
        chip.draw_layer(pens, priority, WIDTH, self.height, 0, top, layer, opaque, bits, 0xFF);
    }

    /// Draws `pieces`, the last of which is in front, from 16x16 tiles in `tiles`.
    pub fn sprites(&mut self, tiles: &[u8], pieces: &[Piece]) {
        let count = (tiles.len() / 256).max(1);
        for p in pieces.iter().rev() {
            let (w, h) = p.size;
            let (x0, y0) = (p.place.0, p.place.1 - TOP as i32);
            let (left, right) = (x0.max(0), (x0 + w).min(WIDTH as i32));
            let (top, bottom) = (y0.max(0), (y0 + h).min(self.height as i32));
            if w <= 0 || h <= 0 || left >= right || top >= bottom {
                continue;
            }
            let (across, down) = ((16 << 16) / w, (16 << 16) / h);
            let tile = &tiles[p.code % count * 256..][..256];
            for y in top..bottom {
                let v = if p.flip.1 { h - 1 - (y - y0) } else { y - y0 };
                let row = &tile[((v * down) >> 16 & 15) as usize * 16..][..16];
                let first = y as usize * WIDTH;
                for x in left..right {
                    let u = if p.flip.0 { w - 1 - (x - x0) } else { x - x0 };
                    let pen = row[((u * across) >> 16 & 15) as usize];
                    let at = first + x as usize;
                    let layers = self.priority[at];
                    if pen != 0 && layers & TAKEN == 0 {
                        if p.hidden >> (layers & 15) & 1 == 0 {
                            self.pens[at] = p.pens + u16::from(pen);
                        }
                        self.priority[at] = layers | TAKEN;
                    }
                }
            }
        }
    }

    /// Puts the picture on the screen.
    pub fn show(&self, colours: &[[u8; 4]], fb: &mut Framebuffer) {
        for (to, &pen) in fb.rgba_mut().as_chunks_mut::<4>().0.iter_mut().zip(&self.pens) {
            *to = colours[usize::from(pen) % colours.len()];
        }
    }
}

/// The layers' combinations that hide a sprite of priority `sprite`, where `layers` are the priorities of
/// the four layers from the lowest one up.
#[must_use]
pub fn hidden_by(sprite: u8, layers: [u8; 4]) -> u16 {
    const WITH: [u16; 4] = [0xAAAA, 0xCCCC, 0xF0F0, 0xFF00];
    layers.iter().zip(WITH).fold(
        0,
        |hidden, (&layer, with)| {
            if sprite < layer { hidden | with } else { hidden }
        },
    )
}
