//! What the boards of the Centipede family share: the beam's time with the 32V interrupt and the
//! watchdog, the balls' counters, and the drawing of characters and objects.
//!
//! Follows MAME's `src/mame/atari/centiped.cpp` and `centiped_v.cpp` (`BSD-3-Clause`, Nicola
//! Salmoria). A frame starts with the vertical blank: 16 lines of it, then
//! the 240 that are shown.

use std::ops::Range;

use cab_board::{FrameInput, trace};
use forge_state::{StateIo, Stateful};

/// The picture's width.
pub const WIDTH: usize = 256;
/// The picture's height.
pub const HEIGHT: usize = 240;
/// Processor cycles in a frame.
pub const FRAME: u64 = 25_200;
/// Parts of a frame: 16 of its 256 lines each.
pub const PARTS: u64 = 16;
/// Processor cycles in a part.
pub const PART: u64 = FRAME / PARTS;
/// What the count of cycles is ahead of [`forge_6502::Cpu::cycles`].
pub const START: u64 = 1;
/// How much sooner the processor sees the interrupt line than it changes. The 6502 looks at the
/// line one cycle before an instruction ends, MAME's as the next one starts: with the line seen a
/// cycle sooner, it takes the interrupts that MAME's takes.
const SOONER: u64 = 1;
/// Frames that the watchdog waits.
const WATCHDOG: u8 = 8;

/// The beam, which gives the board its time.
#[derive(Clone, Debug)]
pub struct Beam {
    /// The processor's cycles.
    pub cycle: u64,
    /// The first cycle of the frame.
    start: u64,
    /// The next time that 16V changes.
    edge: u64,
    /// The interrupt's latch.
    irq: bool,
    /// Frames since the program last reset the watchdog.
    pub unwatched: u8,
}

impl Default for Beam {
    fn default() -> Self {
        Self { cycle: START, start: START, edge: PART, irq: false, unwatched: 0 }
    }
}

impl Beam {
    /// Starts the frame that comes next, and gives the cycle of its end. `true` when the watchdog
    /// resets the board.
    pub fn frame(&mut self) -> (u64, bool) {
        let n = (self.cycle + 1 - START) / FRAME;
        self.start = n * FRAME + START;
        // The first frame begins with the power, not with a blank that follows a picture.
        self.unwatched += u8::from(n > 0);
        let bites = self.unwatched >= WATCHDOG;
        if bites {
            (self.unwatched, self.irq) = (0, false);
        }
        (self.start + FRAME - 1, bites)
    }

    /// The end of part `part` of the frame.
    #[must_use]
    pub fn part_end(&self, part: u64) -> u64 {
        self.start + (part + 1) * PART - 1
    }

    /// Whether the picture is blanked.
    #[must_use]
    pub fn blank(&self) -> bool {
        self.cycle < self.start + PART
    }

    /// The line of the picture that the beam is in; those before it are drawn.
    #[must_use]
    pub fn line(&self) -> usize {
        let at = self.cycle.saturating_sub(self.start + PART);
        (at * 256 / FRAME).min(HEIGHT as u64) as usize
    }

    /// The interrupt line: as 16V rises, the latch takes what 32V was.
    #[inline(always)]
    pub fn irq(&mut self) -> bool {
        while self.cycle + SOONER >= self.edge {
            let line = (HEIGHT as u64 + self.edge / PART * 16) % 256;
            if line & 16 != 0 {
                self.irq = (line - 1) & 32 != 0;
            }
            self.edge += PART;
        }
        self.irq
    }

    /// The program acknowledges the interrupt.
    pub fn acknowledge(&mut self) {
        self.irq();
        self.irq = false;
    }

    /// The cycle, up to `until`, before which the interrupt line does not change by itself.
    #[must_use]
    pub fn quiet_until(&self, until: u64) -> u64 {
        (self.edge - SOONER).min(until)
    }

    /// The random number that a comparison with MAME puts in place of a POKEY's.
    #[must_use]
    pub fn number(&self) -> Option<u8> {
        trace::number(self.cycle - START, FRAME)
    }

    /// Reads what boards kept before there was a [`Beam`], the line and the interrupt's latch,
    /// with the processor at its cycle `cycles`.
    pub fn old_state(&mut self, io: &mut StateIo, cycles: u64) {
        0u16.state(io);
        let mut irq = false;
        irq.state(io);
        self.resume(cycles, irq);
    }

    fn resume(&mut self, cycles: u64, irq: bool) {
        let cycle = cycles + START;
        *self = Self { cycle, irq, edge: (cycle / PART + 1) * PART, ..Self::default() };
    }
}

impl Stateful for Beam {
    fn state(&mut self, io: &mut StateIo) {
        self.cycle.state(io);
        self.start.state(io);
        self.edge.state(io);
        self.irq.state(io);
        self.unwatched.state(io);
        if io.loading() {
            self.start = self.start.min(self.cycle);
            self.edge = self.edge.clamp(self.cycle / PART * PART, (self.cycle / PART + 2) * PART);
        }
    }
}

/// The counters as the power comes on. Any count is as good, and MAME's ports at rest read these:
/// on a board with one ball, and with a second for the cocktail table.
pub const BALLS_AT_POWER_ON: [u8; 4] = [0xFF, 0, 0xFF, 0xFF];
/// See [`BALLS_AT_POWER_ON`].
pub const BALLS_AT_POWER_ON_TWO_BALLS: [u8; 4] = [0xFF, 0, 0, 0xFF];

/// The most that a ball turns in a frame: the program reads the counters, of four bits, four
/// times in one.
const MOST: i32 = 28;

/// The balls' counters: across and down, then the second player's, which lies the other way
/// round on a cocktail cabinet.
#[derive(Clone, Debug, Default)]
pub struct Balls {
    /// The counters.
    pub at: [u8; 4],
    /// The count that the program saw last.
    pub seen: [u8; 4],
    /// Which way it had moved then.
    pub sign: [u8; 4],
    /// What is left of a count, in 256ths.
    pub rest: [i32; 2],
    /// Counts to give in this frame.
    pub left: [i32; 2],
}

impl Balls {
    /// Rolls the ball as far as `input` says, and `more` (right and down, in 256ths of a count).
    pub fn roll(&mut self, input: &FrameInput, more: [i32; 2], sensitivity_pct: u16) {
        let sens = f32::from(sensitivity_pct.clamp(25, 300)) / 100.0;
        let mouse = [input.pointer.dx, input.pointer.dy]
            .map(|d| (d * 128.0 * sens).clamp(-32_768.0, 32_767.0) as i32);
        let axes = input.axes[0].map(i32::from);
        let stick = |a: i32, b: i32| {
            let v = if a.abs() >= b.abs() { a } else { b };
            if v.abs() > 3000 { v * 6 / 128 } else { 0 }
        };
        // An axis is above zero when the stick is up.
        let stick = [stick(axes[0], axes[2]), -stick(axes[1], axes[3])];
        // The counter across falls as the ball rolls to the right.
        self.rest[0] -= mouse[0] + stick[0] + more[0];
        self.rest[1] += mouse[1] + stick[1] + more[1];
        for (rest, left) in self.rest.iter_mut().zip(&mut self.left) {
            let whole = *rest / 256;
            *rest -= whole * 256;
            *left = whole.clamp(-MOST, MOST);
        }
        if trace::comparing() {
            self.turn(1);
        }
    }

    /// Gives what is left of the frame's counts in one of `turns` equal turns.
    pub fn turn(&mut self, turns: i32) {
        for (n, left) in self.left.iter_mut().enumerate() {
            let step = *left / turns.max(1);
            *left -= step;
            self.at[n] = self.at[n].wrapping_add(step as u8);
            self.at[n + 2] = self.at[n + 2].wrapping_sub(step as u8);
        }
    }

    /// Reads counter `n`: which way it moved in bit 7, and its four bits. Which way is latched as
    /// it moves.
    pub fn read(&mut self, n: usize) -> u8 {
        if self.at[n] != self.seen[n] {
            self.sign[n] = self.at[n].wrapping_sub(self.seen[n]) & 0x80;
            self.seen[n] = self.at[n];
        }
        self.sign[n] | self.seen[n] & 0x0F
    }

    /// Reads what boards kept before there was a [`Balls`]: the same, each axis's parts apart.
    pub fn old_state(&mut self, io: &mut StateIo) {
        self.at.state(io);
        self.seen.state(io);
        self.sign.state(io);
        self.rest.state(io);
        self.left.state(io);
    }

    /// Clears the counters.
    pub fn clear(&mut self) {
        (self.at, self.seen) = ([0; 4], [0; 4]);
    }
}

impl Stateful for Balls {
    fn state(&mut self, io: &mut StateIo) {
        self.old_state(io);
    }
}

/// The two planes of the characters' and objects' ROMs.
#[derive(Clone, Debug)]
pub struct Planes {
    low: Vec<u8>,
    high: Vec<u8>,
}

/// Each bit of a byte in a byte of its own, the highest first in memory.
const SPREAD: [u64; 256] = {
    let mut t = [0; 256];
    let mut v = 0;
    while v < 256 {
        let mut bit = 0;
        while bit < 8 {
            if v >> (7 - bit) & 1 != 0 {
                t[v] |= 1 << (bit * 8);
            }
            bit += 1;
        }
        v += 1;
    }
    t
};

impl Planes {
    /// From the ROMs of the low and the high bit.
    #[must_use]
    pub fn new(low: &[u8], high: &[u8]) -> Self {
        let whole = |rom: &[u8]| if rom.is_empty() { vec![0] } else { rom.to_vec() };
        Self { low: whole(low), high: whole(high) }
    }

    /// From a region with the low bits in its first half.
    #[must_use]
    pub fn halves(rom: &[u8]) -> Self {
        let (low, high) = rom.split_at(rom.len() / 2);
        Self::new(low, high)
    }

    /// The eight dots of line `at`.
    #[inline(always)]
    fn dots(&self, at: usize, flip: bool) -> [u8; 8] {
        let plane = |rom: &[u8]| SPREAD[usize::from(rom[at % rom.len()])];
        let dots = plane(&self.low) | plane(&self.high) << 1;
        if flip { dots.swap_bytes() } else { dots }.to_le_bytes()
    }
}

/// A character at its place: which, how it is turned, and its colours.
#[derive(Clone, Copy, Debug)]
pub struct Tile {
    /// The character.
    pub code: usize,
    /// Turned across.
    pub flip_x: bool,
    /// Turned upside down.
    pub flip_y: bool,
    /// The colour of each pen.
    pub pens: [[u8; 4]; 4],
}

/// Draws the characters of `lines`, where `tile` gives each place's.
#[inline(always)]
pub fn draw_tiles(
    rgba: &mut [u8],
    lines: Range<usize>,
    planes: &Planes,
    tile: impl Fn(usize) -> Tile,
) {
    for row in lines.start / 8..lines.end.div_ceil(8) {
        for column in 0..WIDTH / 8 {
            let t = tile(row * (WIDTH / 8) + column);
            for y in (row * 8).max(lines.start)..(row * 8 + 8).min(lines.end) {
                let line = if t.flip_y { 7 - y % 8 } else { y % 8 };
                let to = &mut rgba[(y * WIDTH + column * 8) * 4..][..32];
                let dots = planes.dots(t.code * 8 + line, t.flip_x);
                for (to, dot) in to.as_chunks_mut::<4>().0.iter_mut().zip(dots) {
                    *to = t.pens[usize::from(dot & 3)];
                }
            }
        }
    }
}

/// An object: its first line in the ROMs and how many it has, its place, how it is turned, and
/// its colours; a pen without one is clear.
#[derive(Clone, Copy, Debug)]
pub struct Object {
    /// Its first line in the ROMs.
    pub at: usize,
    /// Its lines.
    pub height: i32,
    /// Its left edge.
    pub x: i32,
    /// Its top.
    pub y: i32,
    /// Turned across.
    pub flip_x: bool,
    /// Turned upside down.
    pub flip_y: bool,
    /// The colour of each pen, `None` where it is clear.
    pub pens: [Option<[u8; 4]>; 4],
}

/// Draws the part of an object that is in `lines` and, across, in `clip`.
pub fn draw_object(
    rgba: &mut [u8],
    lines: &Range<usize>,
    clip: &Range<i32>,
    planes: &Planes,
    o: &Object,
) {
    for y in o.y.max(lines.start as i32)..(o.y + o.height).min(lines.end as i32) {
        let line = if o.flip_y { o.y + o.height - 1 - y } else { y - o.y };
        let dots = planes.dots(o.at + line as usize, o.flip_x);
        for (x, dot) in (o.x..).zip(dots) {
            if let Some(colour) = o.pens[usize::from(dot & 3)]
                && clip.contains(&x)
            {
                rgba[(y as usize * WIDTH + x as usize) * 4..][..4].copy_from_slice(&colour);
            }
        }
    }
}

/// Where Centipede's objects show: not in the eight dots at the edge that they enter from.
#[must_use]
pub const fn object_clip(flipped: bool) -> Range<i32> {
    if flipped { 8..WIDTH as i32 } else { 0..WIDTH as i32 - 8 }
}

/// The colours of an object whose attribute chooses one of four for each pen. The first is clear.
#[must_use]
pub fn chosen(attribute: u8, colours: &[[u8; 4]]) -> [Option<[u8; 4]>; 4] {
    let pick = |n: u8| match usize::from(attribute >> n & 3) {
        0 => None,
        c => colours.get(c).copied(),
    };
    [None, pick(0), pick(2), pick(4)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_interrupt_comes_four_times_a_frame_as_16v_rises_after_32v() {
        let mut beam = Beam::default();
        let mut came = Vec::new();
        for cycle in START..FRAME * 2 {
            beam.cycle = cycle;
            if beam.irq() {
                came.push(cycle);
                beam.acknowledge();
            }
        }
        // Lines 48, 112 and 176, and 240 with the blank, which starts the next frame, and as
        // the third frame starts.
        let lines = [4, 8, 12, 16, 20, 24, 28, 32];
        assert_eq!(came, lines.map(|n| n * PART - SOONER));
    }

    #[test]
    fn an_old_state_goes_on_with_the_interrupts_of_its_time() {
        let mut whole = Beam::default();
        for cycle in START..FRAME + 500 {
            whole.cycle = cycle;
            whole.irq();
        }
        let mut resumed = Beam::default();
        resumed.resume(whole.cycle - START, whole.irq);
        assert_eq!((resumed.edge, resumed.irq), (whole.edge, whole.irq));
    }

    #[test]
    fn the_ball_turns_the_way_the_stick_is_pushed_and_says_so() {
        let mut balls = Balls::default();
        let mut input = FrameInput::default();
        input.axes[0] = [20_000, 20_000, 0, 0];
        balls.roll(&input, [0; 2], 100);
        for turns in (1..=4).rev() {
            balls.turn(turns);
        }
        // Right and up: both counters fall.
        assert_eq!([balls.read(0) & 0x80, balls.read(1) & 0x80], [0x80, 0x80]);
        assert_eq!([balls.read(2) & 0x80, balls.read(3) & 0x80], [0, 0]);
        assert_eq!(balls.at[0], 0u8.wrapping_sub(3));
    }

    #[test]
    fn a_turned_object_is_its_mirror_image_and_stays_in_its_lines() {
        let planes = Planes::new(&[0x80, 0x01], &[0x00, 0x01]);
        let mut rgba = vec![0; WIDTH * HEIGHT * 4];
        let pens = [None, Some([1; 4]), Some([2; 4]), Some([3; 4])];
        let o = Object { at: 0, height: 2, x: 10, y: 4, flip_x: true, flip_y: true, pens };
        draw_object(&mut rgba, &(0..5), &(0..256), &planes, &o);
        let at = |x: usize, y: usize| rgba[(y * WIDTH + x) * 4];
        assert_eq!((at(10, 4), at(17, 4), at(17, 5)), (3, 0, 0));
    }
}
