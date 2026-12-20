//! Atari's mathbox, a bit-slice processor of four 2901s that turns and projects points for
//! Battlezone, Red Baron and Tempest.
//!
//! Ported from MAME's `src/mame/atari/mathbox.cpp` (`BSD-3-Clause`, Eric Smith): what each of its
//! microprograms computes, done at once.

use forge_state::{StateIo, Stateful};

/// The registers of the 2901s, and the result.
#[derive(Clone, Debug, Default)]
pub struct Mathbox {
    r: [i16; 16],
    result: i16,
}

/// The upper and lower half of a product.
fn product(a: i32, b: i16) -> (i16, i16) {
    let p = a.wrapping_mul(i32::from(b));
    ((p >> 16) as i16, p as i16)
}

/// Half of a register, without its sign.
fn half(v: i16) -> i16 {
    (v as u16 >> 1) as i16
}

fn low(old: i16, data: u8) -> i16 {
    (old as u16 & 0xFF00 | u16::from(data)) as i16
}

fn high(old: i16, data: u8) -> i16 {
    (old as u16 & 0x00FF | u16::from(data) << 8) as i16
}

impl Mathbox {
    /// The result's low byte.
    pub fn low(&self) -> u8 {
        self.result as u8
    }

    /// The result's high byte.
    pub fn high(&self) -> u8 {
        (self.result >> 8) as u8
    }

    /// Starts the microprogram that a write of `data` at `offset` (`0..=31`) picks.
    pub fn go(&mut self, offset: u16, data: u8) {
        let r = &mut self.r;
        let set = |r: &mut [i16; 16], i: usize, v: i16| {
            r[i] = v;
            v
        };
        self.result = match offset & 0x1F {
            o @ 0x00..=0x0A if o & 1 == 0 => {
                let i = usize::from(o >> 1);
                set(r, i, low(r[i], data))
            }
            o @ 0x01..=0x09 => {
                let i = usize::from(o >> 1);
                set(r, i, high(r[i], data))
            }
            0x0C => set(r, 6, i16::from(data)),
            0x15 => set(r, 7, low(r[7], data)),
            0x16 => set(r, 7, high(r[7], data)),
            0x1A => set(r, 8, low(r[8], data)),
            0x1B => set(r, 8, high(r[8], data)),
            0x0D => set(r, 10, low(r[10], data)),
            0x0E => set(r, 10, high(r[10], data)),
            0x0F => set(r, 11, low(r[11], data)),
            0x10 => set(r, 11, high(r[11], data)),
            0x17 => r[7],
            0x19 => r[8],
            0x18 => r[9],
            0x0B => {
                r[5] = high(r[5], data);
                r[15] = -1;
                r[4] = r[4].wrapping_sub(r[2]);
                r[5] = r[5].wrapping_sub(r[3]);
                self.turn()
            }
            0x11 => {
                r[5] = high(r[5], data);
                r[15] = 0;
                self.turn()
            }
            0x12 => self.turn_across(),
            0x13 => {
                let (bottom, top) = (r[9], r[8]);
                self.divide(bottom, top)
            }
            0x14 => {
                let (bottom, top) = (r[10], r[11]);
                self.divide(bottom, top)
            }
            0x1C => {
                r[5] = high(r[5], data);
                self.window()
            }
            0x1D => {
                r[3] = high(r[3], data);
                r[2] = r[2].wrapping_sub(r[0]).wrapping_abs();
                r[3] = r[3].wrapping_sub(r[1]).wrapping_abs();
                self.distance()
            }
            0x1E => self.distance(),
            _ => self.result,
        };
    }

    /// Adds two products that were rounded together: whether their halved low parts carry.
    fn carry(a: i16, b: i16) -> (i16, bool) {
        let sum = half(a).wrapping_add(half(b));
        (sum, sum < 0)
    }

    /// R7 = R0 * R4 - R1 * R5, and with R15 clear also the rest of the turn and its division.
    fn turn(&mut self) -> i16 {
        let r = &mut self.r;
        let (p, q) = product(i32::from(r[0]), r[4]);
        let (s, t) = product(-i32::from(r[1]), r[5]);
        r[12] = half(t);
        r[14] = half(q);
        r[7] = s.wrapping_add(p);
        if Self::carry(q, t).1 {
            r[7] = r[7].wrapping_add(1);
        }
        if r[15] < 0 {
            return r[7];
        }
        r[7] = r[7].wrapping_add(r[2]);
        self.turn_across()
    }

    /// R8 = R1 * R4 + R0 * R5, and with R15 clear R8 is then divided by R7.
    fn turn_across(&mut self) -> i16 {
        let r = &mut self.r;
        let (p, q) = product(i32::from(r[1]), r[4]);
        let (s, t) = product(i32::from(r[0]), r[5]);
        r[12] = half(t);
        r[8] = s.wrapping_add(p);
        let (sum, carry) = Self::carry(q, t);
        if carry {
            r[8] = r[8].wrapping_add(1);
        }
        r[9] = sum.wrapping_shl(1);
        if r[15] < 0 {
            return r[8];
        }
        r[8] = r[8].wrapping_add(r[3]);
        r[9] &= 0xFF00u16 as i16;
        let (bottom, top) = (r[9], r[8]);
        self.divide(bottom, top)
    }

    /// The 32-bit number `top`:`bottom` over R7, with R6 + 1 bits of quotient.
    fn divide(&mut self, bottom: i16, top: i16) -> i16 {
        let r = &mut self.r;
        r[12] = bottom;
        r[14] = r[7] ^ top;
        r[13] = top;
        let mut q;
        if top >= 0 {
            q = bottom;
        } else {
            r[13] = top.wrapping_neg().wrapping_sub(1);
            q = bottom.wrapping_neg().wrapping_sub(1);
            if q < 0 && i32::from(q) + 1 < 0 {
                r[13] = r[13].wrapping_add(1);
            }
            q = q.wrapping_add(1);
        }
        r[12] = r[7].wrapping_abs();
        r[15] = r[6];
        loop {
            r[13] = r[13].wrapping_sub(r[12]);
            let carry = i16::from(q < 0);
            q = q.wrapping_shl(1);
            if r[13] >= 0 {
                q = q.wrapping_add(1);
            } else {
                r[13] = r[13].wrapping_add(r[12]);
            }
            r[13] = r[13].wrapping_shl(1).wrapping_add(carry);
            r[15] = r[15].wrapping_sub(1);
            if r[15] < 0 {
                break;
            }
        }
        if r[14] >= 0 { q } else { q.wrapping_neg() }
    }

    /// Halves a line until its end lies on the edge of the view.
    fn window(&mut self) -> i16 {
        let r = &mut self.r;
        loop {
            r[14] = ((i32::from(r[4]) + i32::from(r[7])) >> 1) as i16;
            r[15] = ((i32::from(r[5]) + i32::from(r[8])) >> 1) as i16;
            if r[11] < r[14] && r[15] < r[14] && i32::from(r[14]) + i32::from(r[15]) >= 0 {
                (r[7], r[8]) = (r[14], r[15]);
            } else {
                (r[4], r[5]) = (r[14], r[15]);
            }
            r[6] = r[6].wrapping_sub(1);
            if r[6] < 0 {
                return r[8];
            }
        }
    }

    /// The longer of R2 and R3, and 3/8 of the shorter.
    fn distance(&mut self) -> i16 {
        let r = &mut self.r;
        (r[12], r[13]) = if r[3] >= r[2] { (r[2], r[3]) } else { (r[3], r[2]) };
        r[12] >>= 2;
        r[13] = r[13].wrapping_add(r[12]);
        r[12] >>= 1;
        r[13] = r[13].wrapping_add(r[12]);
        r[13]
    }
}

impl Stateful for Mathbox {
    fn state(&mut self, io: &mut StateIo) {
        self.r.state(io);
        self.result.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load(m: &mut Mathbox, reg: u16, v: i16) {
        let [l, h] = v.to_le_bytes();
        let at = [0, 2, 4, 6, 8][usize::from(reg)];
        m.go(at, l);
        m.go(at + 1, h);
    }

    #[test]
    fn a_turn_is_the_upper_half_of_the_two_products() {
        let mut m = Mathbox::default();
        // cos and sin of 30 degrees in 1.14, a point at (3000, 1000).
        load(&mut m, 0, 14189);
        load(&mut m, 1, 8192);
        load(&mut m, 2, 0);
        load(&mut m, 3, 0);
        load(&mut m, 4, 3000);
        m.go(0x0A, 1000u16 as u8);
        m.go(0x0B, (1000u16 >> 8) as u8);
        let x = i16::from_le_bytes([m.low(), m.high()]);
        assert!((i32::from(x) - (3000 * 14189 - 1000 * 8192) / 65536).abs() <= 1, "{x}");
        m.go(0x12, 0);
        let y = i16::from_le_bytes([m.low(), m.high()]);
        assert!((i32::from(y) - (3000 * 8192 + 1000 * 14189) / 65536).abs() <= 1, "{y}");
    }

    #[test]
    fn it_divides_signed_numbers() {
        let mut m = Mathbox::default();
        let run = |m: &mut Mathbox, top: i16, by: i16| {
            m.go(0x0C, 15);
            for (o, v) in [(0x0D, 0i16), (0x0F, top), (0x15, by)] {
                let [l, h] = v.to_le_bytes();
                m.go(o, l);
                m.go(o + 1, h);
            }
            m.go(0x14, 0);
            i16::from_le_bytes([m.low(), m.high()])
        };
        let want = (1000i32 << 15) / 4000;
        assert!((i32::from(run(&mut m, 1000, 4000)) - want).abs() <= 1);
        // A negative dividend without a lower half is taken as one step nearer to zero.
        assert!((i32::from(run(&mut m, -1000, 4000)) + want).abs() <= (1 << 15) / 4000 + 1);
        assert!((i32::from(run(&mut m, 1000, -4000)) + want).abs() <= 1);
    }

    #[test]
    fn a_distance_is_the_longer_side_and_three_eighths_of_the_shorter() {
        let mut m = Mathbox::default();
        load(&mut m, 0, 100);
        load(&mut m, 1, 100);
        load(&mut m, 2, 1700);
        m.go(6, 900u16 as u8);
        m.go(0x1D, (900u16 >> 8) as u8);
        assert_eq!(i16::from_le_bytes([m.low(), m.high()]), 1600 + 200 + 100);
    }
}
