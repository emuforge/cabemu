//! The Namco 52XX speech chip of Pole Position and Bosconian, by what it does at its pins on MAME 0.289.
//! Its own program is neither needed nor read here.

use forge_state::{StateIo, Stateful};

/// The 52XX: it plays 4-bit samples at 4 kHz from its ROMs. Their first 16 bytes are the low
/// halves of the samples' addresses and the next 16 the high ones; each ends at the next one's
/// paragraph, and its bytes play their low nibble first.
#[derive(Clone, Debug)]
pub struct Namco52xx {
    rom: Vec<u8>,
    /// The next nibble, and the end.
    at: u32,
    end: u32,
    part: u32,
    out: u8,
}

impl Namco52xx {
    /// The chip with its sample ROMs.
    #[must_use]
    pub const fn new(rom: Vec<u8>) -> Self {
        Self { rom, at: 0, end: 0, part: 0, out: 8 }
    }

    /// Command `data`: sample 1 to 15, or 0 for none. It does not listen while it plays.
    pub fn write(&mut self, data: u8) {
        let n = usize::from(data & 15);
        if n == 0 || self.at < self.end {
            return;
        }
        let address = |i: usize| {
            u32::from(self.rom.get(i).copied().unwrap_or(0))
                | u32::from(self.rom.get(i + 16).copied().unwrap_or(0)) << 8
        };
        (self.at, self.end) = (address(n - 1) * 2, (address(n) & !15) * 2);
        self.part = 0;
    }

    /// Its sample ROMs.
    #[must_use]
    pub fn rom(&self) -> &[u8] {
        &self.rom
    }

    /// Ends the sample: the chip's reset pin.
    pub fn stop(&mut self) {
        (self.at, self.end) = (0, 0);
    }

    /// Whether it plays nothing.
    #[must_use]
    pub const fn silent(&self) -> bool {
        self.at >= self.end
    }

    /// The 4-bit output for the next sample of `hz`.
    pub fn sample(&mut self, hz: u32) -> u8 {
        if self.silent() {
            return self.out;
        }
        let byte = self.rom.get((self.at >> 1) as usize).copied().unwrap_or(0x88);
        self.out = if self.at & 1 == 0 { byte & 15 } else { byte >> 4 };
        self.part += 4000;
        if self.part >= hz {
            self.part -= hz;
            self.at += 1;
        }
        self.out
    }
}

impl Stateful for Namco52xx {
    fn state(&mut self, io: &mut StateIo) {
        self.at.state(io);
        self.end.state(io);
        self.part.state(io);
        self.out.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speech_plays_from_its_table_to_the_next_entry() {
        let mut rom = vec![0x21; 0x80];
        rom[..32].fill(0);
        (rom[0], rom[1]) = (0x20, 0x45);
        let mut s = Namco52xx::new(rom);
        s.write(1);
        assert_eq!((s.at, s.end), (0x40, 0x80));
        let out: Vec<u8> = (0..4).map(|_| s.sample(4000)).collect();
        assert_eq!(out, [1, 2, 1, 2]);
    }
}
