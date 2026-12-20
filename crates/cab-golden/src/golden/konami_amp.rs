//! The analog end of Konami's Scramble and Frogger sound boards (MAME `nl_konami.cpp`): each output
//! of the AY-3-8910s through 1 kilohm to two capacitors that the sound CPU switches in, then through
//! 5 kilohms to the amplifier that adds them up.

use forge_state::{StateIo, Stateful};

/// What a channel at full volume is at the board's output, in samples.
const CHANNEL: f32 = 48_000.0;
/// The resistance that charges the capacitors: the output's own and the series resistor, 1 kilohm
/// each, beside the 5 kilohms to the amplifier.
const SOURCE: f64 = 1.0 / (1.0 / 2_000.0 + 1.0 / 5_000.0);
/// One analog switch.
const SWITCH: f64 = 270.0;

/// The filters of two AY-3-8910s.
#[derive(Clone, Debug)]
pub struct KonamiAmp {
    /// Two bits a channel, the first for 0.22 and the second for 0.047 microfarads.
    caps: u16,
    charge: [f32; 6],
    /// For each setting, how far a capacitor goes in a sample and what the switch leaves of the
    /// rest.
    table: [(f32, f32); 4],
}

impl KonamiAmp {
    /// The filters for samples at `rate` a second.
    #[must_use]
    pub fn new(rate: f64) -> Self {
        let table = [0.0, 0.22e-6, 0.047e-6, 0.267e-6].map(|farads: f64| {
            if farads == 0.0 {
                return (1.0, 0.0);
            }
            let switch = if farads > 0.25e-6 { SWITCH / 2.0 } else { SWITCH };
            let time = (SOURCE + switch) * farads;
            ((1.0 - (-1.0 / (rate * time)).exp()) as f32, (switch / (SOURCE + switch)) as f32)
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

    /// One sample of up to six channels, each from 0 to 1.
    #[inline]
    pub fn mix(&mut self, levels: impl Iterator<Item = f32>) -> f32 {
        let mut sum = 0.0;
        for (i, (x, charge)) in levels.zip(&mut self.charge).enumerate() {
            let (step, rest) = self.table[usize::from(self.caps >> (2 * i) & 3)];
            let away = x - *charge;
            sum += *charge + away * rest + away * step * (1.0 - rest);
            *charge += away * step;
        }
        sum * CHANNEL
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
                .map(|n| amp.mix(std::iter::once(f32::from(u8::from(n / (period / 2) % 2 == 0)))))
                .skip(4_000)
                .collect();
            let mean = out.iter().sum::<f32>() / out.len() as f32;
            (out.iter().map(|x| (x - mean).powi(2)).sum::<f32>() / out.len() as f32).sqrt()
        };
        // The first chip's channel A with 0.22 microfarads.
        assert!((rms(0x000, 20) - CHANNEL / 2.0).abs() < 100.0);
        assert!(rms(0x040, 20) < rms(0x000, 20) * 0.5);
        assert!(rms(0x040, 2_000) > rms(0x000, 2_000) * 0.9);
        assert!(rms(0x080, 20) > rms(0x040, 20));
    }
}
