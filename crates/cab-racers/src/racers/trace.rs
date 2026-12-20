//! Trace lines of the processors that `cab_board::trace` does not write, in the layout that
//! `cabemu-dev reference trace` gives MAME's.

use std::fmt::Write as _;

/// A Z8002 before an instruction: `PC FCW R0-R15 cycles`.
pub fn z8002(cpu: &forge_z8000::Cpu, lines: &mut String) {
    if cpu.halted || cpu.interrupts() {
        return;
    }
    let _ = write!(lines, "{:04X} {:04X}", cpu.pc, cpu.fcw());
    for r in cpu.r {
        let _ = write!(lines, " {r:04X}");
    }
    let _ = writeln!(lines, " {}", cpu.cycles());
}
