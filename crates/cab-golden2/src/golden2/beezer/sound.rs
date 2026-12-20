//! The sound board: a 6809, a 6522, a 6840, a noise chip and a DAC that four voices share.

use cab_sched::AudioMixer;
use forge_m6809::{Bus, Cpu};
use forge_mos6522::Via;
use forge_state::{StateIo, Stateful};

use super::ptm::Ptm;
use crate::state_all;

/// Cycles between two voices' turns at the DAC.
const TURN: u8 = 16;
/// The MM5837's frequency at -12 V, against the board's MHz.
const HISS: u32 = 75_040;
const CLOCK: u32 = 1_000_000;
/// The DAC-76's eight chords start here, of 8031.
const CHORDS: [i32; 8] = [0, 33, 99, 231, 495, 1_023, 2_079, 4_191];

struct Board {
    rom: Box<[u8; 0x2000]>,
    ram: Box<[u8; 0x1000]>,
    via: Via,
    ptm: Ptm,
    /// The byte on the lines between the boards.
    bus: u8,
    voices: [u8; 4],
    /// Each voice's level and sign: the 6522's timer and the 6840's three.
    signs: [bool; 4],
    turn: u8,
    until: u8,
    hiss: u32,
    shift: u32,
    noise: bool,
    heard: [i32; 4],
    out: Vec<i16>,
}

impl Board {
    /// Runs the chips a cycle.
    fn tick(&mut self) {
        self.via.tick(1);
        self.ptm.tick();
        self.hiss += HISS;
        if self.hiss >= CLOCK {
            self.hiss -= CLOCK;
            let s = self.shift;
            let bit = (s >> 13 ^ s >> 16) & 1 | u32::from(s & 0x1_FFFF == 0);
            self.shift = (s << 1 | bit) & 0x1_FFFF;
            self.noise = self.shift >> 16 & 1 != 0;
            self.via.set_port_b(0xBF | u8::from(self.noise) << 6);
        }
        self.follow();
        self.until -= 1;
        if self.until == 0 {
            self.until = TURN;
            let n = usize::from(self.turn & 3);
            self.turn = self.turn.wrapping_add(1);
            let v = self.voices[n];
            // The DAC takes the lines the other way round: bit 6 is its highest.
            let (chord, step) = (v >> 4 & 7, i32::from(v & 15));
            let level = CHORDS[usize::from(chord)] + step * (2 << chord);
            let positive = self.signs[n] != (v & 0x80 != 0);
            // A round of the four voices is one sound: their turns themselves are not heard.
            self.heard[n] = if positive { level } else { -level };
            self.out.push(self.heard.iter().sum::<i32>() as i16);
        }
    }

    /// The timers' outputs are the voices' signs, and two of them let the noise clock the others.
    fn follow(&mut self) {
        let now = [
            self.via.port_b() & 0x80 != 0,
            self.ptm.output(0),
            self.ptm.output(1),
            self.ptm.output(2),
        ];
        let rose = |n: usize| now[n] && !self.signs[n];
        if rose(0) {
            self.ptm.clock(0, self.noise);
        }
        if rose(2) {
            self.ptm.clock(2, self.noise);
        }
        self.signs = now;
    }
}

impl Bus for Board {
    fn read(&mut self, address: u16) -> u8 {
        match address {
            0..0x1000 => self.ram[usize::from(address)],
            0x1000..0x1800 => self.ptm.read(address),
            0x1800..0x2000 => {
                self.via.set_port_a(self.bus);
                self.via.read(address as u8)
            }
            0xE000.. => self.rom[usize::from(address & 0x1FFF)],
            _ => 0,
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        match address {
            0..0x1000 => self.ram[usize::from(address)] = value,
            0x1000..0x1800 => self.ptm.write(address, value),
            0x1800..0x2000 => {
                self.via.write(address as u8, value);
                if matches!(address & 15, 1 | 3 | 15) {
                    self.bus = self.via.port_a();
                }
                self.follow();
            }
            0x8000..0xA000 => self.voices[usize::from(address & 3)] = value,
            _ => {}
        }
    }

    fn idle(&mut self, _cycles: u32) {}
}

/// The board.
pub struct Sound {
    cpu: Cpu,
    board: Board,
    at: u64,
    held: bool,
}

impl Sound {
    /// The board with its program, held in reset.
    pub fn new(rom: Box<[u8; 0x2000]>) -> Self {
        Self {
            cpu: Cpu::new(),
            board: Board {
                rom,
                ram: Box::new([0; 0x1000]),
                via: Via::new(),
                ptm: Ptm::new(),
                bus: 0xFF,
                voices: [0; 4],
                signs: [false; 4],
                turn: 0,
                until: TURN,
                hiss: 0,
                shift: 0x1_FFFF,
                noise: true,
                heard: [0; 4],
                out: Vec::new(),
            },
            at: 0,
            held: true,
        }
    }

    /// Runs to the cycle `at`, which both boards count alike.
    pub fn run_to(&mut self, at: u64) {
        while self.at < at {
            let cycles = if self.held {
                1
            } else {
                self.cpu.set_irq(self.board.via.irq() || self.board.ptm.irq());
                self.cpu.step(&mut self.board)
            };
            for _ in 0..cycles {
                self.board.tick();
            }
            self.at += u64::from(cycles);
        }
    }

    /// The line that holds the board in reset while it is low.
    pub fn run(&mut self, on: bool) {
        if on && self.held {
            self.cpu.reset(&mut self.board);
        }
        self.held = !on;
    }

    /// The byte on the lines between the boards.
    pub fn bus(&self) -> u8 {
        self.board.bus
    }

    /// The other board puts a byte on them.
    pub fn set_bus(&mut self, value: u8) {
        self.board.bus = value;
    }

    /// The other board's handshake lines.
    pub fn lines(&mut self, ca1: bool, ca2: bool) {
        // CA1 latches what is on the lines.
        self.board.via.set_port_a(self.board.bus);
        self.board.via.set_ca1(ca1);
        self.board.via.set_ca2(ca2);
    }

    /// The handshake line back.
    pub fn answer(&self) -> bool {
        self.board.via.ca2()
    }

    /// Adds the sound.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        mixer.mix_resampled_mono(&self.board.out, 332);
        self.board.out.clear();
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        let b = &mut self.board;
        state_all!(io, self.cpu, b.ram, b.via, b.ptm, b.bus, b.voices, b.signs, b.turn, b.until);
        state_all!(io, b.hiss, b.shift, b.noise, b.heard, self.at, self.held);
        b.until = b.until.clamp(1, TURN);
        b.heard = b.heard.map(|v| v.clamp(-8_031, 8_031));
        b.hiss %= CLOCK;
    }
}
