//! Epson RTC-9701: a serial clock with a 4 kbit EEPROM, where the games keep their settings.
//!
//! Follows MAME 0.289 `src/devices/machine/rtc9701.cpp` (Angelo Salese and David Haywood,
//! BSD-3-Clause). The core reads no clock of its own, so the time starts at noon on 1 January
//! 2005 at each power-on and goes on with the board's frames.

use forge_state::{StateIo, Stateful};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Mode {
    #[default]
    Command,
    RtcRead,
    RtcWrite,
    RomRead,
    RomWrite,
    /// What follows a write-enable command.
    Skip,
}

/// Seconds, minutes, hours, weekday (one bit each), day, month, year, in BCD.
const START: [u8; 7] = [0, 0, 0x12, 0x40, 0x01, 0x01, 0x05];

/// The clock and EEPROM.
pub struct Rtc {
    /// The EEPROM, 256 words, high byte first.
    pub eeprom: [u8; 512],
    /// Counts EEPROM writes, for who keeps its contents (not saved).
    pub writes: u64,
    time: [u8; 7],
    select: bool,
    clock: bool,
    mode: Mode,
    count: u8,
    address: u16,
    data: u16,
    /// Bits of `data` still to be read.
    left: u8,
}

impl Rtc {
    /// The chip with an erased EEPROM.
    pub fn new() -> Self {
        Self {
            eeprom: [0xFF; 512],
            writes: 0,
            time: START,
            select: false,
            clock: false,
            mode: Mode::Command,
            count: 0,
            address: 0,
            data: 0,
            left: 0,
        }
    }

    /// The bit on the data output.
    pub fn output(&self) -> bool {
        matches!(self.mode, Mode::RtcRead | Mode::RomRead)
            && self.left > 0
            && self.data >> (self.left - 1) & 1 != 0
    }

    /// Sets the chip's data input, clock and select pins.
    pub fn pins(&mut self, data: bool, clock: bool, select: bool) {
        if !select {
            self.mode = Mode::Command;
            (self.count, self.address, self.data, self.left) = (0, 0, 0, 0);
        } else if clock && !self.clock {
            self.bit(u16::from(data));
        }
        self.select = select;
        self.clock = clock;
    }

    /// A rising edge of the clock.
    fn bit(&mut self, d: u16) {
        self.count += 1;
        match self.mode {
            Mode::Command => {
                self.data = self.data << 1 | d;
                if self.count == 4 {
                    self.mode = match self.data & 15 {
                        0x0 => Mode::RtcWrite,
                        0x2 => Mode::RomWrite,
                        0x6 => Mode::Skip,
                        0x8 => Mode::RtcRead,
                        0xA => Mode::RomRead,
                        _ => Mode::Command,
                    };
                    (self.count, self.address, self.data, self.left) = (0, 0, 0, 0);
                }
            }
            Mode::Skip => {
                if self.count == 12 {
                    self.finish();
                }
            }
            Mode::RtcRead => {
                if self.count <= 4 {
                    self.address = self.address << 1 | d;
                    if self.count == 4 {
                        let a = usize::from(self.address);
                        self.data = u16::from(self.time.get(a).copied().unwrap_or(0x20));
                        self.left = 8;
                    }
                } else {
                    self.left = self.left.saturating_sub(1);
                }
                if self.count == 12 {
                    self.count = 0;
                }
            }
            Mode::RtcWrite => {
                if self.count <= 4 {
                    self.address = self.address << 1 | d;
                } else {
                    self.data = self.data << 1 | d;
                }
                if self.count == 12 {
                    if let Some(t) = self.time.get_mut(usize::from(self.address)) {
                        *t = self.data as u8;
                    }
                    self.finish();
                }
            }
            Mode::RomRead => {
                if self.count <= 12 {
                    self.address = self.address << 1 | d;
                    if self.count == 12 {
                        let a = usize::from(self.address >> 1 & 0xFF) * 2;
                        self.data = u16::from_be_bytes([self.eeprom[a], self.eeprom[a + 1]]);
                        self.left = 16;
                    }
                } else {
                    self.left = self.left.saturating_sub(1);
                }
                if self.count == 28 {
                    self.count = 0;
                }
            }
            Mode::RomWrite => {
                if self.count <= 12 {
                    self.address = self.address << 1 | d;
                } else {
                    self.data = self.data << 1 | d;
                }
                if self.count == 28 {
                    let a = usize::from(self.address >> 1 & 0xFF) * 2;
                    self.eeprom[a..a + 2].copy_from_slice(&self.data.to_be_bytes());
                    self.writes += 1;
                    self.finish();
                }
            }
        }
    }

    fn finish(&mut self) {
        self.mode = Mode::Command;
        (self.count, self.address, self.data, self.left) = (0, 0, 0, 0);
    }

    /// A second passes.
    pub fn tick(&mut self) {
        let next = |v: &mut u8, from: u8, to: u8| {
            *v = v.wrapping_add(if *v & 15 == 9 { 7 } else { 1 });
            let over = *v > to;
            if over {
                *v = from;
            }
            over
        };
        let [s, m, h, w, d, mo, y] = &mut self.time;
        if next(s, 0, 0x59) && next(m, 0, 0x59) && next(h, 0, 0x23) {
            *w = if *w & 0x40 != 0 { 1 } else { *w << 1 };
            let leap = (*y >> 4) * 10 + (*y & 15);
            let days = match *mo {
                0x02 if leap % 4 == 0 => 0x29,
                0x02 => 0x28,
                0x04 | 0x06 | 0x09 | 0x11 => 0x30,
                _ => 0x31,
            };
            if next(d, 1, days) && next(mo, 1, 0x12) {
                next(y, 0, 0x99);
            }
        }
    }
}

impl Stateful for Rtc {
    fn state(&mut self, io: &mut StateIo) {
        self.eeprom.state(io);
        self.time.state(io);
        self.select.state(io);
        self.clock.state(io);
        let mut mode = self.mode as u8;
        mode.state(io);
        if io.loading() {
            use Mode::*;
            self.mode = [Command, RtcRead, RtcWrite, RomRead, RomWrite, Skip]
                .get(usize::from(mode))
                .copied()
                .unwrap_or_default();
            self.writes += 1;
        }
        self.count.state(io);
        self.address.state(io);
        self.data.state(io);
        self.left.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn send(r: &mut Rtc, bits: &str) {
        for b in bits.bytes() {
            r.pins(b == b'1', false, true);
            r.pins(b == b'1', true, true);
        }
    }

    fn receive(r: &mut Rtc, n: usize) -> u32 {
        (0..n).fold(0, |v, _| {
            let bit = u32::from(r.output());
            send(r, "0");
            v << 1 | bit
        })
    }

    #[test]
    fn a_word_written_to_the_eeprom_is_read_back() {
        let mut r = Rtc::new();
        r.pins(false, false, false);
        send(&mut r, "0010000000000110");
        send(&mut r, "1010010111000011");
        r.pins(false, false, false);
        assert_eq!(r.eeprom[6..8], [0xA5, 0xC3]);
        send(&mut r, "1010000000000110");
        assert_eq!(receive(&mut r, 16), 0xA5C3);
    }

    #[test]
    fn the_last_second_of_a_year_starts_the_next() {
        let mut r = Rtc::new();
        r.time = [0x59, 0x59, 0x23, 0x40, 0x31, 0x12, 0x09];
        r.tick();
        assert_eq!(r.time, [0, 0, 0, 1, 1, 1, 0x10]);
        r.time = [0x59, 0x59, 0x23, 1, 0x28, 0x02, 0x08];
        r.tick();
        assert_eq!(r.time[4..6], [0x29, 0x02]);
    }
}
