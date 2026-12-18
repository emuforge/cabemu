//! The System 16A sample player: a NEC uPD7751 (an MCS-48 at 6 MHz) with its own 1 KiB program,
//! an i8243 port expander that addresses the sample ROMs, and an 8-bit DAC on port 1.
//!
//! The wiring follows MAME `segas16a.cpp` (BSD-3-Clause, Aaron Giles): the Z80 writes the command
//! and the sample ROM select at port `$80`, the YM2151's `CT1` drives the uPD7751's `/RESET` and
//! `CT2` its `/INT`, `P2` bits 4 to 6 read the command, and expander ports 4 to 7 hold the low 14
//! bits of the sample ROM address that `INS A,BUS` reads. `T1` is grounded.

use forge_mcs48::{Bus as Mcs48Bus, Cpu as Mcs48Cpu, Model as Mcs48Model};
use forge_state::{StateIo, Stateful};

/// Machine cycles a second: 6 MHz over 15.
pub const CYCLES_PER_SECOND: u64 = 400_000;

/// Machine cycles per DAC sample (25 kHz).
pub const CYCLES_PER_SAMPLE: u64 = 16;

/// The uPD7751 sound board.
pub struct Upd7751 {
    cpu: Mcs48Cpu,
    io: Upd7751Io,
    /// Machine cycles the CPU spent held in reset, so its count plus this is board time.
    held: u64,
    /// Board time of the next DAC sample.
    next_sample: u64,
}

struct Upd7751Io {
    program: Vec<u8>,
    data: Vec<u8>,
    command: u8,
    rom_address: u32,
    expander: [u8; 4],
    reset: bool,
    irq: bool,
    dac: u8,
}

impl Upd7751 {
    /// A board for a set with the uPD7751's program (`upd7751`) and sample ROMs
    /// (`upd7751data`); `None` when the set has no program.
    #[must_use]
    pub fn new(program: Vec<u8>, data: Vec<u8>) -> Option<Self> {
        if program.iter().all(|&b| b == 0) {
            return None;
        }
        Some(Self {
            cpu: Mcs48Cpu::new(Mcs48Model::I8048),
            io: Upd7751Io {
                program,
                data,
                command: 0,
                rom_address: 0,
                expander: [0; 4],
                reset: true,
                irq: false,
                dac: 0x80,
            },
            held: 0,
            next_sample: 0,
        })
    }

    /// Power on: held in reset until the YM2151 releases it.
    pub fn reset(&mut self) {
        self.cpu.reset();
        self.io.command = 0;
        self.io.rom_address = 0;
        self.io.expander = [0; 4];
        self.io.reset = true;
        self.io.irq = false;
        self.io.dac = 0x80;
    }

    /// The Z80's write to port `$80`: the command (bits 7 to 5), address bit 14 (bit 0) and the
    /// sample ROM selects (bits 1 to 4, active low).
    pub fn command_w(&mut self, data: u8) {
        let roms = (self.io.data.len() / 0x8000) as u32;
        let mut addr = (self.io.rom_address & 0x3FFF) | (u32::from(data & 0x01) << 14);
        for (bit, n) in [(0x02, 0u32), (0x04, 1), (0x08, 2), (0x10, 3)] {
            if data & bit == 0 && roms > n {
                addr |= n * 0x8000;
            }
        }
        self.io.rom_address = addr;
        self.io.command = data >> 5;
    }

    /// The YM2151's output pins: `CT1` low holds the uPD7751 in reset, `CT2` low asserts `/INT`.
    pub fn control_w(&mut self, ct1: bool, ct2: bool) {
        let reset = !ct1;
        if self.io.reset && !reset {
            self.cpu.reset();
        }
        self.io.reset = reset;
        self.io.irq = !ct2;
    }

    /// Runs to board cycle `until` (counted from power on), pushing a DAC sample (signed, full
    /// scale for the DAC's full swing) every [`CYCLES_PER_SAMPLE`] cycles while `render`.
    pub fn run(&mut self, until: u64, out: &mut Vec<i16>, render: bool) {
        while self.next_sample <= until {
            let t = self.next_sample;
            if self.io.reset {
                self.held = t.saturating_sub(self.cpu.cycles());
            } else {
                self.cpu.run(&mut self.io, t.saturating_sub(self.held));
            }
            if render {
                out.push(((i32::from(self.io.dac) - 0x80) << 8) as i16);
            }
            self.next_sample += CYCLES_PER_SAMPLE;
        }
    }

    /// The board's cycle count: the CPU's plus the time it was held in reset.
    #[must_use]
    pub fn cycles(&self) -> u64 {
        self.next_sample
    }
}

impl Mcs48Bus for Upd7751Io {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.program.get(usize::from(address & 0x0FFF)).copied().unwrap_or(0)
    }

    fn input(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        if port == 2 { 0x80 | ((self.command & 7) << 4) | (latch & 0x0F) } else { latch }
    }

    fn output(&mut self, port: u8, value: u8, _at: u64) {
        if port == 1 {
            self.dac = value;
        }
    }

    fn bus_input(&mut self, _at: u64) -> u8 {
        self.data.get(self.rom_address as usize).copied().unwrap_or(0xFF)
    }

    fn expander(&mut self, port: u8, op: u8, value: u8, _at: u64) -> u8 {
        let p = usize::from(port & 3);
        let v = match op {
            1 => value & 0x0F,
            2 => (self.expander[p] | value) & 0x0F,
            3 => self.expander[p] & value & 0x0F,
            _ => return self.expander[p],
        };
        self.expander[p] = v;
        // Ports 4 to 7 drive address bits 0-3, 4-7, 8-11 and 12-13.
        let shift = 4 * p as u32;
        let mask = (0x0F << shift) & 0x3FFF;
        self.rom_address = (self.rom_address & !mask) | ((u32::from(v) << shift) & mask);
        v
    }

    fn t1(&mut self, _at: u64) -> bool {
        false
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq
    }
}

impl Stateful for Upd7751 {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.io.command.state(io);
        self.io.rom_address.state(io);
        self.io.expander.state(io);
        self.io.reset.state(io);
        self.io.irq.state(io);
        self.io.dac.state(io);
        self.held.state(io);
        self.next_sample.state(io);
    }
}
