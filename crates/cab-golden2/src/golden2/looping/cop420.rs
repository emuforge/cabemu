//! National's COP420, a 4-bit microcontroller.
//!
//! Port of MAME 0.289's `src/devices/cpu/cop400/cop400.cpp` and `cop400op.hxx` by Curt Coder
//! (BSD-3-Clause). Time is in instruction cycles of sixteen clocks.

use forge_state::{StateIo, Stateful};

use crate::state_all;

/// What the pins are connected to.
pub trait Pins {
    /// The levels on the four lines of port G.
    fn g(&mut self) -> u8;
    /// The levels on the four inputs.
    fn inputs(&mut self) -> u8;
    /// A program wrote port D.
    fn d(&mut self, value: u8);
    /// What port L gives; high while nothing drives it.
    fn l(&mut self, value: u8);
}

/// The processor.
#[derive(Clone, Debug)]
pub struct Cpu {
    rom: Box<[u8; 0x400]>,
    ram: [u8; 64],
    pc: u16,
    stack: [u16; 3],
    op: u8,
    /// The second byte of an instruction comes next.
    second: bool,
    a: u8,
    /// Where the RAM is addressed.
    b: u8,
    carry: bool,
    enables: u8,
    q: u8,
    serial: u8,
    skip: bool,
    was_skip: bool,
    /// Counts LBIs in a row, of which only the first one counts.
    lbis: u8,
    /// Overflowed, and the counter.
    over: bool,
    count: u8,
    /// Each input's last levels, and which of them fell.
    levels: [u8; 4],
    fell: u8,
    cycles: u64,
}

impl Cpu {
    /// A processor with its program, after reset.
    pub fn new(rom: Box<[u8; 0x400]>) -> Self {
        Self {
            rom,
            ram: [0; 64],
            pc: 0,
            stack: [0; 3],
            op: 0x44,
            second: false,
            a: 0,
            b: 0,
            carry: false,
            enables: 0,
            q: 0,
            serial: 0,
            skip: false,
            was_skip: false,
            lbis: 0,
            over: true,
            count: 0,
            levels: [0; 4],
            fell: 0,
            cycles: 0,
        }
    }

    /// The reset pin.
    pub fn reset(&mut self, pins: &mut impl Pins) {
        (self.pc, self.a, self.b, self.carry, self.enables) = (0, 0, 0, false, 0);
        (self.count, self.over, self.second) = (0, true, false);
        pins.d(0);
        pins.l(0xFF);
    }

    fn push(&mut self) {
        self.stack.rotate_right(1);
        self.stack[0] = self.pc;
    }

    fn pop(&mut self) {
        self.pc = self.stack[0];
        self.stack.copy_within(1.., 0);
    }

    fn get(&self) -> u8 {
        self.ram[usize::from(self.b & 63)]
    }

    fn put(&mut self, value: u8) {
        self.ram[usize::from(self.b & 63)] = value & 15;
    }

    fn set_q(&mut self, value: u8, pins: &mut impl Pins) {
        self.q = value;
        if self.enables & 4 != 0 {
            pins.l(value);
        }
    }

    /// Runs to the cycle `until`.
    pub fn run(&mut self, pins: &mut impl Pins, until: u64) {
        while self.cycles < until {
            self.step(pins);
        }
    }

    fn step(&mut self, pins: &mut impl Pins) {
        if self.cycles & 3 == 0 && self.cycles > 0 {
            self.count = self.count.wrapping_add(1);
            self.over |= self.count == 0;
        }
        self.cycles += 1;
        let byte = self.rom[usize::from(self.pc & 0x3FF)];
        self.pc = (self.pc + 1) & 0x3FF;
        if !self.second {
            self.op = byte;
        }
        let op = self.op;
        let jumps = op & 0x80 != 0 || op & 0xF0 == 0x60 || op & 0xFE == 0x48;
        if !self.second && self.enables & 2 != 0 && self.fell & 2 != 0 && !jumps && self.lbis == 0 {
            self.fell &= !2;
            (self.was_skip, self.skip) = (self.skip, false);
            self.push();
            self.pc = 0xFF;
            self.enables &= !2;
        } else if !self.second && matches!(op, 0x23 | 0x33 | 0x60..=0x63 | 0x68..=0x6B) {
            self.second = true;
        } else if self.skip {
            (self.skip, self.second) = (false, false);
        } else if !self.second && matches!(op, 0xBF | 0xFF) {
            // LQID and JID read a table at A and the RAM.
            if op == 0xBF {
                self.push();
            }
            self.pc = self.pc & 0x300 | u16::from(self.a) << 4 | u16::from(self.get());
            self.second = true;
        } else {
            self.execute(byte, pins);
            self.lbis = self.lbis.saturating_sub(1);
            self.second = false;
        }
        // The serial input is low.
        self.serial = match self.enables & 1 {
            0 => self.serial << 1 & 15,
            _ => self.serial,
        };
        let inputs = pins.inputs();
        for (i, v) in self.levels.iter_mut().enumerate() {
            *v = *v << 1 | inputs >> i & 1;
            self.fell |= u8::from(*v & 7 == 4) << i;
        }
    }

    fn sum(&mut self, value: u8) {
        self.carry = value > 15;
        self.skip = self.carry;
        self.a = value & 15;
    }

    /// LD, X, XDS and XIS: the RAM and A, and then the next address.
    fn exchange(&mut self, by: Option<i8>) {
        let was = self.get();
        self.put(self.a);
        self.a = was;
        if let Some(by) = by {
            let low = (self.b & 15).wrapping_add_signed(by) & 15;
            self.skip = low == if by > 0 { 0 } else { 15 };
            self.b = self.b & 0x30 | low;
        }
        self.b ^= self.op & 0x30;
    }

    fn lbi(&mut self, b: u8) {
        self.lbis += 1;
        if self.lbis == 1 {
            self.lbis = 2;
            self.b = b;
        }
    }

    fn execute(&mut self, byte: u8, pins: &mut impl Pins) {
        let carry = u8::from(self.carry);
        match self.op {
            0x00 => self.a = 0,
            0x01 => self.skip = self.get() & 1 == 0,
            0x02 => self.a ^= self.get(),
            0x03 => self.skip = self.get() & 4 == 0,
            0x04 | 0x14 | 0x24 | 0x34 => self.exchange(Some(1)),
            0x05 | 0x15 | 0x25 | 0x35 => {
                self.a = self.get();
                self.b ^= self.op & 0x30;
            }
            0x06 | 0x16 | 0x26 | 0x36 => self.exchange(None),
            0x07 | 0x17 | 0x27 | 0x37 => self.exchange(Some(-1)),
            0x10 => self.sum((self.a ^ 15) + self.get() + carry),
            0x11 => self.skip = self.get() & 2 == 0,
            0x12 => (self.a, self.b) = (self.b >> 4, (self.a & 3) << 4 | self.b & 15),
            0x13 => self.skip = self.get() & 8 == 0,
            0x20 => self.skip = self.carry,
            0x21 => self.skip = self.a == self.get(),
            0x22 => self.carry = true,
            0x23 => {
                let at = usize::from(byte & 63);
                match byte >> 6 {
                    0 => self.a = self.ram[at],
                    2 => std::mem::swap(&mut self.a, &mut self.ram[at]),
                    _ => {}
                }
            }
            0x30 => self.sum(self.a + self.get() + carry),
            0x31 => self.a = (self.a + self.get()) & 15,
            0x32 => self.carry = false,
            0x33 => self.more(byte, pins),
            0x08..=0x3F => self.lbi(self.op & 0x30 | (self.op + 1) & 15),
            0x40 => self.a ^= 15,
            0x41 => self.skip = std::mem::take(&mut self.over),
            0x42 => self.put(self.get() & !4),
            0x43 => self.put(self.get() & !8),
            0x45 => self.put(self.get() & !2),
            0x46 => self.put(self.get() | 4),
            0x47 => self.put(self.get() | 2),
            0x48 => {
                self.pop();
                self.skip = self.was_skip;
            }
            0x49 => {
                self.pop();
                self.skip = true;
            }
            0x4A => self.a = (self.a + 10) & 15,
            0x4B => self.put(self.get() | 8),
            0x4C => self.put(self.get() & !1),
            0x4D => self.put(self.get() | 1),
            0x4E => self.a = self.b & 15,
            0x4F => std::mem::swap(&mut self.a, &mut self.serial),
            0x50 => self.b = self.b & 0x30 | self.a,
            0x51..=0x5F => {
                let value = self.a + (self.op & 15);
                self.skip = value > 15;
                self.a = value & 15;
            }
            0x60..=0x63 => self.pc = u16::from(self.op & 3) << 8 | u16::from(byte),
            0x68..=0x6B => {
                self.push();
                self.pc = u16::from(self.op & 3) << 8 | u16::from(byte);
            }
            0x70..=0x7F => {
                self.put(self.op & 15);
                self.b = self.b & 0x30 | (self.b + 1) & 15;
            }
            0xBF => {
                self.set_q(byte, pins);
                self.pop();
            }
            0xFF => self.pc = self.pc & 0x300 | u16::from(byte),
            0x80.. => {
                let to = u16::from(self.op);
                match self.pc >> 6 {
                    2 | 3 => self.pc = self.pc & 0x380 | to & 0x7F,
                    _ if to & 0xC0 == 0xC0 => self.pc = self.pc & 0x3C0 | to & 0x3F,
                    _ => {
                        self.push();
                        self.pc = 0x80 | to & 0x3F;
                    }
                }
            }
            _ => {}
        }
    }

    /// The instructions behind 0x33.
    fn more(&mut self, byte: u8, pins: &mut impl Pins) {
        match byte {
            0x01 | 0x03 | 0x11 | 0x13 => {
                let bit = byte >> 4 & 1 | byte & 2;
                self.skip = pins.g() >> bit & 1 == 0;
            }
            0x21 => self.skip = pins.g() & 15 == 0,
            0x28 => self.a = pins.inputs() & 15,
            0x29 => self.a = std::mem::take(&mut self.fell) & 9,
            0x2A => self.a = pins.g() & 15,
            0x2C => {
                self.put(self.q >> 4);
                self.a = self.q & 15;
            }
            0x2E => {
                self.put(15);
                self.a = 15;
            }
            0x3C => self.set_q(self.a << 4 | self.get(), pins),
            0x3E => pins.d(self.b & 15),
            0x60..=0x6F => {
                if self.enables != byte & 15 {
                    self.enables = byte & 15;
                    pins.l(if self.enables & 4 != 0 { self.q } else { 0xFF });
                }
            }
            0x80.. => self.lbi(byte & 0x3F),
            _ => {}
        }
    }
}

impl Stateful for Cpu {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.ram, self.pc, self.stack, self.op, self.second, self.a, self.b);
        state_all!(io, self.carry, self.enables, self.q, self.serial, self.skip, self.was_skip);
        state_all!(io, self.lbis, self.over, self.count, self.levels, self.fell, self.cycles);
        if io.loading() {
            (self.a, self.b, self.serial) = (self.a & 15, self.b & 63, self.serial & 15);
            (self.pc, self.lbis) = (self.pc & 0x3FF, self.lbis.min(2));
            self.stack.iter_mut().for_each(|v| *v &= 0x3FF);
            self.ram.iter_mut().for_each(|v| *v &= 15);
        }
    }
}
