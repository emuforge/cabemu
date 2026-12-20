//! Atari's Digital Vector Generator: a state machine (a 256x4 PROM and a latch, clocked at
//! 1.5 MHz) that reads vector RAM and ROM and moves two 10-bit counters through 7497 rate
//! multipliers.
//!
//! Ported from MAME's `src/devices/video/avgdvg.cpp` (`BSD-3-Clause`, Mathis Rosenhauer, with
//! thanks to Eric Smith, Brad Oliver, Bernd Wiebelt, Aaron Giles and Andrew Caldwell). Here it
//! runs up to the cycle the CPU is at before the CPU can see or change anything.

use forge_state::{StateIo, Stateful};

use super::strokes::Strokes;

/// The generator. Times are in cycles of the 12.096 MHz master clock.
#[derive(Clone, Debug)]
pub struct Dvg {
    prom: Vec<u8>,
    pc: u16,
    sp: u8,
    dvx: u16,
    dvy: u16,
    stack: [u16; 4],
    data: u8,
    latch: u8,
    scale: u8,
    intensity: u8,
    op: u8,
    halt: bool,
    x: i32,
    y: i32,
    /// When its next state runs.
    time: u64,
    /// When the halt flag shows ([`u64::MAX`] while it draws).
    halted: u64,
    /// Both deflections inverted (a cocktail table's second player).
    flip: bool,
    /// What it has drawn.
    pub strokes: Strokes,
}

impl Dvg {
    /// A halted generator with the state PROM `prom`.
    pub fn new(prom: &[u8]) -> Self {
        let mut table = prom.to_vec();
        table.resize(0x100, 0);
        Self {
            prom: table,
            pc: 0,
            sp: 0,
            dvx: 0,
            dvy: 0,
            stack: [0; 4],
            data: 0,
            latch: 0x10,
            scale: 0,
            intensity: 0,
            op: 0,
            halt: true,
            x: 0,
            y: 0,
            time: u64::MAX,
            halted: 0,
            flip: false,
            strokes: Strokes::new(),
        }
    }

    /// Resets it: it halts.
    pub fn reset(&mut self) {
        self.latch = 0;
        self.dvy = 0;
        self.op = 0;
        self.halt = true;
        self.halted = 0;
        self.time = u64::MAX;
    }

    /// Whether it has halted at `now`.
    #[inline]
    pub fn done(&self, now: u64) -> bool {
        self.halted <= now
    }

    /// Whether it reads its memory before it halts.
    #[inline(always)]
    pub fn busy(&self) -> bool {
        self.time != u64::MAX
    }

    /// Inverts both deflections.
    pub fn set_flip(&mut self, flip: bool) {
        self.flip = flip;
    }

    /// Starts it at `now`. Run it up to `now` first.
    pub fn go(&mut self, now: u64) {
        if !self.done(now) {
            self.strokes.flush();
        }
        self.dvy = 0;
        self.op = 0;
        self.halt = false;
        self.halted = u64::MAX;
        self.time = now;
    }

    /// Runs it up to `now`; `read` gives its memory.
    #[inline]
    pub fn run(&mut self, now: u64, read: impl Fn(u16) -> u8) {
        while self.time <= now {
            self.step(&read);
        }
    }

    fn step(&mut self, read: &impl Fn(u16) -> u8) {
        let mut at = usize::from((((self.latch >> 4) ^ 1) & 1) << 7 | (self.latch & 0xF));
        if self.op & 8 != 0 {
            at |= usize::from(self.op & 7) << 4;
        }
        self.latch = (self.latch & 0x10) | (self.prom[at] & 0xF);
        let mut cycles = 0;
        if self.latch & 8 != 0 {
            self.data = read((self.pc << 1) | u16::from(self.latch & 1));
            match self.latch & 7 {
                0 => {
                    if self.op & 1 == 0 {
                        self.sp = (self.sp + 1) & 0xF;
                        self.stack[usize::from(self.sp & 3)] = self.pc;
                    }
                }
                1 => {
                    if self.op & 1 != 0 {
                        self.pc = self.stack[usize::from(self.sp & 3)];
                        self.sp = self.sp.wrapping_sub(1) & 0xF;
                    } else {
                        self.pc = self.dvy;
                    }
                }
                2 => cycles = self.draw(),
                3 => {
                    self.halt = self.op & 1 != 0;
                    if !self.halt {
                        self.x = i32::from(self.dvx & 0xFFF);
                        self.y = i32::from(self.dvy & 0xFFF);
                        self.point(self.x, self.y, 0, 0);
                    }
                }
                4 => {
                    self.dvy &= 0xF00;
                    if self.op == 0xF {
                        self.latch3();
                    } else {
                        self.dvy |= u16::from(self.data);
                    }
                    self.pc = self.pc.wrapping_add(1);
                }
                5 => {
                    self.dvy = (self.dvy & 0xFF) | (u16::from(self.data & 0xF) << 8);
                    self.op = self.data >> 4;
                    if self.op == 0xF {
                        self.dvx &= 0xF00;
                        self.dvy &= 0xF00;
                    }
                }
                6 => {
                    self.dvx &= 0xF00;
                    if self.op != 0xF {
                        self.dvx |= u16::from(self.data);
                    }
                    if self.op & 0xA == 0xA {
                        self.scale = self.intensity;
                    }
                    self.pc = self.pc.wrapping_add(1);
                }
                _ => self.latch3(),
            }
        }
        if self.halt && self.latch & 0x10 == 0 {
            self.halted = self.time + cycles;
            self.strokes.end();
        }
        self.latch = (u8::from(self.halt) << 4) | (self.latch & 0xF);
        self.time = if self.halt { u64::MAX } else { self.time + cycles + 8 };
    }

    fn latch3(&mut self) {
        self.dvx = (self.dvx & 0xFF) | (u16::from(self.data & 0xF) << 8);
        self.intensity = self.data >> 4;
    }

    fn point(&mut self, mut x: i32, mut y: i32, level: u8, dwell: u8) {
        if self.flip {
            x = 1024 - x;
            y = 1024 - y;
        }
        if (x | y) & 0x400 == 0 {
            self.strokes.to((x << 16, (1024 - y) << 16), [255; 3], level, dwell);
        }
    }

    /// Draws the vector in the counters' registers; returns the cycles it takes.
    ///
    /// A 7497 gives `m / 64` of its input pulses; two in a row for each axis give `m / 4096`, in
    /// an even rhythm, so that the lines are straight. Bit 10 of a counter is off the screen.
    fn draw(&mut self) -> u64 {
        let scale = if self.op == 0xF {
            let s = u16::from(self.scale)
                + ((self.dvy & 0x800) >> 11
                    | ((self.dvx & 0x800) ^ 0x800) >> 10
                    | (self.dvx & 0x800) >> 9);
            self.dvy &= 0xF00;
            self.dvx &= 0xF00;
            s & 0xF
        } else {
            u16::from(self.scale + self.op) & 0xF
        };
        let pulses = 0xFFF - ((((2u32 << scale) & 0x7FF) as i32) ^ 0xFFF);
        let level = self.intensity << 4;
        let step = |v: u16| if v & 0x400 != 0 { -1 } else { 1 };
        let (dx, dy) = (step(self.dvx), step(self.dvy));
        let (mx, my) = (u32::from(self.dvx << 2) & 0xFFF, u32::from(self.dvy << 2) & 0xFFF);
        let (nx, ny) = (counted(mx, pulses), counted(my, pulses));
        let (x, y) = (self.x + dx * nx, self.y + dy * ny);
        let whole = |a: i32, b: i32| (a | b) & !0x3FF == 0;
        if whole(self.x, x) && whole(self.y, y) {
            (self.x, self.y) = (x, y);
            // The beam crosses a unit in a pulse or less: what stands still for long glares.
            let dwell = if nx + ny == 0 { (pulses * 2).min(255) as u8 } else { 0 };
            self.point(x, y, level, dwell);
        } else {
            self.draw_over_edges(pulses, (mx, my), (dx, dy), level);
        }
        8 * pulses as u64
    }

    /// The same, pulse by pulse: a line that leaves the screen ends at its edge, and one that
    /// comes back starts there.
    #[cold]
    fn draw_over_edges(
        &mut self,
        pulses: i32,
        (mx, my): (u32, u32),
        (dx, dy): (i32, i32),
        level: u8,
    ) {
        for c in 0..pulses as u32 {
            // The lowest clear bit of the count picks the multiplier's bit.
            let bit = 0x800u32.checked_shr(c.trailing_ones()).unwrap_or(0);
            if mx & bit != 0 {
                let x = self.x + dx;
                if self.y & 0x400 == 0 && (self.x ^ x) & 0x400 != 0 {
                    if x & 0x400 != 0 {
                        self.point(self.x, self.y, level, 0);
                    } else {
                        self.point(x & 0xFFF, self.y, 0, 0);
                    }
                }
                self.x = x & 0xFFF;
            }
            if my & bit != 0 {
                let y = self.y + dy;
                if self.x & 0x400 == 0 && (self.y ^ y) & 0x400 != 0 {
                    if y & 0x400 != 0 {
                        self.point(self.x, self.y, level, 0);
                    } else {
                        self.point(self.x, y & 0xFFF, 0, 0);
                    }
                }
                self.y = y & 0xFFF;
            }
        }
        self.point(self.x, self.y, level, 0);
    }
}

/// The pulses a pair of 7497s set to `m` (12 bits) gives for `pulses` at its input.
fn counted(m: u32, pulses: i32) -> i32 {
    let n = pulses as u32;
    (0..12).filter(|b| m & (0x800 >> b) != 0).map(|b| (n + (1 << b)) >> (b + 1)).sum::<u32>() as i32
}

impl Stateful for Dvg {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ADVG", 1, |io, _| {
            self.pc.state(io);
            self.sp.state(io);
            self.dvx.state(io);
            self.dvy.state(io);
            self.stack.state(io);
            self.data.state(io);
            self.latch.state(io);
            self.scale.state(io);
            self.intensity.state(io);
            self.op.state(io);
            self.halt.state(io);
            self.x.state(io);
            self.y.state(io);
            self.time.state(io);
            self.halted.state(io);
            self.flip.state(io);
            self.strokes.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rate_multipliers_count_what_they_give_pulse_by_pulse() {
        for m in [0u32, 1, 4, 0x7FC, 0xFFC, 0x555, 0xAAA, 0x800] {
            for pulses in [2i32, 4, 64, 512, 1024, 2046] {
                let slow = (0..pulses as u32)
                    .filter(|c| m & 0x800u32.checked_shr(c.trailing_ones()).unwrap_or(0) != 0)
                    .count();
                assert_eq!(counted(m, pulses), slow as i32, "{m:03X} {pulses}");
            }
        }
    }

    #[test]
    fn a_line_off_the_screen_ends_at_its_edge() {
        let mut d = Dvg::new(&[]);
        (d.x, d.y) = (1000, 500);
        d.point(1000, 500, 0, 0);
        d.intensity = 7;
        d.op = 9;
        d.dvx = 0x3FF;
        d.dvy = 0;
        d.draw();
        d.strokes.wrap();
        let s = d.strokes.whole();
        assert_eq!(s.len(), 1);
        assert_eq!((s[0].from.0 >> 16, s[0].to.0 >> 16), (1000, 1023));
        assert!(d.x > 1024);
    }
}
