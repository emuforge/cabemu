//! Taito's 68705 interface: two latches between the main processor and a 68705P5, with a flag each.
//!
//! Port of MAME 0.289's `src/mame/shared/taito68705.cpp` by David Haywood and Vas Crabb
//! (BSD-3-Clause).

use forge_m6805::{Bus, Cpu, Model, port};
use forge_state::{StateIo, Stateful};

use super::roms::fixed;

/// The microcontroller's clock over its cycle.
const DIVIDER: u64 = 4;

#[derive(Clone, Debug)]
struct Chip {
    rom: Box<[u8; 0x800]>,
    /// The latch to it is on its port A.
    driven: bool,
    /// The main processor wrote, and the 68705 did.
    to_mcu: bool,
    to_main: bool,
    in_latch: u8,
    out_latch: u8,
    pa: u8,
    pb: u8,
    in_reset: bool,
}

impl Chip {
    fn port_a(&self) -> u8 {
        self.pa & if self.driven { self.in_latch } else { 0xFF }
    }
}

impl Bus for Chip {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.rom[usize::from(address & 0x7FF)]
    }

    fn read_port(&mut self, number: u8, _at: u64) -> u8 {
        match number {
            port::A if self.driven => self.in_latch,
            port::C => 0xFC | u8::from(self.to_mcu) | if self.to_main { 0 } else { 2 },
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, number: u8, value: u8, ddr: u8, _at: u64) {
        let value = value | !ddr;
        match number {
            port::A => self.pa = value,
            port::B => {
                let a = self.port_a();
                if value & 2 != 0 {
                    self.driven = false;
                    if self.pb & 2 == 0 {
                        self.to_mcu = false;
                    }
                } else {
                    self.driven = true;
                }
                if value & 4 == 0 {
                    self.to_main = true;
                    if self.pb & 4 != 0 {
                        self.out_latch = a;
                    }
                }
                self.pb = value;
            }
            _ => {}
        }
    }

    fn irq(&mut self, _at: u64) -> bool {
        self.to_mcu
    }
}

/// The 68705 with its latches.
#[derive(Clone, Debug)]
pub struct Taito68705 {
    cpu: Cpu,
    chip: Chip,
    /// Cycles that passed while it was held in reset.
    held: u64,
    /// The main processor's clock, and the 68705's.
    main: u64,
    clock: u64,
}

impl Taito68705 {
    /// The 68705 with program `rom` at `clock` Hz, beside a processor at `main` Hz.
    #[must_use]
    pub fn new(rom: &[u8], clock: u64, main: u64) -> Self {
        let mut out = Self {
            cpu: Cpu::new(Model::Mc68705P3),
            chip: Chip {
                rom: fixed(rom),
                driven: false,
                to_mcu: false,
                to_main: false,
                in_latch: 0xFF,
                out_latch: 0xFF,
                pa: 0xFF,
                pb: 0xFF,
                in_reset: false,
            },
            held: 0,
            main,
            clock,
        };
        out.cpu.reset(&mut out.chip);
        out
    }

    /// Runs it to the main processor's cycle `at`.
    pub fn run_to(&mut self, at: u64) {
        let until = super::convert(at, self.main * DIVIDER, self.clock);
        if self.chip.in_reset {
            self.held = self.held.max(until.saturating_sub(self.cpu.cycles()));
        } else {
            self.cpu.run(&mut self.chip, until.saturating_sub(self.held));
        }
    }

    /// The main processor reads the 68705's answer.
    pub fn read(&mut self, at: u64) -> u8 {
        self.run_to(at);
        self.chip.to_main = false;
        self.chip.out_latch
    }

    /// The main processor writes to the 68705.
    pub fn write(&mut self, value: u8, at: u64) {
        self.run_to(at);
        self.chip.to_mcu |= !self.chip.in_reset;
        self.chip.in_latch = value;
    }

    /// Whether a byte waits for the 68705, and whether one waits for the main processor.
    pub fn flags(&mut self, at: u64) -> (bool, bool) {
        self.run_to(at);
        (self.chip.to_mcu, self.chip.to_main)
    }

    /// Its reset line.
    pub fn hold_reset(&mut self, on: bool, at: u64) {
        self.run_to(at);
        if !on {
            self.chip.to_mcu = false;
            self.chip.to_main = false;
        }
        if self.chip.in_reset && !on {
            self.cpu.reset(&mut self.chip);
        }
        self.chip.in_reset = on;
    }

    /// The board's reset.
    pub fn reset(&mut self) {
        self.chip.to_mcu = false;
        self.chip.to_main = false;
        self.cpu.reset(&mut self.chip);
    }
}

impl Stateful for Taito68705 {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.held.state(io);
        let c = &mut self.chip;
        c.driven.state(io);
        c.to_mcu.state(io);
        c.to_main.state(io);
        c.in_latch.state(io);
        c.out_latch.state(io);
        c.pa.state(io);
        c.pb.state(io);
        c.in_reset.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 68705 that waits for a byte, and answers with its complement.
    fn echo() -> Taito68705 {
        let mut rom = vec![0; 0x800];
        // LDA #$FF; STA PORTB; STA DDRB
        rom[0x80..0x86].copy_from_slice(&[0xA6, 0xFF, 0xB7, 0x01, 0xB7, 0x05]);
        // wait: BRCLR 0,PORTC,wait
        rom[0x86..0x89].copy_from_slice(&[0x01, 0x02, 0xFD]);
        // CLR DDRA; BCLR 1,PORTB; LDA PORTA; BSET 1,PORTB
        rom[0x89..0x91].copy_from_slice(&[0x3F, 0x04, 0x13, 0x01, 0xB6, 0x00, 0x12, 0x01]);
        // COMA; STA PORTA; LDA #$FF; STA DDRA; BCLR 2,PORTB; BSET 2,PORTB; BRA wait
        rom[0x91..0x9E].copy_from_slice(&[
            0x43, 0xB7, 0x00, 0xA6, 0xFF, 0xB7, 0x04, 0x15, 0x01, 0x14, 0x01, 0x20, 0xE8,
        ]);
        rom[0x7FE..].copy_from_slice(&[0x00, 0x80]);
        Taito68705::new(&rom, 3_000_000, 6_000_000)
    }

    #[test]
    fn a_byte_goes_to_the_68705_and_its_answer_comes_back() {
        let mut m = echo();
        assert_eq!(m.flags(1000), (false, false));
        m.write(0x35, 1000);
        assert_eq!(m.flags(1001), (true, false));
        assert_eq!(m.flags(4000), (false, true));
        assert_eq!((m.read(4000), m.flags(4000)), (0xCA, (false, false)));
    }

    #[test]
    fn a_held_68705_hears_nothing() {
        let mut m = echo();
        m.hold_reset(true, 1000);
        m.write(0x35, 1100);
        m.hold_reset(false, 2000);
        assert_eq!(m.flags(9000), (false, false));
        m.write(0x35, 9000);
        assert_eq!(m.flags(12_000), (false, true));
    }
}
