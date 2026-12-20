//! Runs a board's 6502s: their cycle grid, waiting loops and instruction traces.

use std::fmt::Write as _;

use cab_board::trace;
use forge_6502::{Bus, Cpu};

/// A 6502's side of its board, which counts the processor's cycles in [`Bus::read`] and
/// [`Bus::write`].
pub trait Side: Bus {
    /// The cycles counted.
    fn now(&self) -> u64;
    /// The cycle, up to `until`, before which neither interrupt line changes by itself.
    fn quiet_until(&self, until: u64) -> u64;
    /// What every read of `address` gives until then, without changing anything; `None` when
    /// that is not certain.
    fn peek(&self, address: u16) -> Option<u8>;
    /// Counts `cycles` that the processor waited through.
    fn pass(&mut self, cycles: u64);
}

/// Cycles of a 1.512 MHz processor that the 12.096 MHz boards' watchdogs wait: 256 of the 3 kHz clock.
pub const WATCHDOG: u64 = 4096 / 8 * 256;

/// Runs `cpu`, which MAME tags `tag`, until its side has counted `until` cycles.
pub fn run<S: Side>(tag: &str, cpu: &mut Cpu, side: &mut S, until: u64) {
    if trace::active_for(tag) {
        run_traced(cpu, side, until);
        return;
    }
    while side.now() < until {
        let from = cpu.pc;
        cpu.step(side);
        if cpu.branched_back(from) && side.now() < until {
            let left = side.quiet_until(until).saturating_sub(side.now());
            let passed = cpu.pass_wait(left, |a| side.peek(a));
            if passed != 0 {
                side.pass(passed);
            }
        }
    }
}

#[cold]
fn run_traced<S: Side>(cpu: &mut Cpu, side: &mut S, until: u64) {
    let mut lines = String::new();
    while side.now() < until {
        let _ = write!(
            lines,
            "{:04X} {:02X} {:02X} {:02X} {:02X} {:02X} {}",
            cpu.pc,
            cpu.a,
            cpu.x,
            cpu.y,
            cpu.p,
            cpu.s,
            cpu.cycles()
        );
        let (pc, s) = (cpu.pc, cpu.s);
        cpu.step(side);
        // An interrupt entry pushes three bytes and moves on in 7 cycles.
        let entry = s.wrapping_sub(cpu.s) == 3 && cpu.pc != pc.wrapping_add(1);
        lines.push_str(if entry { " int\n" } else { "\n" });
    }
    trace::write_lines(&lines);
}
