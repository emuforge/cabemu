//! The Cinematronics CPU: a processor of TTL chips with two 12-bit accumulators, whose flags come one
//! or two instructions late and whose `DV` draws a line.
//!
//! Ported from MAME 0.289's `src/devices/cpu/ccpu/ccpu.cpp` (`BSD-3-Clause`, Aaron Giles, after Zonn
//! Moore's documentation).

use forge_state::{StateIo, Stateful};

/// What the processor is connected to. `at` is the cycle at which the instruction starts.
pub trait Bus {
    /// A byte of the program.
    fn program(&self, address: u16) -> u8;
    /// An input bit, 0 to 23.
    fn input(&mut self, port: u8, at: u64) -> bool;
    /// An output bit, 0 to 7.
    fn output(&mut self, port: u8, level: bool, x: i16, at: u64);
    /// What `JMI` asks of outside, when the jumper does not give it the sign: whether the stick is
    /// past `x`.
    fn outside(&mut self, x: i16) -> bool;
    /// A line from one place to another, and how many times `NV` doubled it.
    fn line(&mut self, from: (i16, i16), to: (i16, i16), shift: u8);
}

/// The processor.
#[derive(Clone, Debug)]
pub struct Cpu {
    pc: u16,
    /// The accumulators, A and B, and which one the next instruction uses.
    acc: [u16; 2],
    b: bool,
    i: u16,
    j: u16,
    p: u16,
    x: i16,
    y: i16,
    t: u8,
    /// The RAM.
    pub ram: [u16; 256],
    /// The last value of A, the inverse of the last sum, and the two last values compared.
    a0: u16,
    no_carry: u16,
    compared: [u16; 2],
    /// The accumulator whose sign `JMI` sees, and the two that follow it.
    minus: [u16; 3],
    waiting: bool,
    watchdog: u8,
    /// `JMI` sees the sign of the accumulator (the jumper), not something outside.
    jumper: bool,
    cycles: u64,
}

const fn half(v: u16) -> u16 {
    v >> 1 | v & 0x800
}

/// A 12-bit number's value.
const fn signed(v: u16) -> i16 {
    (v << 4) as i16 >> 4
}

impl Cpu {
    /// A processor at power on.
    pub fn new(jumper: bool) -> Self {
        Self {
            pc: 0,
            acc: [0; 2],
            b: false,
            i: 0,
            j: 0,
            p: 0,
            x: 0,
            y: 0,
            t: 0,
            ram: [0; 256],
            a0: 0,
            no_carry: 0,
            compared: [0, 1],
            minus: [0; 3],
            waiting: false,
            watchdog: 0,
            jumper,
            cycles: 0,
        }
    }

    /// Cycles since power on.
    pub fn cycles(&self) -> u64 {
        self.cycles
    }

    fn reset(&mut self) {
        *self = Self { ram: self.ram, cycles: self.cycles, ..Self::new(self.jumper) };
    }

    /// The monitor's frame: it ends `FRM`'s wait, and the third one since `CST` starts the program
    /// again.
    pub fn frame(&mut self) {
        self.waiting = false;
        self.watchdog += 1;
        if self.watchdog >= 3 {
            self.reset();
        }
    }

    #[inline(always)]
    fn at_i(&self) -> u16 {
        self.ram[usize::from(self.i & 0xFF)]
    }

    /// Gives the accumulator a new value, and the flags what they come from.
    #[inline(always)]
    fn load(&mut self, sum: u16, with: u16) {
        self.a0 = self.acc[0];
        self.compared = [self.acc[usize::from(self.b)], with & 0xFFF];
        self.no_carry = !sum;
        self.acc[usize::from(self.b)] = sum & 0xFFF;
    }

    #[inline(always)]
    fn add(&mut self, with: u16) {
        self.load(self.acc[usize::from(self.b)].wrapping_add(with), with);
    }

    #[inline(always)]
    fn subtract(&mut self, with: u16) {
        let sum = self.acc[usize::from(self.b)].wrapping_add(with ^ 0xFFF).wrapping_add(1);
        self.load(sum, with);
    }

    /// Runs up to the cycle `until`, or to a wait for the frame.
    pub fn run(&mut self, bus: &mut impl Bus, until: u64) {
        while self.cycles < until {
            if self.waiting {
                self.cycles = until;
                return;
            }
            self.step(bus);
        }
    }

    #[allow(clippy::too_many_lines)]
    #[inline(always)]
    fn step(&mut self, bus: &mut impl Bus) {
        self.minus[0] = self.minus[1];
        self.minus[1] = self.minus[2];
        let op = bus.program(self.pc);
        let at = self.cycles;
        self.pc = self.pc.wrapping_add(1);
        let n = u16::from(op & 15);
        let direct = self.p << 4 | n;
        let now = usize::from(self.b);
        // The instructions' second byte.
        macro_rules! next {
            () => {{
                let v = bus.program(self.pc);
                self.pc = self.pc.wrapping_add(1);
                u16::from(v)
            }};
        }
        let cycles = match op {
            // LDAI
            0x00..=0x0F => {
                self.load(n << 8, n << 8);
                1
            }
            // INP
            0x10..=0x1F => {
                let port = if self.b { 16 + (op & 7) } else { op & 15 };
                let v = u16::from(bus.input(port, at));
                self.load(v, v);
                1
            }
            // A8I, A4I
            0x20 => {
                let v = next!();
                self.add(v);
                3
            }
            0x21..=0x2F => {
                self.add(n);
                1
            }
            // S8I, S4I
            0x30 => {
                let v = next!();
                self.subtract(v);
                3
            }
            0x31..=0x3F => {
                self.subtract(n);
                1
            }
            // LPAI
            0x40..=0x4F => {
                let v = next!();
                self.j = n | v & 0xF0 | (v & 15) << 8;
                3
            }
            // The jumps; those up to SSA use B next.
            0x50..=0x5F => {
                let taken = match op & 7 {
                    0 => op == 0x58,
                    1 if self.jumper => self.minus[0] & 0x800 != 0,
                    1 => bus.outside(self.x),
                    3 => self.compared[1] < self.compared[0],
                    4 => self.compared[1] == self.compared[0],
                    5 => self.no_carry & 0x1000 != 0,
                    6 => self.a0 & 1 != 0,
                    _ => false,
                };
                let cycles = if op == 0x50 {
                    // T4K
                    self.pc = (self.p << 12).wrapping_add(self.j);
                    4
                } else if taken {
                    self.pc = (self.pc.wrapping_sub(1) & 0xF000).wrapping_add(self.j);
                    4
                } else {
                    2
                };
                self.cycles += cycles;
                self.minus[2] = self.acc[now];
                self.b = op < 0x58 && !self.b;
                return;
            }
            // ADD, SUB
            0x60..=0x6F => {
                self.i = direct;
                self.add(self.at_i());
                3
            }
            0x70..=0x7F => {
                self.i = direct;
                self.subtract(self.at_i());
                3
            }
            // SETP
            0x80..=0x8F => {
                self.p = n;
                1
            }
            // OUT
            0x90..=0x9F => {
                if !self.b {
                    bus.output(op & 7, self.acc[0] & 1 == 0, self.x, at);
                }
                1
            }
            // LDA
            0xA0..=0xAF => {
                self.i = direct;
                self.load(self.at_i(), self.at_i());
                3
            }
            // TST: what SUB does to the flags. The sign it leaves is not the one JMI sees.
            0xB0..=0xBF => {
                self.i = direct;
                let kept = self.acc[now];
                self.subtract(self.at_i());
                self.acc[now] = kept;
                3
            }
            // WS
            0xC0..=0xCF => {
                self.i = direct;
                self.i = self.at_i() & 0xFF;
                3
            }
            // STA
            0xD0..=0xDF => {
                self.i = direct;
                self.ram[usize::from(direct & 0xFF)] = self.acc[now];
                3
            }
            // DV
            0xE0 => {
                let stop = |a: u16, from: i16| {
                    (i32::from(signed(a).wrapping_sub(from)) >> self.t) as i16 + from
                };
                let to = (stop(self.acc[0], self.x), stop(self.acc[1], self.y));
                bus.line((self.x, self.y), to, self.t);
                // The beam's place is in the accumulators after it, which QB-3 shows.
                self.acc = [self.x as u16 & 0xFFF, self.y as u16 & 0xFFF];
                1
            }
            // LPAP
            0xE1 => {
                self.j = self.at_i();
                3
            }
            // WSP
            0xF1 => {
                self.i = self.at_i() & 0xFF;
                3
            }
            // LKP
            0xE2 | 0xF2 => {
                let from = (self.pc.wrapping_sub(1) & 0xF000).wrapping_add(self.acc[now]);
                let v = u16::from(bus.program(from));
                self.load(v, v);
                self.pc = self.pc.wrapping_add(1);
                7
            }
            0xE3 | 0xF3 => {
                self.multiply();
                self.b = false;
                self.cycles += 2;
                return;
            }
            // NV
            0xE4 | 0xF4 => {
                self.t = 0;
                let room = |v: u16| matches!(v & 0xA00, 0 | 0xA00);
                while room(self.acc[0]) && room(self.acc[1]) && self.t < 16 {
                    self.acc = self.acc.map(|v| v << 1 & 0xFFF);
                    self.t += 1;
                }
                1 + u64::from(self.t)
            }
            // FRM: a second one right after it is not another wait.
            0xE5 | 0xF5 => {
                self.waiting = true;
                if bus.program(self.pc) == op {
                    self.pc = self.pc.wrapping_add(1);
                }
                1
            }
            // STAP
            0xE6 | 0xF6 => {
                self.ram[usize::from(self.i & 0xFF)] = self.acc[now];
                2
            }
            // ADDP, and CST, which also feeds the watchdog
            0xE7 | 0xF7 => {
                if op == 0xF7 {
                    self.watchdog = 0;
                }
                self.add(self.at_i());
                2
            }
            // SUBP
            0xE8 | 0xF8 => {
                self.subtract(self.at_i());
                3
            }
            // ANDP
            0xE9 | 0xF9 => {
                let v = self.at_i();
                self.load(self.acc[now] & v, v);
                2
            }
            // LDAP
            0xEA | 0xFA => {
                self.load(self.at_i(), self.at_i());
                2
            }
            // SHR, SHL, ASR, SHRB, SHLB: the carry is that of a sum with the instruction's own bits.
            0xEB..=0xEF | 0xFB..=0xFF => {
                let own = n << 8 | u16::from(op & 0xF0) | n;
                let carry = self.acc[now].wrapping_add(own) & 0x1000;
                let [a, b] = self.acc;
                let v = match op & 15 {
                    0xB if self.b => half(b),
                    0xB => a >> 1,
                    0xC => self.acc[now] << 1 & 0xFFF,
                    0xD => half(self.acc[now]),
                    0xE if self.b => half(b),
                    0xE => {
                        self.acc[1] = half(b);
                        a >> 1 | b << 11 & 0x800
                    }
                    _ if self.b => b << 1 & 0xFFF,
                    _ => {
                        self.acc[1] = b << 1 & 0xFFF;
                        a << 1 & 0xFFF
                    }
                };
                // ASR leaves no carry.
                self.load(if op & 15 == 0xD { v } else { v | carry }, own & 0xFFF);
                1
            }
            // IV
            0xF0 => {
                (self.x, self.y) = (signed(self.acc[0]), signed(self.acc[1]));
                1
            }
        };
        self.cycles += cycles;
        self.minus[2] = self.acc[now];
        self.b = false;
    }

    /// MUL: one step of a multiplication.
    fn multiply(&mut self) {
        let v = self.at_i();
        let [a, b] = self.acc;
        self.a0 = a;
        self.compared[1] = v & 0xFFF;
        let sum;
        if self.b {
            self.compared[0] = b;
            self.acc[1] = half(b);
            sum = half(b).wrapping_add(v);
            if a & 1 != 0 {
                self.acc[1] = sum & 0xFFF;
            }
        } else {
            self.acc = [a >> 1 | b << 11 & 0x800, half(b)];
            if a & 1 != 0 {
                self.compared[0] = b;
                sum = half(b).wrapping_add(v);
                self.acc[1] = sum & 0xFFF;
            } else {
                self.compared[0] = a;
                sum = a.wrapping_add(v);
            }
        }
        self.no_carry = !sum;
        self.minus[2] = self.acc[usize::from(self.b)];
    }
}

impl Stateful for Cpu {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CCPU", 1, |io, _| {
            self.pc.state(io);
            self.acc.state(io);
            self.b.state(io);
            self.i.state(io);
            self.j.state(io);
            self.p.state(io);
            self.x.state(io);
            self.y.state(io);
            self.t.state(io);
            self.ram.state(io);
            self.a0.state(io);
            self.no_carry.state(io);
            self.compared.state(io);
            self.minus.state(io);
            self.waiting.state(io);
            self.watchdog.state(io);
            self.cycles.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Wires {
        program: Vec<u8>,
        outputs: Vec<(u8, bool)>,
    }

    impl Bus for Wires {
        fn program(&self, address: u16) -> u8 {
            self.program.get(usize::from(address)).copied().unwrap_or(0x21)
        }

        fn input(&mut self, port: u8, _at: u64) -> bool {
            port == 3
        }

        fn output(&mut self, port: u8, level: bool, _x: i16, _at: u64) {
            self.outputs.push((port, level));
        }

        fn outside(&mut self, _x: i16) -> bool {
            false
        }

        fn line(&mut self, _from: (i16, i16), _to: (i16, i16), _shift: u8) {}
    }

    fn after(program: &[u8], steps: usize) -> Cpu {
        let mut bus = Wires { program: program.to_vec(), ..Wires::default() };
        let mut cpu = Cpu::new(true);
        (0..steps).for_each(|_| cpu.step(&mut bus));
        cpu
    }

    #[test]
    fn sums_are_of_twelve_bits_and_inputs_are_one() {
        // LDAI 1, A8I 23, S4I 4.
        assert_eq!(after(&[0x01, 0x20, 0x23, 0x34], 3).acc[0], 0x11F);
        // LDAI F, A8I FF, A4I 1: past the top.
        assert_eq!(after(&[0x0F, 0x20, 0xFF, 0x21], 3).acc[0], 0);
        assert_eq!(after(&[0x13], 1).acc[0], 1);
        assert_eq!(after(&[0x14], 1).acc[0], 0);
    }

    #[test]
    fn a_jump_sees_the_comparison_before_it_and_turns_to_the_other_accumulator() {
        // LPAI 020, LDAI 5 twice, then JEQ: equal only after the second.
        let jump = |loads: &[u8]| {
            let mut p = vec![0x40, 0x02];
            p.extend(loads);
            p.push(0x54);
            let cpu = after(&p, loads.len() + 2);
            (cpu.pc, cpu.b)
        };
        assert_eq!(jump(&[0x05]), (4, true));
        assert_eq!(jump(&[0x05, 0x05]), (0x200, true));
    }

    #[test]
    fn the_third_frame_without_a_sign_of_life_starts_the_program_again() {
        let mut cpu = after(&[], 5);
        assert_eq!(cpu.pc, 5);
        cpu.frame();
        cpu.frame();
        assert_eq!(cpu.pc, 5);
        cpu.frame();
        assert_eq!(cpu.pc, 0);
    }
}
