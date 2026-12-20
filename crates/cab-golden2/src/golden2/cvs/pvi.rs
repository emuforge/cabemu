//! Signetics's 2636, which draws four objects, four digits and a grid.
//!
//! Port of MAME 0.289's `src/devices/machine/s2636.cpp` by Vas Crabb (BSD-3-Clause).

use forge_state::{StateIo, Stateful};

use crate::state_all;

const OBJECTS: [usize; 4] = [0x00, 0x10, 0x20, 0x40];
/// In the lines' bytes: the dot is an object's or a digit's, with its colour in the low bits.
pub const SOLID: u8 = 8;
/// What was completed or touched the grid, and which objects touched each other.
const DONE: usize = 0xCA;
const MET: usize = 0xCB;
/// The digits' five rows of three, two dots each, the left one lowest.
const DIGITS: [[u16; 5]; 10] = [
    [0xFFF, 0xF0F, 0xF0F, 0xF0F, 0xFFF],
    [0xF00, 0xF00, 0xF00, 0xF00, 0xF00],
    [0xFFF, 0xF00, 0xFFF, 0x00F, 0xFFF],
    [0xFFF, 0xF00, 0xFFF, 0xF00, 0xFFF],
    [0xF0F, 0xF0F, 0xFFF, 0xF00, 0xF00],
    [0xFFF, 0x00F, 0xFFF, 0xF00, 0xFFF],
    [0xFFF, 0x00F, 0xFFF, 0xF0F, 0xFFF],
    [0xFFF, 0xF00, 0xF00, 0xF00, 0xF00],
    [0xFFF, 0xF0F, 0xFFF, 0xF0F, 0xFFF],
    [0xFFF, 0xF0F, 0xFFF, 0xF00, 0xFFF],
];

/// One chip, whose picture is moved by an offset on the board's.
pub struct Pvi {
    registers: [u8; 0x100],
    offset: (i32, i32),
}

const fn place(address: u16) -> usize {
    let a = address as usize & 0xFF;
    if a & 0xC0 == 0xC0 { a & 0xCF } else { a }
}

impl Pvi {
    /// A chip whose picture is `offset` dots across and down from the board's.
    pub const fn new(offset: (i32, i32)) -> Self {
        Self { registers: [0; 0x100], offset }
    }

    /// Reads a register.
    pub fn read(&mut self, address: u16) -> u8 {
        let a = place(address);
        let value = self.registers[a];
        if a == DONE || a == MET {
            self.registers[a] = 0;
        }
        value
    }

    /// Writes a register.
    pub fn write(&mut self, address: u16, value: u8) {
        self.registers[place(address)] = value;
    }

    /// Draws a whole picture of lines of `N` dots.
    pub fn draw<const N: usize>(&mut self, lines: &mut [[u8; N]]) {
        let (dx, dy) = self.offset;
        let r = &mut self.registers;
        (r[DONE], r[MET]) = (0, 0);
        // Lines until each object starts, or eighths of its rows that are left.
        let mut count = OBJECTS.map(|o| i32::from(r[o + 12]) + dy);
        let (mut shown, mut again) = ([false; 4], [false; 4]);
        for (y, row) in lines.iter_mut().enumerate() {
            row.fill(0);
            for (i, &o) in OBJECTS.iter().enumerate() {
                if count[i] == 0 {
                    count[i] = 80;
                    shown[i] = true;
                }
                if !shown[i] {
                    count[i] -= 1;
                    continue;
                }
                let step = 8 >> (r[0xC0] >> (2 * i) & 3);
                count[i] -= step;
                let dots = r[o + 9 - (count[i] >> 3) as usize];
                let colour = r[0xC1 + i / 2] >> (if i & 1 == 0 { 3 } else { 0 }) & 7;
                let at = i32::from(r[o + if again[i] { 11 } else { 10 }]) + dx;
                if dots != 0 {
                    for n in 0..64 / step {
                        let x = at + n;
                        if dots << ((n * step) >> 3) & 0x80 != 0 && (0..N as i32).contains(&x) {
                            row[x as usize] |= colour | SOLID | 0x10 << i;
                        }
                    }
                }
                if count[i] == 0 {
                    r[DONE] |= 8 >> i;
                    count[i] = 1 + i32::from(r[o + 13]);
                    (shown[i], again[i]) = (false, true);
                }
            }
            let ground = r[0xC6] & 7;
            let line = y as i32 - dy;
            let score = line - if r[0xC3] & 1 == 0 { 20 } else { 200 };
            if (0..20).contains(&score) {
                let places = if r[0xC3] & 2 == 0 { [48, 64, 96, 112] } else { [48, 64, 80, 96] };
                for (i, left) in places.into_iter().enumerate() {
                    let digit = r[0xC8 + i / 2] >> (if i & 1 == 0 { 4 } else { 0 }) & 15;
                    let dots = DIGITS.get(usize::from(digit)).map_or(0, |d| d[score as usize / 4]);
                    for n in (0..12).filter(|n| dots >> n & 1 != 0) {
                        if let Some(to) = row.get_mut((left + dx + n) as usize) {
                            *to |= ground | SOLID;
                        }
                    }
                }
            }
            let on = r[0xC6] & 8 != 0;
            let touched = row.iter().any(|&d| d & 0xF0 != 0);
            if on || touched {
                Self::finish(r, row, (dx, line - 20), on);
            }
        }
    }

    /// What objects touch on a line, and the grid behind them.
    fn finish(r: &mut [u8; 0x100], row: &mut [u8], (dx, y): (i32, i32), on: bool) {
        let mut grid = 0;
        let mut wide = 1;
        if on && (0..200).contains(&y) {
            let y = y as usize;
            let bars = 0x80 + y / 20 * 4 + if y % 20 >= 2 { 2 } else { 0 };
            grid = u16::from_be_bytes([r[bars], r[bars + 1]]);
            let across = r[0xA8 + y / 40];
            let part = match y % 20 {
                11.. => 2,
                2.. => 1,
                _ => 0,
            };
            wide = match across >> 6 {
                _ if across >> (part + if y % 40 >= 20 { 3 } else { 0 }) & 1 != 0 => 8,
                3 => 4,
                1 => 2,
                _ => 1,
            };
        }
        let ground = r[0xC6] & 7;
        let screen = if on { r[0xC6] >> 4 & 7 } else { 0 };
        for (x, dot) in row.iter_mut().enumerate() {
            let who = *dot >> 4;
            for (pair, bit) in [(3, 32), (5, 16), (9, 8), (6, 4), (10, 2), (12, 1)] {
                if who & pair == pair {
                    r[MET] |= bit;
                }
            }
            let at = x as i32 - dx - 32;
            let bar = (0..128).contains(&at) && grid << (at >> 3) & 0x8000 != 0 && at & 7 < wide;
            if bar {
                r[DONE] |= (who & 1) << 7 | (who & 2) << 5 | (who & 4) << 3 | (who & 8) << 1;
            }
            if *dot & SOLID == 0 {
                *dot = if bar { ground } else { screen };
            }
            *dot &= 15;
        }
    }
}

impl Stateful for Pvi {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.registers);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn objects_that_touch_are_noted_until_they_are_read() {
        let mut p = Pvi::new((0, 0));
        for o in [0x00, 0x10] {
            p.write(o, 0x80);
            p.write(o + 10, 20);
            p.write(o + 12, 5);
        }
        p.write(0xC1, 0o25);
        let mut lines = vec![[0; 64]; 40];
        p.draw(&mut lines);
        assert_eq!(lines[5][20], SOLID | 0o2 | 0o5);
        assert_eq!(lines[4][20], 0);
        assert_eq!(p.read(0xCB), 0x20);
        assert_eq!(p.read(0xCB), 0);
    }
}
