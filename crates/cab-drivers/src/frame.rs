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
}
