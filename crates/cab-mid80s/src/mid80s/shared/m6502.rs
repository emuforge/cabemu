//! A 6502 on a bus that counts its own cycles, which the board's wait states lengthen.

use std::fmt::Write as _;

use forge_6502::{Bus, Cpu, Variant};

/// A bus whose accesses take the time they take.
pub trait Timed: Bus {
    /// Cycles since power on.
    fn now(&self) -> u64;
}

/// An NMOS 6502 at power on, with MAME's values for what a real one leaves undefined: X `80` and
/// Z set.
#[must_use]
pub fn power_on() -> Cpu {
    let mut cpu = Cpu::new(Variant::Nmos);
    cpu.x = 0x80;
    cpu.p |= 0x02;
    cpu
}

/// Runs whole instructions until cycle `until`. A developer's trace gets a line before each, as
/// MAME's has them: `PC A X Y P S cycles` (at an interrupt's entry, the instruction it holds back).
pub fn run(cpu: &mut Cpu, bus: &mut impl Timed, until: u64) {
    if !crate::trace::active() {
        while bus.now() < until {
            cpu.step(bus);
        }
        return;
    }
    let mut lines = String::new();
    while bus.now() < until {
        let at = bus.now();
        let _ = writeln!(
            lines,
            "{:04X} {:02X} {:02X} {:02X} {:02X} {:02X} {at}",
            cpu.pc,
            cpu.a,
            cpu.x,
            cpu.y,
            cpu.p | 0x10,
            cpu.s
        );
        cpu.step(bus);
    }
    crate::trace::write_lines(&lines);
}
