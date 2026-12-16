//! Where a board's frames start and end on its CPU's clock.
//!
//! A frame starts as vertical blank starts, with its interrupt, and the picture is drawn at
//! its end: MAME's screens start at VBLANK at power on (`screen.cpp`). Frames are counted on
//! the board's clock. Frame `k` starts at cycle `k * frame - 1`: MAME's screen times fall just
//! below whole cycles, so its CPUs stop one cycle before each deadline. No interrupt is raised
//! at power on.

/// The frame that a CPU at `cycles` runs next: `(start, end)`; `start` is -1 for the first.
#[must_use]
pub fn bounds(cycles: u64, frame: u64) -> (i64, u64) {
    let end = ((cycles + 1) / frame + 1) * frame - 1;
    (end as i64 - frame as i64, end)
}

/// As [`bounds`], for a frame rate of `num / den` Hz on a `clock` Hz CPU, when a frame is not a
/// whole number of cycles: frame `k` ends at cycle `ceil(k * clock * den / num) - 1`. MAME runs a CPU
/// to the first instruction boundary at or past the deadline's whole cycles (`floor(t)`), which
/// falls one cycle earlier when `t` is whole (its attotimes fall just below).

#[must_use]
pub fn bounds_rate(cycles: u64, clock: u64, num: u64, den: u64) -> (i64, u64) {
    let edge = |k: u64| {
        (u128::from(k) * u128::from(clock) * u128::from(den)).div_ceil(u128::from(num)) as i64 - 1
    };
    let mut k = (u128::from(cycles + 1) * u128::from(num) / (u128::from(clock) * u128::from(den)))
        as u64
        + 1;
    while k > 1 && edge(k - 1) > cycles as i64 {
        k -= 1;
    }
    while edge(k) <= cycles as i64 {
        k += 1;
    }
    (edge(k - 1).max(-1), edge(k) as u64)
}

/// The cycle where line `n` (counted from power on, each frame's first at its VBLANK start) ends on
/// a `clock` Hz CPU, for lines of `den / num` seconds: `ceil(n * clock * den / num) - 1`, as
/// [`bounds_rate`] places frames. MAME's scanline timers end its CPUs' slices there.
#[must_use]
pub fn line_end(n: u64, clock: u64, num: u64, den: u64) -> u64 {
    (u128::from(n) * u128::from(clock) * u128::from(den)).div_ceil(u128::from(num)) as u64 - 1
}

/// The index of the frame [`bounds_rate`] gives as `(start, end)`: frame `k` ends at `end`.
#[must_use]
pub fn index_rate(end: u64, clock: u64, num: u64, den: u64) -> u64 {
    ((u128::from(end) + 1) * u128::from(num) / (u128::from(clock) * u128::from(den))) as u64
}

/// The cycle `offset` cycles after a frame's `start` (from [`bounds`]).
#[must_use]
pub fn at(start: i64, offset: u64) -> u64 {
    (start + offset as i64).max(0) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_end_one_cycle_before_whole_frames() {
        assert_eq!(bounds(0, 100), (-1, 99));
        assert_eq!(bounds(99, 100), (99, 199));
        assert_eq!(bounds(104, 100), (99, 199));
        assert_eq!(bounds(198, 100), (99, 199));
        assert_eq!(at(-1, 40), 39);
        assert_eq!(at(99, 40), 139);
    }

    #[test]
    fn lines_divide_frames_on_the_same_grid() {
        // M92: 9 MHz V33, 424x262 pixels at 26.666666 MHz / 4.
        let (clock, num, den) = (9_000_000, 6_666_666, 424);
        for k in [1u64, 7, 338, 1000] {
            let (_, end) = bounds_rate(k * 149_968, clock, num, den * 262);
            let i = index_rate(end, clock, num, den * 262);
            assert_eq!(line_end(i * 262, clock, num, den), end);
        }
    }

    #[test]
    fn fractional_frames_keep_their_long_run_rate() {
        // 10 MHz at 60 Hz: 166,666 2/3 cycles a frame.
        assert_eq!(bounds_rate(0, 10_000_000, 60, 1), (-1, 166_666));
        assert_eq!(bounds_rate(166_666, 10_000_000, 60, 1), (166_666, 333_333));
        let (s, e) = bounds_rate(10_000_000 - 2, 10_000_000, 60, 1);
        assert_eq!((s, e), (9_833_333, 9_999_999));
    }
}
