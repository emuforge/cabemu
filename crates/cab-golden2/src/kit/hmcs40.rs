//! Hitachi's HMCS44, a 4-bit microcontroller of 1980: the HD44801 of Alpha Denshi's 8201 family.
//!
//! Port of MAME 0.289's `src/devices/cpu/hmcs40/hmcs40.cpp` and `hmcs40op.cpp` by hap (BSD-3-Clause).
//! Time is in machine cycles of four clocks. The low six bits of the program counter are a shift
//! register.

use forge_state::{StateIo, Stateful};

use crate::state_all;

/// What the pins are connected to.
pub trait Pins {
    /// The levels on port `n`, 0 to 3.
    fn read(&mut self, n: usize) -> u8;
    /// A program wrote `value` to port `n`.
    fn write(&mut self, n: usize, value: u8);
    /// The sixteen single lines changed.
    fn lines(&mut self, value: u16);
}

const PC: u16 = 0x7FF;
/// The RAM behind each address: 160 digits, some of them at several places.
const fn place(address: u8) -> usize {
    (if address & 0x80 == 0 { address } else { address & 0xCF }) as usize
}

/// The processor.
#[derive(Clone, Debug)]
pub struct Cpu {
    rom: Box<[u16; 0x1000]>,
    ram: [u8; 0x100],
    stack: [u16; 4],
    op: u16,
    last: u16,
    pc: u16,
    /// The bits that LPU has ready for the next branch.
    upper: u16,
    a: u8,
    b: u8,
    x: u8,
    spx: u8,
    y: u8,
    spy: u8,
    status: bool,
    carry: bool,
    /// The counter, its prescaler, and whether it counts the second interrupt pin.
    count: u8,
    scale: u8,
    counts_pin: bool,
    enabled: bool,
    /// Interrupts that wait: from the pins, and from the counter.
    asked: [bool; 2],
    masked: [bool; 3],
    pins: [bool; 2],
    /// The next instruction cannot be interrupted.
    held: bool,
    ports: [u8; 8],
    lines: u16,
    cycles: u64,
}

impl Cpu {
    /// A processor with its program, two bytes a word, after reset.
    pub fn new(program: &[u8]) -> Self {
        let rom = std::array::from_fn(|i| {
            program.get(i * 2..i * 2 + 2).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]) & 0x3FF)
        });
        Self {
            rom: Box::new(rom),
            ram: [0; 0x100],
            stack: [0; 4],
            op: 0,
            last: 0,
            pc: PC,
            upper: 0,
            a: 0,
            b: 0,
            x: 0,
            spx: 0,
            y: 0,
            spy: 0,
            status: true,
            carry: false,
            count: 0,
            scale: 0,
            counts_pin: false,
            enabled: false,
            asked: [false; 2],
            masked: [true; 3],
            pins: [false; 2],
            held: false,
            ports: [0xF; 8],
            lines: 0xFFFF,
            cycles: 0,
        }
    }

    /// The reset pin.
    pub fn reset(&mut self, bus: &mut impl Pins) {
        (self.pc, self.op, self.last) = (PC, 0, 0);
        (self.counts_pin, self.enabled, self.asked, self.masked) =
            (false, false, [false; 2], [true; 3]);
        (self.ports, self.lines) = ([0xF; 8], 0xFFFF);
        bus.lines(0xFFFF);
        (0..4).for_each(|n| bus.write(n, 0xF));
    }

    /// Machine cycles since power on.
    pub fn cycles(&self) -> u64 {
        self.cycles
    }

    /// The level of interrupt pin `n`.
    pub fn set_pin(&mut self, n: usize, high: bool) {
        if high && !self.pins[n] {
            if !std::mem::replace(&mut self.masked[n], true) {
                self.asked[0] = true;
            }
            if n == 1 && self.counts_pin {
                self.count_up();
            }
        }
        self.pins[n] = high;
    }

    fn count_up(&mut self) {
        self.count = (self.count + 1) & 15;
        if self.count == 0 && !std::mem::replace(&mut self.masked[2], true) {
            self.asked[1] = true;
        }
    }

    fn cycle(&mut self) {
        self.cycles += 1;
        self.scale = (self.scale + 1) & 0x3F;
        if self.scale == 0 && !self.counts_pin {
            self.count_up();
        }
    }

    fn push(&mut self) {
        self.stack.rotate_right(1);
        self.stack[0] = self.pc;
    }

    fn at(&self) -> usize {
        place(self.x << 4 | self.y)
    }

    fn get(&self) -> u8 {
        self.ram[self.at()]
    }

    fn put(&mut self, value: u8) {
        let at = self.at();
        self.ram[at] = value & 15;
    }

    fn exchange(&mut self) {
        if self.op & 1 != 0 {
            std::mem::swap(&mut self.x, &mut self.spx);
        }
        if self.op & 2 != 0 {
            std::mem::swap(&mut self.y, &mut self.spy);
        }
    }

    fn more_y(&mut self) {
        self.y = (self.y + 1) & 15;
        self.status = self.y != 0;
    }

    fn less_y(&mut self) {
        self.y = self.y.wrapping_sub(1) & 15;
        self.status = self.y != 15;
    }

    fn port_in(&mut self, bus: &mut impl Pins) -> u8 {
        let n = usize::from(self.op & 7);
        let pins = if n < 4 { bus.read(n) } else { 15 };
        pins & self.ports[n] & 15
    }

    fn port_out(&mut self, bus: &mut impl Pins, n: usize, value: u8) {
        if n < 6 {
            self.ports[n] = value & 15;
        }
        if n < 4 {
            bus.write(n, value & 15);
        }
    }

    fn line(&mut self, bus: &mut impl Pins, n: u8, high: bool) {
        self.lines = self.lines & !(1 << n) | u16::from(high) << n;
        bus.lines(self.lines);
    }

    fn table(&self) -> u16 {
        let digits = u16::from(self.a) | u16::from(self.b) << 4 | u16::from(self.carry) << 8;
        digits | (self.op & 7) << 9 | self.pc & !0x3F
    }

    /// Runs whole instructions until `until`.
    pub fn run(&mut self, bus: &mut impl Pins, until: u64) {
        while self.cycles < until {
            self.step(bus);
        }
    }

    fn step(&mut self, bus: &mut impl Pins) {
        // What LPU loaded counts an instruction later.
        if self.last & 0x7E0 == 0x340 {
            self.pc = (self.upper << 6 | self.pc & 0x3F) & PC;
        }
        self.last = self.op;
        let held = std::mem::take(&mut self.held);
        if self.enabled && self.asked != [false; 2] && !held {
            self.push();
            self.enabled = false;
            let outside = std::mem::take(&mut self.asked[0]);
            if !outside {
                self.asked[1] = false;
            }
            self.pc = 0x3F | u16::from(outside) << 6;
            self.cycle();
        }
        self.op = self.rom[usize::from(self.pc)];
        let low = self.pc & 0x3F;
        let fed = match low {
            0x1F => 1,
            0x3F => 0,
            _ => u16::from(low << 1 & 0x20 == low & 0x20),
        };
        self.pc = self.pc & !0x3F | (low << 1 | fed) & 0x3F;
        self.cycle();
        self.execute(bus);
    }

    fn execute(&mut self, bus: &mut impl Pins) {
        let op = self.op;
        // Numbers in an instruction have their lowest bit on the left.
        let i = (op as u8 & 15).reverse_bits() >> 4;
        let bit = 1_u8 << (op & 3);
        let carry = u8::from(self.carry);
        match op {
            0x000..=0x003 => self.exchange(),
            0x004..=0x007 => self.put(self.get() | bit),
            0x008..=0x00B => {
                self.a = self.get();
                self.exchange();
            }
            0x010..=0x01F => {
                self.put(i);
                self.more_y();
            }
            0x020..=0x023 => {
                self.b = self.get();
                self.exchange();
            }
            0x024 => self.status = self.b <= self.get(),
            0x030 => {
                let sum = self.a + self.get() + carry;
                (self.a, self.carry, self.status) = (sum & 15, sum > 15, sum > 15);
            }
            0x034 => {
                let sum = self.a + self.get();
                (self.a, self.status) = (sum & 15, sum > 15);
            }
            0x03C => (self.count, self.scale) = (self.a, 0),
            0x040 => self.x = self.a,
            0x045 => {
                if !self.carry || self.a > 9 {
                    (self.a, self.carry) = ((self.a + 10) & 15, false);
                }
            }
            0x046 => {
                if self.carry || self.a > 9 {
                    (self.a, self.carry) = ((self.a + 6) & 15, true);
                }
            }
            0x04C => self.carry = false,
            0x04F => self.carry = true,
            0x050 => self.y = self.a,
            0x054 => self.more_y(),
            0x058 => {
                let sum = self.y + self.a;
                (self.y, self.status) = (sum & 15, sum > 15);
            }
            0x060 => self.b = self.a,
            0x064 => {
                self.b = (self.b + 1) & 15;
                self.status = self.b != 0;
            }
            0x070..=0x07F => self.a = i,
            0x080..=0x08F => {
                let sum = self.a + i;
                (self.a, self.status) = (sum & 15, sum > 15);
            }
            0x090 => self.line(bus, self.y, true),
            0x094 => self.status = self.lines >> self.y & 1 != 0,
            0x0A0 => self.masked[1] = true,
            0x0A1 => self.counts_pin = true,
            0x0A2 => self.masked[0] = true,
            0x0A4 => self.enabled = true,
            0x0A5 => self.masked[2] = true,
            0x0C0..=0x0C7 => self.a = self.port_in(bus),
            0x0D0..=0x0D3 => self.line(bus, op as u8 & 3, true),
            0x0E0..=0x0E7 => self.b = self.port_in(bus),
            0x0F0..=0x0FF => {
                let at = place(0xF0 | op as u8 & 15);
                std::mem::swap(&mut self.a, &mut self.ram[at]);
            }
            0x110 | 0x111 => {
                self.put(self.a);
                self.more_y();
                self.exchange();
            }
            0x114 | 0x115 => {
                self.put(self.a);
                self.less_y();
                self.exchange();
            }
            0x118 => self.a = self.y,
            0x120 => self.a |= self.b,
            0x124 => self.status = self.a != self.get(),
            0x140..=0x14F => self.x = i,
            0x150..=0x15F => self.y = i,
            0x160..=0x16F => self.b = i,
            0x170..=0x17F => (self.count, self.scale) = (i, 0),
            0x1A0 => self.status = self.masked[1],
            0x1A1 => self.status = self.pins[1],
            0x1A2 => self.status = self.masked[0],
            0x1A3 => self.status = self.pins[0],
            0x1A5 => self.status = self.masked[2],
            0x1C0..=0x1FF => {
                if self.status {
                    self.pc = self.pc & !0x3F | op & 0x3F;
                }
                self.status = true;
            }
            0x200..=0x203 => self.status = self.get() & bit != 0,
            0x204..=0x207 => self.put(self.get() & !bit),
            0x208..=0x20B => {
                let was = self.a;
                self.a = self.get();
                self.put(was);
                self.exchange();
            }
            0x210..=0x21F => self.status = i != self.get(),
            0x220..=0x223 => {
                let was = self.b;
                self.b = self.get();
                self.put(was);
                self.exchange();
            }
            0x224 => (self.a, self.carry) = (self.a >> 1 | carry << 3, self.a & 1 != 0),
            0x225 => (self.a, self.carry) = ((self.a << 1 | carry) & 15, self.a & 8 != 0),
            0x230 => {
                let rest = self.get().wrapping_sub(self.a).wrapping_sub(carry ^ 1);
                (self.a, self.carry) = (rest & 15, rest & 16 == 0);
                self.status = self.carry;
            }
            0x234 => self.status = self.a <= self.get(),
            0x23C => self.a = self.count,
            0x240 => self.a = self.spx,
            0x244 => self.a = self.a.wrapping_neg() & 15,
            0x24F => self.status = self.carry,
            0x250 => self.a = self.spy,
            0x254 => self.less_y(),
            0x258 => {
                let rest = self.y.wrapping_sub(self.a);
                (self.y, self.status) = (rest & 15, rest & 16 == 0);
            }
            0x260 => self.a = self.b,
            0x267 => {
                self.b = self.b.wrapping_sub(1) & 15;
                self.status = self.b != 15;
            }
            0x270..=0x27F => self.status = self.a <= i,
            0x280..=0x28F => self.status = self.y != i,
            0x290 => self.line(bus, self.y, false),
            0x2A0 => self.masked[1] = false,
            0x2A1 => self.counts_pin = false,
            0x2A2 => self.masked[0] = false,
            0x2A4 => self.enabled = false,
            0x2A5 => self.masked[2] = false,
            0x2C0..=0x2C7 => self.port_out(bus, usize::from(op & 7), self.a),
            0x2D0..=0x2D3 => self.line(bus, op as u8 & 3, false),
            0x2E0..=0x2E7 => self.port_out(bus, usize::from(op & 7), self.b),
            0x320 => self.b ^= 15,
            0x324 => self.status = self.b != self.get(),
            0x340..=0x35F => {
                if self.status {
                    (self.held, self.upper) = (true, op & 0x1F);
                } else {
                    // It does not count later.
                    self.op |= 0x400;
                }
            }
            0x360..=0x367 => self.pc = self.table() & PC,
            0x368..=0x36F => {
                self.cycle();
                let data = self.rom[usize::from(self.table() & 0xFFF)];
                if data & 0x100 != 0 {
                    self.a = (data as u8 & 15).reverse_bits() >> 4;
                    self.b = data as u8 >> 4;
                }
                if data & 0x200 != 0 {
                    let data = (data as u8).reverse_bits();
                    self.port_out(bus, 2, data);
                    self.port_out(bus, 3, data >> 4);
                }
            }
            0x3A4 | 0x3A7 => {
                self.enabled |= op == 0x3A4;
                self.pc = self.stack[0] & PC;
                self.stack.copy_within(1.., 0);
            }
            0x3C0..=0x3FF => {
                if self.status {
                    self.held = true;
                    self.push();
                    self.pc = op & 0x3F;
                }
                self.status = true;
            }
            _ => {}
        }
    }
}

impl Stateful for Cpu {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.ram, self.stack, self.op, self.last, self.pc, self.upper, self.a);
        state_all!(io, self.b, self.x, self.spx, self.y, self.spy, self.status, self.carry);
        state_all!(io, self.count, self.scale, self.counts_pin, self.enabled, self.asked);
        state_all!(io, self.masked, self.pins, self.held, self.ports, self.lines, self.cycles);
        if io.loading() {
            (self.pc, self.op) = (self.pc & PC, self.op & 0x7FF);
            for v in
                [&mut self.a, &mut self.b, &mut self.x, &mut self.y, &mut self.spx, &mut self.spy]
            {
                *v &= 15;
            }
            self.ram.iter_mut().for_each(|v| *v &= 15);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Bench(u16);

    impl Pins for Bench {
        fn read(&mut self, _: usize) -> u8 {
            5
        }
        fn write(&mut self, _: usize, _: u8) {}
        fn lines(&mut self, value: u16) {
            self.0 = value;
        }
    }

    /// A processor whose program is `ops`, in the order of its program counter.
    fn cpu(ops: &[u16]) -> Cpu {
        let mut c = Cpu::new(&[]);
        let mut pc = c.pc;
        for &op in ops {
            c.rom[usize::from(pc)] = op;
            c.pc = pc;
            let keep = c.clone();
            c.rom[usize::from(pc)] = 0;
            c.step(&mut Bench(0));
            pc = c.pc;
            c = keep;
        }
        c.pc = PC;
        c
    }

    #[test]
    fn the_low_part_of_the_program_counter_goes_through_its_63_places_and_back() {
        let mut c = Cpu::new(&[]);
        let mut seen = std::collections::HashSet::new();
        while seen.insert(c.pc) {
            c.step(&mut Bench(0));
        }
        assert_eq!(seen.len(), 64);
        assert!(seen.iter().all(|pc| pc & !0x3F == PC & !0x3F));
    }

    #[test]
    fn numbers_have_their_lowest_bit_on_the_left_and_a_sum_sets_the_status() {
        // LAI 8, AI 9, LAR 1.
        let mut c = cpu(&[0x071, 0x089, 0x0C1]);
        c.step(&mut Bench(0));
        assert_eq!(c.a, 8);
        c.step(&mut Bench(0));
        assert_eq!((c.a, c.status), (1, true));
        c.step(&mut Bench(0));
        assert_eq!(c.a, 5);
    }

    #[test]
    fn a_line_changes_alone() {
        // REDD 2.
        let mut bench = Bench(0);
        cpu(&[0x2D2]).step(&mut bench);
        assert_eq!(bench.0, 0xFFFB);
    }
}
