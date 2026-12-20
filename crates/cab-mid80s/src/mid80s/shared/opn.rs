//! A YM2203 that runs late on its own clock: its FM and its SSG as two streams, its timers'
//! interrupt, and its busy flag.

use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_ym2203::{Prescaler, Ym2203};

/// Input clocks of a sample of the FM's stream: an FM sample lasts 6, 3 or 2 of them, by the
/// prescaler.
const FM: u64 = 12;
/// Input clocks of a sample of the SSG's stream: a step of it lasts 4, 2 or 1 of them.
const SSG: u64 = 8;
/// One SSG channel at full volume in a sample, so that three fit.
const SSG_FULL: f32 = 10_000.0;

/// The chip, and a second SSG that is heard at all of its steps.
pub struct Opn {
    chip: Ym2203,
    ssg: Ym2149,
    register: u8,
    /// The input clocks up to which the FM and the SSG are made.
    made: u64,
    steps: u64,
    busy: u64,
    fm_out: Vec<i16>,
    ssg_out: Vec<i16>,
    fm: Stream,
    ssg_stream: Stream,
    gains: [i32; 2],
}

impl Opn {
    /// A chip on a `clock` Hz input. `fm` is the FM's part of the output's range, and `ssg` the
    /// part by which one SSG channel at full volume moves it.
    #[must_use]
    pub fn new(clock: u64, fm: f64, ssg: f64) -> Self {
        Self {
            chip: Ym2203::new(),
            ssg: Ym2149::new(),
            register: 0,
            made: 0,
            steps: 0,
            busy: 0,
            fm_out: Vec::with_capacity(1024),
            ssg_out: Vec::with_capacity(2048),
            fm: Stream::new(clock / FM, DEFAULT_SAMPLE_RATE),
            ssg_stream: Stream::new(clock / SSG, DEFAULT_SAMPLE_RATE),
            gains: [
                // The crate's three FM channels together fill half of what MAME's do.
                (fm * 2.0 * 65_536.0) as i32,
                (ssg * 32_768.0 / f64::from(SSG_FULL) * 65_536.0) as i32,
            ],
        }
    }

    /// Makes the FM's samples, and runs the timers, up to input clock `at`.
    #[inline]
    pub fn run_to(&mut self, at: u64) {
        while self.next() <= at {
            let clocks = u64::from(self.chip.clocks_per_sample());
            let out = self.chip.step_sample_parts().0;
            for _ in 0..clocks / FM {
                self.fm_out.push(out);
            }
            self.made += clocks;
        }
    }

    fn run_ssg(&mut self, at: u64) {
        let copies = match self.chip.prescaler() {
            Prescaler::Div6 => 4,
            Prescaler::Div3 => 2,
            Prescaler::Div2 => 1,
        };
        while self.steps + copies * SSG <= at {
            self.ssg.clock_many(16);
            let out = (self.ssg.output() * SSG_FULL) as i16;
            for _ in 0..copies {
                self.ssg_out.push(out);
            }
            self.steps += copies * SSG;
        }
    }

    /// The input clock at which the next sample may change the timers.
    #[must_use]
    pub fn next(&self) -> u64 {
        self.made + u64::from(self.chip.clocks_per_sample())
    }

    /// Whether a timer holds /IRQ low, as of the last run.
    #[must_use]
    pub fn irq(&self) -> bool {
        self.chip.irq()
    }

    /// The chip itself, for its I/O ports.
    pub fn chip(&mut self) -> &mut Ym2203 {
        &mut self.chip
    }

    /// Writes the address (`port` even) or the data at input clock `at`.
    pub fn write(&mut self, port: u16, value: u8, at: u64) {
        self.run_to(at);
        if port & 1 == 0 {
            self.register = value;
            if (0x2D..=0x2F).contains(&value) {
                self.run_ssg(at);
            }
            self.chip.write_address(value);
        } else {
            if self.register < 14 {
                self.run_ssg(at);
                self.ssg.write(self.register, value);
            }
            self.chip.write_data(value);
            // 32 of its prescaled clocks.
            self.busy = at + u64::from(self.chip.clocks_per_sample()) / 12 * 32;
        }
    }

    /// Reads the status (`port` even) or the SSG's chosen register at input clock `at`.
    pub fn read(&mut self, port: u16, at: u64) -> u8 {
        self.run_to(at);
        if port & 1 == 0 {
            self.chip.read_status() | u8::from(at < self.busy) << 7
        } else {
            self.chip.read_data()
        }
    }

    /// Ends a frame at input clock `at`, and mixes it.
    pub fn finish(&mut self, at: u64, mixer: &mut AudioMixer) {
        self.run_to(at);
        self.run_ssg(at);
        self.fm.push(self.fm_out.drain(..));
        self.ssg_stream.push(self.ssg_out.drain(..));
        mixer.mix_stream(&mut self.fm, self.gains[0]);
        mixer.mix_stream(&mut self.ssg_stream, self.gains[1]);
    }
}

impl Stateful for Opn {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.ssg.state(io);
        self.register.state(io);
        self.made.state(io);
        self.steps.state(io);
        self.busy.state(io);
        self.fm.state(io);
        self.ssg_stream.state(io);
    }
}
