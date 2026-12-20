//! The picture of Cinematronics' and Leland's boards: a background of characters that ROM or, from
//! Ataxx on, RAM lays out, and a bitmap of 4 bits a pixel over it, which both Z80s write through
//! ports. From MAME 0.289's `cinematronics/leland_v.cpp` (BSD-3-Clause, Aaron Giles).

use forge_state::{StateIo, Stateful};

pub const WIDTH: usize = 320;
pub const HEIGHT: usize = 240;

/// A CPU's port into the bitmap.
#[derive(Clone, Copy, Debug, Default)]
struct Port {
    at: u16,
    latch: [u8; 2],
}

forge_state::state_struct!(Port { at, latch });

/// Where the background's characters are laid out.
enum Map {
    /// In a PROM, with 3 bits a pixel.
    Rom(Vec<u8>),
    /// In RAM, with 6 bits a pixel.
    Ram(Box<[u8; 0x1_0000]>),
}

/// The picture with its memories.
pub struct Video {
    map: Map,
    /// The characters' pixels, a byte each.
    tiles: Vec<[u8; 64]>,
    /// The bitmap. The last lines, which do not show, are the two Z80s' common memory.
    pub ram: Box<[u8; 0x1_0000]>,
    ports: [Port; 2],
    scroll: [u16; 2],
    bank: u8,
    pub palette: Box<[u8; 0x800]>,
    /// The picture as palette entries.
    lines: Box<[[u16; WIDTH]; HEIGHT]>,
}

impl Video {
    /// The video board; `prom` lays out the background, and without it RAM does.
    pub fn new(graphics: &[u8], prom: Option<Vec<u8>>) -> Self {
        let planes = if prom.is_some() { 3 } else { 6 };
        let size = graphics.len() / planes;
        let tiles = (0..size / 8)
            .map(|n| {
                std::array::from_fn(|i| {
                    (0..planes).fold(0, |v, p| {
                        // The first plane is the highest bit of the PROM's and the lowest of the RAM's.
                        let at = if planes == 3 { p } else { 5 - p };
                        v << 1 | graphics[at * size + n * 8 + i / 8] >> (7 - i % 8) & 1
                    })
                })
            })
            .collect();
        fn zeroed<const N: usize>() -> Box<[u8; N]> {
            vec![0; N].into_boxed_slice().try_into().expect("its size")
        }
        Self {
            map: prom.map_or_else(|| Map::Ram(zeroed()), Map::Rom),
            tiles,
            ram: zeroed(),
            ports: [Port::default(); 2],
            scroll: [0; 2],
            bank: 0,
            palette: zeroed(),
            lines: vec![[0; WIDTH]; HEIGHT].into_boxed_slice().try_into().expect("its size"),
        }
    }

    pub fn reset(&mut self) {
        if let Map::Ram(ram) = &mut self.map {
            ram.fill(0);
        }
        self.ram.fill(0);
        self.palette.fill(0);
        self.ports = [Port::default(); 2];
        (self.scroll, self.bank) = ([0; 2], 0);
    }

    /// One of the four bytes of the scroll registers, x first and low byte first.
    pub fn set_scroll(&mut self, n: usize, data: u8) {
        let shift = (n & 1) * 8;
        let s = &mut self.scroll[n >> 1 & 1];
        *s = *s & !(0xFF << shift) | u16::from(data) << shift;
    }

    /// The background's bank.
    pub fn set_bank(&mut self, data: u8) {
        self.bank = data;
    }

    /// Reads the RAM that lays out the background.
    pub fn layout(&self, at: usize) -> u8 {
        match &self.map {
            Map::Ram(ram) => ram[at & 0xFFFF],
            Map::Rom(_) => 0xFF,
        }
    }

    pub fn set_layout(&mut self, at: usize, data: u8) {
        if let Map::Ram(ram) = &mut self.map {
            ram[at & 0xFFFF] = data;
        }
    }

    /// Half of a CPU's address in the bitmap.
    pub fn set_address(&mut self, cpu: usize, high: bool, data: u8) {
        let at = &mut self.ports[cpu].at;
        *at = if high {
            u16::from(data) << 9 | *at & 0x01FE
        } else {
            *at & 0xFE00 | u16::from(data) << 1
        };
    }

    /// Port `n` of a CPU: bits 0 to 2 choose the byte, bit 3 goes on after it, and bit 4 leaves out
    /// the slave's pixels of 0.
    pub fn read(&mut self, cpu: usize, n: u8) -> u8 {
        let p = &mut self.ports[cpu];
        let step = u16::from(n >> 2 & 2);
        let at = p.at;
        match n & 7 {
            3 => {
                p.at = at.wrapping_add(step & at << 1) ^ 1;
                self.ram[usize::from(at)]
            }
            5 => {
                p.at = at.wrapping_add(step);
                self.ram[usize::from(at | 1)]
            }
            6 => {
                p.at = at.wrapping_add(step);
                self.ram[usize::from(at & !1)]
            }
            _ => 0,
        }
    }

    pub fn write(&mut self, cpu: usize, n: u8, data: u8) {
        let p = &mut self.ports[cpu];
        let step = u16::from(n >> 2 & 2);
        let through = cpu == 1 && n & 0x10 != 0;
        let (low, high) = (usize::from(p.at & !1), usize::from(p.at | 1));
        let mut put = |at: usize| {
            let mut v = data;
            if through {
                let old = self.ram[at];
                if v & 0xF0 == 0 {
                    v |= old & 0xF0;
                }
                if v & 0x0F == 0 {
                    v |= old & 0x0F;
                }
            }
            self.ram[at] = v;
        };
        match n & 7 {
            1 => {
                self.ram[low] = p.latch[0];
                self.ram[high] = data;
                p.at = (p.at | 1).wrapping_add(step);
            }
            2 => {
                self.ram[low] = data;
                self.ram[high] = p.latch[1];
                p.at = (p.at | 1).wrapping_add(step);
            }
            3 => {
                put(usize::from(p.at));
                p.at = p.at.wrapping_add(step & p.at << 1) ^ 1;
            }
            5 => {
                put(high);
                p.latch[1] = data;
                p.at = p.at.wrapping_add(step);
            }
            6 => {
                put(low);
                p.latch[0] = data;
                p.at = p.at.wrapping_add(step);
            }
            _ => {}
        }
    }

    /// The character at a column and row of the background, and its colour.
    fn tile(&self, column: usize, row: usize) -> (usize, u16) {
        match &self.map {
            Map::Rom(prom) => {
                let at = column | (row & 0x1F) << 8 | (row & 0xE0) << 9;
                let v = prom[(usize::from(self.bank >> 3 & 1) << 13 | at) % prom.len()];
                let code = usize::from(v) | at >> 7 & 0x300 | usize::from(self.bank >> 4 & 3) << 10;
                (code, u16::from(v >> 5) << 3)
            }
            Map::Ram(ram) => {
                let at = column | (row & 0x3F) << 8 | (row & 0x40) << 9;
                (usize::from(ram[at]) | usize::from(ram[0x4000 | at] & 0x7F) << 8, 0)
            }
        }
    }

    /// Draws line `y` as everything is now.
    pub fn line(&mut self, y: usize) {
        let rows = if matches!(self.map, Map::Rom(_)) { 0xFF } else { 0x7F };
        let v = y + usize::from(self.scroll[1]);
        let mut x = usize::from(self.scroll[0]);
        let mut out = [0u16; WIDTH];
        let mut done = 0;
        while done < WIDTH {
            let (code, color) = self.tile(x >> 3 & 0xFF, v >> 3 & rows);
            let pixels = &self.tiles[code % self.tiles.len()][(v & 7) * 8..][..8];
            let fine = x & 7;
            let run = (8 - fine).min(WIDTH - done);
            for (o, &p) in out[done..done + run].iter_mut().zip(&pixels[fine..]) {
                *o = color | u16::from(p);
            }
            done += run;
            x += run;
        }
        let bitmap = &self.ram[y << 8..][..WIDTH / 2];
        for (two, &b) in out.as_chunks_mut::<2>().0.iter_mut().zip(bitmap) {
            two[0] |= u16::from(b & 0xF0) << 2;
            two[1] |= u16::from(b & 0x0F) << 6;
        }
        self.lines[y] = out;
    }

    /// Puts the lines as they were drawn into `rgba`, with the palette's colours.
    pub fn show(&self, rgba: &mut [[u8; 4]]) {
        let wide = |v: u8, bits: u32| (u32::from(v) * 255 / ((1 << bits) - 1)) as u8;
        let colors: [[u8; 4]; 0x400] = if matches!(self.map, Map::Rom(_)) {
            std::array::from_fn(|i| {
                let v = self.palette[i];
                let three = |v: u8| v << 5 | v << 2 | v >> 1;
                [three(v & 7), three(v >> 3 & 7), wide(v >> 6, 2), 0xFF]
            })
        } else {
            std::array::from_fn(|i| {
                let [low, high] = [self.palette[i * 2], self.palette[i * 2 + 1]];
                [(high & 15) * 17, (low >> 4) * 17, (low & 15) * 17, 0xFF]
            })
        };
        for (line, out) in self.lines.iter().zip(rgba.as_chunks_mut::<WIDTH>().0) {
            for (&p, px) in line.iter().zip(out) {
                *px = colors[usize::from(p & 0x3FF)];
            }
        }
    }
}

impl Stateful for Video {
    fn state(&mut self, io: &mut StateIo) {
        if let Map::Ram(ram) = &mut self.map {
            ram.state(io);
        }
        self.ram.state(io);
        self.ports.state(io);
        self.scroll.state(io);
        self.bank.state(io);
        self.palette.state(io);
        for l in self.lines.iter_mut() {
            l.state(io);
        }
    }
}
