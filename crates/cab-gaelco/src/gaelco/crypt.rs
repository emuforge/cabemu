//! The video RAM encryption of Gaelco's boards from Thunder Hoop to World Rally: the 68000
//! writes scrambled words and the board's logic stores them in the clear.
//!
//! A port of MAME 0.289's `src/mame/gaelco/gaelcrpt.cpp` (BSD-3-Clause, Manuel Abadia, with
//! information from Gaelco). The second word of a 32-bit write depends on the first. The logic
//! tells such a pair from two single writes by its bus cycles: they follow each other with no
//! fetch between.

use forge_state::{StateIo, Stateful};

/// Bit `n` of `x` as 0 or 1.
const fn bit(x: u16, n: u32) -> u16 {
    (x >> n) & 1
}

/// `x` with its bits taken from the places in `from`, the highest first.
fn swap(x: u16, from: [u32; 16]) -> u16 {
    from.iter().fold(0, |out, &n| (out << 1) | bit(x, n))
}

/// The decryption logic and the write it saw last.
#[derive(Clone, Debug)]
pub struct VramCrypt {
    key1: u16,
    key2: u16,
    /// The next word address that would be the second half of a 32-bit write, if any.
    next: u32,
    /// The cycle of the first half.
    at: u64,
    encrypted: u16,
    decrypted: u16,
}

impl VramCrypt {
    const NONE: u32 = u32::MAX;

    /// The logic with a board's two keys.
    #[must_use]
    pub const fn new(key1: u16, key2: u16) -> Self {
        Self { key1, key2, next: Self::NONE, at: 0, encrypted: 0, decrypted: 0 }
    }

    /// Forgets the last write.
    pub fn reset(&mut self) {
        self.next = Self::NONE;
        (self.at, self.encrypted, self.decrypted) = (0, 0, 0);
    }

    /// The word stored for `data` written to word address `offset` at cycle `at`.
    pub fn write(&mut self, offset: u32, data: u16, at: u64) -> u16 {
        if offset == self.next && at <= self.at + 4 {
            self.next = Self::NONE;
            return self.decrypt(self.encrypted, self.decrypted, data);
        }
        self.next = offset + 1;
        self.at = at;
        self.encrypted = data;
        self.decrypted = self.decrypt(0, 0, data);
        self.decrypted
    }

    fn decrypt(&self, enc_prev: u16, dec_prev: u16, enc: u16) -> u16 {
        let kind = (bit(dec_prev, 12) << 1) | bit(dec_prev, 2);
        let mut res = match (bit(dec_prev, 8) << 1) | bit(dec_prev, 7) {
            0 => swap(enc, [1, 2, 0, 14, 12, 15, 4, 8, 13, 7, 3, 6, 11, 5, 10, 9]),
            1 => swap(enc, [14, 10, 4, 15, 1, 6, 12, 11, 8, 0, 9, 13, 7, 3, 5, 2]),
            2 => swap(enc, [2, 13, 15, 1, 12, 8, 14, 4, 6, 0, 9, 5, 10, 7, 3, 11]),
            _ => swap(enc, [3, 8, 1, 13, 14, 4, 15, 0, 10, 2, 7, 12, 6, 11, 9, 5]),
        };
        res ^= self.key2;

        let (e, d) = (|n| bit(enc_prev, n), |n| bit(dec_prev, n));
        let pack = |bits: &[u16]| bits.iter().rev().fold(0, |k, b| (k << 1) | b);
        let k = match kind {
            0 => pack(&[0, 1, 0, 1, 1, 1]),
            1 => pack(&[d(0), d(1), d(1), e(3), e(8), e(15)]),
            2 => pack(&[e(5), d(5), e(7), e(3), e(13), e(14)]),
            _ => pack(&[e(0), e(9), e(6), d(4), e(2), d(11)]),
        } ^ self.key1;
        res = (res & 0xFFC0) | (res.wrapping_add(k) & 0x003F);
        res ^= self.key1;

        let k = match kind {
            0 => pack(&[bit(enc, 9), bit(res, 2), bit(enc, 5), bit(res, 5), bit(res, 4)]),
            1 => pack(&[d(2), e(4), d(14), bit(res, 1), d(12)]),
            2 => pack(&[e(6), d(6), d(15), bit(res, 0), d(7)]),
            _ => pack(&[d(2), d(9), e(5), d(1), e(10)]),
        } ^ self.key1;
        res = (res & 0x003F)
            | (res.wrapping_add(k << 6) & 0x07C0)
            | (res.wrapping_add(k << 11) & 0xF800);
        res ^= (self.key1 << 6) | (self.key1 << 11);

        swap(res, [2, 6, 0, 11, 14, 12, 7, 10, 5, 4, 8, 3, 9, 1, 13, 15])
    }
}

impl Stateful for VramCrypt {
    fn state(&mut self, io: &mut StateIo) {
        self.next.state(io);
        self.at.state(io);
        self.encrypted.state(io);
        self.decrypted.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_bus_cycles_that_follow_each_other_are_a_pair() {
        let single = VramCrypt::new(0x1F, 0x522A).write(1, 0x1234, 0);
        let mut pair = VramCrypt::new(0x1F, 0x522A);
        pair.write(0, 0xABCD, 100);
        let second = pair.write(1, 0x1234, 104);
        assert_ne!(second, single);
        let mut apart = VramCrypt::new(0x1F, 0x522A);
        apart.write(0, 0xABCD, 100);
        assert_eq!(apart.write(1, 0x1234, 112), single);
    }
}
