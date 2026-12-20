//! Victory's drawing processor: seven commands that the Z80 gives through registers, or that the
//! processor takes from a list in the second half of its three planes.

use forge_state::{StateIo, Stateful};

use super::CLOCK;
use crate::state_all;

/// States a second: 11.289 MHz over 8.
const STATES: u64 = 1_411_125;
/// The steps of a list that one frame's worth of time allows: a list that calls itself ends.
const STEPS: u32 = 4_096;

/// Green, blue and red.
type Planes = [Box<[u8; 0x4000]>; 3];

/// The processor with its RAM.
pub struct Micro {
    /// Its three planes: 0x2000 bytes of picture and as many of commands and sprites.
    ram: Planes,
    i: u16,
    pc: u16,
    /// G, B and R.
    colour: [u8; 3],
    x: u8,
    y: u8,
    command: u8,
    /// What it draws met what was there, and where.
    pub met: bool,
    /// X and Y of the last place.
    pub met_at: [u8; 2],
    /// The Z80's cycle at which it was started, and the states it needs since then.
    started: u64,
    states: u64,
}

impl Default for Micro {
    fn default() -> Self {
        Self {
            ram: std::array::from_fn(|_| Box::new([0; 0x4000])),
            i: 0,
            pc: 0,
            colour: [0; 3],
            x: 0,
            y: 0,
            command: 0,
            met: false,
            met_at: [0; 2],
            started: 0,
            states: 0,
        }
    }
}

impl Micro {
    /// Row `y` of the picture, a byte a dot: green is bit 0, blue 1 and red 2.
    pub fn row(&self, y: usize) -> [u8; 256] {
        let mut out = [0; 256];
        let rows = self.ram.each_ref().map(|p| &p[y * 32..][..32]);
        for (n, to) in out.as_chunks_mut::<8>().0.iter_mut().enumerate() {
            let planes = [rows[0][n], rows[1][n], rows[2][n]];
            if planes != [0; 3] {
                *to = super::unplane(planes);
            }
        }
        out
    }

    /// Whether it still works at the Z80's cycle `at`.
    pub fn busy(&self, at: u64) -> bool {
        (at - self.started) * STATES < self.states * CLOCK
    }

    fn count(&mut self, states: u64, at: u64) {
        if self.busy(at) {
            self.states += states;
        } else {
            (self.started, self.states) = (at, states);
        }
    }

    /// Writes register `reg` at the Z80's cycle `at`; the last register of a command starts it.
    pub fn write(&mut self, reg: u8, value: u8, at: u64) {
        match reg {
            0 => self.i = self.i & 0xFF00 | u16::from(value),
            1 => self.i = self.i & 0x00FF | u16::from(value) << 8,
            2 => self.command = value,
            3 => self.colour[0] = value,
            4 => self.x = value,
            5 => self.y = value,
            6 => self.colour[2] = value,
            _ => self.colour[1] = value,
        }
        match (self.command & 7, reg) {
            (5, 1) => self.line(at),
            (6, 2) => self.copy(at),
            (3, 4) => self.sprite(at),
            (4, 5) => self.list(at),
            (2, 7) => self.store(at),
            (7, 7) => self.dot(at),
            _ => {}
        }
    }

    /// The planes that the command's bits 4 to 6 choose.
    fn chosen(&self) -> [bool; 3] {
        [0x10, 0x20, 0x40].map(|bit| self.command & bit != 0)
    }

    /// Whether what is drawn is checked against what is there: the first place is kept.
    fn checks(&self) -> bool {
        self.command & 8 != 0 && !self.met
    }

    /// XORs eight dots into a plane; true if any met one that was lit.
    fn xor(&mut self, plane: usize, at: usize, dots: u8, shift: u32) -> bool {
        let [one, two] = (u16::from(dots) << 8 >> shift).to_be_bytes();
        let p = &mut self.ram[plane];
        let (a, b) = (at & 0x3FFF, (at + 1) & 0x3FFF);
        let met = p[a] & one | p[b] & two != 0;
        p[a] ^= one;
        p[b] ^= two;
        met
    }

    /// Command 2: a byte to the RAM.
    fn store(&mut self, at: u64) {
        let to = usize::from(self.i & 0x3FFF);
        self.i = self.i.wrapping_add(1);
        for (n, on) in self.chosen().into_iter().enumerate() {
            if on {
                self.ram[n][to] = self.colour[n];
            }
        }
        self.count(3, at);
    }

    /// Command 3: a sprite, column by column.
    fn sprite(&mut self, at: u64) {
        let size = self.colour[2];
        let rows = 64 - usize::from(size & 31) * 2;
        let columns = 8 - (size >> 5);
        let shift = u32::from(self.x & 7);
        let chosen = self.chosen();
        for _ in 0..columns {
            for row in 0..rows {
                let y = self.y.wrapping_add(row as u8);
                let from = usize::from(self.i & 0x3FFF);
                self.i = self.i.wrapping_add(1);
                let to = usize::from(y) * 32 + usize::from(self.x / 8);
                let checks = self.checks();
                for plane in (0..3).filter(|&n| chosen[n]) {
                    let dots = self.ram[plane][from];
                    if self.xor(plane, to, dots, shift) && checks {
                        (self.met, self.met_at) = (true, [self.x, y]);
                    }
                }
            }
            self.x = self.x.wrapping_add(8);
        }
        self.count(3 + (2 + 2 * rows as u64) * u64::from(columns), at);
    }

    /// Command 4: a list of commands.
    fn list(&mut self, at: u64) {
        self.count(4, at);
        self.pc = u16::from(self.y) << 1;
        let mut again = false;
        for _ in 0..STEPS {
            let (a, b) = (0x2000 + usize::from(self.pc), 0x2001 + usize::from(self.pc));
            let [g, blue, r] = &self.ram;
            self.command = g[a];
            self.i = u16::from_be_bytes([blue[a], r[a]]);
            (self.colour[2], self.x, self.y) = (g[b], r[b], blue[b]);
            self.pc = (self.pc + 2) & 0x1FF;
            let more = self.command & 0x80 != 0;
            // The first two do nothing, and leave it to go on or not as the last one did.
            match self.command & 7 {
                2 => {
                    self.store(at);
                    again = false;
                }
                3 => {
                    self.sprite(at);
                    again = more;
                }
                4 => {
                    self.pc = u16::from(self.y) << 1;
                    again = true;
                }
                5 => {
                    self.line(at);
                    again = more;
                }
                6 => {
                    self.copy(at);
                    again = more;
                }
                7 => {
                    self.dot(at);
                    again = more;
                }
                _ => {}
            }
            if !again {
                break;
            }
        }
    }

    /// Command 5: a line, eight dots of each colour at every step.
    fn line(&mut self, at: u64) {
        const WAYS: [[i8; 4]; 8] = [
            [1, 0, 1, -1],
            [0, -1, 1, -1],
            [0, -1, -1, -1],
            [-1, 0, -1, -1],
            [-1, 0, -1, 1],
            [0, 1, -1, 1],
            [0, 1, 1, 1],
            [1, 0, 1, 1],
        ];
        let [dx, dy, ex, ey] = WAYS[usize::from(self.command >> 4 & 7)];
        let (mut x, mut y) = (self.x, self.y);
        let [slope, from] = self.i.to_be_bytes();
        let mut sum = 0x80u8;
        let checks = self.checks();
        for _ in usize::from(from)..0x100 {
            let to = usize::from(y) * 32 + usize::from(x / 8);
            let mut met = false;
            for plane in 0..3 {
                met |= self.xor(plane, to, self.colour[plane], u32::from(x & 7));
            }
            if met && checks {
                (self.met, self.met_at) = (true, [x, y]);
            }
            let (next, carry) = sum.overflowing_add(slope);
            sum = next;
            let (sx, sy) = if carry { (ex, ey) } else { (dx, dy) };
            x = x.wrapping_add_signed(sx);
            y = y.wrapping_add_signed(sy);
        }
        self.x = x;
        self.count(3 + 2 * (0x100 - u64::from(from)), at);
    }

    /// Command 6: copies into the list's RAM.
    fn copy(&mut self, at: u64) {
        self.pc = u16::from(self.y) << 1;
        let first = u16::from(self.colour[2] & 31) << 1;
        let chosen = self.chosen();
        for _ in first..64 {
            let from = usize::from(self.i & 0x3FFF);
            self.i = self.i.wrapping_add(1);
            let to = 0x2000 + usize::from(self.pc);
            self.pc = (self.pc + 1) & 0x1FF;
            for plane in (0..3).filter(|&n| chosen[n]) {
                self.ram[plane][to] = self.ram[plane][from];
            }
        }
        self.count(3 + 2 * (64 - u64::from(first)), at);
    }

    /// Command 7: eight dots.
    fn dot(&mut self, at: u64) {
        let to = usize::from(self.y) * 32 + usize::from(self.x / 8);
        let (checks, chosen) = (self.checks(), self.chosen());
        for plane in (0..3).filter(|&n| chosen[n]) {
            let met = self.xor(plane, to, self.colour[plane], u32::from(self.x & 7));
            if met && checks {
                (self.met, self.met_at) = (true, [self.x.wrapping_add(8), self.y]);
            }
        }
        self.count(4, at);
    }
}

impl Stateful for Micro {
    fn state(&mut self, io: &mut StateIo) {
        for p in &mut self.ram {
            p.state(io);
        }
        state_all!(io, self.i, self.pc, self.colour, self.x, self.y, self.command, self.met);
        state_all!(io, self.met_at, self.started, self.states);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dot_drawn_twice_is_gone_and_met_itself() {
        let mut m = Micro::default();
        for _ in 0..2 {
            for (reg, value) in [(2, 0x1F), (4, 20), (5, 3), (3, 0xC0), (7, 0)] {
                m.write(reg, value, 0);
            }
            if !m.met {
                assert_eq!(m.row(3)[19..24], [0, 1, 1, 0, 0]);
            }
        }
        assert!(m.met);
        assert_eq!(m.met_at, [28, 3]);
        assert_eq!(m.row(3), [0; 256]);
        assert!(m.busy(0) && !m.busy(CLOCK));
    }
}
