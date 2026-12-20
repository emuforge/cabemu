//! A chip's samples at the chip's own rate, resampled without a seam between frames.
//!
//! [`AudioMixer::mix_resampled_mono`] stretches each frame's samples to the frame's length, so a
//! chip whose frames alternate between two lengths moves by up to a sample at each frame's edge.
//! A [`Stream`] keeps its place between two output samples from one frame to the next instead, so
//! a steady tone stays steady.

use forge_state::{StateIo, Stateful};

use crate::audio::{AudioMixer, HALF_TAPS, MAX_TAPS, PHASES, kernel};

/// One mono source with its own sample rate.
#[derive(Clone, Debug)]
pub struct Stream {
    src_hz: u64,
    dst_hz: u64,
    taps: usize,
    kernel: Vec<i32>,
    /// Samples not used up yet, the filter's history first.
    buf: Vec<i16>,
    /// The next output sample's place after `buf`'s start, in `1 / dst_hz` source samples.
    pos: u64,
}

impl Stream {
    /// A source of `src_hz` samples a second for a mixer of `dst_hz`. It starts silent, and lags
    /// by half the filter.
    #[must_use]
    pub fn new(src_hz: u64, dst_hz: u32) -> Self {
        let (src_hz, dst_hz) = (src_hz.max(1), u64::from(dst_hz.max(1)));
        let ratio = (dst_hz as f64 / src_hz as f64).min(1.0);
        let taps = (((HALF_TAPS as f64 / ratio).ceil() as usize) * 2).min(MAX_TAPS);
        Self {
            src_hz,
            dst_hz,
            taps,
            kernel: kernel(0.5 * ratio * 0.92, taps),
            buf: vec![0; taps],
            pos: 0,
        }
    }

    /// The source's rate in Hz.
    #[must_use]
    pub const fn rate(&self) -> u64 {
        self.src_hz
    }

    /// Forgets every sample.
    pub fn reset(&mut self) {
        self.buf.clear();
        self.buf.resize(self.taps, 0);
        self.pos = 0;
    }

    /// Adds the source's next samples.
    pub fn push(&mut self, samples: impl IntoIterator<Item = i16>) {
        self.buf.extend(samples);
    }

    /// Holds the last sample where the source is short of `need` samples; it lags by that much
    /// from then on.
    fn hold_until(&mut self, need: usize) {
        if self.buf.len() < need {
            let hold = self.buf.last().copied().unwrap_or(0);
            self.buf.resize(need, hold);
        }
    }

    /// Drops the time of `frames` output samples, whether they were made or not.
    pub fn skip(&mut self, frames: usize) {
        self.pos += self.src_hz * frames as u64;
        let used = (self.pos / self.dst_hz) as usize;
        self.hold_until(used + self.taps);
        self.buf.drain(..used);
        self.pos -= used as u64 * self.dst_hz;
    }

    /// Adds the next `out.len() / 2` output samples to both sides of `out`, at `gain_q16`.
    fn mix_into(&mut self, out: &mut [i32], gain_q16: i32) {
        self.mix_sides(out, [gain_q16; 2]);
    }

    /// As [`Self::mix_into`], with a gain for each side.
    fn mix_sides(&mut self, out: &mut [i32], gain_q16: [i32; 2]) {
        let frames = out.len() / 2;
        let last = (self.pos + self.src_hz * (frames as u64).saturating_sub(1)) / self.dst_hz;
        self.hold_until(last as usize + self.taps);
        if gain_q16 != [0; 2] && self.buf.iter().any(|&s| s != 0) {
            let mut pos = self.pos;
            for pair in out.as_chunks_mut::<2>().0 {
                let base = (pos / self.dst_hz) as usize;
                let phase = ((pos % self.dst_hz) * PHASES as u64 / self.dst_hz) as usize;
                let k = &self.kernel[phase * self.taps..(phase + 1) * self.taps];
                let window = &self.buf[base..base + self.taps];
                let mut sum = 0i32;
                for (&c, &s) in k.iter().zip(window) {
                    sum = sum.wrapping_add(c.wrapping_mul(i32::from(s)));
                }
                for (side, gain) in pair.iter_mut().zip(gain_q16) {
                    let v = ((i64::from(sum >> 15) * i64::from(gain)) >> 16) as i32;
                    *side = side.saturating_add(v);
                }
                pos += self.src_hz;
            }
        }
        self.skip(frames);
    }
}

impl Stateful for Stream {
    fn state(&mut self, io: &mut StateIo) {
        self.buf.state(io);
        self.pos.state(io);
    }
}

impl AudioMixer {
    /// Mixes the frame's part of `stream` into both sides at `gain_q16` (`65536` = unity).
    pub fn mix_stream(&mut self, stream: &mut Stream, gain_q16: i32) {
        stream.mix_into(self.accum_mut(), gain_q16);
    }

    /// Mixes the frame's part of a left and a right stream, each into its side, at `gain_q16`.
    pub fn mix_stereo_streams(&mut self, sides: &mut [Stream; 2], gain_q16: i32) {
        sides[0].mix_sides(self.accum_mut(), [gain_q16, 0]);
        sides[1].mix_sides(self.accum_mut(), [0, gain_q16]);
    }

    /// As [`Self::mix_stream`], with a gain for the left and one for the right side.
    pub fn mix_stream_sides(&mut self, stream: &mut Stream, gain_q16: [i32; 2]) {
        stream.mix_sides(self.accum_mut(), gain_q16);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tone through `mix`, frame after frame, with frame lengths that alternate: how far it is
    /// from a steady tone (the residue's RMS over the tone's).
    fn unsteadiness(mut mix: impl FnMut(&mut AudioMixer, &[i16])) -> f64 {
        let (src_hz, hz) = (51_250.0, 2_000.0);
        let mut mixer = AudioMixer::new(44_100);
        let (mut made, mut heard, mut out) = (0usize, 0usize, Vec::new());
        for k in 1..=60 {
            let until = (f64::from(k) * src_hz / 59.94) as usize;
            let src: Vec<i16> = (made..until)
                .map(|i| ((i as f64 * hz / src_hz * std::f64::consts::TAU).sin() * 16_000.0) as i16)
                .collect();
            made = until;
            let to = (f64::from(k) * 44_100.0 / 59.94) as usize;
            mixer.begin_frame(to - heard);
            heard = to;
            mix(&mut mixer, &src);
            out.extend(mixer.finish_frame(false).iter().step_by(2).map(|&s| f64::from(s)));
        }
        let out = &out[4_000..];
        let w = hz / 44_100.0 * std::f64::consts::TAU;
        let (mut s, mut c) = (0.0, 0.0);
        for (i, &v) in out.iter().enumerate() {
            s += v * (i as f64 * w).sin();
            c += v * (i as f64 * w).cos();
        }
        let n = out.len() as f64 / 2.0;
        let (s, c) = (s / n, c / n);
        let residue: f64 = out
            .iter()
            .enumerate()
            .map(|(i, &v)| (v - s * (i as f64 * w).sin() - c * (i as f64 * w).cos()).powi(2))
            .sum();
        (residue / (n * (s * s + c * c))).sqrt()
    }

    #[test]
    fn a_tone_has_no_seam_between_frames() {
        let mut stream = Stream::new(51_250, 44_100);
        let steady = unsteadiness(|m, src| {
            stream.push(src.iter().copied());
            m.mix_stream(&mut stream, 65_536);
        });
        let stretched = unsteadiness(|m, src| m.mix_resampled_mono(src, 256));
        println!("stream {steady:.5}, stretched frames {stretched:.5}");
        assert!(steady < 0.01, "{steady}");
        assert!(steady < stretched, "{steady} {stretched}");
    }

    #[test]
    fn a_loaded_stream_goes_on_as_the_saved_one_does() {
        let mut a = Stream::new(62_500, 44_100);
        a.push((0..1_100).map(|i| (i * 37 % 4_000) as i16));
        let mut mixer = AudioMixer::new(44_100);
        mixer.begin_frame(735);
        mixer.mix_stream(&mut a, 65_536);
        let mut saver = StateIo::save();
        a.state(&mut saver);
        let mut b = Stream::new(62_500, 44_100);
        b.state(&mut StateIo::load(saver.into_bytes()));
        let next = |s: &mut Stream| {
            let mut m = AudioMixer::new(44_100);
            s.push((0..1_040).map(|i| (i * 91 % 3_000) as i16));
            m.begin_frame(736);
            m.mix_stream(s, 40_000);
            m.finish_frame(false).to_vec()
        };
        assert_eq!(next(&mut a), next(&mut b));
    }

    #[test]
    fn a_stereo_pair_keeps_its_sides() {
        let mut sides = [Stream::new(44_100, 44_100), Stream::new(44_100, 44_100)];
        sides[0].push([1000; 200]);
        sides[1].push([-500; 200]);
        let mut mixer = AudioMixer::new(44_100);
        mixer.begin_frame(100);
        mixer.mix_stereo_streams(&mut sides, 65_536);
        let out = mixer.finish_frame(false);
        assert!(out[120].abs_diff(1000) <= 1 && out[121].abs_diff(-500) <= 1);
    }
}
