//! Multi-chip stereo audio mixer, band-limited resampler, and optional zero-cost-when-off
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
    /// Resampled sources in the order the frame mixes them, and the next one's index.
    slots: Vec<Slot>,
    slot: usize,
    /// A stereo source's two sides added together.
    sum: Vec<i16>,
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
            slots: Vec::new(),
            slot: 0,
            sum: Vec::new(),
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
        self.slots.clear();
        self.slot = 0;
    }

    /// Prepares the accumulation buffer for `stereo_frames` output sample pairs (zero allocations once warmed up).
    pub fn begin_frame(&mut self, stereo_frames: usize) {
        self.slot = 0;
        let len = stereo_frames * 2;
        self.accum.clear();
        self.accum.resize(len, 0);
    }

    /// The frame's accumulator, left and right in turn.
    pub(crate) fn accum_mut(&mut self) -> &mut [i32] {
        &mut self.accum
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

    /// Resamples a mono source buffer into the current frame's stereo accumulation buffer
    /// (band-limited: [`Self::mix_band_limited`]); one of the frame's own length is added as is.
    pub fn mix_resampled_mono(&mut self, src: &[i16], gain_q8: i32) {
        if src.len() == self.accum.len() / 2 {
            self.slot += 1;
            self.mix_mono(src, gain_q8);
            return;
        }
        self.mix_band_limited(src, 1, gain_q8);
    }

    /// Resamples an interleaved stereo source buffer into the current frame (band-limited:
    /// [`Self::mix_band_limited`]); one of the frame's own length is added as is.
    pub fn mix_resampled_stereo(&mut self, src: &[i16], gain_q8: i32) {
        if src.len() == self.accum.len() {
            self.slot += 1;
            self.mix_stereo(src, gain_q8);
            return;
        }
        self.mix_band_limited(src, 2, gain_q8);
    }

    /// Resamples an interleaved stereo source for a board with one speaker: both of its sides are
    /// added, each at `gain_q8`, and go to left and right alike.
    pub fn mix_resampled_sum(&mut self, src: &[i16], gain_q8: i32) {
        let mut sum = std::mem::take(&mut self.sum);
        sum.clear();
        sum.extend(src.as_chunks::<2>().0.iter().map(|s| s[0].saturating_add(s[1])));
        self.mix_resampled_mono(&sum, gain_q8);
        self.sum = sum;
    }

    /// Resamples `src` (`channels` interleaved, 1 or 2) into the frame's stereo accumulation
    /// buffer with a band-limited windowed-sinc filter, so content above the output's Nyquist
    /// frequency is removed rather than folded down (aliasing makes linear interpolation of a
    /// 55-62 kHz FM chip bright). The source's last samples are kept for the next frame, per
    /// call in the frame's order; the output lags the source by half the filter's taps. The
    /// filter spans `TAPS` output samples whatever the ratio, so a chip far above the output rate
    /// keeps a narrow transition band and its audible top end.
    fn mix_band_limited(&mut self, src: &[i16], channels: usize, gain_q8: i32) {
        let dst_frames = self.accum.len() / 2;
        let src_frames = src.len() / channels;
        let slot_idx = self.slot;
        self.slot += 1;
        if src_frames == 0 || dst_frames == 0 {
            return;
        }
        if self.slots.len() <= slot_idx {
            self.slots.resize_with(slot_idx + 1, Slot::default);
        }
        let slot = &mut self.slots[slot_idx];
        // Cutoff in cycles per source sample: below the lower of the two Nyquist frequencies.
        let ratio = dst_frames as f64 / src_frames as f64;
        let cutoff_milli = ((0.5 * ratio.min(1.0) * 0.92) * 1000.0) as u32;
        let taps = (((HALF_TAPS as f64 / ratio.min(1.0)).ceil() as usize) * 2).min(MAX_TAPS);
        if slot.channels != channels {
            *slot = Slot { channels, ..Slot::default() };
        }
        if slot.taps != taps {
            // A source whose length moves the ratio keeps its last samples (zeros before them).
            let keep = slot.hist.len().min(taps * 2);
            let mut hist = vec![0; taps * 2 - keep];
            hist.extend_from_slice(&slot.hist[slot.hist.len() - keep..]);
            slot.hist = hist;
            slot.taps = taps;
            slot.kernel.clear();
        }
        if slot.cutoff_milli != cutoff_milli || slot.kernel.is_empty() {
            slot.cutoff_milli = cutoff_milli;
            slot.kernel = kernel(f64::from(cutoff_milli) / 1000.0, taps);
        }
        // Fast path: if both filter history and incoming audio are silent, output is zero.
        if slot.hist.iter().all(|&x| x == 0) && src.iter().all(|&x| x == 0) {
            return;
        }
        // History (`taps` frames) followed by this frame's source, stored planar so the
        // inner FIR dot product operates on contiguous slices without per-tap bounds checks.
        let mut buf = std::mem::take(&mut slot.buf);
        buf.clear();
        let total = taps + src_frames;
        let step_q16 = ((src_frames as u64) << 16) / (dst_frames as u64);
        let gain = i64::from(gain_q8);
        let mut pos_q16 = 0u64;

        if channels == 1 {
            buf.reserve(total);
            for pair in slot.hist.as_chunks::<2>().0 {
                buf.push(pair[0]);
            }
            for &s in &src[..src_frames] {
                buf.push(i32::from(s));
            }
            for pair in self.accum.as_chunks_mut::<2>().0 {
                let base = (pos_q16 >> 16) as usize;
                let phase = ((pos_q16 & 0xFFFF) as usize * PHASES) >> 16;
                let k = &slot.kernel[phase * taps..(phase + 1) * taps];
                let win = &buf[base + 1..base + 1 + taps];
                let mut l = 0i64;
                for (&c, &s) in k.iter().zip(win.iter()) {
                    l += i64::from(s) * i64::from(c);
                }
                let sl = (((l >> 15) * gain) >> 8).clamp(i64::from(i32::MIN), i64::from(i32::MAX))
                    as i32;
                pair[0] = pair[0].saturating_add(sl);
                pair[1] = pair[1].saturating_add(sl);
                pos_q16 += step_q16;
            }
            slot.hist.clear();
            for &s in &buf[total - taps..] {
                slot.hist.push(s);
                slot.hist.push(s);
            }
        } else {
            buf.resize(total * 2, 0);
            let (buf_l, buf_r) = buf.split_at_mut(total);
            for (i, pair) in slot.hist.as_chunks::<2>().0.iter().enumerate() {
                buf_l[i] = pair[0];
                buf_r[i] = pair[1];
            }
            for (i, pair) in src.as_chunks::<2>().0.iter().take(src_frames).enumerate() {
                buf_l[taps + i] = i32::from(pair[0]);
                buf_r[taps + i] = i32::from(pair[1]);
            }
            for pair in self.accum.as_chunks_mut::<2>().0 {
                let base = (pos_q16 >> 16) as usize;
                let phase = ((pos_q16 & 0xFFFF) as usize * PHASES) >> 16;
                let k = &slot.kernel[phase * taps..(phase + 1) * taps];
                let win_l = &buf_l[base + 1..base + 1 + taps];
                let win_r = &buf_r[base + 1..base + 1 + taps];
                let mut l = 0i64;
                let mut r = 0i64;
                for ((&c, &sl_s), &sr_s) in k.iter().zip(win_l.iter()).zip(win_r.iter()) {
                    let kc = i64::from(c);
                    l += i64::from(sl_s) * kc;
                    r += i64::from(sr_s) * kc;
                }
                let sl = (((l >> 15) * gain) >> 8).clamp(i64::from(i32::MIN), i64::from(i32::MAX))
                    as i32;
                let sr = (((r >> 15) * gain) >> 8).clamp(i64::from(i32::MIN), i64::from(i32::MAX))
                    as i32;
                pair[0] = pair[0].saturating_add(sl);
                pair[1] = pair[1].saturating_add(sr);
                pos_q16 += step_q16;
            }
            slot.hist.clear();
            for (&sl_s, &sr_s) in buf_l[total - taps..].iter().zip(buf_r[total - taps..].iter()) {
                slot.hist.push(sl_s);
                slot.hist.push(sr_s);
            }
        }
        slot.buf = buf;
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

/// Output samples the resampling filter spans, the most taps it may have, and the fractional
/// positions its table holds.
const TAPS: usize = 16;
pub(crate) const HALF_TAPS: usize = TAPS / 2;
pub(crate) const MAX_TAPS: usize = 1024;
pub(crate) const PHASES: usize = 64;

/// One resampled source's state: its last frames and its filter.
#[derive(Clone, Debug, Default)]
struct Slot {
    channels: usize,
    taps: usize,
    cutoff_milli: u32,
    kernel: Vec<i32>,
    hist: Vec<i32>,
    buf: Vec<i32>,
}

/// A Blackman-windowed sinc low-pass at `cutoff` cycles per source sample, `PHASES` rows of
/// `taps` Q15 taps (each row sums to 1.0); row `p` interpolates `p / PHASES` of a sample on.
pub(crate) fn kernel(cutoff: f64, taps: usize) -> Vec<i32> {
    let half = (taps / 2) as f64;
    let mut out = Vec::with_capacity(PHASES * taps);
    for p in 0..PHASES {
        let frac = p as f64 / PHASES as f64;
        let row: Vec<f64> = (0..taps)
            .map(|t| {
                let d = t as f64 - (half - 1.0) - frac;
                let x = 2.0 * cutoff * d;
                let sinc = if x.abs() < 1e-9 {
                    1.0
                } else {
                    (std::f64::consts::PI * x).sin() / (std::f64::consts::PI * x)
                };
                let w = (d / half).clamp(-1.0, 1.0);
                let n = 0.5 + 0.5 * w;
                let blackman = 0.42 - 0.5 * (2.0 * std::f64::consts::PI * n).cos()
                    + 0.08 * (4.0 * std::f64::consts::PI * n).cos();
                sinc * blackman
            })
            .collect();
        let sum: f64 = row.iter().sum();
        out.extend(row.iter().map(|v| (v / sum * 32768.0).round() as i32));
    }
    out
}
impl Stateful for Slot {
    fn state(&mut self, io: &mut StateIo) {
        self.channels.state(io);
        self.cutoff_milli.state(io);
        self.hist.state(io);
        if io.loading() {
            // The history is `taps` stereo frames; the filter is rebuilt on the next frame.
            self.taps = self.hist.len() / 2;
            self.cutoff_milli = u32::MAX;
            self.kernel.clear();
        }
    }
}

impl Stateful for AudioMixer {
    fn state(&mut self, io: &mut StateIo) {
        // Version 2 keeps the resampled sources' last samples, so a loaded state sounds the same.
        io.section(*b"AMIX", 2, |io, version| {
            self.sample_rate.state(io);
            self.lp_state.state(io);
            if version >= 2 {
                self.slots.state(io);
            } else if io.loading() {
                self.slots.clear();
            }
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
    fn resampler_removes_what_the_output_rate_cannot_carry() {
        // 31 kHz at a 62.5 kHz source: above 22.05 kHz, so it must not fold into the output.
        let src: Vec<i16> = (0..2080).map(|i| if i % 4 < 2 { 16_000 } else { -16_000 }).collect();
        let mut mixer = AudioMixer::new(44_100);
        let mut peak = 0;
        for _ in 0..4 {
            mixer.begin_frame(735);
            mixer.mix_resampled_stereo(&src, 256);
            peak = mixer.finish_frame(false).iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        }
        assert!(peak < 1_600, "peak {peak}");

        // 1 kHz passes.
        let tone: Vec<i16> = (0..1040)
            .flat_map(|i| {
                let v = (f64::from(i) * 2.0 * std::f64::consts::PI * 1000.0 / 62_500.0).sin();
                let s = (v * 16_000.0) as i16;
                [s, s]
            })
            .collect();
        for _ in 0..4 {
            mixer.begin_frame(735);
            mixer.mix_resampled_stereo(&tone, 256);
            peak = mixer.finish_frame(false).iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        }
        assert!(peak > 15_000, "peak {peak}");
    }

    #[test]
    fn one_speaker_gets_both_sides_of_a_stereo_source() {
        let mut mixer = AudioMixer::new(44_100);
        mixer.begin_frame(2);
        mixer.mix_resampled_sum(&[100, 20, -300, 40], 512);
        assert_eq!(mixer.finish_frame(false), [240, 240, -520, -520]);
    }

    #[test]
    fn a_loaded_state_resamples_as_the_saved_one_does() {
        let src: Vec<i16> = (0..2080).map(|i| ((i * 37) % 4000) as i16 - 2000).collect();
        let mut mixer = AudioMixer::new(44_100);
        mixer.begin_frame(735);
        mixer.mix_resampled_stereo(&src, 256);
        mixer.finish_frame(false);
        let mut saver = StateIo::save();
        mixer.state(&mut saver);
        let snap = saver.into_bytes();

        mixer.begin_frame(735);
        mixer.mix_resampled_stereo(&src, 256);
        let first = mixer.finish_frame(false).to_vec();

        let mut loaded = AudioMixer::new(44_100);
        let mut loader = StateIo::load(snap);
        loaded.state(&mut loader);
        assert!(loader.failed().is_none());
        loaded.begin_frame(735);
        loaded.mix_resampled_stereo(&src, 256);
        assert_eq!(loaded.finish_frame(false), first.as_slice());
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
