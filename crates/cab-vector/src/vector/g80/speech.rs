//! Sega's speech board: an 8035 that feeds an SP0250 from its own data ROMs, and the filter behind
//! it.
//!
//! Ported from MAME 0.289's `src/mame/sega/segaspeech.cpp` (`BSD-3-Clause`, Aaron Giles); the filter
//! from the schematics that `nl_segaspeech.cpp` (`CC0-1.0`, Aaron Giles) corrects from a working board.

use cab_board::sp0250::{CLOCKS_PER_SAMPLE, Sp0250};
use forge_mcs48::{Bus, Cpu, Model};
use forge_state::{StateIo, Stateful};

use crate::circuit::Circuit;

/// The board's crystal.
pub const CLOCK: u64 = 3_120_000;
/// Clocks in a machine cycle of the 8035.
const CYCLE: u64 = 15;
/// Samples a second.
pub const RATE: u32 = (CLOCK / CLOCKS_PER_SAMPLE as u64) as u32;

/// What a volt behind the filter is in the samples: a full swing at 500 Hz fills half of their
/// range, as the chip's own output does.
const LOUD: f64 = 12_000.0;

struct Wires {
    program: Vec<u8>,
    data: Vec<u8>,
    chip: Sp0250,
    /// The clock of the chip's next sample.
    sample_at: u64,
    latch: u8,
    /// A command has come and is not taken yet.
    waiting: bool,
    page: u8,
    /// The filter, and the number of its input.
    filter: Circuit,
    into: usize,
    out: Vec<i16>,
}

impl Wires {
    /// Brings the chip up to machine cycle `at`.
    #[inline(always)]
    fn speak(&mut self, at: u64) {
        while self.sample_at <= at * CYCLE {
            self.sample_at += u64::from(CLOCKS_PER_SAMPLE);
            let volts = f64::from(self.chip.sample()) * (2.5 / 64.0);
            self.filter.set_volts(self.into, volts);
            self.out.push((self.filter.step() * LOUD) as i16);
        }
    }
}

impl Bus for Wires {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.program[usize::from(address & 0x7FF)]
    }

    fn read_external(&mut self, address: u8, _at: u64) -> u8 {
        let at = usize::from(self.page & 0x3F) << 8 | usize::from(address);
        self.data.get(at).copied().unwrap_or(0xFF)
    }

    fn write_external(&mut self, _address: u8, value: u8, at: u64) {
        self.speak(at);
        self.chip.write(value);
    }

    fn input(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        if port == 1 { self.latch & 0x7F } else { latch }
    }

    fn output(&mut self, port: u8, value: u8, _at: u64) {
        if port == 2 {
            self.page = value;
        } else if value & 0x80 == 0 {
            self.waiting = false;
        }
    }

    fn t0(&mut self, _at: u64) -> bool {
        self.waiting
    }

    fn t1(&mut self, at: u64) -> bool {
        self.speak(at);
        self.chip.wants_data()
    }

    fn int(&mut self, _at: u64) -> bool {
        self.latch & 0x80 == 0
    }
}

/// The board.
pub struct Speech {
    cpu: Cpu,
    wires: Wires,
    /// Bit 3 lets the speech through, bit 5 the sound that comes from another board.
    control: u8,
}

impl Speech {
    /// A board with the program in `program` and the words in `data`.
    pub fn new(program: &[u8], data: &[u8]) -> Self {
        let mut program = program.to_vec();
        program.resize(0x800, 0xFF);
        let filter = Circuit::new(include_str!("../../netlists/speech.net"), RATE, &[]);
        let filter = filter.expect("the speech filter's netlist is read");
        Self {
            cpu: Cpu::new(Model::I8048),
            wires: Wires {
                program,
                data: data.to_vec(),
                chip: Sp0250::new(),
                sample_at: 0,
                latch: 0,
                waiting: false,
                page: 0xFF,
                into: filter.voltage("SPEECH").unwrap_or(0),
                filter,
                out: Vec::with_capacity(512),
            },
            control: 0,
        }
    }

    /// Power on again.
    pub fn reset(&mut self) {
        let (program, data) = (&self.wires.program, &self.wires.data);
        *self = Self::new(program, data);
    }

    /// Starts a frame of sound.
    pub fn begin_frame(&mut self) {
        self.wires.out.clear();
    }

    /// Runs up to the board's clock `clock`.
    pub fn run_to(&mut self, clock: u64) {
        self.cpu.run(&mut self.wires, clock / CYCLE);
    }

    /// A command from the main processor, which interrupts while its top bit is low.
    pub fn command(&mut self, value: u8, clock: u64) {
        self.run_to(clock);
        let was = std::mem::replace(&mut self.wires.latch, value);
        self.wires.waiting |= was & 0x80 == 0 && value & 0x80 != 0;
    }

    /// Which sounds go through.
    pub fn control(&mut self, value: u8) {
        self.control = value;
    }

    /// Whether the speech goes through.
    pub fn speech_on(&self) -> bool {
        self.control & 0x08 != 0
    }

    /// Whether the other board's sound goes through.
    pub fn other_on(&self) -> bool {
        self.control & 0x20 != 0
    }

    /// The frame's samples up to now.
    pub fn samples(&mut self) -> &[i16] {
        self.wires.speak(self.cpu.cycles());
        &self.wires.out
    }
}

impl Stateful for Speech {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SGSP", 1, |io, _| {
            self.cpu.state(io);
            self.wires.chip.state(io);
            self.wires.sample_at.state(io);
            self.wires.latch.state(io);
            self.wires.waiting.state(io);
            self.wires.page.state(io);
            self.wires.filter.state(io);
            self.control.state(io);
        });
    }
}
