//! The BSMT2000, Brian Schmidt's sample player: a TMS320C15 with a program of its own in its ROM.
//!
//! That program is not needed or used here, and was not read: [`Bsmt`] was worked out from the writes of
//! the sound programs of Tattoo Assassins and Battletoads and the samples that MAME's chip put out for
//! them.

use forge_state::{StateIo, Stateful};

/// The most voices a mode has.
const MAX_VOICES: usize = 12;

/// A BSMT2000 in one of its modes with 8-bit voices, `n` of them (11 or 12). Register `v` is a
/// voice's position and `n + v` its fraction, `2n + v` the rate (5.11 fixed point),
/// `3n + v` and `4n + v` the loop's end and start, `5n + v` the 64 KiB bank, and `6n + v` and `7n + v`
/// the right and left volumes; with 12 voices these two are at `7n + v` and `8n + v`, and nothing is
/// written to `6n + v`. A voice plays without interpolation. One with rate 0 is silent with 11 voices, and
/// with 12 it holds its sample.
///
/// Not emulated, as the games only clear it: the 11-voice mode's voice for compressed samples
/// (registers from `0x6D`).
#[derive(Clone, Debug)]
pub struct Bsmt {
    voices: usize,
    regs: [u16; 0x80],
    /// Each voice's position, 16.16.
    position: [u32; MAX_VOICES],
    /// A write that the chip has not taken yet: the register and its value.
    pub pending: Option<(u8, u16)>,
}

impl Bsmt {
    /// A chip in its mode with `voices` voices.
    #[must_use]
    pub fn new(voices: usize) -> Self {
        let voices = voices.clamp(1, MAX_VOICES);
        Self { voices, regs: [0; 0x80], position: [0; MAX_VOICES], pending: None }
    }

    /// The reset line. A waiting write goes on waiting.
    pub fn reset(&mut self) {
        *self = Self { pending: self.pending, ..Self::new(self.voices) };
    }

    /// Takes a waiting write. True when there was one.
    pub fn take(&mut self) -> bool {
        let Some((reg, val)) = self.pending.take() else { return false };
        let (reg, n) = (usize::from(reg & 0x7F), self.voices);
        self.regs[reg] = val;
        if reg < n {
            self.position[reg] = u32::from(val) << 16 | self.position[reg] & 0xFFFF;
        } else if reg < 2 * n {
            let p = &mut self.position[reg - n];
            *p = *p & 0xFFFF_0000 | u32::from(val);
        }
        true
    }

    /// The next sample, left and right.
    pub fn sample(&mut self, rom: &[u8]) -> (i16, i16) {
        let (mut left, mut right) = (0i32, 0i32);
        let n = self.voices;
        let volumes = if n == 12 { 7 } else { 6 };
        for v in 0..n {
            let reg = |group: usize| u32::from(self.regs[group * n + v]);
            let rate = reg(2);
            if rate == 0 && n != 12 {
                continue;
            }
            let p = self.position[v];
            let at = (reg(5) << 16 | p >> 16) as usize;
            let s = i32::from(rom.get(at).copied().unwrap_or(0) as i8);
            right += (s * i32::from(reg(volumes) as u16 as i16)) >> 8;
            left += (s * i32::from(reg(volumes + 1) as u16 as i16)) >> 8;
            let mut next = p.wrapping_add(rate << 5);
            let (end, start) = (reg(3), reg(4));
            if next >> 16 >= end {
                next = next.wrapping_sub(end.wrapping_sub(start) << 16);
            }
            self.position[v] = next;
        }
        let fit = |s: i32| s.clamp(i16::MIN.into(), i16::MAX.into()) as i16;
        (fit(left), fit(right))
    }
}

impl Stateful for Bsmt {
    fn state(&mut self, io: &mut StateIo) {
        self.regs.state(io);
        for p in &mut self.position[..self.voices] {
            p.state(io);
        }
        self.pending.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_voice_steps_by_its_rate_and_loops_without_interpolation() {
        let mut chip = Bsmt::new(11);
        let rom: Vec<u8> = (0..16).map(|i| i * 4).collect();
        // Voice 1: from 2.5, rate 1.5, loop 4 to 8, volumes 0x100 (left) and 0x200 (right).
        for (reg, val) in [
            (0x01, 2),
            (0x0C, 0x8000),
            (0x17, 0x0C00),
            (0x22, 8),
            (0x2D, 4),
            (0x38, 0),
            (0x43, 0x200),
            (0x4E, 0x100),
        ] {
            chip.pending = Some((reg, val));
            assert!(chip.take());
        }
        let played: Vec<_> = (0..6).map(|_| chip.sample(&rom)).collect();
        // 2.5, 4.0, 5.5, 7.0, then 8.5 - 4 = 4.5, 6.0.
        assert_eq!(played, [2, 4, 5, 7, 4, 6].map(|p| (p * 4, p * 8)));
    }
}
