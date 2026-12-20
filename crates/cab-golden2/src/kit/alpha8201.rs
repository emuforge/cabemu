//! Alpha Denshi's 8201 and its relatives: a microcontroller with a kilobyte of RAM that it shares with
//! the game's processor.
//!
//! Port of MAME 0.289's `src/mame/alpha/alpha8201.cpp` by hap (BSD-3-Clause).

use cab_rom::LoadedRomSet;
use forge_state::{StateIo, Stateful};

use super::hmcs40::{Cpu, Pins};
use super::region;
use crate::state_all;

struct Shared {
    ram: Box<[u8; 0x400]>,
    /// The RAM listens to the microcontroller.
    inside: bool,
    ports: [u8; 4],
    lines: u16,
}

impl Shared {
    fn at(&self) -> usize {
        let [_, _, high, low] = self.ports;
        usize::from(self.lines & 3) << 8 | usize::from(high) << 4 | usize::from(low)
    }

    fn follow(&mut self) {
        if self.inside && self.lines & 0xC == 0xC {
            let at = self.at();
            self.ram[at] = self.ports[0] << 4 | self.ports[1];
        }
    }
}

impl Pins for Shared {
    fn read(&mut self, n: usize) -> u8 {
        if n > 1 {
            return 15;
        }
        let value = if self.inside && self.lines & 4 == 0 { self.ram[self.at()] } else { 0 };
        if n == 0 { value >> 4 } else { value & 15 }
    }

    fn write(&mut self, n: usize, value: u8) {
        self.ports[n] = value;
        self.follow();
    }

    fn lines(&mut self, value: u16) {
        self.lines = value;
        self.follow();
    }
}

/// The chip. Its time is in the microcontroller's machine cycles.
pub struct Alpha8201 {
    cpu: Cpu,
    shared: Shared,
}

impl Alpha8201 {
    /// The chip with the program in the set's region `name`.
    pub fn new(set: &LoadedRomSet, name: &str) -> Result<Self, String> {
        let mut chip = Self {
            cpu: Cpu::new(region(set, name)?),
            shared: Shared {
                ram: Box::new([0; 0x400]),
                inside: false,
                ports: [15; 4],
                lines: 0xFFFF,
            },
        };
        chip.reset();
        Ok(chip)
    }

    /// The reset pin.
    pub fn reset(&mut self) {
        self.shared.inside = false;
        self.cpu.reset(&mut self.shared);
        self.cpu.set_pin(0, false);
    }

    /// Runs to the machine cycle `until`.
    pub fn run_to(&mut self, until: u64) {
        self.cpu.run(&mut self.shared, until);
    }

    /// The line that starts a command.
    pub fn start(&mut self, on: bool) {
        self.cpu.set_pin(0, on);
    }

    /// The line that gives the RAM to the microcontroller.
    pub fn inside(&mut self, on: bool) {
        self.shared.inside = on;
        self.shared.follow();
    }

    /// The game's processor reads the RAM.
    pub fn read(&self, address: u32) -> u8 {
        self.shared.ram[address as usize & 0x3FF]
    }

    /// The game's processor writes the RAM.
    pub fn write(&mut self, address: u32, value: u8) {
        self.shared.ram[address as usize & 0x3FF] = value;
    }
}

impl Stateful for Alpha8201 {
    fn state(&mut self, io: &mut StateIo) {
        let s = &mut self.shared;
        state_all!(io, self.cpu, s.ram, s.inside, s.ports, s.lines);
        s.ports.iter_mut().for_each(|p| *p &= 15);
    }
}
