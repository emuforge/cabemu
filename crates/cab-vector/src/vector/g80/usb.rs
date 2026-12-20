//! Sega's Universal Sound Board: an 8035 that the main processor loads its program into, three 8253
//! timers, nine DACs that set their levels, and noise through filters that the timers tune.
//!
//! Ported from MAME 0.289's `src/mame/sega/segausb.cpp` (`BSD-3-Clause`, Aaron Giles). Its sound
//! steps each clock of the 2 MHz; here the same filters go over as many clocks at once as nothing
//! changes in. The noise's own filter is worked out from the parts in `nl_segausb.cpp` (`CC0-1.0`,
//! Aaron Giles), and an 8253 with an odd count in mode 3 has the period its data sheet gives.

use forge_mcs48::{Bus, Cpu, Model};
use forge_state::{StateIo, Stateful};

use crate::circuit::Circuit;

/// The board's crystal divided by 3, which the sound runs on.
pub const CLOCK: u64 = 2_000_000;
/// Those clocks in five machine cycles of the 8035 (6 MHz / 15): the board's time is counted in
/// 2 MHz clocks, 5 to a cycle.
const CYCLE: u64 = 5;
/// Clocks in a sample.
const STEP: u32 = 32;
/// Samples a second.
pub const RATE: u32 = CLOCK as u32 / STEP;
/// Clocks between two counts of the counter that T1 shows a bit of.
const T1_STEP: u64 = 256;

/// The share of full scale that a volt at the mixer makes.
const VOLT: f64 = 0.1 * 255.0 / 100.0 / 3.9;

/// One of an 8253's three counters.
#[derive(Clone, Copy, Debug, Default)]
struct Counter {
    /// Waits for its count.
    holding: bool,
    /// Which bytes of a count are written: 1 the low one, 2 the high one, 3 both.
    bytes: u8,
    second: bool,
    low: u8,
    mode: u8,
    count: u16,
    out: bool,
    /// Clocks until the output turns.
    left: u32,
}

impl Counter {
    fn control(&mut self, value: u8) {
        self.holding = true;
        self.bytes = value >> 4 & 3;
        self.mode = value >> 1 & 7;
        self.second = false;
        self.out = self.mode == 1;
        self.left = 0;
    }

    fn write(&mut self, value: u8) {
        self.count = match (self.bytes, self.second) {
            (1, _) => u16::from(value),
            (2, _) => u16::from(value) << 8,
            (3, false) => {
                self.low = value;
                self.second = true;
                return;
            }
            (3, true) => {
                self.second = false;
                u16::from_le_bytes([self.low, value])
            }
            _ => return,
        };
        if std::mem::take(&mut self.holding) {
            self.left = 1;
        }
    }

    /// Of the next `clocks` of the board, of which the counter sees one in `each`, how many its
    /// output is high.
    fn square(&mut self, mut clocks: u32, each: u32) -> u32 {
        if self.holding || self.mode & 3 != 3 {
            return if self.out { clocks } else { 0 };
        }
        let mut high = 0;
        while clocks > 0 {
            let n = clocks.min(self.left);
            if self.out {
                high += n;
            }
            clocks -= n;
            self.left -= n;
            if self.left == 0 {
                self.out = !self.out;
                let count = if self.count == 0 { 0x10000 } else { u32::from(self.count) };
                // With an odd count the high half is a clock longer.
                self.left = ((count + u32::from(self.out)) / 2).max(1) * each;
            }
        }
        high
    }
}

impl Stateful for Counter {
    fn state(&mut self, io: &mut StateIo) {
        self.holding.state(io);
        self.bytes.state(io);
        self.second.state(io);
        self.low.state(io);
        self.mode.state(io);
        self.count.state(io);
        self.out.state(io);
        self.left.state(io);
        if self.mode & 3 == 3 && !self.holding {
            self.left = self.left.max(1);
        }
    }
}

/// An 8253 with its three DACs.
#[derive(Clone, Copy, Debug, Default)]
struct Group {
    counters: [Counter; 3],
    levels: [u8; 3],
    /// The noise filter comes after the mixer instead of before it.
    after: bool,
    /// What the capacitors behind the two tones hold.
    tones: [f64; 2],
    /// The noise filter's two capacitors.
    filter: [f64; 2],
    /// Clocks that the one-shot has left to run.
    shot: u32,
}

impl Stateful for Group {
    fn state(&mut self, io: &mut StateIo) {
        for c in &mut self.counters {
            c.state(io);
        }
        self.levels.state(io);
        self.after.state(io);
        self.tones.state(io);
        self.filter.state(io);
        self.shot.state(io);
    }
}

/// What is left of a capacitor's charge after a number of clocks.
struct Decay([f64; STEP as usize + 1]);

impl Decay {
    fn new(ohms: f64, farads: f64) -> Self {
        Self(std::array::from_fn(|n| (-(n as f64) / (ohms * farads * CLOCK as f64)).exp()))
    }
}

struct Sound {
    groups: [Group; 3],
    noise: Circuit,
    /// The noise in volts over this sample.
    hiss: f64,
    /// Clocks played, and those of this sample.
    played: u64,
    within: u32,
    sum: f64,
    /// What the output's capacitor holds.
    rest: f64,
    tone: Decay,
    last: Decay,
    /// The noise filter's capacitors with the one-shot's output low and high.
    gates: [[Decay; 2]; 2],
    out: Vec<i16>,
}

impl Sound {
    fn new() -> Self {
        let noise = Circuit::new(include_str!("../../netlists/usb_noise.net"), RATE, &[]);
        Self {
            groups: [Group::default(); 3],
            noise: noise.expect("the noise filter's netlist is read"),
            hiss: 0.0,
            played: 0,
            within: 0,
            sum: 0.0,
            rest: 0.0,
            tone: Decay::new(10e3, 1e-6),
            last: Decay::new(100e3, 4.7e-6),
            gates: [100e3, 1e3].map(|r| [Decay::new(r, 1e-8), Decay::new(2.0 * r, 1e-8)]),
            out: Vec::with_capacity(2048),
        }
    }

    fn play_to(&mut self, clock: u64) {
        while self.played < clock {
            let n = (clock - self.played).min(u64::from(STEP - self.within)) as u32;
            if self.within == 0 {
                self.hiss = self.noise.step();
            }
            self.sum += self.mix(n) * f64::from(n);
            self.played += u64::from(n);
            self.within += n;
            if self.within == STEP {
                self.within = 0;
                let v = std::mem::take(&mut self.sum) / f64::from(STEP) - self.rest;
                self.rest += v * (1.0 - self.last.0[STEP as usize]);
                self.out.push((v * VOLT * 32_767.0).clamp(-32_768.0, 32_767.0) as i16);
            }
        }
    }

    /// The mixer's voltage over the next `n` clocks.
    #[inline(always)]
    fn mix(&mut self, n: u32) -> f64 {
        // The one-shots start at every other sample.
        let starts = self.played & u64::from(2 * STEP - 1) == 0;
        let at = n as usize;
        let mut sum = 0.0;
        for g in &mut self.groups {
            let mut tones = 0.0;
            for i in 0..2 {
                let high = g.counters[i].square(n, 2);
                let mean = 3.9 * f64::from(high) / f64::from(n);
                let held = &mut g.tones[i];
                tones += (mean - *held) * f64::from(g.levels[i]) / 255.0;
                *held += (mean - *held) * (1.0 - self.tone.0[at]);
            }
            let c = &mut g.counters[2];
            let high = if c.mode == 1 && !c.holding {
                if starts {
                    g.shot = if c.count == 0 { 0x10000 } else { u32::from(c.count) };
                }
                let low = g.shot.min(n);
                g.shot -= low;
                n - low
            } else {
                c.square(n, 1)
            };
            let loud = f64::from(g.levels[2]) / 255.0 * (100.0 / 33.0);
            let into = if g.after { -(tones - self.hiss * loud) } else { self.hiss };
            let was = g.filter[1];
            for (out, clocks) in [(0, n - high), (1, high)] {
                let [a, b] = &self.gates[out];
                let (a, b) = (a.0[clocks as usize], b.0[clocks as usize]);
                // The second resistor is twice the first, so its stage lags with this difference.
                let (first, second) = (g.filter[0] - into, g.filter[1] - into);
                g.filter = [into + first * a, into + second * b + first * (b - a)];
            }
            let filtered = (was + g.filter[1]) * 0.5 * 1.56;
            sum += if g.after { filtered } else { tones - filtered * loud };
        }
        sum
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        for g in &mut self.groups {
            g.state(io);
        }
        self.noise.state(io);
        self.hiss.state(io);
        self.played.state(io);
        self.within.state(io);
        self.sum.state(io);
        self.rest.state(io);
        self.within %= STEP;
    }
}

struct Wires {
    program: Box<[u8; 0x1000]>,
    ram: Box<[u8; 0x400]>,
    /// The clock at which the 8035's cycle 0 would have been.
    from: u64,
    latch: u8,
    out_latch: u8,
    p2: u8,
    /// The counter behind T1, and how many of its steps have passed.
    t1: u8,
    t1_steps: u64,
    sound: Sound,
}

impl Wires {
    fn count(&mut self, at: u64) {
        let steps = (self.from + at * CYCLE) / T1_STEP;
        if self.p2 & 0x80 == 0 {
            self.t1 = self.t1.wrapping_add((steps - self.t1_steps) as u8);
        }
        self.t1_steps = steps;
    }

    fn port_2(&mut self, value: u8, at: u64) {
        self.count(at);
        let was = std::mem::replace(&mut self.p2, value);
        self.out_latch = value << 1 & 0x80 | self.out_latch & 0x7F;
        if value & 0x40 == 0 {
            self.latch = 0;
        }
        if was & 0x80 != 0 && value & 0x80 == 0 {
            self.t1 = 0;
        }
    }
}

impl Bus for Wires {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.program[usize::from(address & 0xFFF)]
    }

    fn read_external(&mut self, address: u8, _at: u64) -> u8 {
        self.ram[usize::from(self.p2 & 3) << 8 | usize::from(address)]
    }

    fn write_external(&mut self, address: u8, value: u8, at: u64) {
        let a = usize::from(self.p2 & 3) << 8 | usize::from(address);
        self.ram[a] = value;
        if a >= 0x18 {
            return;
        }
        self.sound.play_to(self.from + at * CYCLE);
        let g = &mut self.sound.groups[a >> 3];
        match a & 7 {
            3 => {
                if let Some(c) = g.counters.get_mut(usize::from(value >> 6)) {
                    c.control(value);
                }
            }
            i @ 0..3 => g.counters[i].write(value),
            7 => g.after = value & 1 != 0,
            i => g.levels[i - 4] = value,
        }
    }

    fn input(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        if port == 1 { self.latch & 0x7F } else { latch }
    }

    fn output(&mut self, port: u8, value: u8, at: u64) {
        if port == 2 {
            self.port_2(value, at);
        } else {
            self.out_latch = self.out_latch & 0xFE | value >> 7;
        }
    }

    fn t1(&mut self, at: u64) -> bool {
        self.count(at);
        self.t1 & 0x10 != 0
    }

    fn t1_falls(&mut self, from: u64, to: u64) -> u32 {
        self.count(from);
        let was = self.t1 >> 5;
        self.count(to);
        u32::from(was != self.t1 >> 5)
    }
}

/// The board.
pub struct Usb {
    cpu: Cpu,
    wires: Wires,
    /// The main processor holds the 8035 in reset, and can write its program.
    held: bool,
    /// The clock the board has come to.
    now: u64,
}

impl Usb {
    /// The board at power on, its processor held.
    pub fn new() -> Self {
        Self {
            cpu: Cpu::new(Model::I8048),
            wires: Wires {
                program: Box::new([0; 0x1000]),
                ram: Box::new([0; 0x400]),
                from: 0,
                latch: 0,
                out_latch: 0x81,
                p2: 0xFF,
                t1: 0,
                t1_steps: 0,
                sound: Sound::new(),
            },
            held: true,
            now: 0,
        }
    }

    /// Starts a frame of sound.
    pub fn begin_frame(&mut self) {
        self.wires.sound.out.clear();
    }

    /// Runs up to the board's clock `clock`.
    pub fn run_to(&mut self, clock: u64) {
        if clock <= self.now {
            return;
        }
        self.now = clock;
        if !self.held {
            let until = (clock - self.wires.from) / CYCLE;
            self.cpu.run(&mut self.wires, until);
        }
    }

    /// What the main processor reads.
    pub fn status(&mut self, clock: u64) -> u8 {
        self.run_to(clock);
        self.wires.out_latch & 0x81 | self.wires.latch & 0x7E
    }

    /// A command from the main processor; its top bit holds the 8035 in reset.
    pub fn command(&mut self, value: u8, clock: u64) {
        self.run_to(clock);
        let hold = value & 0x80 != 0;
        if hold && !self.held {
            self.cpu.reset();
            let at = self.cpu.cycles();
            self.wires.output(1, 0xFF, at);
            self.wires.port_2(0xFF, at);
        } else if !hold && self.held {
            self.wires.from = self.now.saturating_sub(self.cpu.cycles() * CYCLE);
        }
        self.held = hold;
        // While P2 bit 6 is low the latch is held clear.
        self.wires.latch = if self.wires.p2 & 0x40 == 0 { value & 0x80 } else { value };
    }

    /// Reads the program RAM.
    pub fn read(&self, address: u16) -> u8 {
        self.wires.program[usize::from(address & 0xFFF)]
    }

    /// Writes the program RAM, which takes it only while the 8035 is held.
    pub fn write(&mut self, address: u16, value: u8) {
        if self.wires.latch & 0x80 != 0 {
            self.wires.program[usize::from(address & 0xFFF)] = value;
        }
    }

    /// The frame's samples up to now.
    pub fn samples(&mut self) -> &[i16] {
        self.wires.sound.play_to(self.now);
        &self.wires.sound.out
    }
}

impl Stateful for Usb {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SUSB", 1, |io, _| {
            self.cpu.state(io);
            let w = &mut self.wires;
            w.program.state(io);
            w.ram.state(io);
            w.from.state(io);
            w.latch.state(io);
            w.out_latch.state(io);
            w.p2.state(io);
            w.t1.state(io);
            w.t1_steps.state(io);
            w.sound.state(io);
            self.held.state(io);
            self.now.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_conditional_jump_stays_in_the_page_of_its_second_byte() {
        // MOV A,#1; JMP 0x5C3; there a JNZ to 0x5D7, which goes nowhere further. forge-mcs48 keeps the
        // jump out of line for this.
        let mut usb = Usb::new();
        usb.command(0x80, 0);
        let code: [(u16, &[u8]); 3] =
            [(0x000, &[0x23, 0x01, 0xA4, 0xC3]), (0x5C3, &[0x96, 0xD7]), (0x5D7, &[0xA4, 0xD7])];
        for (at, bytes) in code {
            for (i, b) in bytes.iter().enumerate() {
                usb.write(at + i as u16, *b);
            }
        }
        usb.command(0x00, 0);
        usb.run_to(CLOCK / 1000);
        assert_eq!(usb.cpu.pc, 0x5D7);
    }

    #[test]
    fn a_counter_in_mode_3_has_the_period_of_its_count() {
        for count in [100u16, 101, 4] {
            let mut c = Counter::default();
            c.control(0x36);
            let [low, high] = count.to_le_bytes();
            c.write(low);
            c.write(high);
            c.square(1, 2);
            let mut turns = 0;
            let mut was = c.out;
            for _ in 0..u32::from(count) * 200 {
                c.square(1, 2);
                turns += u32::from(c.out != was);
                was = c.out;
            }
            assert_eq!(turns, 200, "{count}");
        }
    }

    #[test]
    fn the_filters_come_out_the_same_in_one_go_and_in_parts() {
        let mut g = Sound::new();
        g.groups[0].counters[2].control(0x92);
        g.groups[0].counters[2].write(20);
        g.groups[0].levels = [0, 0, 255];
        g.hiss = 1.0;
        let mut h = Sound::new();
        h.groups = g.groups;
        h.hiss = 1.0;
        for _ in 0..50 {
            g.mix(32);
            g.played += 32;
            for n in [7, 13, 12] {
                h.mix(n);
                h.played += u64::from(n);
            }
        }
        let (a, b) = (g.groups[0].filter, h.groups[0].filter);
        assert!((a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9, "{a:?} {b:?}");
        assert!(a[1] > 0.5);
    }
}
