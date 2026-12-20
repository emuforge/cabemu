//! The Dallas DS2404 clock and 512 bytes of battery-backed RAM, as the SEI600 shows it: a byte at
//! a time through four registers (MAME's `ds2404.cpp`, BSD-3-Clause, Aaron Giles; the commands
//! are the data sheet's). The clock starts at the same time at every power on and counts emulated
//! time.

use forge_state::{StateIo, Stateful};

/// Bytes of the RAM that the battery keeps.
pub const RAM: usize = 512;

/// What the next data byte is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Step {
    /// A ROM command: only `CCh`, skip ROM, is used.
    #[default]
    Rom,
    Command,
    /// The address's bytes and, for a copy, the scratchpad's end.
    Low,
    High,
    End,
    Read,
    Write,
    Done,
}

impl Step {
    const ALL: [Self; 8] = [
        Self::Rom,
        Self::Command,
        Self::Low,
        Self::High,
        Self::End,
        Self::Read,
        Self::Write,
        Self::Done,
    ];
}

/// The clock at power on: ten past noon on the first day that it counts. In the first minute of an
/// hour the American Raiden Fighters shows its advisory on red, which 0 would do every time.
const START: [u8; 5] = {
    let [a, b, c, d] = ((12 * 60 + 10) * 60u32).to_le_bytes();
    [0, a, b, c, d]
};

/// The clock chip.
#[derive(Clone, Debug)]
pub struct Ds2404 {
    ram: Vec<u8>,
    /// The clock: 1/256 seconds in the lowest byte.
    clock: [u8; 5],
    scratch: [u8; 32],
    step: Step,
    command: u8,
    address: u16,
    offset: u8,
    /// 25 MHz cycles towards the clock's next tick, times 256.
    phase: u64,
}

impl Default for Ds2404 {
    fn default() -> Self {
        Self {
            ram: vec![0; RAM],
            clock: START,
            scratch: [0; 32],
            step: Step::Rom,
            command: 0,
            address: 0,
            offset: 0,
            phase: 0,
        }
    }
}

impl Ds2404 {
    /// The battery-backed RAM.
    #[must_use]
    pub fn ram(&self) -> &[u8] {
        &self.ram
    }

    /// Puts back what the battery kept.
    pub fn load(&mut self, data: &[u8]) {
        let n = data.len().min(RAM);
        self.ram[..n].copy_from_slice(&data[..n]);
    }

    /// The processor's `cycles` of `clock` Hz have passed.
    pub fn advance(&mut self, cycles: u64, clock: u64) {
        self.phase += cycles * 256;
        while self.phase >= clock {
            self.phase -= clock;
            for byte in &mut self.clock {
                *byte = byte.wrapping_add(1);
                if *byte != 0 {
                    break;
                }
            }
        }
    }

    /// The reset register: the next byte is a ROM command.
    pub fn reset_line(&mut self) {
        self.step = Step::Rom;
    }

    /// The data register, read.
    #[must_use]
    pub fn read(&self) -> u8 {
        if self.step != Step::Read {
            return 0;
        }
        match self.address {
            0..=0x1ff => self.ram[usize::from(self.address)],
            0x202..=0x206 => self.clock[usize::from(self.address - 0x202)],
            _ => 0,
        }
    }

    /// The clock register: the next byte of a read.
    pub fn clock(&mut self) {
        if self.step == Step::Read {
            self.address = self.address.wrapping_add(1);
        }
    }

    fn store(&mut self, address: u16, val: u8) {
        match address {
            0..=0x1ff => self.ram[usize::from(address)] = val,
            0x202..=0x206 => self.clock[usize::from(address - 0x202)] = val,
            _ => {}
        }
    }

    /// The data register, written.
    pub fn write(&mut self, val: u8) {
        const WRITE_SCRATCHPAD: u8 = 0x0f;
        const COPY_SCRATCHPAD: u8 = 0x55;
        match self.step {
            Step::Rom => {
                if val == 0xcc {
                    self.step = Step::Command;
                }
            }
            Step::Command => {
                self.command = val;
                self.step = Step::Low;
            }
            Step::Low => {
                self.address = self.address & 0xff00 | u16::from(val);
                self.step = Step::High;
            }
            Step::High => {
                self.address = self.address & 0xff | u16::from(val) << 8;
                self.offset = self.address as u8 & 31;
                self.step = match self.command {
                    WRITE_SCRATCHPAD => Step::Write,
                    COPY_SCRATCHPAD => Step::End,
                    _ => {
                        // A clock comes before each byte, the first one too.
                        self.address = self.address.wrapping_sub(1);
                        Step::Read
                    }
                };
            }
            Step::End => {
                for n in 0..=val.min(31) {
                    let byte = self.scratch[usize::from(n)];
                    self.store(self.address, byte);
                    self.address = self.address.wrapping_add(1);
                }
                self.step = Step::Done;
            }
            Step::Write => {
                if let Some(slot) = self.scratch.get_mut(usize::from(self.offset)) {
                    *slot = val;
                    self.offset += 1;
                }
            }
            Step::Read | Step::Done => {}
        }
    }
}

impl Stateful for Ds2404 {
    fn state(&mut self, io: &mut StateIo) {
        self.ram.state(io);
        self.clock.state(io);
        self.scratch.state(io);
        let mut step = Step::ALL.iter().position(|&s| s == self.step).unwrap_or(0) as u8;
        step.state(io);
        self.step = Step::ALL[usize::from(step) % Step::ALL.len()];
        self.command.state(io);
        self.address.state(io);
        self.offset.state(io);
        self.phase.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command(chip: &mut Ds2404, bytes: &[u8]) {
        chip.reset_line();
        for &b in bytes {
            chip.write(b);
        }
    }

    #[test]
    fn bytes_go_through_the_scratchpad_to_the_ram_and_back() {
        let mut chip = Ds2404::default();
        command(&mut chip, &[0xcc, 0x0f, 0x40, 0x01, 1, 2, 3, 4]);
        assert_eq!(chip.ram()[0x140], 0, "not before the copy");
        command(&mut chip, &[0xcc, 0x55, 0x40, 0x01, 3]);
        assert_eq!(chip.ram()[0x140..0x145], [1, 2, 3, 4, 0]);
        command(&mut chip, &[0xcc, 0xf0, 0x41, 0x01]);
        let mut seen = Vec::new();
        for _ in 0..3 {
            chip.clock();
            seen.push(chip.read());
        }
        assert_eq!(seen, [2, 3, 4]);
    }

    #[test]
    fn the_clock_counts_256ths_of_a_second() {
        let mut chip = Ds2404::default();
        for _ in 0..1000 {
            chip.advance(75_000, 25_000_000);
        }
        // Three seconds.
        assert_eq!(chip.clock, [0, START[1] + 3, START[2], 0, 0]);
    }
}
