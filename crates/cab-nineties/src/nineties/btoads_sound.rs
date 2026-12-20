//! Battletoads' sound: a Z80 at 6 MHz and a BSMT2000, with a latch each way to the main processor.
//!
//! A port of MAME 0.289's `src/mame/rare/btoads.cpp` (BSD-3-Clause, Aaron Giles).

use cab_board::bsmt::Bsmt;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

/// Ticks of the 24 MHz crystal a Z80 cycle.
const CYCLE: u64 = 4;
/// Ticks a sample (see `cab-deco32`'s board, which runs the chip at the same clock).
const SAMPLE: u64 = 1002;
/// Ticks from a reset until the chip looks at its first write.
const BOOT: u64 = 120_000;
/// Z80 cycles between two interrupts: the clock divided by 32,768.
const INTERRUPT: u64 = 32_768;
/// The voices of the mode that the game chooses.
const VOICES: usize = 12;

struct Parts {
    rom: Box<[u8; 0x8000]>,
    ram: Box<[u8; 0x8000]>,
    samples: Vec<u8>,
    chip: Bsmt,
    /// When the chip makes its next sample, and when it has started after a reset, in ticks.
    due: u64,
    boot: u64,
    out: Vec<i16>,
    render: bool,
    /// The cycle from which the interrupt line is held.
    interrupt: u64,
    /// The last write to the control port, whose bit 7 is the chip's reset line.
    control: u8,
    /// From the main processor: the byte, and that it waits. Then the same the other way.
    command: (u8, bool),
    answer: (u8, bool),
}

impl Parts {
    fn run_chip(&mut self, to: u64) {
        while self.due <= to {
            let (mut l, mut r) = (0, 0);
            if self.due >= self.boot {
                self.chip.take();
                (l, r) = self.chip.sample(&self.samples);
            }
            if self.render {
                self.out.extend([l, r]);
            }
            self.due += SAMPLE;
        }
    }
}

impl Bus for Parts {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let place = usize::from(address & 0x7FFF);
        if address < 0x8000 { self.rom[place] } else { self.ram[place] }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if address >= 0x8000 {
            self.ram[usize::from(address & 0x7FFF)] = value;
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match port {
            0x8000 => {
                self.command.1 = false;
                self.command.0
            }
            0x8004 => u8::from(!self.command.1) << 7,
            0x8005 => u8::from(!self.answer.1) << 7,
            0x8006 => {
                self.run_chip(at * CYCLE);
                u8::from(self.chip.pending.is_none()) << 7
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port {
            0..=0x7FFF => {
                self.run_chip(at * CYCLE);
                let [register, high] = port.to_be_bytes();
                self.chip.pending = Some((register, u16::from_be_bytes([high, value])));
            }
            0x8000 => self.answer = (value, true),
            0x8002 => {
                if self.control & 0x80 == 0 && value & 0x80 != 0 {
                    self.run_chip(at * CYCLE);
                    self.chip.reset();
                    self.boot = at * CYCLE + BOOT;
                }
                self.control = value;
                if self.interrupt <= at {
                    self.interrupt = (at / INTERRUPT + 1) * INTERRUPT;
                }
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        at >= self.interrupt
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.interrupt.max(at)
    }
}

/// The sound board.
pub struct SoundBoard {
    cpu: Cpu,
    parts: Parts,
    held: bool,
}

impl SoundBoard {
    /// The board with its program and samples.
    #[must_use]
    pub fn new(program: &[u8], samples: &[u8]) -> Self {
        let mut rom = Box::new([0; 0x8000]);
        let size = program.len().min(rom.len());
        rom[..size].copy_from_slice(&program[..size]);
        let mut board = Self {
            cpu: cab_board::z80::power_on(),
            parts: Parts {
                rom,
                ram: Box::new([0; 0x8000]),
                samples: samples.to_vec(),
                chip: Bsmt::new(VOICES),
                due: SAMPLE,
                boot: BOOT,
                out: Vec::with_capacity(1024),
                render: true,
                interrupt: INTERRUPT,
                control: 0,
                command: (0, false),
                answer: (0, false),
            },
            held: false,
        };
        board.reset();
        board
    }

    /// Back to power on, at time 0.
    pub fn reset(&mut self) {
        self.cpu = cab_board::z80::power_on();
        self.cpu.reset();
        let p = &mut self.parts;
        p.ram.fill(0);
        p.chip = Bsmt::new(VOICES);
        (p.due, p.boot, p.interrupt) = (SAMPLE, BOOT, INTERRUPT);
        (p.control, p.command, p.answer) = (0, (0, false), (0, false));
        p.out.clear();
        self.held = false;
    }

    /// Runs the Z80 up to time `to`, in ticks of the crystal.
    #[inline]
    pub fn run_to(&mut self, to: u64) {
        let to = to / CYCLE;
        if self.cpu.cycles() >= to {
            return;
        }
        if self.held {
            self.cpu.set_cycles(to);
        } else {
            crate::trace::run_z80_as("audiocpu", &mut self.cpu, &mut self.parts, to);
        }
    }

    /// The main processor sends a byte; the board has run up to that time.
    pub fn send(&mut self, value: u8) {
        self.parts.command = (value, true);
    }

    /// Whether a byte waits for the Z80.
    #[must_use]
    pub fn waiting(&self) -> bool {
        self.parts.command.1
    }

    /// Whether the Z80 has answered.
    #[must_use]
    pub fn answered(&self) -> bool {
        self.parts.answer.1
    }

    /// The main processor takes the answer.
    pub fn take_answer(&mut self) -> u8 {
        self.parts.answer.1 = false;
        self.parts.answer.0
    }

    /// The main processor holds the Z80 in reset, or lets it go.
    pub fn hold(&mut self, held: bool) {
        if held && !self.held {
            let now = self.cpu.cycles();
            self.cpu.reset();
            self.cpu.set_cycles(now);
        }
        self.held = held;
    }

    /// Whether the samples are kept.
    pub fn set_render(&mut self, render: bool) {
        self.parts.render = render;
    }

    /// Adds this frame's sound to `mixer`.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        self.parts.run_chip(self.cpu.cycles() * CYCLE);
        mixer.mix_resampled_stereo(&self.parts.out, 256);
        self.parts.out.clear();
    }
}

impl Stateful for SoundBoard {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        let p = &mut self.parts;
        io.bytes(&mut p.ram[..]);
        p.chip.state(io);
        p.due.state(io);
        p.boot.state(io);
        p.interrupt.state(io);
        p.control.state(io);
        p.command.state(io);
        p.answer.state(io);
        self.held.state(io);
        if io.loading() {
            p.out.clear();
        }
    }
}
