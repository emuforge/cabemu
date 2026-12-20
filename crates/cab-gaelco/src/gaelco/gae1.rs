//! The sound half of Gaelco's custom chip GAE1 (later CG-1V): seven channels of 8-bit samples,
//! each with two chunks that follow each other.
//!
//! A port of MAME 0.289's `src/devices/sound/gaelco.cpp` (BSD-3-Clause, Manuel Abadia, David
//! Haywood). A channel has eight words, four a chunk: one unused, the volumes with the format and
//! ROM bank, the 256-byte page the sample ends at, and the bytes left. It plays from the
//! highest address down.

use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};

use super::common::merge;

/// Channels of the chip.
const CHANNELS: usize = 7;
/// The chip's words.
pub const REGS: usize = CHANNELS * 8;
/// Samples a second: 1 MHz by 128.
const RATE: (u64, u64) = (1_000_000, 128);

#[derive(Clone, Copy, Debug, Default)]
struct Channel {
    active: bool,
    looping: bool,
    /// Which of the two chunks plays.
    second: bool,
}

/// The chip and what it has played of this frame.
pub struct Gae1 {
    regs: [u16; REGS],
    channels: [Channel; CHANNELS],
    /// Where each ROM bank starts.
    banks: [usize; 4],
    /// Samples made since power on.
    made: u64,
    buf: Vec<i16>,
}

impl Gae1 {
    /// The chip with its ROM banks' places in the sample ROM.
    #[must_use]
    pub fn new(banks: [usize; 4]) -> Self {
        Self {
            regs: [0; REGS],
            channels: [Channel::default(); CHANNELS],
            banks,
            made: 0,
            buf: Vec::with_capacity(512),
        }
    }

    /// Back to power on, at `cycles` of a processor at `clock` Hz.
    pub fn reset(&mut self, cycles: u64, clock: u64) {
        self.regs = [0; REGS];
        self.channels = [Channel::default(); CHANNELS];
        self.made = cycles * RATE.0 / (clock * RATE.1);
        self.buf.clear();
    }

    /// One channel's next sample, left and right.
    #[inline]
    fn step(&mut self, ch: usize, rom: &[u8]) -> (i32, i32) {
        let chan = &mut self.channels[ch];
        let first = ch * 8 + if chan.looping && chan.second { 4 } else { 0 };
        let mode = self.regs[first + 1];
        let left = self.regs[first + 3];
        let end = self.banks[usize::from(mode & 3)] + (usize::from(self.regs[first + 2]) << 8);
        let level = |left: u16, volume: u16| {
            let byte = rom.get(end.wrapping_add(usize::from(left)).wrapping_sub(1));
            i32::from(byte.map_or(0, |&b| (b ^ 0x80) as i8)) * i32::from(volume & 0xF) * 256 / 15
        };
        let (vol_l, vol_r) = (mode >> 12, mode >> 8);
        let mut next = left.wrapping_sub(1);
        let out = match (mode >> 4) & 0xF {
            0x8 => (level(left, vol_l), level(left, vol_r)),
            0xC => {
                let l = level(left, vol_l);
                let mut r = 0;
                if next > 0 {
                    r = level(next, vol_r);
                    next -= 1;
                }
                (l, r)
            }
            _ => (0, 0),
        };
        self.regs[first + 3] = next;
        if next == 0 {
            if chan.looping {
                chan.second = !chan.second;
                let length = self.regs[ch * 8 + if chan.second { 7 } else { 3 }];
                chan.active = length != 0;
            } else {
                chan.active = false;
            }
        }
        out
    }

    /// Plays up to `cycles` of a processor at `clock` Hz.
    pub fn run_to(&mut self, cycles: u64, clock: u64, rom: &[u8]) {
        let due = cycles * RATE.0 / (clock * RATE.1);
        while self.made < due {
            self.made += 1;
            let (mut l, mut r) = (0, 0);
            for ch in 0..CHANNELS {
                if self.channels[ch].active {
                    let (a, b) = self.step(ch, rom);
                    l += a;
                    r += b;
                }
            }
            self.buf.push(l.clamp(-32768, 32767) as i16);
            self.buf.push(r.clamp(-32768, 32767) as i16);
        }
    }

    /// A word of the chip.
    #[must_use]
    pub fn read(&self, reg: usize) -> u16 {
        self.regs[reg]
    }

    /// Writes a word; a chunk's length starts or stops its channel.
    pub fn write(&mut self, reg: usize, val: u16, mask: u16) {
        merge(&mut self.regs[reg], val, mask);
        let second = match reg & 7 {
            3 => false,
            7 => true,
            _ => return,
        };
        let chan = &mut self.channels[reg >> 3];
        if self.regs[reg - 1] != 0 && val != 0 {
            chan.looping = true;
            if !chan.active {
                chan.second = second;
            }
            chan.active = true;
        } else if second {
            chan.looping = false;
        } else {
            chan.active = false;
        }
    }

    /// Adds this frame's sound to `mixer`, the sides exchanged where the board wires them so.
    pub fn mix(&mut self, mixer: &mut AudioMixer, crossed: bool) {
        if crossed {
            for pair in self.buf.as_chunks_mut::<2>().0 {
                pair.swap(0, 1);
            }
        }
        mixer.mix_resampled_stereo(&self.buf, 256);
        self.buf.clear();
    }
}

impl Stateful for Gae1 {
    fn state(&mut self, io: &mut StateIo) {
        self.regs.state(io);
        for c in &mut self.channels {
            c.active.state(io);
            c.looping.state(io);
            c.second.state(io);
        }
        self.made.state(io);
        if io.loading() {
            self.buf.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chunk_plays_from_its_end_down_and_the_other_follows() {
        let mut rom = vec![0x80u8; 0x300];
        rom[0x100] = 0x80 + 10;
        rom[0x101] = 0x80 + 20;
        rom[0x200] = 0x80 + 30;
        let mut chip = Gae1::new([0; 4]);
        chip.write(1, 0xFF80, 0xFFFF);
        chip.write(2, 1, 0xFFFF);
        chip.write(3, 2, 0xFFFF);
        chip.write(5, 0xF080, 0xFFFF);
        chip.write(6, 2, 0xFFFF);
        chip.write(7, 1, 0xFFFF);
        chip.run_to(4 * 128, 1_000_000, &rom);
        assert_eq!(chip.buf, [5120, 5120, 2560, 2560, 7680, 0, 0, 0]);
    }
}
