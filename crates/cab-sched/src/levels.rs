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
/// `forge-opl`: YM3526, YM3812, Y8950's FM and YMF262.
pub const OPL: f64 = 1.0;
/// The FM half of `forge-ym2203`.
pub const YM2203_FM: f64 = 2.0;
/// The SSG half of `forge-ym2203`.
pub const YM2203_SSG: f64 = 4.6;
/// `forge-ym2149` as a YM2149 or AY-3-8910, where a board scales a channel's top level to 8000.
pub const SSG_8000: f64 = 2.04;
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
