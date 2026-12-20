//! Atari's ASIC65 (1991 to 1994): a TMS320C15 that a 68000 gives commands and numbers, for
//! perspective and for protection.
//!
//! Follows MAME 0.289's `atari/asic65.cpp` (BSD-3-Clause, Aaron Giles). Where its program is
//! known it runs; the commands of Guardians of the 'Hood, whose chip was never read out, are
//! answered as MAME does.

use cab_board::trace;
use forge_state::{StateIo, Stateful};
use forge_tms32010::{Bus, RAM_320C15, Tms32010};

/// The chip's instruction cycles in a second.
const CLOCK: u64 = 5_000_000;

/// The latches between the two processors.
#[derive(Clone, Debug, Default)]
struct Latches {
    /// From the 68000, whether it waits, and whether it is a command.
    given: u16,
    given_waits: bool,
    command: bool,
    /// To the 68000, and whether it waits.
    result: u16,
    result_waits: bool,
    /// A flag for the 68000.
    flag: bool,
    /// The program looks for the next word, and there is none.
    idle: bool,
}

impl Bus for Latches {
    fn input(&mut self, port: u8) -> u16 {
        if port & 1 == 0 {
            self.given_waits = false;
            self.given
        } else {
            u16::from(self.result_waits) << 15
                | u16::from(self.given_waits) << 14
                | u16::from(self.command) << 13
                | 0x1000
        }
    }

    fn output(&mut self, port: u8, v: u16) {
        if port & 1 == 0 {
            self.result = v;
            self.result_waits = true;
        } else {
            self.flag = v & 1 != 0;
        }
    }

    fn bio(&mut self) -> bool {
        self.idle = !self.given_waits;
        self.idle
    }

    fn interrupt(&mut self) -> bool {
        self.given_waits
    }
}

/// A chip whose program runs.
struct Running {
    cpu: Tms32010,
    latches: Latches,
    held: bool,
    /// The cycle it has reached, with the time that it stood still.
    now: u64,
}

/// What Guardians' commands do.
#[derive(Clone, Debug, Default)]
struct Guard {
    command: Option<u16>,
    given: Vec<u16>,
    taken: u8,
    bank: u8,
    held: bool,
}

enum Kind {
    Program(Box<Running>),
    Guard(Guard),
}

/// The chip.
pub struct Asic65 {
    kind: Kind,
    /// The 68000's clock, in eighths of a Hz.
    clock8: u64,
}

impl Asic65 {
    /// The chip with its program, beside a 68000 of `clock8` eighths of a Hz.
    #[must_use]
    pub fn with_program(program: &[u16], clock8: u64) -> Self {
        let cpu = Tms32010::new(program, RAM_320C15);
        let running = Running { cpu, latches: Latches::default(), held: false, now: 0 };
        Self { kind: Kind::Program(Box::new(running)), clock8 }
    }

    /// The chip of Guardians of the 'Hood.
    #[must_use]
    pub fn guardians(clock8: u64) -> Self {
        Self { kind: Kind::Guard(Guard::default()), clock8 }
    }

    /// Runs the chip to the 68000's cycle `at`.
    pub fn run(&mut self, at: u64) {
        if let Kind::Program(p) = &mut self.kind {
            p.run((u128::from(at) * u128::from(CLOCK * 8) / u128::from(self.clock8)) as u64);
        }
    }

    /// The line that resets it.
    pub fn hold(&mut self, held: bool, at: u64) {
        self.run(at);
        match &mut self.kind {
            Kind::Program(p) => {
                if held && !p.held {
                    p.cpu.reset();
                    p.latches.idle = false;
                }
                p.held = held;
            }
            Kind::Guard(g) => {
                if held && !g.held {
                    g.command = None;
                } else if !held && g.held && g.command.is_some() {
                    g.taken = 0;
                    g.given.clear();
                }
                g.held = held;
            }
        }
    }

    /// The 68000 writes a command, or a number for one.
    pub fn write(&mut self, command: bool, v: u16, at: u64) {
        self.run(at);
        match &mut self.kind {
            Kind::Program(p) => {
                let l = &mut p.latches;
                (l.given, l.given_waits, l.command, l.idle) = (v, true, command, false);
            }
            Kind::Guard(g) if command => {
                g.command = Some(v);
                g.given.clear();
                g.taken = 0;
            }
            Kind::Guard(g) => {
                if g.given.len() < 32 {
                    g.given.push(v);
                }
            }
        }
    }

    /// The 68000 takes a result.
    pub fn read(&mut self, at: u64) -> u16 {
        self.run(at);
        match &mut self.kind {
            Kind::Program(p) => {
                p.latches.result_waits = false;
                p.latches.result
            }
            Kind::Guard(g) => g.answer(),
        }
    }

    /// What the 68000 sees of the latches.
    pub fn status(&mut self, at: u64) -> u16 {
        self.run(at);
        match &self.kind {
            Kind::Program(p) => {
                let l = &p.latches;
                u16::from(l.given_waits) << 15
                    | u16::from(l.result_waits) << 14
                    | u16::from(l.flag) << 13
            }
            // Always ready, both ways.
            Kind::Guard(_) => 0x4000,
        }
    }
}

impl Running {
    fn run(&mut self, until: u64) {
        while self.now < until {
            if self.held || self.latches.idle {
                self.now = until;
                return;
            }
            if trace::active_for("asic65cpu") {
                let c = &self.cpu;
                trace::write_lines(&format!(
                    "{:04X} {:08X} {:08X} {:04X} {:04X} {:04X} {:04X} {}\n",
                    c.pc,
                    c.acc,
                    c.p,
                    c.t,
                    c.ar[0],
                    c.ar[1],
                    c.status(),
                    c.cycles
                ));
            }
            self.now += u64::from(self.cpu.step(&mut self.latches));
        }
    }
}

/// The order in which eight words of a group name a bank of the program.
pub(super) const KEY: [u8; 8] = [0, 14, 2, 12, 4, 10, 6, 8];

impl Guard {
    /// Which of the program's four banks an index stands for; 4 changes nothing.
    const BANKS: [u8; 34] = [
        1, 4, 0, 4, 4, 3, 4, 2, 4, 4, 4, 4, 4, 4, 4, 4, 3, 3, 4, 4, 1, 1, 0, 0, 4, 4, 4, 4, 2, 2,
        4, 4, 4, 4,
    ];

    fn answer(&mut self) -> u16 {
        match self.command {
            Some(0x01) => self.given.pop().unwrap_or(0),
            Some(0x02) => 0x0027,
            Some(0x03) => 0x0013,
            Some(0x07) => {
                self.given.clear();
                self.taken = 0;
                0
            }
            Some(0x0E) => {
                self.bank = 0;
                0
            }
            // The addresses to read, one after another, that make the program's bank chip switch.
            Some(0x0F) => {
                let Some(&index) = self.given.first() else { return 0 };
                if let Some(&bank @ 0..4) = Self::BANKS.get(usize::from(index)) {
                    self.bank = bank;
                }
                let n = usize::from(self.taken.min(7));
                self.taken = self.taken.saturating_add(1);
                0x77C0 + u16::from(self.bank) * 16 + u16::from(KEY[n])
            }
            Some(0x10) => [0x0EB2, 0x1000, 0x171B, 0x3D28][usize::from(self.bank & 3)],
            _ => 0,
        }
    }
}

impl Stateful for Asic65 {
    fn state(&mut self, io: &mut StateIo) {
        match &mut self.kind {
            Kind::Program(p) => {
                p.cpu.state(io);
                let l = &mut p.latches;
                l.given.state(io);
                l.given_waits.state(io);
                l.command.state(io);
                l.result.state(io);
                l.result_waits.state(io);
                l.flag.state(io);
                l.idle.state(io);
                p.held.state(io);
                p.now.state(io);
            }
            Kind::Guard(g) => {
                g.command.state(io);
                g.given.state(io);
                g.taken.state(io);
                g.bank.state(io);
                g.held.state(io);
                if io.loading() {
                    g.given.truncate(32);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guardians_chip_names_the_eight_addresses_of_a_bank() {
        let mut a = Asic65::guardians(8);
        a.write(true, 0x0F, 0);
        a.write(false, 5, 0);
        let read: Vec<u16> = (0..8).map(|_| a.read(0)).collect();
        assert_eq!(read, [0x77F0, 0x77FE, 0x77F2, 0x77FC, 0x77F4, 0x77FA, 0x77F6, 0x77F8]);
        a.write(true, 0x10, 0);
        assert_eq!(a.read(0), 0x3D28);
    }

    #[test]
    fn a_program_gets_a_word_and_answers() {
        // BIOZ 0; IN 0,PA0; LAC 0,1; SACL 1; OUT 1,PA0; B 0
        let program = [0xF600, 0, 0x4000, 0x2100, 0x5001, 0x4801, 0xF900, 0];
        let mut a = Asic65::with_program(&program, 40_000_000);
        assert_eq!(a.status(100) & 0xC000, 0);
        a.write(false, 21, 100);
        assert_eq!(a.status(100) & 0xC000, 0x8000);
        assert_eq!(a.status(200) & 0xC000, 0x4000);
        assert_eq!((a.read(200), a.status(200)), (42, 0));
    }
}
