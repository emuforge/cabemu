//! Monster Bash's sound board: a TMS3617 that plays single notes in six footages, a uPD7751 that plays
//! samples from its ROMs to a DAC, and two discrete circuits.
//!
//! Ported from MAME 0.289's `src/mame/sega/segag80r_a.cpp` (`BSD-3-Clause`, Aaron Giles) and
//! `src/devices/sound/tms36xx.cpp` (`BSD-3-Clause`, Juergen Buchmueller).

use cab_sched::AudioMixer;
use forge_mcs48::{Bus, Cpu, Model};
use forge_state::{StateIo, Stateful};

use super::cues::{Cues, MONSTER};

/// Machine cycles of the uPD7751 a second: 6 MHz over 15; and in a sample of its DAC here.
const CYCLES: u64 = 400_000;
const SAMPLE: u64 = 8;

/// The TMS3617's clock, and the samples a second made of it.
const NOTE_CLOCK: f64 = 247.0;
const NOTE_RATE: u64 = 247 * 64;

/// The steps of a scale from C to B, as shares of the octave's A, and which of them each of the six
/// footages sounds for the lowest note (a B), in half tones from the lowest C.
const STEPS: [f64; 12] = [
    1.189_21,
    1.259_92,
    1.334_84,
    std::f64::consts::SQRT_2,
    1.498_31,
    1.587_40,
    1.681_79,
    1.781_80,
    1.887_75,
    2.0,
    2.118_92,
    2.244_92,
];
const FOOTAGES: [usize; 6] = [11, 23, 27, 35, 39, 47];

#[derive(Clone, Copy, Debug, Default)]
struct Voice {
    /// Its pitch as a share of the sample rate, its phase and its level.
    pitch: f64,
    phase: f64,
    level: f64,
}

/// What the uPD7751 is connected to.
struct Wires {
    program: Vec<u8>,
    data: Vec<u8>,
    command: u8,
    int: bool,
    busy: bool,
    address: usize,
    dac: u8,
}

impl Bus for Wires {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.program[usize::from(address & 0x3FF)]
    }

    fn input(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        if port == 2 { 0x80 | self.command << 4 | latch & 15 } else { latch }
    }

    fn output(&mut self, port: u8, value: u8, _at: u64) {
        match port {
            1 => self.dac = value,
            2 => self.busy = value & 0x80 != 0,
            _ => {}
        }
    }

    fn bus_input(&mut self, _at: u64) -> u8 {
        self.data.get(self.address).copied().unwrap_or(0)
    }

    fn expander(&mut self, port: u8, op: u8, value: u8, _at: u64) -> u8 {
        // It only writes: twelve address lines, and a select for each ROM.
        if op == 1 {
            let (p, value) = (port & 3, usize::from(value & 15));
            if p < 3 {
                let shift = 4 * p;
                self.address = self.address & !(15 << shift) | value << shift;
            } else {
                self.address = self.address & 0xFFF | if value & 2 == 0 { 0x1000 } else { 0 };
            }
        }
        0
    }

    fn t1(&mut self, _at: u64) -> bool {
        false
    }

    fn int(&mut self, _at: u64) -> bool {
        self.int
    }
}

/// The board.
pub struct Board {
    clock: u64,
    enables: Vec<u8>,
    voices: [Voice; 12],
    /// Which six of the voices the next note gets, and which footages sound.
    half: usize,
    enabled: u8,
    noted: u64,
    notes: Vec<i16>,
    cpu: Cpu,
    wires: Wires,
    sampled: u64,
    samples: Vec<i16>,
    cues: Cues,
}

impl Board {
    /// The board with the uPD7751's program and samples and the PROM that chooses footages, beside a
    /// processor at `clock`.
    pub fn new(program: &[u8], data: &[u8], enables: &[u8], clock: u64) -> Self {
        let full = |from: &[u8], size: usize| {
            let mut v = from.to_vec();
            v.resize(size, 0);
            v
        };
        Self {
            clock,
            enables: full(enables, 0x20),
            voices: Default::default(),
            half: 0,
            enabled: 0x3F,
            noted: 0,
            notes: Vec::new(),
            cpu: Cpu::new(Model::I8048),
            wires: Wires {
                program: full(program, 0x400),
                data: data.to_vec(),
                command: 0,
                int: false,
                busy: false,
                address: 0,
                dac: 128,
            },
            sampled: 0,
            samples: Vec::new(),
            cues: Cues::new(MONSTER, clock),
        }
    }

    /// Power on again.
    pub fn reset(&mut self) {
        self.voices = Default::default();
        (self.half, self.enabled, self.noted, self.sampled) = (0, 0x3F, 0, 0);
        self.cpu.reset();
        let w = &mut self.wires;
        (w.command, w.int, w.busy, w.address, w.dac) = (0, false, false, 0, 128);
        self.cues.reset();
    }

    /// Starts a frame of sound.
    pub fn begin_frame(&mut self) {
        self.notes.clear();
        self.samples.clear();
        self.cues.begin_frame();
    }

    fn on(&self, at: u64, hz: u64) -> u64 {
        (u128::from(at) * u128::from(hz) / u128::from(self.clock)) as u64
    }

    fn notes_to(&mut self, at: u64) {
        let due = self.on(at, NOTE_RATE);
        // A note fades out in half a second.
        let fade = 2.0 / NOTE_RATE as f64;
        let on = self.enabled;
        let each = 0.5 * 32_767.0 / f64::from(on.count_ones() * 2).max(1.0);
        while self.noted < due {
            self.noted += 1;
            let mut sum = 0.0;
            for (i, v) in self.voices.iter_mut().enumerate() {
                if v.level <= 0.0 {
                    continue;
                }
                v.level -= fade;
                if on >> (i % 6) & 1 != 0 {
                    v.phase = (v.phase + v.pitch).fract();
                    if v.phase < 0.5 {
                        sum += v.level.max(0.0);
                    }
                }
            }
            self.notes.push((sum * each) as i16);
        }
    }

    fn samples_to(&mut self, at: u64) {
        let due = self.on(at, CYCLES);
        while self.sampled + SAMPLE <= due {
            self.sampled += SAMPLE;
            self.cpu.run(&mut self.wires, self.sampled);
            self.samples.push((i16::from(self.wires.dac) - 128) * 128);
        }
    }

    /// Writes port A at the processor's cycle `at`: a note, and which footages sound.
    pub fn note(&mut self, value: u8, at: u64) {
        self.notes_to(at);
        let note = usize::from(value & 15);
        if note <= 12 {
            self.half ^= 6;
            for (v, base) in self.voices[self.half..][..6].iter_mut().zip(FOOTAGES) {
                let n = base + note;
                let hz = STEPS[n % 12] * NOTE_CLOCK / 2.0 * f64::from(1u32 << (n / 12));
                // The chip's clock turns a voice's output over twice a period.
                v.pitch = hz / 2.0 / NOTE_RATE as f64;
                v.level = 1.0;
            }
        }
        self.enabled = self.enables[usize::from(value >> 4)] >> 2 & 0x3F;
    }

    /// Writes port B at the processor's cycle `at`: the discrete circuits.
    pub fn effects(&mut self, value: u8, at: u64) {
        self.cues.write(0, value, at);
    }

    /// Writes port C at the processor's cycle `at`: the uPD7751's command.
    pub fn command(&mut self, value: u8, at: u64) {
        self.samples_to(at);
        self.wires.command = value & 7;
        self.wires.int = value & 8 == 0;
    }

    /// Whether the uPD7751 is ready, at the processor's cycle `at`.
    pub fn ready(&mut self, at: u64) -> bool {
        self.samples_to(at);
        self.wires.busy
    }

    /// Adds the frame's sound up to the processor's cycle `at` to `mixer`.
    pub fn mix(&mut self, at: u64, mixer: &mut AudioMixer) {
        self.notes_to(at);
        self.samples_to(at);
        self.cues.run_to(at);
        mixer.mix_resampled_mono(&self.notes, 256);
        mixer.mix_resampled_mono(&self.samples, 256);
        mixer.mix_resampled_mono(self.cues.samples(), 256);
    }
}

impl Stateful for Board {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SGMB", 1, |io, _| {
            for v in &mut self.voices {
                v.pitch.state(io);
                v.phase.state(io);
                v.level.state(io);
            }
            self.half.state(io);
            self.enabled.state(io);
            self.noted.state(io);
            self.cpu.state(io);
            self.wires.command.state(io);
            self.wires.int.state(io);
            self.wires.busy.state(io);
            self.wires.address.state(io);
            self.wires.dac.state(io);
            self.sampled.state(io);
            self.cues.state(io);
            if io.loading() {
                self.half = if self.half == 0 { 0 } else { 6 };
            }
        });
    }
}
