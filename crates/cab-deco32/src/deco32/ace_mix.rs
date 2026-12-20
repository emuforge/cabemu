//! Night Slashers' and Tattoo Assassins' picture: the playfields, two layers of sprites and a
//! blended playfield put together with the 99 "ACE"'s alpha values.
//!
//! From MAME 0.289's `fghthist_v.cpp` (BSD-3-Clause, Bryan McPhail), whose rules come from watching
//! the games; the ones marked there as not verified are the same here.

use cab_dataeast::dataeast::shared::DecoAce;

use super::video::{Line, WIDTH, blend};

/// A line's layers.
pub struct Layers<'a> {
    /// The playfields that are not blended, with bits 0, 1 and 2 for back, middle and front.
    pub tiles: &'a Line,
    /// The playfield that is blended over them, if one is.
    pub glass: Option<&'a Line>,
    /// Each sprite chip's layer: a colour byte and a pen.
    pub sprites: [&'a [u16]; 2],
    /// The text, over everything.
    pub text: &'a Line,
    /// Palette index where each sprite chip's colours start.
    pub base: [u16; 2],
    /// Layer control: bit 0 changes the two nearer playfields' order, bit 2 says which colours fade.
    pub control: u8,
}

/// Puts a line together into `out`, by Tattoo Assassins' rules when `TATTOO` and else Night Slashers'.
/// `pens` holds 2,048 faded colours and the same unfaded.
pub fn line<const TATTOO: bool>(out: &mut [[u8; 4]], l: &Layers<'_>, ace: &DecoAce, pens: &[u32]) {
    let pens: &[u32; 4096] = pens.first_chunk().expect("4,096 colours");
    let colour = |i: u16| pens[usize::from(i & 0xFFF)];
    // The alpha of each of the second chip's colours, and of the blended playfield's.
    let object: [u32; 64] = std::array::from_fn(|c| {
        let c = c as u8;
        u32::from(ace.get_alpha(match (TATTOO, c & 8 != 0) {
            (true, _) => c / 8,
            (_, true) => 4 + (c & 3) / 2,
            _ => (c & 15) / 2,
        }))
    });
    let tile: [u32; 16] = std::array::from_fn(|c| u32::from(ace.get_alpha(0x17 + c as u8 / 2)));
    let unfaded = if (l.control & 4 == 0) != TATTOO { 0x800 } else { 0 };
    let swapped = l.control & 1 != 0;
    let [first, second] = [&l.sprites[0][..WIDTH], &l.sprites[1][..WIDTH]];
    for x in 0..WIDTH {
        let text = l.text.pens[x];
        if text & 0xF != 0 {
            out[x] = colour(text).to_le_bytes();
            continue;
        }
        let (a, b) = (first[x], second[x]);
        let glass = l.glass.map_or(0, |g| g.pens[x]);
        let mut dest = colour(l.tiles.pens[x]);
        if (a | b) & 0xFF == 0 && glass & 0xF == 0 {
            out[x] = dest.to_le_bytes();
            continue;
        }
        let under = l.tiles.pri[x];
        let (has_a, has_b) = (a & 0xFF != 0, b & 0xFF != 0);
        let (pri_a, pri_b) = (a >> 13 & 3, b >> 13 & 3);
        let mut fade = 0;
        if has_a {
            // 0 and 1: over all; 2: under the front playfield, unless that is blended; 3: under the
            // middle one too.
            let shown = match pri_a {
                0 | 1 => true,
                2 => l.glass.is_some() || under < 4,
                _ => under < 2,
            };
            if shown {
                let pen = (a & 0xFF) + (a >> 8 & 0xF) * 32;
                dest = colour(l.base[0] + (unfaded | pen));
                fade = unfaded;
            }
        }
        if has_b {
            let alpha_bit = b & 0x8000 != 0;
            let shown = match (alpha_bit, pri_b) {
                (true, 0) => {
                    (!has_a || pri_a == 3)
                        && (!swapped || under < 4 || (l.glass.is_some() && glass & 0xF == 0))
                }
                (true, 1) => {
                    (!swapped || under < 4)
                        && (!has_a || pri_a == 3 || (pri_a == 2 && (TATTOO || !swapped)))
                }
                (false, 0) => !has_a || pri_a != 0,
                _ => true,
            };
            if shown {
                let c = b >> 8 & 0xF;
                let alpha = if TATTOO || !alpha_bit || b & 0x1000 == 0 {
                    object[usize::from(b >> 8 & 0x3F)]
                } else {
                    0xFF
                };
                let pen = (b & 0xFF) + c * 16;
                dest = blend(dest, colour(l.base[1] + (fade | pen)), alpha);
            }
        }
        if glass & 0xF != 0 && (!has_a || pri_a >= 2) && (!has_b || pri_b >= 2 || b & 0x8000 != 0) {
            let alpha = tile[usize::from(glass >> 4 & 0xF)];
            dest = blend(dest, colour(fade | glass), alpha);
        }
        out[x] = dest.to_le_bytes();
    }
}
