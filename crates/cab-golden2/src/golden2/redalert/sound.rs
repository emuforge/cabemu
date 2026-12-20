//! The M-37B and UE-17B boards: a 6502 with an AY-3-8910, and an 8085 that speaks through an
//! HC-55516.
//!
//! Port of MAME 0.289's `src/mame/irem/redalert_a.cpp` by Mike Balfour (BSD-3-Clause).

use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_hc55516::{CvsdVariant, Hc55516};
use forge_i8080 as i8080;
use forge_state::{StateIo, Stateful};

use crate::kit::chips::Ay;
use crate::kit::mos6502::{self, START, Side};
use crate::state_all;

/// The 6502's clock, 12.5 MHz over 12, which is also half of the AY's.
const CLOCK: u64 = 1_041_666;
/// Nanoseconds in a cycle, between two interrupts of a 555, and while one lasts.
const CYCLE: u64 = 960;
const PERIOD: u64 = 869_207;
const LASTS: u64 = 18_715;
/// The 8085's cycles a second, and in a bit of speech.
const VOICE: u64 = 3_000_000;
const BIT: u64 = 128;

struct Music {
    rom: Box<[u8; 0x800]>,
    ram: Box<[u8; 0x400]>,
    command: u8,
    /// The program has not read the command.
    waits: bool,
    nmi: u64,
    latches: [u8; 2],
    ay: Ay,
    now: u64,
}

impl Music {
    fn chip(&mut self, how: u8) {
        match how & 3 {
            0 => {}
            1 => {
                self.waits = false;
                self.latches[0] =
                    if self.ay.latched() & 15 == 14 { self.command } else { self.ay.read() };
            }
            3 => self.ay.address(self.latches[1]),
            // Channel C's pin is not connected.
            _ if self.ay.latched() & 15 == 10 => {}
            _ => self.ay.write(self.latches[1], self.now * 2),
        }
    }
}

impl Bus for Music {
    fn read(&mut self, address: u16) -> u8 {
        self.now += 1;
        match address >> 12 & 7 {
            0 => self.ram[usize::from(address & 0x3FF)],
            1 if address & 1 != 0 => self.latches[0],
            7 => self.rom[usize::from(address & 0x7FF)],
            _ => 0,
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        self.now += 1;
        match address >> 12 & 7 {
            0 => self.ram[usize::from(address & 0x3FF)] = value,
            1 if address & 1 != 0 => self.latches[1] = value,
            1 => self.chip(value),
            _ => {}
        }
    }

    fn nmi(&mut self) -> bool {
        // A pulse.
        self.now < self.nmi
    }

    fn irq(&mut self) -> bool {
        let at = self.now * CYCLE;
        at >= PERIOD && at % PERIOD < LASTS
    }
}

impl Side for Music {
    fn now(&self) -> u64 {
        self.now
    }

    fn quiet_until(&self, until: u64) -> u64 {
        // A 555's next interrupt.
        let next = (self.now * CYCLE / PERIOD + 1) * PERIOD / CYCLE;
        if self.now < self.nmi { self.now } else { until.min(next) }
    }

    fn peek(&self, address: u16) -> Option<u8> {
        match address >> 12 & 7 {
            0 => Some(self.ram[usize::from(address & 0x3FF)]),
            7 => Some(self.rom[usize::from(address & 0x7FF)]),
            _ => None,
        }
    }

    fn pass(&mut self, cycles: u64) {
        self.now += cycles;
    }
}

struct Voice {
    rom: Box<[u8; 0x4000]>,
    ram: Box<[u8; 0x400]>,
    command: u8,
    chip: Hc55516,
    digit: bool,
    bits: u64,
    out: Vec<i16>,
}

impl Voice {
    /// The chip takes a digit as its clock rises, in the middle of each bit.
    fn run_to(&mut self, at: u64) {
        while self.bits * BIT + BIT / 2 <= at {
            self.out.push(self.chip.clock_bit(self.digit));
            self.bits += 1;
        }
    }
}

impl i8080::Bus for Voice {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address >> 14 {
            0 => self.rom[usize::from(address)],
            2 => self.ram[usize::from(address & 0x3FF)],
            3 => self.command,
            _ => 0,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if address >> 14 == 2 {
            self.ram[usize::from(address & 0x3FF)] = value;
        }
    }

    fn serial_in(&mut self, at: u64) -> bool {
        at % BIT >= BIT / 2
    }

    fn serial_out(&mut self, high: bool, at: u64) {
        self.run_to(at);
        self.digit = high;
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }
}

/// Both boards.
pub struct Sound {
    music_cpu: Cpu,
    music: Music,
    voice_cpu: i8080::Cpu,
    voice: Voice,
    asked: bool,
}

/// The time `at` of a `from` Hz clock on one of `to` Hz.
fn other(at: u64, from: u64, to: u64) -> u64 {
    (u128::from(at) * u128::from(to) / u128::from(from)) as u64
}

impl Sound {
    /// The boards with their programs.
    pub fn new(music: Box<[u8; 0x800]>, voice: Box<[u8; 0x4000]>) -> Self {
        Self {
            music_cpu: Cpu::new(Variant::Nmos),
            music: Music {
                rom: music,
                ram: Box::new([0; 0x400]),
                command: 0,
                waits: false,
                nmi: 0,
                latches: [0; 2],
                ay: Ay::ay38910(),
                now: START,
            },
            voice_cpu: i8080::Cpu::new_8085(),
            voice: Voice {
                rom: voice,
                ram: Box::new([0; 0x400]),
                command: 0,
                chip: Hc55516::with_variant(CvsdVariant::Hc55516),
                digit: false,
                bits: 0,
                out: Vec::new(),
            },
            asked: false,
        }
    }

    /// Runs both to the cycle `at` of a clock of `clock` Hz.
    pub fn run_to(&mut self, at: u64, clock: u64) {
        let until = other(at, clock, CLOCK);
        mos6502::run("soundboard:audiocpu", &mut self.music_cpu, &mut self.music, until);
        self.voice_cpu.run(&mut self.voice, other(at, clock, VOICE));
    }

    /// The command for music and effects.
    pub fn command(&mut self, value: u8, at: u64, clock: u64) {
        self.run_to(at, clock);
        self.music.command = value;
        self.music.waits = true;
        if value & 0x80 == 0 {
            self.music.nmi = self.music.now + 8;
        }
    }

    /// The command to speak.
    pub fn speak(&mut self, value: u8, at: u64, clock: u64) {
        self.run_to(at, clock);
        self.voice.command = value >> 3 & 15;
        let asks = value & 0x80 == 0;
        if asks && !self.asked {
            self.voice_cpu.rst75();
        }
        self.asked = asks;
    }

    /// Whether the music board has not read its command.
    pub fn waits(&self) -> bool {
        self.music.waits
    }

    /// Adds the frame's sound.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        self.music.ay.run_to(self.music.now * 2);
        self.music.ay.mix(mixer, 273);
        self.voice.run_to(self.voice_cpu.cycles());
        mixer.mix_resampled_mono(&self.voice.out, 122);
        self.voice.out.clear();
    }

    /// The reset pin.
    pub fn reset(&mut self) {
        self.music_cpu.reset();
        self.voice_cpu.reset();
        self.music.ay.reset();
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        let m = &mut self.music;
        state_all!(io, self.music_cpu, m.ram, m.command, m.waits, m.nmi, m.latches, m.ay, m.now);
        let v = &mut self.voice;
        state_all!(io, self.voice_cpu, v.ram, v.command, v.chip, v.digit, v.bits, self.asked);
    }
}
