//! Star Wars' arithmetic: the matrix processor, which multiplies and adds under a microprogram in
//! four PROMs, the divider, and the random number generator.
//!
//! Ported from MAME's `src/mame/atari/starwars_m.cpp` (`BSD-3-Clause`, Steve Baines, Frank
//! Palazzolo). The random numbers follow that file's description of the board's shift register.

use forge_state::{StateIo, Stateful};

/// Instructions that a run may take before it is given up.
const MOST: u32 = 100_000;

/// The strobes of an instruction word's upper byte.
const LOAD_ACC: u16 = 0x0100;
const STORE_ACC: u16 = 0x0200;
const HALT: u16 = 0x0400;
const NEXT_BLOCK: u16 = 0x0800;
const CLEAR_ACC: u16 = 0x1000;
const LOAD_C: u16 = 0x2000;
const LOAD_B: u16 = 0x4000;
const LOAD_A: u16 = 0x8000;

/// What each bit of the random register, all bits turned over, has become after 1, 2, 4 ... shifts.
/// Turned over, the register is linear: the new bit is bits 22 and 4 added without a carry.
const JUMPS: [[u32; 23]; 23] = {
    let mut t = [[0; 23]; 23];
    let mut bit = 0;
    while bit < 23 {
        let s = 1u32 << bit;
        t[0][bit] = (s << 1 | (s >> 22 ^ s >> 4) & 1) & 0x7F_FFFF;
        bit += 1;
    }
    let mut step = 1;
    while step < 23 {
        let mut bit = 0;
        while bit < 23 {
            t[step][bit] = jump(&t[step - 1], t[step - 1][bit]);
            bit += 1;
        }
        step += 1;
    }
    t
};

const fn jump(table: &[u32; 23], mut s: u32) -> u32 {
    let mut to = 0;
    while s != 0 {
        to ^= table[s.trailing_zeros() as usize];
        s &= s - 1;
    }
    to
}

/// The processor, the divider and the generator.
#[derive(Clone, Debug)]
pub struct Matrix {
    program: Vec<u16>,
    /// Where it is in the program, and the block of its RAM that it works on.
    at: u16,
    block: u16,
    a: i16,
    b: i16,
    c: i16,
    acc: i32,
    divisor: u16,
    dividend: u16,
    quotient: u16,
    rest: u16,
    /// The random shift register, 23 bits, and the cycle it was last brought up to.
    random: u32,
    random_at: u64,
}

impl Matrix {
    /// With the microprogram's four PROMs, the highest four bits first.
    pub fn new(proms: &[u8]) -> Self {
        let nibble = |prom: usize, i: usize| {
            u16::from(proms.get(prom * 0x400 + i).copied().unwrap_or(0) & 0xF)
        };
        let program = (0..0x400)
            .map(|i| nibble(0, i) << 12 | nibble(1, i) << 8 | nibble(2, i) << 4 | nibble(3, i))
            .collect();
        Self {
            program,
            at: 0,
            block: 0,
            a: 0,
            b: 0,
            c: 0,
            acc: 0,
            divisor: 0,
            dividend: 0,
            quotient: 0,
            rest: 0,
            random: 0,
            random_at: 0,
        }
    }

    /// Back to power on.
    pub fn reset(&mut self) {
        let program = std::mem::take(&mut self.program);
        *self = Self { program, ..Self::new(&[]) };
    }

    /// Runs the program from `page` on the processor's RAM; returns the 12.096 MHz cycles it takes.
    pub fn run(&mut self, page: u8, ram: &mut [u8]) -> u64 {
        self.at = u16::from(page) << 2;
        let mut cycles = 0;
        for _ in 0..MOST {
            cycles += 5;
            let word = self.program[usize::from(self.at & 0x3FF)];
            let place = if word & 0x80 == 0 { word & 3 | self.block << 2 } else { word & 0x7F };
            let place = usize::from(place & 0x7FF) * 2;
            let value = i16::from_be_bytes([ram[place], ram[place + 1]]);
            if word & CLEAR_ACC != 0 {
                self.acc = 0;
            }
            if word & LOAD_ACC != 0 {
                self.acc = i32::from(value) << 16;
            }
            if word & STORE_ACC != 0 {
                let [high, low, ..] = self.acc.to_be_bytes();
                (ram[place], ram[place + 1]) = (high, low);
            }
            if word & NEXT_BLOCK != 0 {
                self.block = (self.block + 1) & 0x1FF;
            }
            if word & LOAD_C != 0 {
                self.c = value;
                // Serial: a subtractor feeds the multiplier, which feeds the adder, each a bit late.
                let difference = i32::from(self.a) - i32::from(self.b);
                let product = (difference << 1).wrapping_mul(i32::from(self.c));
                self.acc = self.acc.wrapping_add(product << 1);
                // Only the signs are left in their shift registers.
                (self.a, self.b) = (self.a >> 15, self.b >> 15);
                cycles += 33;
            }
            if word & LOAD_B != 0 {
                self.b = value;
            }
            if word & LOAD_A != 0 {
                self.a = value;
            }
            self.at = self.at & 0x300 | (self.at + 1) & 0xFF;
            if word & HALT != 0 {
                break;
            }
        }
        cycles
    }

    /// A write to the registers, but for the one that starts a run.
    pub fn write(&mut self, register: u16, data: u8) {
        let low = |r: u16| r & 0xFF00 | u16::from(data);
        let high = |r: u16| r & 0x00FF | u16::from(data) << 8;
        match register {
            1 => self.block = high(self.block) & 0x1FF,
            2 => self.block = low(self.block),
            4 => {
                self.divisor = high(self.divisor);
                (self.rest, self.quotient) = (self.dividend, 0);
            }
            5 => {
                self.divisor = low(self.divisor);
                self.divide();
            }
            6 => self.dividend = high(self.dividend),
            7 => self.dividend = low(self.dividend),
            _ => {}
        }
    }

    /// Restoring division, 15 steps, with the board's results for what it cannot divide.
    fn divide(&mut self) {
        for _ in 1..16 {
            let less = u32::from(self.rest) + u32::from(self.divisor ^ 0xFFFF) + 1;
            let fits = less & 0x1_0000 != 0;
            self.quotient = self.quotient << 1 | u16::from(fits);
            self.rest = (if fits { less as u16 } else { self.rest }) << 1;
        }
    }

    /// The quotient.
    pub const fn quotient(&self) -> u16 {
        self.quotient
    }

    /// Holds the random shift register at 0 up to the processor's `cycle`.
    pub fn clear_random(&mut self, cycle: u64) {
        (self.random, self.random_at) = (0, cycle);
    }

    /// The random number at the processor's `cycle`: 8 bits of a register that shifts twice in one.
    pub fn random(&mut self, cycle: u64) -> u8 {
        let mut shifts = (cycle - self.random_at) * 2 % 0x7F_FFFF;
        self.random_at = cycle;
        if shifts >= 512 {
            let mut turned = !self.random & 0x7F_FFFF;
            for (step, table) in JUMPS.iter().enumerate().skip(9) {
                if shifts >> step & 1 != 0 {
                    turned = jump(table, turned);
                }
            }
            self.random = !turned & 0x7F_FFFF;
            shifts &= 511;
        }
        // Bits 22 and 4 feed it, so five new bits never depend on each other.
        while shifts >= 5 {
            self.random =
                (self.random << 5 | (!(self.random >> 18 ^ self.random) & 0x1F)) & 0x7F_FFFF;
            shifts -= 5;
        }
        for _ in 0..shifts {
            self.random =
                (self.random << 1 | (!(self.random >> 22 ^ self.random >> 4) & 1)) & 0x7F_FFFF;
        }
        (self.random >> 8) as u8
    }
}

impl Stateful for Matrix {
    fn state(&mut self, io: &mut StateIo) {
        self.at.state(io);
        self.block.state(io);
        self.a.state(io);
        self.b.state(io);
        self.c.state(io);
        self.acc.state(io);
        self.divisor.state(io);
        self.dividend.state(io);
        self.quotient.state(io);
        self.rest.state(io);
        self.random.state(io);
        self.random_at.state(io);
        if io.loading() {
            self.block &= 0x1FF;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proms(words: &[u16]) -> Vec<u8> {
        let mut out = vec![0; 0x1000];
        for (i, w) in words.iter().enumerate() {
            for n in 0..4 {
                out[n * 0x400 + i] = (w >> (12 - 4 * n)) as u8 & 0xF;
            }
        }
        out
    }

    #[test]
    fn it_multiplies_a_difference_and_adds() {
        // A from word 1, B from word 2, C from word 3 with the accumulator clear, result to word 4.
        let mut m = Matrix::new(&proms(&[0x8081, 0x4082, 0x3083, 0x0684]));
        let mut ram = vec![0; 0x1000];
        let mut put = |at: usize, v: i16| {
            ram[at * 2..at * 2 + 2].copy_from_slice(&v.to_be_bytes());
        };
        put(1, 0x2000);
        put(2, -0x1000);
        put(3, 0x4000);
        let cycles = m.run(0, &mut ram);
        assert_eq!(i16::from_be_bytes([ram[8], ram[9]]), 0x3000);
        assert_eq!(cycles, 4 * 5 + 33);
    }

    #[test]
    fn it_divides_fractions() {
        let mut m = Matrix::new(&[]);
        for (r, v) in [(6, 0x10), (7, 0), (4, 0x40), (5, 0)] {
            m.write(r, v);
        }
        assert_eq!(m.quotient(), 0x4000 / 4);
    }

    #[test]
    fn its_random_numbers_do_not_depend_on_how_often_it_is_read() {
        let (mut a, mut b) = (Matrix::new(&[]), Matrix::new(&[]));
        for c in 1..=1000 {
            b.random(c);
        }
        assert_eq!(a.random(1000), b.random(1000));
        assert_ne!(a.random(1100), a.random(1200));
    }

    #[test]
    fn the_random_register_jumps_to_where_single_shifts_lead() {
        let mut far = Matrix::new(&[]);
        let mut near = Matrix::new(&[]);
        let mut cycle = 0;
        for gap in [1, 255, 256, 257, 700, 4_096, 36_864, 100_003] {
            for step in cycle..cycle + gap {
                near.random(step + 1);
            }
            cycle += gap;
            far.random(cycle);
            assert_eq!(far.random, near.random, "{gap}");
        }
    }
}
