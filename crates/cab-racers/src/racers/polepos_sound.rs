//! Pole Position's sound board: eight wavetable voices, the engine's samples behind three filters, and
//! the analog stages of the noise and speech chips.
//!
//! From MAME 0.289's `devices/sound/namco.cpp` (BSD-3-Clause, Nicola Salmoria and Aaron Giles) and
//! `namco/polepos_a.cpp` (BSD-3-Clause, Derrick Renaud). Everything runs at 48 kHz, the rate at which
//! the board steps its voices. Two things are as the board's parts have them, and not as MAME has them
//! (`docs/hw/wave5-racers.md`): the engine's filters sit at the frequencies that their resistors and
//! capacitors give, and the speech is cut off at the amplifier's rails only.

use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_state::{StateIo, Stateful};

use super::namco_io::NamcoIo;

/// Samples a second of the board.
pub const RATE: u32 = 48_000;

/// A filter of the second order, through the bilinear transform with its frequency kept.
#[derive(Clone, Copy, Debug, Default)]
struct Filter {
    b: [f32; 3],
    a: [f32; 2],
    x: [f32; 2],
    y: [f32; 2],
}

enum Kind {
    Low,
    High,
    Band,
}

impl Filter {
    fn new(kind: &Kind, hz: f64, damp: f64, gain: f64) -> Self {
        let rate = f64::from(RATE);
        let t = 2.0 * rate;
        let w = t * (std::f64::consts::PI * hz / rate).tan();
        let den = t * t + damp * w * t + w * w;
        let b = match kind {
            Kind::Low => [w * w, 2.0 * w * w, w * w],
            Kind::High => [t * t, -2.0 * t * t, t * t],
            Kind::Band => [damp * w * t, 0.0, -damp * w * t],
        };
        Self {
            b: b.map(|b| (b / den * gain) as f32),
            a: [
                (2.0 * (w * w - t * t) / den) as f32,
                ((t * t - damp * w * t + w * w) / den) as f32,
            ],
            ..Self::default()
        }
    }

    /// The band-pass of an amplifier with `r_in` before it, `r_back` around it and two capacitors
    /// of `c`.
    fn amplifier(r_in: f64, r_back: f64, c: f64, gain: f64) -> Self {
        let hz = 1.0 / (2.0 * std::f64::consts::PI * (r_in * r_back).sqrt() * c);
        let damp = 2.0 / (r_back / r_in).sqrt();
        Self::new(&Kind::Band, hz, damp, -gain * r_back / r_in / 2.0)
    }

    #[inline(always)]
    fn step(&mut self, x: f32) -> f32 {
        let ([b0, b1, b2], [a1, a2]) = (self.b, self.a);
        let y = b0 * x + b1 * self.x[0] + b2 * self.x[1] - a1 * self.y[0] - a2 * self.y[1];
        self.x = [x, self.x[0]];
        self.y = [y, self.y[0]];
        y
    }

    /// The last output, when the amplifier's rails hold it.
    #[inline(always)]
    fn clip(&mut self, low: f32, high: f32) -> f32 {
        self.y[0] = self.y[0].clamp(low, high);
        self.y[0]
    }

    /// Settled with `x` at its input.
    fn rest(&mut self, x: f32) {
        (self.x, self.y) = ([x; 2], [0.0; 2]);
    }

    fn quiet(&self) -> bool {
        self.y.iter().all(|y| y.abs() < 1e-6)
    }
}

impl Stateful for Filter {
    fn state(&mut self, io: &mut StateIo) {
        for v in self.x.iter_mut().chain(&mut self.y) {
            let mut bits = v.to_bits();
            bits.state(io);
            *v = f32::from_bits(bits);
        }
    }
}

fn parallel(r: &[f64]) -> f64 {
    1.0 / r.iter().map(|r| 1.0 / r).sum::<f64>()
}

/// The amplifiers' reference, and how far their output goes below and above it: they run from 5 V
/// and reach 3.5 V.
const REFERENCE: f64 = 2.0;
const LOW: f32 = -2.0;
const HIGH: f32 = 1.5;

/// The 16 voltages of a 4-bit resistor ladder at 4 V, lowest bit first, above the reference.
fn ladder(r: [f64; 4]) -> [f64; 16] {
    let all = parallel(&r);
    std::array::from_fn(|n| {
        let on = (0..4).filter(|b| n >> b & 1 != 0).map(|b| 1.0 / r[b]).sum::<f64>();
        4.0 * all * on - REFERENCE
    })
}

/// The noise and speech chips' analog stages.
#[derive(Clone, Debug)]
struct Analog {
    /// For each noise output its ladder's voltages behind the input resistors, and its filter.
    noise: [([f32; 16], Filter); 3],
    speech: ([f32; 16], [Filter; 2]),
    awake: bool,
}

impl Analog {
    fn new() -> Self {
        const NOISE: [f64; 4] = [47e3, 22e3, 10e3, 4.7e3];
        let band = |r_in: f64, r_down: f64, r_back: f64, c: f64| {
            let before = parallel(&NOISE) + r_in;
            let both = parallel(&[before, r_down]);
            let levels = ladder(NOISE).map(|v| (v / before * both) as f32);
            (levels, Filter::amplifier(both, r_back, c, 1.0))
        };
        let mut new = Self {
            // Pins 4 to 7 (type A), 8 to 11 (B) and 17 to 20 (C).
            noise: [
                band(22e3, 22e3, 180e3, 0.047e-6),
                band(15e3, 15e3, 120e3, 0.022e-6),
                band(22e3, 12e3, 120e3, 0.0022e-6),
            ],
            speech: (
                ladder([100e3, 47e3, 22e3, 10e3]).map(|v| v as f32),
                [
                    Filter::new(&Kind::High, 100.0, 1.0 / 0.3, 1.0),
                    Filter::new(&Kind::Low, 1200.0, 1.0 / 0.8, 0.5),
                ],
            ),
            awake: false,
        };
        new.rest();
        new
    }

    fn rest(&mut self) {
        for (levels, filter) in &mut self.noise {
            filter.rest(levels[0]);
        }
        let (levels, [high, low]) = &mut self.speech;
        high.rest(levels[8]);
        low.rest(0.0);
        self.awake = false;
    }

    #[inline]
    fn step(&mut self, noise: [u8; 3], speech: u8) -> f32 {
        let mut sum = 0.0;
        for ((levels, filter), n) in self.noise.iter_mut().zip(noise) {
            filter.step(levels[usize::from(n & 15)]);
            sum += filter.clip(LOW, HIGH);
        }
        let (levels, [high, low]) = &mut self.speech;
        let v = high.step(levels[usize::from(speech & 15)]);
        sum + low.step(v).clamp(LOW, HIGH)
    }

    fn quiet(&self) -> bool {
        self.noise.iter().all(|(_, f)| f.quiet()) && self.speech.1.iter().all(Filter::quiet)
    }
}

impl Stateful for Analog {
    fn state(&mut self, io: &mut StateIo) {
        for (_, filter) in &mut self.noise {
            filter.state(io);
        }
        self.speech.1.state(io);
        self.awake.state(io);
    }
}

/// The engine: eight sounds of 2,048 samples, the louder the faster it turns.
#[derive(Clone, Debug)]
struct Engine {
    rom: Vec<f32>,
    /// The place in the sound, in 4,096ths of a sample.
    at: u32,
    fine: u8,
    coarse: u8,
    on: bool,
    filters: [Filter; 3],
}

impl Engine {
    fn new(rom: &[u8]) -> Self {
        // Each resistor of the volume's divider has a switch of 250 ohms across it.
        let part = |r: f64, closed: bool| if closed { parallel(&[r, 250.0]) } else { r };
        let rom = rom
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                let slot = i >> 11;
                let divider = part(1000.0, slot & 1 == 0)
                    + part(2200.0, slot & 2 == 0)
                    + part(4700.0, slot & 4 == 0);
                let volume = (divider + 2200.0) / 10_000.0;
                ((3.4 / 255.0 * f64::from(v) - 2.0) * volume) as f32
            })
            .collect();
        let gain = |r2: f64, r1: f64| r2 / (r1 + r2);
        Self {
            rom,
            at: 0,
            fine: 0,
            coarse: 0,
            on: false,
            filters: [
                Filter::amplifier(parallel(&[220e3, 33e3]), 390e3, 0.01e-6, gain(33e3, 220e3)),
                Filter::amplifier(parallel(&[150e3, 22e3]), 330e3, 0.0047e-6, gain(22e3, 150e3)),
                Filter::new(&Kind::High, 950.0, 1.0 / 0.707, 1.0),
            ],
        }
    }

    /// 4,096ths of a sound's sample in a sample of the board: 192 kHz at the fastest.
    fn pace(&self) -> u32 {
        (u32::from(self.coarse) + 1) * 64 * 4 + (u32::from(self.fine) + 1) * 4
    }

    #[inline]
    fn step(&mut self, pace: u32) -> f32 {
        const MIX: [f32; 3] = [4.7, 7.5, 10.0];
        let sound = &self.rom[usize::from(self.coarse >> 3 & 7) * 0x800..][..0x800];
        // The mean of what passes in this sample.
        let first = self.at >> 12;
        let count = ((self.at + pace - 1) >> 12) - first + 1;
        let sum: f32 = (first..first + count).map(|i| sound[(i & 0x7FF) as usize]).sum();
        self.at = (self.at + pace) & 0x7F_FFFF;
        let x = sum / count as f32;
        let mut out = 0.0;
        for (f, r) in self.filters.iter_mut().zip(MIX) {
            f.step(x);
            out += f.clip(LOW, HIGH) / r;
        }
        out / (2.0 * (1.0 / 4.7 + 1.0 / 7.5 + 1.0 / 10.0))
    }
}

forge_state::state_struct!(Engine { at, fine, coarse, on, filters } skip { rom });

#[derive(Clone, Copy, Debug, Default)]
struct Voice {
    counter: u32,
    pitch: u32,
    wave: u8,
    /// Front left and right, rear left and right.
    volumes: [u8; 4],
}

forge_state::state_struct!(Voice { counter, pitch, wave, volumes });

/// The sound board.
#[derive(Clone, Debug)]
pub struct Sound {
    waves: Vec<i8>,
    registers: [u8; 0x40],
    voices: [Voice; 8],
    on: bool,
    engine: Engine,
    analog: Analog,
    /// Samples made since power on.
    made: u64,
    left: Vec<i16>,
    right: Vec<i16>,
    streams: [Stream; 2],
}

impl Sound {
    /// The board at power on, with its waveform PROM and the engine's ROMs.
    #[must_use]
    pub fn new(waves: &[u8], engine: &[u8]) -> Self {
        let stream = Stream::new(u64::from(RATE), DEFAULT_SAMPLE_RATE);
        Self {
            waves: waves.iter().map(|w| (w & 15) as i8 - 8).collect(),
            registers: [0; 0x40],
            voices: [Voice::default(); 8],
            on: false,
            engine: Engine::new(engine),
            analog: Analog::new(),
            made: 0,
            left: Vec::with_capacity(1024),
            right: Vec::with_capacity(1024),
            streams: [stream.clone(), stream],
        }
    }

    /// Power on.
    pub fn reset(&mut self) {
        self.registers = [0; 0x40];
        self.voices = [Voice::default(); 8];
        self.set_on(false);
        self.engine.at = 0;
        for f in &mut self.engine.filters {
            f.rest(0.0);
        }
        self.analog.rest();
        self.made = 0;
        self.left.clear();
        self.right.clear();
        for s in &mut self.streams {
            s.reset();
        }
    }

    /// A voice register, read.
    #[must_use]
    pub fn register(&self, offset: usize) -> u8 {
        self.registers[offset & 0x3F]
    }

    /// A voice register, written.
    pub fn set_register(&mut self, offset: usize, data: u8) {
        let offset = offset & 0x3F;
        self.registers[offset] = data;
        let n = offset >> 2 & 7;
        let r = |at: usize| self.registers[n * 4 + at];
        let select = r(0x23);
        let (front, rear) = (r(3), r(2));
        self.voices[n] = Voice {
            counter: self.voices[n].counter,
            pitch: u32::from(r(0)) | u32::from(r(1)) << 8,
            wave: select & 7,
            // Bit 3 chooses a noise or the speech in place of a wave.
            volumes: if select & 8 != 0 {
                [0; 4]
            } else {
                [front >> 4, front & 15, select >> 4, rear >> 4]
            },
        };
    }

    /// The sound enable: it stops the voices and clears the engine's registers.
    pub fn set_on(&mut self, on: bool) {
        self.on = on;
        if !on {
            self.set_engine_fine(0);
            self.set_engine_coarse(0);
        }
    }

    /// The engine's enable (bit 0) and the low bits of its speed.
    pub fn set_engine_fine(&mut self, data: u8) {
        self.engine.fine = data & 62;
        self.engine.on = data & 1 != 0;
    }

    /// The high bits of the engine's speed, which choose its sound too.
    pub fn set_engine_coarse(&mut self, data: u8) {
        self.engine.coarse = data & 63;
    }

    /// Makes the samples up to number `until` since power on.
    pub fn run(&mut self, until: u64, io: &mut NamcoIo) {
        let Some(count) = until.checked_sub(self.made).filter(|&c| c > 0) else { return };
        self.made = until;
        let start = self.left.len();
        let end = start + count as usize;
        self.left.resize(end, 0);
        self.right.resize(end, 0);
        let (left, right) = (&mut self.left[start..], &mut self.right[start..]);
        // A wave's step at full volume is 1/1024, through a gain of 0.8, the front and the rear
        // speakers each by half.
        const WAVE: f32 = 0.8 / 1024.0 / 2.0 * 32767.0;
        if self.on {
            for v in &mut self.voices {
                let gain = |a: usize| f32::from(v.volumes[a] + v.volumes[a + 2]) * WAVE;
                let (gl, gr) = (gain(0), gain(1));
                if v.volumes == [0; 4] {
                    continue;
                }
                let wave = &self.waves[usize::from(v.wave) * 32..][..32];
                for (l, r) in left.iter_mut().zip(right.iter_mut()) {
                    let w = f32::from(wave[(v.counter >> 15 & 31) as usize]);
                    *l += (w * gl) as i16;
                    *r += (w * gr) as i16;
                    v.counter = v.counter.wrapping_add(v.pitch);
                }
            }
        }
        if self.engine.on {
            const ENGINE: f32 = 0.9 * 0.77 * 32767.0;
            let pace = self.engine.pace();
            for (l, r) in left.iter_mut().zip(right.iter_mut()) {
                let v = (self.engine.step(pace) * ENGINE) as i16;
                *l = l.saturating_add(v);
                *r = r.saturating_add(v);
            }
        }
        if !self.analog.awake && io.speech.silent() && io.noise.silent() {
            return;
        }
        self.analog.awake = true;
        const ANALOG: f32 = 0.9 * 0.5 * 32767.0;
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let v = self.analog.step(io.noise.sample(RATE), io.speech.sample(RATE));
            let v = (v * ANALOG) as i16;
            *l = l.saturating_add(v);
            *r = r.saturating_add(v);
        }
        if io.speech.silent() && io.noise.silent() && self.analog.quiet() {
            self.analog.rest();
        }
    }

    /// Mixes what was made.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        let [left, right] = &mut self.streams;
        left.push(self.left.drain(..));
        right.push(self.right.drain(..));
        mixer.mix_stream_sides(left, [1 << 16, 0]);
        mixer.mix_stream_sides(right, [0, 1 << 16]);
    }
}

forge_state::state_struct!(Sound {
    registers,
    voices,
    on,
    engine,
    analog,
    made,
    left,
    right,
    streams
} skip { waves });

#[cfg(test)]
mod tests {
    use super::*;

    fn loud(sound: &mut Sound, io: &mut NamcoIo) -> f64 {
        let from = sound.made;
        sound.run(from + 4800, io);
        let s: f64 = sound.left.drain(..).map(|v| f64::from(v) * f64::from(v)).sum();
        sound.right.clear();
        (s / 4800.0).sqrt()
    }

    #[test]
    fn a_voice_sounds_only_while_the_board_is_on() {
        let mut s = Sound::new(&[0, 15].repeat(128), &[0x95; 0x4000]);
        let mut io = NamcoIo::new(vec![0; 64]);
        s.set_register(0x09, 0x10);
        s.set_register(0x0B, 0xFF);
        assert_eq!(loud(&mut s, &mut io), 0.0);
        s.set_on(true);
        assert!(loud(&mut s, &mut io) > 500.0);
        s.set_register(0x2B, 8);
        assert_eq!(loud(&mut s, &mut io), 0.0);
    }

    #[test]
    fn the_engine_s_filters_pass_the_bands_of_their_parts() {
        let e = Engine::new(&[0; 0x4000]);
        // 28.7k and 390k with 10 nF: 150 Hz; 19.2k and 330k with 4.7 nF: 425 Hz.
        for (f, hz) in e.filters.iter().zip([150.0, 425.0]) {
            let gain = |hz: f64| {
                let mut f = *f;
                let mut top = 0f32;
                for i in 0..48_000 {
                    let t = f64::from(i) / f64::from(RATE);
                    let y = f.step((2.0 * std::f64::consts::PI * hz * t).sin() as f32);
                    if i > 24_000 {
                        top = top.max(y.abs());
                    }
                }
                top
            };
            assert!(gain(hz) > gain(hz / 2.0) && gain(hz) > gain(hz * 2.0));
        }
    }
}
