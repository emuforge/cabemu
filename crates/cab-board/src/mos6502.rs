//! Runs a board's 6502s: their cycle grid, waiting loops and instruction traces.

use std::fmt::Write as _;

use forge_6502::{Bus, Cpu};

use crate::trace;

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
    /// The processor is about to fetch an opcode or to start on an interrupt, with `SYNC` high.
    fn sync(&mut self) {}
    /// Sets the cycles counted, after a stretch at another speed than the board's.
    fn set_now(&mut self, _at: u64) {}
}

/// From which count an interrupt line that a side raises at `cycle` is seen, for an instruction that
/// runs past the end of a stretch at `percent`. The processor looks at the line in an instruction's
/// last cycle but one; with the line a cycle ahead it takes the interrupts that MAME's takes, which
/// looks at it as the next instruction starts.
#[must_use]
pub const fn irq_at(cycle: u64, percent: u64) -> u64 {
    if percent == 100 { cycle.saturating_sub(1) } else { u64::MAX }
}

/// As [`run`], at `percent` of the processor's speed: the rest of the board follows the frames.
pub fn run_at<S: Side>(tag: &str, cpu: &mut Cpu, side: &mut S, until: u64, percent: u64) {
    if percent == 100 {
        return run(tag, cpu, side, until);
    }
    let end = side.now() + until.saturating_sub(side.now()) * percent / 100;
    run(tag, cpu, side, end);
    side.set_now(until);
}

/// Runs `cpu`, which MAME tags `tag`, until its side has counted `until` cycles.
pub fn run<S: Side>(tag: &str, cpu: &mut Cpu, side: &mut S, until: u64) {
    if trace::active_for(tag) {
        run_traced(cpu, side, until);
        return;
    }
    while side.now() < until {
        let from = cpu.pc;
        side.sync();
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

/// The most cycles that each opcode takes (a page crossed, a branch taken).
const MOST: [u8; 256] = [
    7, 6, 2, 8, 3, 3, 5, 5, 3, 2, 2, 2, 4, 4, 6, 6, 4, 6, 2, 8, 4, 4, 6, 6, 2, 5, 2, 7, 5, 5, 7, 7,
    6, 6, 2, 8, 3, 3, 5, 5, 4, 2, 2, 2, 4, 4, 6, 6, 4, 6, 2, 8, 4, 4, 6, 6, 2, 5, 2, 7, 5, 5, 7, 7,
    6, 6, 2, 8, 3, 3, 5, 5, 3, 2, 2, 2, 3, 4, 6, 6, 4, 6, 2, 8, 4, 4, 6, 6, 2, 5, 2, 7, 5, 5, 7, 7,
    6, 6, 2, 8, 3, 3, 5, 5, 4, 2, 2, 2, 5, 4, 6, 6, 4, 6, 2, 8, 4, 4, 6, 6, 2, 5, 2, 7, 5, 5, 7, 7,
    2, 6, 2, 6, 3, 3, 3, 3, 2, 2, 2, 2, 4, 4, 4, 4, 4, 6, 2, 6, 4, 4, 4, 4, 2, 5, 2, 5, 5, 5, 5, 5,
    2, 6, 2, 6, 3, 3, 3, 3, 2, 2, 2, 2, 4, 4, 4, 4, 4, 6, 2, 6, 4, 4, 4, 4, 2, 5, 2, 5, 5, 5, 5, 5,
    2, 6, 2, 8, 3, 3, 5, 5, 2, 2, 2, 2, 4, 4, 6, 6, 4, 6, 2, 8, 4, 4, 6, 6, 2, 5, 2, 7, 5, 5, 7, 7,
    2, 6, 2, 8, 3, 3, 5, 5, 2, 2, 2, 2, 4, 4, 6, 6, 4, 6, 2, 8, 4, 4, 6, 6, 2, 5, 2, 7, 5, 5, 7, 7,
];

/// Runs `cpu` as far as it gets with whole instructions before its side has counted `until`
/// cycles. So it does not do anything yet that another processor, which stands at that cycle,
/// must not see, or could still change.
pub fn run_within<S: Side>(tag: &str, cpu: &mut Cpu, side: &mut S, until: u64) {
    run(tag, cpu, side, until.saturating_sub(16));
    let most = |side: &S, pc| side.peek(pc).map_or(8, |op| u64::from(MOST[usize::from(op)]));
    while side.now() + most(side, cpu.pc) <= until {
        if trace::active_for(tag) {
            run_traced(cpu, side, side.now() + 1);
        } else {
            side.sync();
            cpu.step(side);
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
            side.now()
        );
        let (pc, s) = (cpu.pc, cpu.s);
        side.sync();
        cpu.step(side);
        // An interrupt entry pushes three bytes and moves on in 7 cycles.
        let entry = s.wrapping_sub(cpu.s) == 3 && cpu.pc != pc.wrapping_add(1);
        lines.push_str(if entry { " int\n" } else { "\n" });
    }
    trace::write_lines(&lines);
}

#[cfg(test)]
mod tests {
    use forge_6502::Variant;

    use super::*;

    /// A loop of loads of every length, in 64 KiB of RAM.
    struct Loop {
        ram: Vec<u8>,
        cycle: u64,
    }

    impl Bus for Loop {
        fn read(&mut self, a: u16) -> u8 {
            self.cycle += 1;
            self.ram[usize::from(a)]
        }

        fn write(&mut self, a: u16, v: u8) {
            self.cycle += 1;
            self.ram[usize::from(a)] = v;
        }
    }

    impl Side for Loop {
        fn now(&self) -> u64 {
            self.cycle
        }

        fn quiet_until(&self, until: u64) -> u64 {
            until
        }

        fn peek(&self, a: u16) -> Option<u8> {
            Some(self.ram[usize::from(a)])
        }

        fn pass(&mut self, cycles: u64) {
            self.cycle += cycles;
        }
    }

    #[test]
    fn a_processor_run_within_a_moment_never_passes_it() {
        let mut side = Loop { ram: vec![0; 0x1_0000], cycle: 0 };
        // LDA #, LDA zero page, LDA absolute, INC absolute, LDA (zp),Y, JMP back.
        let code = [0xA9, 1, 0xA5, 8, 0xAD, 0, 3, 0xEE, 0, 3, 0xB1, 8, 0x4C, 0, 2];
        side.ram[0x200..0x20F].copy_from_slice(&code);
        (side.ram[0xFFFC], side.ram[0xFFFD]) = (0, 2);
        let mut cpu = Cpu::new(Variant::Nmos);
        for until in 8..2000 {
            run_within("", &mut cpu, &mut side, until);
            assert!(side.cycle <= until && side.cycle + 7 >= until, "{} {until}", side.cycle);
        }
    }
}
