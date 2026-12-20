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

/// Runs an 8086 until `until` or until its bus stops it, and while the CPU that MAME tags `tag` is
/// traced writes `PC AX CX DX BX SP BP SI DI ES SS DS cycles` before each instruction.
pub fn run_8086<B: forge_v30::Bus, const X186: bool>(
    tag: &str,
    cpu: &mut forge_v30::I808x<true, X186>,
    bus: &mut B,
    until: u64,
) {
    if !cab_board::trace::active_for(tag) {
        cpu.run(bus, until);
        return;
    }
    let mut lines = String::new();
    while cpu.cycles() < until && !bus.stop_run() {
        if cpu.waits() {
            cpu.run(bus, until);
            continue;
        }
        let _ = write!(lines, "{:05X}", cpu.pc());
        for r in cpu.gpr {
            let _ = write!(lines, " {r:04X}");
        }
        let [es, _, ss, ds] = cpu.sreg;
        let _ = write!(lines, " {es:04X} {ss:04X} {ds:04X} {}", cpu.cycles());
        let sp = cpu.gpr[4];
        cpu.step(bus);
        // An interrupt pushes three words; so does `INT`, whose line is wrong then.
        let entered = cpu.gpr[4] == sp.wrapping_sub(6);
        lines.push_str(if entered { " int\n" } else { "\n" });
    }
    cab_board::trace::write_lines(&lines);
}

/// Runs an i960 until `until`, and while the CPU that MAME tags `tag` is traced writes
/// `IP AC r0..r15 g0..g15 cycles` before each instruction.
pub fn run_i960<B: forge_i960::Bus>(tag: &str, cpu: &mut forge_i960::Cpu, bus: &mut B, until: u64) {
    if !cab_board::trace::active_for(tag) {
        cpu.run(bus, until);
        return;
    }
    let mut lines = String::new();
    while cpu.cycles() < until {
        let _ = write!(lines, "{:08X} {:08X}", cpu.ip, cpu.ac);
        for r in cpu.regs {
            let _ = write!(lines, " {r:08X}");
        }
        let _ = writeln!(lines, " {}", cpu.cycles());
        cpu.step(bus);
    }
    cab_board::trace::write_lines(&lines);
}
