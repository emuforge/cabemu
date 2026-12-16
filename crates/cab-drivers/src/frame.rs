//! Where a board's frames start and end on its CPU's clock.
//!
//! A frame starts as vertical blank starts, as the raster does at power on, and the visible
//! lines follow; the picture is drawn at the frame's end. Frames are counted on the board's
//! clock, never from where the CPU's last run happened to stop (a CPU ends each run a few
//! cycles past its target, at the end of an instruction, and counting from there makes every
//! frame that much longer).
//!
//! The grid sits one cycle before whole frames: frame `k` (from 1) starts at cycle
//! `k * frame - 1`. That is where MAME, the reference we compare with, puts its deadlines: its
//! screen timing is rounded to just below whole cycles, so its CPU stops at the first
//! instruction boundary from one cycle before each one, and an interrupt due there is seen
//! that early. The first frame is one cycle shorter.

/// The frame that a CPU at `cycles` runs next: `(start, end)`, with `start` -1 for the first
/// frame (it has no interrupt at its start: none is raised at power on).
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
        // A run that overshot its target by a few cycles still starts the next frame on the grid.
        assert_eq!(bounds(104, 100), (99, 199));
        assert_eq!(bounds(198, 100), (99, 199));
        assert_eq!(at(-1, 40), 39);
        assert_eq!(at(99, 40), 139);
    }
}
