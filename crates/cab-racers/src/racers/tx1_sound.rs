//! The sound boards of TX-1, Buggy Boy and Buggy Boy Junior: a Z80, AY-3-8910 or YM2149s, engines from a
//! timer and tyre noise. From MAME 0.289's `tatsumi/tx1_a.cpp` (BSD-3-Clause, Philip Bennett).

use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;

/// Samples a second made here.
pub const RATE: u64 = 48_000;

/// The board's version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Board {
    /// TC013, of TX-1.
    Tx1,
    /// TC033, of Buggy Boy.
    BuggyBoy,
    /// TC043, of the upright Buggy Boy Junior.
    Junior,
}

impl Board {
    /// The Z80's clock.
    #[must_use]
    pub const fn clock(self) -> u64 {
        match self {
            Self::Tx1 => 3_000_000,
            _ => 3_750_000,
        }
    }

    /// The timer's clock.
    const fn timer(self) -> u64 {
        match self {
            // 6 MHz / 16 and 7.5 MHz / 8.
            Self::Tx1 => 375_000,
            _ => 937_500,
        }
    }
}

/// Z80 cycles between two of its interrupts, which a chain of dividers makes.
pub const TICK: u64 = 8192;

/// An 8253 counter that makes a square wave, as far as the engines need it: its length.
#[derive(Clone, Copy, Debug, Default)]
struct Counter {
    length: u16,
    high: bool,
    /// The place in the engine's cycle, in 65,536ths of a step.
    place: u32,
}

forge_state::state_struct!(Counter { length, high, place });

impl Counter {
    fn write(&mut self, data: u8) {
        let shift = if self.high { 8 } else { 0 };
        self.length = self.length & !(0xFF << shift) | u16::from(data) << shift;
        self.high = !self.high;
    }

    /// Steps in a sample, in 65,536ths.
    fn pace(&self, clock: u64) -> u32 {
        (clock << 16).checked_div(RATE * u64::from(self.length)).unwrap_or(0) as u32
    }
}

/// TX-1's engine: four flip-flops that follow a timer output.
#[derive(Clone, Copy, Debug, Default)]
struct Chain {
    out: [bool; 4],
}

forge_state::state_struct!(Chain { out });

impl Chain {
    fn step(&mut self) {
        let [p0, p1, p2, p3] = self.out;
        self.out = [!p0, p1 != p0, !(p2 && !p3), !p2];
    }
}

/// An amplifier's 16 gains for four switches that put resistors beside its own.
fn gains(parts: impl Fn(usize) -> f64) -> [f32; 16] {
    std::array::from_fn(|i| parts(i) as f32)
}

/// The sound board without its Z80.
pub struct Sound {
    board: Board,
    /// One AY-3-8910, or two YM2149s.
    pub chips: Vec<Ym2149>,
    /// Their latched registers.
    pub latch: [u8; 2],
    levels: [f32; 32],
    counters: [Counter; 3],
    chains: [Chain; 3],
    gains: [f32; 16],
    /// Buggy Boy's engine wave.
    wave: [f32; 16],
    /// The tyres' shift register and the counter it clocks.
    noise: u32,
    tyres: u16,
    noise_part: u32,
    chip_part: u64,
    made: u64,
    /// What the steady level has settled on, for each side.
    rest: [f32; 2],
    out: [Vec<i16>; 2],
    streams: [Stream; 2],
}

impl Sound {
    /// The board at power on.
    #[must_use]
    pub fn new(board: Board) -> Self {
        let stream = Stream::new(RATE, DEFAULT_SAMPLE_RATE);
        let tx1 = board == Board::Tx1;
        // A closed analog switch has 250 ohms.
        const SWITCH: f64 = 250.0;
        let together = |r: &[f64]| 1.0 / r.iter().map(|r| 1.0 / r).sum::<f64>();
        let gains = if tx1 {
            gains(|i| {
                let mut r = vec![100_000.0 + SWITCH];
                for (bit, part) in [180_000.0, 56_000.0, 22_000.0, 0.0].iter().enumerate() {
                    if i >> bit & 1 != 0 {
                        r.push(part + SWITCH);
                    }
                }
                together(&r) / 180_000.0
            })
        } else {
            gains(|i| {
                let row = [5_600.0, 10_000.0, 22_000.0, 47_000.0].iter().enumerate();
                let sum: f64 = row
                    .map(|(bit, &r)| if i >> bit & 1 != 0 { together(&[r, SWITCH]) } else { r })
                    .sum();
                together(&[sum, 100_000.0]) / 100_000.0
            })
        };
        // The wave's four bits go through 330k, 220k, 330k and 220k.
        const WAVE: [u8; 16] = [0, 1, 14, 15, 8, 9, 6, 7, 12, 13, 14, 15, 4, 5, 6, 7];
        let wave = WAVE.map(|bits| {
            let part = |bit: u8, share: f32| if bits >> bit & 1 != 0 { share } else { 0.0 };
            part(0, 0.2) + part(1, 0.3) + part(2, 0.2) + part(3, 0.3)
        });
        // Each of the YM2149's 32 steps is 1.5 dB; the AY-3-8910's 16 are its measured ones.
        let levels = std::array::from_fn(|i| {
            if tx1 {
                AY_LEVELS.get(i).copied().unwrap_or(0.0)
            } else if i == 0 {
                0.0
            } else {
                10f32.powf((i as f32 - 31.0) * 1.5 / 20.0)
            }
        });
        Self {
            board,
            chips: if tx1 { vec![Ym2149::ay38910()] } else { vec![Ym2149::new(), Ym2149::new()] },
            latch: [0; 2],
            levels,
            counters: [Counter::default(); 3],
            chains: [Chain::default(); 3],
            gains,
            wave,
            noise: 1,
            tyres: 0,
            noise_part: 0,
            chip_part: 0,
            made: 0,
            rest: [0.0; 2],
            out: [Vec::with_capacity(1024), Vec::with_capacity(1024)],
            streams: [stream.clone(), stream],
        }
    }

    /// Power on.
    pub fn reset(&mut self) {
        *self = Self::new(self.board);
    }

    /// A write to the timer.
    pub fn set_timer(&mut self, register: usize, data: u8) {
        if let Some(c) = self.counters.get_mut(register & 3) {
            c.write(data);
        } else if data >> 1 & 7 == 3
            && let Some(c) = self.counters.get_mut(usize::from(data >> 6))
        {
            (c.high, c.length) = (false, 0);
        }
    }

    /// Makes the samples up to number `until` since power on.
    pub fn run(&mut self, until: u64) {
        while self.made < until {
            self.made += 1;
            let chips = self.chips();
            let s = if self.board == Board::Tx1 { self.tx1(chips[0]) } else { self.buggy(chips) };
            for ((s, rest), out) in s.into_iter().zip(&mut self.rest).zip(&mut self.out) {
                let v = s - *rest;
                // The capacitor to the amplifier, at about 10 Hz: a guess.
                *rest += v * (std::f32::consts::TAU * 10.0 / RATE as f32);
                out.push((v * 32767.0) as i16);
            }
        }
    }

    /// The mean level of each chip over a sample, a channel at full volume being 1.
    fn chips(&mut self) -> [f32; 2] {
        // 6 MHz / 8 and 7.5 MHz / 4, in steps of 8 clocks.
        let clock: u64 = if self.board == Board::Tx1 { 750_000 } else { 1_875_000 };
        self.chip_part += clock;
        let steps = self.chip_part / (RATE * 8);
        self.chip_part %= RATE * 8;
        // The YM2149s' SEL is high: no division by 2 before the chip's own, which the core's clock has.
        let clocks = if self.board == Board::Tx1 { 8 } else { 16 };
        let mut sum = [0.0; 2];
        for (chip, sum) in self.chips.iter_mut().zip(&mut sum) {
            if (8..11).all(|volume| chip.read(volume) & 0x1F == 0) {
                chip.clock_many(clocks * steps as u32);
                continue;
            }
            let mut total = 0.0;
            for _ in 0..steps {
                chip.clock_many(clocks);
                total +=
                    (0..3).map(|c| self.levels[usize::from(chip.channel(c) & 31)]).sum::<f32>();
            }
            *sum = total / steps.max(1) as f32;
        }
        sum
    }

    fn tx1(&mut self, chip: f32) -> [f32; 2] {
        let clock = self.board.timer();
        for (c, chain) in self.counters.iter_mut().zip(&mut self.chains) {
            c.place += c.pace(clock);
            while c.place >= 1 << 16 {
                c.place -= 1 << 16;
                chain.step();
            }
        }
        let bit = |b: bool| f32::from(u8::from(b));
        let [a, b, c] = self.chains.map(|c| c.out);
        // The shares of the resistors each chain's outputs go through.
        let own = 0.1333 * bit(a[0]) + 0.2889 * (bit(a[1]) + bit(a[2]) + bit(a[3]));
        let second = 0.2139 * bit(b[0]) + 0.0987 * bit(b[1]) + 0.6874 * bit(b[3]);
        let third = 0.2400 * bit(c[0]) + 0.2400 * bit(c[1]) + 0.5200 * bit(c[3]);
        // Port B's low half is inverted on its way to the gains.
        let port = self.chips[0].port_b_out() ^ 15;
        let gain = self.gains[usize::from(port & 15)];
        let loud = if port & 0x20 != 0 { 1.0 } else { 1.5 };
        let engines = (own + second) * loud - 2.0 * third * gain;
        let ay = if port & 0x10 != 0 { 1.5 } else { 2.0 };
        [engines * (10_000.0 / 32_768.0) * 0.2 + chip * 0.1 * ay; 2]
    }

    fn buggy(&mut self, chips: [f32; 2]) -> [f32; 2] {
        let clock = self.board.timer();
        let mut engine = [0.0; 2];
        for (c, e) in self.counters.iter_mut().zip(&mut engine) {
            *e = self.wave[(c.place >> 16 & 15) as usize];
            c.place = c.place.wrapping_add(c.pace(clock));
        }
        // The timer's clock over 4.
        self.noise_part += (clock / 4) as u32;
        while self.noise_part >= RATE as u32 {
            self.noise_part -= RATE as u32;
            self.step_noise();
        }
        let [first, second] = [0, 1].map(|n| self.chips[n].port_a_out());
        let port = self.chips[1].port_b_out();
        let tyre = |enable: u8, bit: u32| {
            if port & enable != 0 {
                return 8192.0;
            }
            let low = if self.tyres >> 10 & 1 != 0 { 0.5 } else { 1.0 };
            if self.tyres >> bit & 1 == 0 { 16_000.0 * low } else { 0.0 }
        };
        let tunnel = if self.board == Board::Junior { port } else { first };
        let loud = if tunnel & 8 == 0 { 1.0 } else { 2.0 };
        let common = tyre(0x10, 6) + tyre(0x20, 5) + engine[0] * 16_384.0 * loud;
        // Port A's bits are inverted on their way to the gains of the left and the right side.
        let fade = |n: u8| self.gains[usize::from(!second >> n & 15)] * 5.0;
        let side = |n: usize, gain: f32, rear: u8| {
            let chip = chips[n] * if port & rear != 0 { 1.0 } else { 2.0 };
            (common - engine[1] * 16_384.0 * gain) / 32_768.0 * 0.2 + chip * 0.15
        };
        [side(0, fade(4), 0x80), side(1, fade(0), 0x40)]
    }

    /// A CD4006 of 4, 4, 1, 4, 4 and 1 stages and two taps.
    fn step_noise(&mut self) {
        // Stages 1 to 5 in bits 0 to 4, 6 to 9 above them, then 10 to 13, then 14 to 17.
        let bit = |n: u32| self.noise >> n & 1;
        let (p12, p8, p13, p10) = (bit(4), bit(16), bit(8), bit(12));
        let b = (self.noise & 0xF) << 1 | p8 ^ p12;
        let a = (self.noise >> 5 & 7) << 1 | p12;
        let c = (self.noise >> 9 & 7) << 1 | p13;
        let d = (self.noise >> 13 & 15) << 1 | p10;
        self.noise = b | a << 5 | c << 9 | d << 13;
        if p10 != 0 && self.noise >> 12 & 1 == 0 {
            self.tyres = (self.tyres + 1) & 0xFFF;
        }
    }

    /// Mixes what was made.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        for (n, stream) in self.streams.iter_mut().enumerate() {
            stream.push(self.out[n].drain(..));
            let mut gain = [0; 2];
            gain[n] = 1 << 16;
            mixer.mix_stream_sides(stream, gain);
        }
    }
}

/// The level of each of the AY-3-8910's 16 volumes, as measured (the table of Peter Sovietov's
/// `ayumi`).
const AY_LEVELS: [f32; 16] = [
    0.0, 0.009_995, 0.014_450, 0.021_057, 0.030_701, 0.045_548, 0.064_500, 0.107_362, 0.126_589,
    0.204_990, 0.292_210, 0.372_839, 0.492_531, 0.635_325, 0.805_585, 1.0,
];

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        for c in &mut self.chips {
            c.state(io);
        }
        self.latch.state(io);
        self.counters.state(io);
        self.chains.state(io);
        self.noise.state(io);
        self.tyres.state(io);
        self.noise_part.state(io);
        self.chip_part.state(io);
        self.made.state(io);
        for r in &mut self.rest {
            let mut bits = r.to_bits();
            bits.state(io);
            *r = f32::from_bits(bits);
        }
        self.out.state(io);
        self.streams.state(io);
    }
}
