//! The analog end of Konami's Scramble and Frogger sound boards (MAME `nl_konami.cpp`): each output
//! of the AY-3-8910s through 1 kilohm to two capacitors that the sound CPU switches in, then through
//! 5 kilohms to the amplifier that adds them up.

use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;

/// What a channel at full volume is at the board's output, in samples.
const CHANNEL: f64 = 29_500.0;
/// Between the output and the capacitors, and between those and the amplifier.
const TO_CAPS: f64 = 1_000.0;
const TO_AMP: f64 = 5_000.0;
/// One analog switch.
const SWITCH: f64 = 270.0;
/// An AY-3-8910's output at full volume is this resistance to the supply, and `LOAD` is what a
/// kilohm is to it: from how three outputs tied together load each other in MAME 0.289.
const FULL: f64 = 1_000.0 / LOAD;
const LOAD: f64 = 0.307;

/// How a channel behaves at one volume with one setting of the switches.
#[derive(Clone, Copy, Debug, Default)]
struct Point {
    /// Where the capacitor goes, as a share of a full channel at the amplifier.
    target: f32,
    /// How much of the way it goes in a sample.
    step: f32,
    /// What the amplifier hears of the capacitor, and not of the output directly.
    held: f32,
}

/// The filters of two AY-3-8910s.
#[derive(Clone, Debug)]
pub struct KonamiAmp {
    /// Two bits a channel, the first for 0.22 and the second for 0.047 microfarads.
    caps: u16,
    charge: [f32; 6],
    table: [[Point; 16]; 4],
}

impl KonamiAmp {
    /// The filters for samples at `rate` a second.
    #[must_use]
    pub fn new(rate: f64) -> Self {
        let mut ay = Ym2149::ay38910();
        ay.write(7, 0x3F);
        let full = TO_AMP / (FULL + TO_CAPS + TO_AMP);
        let table = [0.0, 0.22e-6, 0.047e-6, 0.267e-6].map(|farads: f64| {
            std::array::from_fn(|volume| {
                ay.write(8, volume as u8);
                let level = f64::from(ay.channel_output(0));
                let into = if level == 0.0 {
                    0.0
                } else {
                    1.0 / (FULL * (1.0 + LOAD * (1.0 - level)) / level + TO_CAPS)
                };
                let out = 1.0 / TO_AMP;
                let target = into / (into + out) / full;
                if farads == 0.0 {
                    return Point { target: target as f32, step: 1.0, held: 0.0 };
                }
                let switch = if farads > 0.25e-6 { SWITCH / 2.0 } else { SWITCH };
                let time = (switch + 1.0 / (into + out)) * farads;
                Point {
                    target: target as f32,
                    step: (1.0 - (-1.0 / (rate * time)).exp()) as f32,
                    held: (1.0 / switch / (into + out + 1.0 / switch)) as f32,
                }
            })
        });
        Self { caps: 0, charge: [0.0; 6], table }
    }

    /// The sound CPU's write that sets the filters by its address.
    pub fn write(&mut self, address: u16) {
        // The first chip's channels are in bits 6 to 11.
        self.caps = (address >> 6) & 0x3F | (address & 0x3F) << 6;
    }

    /// Empties the capacitors.
    pub fn reset(&mut self) {
        self.caps = 0;
        self.charge = [0.0; 6];
    }

    /// One sample of one or two chips, each channel by its present volume, 0 to 15.
    #[inline]
    pub fn mix(&mut self, volumes: impl Iterator<Item = u8>) -> f32 {
        let mut sum = 0.0;
        for (i, (volume, charge)) in volumes.zip(&mut self.charge).enumerate() {
            let p = self.table[usize::from(self.caps >> (2 * i) & 3)][usize::from(volume & 15)];
            *charge += (p.target - *charge) * p.step;
            sum += p.target + (*charge - p.target) * p.held;
        }
        sum * CHANNEL as f32
    }
}

impl Stateful for KonamiAmp {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KAMP", 1, |io, _| {
            self.caps.state(io);
            for c in &mut self.charge {
                c.state(io);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_capacitor_takes_the_top_of_a_channel_and_leaves_its_level() {
        let rms = |address: u16, period: usize| {
            let mut amp = KonamiAmp::new(44_100.0);
            amp.write(address);
            let out: Vec<f32> = (0..8_000)
                .map(|n| {
                    amp.mix(std::iter::once(15 * u8::from((n / (period / 2)).is_multiple_of(2))))
                })
                .skip(4_000)
                .collect();
            let mean = out.iter().sum::<f32>() / out.len() as f32;
            (out.iter().map(|x| (x - mean).powi(2)).sum::<f32>() / out.len() as f32).sqrt()
        };
        // The first chip's channel A with 0.22 microfarads.
        assert!((rms(0x000, 20) - CHANNEL as f32 / 2.0).abs() < 100.0);
        assert!(rms(0x040, 20) < rms(0x000, 20) * 0.5);
        assert!(rms(0x040, 2_000) > rms(0x000, 2_000) * 0.9);
        assert!(rms(0x080, 20) > rms(0x040, 20));
    }
}
