//! The two monitors: a tile map on each, the opponent as one big zoomed sprite that either can
//! show, and the player as a second sprite on the lower one; Arm Wrestling has a front map there.

/// A monitor's width and height.
pub const WIDTH: usize = 256;
pub const HEIGHT: usize = 224;
/// The first line of the maps that is shown.
const TOP: usize = 16;

/// A tile, a pixel a byte.
type Tile = [[u8; 8]; 8];

/// The tiles of a region whose `planes` are stored one after the other, the last being the high bit.
fn decode(rom: &[u8], planes: usize) -> Box<[Tile]> {
    let size = rom.len() / planes;
    (0..size / 8)
        .map(|t| {
            let mut tile = Tile::default();
            for (y, row) in tile.iter_mut().enumerate() {
                for p in 0..planes {
                    let b = rom[p * size + t * 8 + y];
                    for (x, px) in row.iter_mut().enumerate() {
                        *px |= (b >> (7 - x) & 1) << p;
                    }
                }
            }
            tile
        })
        .collect()
}

/// Tile ROMs whose lines A11 and A12 are crossed on the board.
fn uncross(rom: &mut [u8]) {
    for half in rom.as_chunks_mut::<0x2000>().0 {
        let (low, high) = half.split_at_mut(0x1000);
        low[0x800..].swap_with_slice(&mut high[..0x800]);
    }
}

/// Where the CPU's video RAM is in the 0x3000 bytes from 0xD000, for the two boards.
#[derive(Clone, Copy, Debug)]
struct Layout {
    top_map: usize,
    bottom_map: usize,
    front_map: Option<usize>,
}

/// The video board.
pub struct Video {
    arm: bool,
    layout: Layout,
    top: Box<[Tile]>,
    bottom: Box<[Tile]>,
    big: Box<[Tile]>,
    player: Box<[Tile]>,
    /// The PROMs' two banks for the upper monitor, then the lower one's.
    colors: [Box<[[u8; 4]; 256]>; 4],
    frame: Vec<u8>,
}

/// Addresses from 0xD000: the big sprite's registers, the player's, and the palette banks.
const BIG: usize = 0xFF0;
const PLAYER: usize = 0xFF8;
const BANKS: usize = 0xFFD;
const BIG_MAP: usize = 0x1000;
const PLAYER_MAP: usize = 0x1800;

/// One of the sprites' source rows, as colours with the high bit set where there is a pixel.
const SEEN: u16 = 0x8000;

impl Video {
    /// The board with the regions `gfx1` to `gfx4` and the colour PROMs; `arm` for Arm Wrestling's.
    #[must_use]
    pub fn new(mut gfx: [Vec<u8>; 4], proms: &[u8], arm: bool) -> Self {
        if arm {
            // Its player ROMs drive the latches the other way up.
            gfx[3].iter_mut().for_each(|b| *b = !*b);
        } else {
            for i in [0, 1, 3] {
                uncross(&mut gfx[i]);
            }
        }
        let [g1, g2, g3, g4] = gfx;
        let colors = [0x000, 0x100, 0x600, 0x700].map(|base| {
            let mut c = Box::new([[0, 0, 0, 255]; 256]);
            for (i, out) in c.iter_mut().enumerate() {
                for (k, v) in out[..3].iter_mut().enumerate() {
                    let p = proms.get(base + i + k * 0x200).copied().unwrap_or(0xFF);
                    *v = !((p & 15) * 17);
                }
            }
            c
        });
        Self {
            arm,
            layout: if arm {
                Layout { top_map: 0x2800, bottom_map: 0x2000, front_map: Some(0x800) }
            } else {
                Layout { top_map: 0x800, bottom_map: 0x2000, front_map: None }
            },
            top: decode(&g1, 2),
            bottom: decode(&g2, if arm { 3 } else { 2 }),
            big: decode(&g3, 3),
            player: decode(&g4, 2),
            colors,
            frame: vec![0; WIDTH * HEIGHT * 2 * 4],
        }
    }

    /// The picture: the upper monitor over the lower one.
    #[must_use]
    pub fn frame(&self) -> &[u8] {
        &self.frame
    }

    /// Draws both monitors from the RAM at 0xD000..0x10000.
    pub fn draw(&mut self, ram: &[u8; 0x3000]) {
        let banks = ram[BANKS];
        let show = ram[BIG + 7];
        let mut line = [0u8; WIDTH];
        for y in 0..HEIGHT {
            self.top_line(ram, y + TOP, &mut line);
            if show & 1 != 0 {
                self.big_line(ram, y + TOP, &mut line);
            }
            self.put(y, &line, usize::from(banks >> 1 & 1));
            self.bottom_line(ram, y + TOP, &mut line);
            if show & 2 != 0 {
                self.big_line(ram, y + TOP, &mut line);
            }
            self.player_line(ram, y + TOP, &mut line);
            if let Some(map) = self.layout.front_map {
                self.front_line(&ram[map..map + 0x800], y + TOP, &mut line);
            }
            self.put(HEIGHT + y, &line, 2 + usize::from(banks & 1));
        }
    }

    fn put(&mut self, y: usize, line: &[u8; WIDTH], colors: usize) {
        let out = &mut self.frame[y * WIDTH * 4..(y + 1) * WIDTH * 4];
        let colors = &self.colors[colors];
        for (px, &c) in out.as_chunks_mut::<4>().0.iter_mut().zip(line) {
            *px = colors[usize::from(c)];
        }
    }

    /// A row of a two-plane tile in its colours.
    #[inline(always)]
    fn row4(tiles: &[Tile], code: usize, y: usize, flip: bool, color: u8) -> [u8; 8] {
        let mut row = tiles[code & (tiles.len() - 1)][y & 7];
        if flip {
            row.reverse();
        }
        row.map(|p| p | color)
    }

    fn top_line(&self, ram: &[u8; 0x3000], y: usize, line: &mut [u8; WIDTH]) {
        let row = &ram[self.layout.top_map + y / 8 * 64..][..64];
        for (out, e) in line.as_chunks_mut::<8>().0.iter_mut().zip(row.as_chunks::<2>().0) {
            let (code, flip) = self.top_code(e);
            *out = Self::row4(&self.top, code, y, flip, e[1] & 0x7C);
        }
    }

    /// Bit 7 turns a tile, but on Arm Wrestling it is another bit of its number.
    #[inline(always)]
    fn top_code(&self, e: &[u8; 2]) -> (usize, bool) {
        let code = usize::from(e[0]) | usize::from(e[1] & 3) << 8;
        let high = e[1] & 0x80 != 0;
        if self.arm { (code | usize::from(high) << 10, false) } else { (code, high) }
    }

    fn bottom_line(&self, ram: &[u8; 0x3000], y: usize, line: &mut [u8; WIDTH]) {
        let map = &ram[self.layout.bottom_map..];
        if self.arm {
            let row = &map[y / 8 * 64..][..64];
            for (out, e) in line.as_chunks_mut::<8>().0.iter_mut().zip(row.as_chunks::<2>().0) {
                let code = usize::from(e[0]) | usize::from(e[1] & 3) << 8;
                *out = Self::row4(&self.top, code, y, e[1] & 0x80 != 0, e[1] & 0x7C);
            }
            return;
        }
        // The first 64 bytes hold each tile row's scroll.
        let s = &map[y / 8 * 2..][..2];
        let scroll = 58 + usize::from(s[0]) + (usize::from(s[1] & 1) << 8);
        let row = &map[y / 8 * 128..][..128];
        let mut x = 0;
        while x < WIDTH {
            let at = (x + scroll) & 511;
            let e = &row[at / 8 * 2..][..2];
            let code = usize::from(e[0]) | usize::from(e[1] & 3) << 8;
            let pixels = Self::row4(&self.bottom, code, y, e[1] & 0x80 != 0, e[1] & 0x7C);
            let run = (8 - at % 8).min(WIDTH - x);
            line[x..x + run].copy_from_slice(&pixels[at % 8..at % 8 + run]);
            x += run;
        }
    }

    fn front_line(&self, map: &[u8], y: usize, line: &mut [u8; WIDTH]) {
        let row = &map[y / 8 * 64..][..64];
        for (out, e) in line.as_chunks_mut::<8>().0.iter_mut().zip(row.as_chunks::<2>().0) {
            let code = usize::from(e[0]) | usize::from(e[1] & 7) << 8;
            let mut pixels = self.bottom[code & 0x7FF][y & 7];
            if pixels == [7; 8] {
                continue;
            }
            if e[1] & 0x80 != 0 {
                pixels.reverse();
            }
            for (o, p) in out.iter_mut().zip(pixels) {
                if p != 7 {
                    *o = e[1] & 0xF8 | p;
                }
            }
        }
    }

    /// The big sprite: 128x256 (Arm Wrestling 256x128) in a map of its own, zoomed both ways.
    fn big_line(&self, ram: &[u8; 0x3000], y: usize, line: &mut [u8; WIDTH]) {
        let r = &ram[BIG..BIG + 8];
        let word = |lo: usize, mask: u8| i32::from(r[lo]) + (i32::from(r[lo + 1] & mask) << 8);
        let zoom = word(0, 15);
        if zoom == 0 {
            return;
        }
        // The offsets were set by MAME's authors to match pictures of the machine.
        let mut sx = 4096 - word(2, 15);
        if sx > if self.arm { 2048 } else { 4096 - 4 * 127 } {
            sx -= 4096;
        }
        let mut sy = -word(4, 1);
        if sy <= -256 + zoom / 0x40 {
            sy += 512;
        }
        sy += 12;
        let step = zoom << 6;
        let v = (-sy)
            .wrapping_mul(0x10000)
            .wrapping_add((0x400 - 178) * zoom)
            .wrapping_add(step.wrapping_mul(y as i32)) as u32;
        let (cols, rows) = if self.arm { (32, 16) } else { (16, 32) };
        let v = (v >> 16) as usize;
        if v >= rows * 8 {
            return;
        }
        let flip = r[6] & 1 != 0;
        let mut source = [0u16; 256];
        let mut any = 0;
        for col in 0..cols {
            let at = if self.arm {
                let c = if flip { col ^ 16 } else { col };
                c / 16 * 256 + v / 8 * 16 + c % 16
            } else {
                v / 8 * 16 + col
            };
            let e = &ram[BIG_MAP + at * 4..][..4];
            let code = usize::from(e[0]) | usize::from(e[1] & 0x1F) << 8;
            let mut pixels = self.big[code & (self.big.len() - 1)][v & 7];
            if pixels == [7; 8] {
                continue;
            }
            if e[3] & 0x80 != 0 {
                pixels.reverse();
            }
            for (o, p) in source[col * 8..col * 8 + 8].iter_mut().zip(pixels) {
                if p != 7 {
                    *o = SEEN | u16::from(e[3] & 0x1F) << 3 | u16::from(p);
                    any |= *o;
                }
            }
        }
        if any == 0 {
            return;
        }
        let width = (cols as u32 * 8) << 16;
        let mut u = (-sx).wrapping_mul(0x4000).wrapping_add(3740 * zoom) as u32;
        let mut du = step as u32;
        if flip {
            u = width.wrapping_sub(u).wrapping_sub(1);
            du = du.wrapping_neg();
        }
        for px in line.iter_mut() {
            if u < width {
                let c = source[(u >> 16) as usize];
                if c != 0 {
                    *px = c as u8;
                }
            }
            u = u.wrapping_add(du);
        }
    }

    /// The player's sprite, 128x256 at its own size.
    fn player_line(&self, ram: &[u8; 0x3000], y: usize, line: &mut [u8; WIDTH]) {
        let r = &ram[PLAYER..PLAYER + 5];
        let mut sx = 512 - (i32::from(r[0]) + (i32::from(r[1] & 1) << 8));
        if sx > 512 - 127 {
            sx -= 512;
        }
        sx -= 55;
        let sy = 3 - i32::from(r[2]) + (i32::from(r[3] & 1) << 8);
        let v = y as i32 - sy;
        if !(0..256).contains(&v) {
            return;
        }
        let flip = r[4] & 1 != 0;
        for col in 0..16 {
            let e = &ram[PLAYER_MAP + (v as usize / 8 * 16 + col) * 4..][..4];
            let code = usize::from(e[0]) | usize::from(e[1] & 15) << 8;
            let mut pixels = self.player[code & (self.player.len() - 1)][v as usize & 7];
            if pixels == [3; 8] {
                continue;
            }
            if (e[3] & 0x80 != 0) != flip {
                pixels.reverse();
            }
            let col = if flip { 15 - col } else { col } as i32;
            for (i, p) in pixels.into_iter().enumerate() {
                let x = sx + col * 8 + i as i32;
                if p != 3 && (0..WIDTH as i32).contains(&x) {
                    line[x as usize] = e[3] << 2 | p;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A board whose big-sprite tile 1 is all pen 1 and the others transparent, with grey PROMs.
    fn board() -> Video {
        let mut g3 = vec![0xFF; 0x30000];
        // Pen 1: plane 0 set, planes 1 and 2 clear.
        g3[0x10008..0x10010].fill(0);
        g3[0x20008..0x20010].fill(0);
        let proms: Vec<u8> = (0..0xC00).map(|i| if i & 0xFF == 1 { 0 } else { 15 }).collect();
        Video::new([vec![0xFF; 0x4000], vec![0xFF; 0x4000], g3, vec![0xFF; 0x10000]], &proms, false)
    }

    #[test]
    fn crossed_address_lines_are_put_right() {
        let mut rom: Vec<u8> = (0..0x2000u32).map(|i| (i >> 11) as u8).collect();
        uncross(&mut rom);
        assert_eq!([rom[0], rom[0x800], rom[0x1000], rom[0x1800]], [0, 2, 1, 3]);
    }

    #[test]
    fn the_big_sprite_is_drawn_on_the_monitor_that_its_register_names_and_halved_by_double_zoom() {
        let mut v = board();
        let mut ram = Box::new([0u8; 0x3000]);
        for e in ram[BIG_MAP..BIG_MAP + 0x800].as_chunks_mut::<4>().0 {
            e[0] = 1;
        }
        let bright = |v: &Video, monitor: usize| {
            let m = &v.frame()[monitor * WIDTH * HEIGHT * 4..][..WIDTH * HEIGHT * 4];
            m.as_chunks::<4>().0.iter().filter(|p| p[0] == 255).count()
        };
        for (zoom, pixels) in [(0x400u16, 128), (0x800, 64)] {
            let [lo, hi] = zoom.to_le_bytes();
            // Far enough right to be whole.
            ram[BIG..BIG + 8].copy_from_slice(&[lo, hi, 0x00, 0x0E, 0, 0, 0, 1]);
            v.draw(&ram);
            assert_eq!(bright(&v, 1), 0);
            assert_eq!(bright(&v, 0) % pixels, 0);
            assert!(bright(&v, 0) > pixels * 100);
        }
        ram[BIG + 7] = 2;
        v.draw(&ram);
        assert_eq!(bright(&v, 0), 0);
        assert!(bright(&v, 1) > 0);
    }
}
