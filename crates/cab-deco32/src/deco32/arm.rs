//! Running the boards' ARM, and its developer trace.

use std::fmt::Write as _;

use cab_board::trace;
use forge_arm26::{Arm26, Bus, Timing, mode};
use forge_eeprom::microwire16::Eeprom93c46;
use forge_state::{StateIo, Stateful};

/// The boards' ARM at power on: a clock for each bus cycle.
///
/// How many clocks Data East's 101 and 156 take to enter an interrupt, to multiply and to write the
/// status bits alone is not known. Acorn's data sheets give 3, 2 to 17 and 1; MAME counts 0, 2 and
/// 3. Here they are MAME's: some games draw random numbers from the instructions they run while
/// they wait, so that with other counts they play out differently and cannot be compared with it.
#[must_use]
pub fn cpu() -> Arm26 {
    Arm26::new(Timing { interrupt: 0, multiply: 1, status: 3, ..Timing::default() })
}

/// The 156's coprocessor 0, which divides: registers 0 and 1 take the dividend and the divisor, an
/// operation leaves the quotient in register 3 and the remainder in 4, each instruction in a clock. It
/// was worked out by watching Stadium Hero '96 and Hoops '96 run in MAME 0.289. A division by 0
/// gives all ones; its remainder was not seen, and is here the dividend, as a plain divider leaves it.
/// No operand had its top bit set: that the division is unsigned is a guess.
#[derive(Clone, Debug, Default)]
pub struct Divider {
    regs: [u32; 16],
}

impl Divider {
    /// Runs the coprocessor instruction `op` ([`Bus::coprocessor`]).
    pub fn run(&mut self, op: u32, val: u32) -> Option<(u32, u8)> {
        if op >> 8 & 15 != 0 {
            return None;
        }
        let reg = (op >> 16 & 15) as usize;
        if op & 0x10 == 0 {
            let [a, b, ..] = self.regs;
            (self.regs[3], self.regs[4]) =
                (a.checked_div(b).unwrap_or(u32::MAX), a.checked_rem(b).unwrap_or(a));
            return Some((0, 1));
        }
        if op & 1 << 20 == 0 {
            self.regs[reg] = val;
        }
        Some((self.regs[reg], 1))
    }
}

impl Stateful for Divider {
    fn state(&mut self, io: &mut StateIo) {
        self.regs.state(io);
    }
}

/// The boards' 93C45 EEPROM, on a `clock` Hz processor: a word takes 1.75 ms to program, as in MAME
/// (the data sheet's limit is 2 ms).
#[must_use]
pub fn eeprom(clock: u64) -> Eeprom93c46 {
    let mut chip = Eeprom93c46::new();
    chip.set_write_time(clock * 7 / 4000);
    chip
}

/// Runs `cpu` as [`Arm26::run`] does. While the main processor is traced, each instruction writes
/// `R0..=R14 R15 cycles` before it runs, `R15` with its address and the status bits.
pub fn run<B: Bus>(cpu: &mut Arm26, bus: &mut B, until: u64) {
    if !trace::active() {
        cpu.run(bus, until);
        return;
    }
    let mut lines = String::new();
    while cpu.cycles() < until && !bus.wants_stop() {
        for r in cpu.r {
            let _ = write!(lines, "{r:08X} ");
        }
        let _ = write!(lines, "{:08X} {}", cpu.r15(), cpu.cycles());
        let masked = cpu.psr;
        cpu.step(bus);
        // An interrupt entry masks IRQ and changes to its mode, from the vector.
        let entry = cpu.mode() == mode::IRQ && masked & 3 != mode::IRQ && cpu.pc == 0x18;
        lines.push_str(if entry { " int\n" } else { "\n" });
    }
    trace::write_lines(&lines);
}

/// A block of `N` bytes of RAM on the 32-bit bus.
pub type Ram<const N: usize> = Box<[u8; N]>;

/// A zeroed block of RAM.
#[must_use]
pub fn ram<const N: usize>() -> Ram<N> {
    vec![0; N].into_boxed_slice().try_into().expect("the length is N")
}

/// The little-endian word at `addr` of `mem`, whose size is a power of two.
#[inline(always)]
#[must_use]
pub fn word<const N: usize>(mem: &[u8; N], addr: u32) -> u32 {
    let at = addr as usize & (N - 1) & !3;
    u32::from_le_bytes([mem[at], mem[at | 1], mem[at | 2], mem[at | 3]])
}

/// Writes the little-endian word at `addr` of `mem`, whose size is a power of two.
#[inline(always)]
pub fn set_word<const N: usize>(mem: &mut [u8; N], addr: u32, val: u32) {
    let at = addr as usize & (N - 1) & !3;
    let b = val.to_le_bytes();
    (mem[at], mem[at | 1], mem[at | 2], mem[at | 3]) = (b[0], b[1], b[2], b[3]);
}

/// Merges `data` into `old` where `mask` has bits.
#[inline(always)]
#[must_use]
pub const fn merge(old: u32, data: u32, mask: u32) -> u32 {
    (old & !mask) | (data & mask)
}

/// As [`merge`] for 16-bit memory on the low half of the bus.
#[inline(always)]
pub const fn merge16(cell: &mut u16, data: u32, mask: u32) {
    *cell = (*cell & !(mask as u16)) | (data as u16 & mask as u16);
}

/// The program ROM as words, filled up to `N` with zeros.
#[must_use]
pub fn program<const N: usize>(bytes: &[u8]) -> Box<[u32; N]> {
    let mut words: Vec<u32> =
        bytes.as_chunks::<4>().0.iter().map(|b| u32::from_le_bytes(*b)).collect();
    words.resize(N, 0);
    words.into_boxed_slice().try_into().expect("the length is N")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_coprocessor_divides_and_gives_all_ones_for_a_division_by_0() {
        let mut d = Divider::default();
        for (a, b, quotient, remainder) in [(0x5D8, 7, 0xD5, 5), (9, 0, u32::MAX, 9)] {
            // MCR c0, MCR c1, CDP, MRC c3, MRC c4, as Stadium Hero '96 has them.
            d.run(0xEE00_B010, a);
            d.run(0xEE01_A011, b);
            d.run(0xEE00_0000, 0);
            assert_eq!(d.run(0xEE13_6013, 0), Some((quotient, 1)));
            assert_eq!(d.run(0xEE14_7014, 0), Some((remainder, 1)));
        }
        assert_eq!(d.run(0xEE00_0100, 0), None, "coprocessor 1");
    }
}
