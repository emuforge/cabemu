//! Colours from resistors: each bit's part of a level, ported from MAME's
//! `src/emu/video/resnet.cpp` (`compute_resistor_weights`, BSD-3-Clause, Couriersud and others).

/// Each bit's level when `resistors` (bit 0 first) drive one output with `pulldown` ohms to
/// ground (0: none), scaled so that every bit together gives 255.
#[must_use]
pub fn weights<const N: usize>(resistors: [f64; N], pulldown: f64) -> [f64; N] {
    let ground = if pulldown == 0.0 { 1e-12 } else { 1.0 / pulldown };
    let raw: [f64; N] = std::array::from_fn(|n| {
        let others: f64 =
            resistors.iter().enumerate().filter(|&(j, _)| j != n).map(|(_, r)| 1.0 / r).sum();
        let low = 1.0 / (ground + others);
        low / (low + resistors[n])
    });
    let all: f64 = raw.iter().sum();
    raw.map(|w| w * 255.0 / all)
}

/// The level of `bits` (bit 0 first) with each bit's `weights`.
#[must_use]
pub fn level<const N: usize>(weights: &[f64; N], bits: u8) -> u8 {
    let v: f64 =
        weights.iter().enumerate().filter(|&(i, _)| bits >> i & 1 != 0).map(|(_, w)| w).sum();
    (v + 0.5) as u8
}

/// Level `v` of 0 to 15 spread over 0 to 255.
#[must_use]
pub const fn pal4(v: u8) -> u8 {
    (v & 15) * 17
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bit_together_is_full_level_and_the_lower_resistor_counts_more() {
        let w = weights([470.0, 220.0], 470.0);
        assert_eq!(level(&w, 3), 255);
        assert_eq!(level(&w, 0), 0);
        assert!(level(&w, 2) > 2 * level(&w, 1));
    }
}
