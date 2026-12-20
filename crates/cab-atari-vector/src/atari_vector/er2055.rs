//! General Instrument's ER2055, an electrically alterable ROM of 64 bytes that keeps high scores.
//!
//! Ported from MAME's `src/devices/machine/er2055.cpp` (`BSD-3-Clause`, Aaron Giles). On these
//! boards `/CS2` is tied low, and one write sets the clock and the three other control lines.

use forge_state::{StateIo, Stateful};

const CLOCK: u8 = 1;
const C1: u8 = 2;
const C2: u8 = 4;
const SELECT: u8 = 8;

/// The chip.
#[derive(Clone, Debug)]
pub struct Er2055 {
    bytes: [u8; 64],
    control: u8,
    address: u8,
    data: u8,
}

impl Er2055 {
    /// A chip whose bytes are all `fill`.
    pub fn new(fill: u8) -> Self {
        Self { bytes: [fill; 64], control: 0, address: 0, data: 0 }
    }

    /// The data latch.
    pub fn read(&self) -> u8 {
        self.data
    }

    /// Latches an address and data.
    pub fn write(&mut self, address: u16, data: u8) {
        self.address = (address & 0x3F) as u8;
        self.data = data;
    }

    /// The control register: clock on bit 0, C2 on bit 1, C1 inverted on bit 2, CS1 on bit 3.
    pub fn control(&mut self, value: u8) {
        let before = self.control;
        let lines = (u8::from(value & 4 == 0) * C1)
            | (u8::from(value & 2 != 0) * C2)
            | (u8::from(value & 8 != 0) * SELECT);
        let now = (before & CLOCK) | lines;
        self.control = now;
        if now & SELECT != 0 && now != before {
            self.change();
        }
        let before = self.control;
        self.control = (before & !CLOCK) | (value & CLOCK);
        if self.control & SELECT != 0 && before & CLOCK != 0 && value & CLOCK == 0 {
            if self.control & C1 != 0 {
                self.data = self.bytes[usize::from(self.address)];
            }
            self.change();
        }
    }

    fn change(&mut self) {
        let byte = &mut self.bytes[usize::from(self.address)];
        match self.control & (C1 | C2) {
            // A write only clears bits: the byte has to be erased first.
            0 => *byte &= self.data,
            C2 => *byte = 0xFF,
            _ => {}
        }
    }

    /// What it keeps.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Puts back what it kept.
    pub fn load(&mut self, kept: &[u8]) {
        let n = kept.len().min(64);
        self.bytes[..n].copy_from_slice(&kept[..n]);
    }
}

impl Stateful for Er2055 {
    fn state(&mut self, io: &mut StateIo) {
        self.bytes.state(io);
        self.control.state(io);
        self.address.state(io);
        self.data.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_byte_is_erased_then_written_then_read_back() {
        let mut e = Er2055::new(0);
        e.write(5, 0xA5);
        // Erase (C1 low, C2 high), clock high and low.
        for v in [0x0E, 0x0F, 0x0E] {
            e.control(v);
        }
        assert_eq!(e.bytes()[5], 0xFF);
        // Write (both low).
        for v in [0x0C, 0x0D, 0x0C, 0x00] {
            e.control(v);
        }
        assert_eq!(e.bytes()[5], 0xA5);
        e.write(5, 0);
        // Read (C1 high): the byte is latched as the clock falls.
        for v in [0x08, 0x09, 0x08] {
            e.control(v);
        }
        assert_eq!(e.read(), 0xA5);
    }
}
