//! Runs a board's 6809s: interrupts, waiting loops and instruction traces.

use std::fmt::Write as _;

use cab_board::trace;
use forge_m6809::{Bus, Cpu};

/// A 6809's side of its board, which counts the processor's cycles in its [`Bus`].
pub trait Side: Bus {
    /// The cycles counted.
    fn now(&self) -> u64;
    /// The interrupt line now.
    fn irq(&mut self) -> bool;
    /// The cycle, up to `until`, before which the line does not change by itself.
    fn quiet_until(&self, until: u64) -> u64;
    /// Counts `cycles` that the processor waited through.
    fn pass(&mut self, cycles: u64);
}

/// Runs `cpu`, which MAME tags `tag`, until its side has counted `until` cycles.
pub fn run<S: Side>(tag: &str, cpu: &mut Cpu, side: &mut S, until: u64) {
    if trace::active_for(tag) {
        run_traced(cpu, side, until);
        return;
    }
    while side.now() < until {
        cpu.set_irq(side.irq());
        let from = cpu.pc;
        cpu.step(side);
        if cpu.branched_back(from) && side.now() < until {
            // The branch may have ended past the interrupt's cycle.
            cpu.set_irq(side.irq());
            let before = side.now();
            let left = side.quiet_until(until).saturating_sub(before);
            let ran = u64::from(cpu.pass_wait(side, left as u32));
            // The iteration it watched went over the bus, which counted it.
            side.pass(before + ran - side.now());
        }
    }
}

#[cold]
fn run_traced<S: Side>(cpu: &mut Cpu, side: &mut S, until: u64) {
    let mut lines = String::new();
    while side.now() < until {
        cpu.set_irq(side.irq());
        let _ = write!(
            lines,
            "{:04X} {:02X}{:02X} {:04X} {:04X} {:04X} {:04X} {:02X} {:02X} {}",
            cpu.pc,
            cpu.a,
            cpu.b,
            cpu.x,
            cpu.y,
            cpu.u,
            cpu.s,
            cpu.cc,
            cpu.dp,
            cpu.cycles()
        );
        let (s, before) = (cpu.s, side.now());
        cpu.step(side);
        let entry = s.wrapping_sub(cpu.s) == 12 && side.now() - before == 19;
        lines.push_str(if entry { " int\n" } else { "\n" });
    }
    trace::write_lines(&lines);
}
