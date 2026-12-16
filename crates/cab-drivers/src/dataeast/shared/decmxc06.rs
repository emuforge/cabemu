//! Data East MXC06 sprite generator (`decmxc06`).
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `decmxc06.cpp`, `decmxc06.h`.

use cab_sched::Palette;
use forge_state::{StateIo, Stateful};

use super::gfx::{DecoScreen, DecodedGfx};

#[derive(Clone, Copy, Default)]
struct MxcSprite {
    height: usize,
    colour: usize,
    flipx: bool,
    flipy: bool,
    pri_mask: u8,
    code: [usize; 8],
    x: [i32; 8],
    y: [i32; 8],
}

/// Emulated Data East MXC06 sprite generator used on `dec0`, `dec8`, `stadhero`, `thedeep`,
/// `actfancr`, `madmotor`, and `vaportra`.
#[derive(Clone, Debug, Default)]
pub struct DecoMxc06 {
    /// Global screen flip state.
    pub flip_screen: bool,
}

impl DecoMxc06 {
    /// Creates a new MXC06 sprite generator.
    #[must_use]
    pub const fn new() -> Self {
        Self { flip_screen: false }
    }

    /// Resets dynamic state.
    pub fn reset(&mut self) {
        self.flip_screen = false;
    }

    /// Draws MXC06 sprites onto `screen` using `palette` and 16x16 `gfx`.
    ///
    /// - `col_base`: palette entry base offset for sprites.
    /// - `y_clip_top`: visible screen top offset (normally `8` for 256x240 screens).
    /// - `colpri_cb`: optional callback modifying `colour` and setting `pri_mask`.
    ///   When `Some`, sprites are collected and drawn back-to-front with priority masking.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_sprites<F>(
        &self,
        screen: &mut DecoScreen,
        palette: &Palette,
        gfx: &DecodedGfx,
        spriteram: &[u16],
        frame_number: u64,
        col_base: usize,
        y_clip_top: i32,
        mut colpri_cb: Option<F>,
    ) where
        F: FnMut(&mut u32, &mut u8),
    {
        if gfx.count == 0 || spriteram.len() < 4 {
            return;
        }
        let size = spriteram.len() & !3;
        let use_prio = colpri_cb.is_some();
        let mut list: Vec<MxcSprite> = if use_prio { Vec::with_capacity(256) } else { Vec::new() };

        let mut offs = 0usize;
        while offs < size {
            let data0 = spriteram[offs];
            let data2 = spriteram[offs + 2];
            let mut colour = u32::from(data2 >> 12);
            let mut pri_mask = 0u8;
            if let Some(cb) = colpri_cb.as_mut() {
                cb(&mut colour, &mut pri_mask);
            }

            let flash = (data2 & 0x0800) != 0;
            let mut flipx = (data0 & 0x2000) != 0;
            let parent_flipy = (data0 & 0x4000) != 0;
            let mut flipy = parent_flipy;
            let h = 1usize << ((data0 & 0x1800) >> 11);
            let w = 1usize << ((data0 & 0x0600) >> 9);

            let mut sx = i32::from(data2 & 0x01FF);
            let mut sy = i32::from(data0 & 0x01FF);
            if sx >= 256 {
                sx -= 512;
            }
            if sy >= 256 {
                sy -= 512;
            }
            sx = 240 - sx;
            sy = 240 - sy;

            let mult = if self.flip_screen {
                sy = 240 - sy;
                sx = 240 - sx;
                flipx = !flipx;
                flipy = !flipy;
                16
            } else {
                -16
            };

            if (data0 & 0x8000) == 0 {
                offs += 4;
                continue;
            }

            for x in 0..w {
                if offs < size {
                    let mut code = i32::from(spriteram[offs + 1] & 0x1FFF);
                    code &= !(h as i32 - 1);
                    let incy = if parent_flipy {
                        -1
                    } else {
                        code += h as i32 - 1;
                        1
                    };

                    if !flash || (frame_number & 1) != 0 {
                        if use_prio {
                            let mut entry = MxcSprite {
                                height: h,
                                colour: colour as usize,
                                flipx,
                                flipy,
                                pri_mask,
                                ..MxcSprite::default()
                            };
                            for y in 0..h {
                                entry.code[y] = (code - (y as i32) * incy) as usize;
                                entry.x[y] = sx + mult * x as i32;
                                entry.y[y] = sy + mult * y as i32 - y_clip_top;
                            }
                            list.push(entry);
                        } else {
                            for y in 0..h {
                                let tile_code = (code - (y as i32) * incy) as usize;
                                let px = sx + mult * x as i32;
                                let py = sy + mult * y as i32 - y_clip_top;
                                blit_16x16(
                                    screen,
                                    palette,
                                    gfx,
                                    tile_code,
                                    col_base + ((colour as usize) << 4),
                                    flipx,
                                    flipy,
                                    px,
                                    py,
                                    0,
                                    false,
                                );
                            }
                        }
                    }
                }
                offs += 4;
            }
        }

        if use_prio {
            for entry in list.iter().rev() {
                for y in 0..entry.height {
                    blit_16x16(
                        screen,
                        palette,
                        gfx,
                        entry.code[y],
                        col_base + (entry.colour << 4),
                        entry.flipx,
                        entry.flipy,
                        entry.x[y],
                        entry.y[y],
                        entry.pri_mask,
                        true,
                    );
                }
            }
        }
    }

    /// Simplified sprite renderer used by the `automat` bootleg of RoboCop.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_sprites_bootleg<F>(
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
        if gfx.count == 0 || spriteram.len() < 0x404 {
            return;
        }
        let size = (spriteram.len() - 0x400) & !3;
        let use_prio = colpri_cb.is_some();
        let mut list: Vec<MxcSprite> = if use_prio { Vec::with_capacity(256) } else { Vec::new() };

        for offs in (0..size).step_by(4) {
            let mut code = u32::from(spriteram[offs]);
            let sy = 240 - i32::from(spriteram[offs + 1]) - y_clip_top;
            let mut sx = i32::from(spriteram[offs + 2]);
            code |= u32::from(spriteram[offs + 3] & 0x0F) << 8;
            let flipx = (spriteram[offs + 3] & 0x20) == 0;
            let flipy = (spriteram[offs + 3] & 0x40) != 0;
            let mut colour = u32::from((spriteram[offs + 0x400] & 0xF0) >> 4);
            let mut pri_mask = 0u8;
            if let Some(cb) = colpri_cb.as_mut() {
                cb(&mut colour, &mut pri_mask);
            }
            sx |= i32::from(spriteram[offs + 0x400] & 0x01) << 8;
            sx = ((sx - 16) & 0x1FF) - 0x100;

            if use_prio {
                let mut entry = MxcSprite {
                    height: 1,
                    colour: colour as usize,
                    flipx,
                    flipy,
                    pri_mask,
                    ..MxcSprite::default()
                };
                entry.code[0] = code as usize;
                entry.x[0] = sx;
                entry.y[0] = sy;
                list.push(entry);
            } else {
                blit_16x16(
                    screen,
                    palette,
                    gfx,
                    code as usize,
                    col_base + ((colour as usize) << 4),
                    flipx,
                    flipy,
                    sx,
                    sy,
                    0,
                    false,
                );
            }
        }

        if use_prio {
            for entry in list.iter().rev() {
                blit_16x16(
                    screen,
                    palette,
                    gfx,
                    entry.code[0],
                    col_base + (entry.colour << 4),
                    entry.flipx,
                    entry.flipy,
                    entry.x[0],
                    entry.y[0],
                    entry.pri_mask,
                    true,
                );
            }
        }
    }
}

impl Stateful for DecoMxc06 {
    fn state(&mut self, io: &mut StateIo) {
        self.flip_screen.state(io);
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn blit_16x16(
    screen: &mut DecoScreen,
    palette: &Palette,
    gfx: &DecodedGfx,
    code: usize,
    pal_base: usize,
    fx: bool,
    fy: bool,
    x0: i32,
    y0: i32,
    pri_mask: u8,
    use_prio: bool,
) {
    let w = screen.width() as i32;
    let h = screen.height() as i32;
    if x0 >= w || x0 + 16 <= 0 || y0 >= h || y0 + 16 <= 0 {
        return;
    }
    let tile = gfx.tile(code);
    if tile.is_empty() {
        return;
    }
    for py in 0..16i32 {
        let sy = y0 + py;
        if sy < 0 || sy >= h {
            continue;
        }
        let src_y = if fy { 15 - py } else { py } as usize;
        let row = src_y * 16;
        for px in 0..16i32 {
            let sx = x0 + px;
            if sx < 0 || sx >= w {
                continue;
            }
            let src_x = if fx { 15 - px } else { px } as usize;
            let pen = tile[row + src_x];
            if pen == 0 {
                continue;
            }
            if use_prio {
                let cur_pri = screen.priority_at(sx as u32, sy as u32);
                if (cur_pri & pri_mask) != 0 {
                    continue;
                }
                screen.set_pixel_with_prio(
                    sx as u32,
                    sy as u32,
                    palette.get(pal_base + usize::from(pen)),
                    0x80,
                    0xFF,
                );
            } else {
                screen.set_pixel(sx as u32, sy as u32, palette.get(pal_base + usize::from(pen)));
            }
        }
    }
}
