//! The CV1000's video chip: a blitter programmed into an Altera Cyclone EP1C12, with 64 MiB of
//! its own video RAM.
//!
//! Follows MAME 0.289 `src/mame/cave/cv1k_v.cpp` and `cv1k_v.h` (David Haywood, Luca Elia and
//! MetalliC, BSD-3-Clause), whose timing rests on buffi's measurements of the board
//! (<https://buffis.com/docs/CV1000_Blitter_Research_by_buffi.pdf>, as its comments name it).
//!
//! The CPU leaves a list of operations in main RAM and writes its address and a start bit. The
//! list is drawn at once; the chip then reports itself busy for as long as the real one would
//! draw, which is what slows a game down when the screen is full.

use forge_state::{StateIo, Stateful};

use super::blend::{self, Blend, Rows};

/// Video RAM is 8,192 by 4,096 pixels.
pub const WIDTH: usize = 0x2000;
/// Rows of video RAM.
pub const HEIGHT: usize = 0x1000;
/// Pixels from a row to the next in our copy: rows 16 KiB apart would all share a few sets of the
/// host's cache, so each is moved two cache lines on.
const STRIDE: usize = WIDTH + 64;
/// The screen.
pub const SCREEN: (usize, usize) = (320, 240);

/// The chip draws this many pixels outside its clipping window on each side.
const MARGIN: i32 = 32;

/// Nanoseconds of a video RAM clock and of a main RAM clock.
const VRAM_CLK: u64 = 13;
const SRAM_CLK: u64 = 20;
/// Every so long the chip stops to read a line for the screen, which takes `LINE_READ`.
const LINE_PERIOD: u64 = 63_600;
const LINE_READ: u64 = 2_160;
/// Operations are fetched 64 bytes at a time; a fetch that gives nothing to draw takes this long.
const FETCH_BYTES: u32 = 64;
const FETCH: u64 = 700;

/// A window of video RAM, edges included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Clip {
    x0: i32,
    x1: i32,
    y0: i32,
    y1: i32,
}

const WHOLE: Clip = Clip { x0: 0, x1: WIDTH as i32 - 1, y0: 0, y1: HEIGHT as i32 - 1 };

/// The blitter and its video RAM.
pub struct Blitter {
    /// [`HEIGHT`] rows of [`STRIDE`], and room for one row of a source that cannot be read in place.
    vram: Vec<u16>,
    /// Address of the list of operations.
    list: u32,
    scroll: [u32; 2],
    clip: [u32; 2],
    /// The CPU cycle the chip is done.
    busy_until: u64,
    /// Bytes of operations without drawing since the last fetch was counted.
    idle_bytes: u32,
}

impl Blitter {
    /// The chip at power-on.
    pub fn new() -> Self {
        Self {
            vram: vec![0; STRIDE * HEIGHT + WIDTH],
            list: 0,
            scroll: [0; 2],
            clip: [0; 2],
            busy_until: 0,
            idle_bytes: 0,
        }
    }

    /// Reads the register at `addr` (an offset) at CPU cycle `at`; `dsw` are the board's switches.
    pub fn read(&self, addr: u32, dsw: u8, at: u64) -> u32 {
        match addr & !3 {
            0x10 => u32::from(at >= self.busy_until) << 4,
            0x24 | 0x28 => u32::MAX,
            0x50 => u32::from(dsw),
            _ => 0,
        }
    }

    /// The cycle up to which the register at `addr` keeps what it gave at `at`.
    pub fn stable_until(&self, addr: u32, at: u64) -> u64 {
        if addr & !3 == 0x10 && at < self.busy_until { self.busy_until } else { u64::MAX }
    }

    /// Writes a longword register at CPU cycle `at`; `ram` is main RAM, `clock` the CPU's rate.
    pub fn write(&mut self, addr: u32, val: u32, ram: &[u8], at: u64, clock: u64) {
        match addr & !3 {
            0x04 if val & 1 != 0 => {
                let ns = self.draw_list(ram);
                self.busy_until = at + (u128::from(ns) * u128::from(clock) / 1_000_000_000) as u64;
            }
            0x08 => self.list = val,
            0x14 => self.scroll[0] = val,
            0x18 => self.scroll[1] = val,
            0x40 => self.clip[0] = val,
            0x44 => self.clip[1] = val,
            // Interrupt handshake, coin lamps, contrast, brightness and picture position.
            _ => {}
        }
    }

    fn window(&self) -> Clip {
        let (x, y) = ((self.clip[0] & 0x1FFF) as i32, (self.clip[1] & 0xFFF) as i32);
        Clip {
            x0: (x - MARGIN).max(0),
            x1: (x + SCREEN.0 as i32 - 1 + MARGIN).min(WHOLE.x1),
            y0: (y - MARGIN).max(0),
            y1: (y + SCREEN.1 as i32 - 1 + MARGIN).min(WHOLE.y1),
        }
    }

    /// Draws the list; returns the nanoseconds the chip takes.
    fn draw_list(&mut self, ram: &[u8]) -> u64 {
        let ram = ram.as_chunks::<2>().0;
        let mask = ram.len() - 1;
        let word = |a: usize| u16::from_be_bytes(ram[a & mask]);
        let mut at = (self.list & 0x1FFF_FFFF) as usize / 2;
        let end = at + ram.len();
        let mut clip = self.window();
        let mut ns = 0;
        while at < end {
            match word(at) >> 12 {
                0xC => {
                    clip = if word(at + 1) != 0 { self.window() } else { WHOLE };
                    at += 2;
                    self.idle(2, &mut ns);
                }
                0x1 => {
                    let op: [u16; 10] = std::array::from_fn(|i| word(at + i));
                    at += 10;
                    self.sprite(&op, clip, &mut ns);
                }
                0x2 => {
                    let w = usize::from(word(at + 6) & 0x1FFF) + 1;
                    let h = usize::from(word(at + 7) & 0xFFF) + 1;
                    let x = usize::from(word(at + 4) & 0x1FFF);
                    let y = usize::from(word(at + 5) & 0xFFF);
                    at += 8;
                    self.upload(ram, at, (x, y), (w, h));
                    at += w * h;
                    ns += (16 + (w * h * 2) as u64) / 4 * SRAM_CLK;
                    self.idle_bytes = 0;
                }
                // 0x0 and 0xF end a list; others are not known.
                _ => break,
            }
        }
        ns + ns / LINE_PERIOD * LINE_READ
    }

    /// Operations that draw nothing: the chip still fetches them.
    fn idle(&mut self, bytes: u32, ns: &mut u64) {
        self.idle_bytes += bytes;
        if self.idle_bytes >= FETCH_BYTES {
            self.idle_bytes -= FETCH_BYTES;
            *ns += FETCH;
        }
    }

    /// Copies pixels from main RAM (halfword `from` on) to video RAM.
    fn upload(
        &mut self,
        ram: &[[u8; 2]],
        mut from: usize,
        (x, y): (usize, usize),
        (w, h): (usize, usize),
    ) {
        let mask = ram.len() - 1;
        let inside = w.min(WIDTH - x);
        for row in 0..h {
            let to = ((y + row) % HEIGHT) * STRIDE + x;
            let dst = &mut self.vram[to..to + inside];
            let start = from & mask;
            match ram.get(start..start + inside) {
                Some(src) => {
                    for (d, &s) in dst.iter_mut().zip(src) {
                        *d = u16::from_be_bytes(s);
                    }
                }
                None => {
                    for (i, d) in dst.iter_mut().enumerate() {
                        *d = u16::from_be_bytes(ram[(from + i) & mask]);
                    }
                }
            }
            from += w;
        }
    }

    /// One drawing operation: its time added to `ns`, and its pixels.
    fn sprite(&mut self, op: &[u16; 10], clip: Clip, ns: &mut u64) {
        let attr = op[0];
        let (sx, sy) = (i32::from(op[2] & 0x1FFF), i32::from(op[3] & 0xFFF));
        let (x, y) = (i32::from(op[4] as i16), i32::from(op[5] as i16));
        let (w, h) = (i32::from(op[6] & 0x1FFF) + 1, i32::from(op[7] & 0xFFF) + 1);
        let (x0, x1) = (x.max(clip.x0), (x + w - 1).min(clip.x1));
        let (y0, y1) = (y.max(clip.y0), (y + h - 1).min(clip.y1));
        if x0 > x1 || y0 > y1 {
            self.idle(20, ns);
            return;
        }
        self.idle_bytes = 0;
        *ns += time((sx, sy), (x0, x1), (y0, y1));

        let alpha = op[1];
        let b = Blend {
            transparent: attr & 0x100 != 0,
            s_mode: (attr >> 4 & 7) as u8,
            d_mode: (attr & 7) as u8,
            s_alpha: (alpha >> 11) as u8,
            d_alpha: (alpha >> 3 & 31) as u8,
            tint: [(op[8] & 0xFF) as u8 >> 2, (op[9] >> 8) as u8 >> 2, (op[9] & 0xFF) as u8 >> 2],
            blended: attr & 0x200 != 0,
        };
        // All of the source and none of the destination is a plain copy.
        let copy = b.s_mode == 0 && b.s_alpha == 31 && b.d_mode == 4 && b.d_alpha == 31;
        let b = Blend { blended: b.blended && !copy, ..b };

        let (flip_x, flip_y) = (attr & 0x800 != 0, attr & 0x400 != 0);
        let len = (x1 - x0 + 1) as usize;
        // The first source pixel in memory order; the chip's source addresses wrap around video RAM.
        let first = if flip_x { sx + (x + w - 1 - x1) } else { sx + (x0 - x) } as usize % WIDTH;
        let pass = blend::pass(&b);
        let count = (y1 - y0 + 1) as usize;
        let down = STRIDE as isize;
        // The first source row, and how many rows of video RAM the source spans from there.
        let row = if flip_y { y + h - 1 - y0 } else { y0 - y };
        let top = if flip_y { sy + y + h - 1 - y1 } else { sy + row };
        let to = y0 as usize * STRIDE + x0 as usize;
        // A source that is in one piece, and that the destination does not touch, is read in place.
        let whole = !flip_x && first + len <= WIDTH && top as usize + count <= HEIGHT;
        let apart = !overlaps((first, len), (x0 as usize, len))
            || !overlaps((top as usize, count), (y0 as usize, count));
        if whole && apart {
            let from = (sy + row) as usize * STRIDE + first;
            let step = (down, if flip_y { -down } else { down });
            pass(&mut self.vram, Rows { to, from, step, len, count }, &b);
            return;
        }
        // Else each row is copied to the end of video RAM first.
        let spare = STRIDE * HEIGHT;
        for i in 0..count {
            let row = if flip_y { row - i as i32 } else { row + i as i32 };
            let line = (sy + row) as usize % HEIGHT * STRIDE;
            let head = len.min(WIDTH - first);
            self.vram.copy_within(line + first..line + first + head, spare);
            self.vram.copy_within(line..line + len - head, spare + head);
            if flip_x {
                self.vram[spare..spare + len].reverse();
            }
            let to = to + i * STRIDE;
            pass(&mut self.vram, Rows { to, from: spare, step: (0, 0), len, count: 1 }, &b);
        }
    }

    /// Draws the part of video RAM that is on the screen as RGBA.
    pub fn render(&self, fb: &mut [u8]) {
        let (w, h) = SCREEN;
        let x = (self.scroll[0] & 0x1FFF) as usize;
        let inside = w.min(WIDTH - x);
        for (row, line) in fb.as_chunks_mut::<4>().0.chunks_mut(w).take(h).enumerate() {
            let y = ((self.scroll[1] & 0xFFF) as usize + row) % HEIGHT * STRIDE;
            let (a, b) = line.split_at_mut(inside);
            scan(a, &self.vram[y + x..]);
            scan(b, &self.vram[y..]);
        }
    }
}

/// Turns a run of pixels into RGBA: the five bits of a colour, with their upper three again below
/// them, so that the brightest is 255.
fn scan(line: &mut [[u8; 4]], src: &[u16]) {
    for (px, &v) in line.iter_mut().zip(src) {
        let v = u32::from(v);
        let rgba = v >> 7 & 0xF8 | (v << 6 & 0xF800) | (v << 19 & 0xF8_0000) | 0xFF00_0000;
        *px = (rgba | (rgba >> 5 & 0x0007_0707)).to_le_bytes();
    }
}

/// Whether two runs, each a start and a length, have anything in common.
fn overlaps(a: (usize, usize), b: (usize, usize)) -> bool {
    a.0 < b.0 + b.1 && b.0 < a.0 + a.1
}

/// How many of the 32 by 32 pixel rows of video RAM a rectangle touches, counted as the chip
/// walks it: 32 pixels at a time from its corner.
fn rows(x: i32, y: i32, w: i32, h: i32) -> u64 {
    let parts = |start: i32, len: i32| {
        let mut n = 0;
        let mut left = len;
        while left > 0 {
            n += 1 + u64::from((start & 31) + left.min(32) > 32);
            left -= 32;
        }
        n
    };
    parts(x, w) * parts(y, h)
}

/// Nanoseconds to draw the part `x0..=x1`, `y0..=y1` of a sprite with its source at `(sx, sy)`.
///
/// Each clock moves four pixels: the source is read, the destination read and written. Opening
/// rows costs 6 clocks for each source row and 20 + 11 for each destination row, and each
/// sprite 12 more. The destination is widened to whole groups of four pixels.
fn time((sx, sy): (i32, i32), (x0, x1): (i32, i32), (y0, y1): (i32, i32)) -> u64 {
    let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
    let src_rows = rows(sx, sy, w, h);
    let dst_rows = rows(x0, y0, w, h);
    let wide = (x1 | 3) - (x0 & !3) + 1;
    let clocks = w as u64 * h as u64 / 4
        + wide as u64 * h as u64 / 2
        + src_rows * 6
        + dst_rows * (20 + 11)
        + 12;
    clocks * VRAM_CLK
}

impl Stateful for Blitter {
    fn state(&mut self, io: &mut StateIo) {
        self.list.state(io);
        self.scroll.state(io);
        self.clip.state(io);
        self.busy_until.state(io);
        self.idle_bytes.state(io);
        // Video RAM in 64 by 64 pixel tiles, those with nothing in them left out.
        const TILE: usize = 64;
        let mut present = vec![0u8; WIDTH / TILE * (HEIGHT / TILE) / 8];
        let tiles = WIDTH / TILE * (HEIGHT / TILE);
        let row = |t: usize, y: usize| {
            let at = (t / (WIDTH / TILE) * TILE + y) * STRIDE + t % (WIDTH / TILE) * TILE;
            at..at + TILE
        };
        if !io.loading() {
            for t in 0..tiles {
                if (0..TILE).any(|y| self.vram[row(t, y)].iter().any(|&p| p != 0)) {
                    present[t / 8] |= 1 << (t % 8);
                }
            }
        }
        io.bytes(&mut present);
        let mut buf = [0u8; TILE * 2];
        for t in 0..tiles {
            let here = present[t / 8] & 1 << (t % 8) != 0;
            for y in 0..TILE {
                let px = &mut self.vram[row(t, y)];
                if !here {
                    if io.loading() {
                        px.fill(0);
                    }
                    continue;
                }
                for (b, p) in buf.as_chunks_mut::<2>().0.iter_mut().zip(&*px) {
                    *b = p.to_le_bytes();
                }
                io.bytes(&mut buf);
                for (p, b) in px.iter_mut().zip(buf.as_chunks::<2>().0) {
                    *p = u16::from_le_bytes(*b);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn op(words: &[u16]) -> Vec<u8> {
        let mut ram = vec![0u8; 0x1000];
        for (b, w) in ram.as_chunks_mut::<2>().0.iter_mut().zip(words) {
            *b = w.to_be_bytes();
        }
        ram
    }

    #[test]
    fn an_upload_and_a_flipped_draw_put_pixels_where_they_belong() {
        let mut b = Blitter::new();
        // Upload 4 x 1 to (100, 50); draw it flipped to (10, 20) in the whole of video RAM.
        let ram = op(&[
            0xC000, 0, 0x2000, 0, 0x9999, 0x9999, 100, 50, 3, 0, 0x8001, 0x8002, 0x0003, 0x8004,
            0x1900, 0, 100, 50, 10, 20, 3, 0, 0x80, 0x8080, 0,
        ]);
        b.write(0x04, 1, &ram, 0, 102_400_000);
        let row = &b.vram[20 * STRIDE + 10..][..4];
        assert_eq!(row, [0x8004, 0, 0x8002, 0x8001]);
        assert_eq!(b.read(0x10, 0, 0), 0);
        let done = b.stable_until(0x10, 0);
        assert_eq!(b.read(0x10, 0, done), 0x10);
    }

    #[test]
    fn drawing_takes_the_clocks_of_its_pixels_and_rows() {
        // 64 x 32 aligned at the source, at (10, 10): 2 source rows, 8 destination rows.
        assert_eq!(rows(0, 0, 64, 32), 2);
        assert_eq!(rows(10, 10, 64, 32), 8);
        let clocks = 64 * 32 / 4 + 68 * 32 / 2 + 2 * 6 + 8 * 31 + 12;
        assert_eq!(time((0, 0), (10, 73), (10, 41)), clocks * VRAM_CLK);
    }

    #[test]
    fn a_savestate_keeps_video_ram_without_its_empty_parts() {
        let mut b = Blitter::new();
        b.vram[STRIDE * 4095 + 8191] = 0x1234;
        b.vram[5] = 0xFFFF;
        let mut io = StateIo::save();
        b.state(&mut io);
        let bytes = io.into_bytes();
        assert!(bytes.len() < 40_000);
        let mut c = Blitter::new();
        c.vram[STRIDE * 70] = 7;
        let mut io = StateIo::load(bytes);
        c.state(&mut io);
        assert!(io.failed().is_none());
        assert!(c.vram == b.vram);
    }

    #[test]
    fn a_source_that_wraps_or_overlaps_is_read_before_it_is_drawn_over() {
        let mut b = Blitter::new();
        for x in 0..8 {
            b.vram[7 * STRIDE + (WIDTH - 4 + x) % WIDTH] = 0x8000 | x as u16;
        }
        // Eight pixels from the right edge on, around to the left one.
        let ram = op(&[0xC000, 0, 0x1000, 0, 0x1FFC, 7, 100, 9, 7, 0, 0x80, 0x8080, 0]);
        b.write(0x04, 1, &ram, 0, 102_400_000);
        let want: Vec<u16> = (0..8).map(|x| 0x8000 | x).collect();
        assert_eq!(b.vram[9 * STRIDE + 100..][..8], want);
        // Two pixels to the right over itself.
        let ram = op(&[0xC000, 0, 0x1000, 0, 100, 9, 102, 9, 7, 0, 0x80, 0x8080, 0]);
        b.write(0x04, 1, &ram, 0, 102_400_000);
        assert_eq!(b.vram[9 * STRIDE + 102..][..8], want);
    }
}
