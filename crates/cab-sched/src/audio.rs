//! Multi-chip stereo audio mixer, linear resampler, and optional zero-cost-when-off
//! arcade cabinet low-pass filter.

use forge_state::{StateIo, Stateful};

/// Standard output PCM sample rate in Hz across cabemu board drivers.
pub const DEFAULT_SAMPLE_RATE: u32 = 44_100;

/// Pre-allocated multi-chip stereo audio mixer with optional arcade low-pass filter.
#[derive(Clone, Debug)]
pub struct AudioMixer {
    sample_rate: u32,
    accum: Vec<i32>,
    out: Vec<i16>,
    lp_state: [i32; 2],
}

impl Default for AudioMixer {
    fn default() -> Self {
        Self::new(DEFAULT_SAMPLE_RATE)
    }
}

impl AudioMixer {
    /// Creates a new stereo [`AudioMixer`] targeting `sample_rate` Hz.
    #[must_use]
    pub fn new(sample_rate: u32) -> Self {
        let cap = (sample_rate as usize / 30).max(1024) * 2;
        Self {
            sample_rate: sample_rate.max(8_000),
            accum: Vec::with_capacity(cap),
            out: Vec::with_capacity(cap),
            lp_state: [0; 2],
        }
    }

    /// Output sample rate in Hz.
    #[inline]
    #[must_use]
    pub const fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Resets filter memory and clears accumulated samples.
    pub fn reset(&mut self) {
        self.accum.clear();
        self.out.clear();
        self.lp_state = [0; 2];
    }

    /// Prepares the accumulation buffer for `stereo_frames` output sample pairs (zero allocations once warmed up).
    pub fn begin_frame(&mut self, stereo_frames: usize) {
        let len = stereo_frames * 2;
        self.accum.clear();
        self.accum.resize(len, 0);
    }

    /// Mixes a mono slice at the mixer's native sample rate into both channels with `gain_q8` (`256` = unity).
    pub fn mix_mono(&mut self, mono: &[i16], gain_q8: i32) {
        let frames = (self.accum.len() / 2).min(mono.len());
        for (i, &s) in mono.iter().take(frames).enumerate() {
            let scaled = (i32::from(s) * gain_q8) >> 8;
            self.accum[i * 2] = self.accum[i * 2].saturating_add(scaled);
            self.accum[i * 2 + 1] = self.accum[i * 2 + 1].saturating_add(scaled);
        }
    }

    /// Mixes an interleaved stereo slice at the mixer's native sample rate with `gain_q8` (`256` = unity).
    pub fn mix_stereo(&mut self, stereo: &[i16], gain_q8: i32) {
        let len = self.accum.len().min(stereo.len());
        for (dst, &src) in self.accum.iter_mut().zip(stereo.iter()).take(len) {
            *dst = dst.saturating_add((i32::from(src) * gain_q8) >> 8);
        }
    }

    /// Linearly resamples a mono source buffer into the current frame's stereo accumulation buffer.
    pub fn mix_resampled_mono(&mut self, src: &[i16], gain_q8: i32) {
        let dst_frames = self.accum.len() / 2;
        if src.is_empty() || dst_frames == 0 {
            return;
        }
        if src.len() == dst_frames {
            self.mix_mono(src, gain_q8);
            return;
        }
        let max_idx = src.len() - 1;
        let step_q16 = ((src.len() as u64) << 16) / (dst_frames as u64);
        let mut pos_q16 = 0u64;
        for i in 0..dst_frames {
            let idx = (pos_q16 >> 16) as usize;
            let frac = (pos_q16 & 0xFFFF) as i64;
            let s0 = i64::from(src[idx.min(max_idx)]);
            let s1 = i64::from(src[(idx + 1).min(max_idx)]);
            let interp = s0 + (((s1 - s0) * frac) >> 16);
            let scaled = ((interp * i64::from(gain_q8)) >> 8)
                .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
            self.accum[i * 2] = self.accum[i * 2].saturating_add(scaled);
            self.accum[i * 2 + 1] = self.accum[i * 2 + 1].saturating_add(scaled);
            pos_q16 += step_q16;
        }
    }

    /// Linearly resamples an interleaved stereo source buffer into the current frame.
    pub fn mix_resampled_stereo(&mut self, src: &[i16], gain_q8: i32) {
        let dst_frames = self.accum.len() / 2;
        let src_frames = src.len() / 2;
        if src_frames == 0 || dst_frames == 0 {
            return;
        }
        if src_frames == dst_frames {
            self.mix_stereo(src, gain_q8);
            return;
        }
        let max_idx = src_frames - 1;
        let step_q16 = ((src_frames as u64) << 16) / (dst_frames as u64);
        let mut pos_q16 = 0u64;
        for i in 0..dst_frames {
            let idx = (pos_q16 >> 16) as usize;
            let frac = (pos_q16 & 0xFFFF) as i64;
            let i0 = idx.min(max_idx) * 2;
            let i1 = (idx + 1).min(max_idx) * 2;
            let l0 = i64::from(src[i0]);
            let l1 = i64::from(src[i1]);
            let r0 = i64::from(src[i0 + 1]);
            let r1 = i64::from(src[i1 + 1]);
            let l = l0 + (((l1 - l0) * frac) >> 16);
            let r = r0 + (((r1 - r0) * frac) >> 16);
            let sl = ((l * i64::from(gain_q8)) >> 8).clamp(i64::from(i32::MIN), i64::from(i32::MAX))
                as i32;
            let sr = ((r * i64::from(gain_q8)) >> 8).clamp(i64::from(i32::MIN), i64::from(i32::MAX))
                as i32;
            self.accum[i * 2] = self.accum[i * 2].saturating_add(sl);
            self.accum[i * 2 + 1] = self.accum[i * 2 + 1].saturating_add(sr);
            pos_q16 += step_q16;
        }
    }

    /// Clamps accumulated samples into `i16` stereo output, optionally applying the
    /// single-pole arcade cabinet low-pass filter (`~7.5 kHz` at `44.1 kHz`).
    ///
    /// When `lowpass_enabled` is `false`, the filter is completely bypassed with zero work.
    pub fn finish_frame(&mut self, lowpass_enabled: bool) -> &[i16] {
        self.out.clear();
        self.out.reserve(self.accum.len());
        if !lowpass_enabled {
            for &s in &self.accum {
                self.out.push(s.clamp(-32768, 32767) as i16);
            }
        } else {
            let mut l = self.lp_state[0];
            let mut r = self.lp_state[1];
            for pair in self.accum.as_chunks::<2>().0 {
                let raw_l = pair[0].clamp(-32768, 32767);
                let raw_r = pair[1].clamp(-32768, 32767);
                // Warm arcade cabinet single-pole IIR low-pass (~7.5 kHz rolloff at 44.1 kHz).
                l = (raw_l * 141 + l * 115) >> 8;
                r = (raw_r * 141 + r * 115) >> 8;
                self.out.push(l.clamp(-32768, 32767) as i16);
                self.out.push(r.clamp(-32768, 32767) as i16);
            }
            self.lp_state = [l, r];
        }
        &self.out
    }

    /// Returns the last finalized stereo `i16` PCM buffer.
    #[inline]
    #[must_use]
    pub fn samples(&self) -> &[i16] {
        &self.out
    }

    /// Applies the arcade cabinet low-pass filter in-place to an external stereo buffer
    /// (used when a board driver generates PCM directly). Zero work when disabled.
    pub fn apply_lowpass_into(lp_state: &mut [i32; 2], src: &[i16], dst: &mut Vec<i16>) {
        dst.clear();
        dst.reserve(src.len());
        let mut l = lp_state[0];
        let mut r = lp_state[1];
        for pair in src.as_chunks::<2>().0 {
            l = (i32::from(pair[0]) * 141 + l * 115) >> 8;
            r = (i32::from(pair[1]) * 141 + r * 115) >> 8;
            dst.push(l.clamp(-32768, 32767) as i16);
            dst.push(r.clamp(-32768, 32767) as i16);
        }
        *lp_state = [l, r];
    }
}

impl Stateful for AudioMixer {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"AMIX", 1, |io, _| {
            self.sample_rate.state(io);
            self.lp_state.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixer_mixes_and_clamps_without_lowpass_and_smooths_with_lowpass() {
        let mut mixer = AudioMixer::new(44_100);
        mixer.begin_frame(4);
        mixer.mix_mono(&[10_000, -10_000, 10_000, -10_000], 256);
        let dry = mixer.finish_frame(false).to_vec();
        assert_eq!(dry, vec![10_000, 10_000, -10_000, -10_000, 10_000, 10_000, -10_000, -10_000]);

        mixer.reset();
        mixer.begin_frame(4);
        mixer.mix_mono(&[10_000, -10_000, 10_000, -10_000], 256);
        let wet = mixer.finish_frame(true);
        // High-frequency Nyquist alternation is attenuated by the low-pass filter.
        assert!(wet[0].abs() < 10_000);
        assert!(wet[2].abs() < 10_000);
    }

    #[test]
    fn resampler_handles_full_scale_i16_swings_without_overflow() {
        let mut mixer = AudioMixer::new(44_100);
        mixer.begin_frame(7);
        mixer.mix_resampled_mono(&[i16::MIN, i16::MAX, i16::MIN], 256);
        let mono_out = mixer.finish_frame(false).to_vec();
        assert_eq!(mono_out.len(), 14);

        mixer.begin_frame(7);
        mixer.mix_resampled_stereo(
            &[i16::MIN, i16::MAX, i16::MAX, i16::MIN, i16::MIN, i16::MAX],
            256,
        );
        let stereo_out = mixer.finish_frame(false);
        assert_eq!(stereo_out.len(), 14);
    }
}
