//! Data East Karnov-style sprite generator (`deckarn`).
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `deckarn.cpp`, `deckarn.h`.

use cab_sched::Palette;
use forge_state::{StateIo, Stateful};

use super::decmxc06::blit_16x16;
use super::gfx::{DecoScreen, DecodedGfx};

/// Emulated Data East Karnov-style sprite generator used by `karnov` (`karnov`, `wndrplnt`,
/// `chelnov`) and `dec8` (`gondo`, `srdarwin`, `lastmisn`, `shackled`, `csilver`, `meikyuh`,
/// `garyoret`, `makyosen`).
#[derive(Clone, Debug, Default)]
pub struct DecoKarnSprites {
    /// Global screen flip state.
    pub flip_screen: bool,
}

impl DecoKarnSprites {
    /// Creates a new Karnov-style sprite generator.
    #[must_use]
    pub const fn new() -> Self {
        Self { flip_screen: false }
    }

    /// Resets dynamic state.
    pub fn reset(&mut self) {
        self.flip_screen = false;
    }

    /// Draws Karnov-format sprites from 16-bit `spriteram` onto `screen`.
    ///
    /// - `col_base`: palette entry base offset for sprites.
    /// - `y_clip_top`: visible screen top offset (normally `8` or `16`).
    /// - `colpri_cb`: optional callback modifying `colour` and setting `pri_mask`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_sprites<F>(
        &self,
        screen: &mut DecoScreen,
        palette: &Palette,
        gfx: &DecodedGfx,
        spriteram: &[u16],
        col_base: usize,
        y_clip_top: i32,
        mut colpri_cb: Option<F>,
    ) where
        F: FnMut(&mut u32, &mut u8),
    {
        if gfx.count == 0 || spriteram.len() < 4 {
            return;
        }
        let size = (spriteram.len() & !3) as isize;
        let use_prio = colpri_cb.is_some();
        let mut offs: isize = if use_prio { size - 4 } else { 0 };
        let end: isize = if use_prio { -4 } else { size };
        let inc: isize = if use_prio { -4 } else { 4 };

        while offs != end {
            let o = offs as usize;
            let data0 = spriteram[o];
            if (data0 & 0x8000) == 0 {
                offs += inc;
                continue;
            }
            let data1 = spriteram[o + 1];
            if (data1 & 1) == 0 {
                offs += inc;
                continue;
            }
            let data3 = spriteram[o + 3];
            let mut colour = u32::from(data3 >> 12);
            let mut pri_mask = 0u8;
            if let Some(cb) = colpri_cb.as_mut() {
                cb(&mut colour, &mut pri_mask);
            }

            let mut sprite = usize::from(data3 & 0x0FFF);
            let mut x = i32::from(spriteram[o + 2] & 0x01FF);
            let mut y = i32::from(data0 & 0x01FF);
            let extra = (data0 & 0x0800) != 0;
            let mut fy = (data1 & 0x0002) != 0;
            let mut fx = (data1 & 0x0004) != 0;

            if extra {
                y += 16;
                sprite &= 0xFFE;
            }

            x = 256 - ((x + 16) & 0x1FF);
            y = 256 - ((y + 16) & 0x1FF);
            if self.flip_screen {
                y = 240 - y;
                x = 240 - x;
                fx = !fx;
                fy = !fy;
                if extra {
                    y -= 16;
                }
            }
            y -= y_clip_top;

            let sprite2 = if extra && fy {
                let s2 = sprite;
                sprite |= 1;
                s2
            } else {
                sprite | 1
            };

            let pal_base = col_base + ((colour as usize) << 4);
            blit_16x16(screen, palette, gfx, sprite, pal_base, fx, fy, x, y, pri_mask, use_prio);
            if extra {
                blit_16x16(
                    screen,
                    palette,
                    gfx,
                    sprite2,
                    pal_base,
                    fx,
                    fy,
                    x,
                    y + 16,
                    pri_mask,
                    use_prio,
                );
            }

            offs += inc;
        }
    }
}

impl Stateful for DecoKarnSprites {
    fn state(&mut self, io: &mut StateIo) {
        self.flip_screen.state(io);
    }
}
