//! Mix levels written as MAME's routes.
//!
//! A board's levels come from the `add_route` lines of its MAME 0.289 driver. Each sound core has a full
//! scale of its own, so the same route needs another gain here: [`route`] takes the route and the core's
//! scale. The scales were measured on MAME as it runs: one voice at its full level, or a game's own sound
//! with the RAM in step.

/// The mixer's gain (`256` = unity) for a route of MAME's into a core of `scale`.
///
/// A speaker that takes both sides of a stereo chip adds them: use
/// [`AudioMixer::mix_resampled_sum`](crate::AudioMixer::mix_resampled_sum).
#[must_use]
pub const fn route(gain: f64, scale: f64) -> i32 {
    (gain * scale * 256.0 + 0.5) as i32
}

/// A sample at a board's level, at half its size so that two loud halves of a chip keep their peaks in 16 bits.
/// Mix it at [`DOUBLE`].
#[must_use]
pub const fn half(sample: i32) -> i16 {
    let v = sample >> 1;
    if v > 32_767 {
        32_767
    } else if v < -32_768 {
        -32_768
    } else {
        v as i16
    }
}

/// The gain that brings [`half`] back.
pub const DOUBLE: i32 = 512;

/// `forge-ym2151`.
pub const YM2151: f64 = 4.0;
/// `forge-oki6295`.
pub const MSM6295: f64 = 4.0;
/// `forge-opl`: YM3526, YM3812 and Y8950's FM.
pub const OPL: f64 = 1.0;
/// `forge-opl` as a YMF262.
pub const YMF262: f64 = 2.0;
/// The FM half of `forge-ym2203`.
pub const YM2203_FM: f64 = 2.0;
/// The SSG half of `forge-ym2203`.
pub const YM2203_SSG: f64 = 4.6;
/// `forge-ym2149` as a YM2149 or AY-3-8910, where a board scales a channel's top level (1.0) to `top`.
#[must_use]
pub const fn ssg(top: f64) -> f64 {
    SSG / top
}
/// A YM2149's or AY-3-8910's channel at its top level, at a route of 1.
pub const SSG: f64 = 16_320.0;
/// [`ssg`] for a top level of 8000.
pub const SSG_8000: f64 = ssg(8_000.0);
/// An 8-bit R-2R DAC, whose board makes 256 of each of its steps.
pub const DAC: f64 = 1.0;
/// `forge-namco-wsg` as three voices, and as the 15XX or each side of the CUS30 with eight.
pub const NAMCO_WSG: f64 = 4.0 / 3.0;
/// See [`NAMCO_WSG`].
pub const NAMCO_15XX: f64 = 8.0 / 7.0;
/// `forge-pokey` at its own load.
pub const POKEY: f64 = 2.14;
/// `forge-pokey` at its own load, for Centipede's amplifier.
pub const POKEY_CENTIPEDE: f64 = 7.84;
/// Each of the two outputs of `forge-c140`'s C140 and `forge-c352`'s C352.
pub const C140: f64 = 2.68;
/// See [`C140`].
pub const C352: f64 = 0.59;
/// `cab-igs`'s ICS2115.
pub const ICS2115: f64 = 7.9;
/// Each side of `forge-segapcm`.
pub const SEGA_PCM: f64 = 8.0;
/// Each of the two outputs of `forge-ymf278b`, with FM in the sound.
pub const YMF278B: f64 = 2.03;
/// The same where only its samples play, as on Psikyo's boards.
pub const YMF278B_PCM: f64 = 0.68;
/// Each of the two outputs of `forge-rf5c68`.
pub const RF5C68: f64 = 3.85;
/// Each of the two outputs of `forge-multipcm`.
pub const MULTI_PCM: f64 = 5.95;
/// `forge-vlm5030`.
pub const VLM5030: f64 = 1.0;
/// `forge-ym2413`.
pub const YM2413: f64 = 4.88;
/// `forge-upd7759`.
pub const UPD7759: f64 = 1.0;
/// Each of the two outputs of `forge-konami-snd`'s K007232, which carry both of its channels where a
/// board gives each channel one volume. With a volume for each side, a side is twice that.
pub const K007232: f64 = 2.125;
/// Each channel of `forge-konami-snd`'s K005289.
pub const K005289: f64 = 3.5;
/// Each of the two outputs of `forge-konami-snd`'s K053260.
pub const K053260: f64 = 2.0;
/// Each of the two outputs of `forge-konami-snd`'s K054539.
pub const K054539: f64 = 1.0;
/// `forge-konami-snd`'s K051649 (SCC).
pub const K051649: f64 = 0.50;
/// Each of the two outputs of `forge-ymz280b`.
pub const YMZ280B: f64 = 1.0;
/// Each of the two outputs of `forge-ym2612`'s YM3438.
pub const YM3438: f64 = 1.33;
/// `forge-hc55516`.
pub const HC55516: f64 = 0.85;
/// The SSG of `forge-ym2610`.
pub const YM2610_SSG: f64 = 3.12;
/// The ADPCM-A channels of `forge-ym2610`; its FM and ADPCM-B come out as MAME's.
pub const YM2610_ADPCM_A: f64 = 1.91;
/// `forge-x1-010`: a channel at full volume is its sample times 15 here and times 15 * 546 / 256 in MAME.
pub const X1_010: f64 = 546.0 / 256.0;
/// `forge-sn76489`.
pub const SN76489: f64 = 1.0;
/// `forge-msm5205`.
pub const MSM5205: f64 = 0.5;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_route_is_scaled_to_the_core() {
        assert_eq!(route(0.30, MSM6295), 307);
        assert_eq!(route(1.0, OPL), 256);
        assert_eq!(route(0.0, YM2151), 0);
    }
}
