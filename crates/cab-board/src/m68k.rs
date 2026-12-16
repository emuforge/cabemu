//! The 68000 as the boards start it.

/// Cycles from a reset to the first instruction in MAME 0.289's 68000 (its trace puts the first
/// instruction at cycle 34). forge's reset counts 132.
pub const RESET_CYCLES: u64 = 34;

/// Resets `cpu` (supervisor mode, SSP and PC from the vectors) with MAME's reset time.
pub fn reset<B: forge_m68000::Bus>(cpu: &mut forge_m68000::Cpu, bus: &mut B) {
    let before = cpu.cycles();
    cpu.reset(bus);
    cpu.set_cycles(before + RESET_CYCLES);
}

/// A 68000's interrupt lines held until acknowledged (`HOLD_LINE`), each with the cycle a board
/// raised it at. A board raises a line at `T - 1` on the frame grid (`crate::frame`) for an
/// event due at `T`; MAME's 68000 sees it at an instruction boundary only when it latched the
/// level ([`forge_m68000::Bus::ipl_sampled`]) at `T` or later, so a level raised at `A` is seen
/// from a sample point of `A + 1` on (measured on Taito F2 traces).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Irqs {
    /// Bit `n`: level `n` held.
    pub held: u8,
    /// The cycle each level was raised at.
    pub at: [u64; 8],
}

impl Irqs {
    /// Raises `level` at cycle `at` (a level already held keeps its time).
    pub fn raise(&mut self, level: u8, at: u64) {
        if self.held & (1 << level) == 0 {
            self.held |= 1 << level;
            self.at[usize::from(level)] = at;
        }
    }

    /// Raises `level` at cycle `at` and tells `cpu` to look at its interrupt lines again: a board
    /// that raises a level between runs uses this, or the CPU may keep a cached answer.
    pub fn raise_on(&mut self, cpu: &mut forge_m68000::Cpu, level: u8, at: u64) {
        self.raise(level, at);
        cpu.invalidate_irq_cache();
    }

    /// Drops `level` (acknowledged or cleared).
    pub fn clear(&mut self, level: u8) {
        self.held &= !(1 << level);
    }

    /// The level the CPU latches at cycle `sample`: the highest held level raised before it.
    #[must_use]
    pub fn ipl(&self, sample: u64) -> u8 {
        (1..8u8)
            .rev()
            .find(|&l| self.held & (1 << l) != 0 && sample > self.at[usize::from(l)])
            .unwrap_or(0)
    }

    /// The first instruction boundary from `at` where [`Self::ipl`] can change by itself
    /// (`u64::MAX`: never); a sample point is at most 4 cycles before its boundary.
    #[must_use]
    pub fn next(&self, at: u64) -> u64 {
        (1..8u8)
            .filter(|&l| self.held & (1 << l) != 0)
            .map(|l| (self.at[usize::from(l)] + 5).max(at))
            .min()
            .unwrap_or(u64::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_raised_level_is_seen_by_later_sample_points() {
        let mut irqs = Irqs::default();
        irqs.raise(5, 99);
        assert_eq!(irqs.ipl(99), 0);
        assert_eq!(irqs.next(101), 104);
        assert_eq!(irqs.ipl(100), 5);
        irqs.raise(6, 600);
        assert_eq!(irqs.ipl(600), 5);
        assert_eq!(irqs.ipl(601), 6);
        irqs.clear(6);
        assert_eq!(irqs.ipl(700), 5);
        irqs.clear(5);
        assert_eq!(irqs.next(700), u64::MAX);
    }
}
