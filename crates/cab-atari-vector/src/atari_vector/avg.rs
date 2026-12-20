//! Atari's Analog Vector Generator: a state machine (a 256x4 PROM and a latch, clocked at 1.5 MHz)
//! that reads vector RAM and ROM, charges two integrators through 10-bit DACs, and times each
//! vector so that the beam moves at about the same speed whatever its length.
//!
//! Ported from MAME's `src/devices/video/avgdvg.cpp` (`BSD-3-Clause`, Mathis Rosenhauer, with
//! thanks to Eric Smith, Brad Oliver, Bernd Wiebelt, Aaron Giles and Andrew Caldwell). Here it
//! runs up to the cycle the CPU is at before the CPU can see or change anything.

use forge_state::{StateIo, Stateful};

use super::strokes::Strokes;

/// The boards' versions, which differ in colour and clipping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    /// Black Widow, Gravitar, Space Duel: a colour bit for each gun.
    Colour,
    /// Tempest: 16 colours from a RAM, on a tube on its side.
    Tempest,
    /// Battlezone, Red Baron: one colour, and a box that cuts what is drawn.
    Boxed,
    /// Major Havoc: 16 colours from a RAM, sparkling lines, paged vector ROM, and a lower edge.
    Havoc,
    /// Star Wars: a colour bit for each gun, and 256 intensities.
    StarWars,
}

/// Where [`Avg::run`]'s `read` finds Major Havoc's paged vector ROM.
pub const PAGED: u32 = 0x1_0000;

/// The generator. Times are in cycles of the 12.096 MHz clock.
#[derive(Clone, Debug)]
pub struct Avg {
    model: Model,
    prom: Vec<u8>,
    /// The middle of the screen, in 1/65536 units.
    middle: (i32, i32),
    /// The screen's right and bottom edges.
    far: (i32, i32),
    pc: u16,
    sp: u8,
    dvx: u16,
    dvy: u16,
    dvy12: bool,
    stack: [u16; 4],
    data: u8,
    latch: u8,
    timer: u16,
    scale: u8,
    bin_scale: u8,
    /// The intensity that a vector which asks for it takes, and the vector's own.
    intensity: u8,
    int_latch: u8,
    colour: u8,
    op: u8,
    halt: bool,
    x: i32,
    y: i32,
    /// What the horizontal DAC's input is xored with: Major Havoc mirrors objects with it.
    x_xor: u16,
    /// When its next state runs.
    time: u64,
    /// When the halt flag shows ([`u64::MAX`] while it draws).
    halted: u64,
    flip: (bool, bool),
    /// The colour RAM of the boards that have one.
    pub colours: [u8; 32],
    /// Battlezone's box: whether each of its corners is still the beam's place, and the corners.
    corner_held: (bool, bool),
    corners: [(i32, i32); 2],
    /// Major Havoc's sparkle, its shift register, the ROM page, and whether the edge is held.
    sparkle: bool,
    sparkle_bits: u8,
    page: u8,
    edge_held: bool,
    /// What it has drawn.
    pub strokes: Strokes,
}

impl Avg {
    /// A halted generator with the state PROM `prom`, on a screen of `width` by `height` units.
    pub fn new(model: Model, prom: &[u8], width: i32, height: i32) -> Self {
        let mut table = prom.to_vec();
        table.resize(0x100, 0);
        Self {
            model,
            prom: table,
            middle: ((width / 2) << 16, (height / 2) << 16),
            far: (width << 16, height << 16),
            pc: 0,
            sp: 0,
            dvx: 0,
            dvy: 0,
            dvy12: false,
            stack: [0; 4],
            data: 0,
            latch: 0x10,
            timer: 0,
            scale: 0,
            bin_scale: 0,
            intensity: 0,
            int_latch: 0,
            colour: 0,
            op: 0,
            halt: true,
            x: 0,
            y: 0,
            x_xor: 0x200,
            time: u64::MAX,
            halted: 0,
            flip: (false, false),
            colours: [0; 32],
            corner_held: (false, false),
            corners: [(0, 0); 2],
            sparkle: false,
            sparkle_bits: 0,
            page: 0,
            edge_held: false,
            strokes: Strokes::new(),
        }
    }

    /// Resets it: it halts.
    pub fn reset(&mut self) {
        self.latch = 0;
        self.bin_scale = 0;
        self.scale = 0;
        self.colour = 0;
        self.sparkle = false;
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

    /// Inverts the horizontal and the vertical deflection.
    pub fn set_flip(&mut self, x: bool, y: bool) {
        self.flip = (x, y);
    }

    /// Starts it at `now`. Run it up to `now` first.
    pub fn go(&mut self, now: u64) {
        self.pc = 0;
        self.sp = 0;
        if !self.done(now) {
            self.strokes.flush();
        }
        self.halt = false;
        self.halted = u64::MAX;
        self.time = now;
    }

    /// Runs it up to `now`; `read` gives its memory, by byte with the even and odd ones swapped back
    /// as the processor has them.
    #[inline]
    pub fn run(&mut self, now: u64, read: impl Fn(u32) -> u8) {
        while self.time <= now {
            self.step(&read);
        }
    }

    fn step(&mut self, read: &impl Fn(u32) -> u8) {
        let at = ((self.latch >> 4 ^ 1) & 1) << 7 | self.op << 4 | (self.latch & 0xF);
        self.latch = (self.latch & 0x10) | (self.prom[usize::from(at)] & 0xF);
        let mut cycles = 0;
        if self.latch & 8 != 0 {
            let pc = u32::from(self.pc ^ u16::from(self.model != Model::StarWars));
            self.data = read(if self.model == Model::Havoc && pc & 0x2000 != 0 {
                PAGED | u32::from(self.page) << 13 | (pc & 0x1FFF)
            } else {
                pc
            });
            match self.latch & 7 {
                0 => {
                    self.dvy = (self.dvy & 0x1F00) | u16::from(self.data);
                    self.pc = self.pc.wrapping_add(1);
                }
                1 => self.latch1(),
                2 => {
                    self.dvx = (self.dvx & 0x1F00) | u16::from(self.data);
                    self.pc = self.pc.wrapping_add(1);
                }
                3 => {
                    self.int_latch = self.data >> 4;
                    self.dvx = u16::from(self.data & 0x1F) << 8 | (self.dvx & 0xFF);
                    self.pc = self.pc.wrapping_add(1);
                }
                4 => self.normalise(),
                5 => self.strobe1(),
                6 => self.strobe2(),
                _ => cycles = self.strobe3(),
            }
        }
        if self.halt && self.latch & 0x10 == 0 {
            self.halted = self.time + cycles;
            self.strokes.end();
        }
        self.latch = (u8::from(self.halt) << 4) | (self.latch & 0xF);
        self.time = if self.halt { u64::MAX } else { self.time + cycles + 8 };
    }

    fn latch1(&mut self) {
        match self.model {
            // The box's corners are where the beam was when its switches closed.
            Model::Boxed => {
                if !self.corner_held.0 {
                    self.corners[1].0 = self.x;
                    self.corners[0].1 = self.y;
                }
                if !self.corner_held.1 {
                    self.corners[0].0 = self.x;
                    self.corners[1].1 = self.y;
                }
                if self.corner_held != (true, true) {
                    self.strokes.clip(self.corners[0], self.corners[1]);
                }
                self.corner_held = (true, true);
            }
            Model::Havoc => {
                if !self.edge_held {
                    self.strokes.clip((0, self.y), self.far);
                }
                self.edge_held = true;
            }
            _ => {}
        }
        self.dvy12 = self.data & 0x10 != 0;
        self.op = self.data >> 5;
        self.int_latch = 0;
        self.dvy = u16::from(self.data & 0x1F) << 8;
        self.dvx = 0;
        self.pc = self.pc.wrapping_add(1);
    }

    /// Pushes the return address, or shifts a vector up until one of its two lengths fills the DAC,
    /// with a shorter time for each shift.
    fn normalise(&mut self) {
        if self.op & 1 != 0 {
            self.stack[usize::from(self.sp & 3)] = self.pc;
            return;
        }
        let small = |v: u16| (v ^ (v << 1)) & 0x1000 == 0;
        // A vector of no length would shift for as long as the state lasts: 16 times.
        for _ in 0..16 {
            if !(small(self.dvy) && small(self.dvx)) {
                break;
            }
            self.dvy = (self.dvy & 0x1000) | ((self.dvy << 1) & 0x1FFF);
            self.dvx = (self.dvx & 0x1000) | ((self.dvx << 1) & 0x1FFF);
            self.halve_time();
        }
        if self.op & 2 != 0 {
            self.timer &= 0xFF;
        }
    }

    fn halve_time(&mut self) {
        self.timer = self.timer >> 1 | 0x4000 | u16::from(self.op & 2) << 6;
    }

    fn strobe1(&mut self) {
        if self.op & 4 == 0 {
            for _ in 0..self.bin_scale {
                self.halve_time();
            }
            if self.op & 2 != 0 {
                self.timer &= 0xFF;
            }
        } else {
            let step = if self.op & 2 != 0 { 0xFF } else { 1 };
            self.sp = self.sp.wrapping_add(step) & 0xF;
        }
    }

    fn strobe2(&mut self) {
        if self.op & 4 != 0 {
            if self.op & 1 != 0 {
                self.pc = self.dvy << 1;
                if self.dvy == 0 {
                    // Tempest lets the generator run in an endless loop: the start of its list is
                    // where one picture ends.
                    self.strokes.wrap();
                }
            } else {
                self.pc = self.stack[usize::from(self.sp & 3)];
            }
            return;
        }
        if self.dvy12 {
            if self.model == Model::Havoc && self.dvy & 0x800 != 0 {
                self.edge_held = false;
            }
            self.scale = self.dvy as u8;
            self.bin_scale = (self.dvy >> 8) as u8 & 7;
            return;
        }
        let intensity = (self.dvy >> 4) as u8 & 0xF;
        match self.model {
            Model::Colour => {
                self.colour = self.dvy as u8 & 7;
                self.intensity = intensity;
            }
            Model::Tempest => {
                if self.dvy & 0x800 != 0 {
                    self.colour = self.dvy as u8 & 0xF;
                } else {
                    self.intensity = intensity;
                }
            }
            Model::StarWars => {
                self.colour = (self.dvy >> 8) as u8 & 0xF;
                self.intensity = self.dvy as u8;
            }
            Model::Boxed => {
                self.intensity = intensity;
                if self.dvy & 0x400 == 0 {
                    let low = self.dvy & 0x200 != 0;
                    self.corner_held = (!low, low);
                }
            }
            Model::Havoc => {
                self.colour = self.dvy as u8 & 0xF;
                self.intensity = intensity;
                self.page = (self.dvy >> 8) as u8 & 3;
                self.sparkle = self.dvy & 0x800 != 0;
                if self.sparkle {
                    // The register's upper bits come from the processor's address lines, which the
                    // list's own place stands for here.
                    let low = self.dvy as u8;
                    self.sparkle_bits = (low & 1) << 3
                        | (low & 2) << 1
                        | (low & 4) >> 1
                        | (low & 8) >> 3
                        | (self.pc as u8 & 7) << 4;
                }
                self.x_xor = if self.dvy & 0x400 != 0 { 0x1FF } else { 0x200 };
            }
        }
    }

    /// Ends the list, moves the beam to the middle, or draws; returns the cycles it takes.
    fn strobe3(&mut self) -> u64 {
        self.halt = self.op & 1 != 0;
        if self.op & 4 != 0 {
            let cycles = 0x8000 - i32::from(self.timer);
            self.timer = 0;
            (self.x, self.y) = self.middle;
            self.strokes.to((self.x, self.y), [0; 3], 0, 0);
            return cycles.max(0) as u64;
        }
        if self.halt {
            return 0;
        }
        let cycles = if self.op & 2 != 0 {
            0x100 - i32::from(self.timer & 0xFF)
        } else {
            0x8000 - i32::from(self.timer)
        };
        self.timer = 0;
        let size = i32::from(self.scale ^ 0xFF);
        let dx = (i32::from((self.dvx >> 3) ^ self.x_xor) - 0x200) * size;
        let dy = (i32::from((self.dvy >> 3) ^ 0x200) - 0x200) * size;
        let level = match (self.model, self.int_latch >> 1) {
            (Model::StarWars, share) => ((u16::from(share) * u16::from(self.intensity)) >> 3) as u8,
            (_, 1) => self.intensity << 4,
            (_, own) => own << 5,
        };
        if self.model == Model::Havoc && self.sparkle {
            for _ in 0..cycles / 8 {
                self.x = self.x.wrapping_add(dx / 2);
                self.y = self.y.wrapping_sub(dy / 2);
                let b = self.sparkle_bits;
                let pick = (b & 1) << 3 | (b >> 2 & 1) << 2 | (b >> 4 & 1) << 1 | (b >> 6 & 1);
                let rgb = havoc_colour(self.colours[usize::from(0xF + pick)]);
                self.point(rgb, level);
                let next = (b >> 6 ^ b >> 5 ^ 1) & 1 | b << 1;
                self.sparkle_bits = if next & 0x7F == 0x7F { 0 } else { next };
            }
        } else {
            self.x = self.x.wrapping_add(dx.wrapping_mul(cycles) >> 4);
            self.y = self.y.wrapping_sub(dy.wrapping_mul(cycles) >> 4);
            let rgb = match self.model {
                Model::Boxed => [255; 3],
                Model::Colour | Model::StarWars => {
                    [4, 2, 1].map(|gun| if self.colour & gun != 0 { 255 } else { 0 })
                }
                Model::Tempest => tempest_colour(self.colours[usize::from(self.colour & 15)]),
                Model::Havoc => havoc_colour(self.colours[usize::from(self.colour & 15)]),
            };
            self.point(rgb, level);
        }
        cycles.max(0) as u64
    }

    fn point(&mut self, rgb: [u8; 3], level: u8) {
        let mut at = (self.x, self.y);
        if self.flip.0 {
            at.0 = self.middle.0.wrapping_mul(2).wrapping_sub(at.0);
        }
        if self.flip.1 {
            at.1 = self.middle.1.wrapping_mul(2).wrapping_sub(at.1);
        }
        if self.model == Model::Tempest {
            at = (
                at.1.wrapping_sub(self.middle.1).wrapping_add(self.middle.0),
                at.0.wrapping_sub(self.middle.0).wrapping_add(self.middle.1),
            );
        }
        self.strokes.to(at, rgb, level, 0);
    }
}

/// The guns that a colour's bits drive, which are active low: Tempest has a second, weak bit for red.
fn tempest_colour(data: u8) -> [u8; 3] {
    let on = |bit: u8, v: u8| if data >> bit & 1 == 0 { v } else { 0 };
    [on(1, 0xF3) + on(0, 0x0C), on(3, 0xF3), on(2, 0xF3)]
}

/// Major Havoc's, with a weaker red bit too.
fn havoc_colour(data: u8) -> [u8; 3] {
    let on = |bit: u8, v: u8| if data >> bit & 1 == 0 { v } else { 0 };
    [on(3, 0xCB) + on(2, 0x34), on(1, 0xCB), on(0, 0xCB)]
}

impl Stateful for Avg {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"AAVG", 1, |io, _| {
            self.pc.state(io);
            self.sp.state(io);
            self.dvx.state(io);
            self.dvy.state(io);
            self.dvy12.state(io);
            self.stack.state(io);
            self.data.state(io);
            self.latch.state(io);
            self.timer.state(io);
            self.scale.state(io);
            self.bin_scale.state(io);
            self.intensity.state(io);
            self.int_latch.state(io);
            self.colour.state(io);
            self.op.state(io);
            self.halt.state(io);
            self.x.state(io);
            self.y.state(io);
            self.x_xor.state(io);
            self.time.state(io);
            self.halted.state(io);
            self.flip.state(io);
            self.colours.state(io);
            self.corner_held.state(io);
            self.corners.state(io);
            self.sparkle.state(io);
            self.sparkle_bits.state(io);
            self.page.state(io);
            self.edge_held.state(io);
            self.strokes.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_vector_is_drawn_in_less_time_to_the_same_place() {
        let drawn = |dx: u16, shifts: u32| {
            let mut a = Avg::new(Model::Colour, &[], 480, 440);
            (a.x, a.y) = a.middle;
            a.dvx = dx;
            a.op = 0;
            a.scale = 0;
            a.int_latch = 0xE;
            a.normalise();
            assert_eq!(a.timer.count_ones(), shifts, "{dx:04X}");
            let cycles = a.strobe3();
            (a.x - a.middle.0, cycles)
        };
        let (long, slow) = drawn(0x0800, 0);
        let (short, quick) = drawn(0x0100, 3);
        assert_eq!(long, short * 8);
        assert_eq!(slow, quick * 8);
    }

    #[test]
    fn a_list_that_jumps_to_its_start_is_a_picture() {
        let mut a = Avg::new(Model::Tempest, &[], 580, 570);
        a.strokes.to((5, 5), [255; 3], 100, 0);
        a.op = 5;
        a.dvy = 0;
        a.strobe2();
        assert_eq!(a.strokes.whole().len(), 1);
        assert_eq!(a.pc, 0);
    }
}
