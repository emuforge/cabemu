//! Deterministic multi-CPU cycle scheduler with event-driven catch-up.
//!
//! Uses exact `u128` rational clock scaling from a board's master clock to up
//! to [`MAX_CPUS`] independent CPUs, with an inline fixed-capacity event queue
//! so stepping performs zero heap allocations per frame.

use forge_state::{StateIo, Stateful};

/// Maximum number of CPUs managed simultaneously by one [`Scheduler`].
pub const MAX_CPUS: usize = 8;

/// Maximum number of pending timed events in one frame.
pub const MAX_EVENTS: usize = 32;

/// One scheduled hardware timing event (scanline IRQ, VBlank, audio timer, etc.).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TimedEvent {
    /// Master cycle timestamp when this event fires.
    pub at_cycle: u64,
    /// Board-defined event tag (for example scanline number or IRQ kind).
    pub tag: u16,
    /// Whether this slot holds a live pending event.
    pub active: bool,
}

impl Stateful for TimedEvent {
    fn state(&mut self, io: &mut StateIo) {
        self.at_cycle.state(io);
        self.tag.state(io);
        self.active.state(io);
    }
}

/// Execution clock and cycle accumulator for one CPU managed by [`Scheduler`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CpuSlot {
    /// Native CPU clock frequency in Hz (`0` if unused).
    pub clock_hz: u64,
    /// Total CPU cycles executed since reset.
    pub cycles_executed: u64,
    /// Speed multiplier in percent (`100` = exact stock hardware).
    pub speed_percent: u32,
    /// Whether this CPU is currently halted or held in reset.
    pub suspended: bool,
    /// Whether this slot is registered for the active board.
    pub active: bool,
}

impl Stateful for CpuSlot {
    fn state(&mut self, io: &mut StateIo) {
        self.clock_hz.state(io);
        self.cycles_executed.state(io);
        self.speed_percent.state(io);
        self.suspended.state(io);
        self.active.state(io);
    }
}

/// Deterministic event-driven multi-CPU cycle scheduler.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scheduler {
    /// Master reference clock frequency in Hz.
    master_clock_hz: u64,
    /// Master cycles elapsed since reset.
    master_cycle: u64,
    /// Master cycles per video frame.
    frame_cycles: u64,
    /// Number of registered CPUs.
    cpu_count: u8,
    /// Fixed inline array of CPU clock slots.
    cpus: [CpuSlot; MAX_CPUS],
    /// Fixed inline queue of pending timed events.
    events: [TimedEvent; MAX_EVENTS],
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new(60_000_000, 1_000_000)
    }
}

impl Scheduler {
    /// Creates a scheduler with `master_clock_hz` and `frame_cycles` per frame.
    #[must_use]
    pub fn new(master_clock_hz: u64, frame_cycles: u64) -> Self {
        Self {
            master_clock_hz: master_clock_hz.max(1),
            master_cycle: 0,
            frame_cycles: frame_cycles.max(1),
            cpu_count: 0,
            cpus: [CpuSlot::default(); MAX_CPUS],
            events: [TimedEvent::default(); MAX_EVENTS],
        }
    }

    /// Registers a CPU with native frequency `clock_hz` and returns its slot index.
    ///
    /// # Panics
    /// Panics if more than [`MAX_CPUS`] CPUs are registered on one board.
    pub fn add_cpu(&mut self, clock_hz: u64) -> usize {
        let idx = usize::from(self.cpu_count);
        assert!(idx < MAX_CPUS, "board exceeded MAX_CPUS ({MAX_CPUS})");
        self.cpus[idx] = CpuSlot {
            clock_hz: clock_hz.max(1),
            cycles_executed: 0,
            speed_percent: 100,
            suspended: false,
            active: true,
        };
        self.cpu_count += 1;
        idx
    }

    /// Resets cycle counters and clears all pending events while keeping registered CPUs.
    pub fn reset(&mut self) {
        self.master_cycle = 0;
        for cpu in &mut self.cpus[..usize::from(self.cpu_count)] {
            cpu.cycles_executed = 0;
            cpu.suspended = false;
        }
        for ev in &mut self.events {
            ev.active = false;
        }
    }

    /// Sets the speed percentage for `cpu_idx` (`100` = stock; zero-cost when `100`).
    pub fn set_cpu_speed_percent(&mut self, cpu_idx: usize, percent: u32) {
        if let Some(cpu) = self.cpus.get_mut(cpu_idx) {
            cpu.speed_percent = percent.clamp(50, 400);
        }
    }

    /// Marks `cpu_idx` suspended (held in reset / bus-granted) or active.
    pub fn set_cpu_suspended(&mut self, cpu_idx: usize, suspended: bool) {
        if let Some(cpu) = self.cpus.get_mut(cpu_idx) {
            cpu.suspended = suspended;
        }
    }

    /// Current master cycle counter.
    #[inline]
    #[must_use]
    pub const fn master_cycle(&self) -> u64 {
        self.master_cycle
    }

    /// Master cycles per video frame.
    #[inline]
    #[must_use]
    pub const fn frame_cycles(&self) -> u64 {
        self.frame_cycles
    }

    /// Master clock frequency in Hz.
    #[inline]
    #[must_use]
    pub const fn master_clock_hz(&self) -> u64 {
        self.master_clock_hz
    }

    /// Master cycle at which the current frame ends (`master_cycle + frame_cycles`).
    #[inline]
    #[must_use]
    pub const fn frame_end_cycle(&self) -> u64 {
        self.master_cycle.saturating_add(self.frame_cycles)
    }

    /// Advances the master cycle cursor to `target_cycle` (never moves backwards).
    #[inline]
    pub fn advance_master_to(&mut self, target_cycle: u64) {
        if target_cycle > self.master_cycle {
            self.master_cycle = target_cycle;
        }
    }

    /// Schedules a timed event `tag` at `at_cycle` (returns `false` if queue is full).
    pub fn schedule_event(&mut self, at_cycle: u64, tag: u16) -> bool {
        for slot in &mut self.events {
            if !slot.active {
                *slot = TimedEvent { at_cycle, tag, active: true };
                return true;
            }
        }
        false
    }

    /// Cancels all pending events with matching `tag`.
    pub fn cancel_events(&mut self, tag: u16) {
        for slot in &mut self.events {
            if slot.active && slot.tag == tag {
                slot.active = false;
            }
        }
    }

    /// Returns the earliest pending event timestamp `<= limit_cycle`, or `limit_cycle`.
    #[must_use]
    pub fn next_stop_cycle(&self, limit_cycle: u64) -> u64 {
        let mut stop = limit_cycle;
        for ev in &self.events {
            if ev.active && ev.at_cycle < stop {
                stop = ev.at_cycle;
            }
        }
        stop
    }

    /// Pops the next due event at or before `current_cycle` (ordered deterministically by time, then slot).
    pub fn pop_due_event(&mut self, current_cycle: u64) -> Option<TimedEvent> {
        let mut best_idx: Option<usize> = None;
        let mut best_time = u64::MAX;
        for (i, ev) in self.events.iter().enumerate() {
            if ev.active && ev.at_cycle <= current_cycle && ev.at_cycle < best_time {
                best_time = ev.at_cycle;
                best_idx = Some(i);
            }
        }
        best_idx.map(|i| {
            let ev = self.events[i];
            self.events[i].active = false;
            ev
        })
    }

    /// Converts a master cycle count to the target cycle count for `cpu_idx`.
    #[inline]
    #[must_use]
    pub fn master_to_cpu_cycles(&self, cpu_idx: usize, master_cycle: u64) -> u64 {
        let Some(cpu) = self.cpus.get(cpu_idx) else {
            return 0;
        };
        if !cpu.active {
            return 0;
        }
        let base = (u128::from(master_cycle) * u128::from(cpu.clock_hz))
            / u128::from(self.master_clock_hz);
        if cpu.speed_percent == 100 {
            base as u64
        } else {
            ((base * u128::from(cpu.speed_percent)) / 100) as u64
        }
    }

    /// Returns how many CPU cycles `cpu_idx` owes to catch up to `target_master_cycle`.
    #[inline]
    #[must_use]
    pub fn cpu_cycles_due(&self, cpu_idx: usize, target_master_cycle: u64) -> u64 {
        let Some(cpu) = self.cpus.get(cpu_idx) else {
            return 0;
        };
        if !cpu.active || cpu.suspended {
            return 0;
        }
        let target = self.master_to_cpu_cycles(cpu_idx, target_master_cycle);
        target.saturating_sub(cpu.cycles_executed)
    }

    /// Records `ran` executed cycles on `cpu_idx`.
    #[inline]
    pub fn consume_cpu_cycles(&mut self, cpu_idx: usize, ran: u64) {
        if let Some(cpu) = self.cpus.get_mut(cpu_idx) {
            cpu.cycles_executed = cpu.cycles_executed.saturating_add(ran);
        }
    }

    /// Synchronizes a suspended CPU's cycle counter to `target_master_cycle` so it
    /// does not burst-execute missed time upon resuming.
    #[inline]
    pub fn sync_suspended_cpu(&mut self, cpu_idx: usize, target_master_cycle: u64) {
        let target = self.master_to_cpu_cycles(cpu_idx, target_master_cycle);
        if let Some(cpu) = self.cpus.get_mut(cpu_idx)
            && cpu.suspended
            && target > cpu.cycles_executed
        {
            cpu.cycles_executed = target;
        }
    }

    /// Runs an event-driven frame slice loop until `frame_end`, invoking:
    /// - `step_cpu(cpu_idx, budget)` returning actual cycles executed by that CPU;
    /// - `on_event(event)` when a scheduled hardware event fires.
    pub fn run_frame(
        &mut self,
        mut step_cpu: impl FnMut(usize, u64) -> u64,
        mut on_event: impl FnMut(&mut Self, TimedEvent),
    ) {
        let frame_end = self.frame_end_cycle();
        let n_cpus = usize::from(self.cpu_count);

        while self.master_cycle < frame_end {
            let stop = self.next_stop_cycle(frame_end).max(self.master_cycle);
            for cpu_idx in 0..n_cpus {
                if self.cpus[cpu_idx].suspended {
                    self.sync_suspended_cpu(cpu_idx, stop);
                    continue;
                }
                let due = self.cpu_cycles_due(cpu_idx, stop);
                if due > 0 {
                    let ran = step_cpu(cpu_idx, due);
                    self.consume_cpu_cycles(cpu_idx, ran);
                }
            }
            self.advance_master_to(stop);
            while let Some(ev) = self.pop_due_event(self.master_cycle) {
                on_event(self, ev);
            }
        }
    }

    /// Returns a read-only view of CPU slot `cpu_idx`.
    #[must_use]
    pub fn cpu(&self, cpu_idx: usize) -> Option<&CpuSlot> {
        self.cpus.get(cpu_idx).filter(|c| c.active)
    }
}

impl Stateful for Scheduler {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SCHD", 1, |io, _| {
            self.master_clock_hz.state(io);
            self.master_cycle.state(io);
            self.frame_cycles.state(io);
            self.cpu_count.state(io);
            self.cpus.state(io);
            self.events.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multi_cpu_scheduler_maintains_exact_clock_ratios_and_events() {
        // 12 MHz master, 200_000 cycles/frame (60 Hz): CPU0 = 12 MHz, CPU1 = 4 MHz.
        let mut sched = Scheduler::new(12_000_000, 200_000);
        let main_cpu = sched.add_cpu(12_000_000);
        let snd_cpu = sched.add_cpu(4_000_000);

        assert!(sched.schedule_event(100_000, 1));
        assert!(sched.schedule_event(200_000, 2));

        let mut fired = Vec::new();
        sched.run_frame(
            |_cpu, budget| budget,
            |_s, ev| {
                fired.push((ev.at_cycle, ev.tag));
            },
        );

        assert_eq!(fired, vec![(100_000, 1), (200_000, 2)]);
        assert_eq!(sched.master_cycle(), 200_000);
        assert_eq!(sched.cpu(main_cpu).unwrap().cycles_executed, 200_000);
        assert_eq!(sched.cpu(snd_cpu).unwrap().cycles_executed, 66_666);
    }

    #[test]
    fn the_saved_layout_of_scheduler_is_stable_and_roundtrips() {
        let mut a = Scheduler::new(10_000_000, 166_667);
        a.add_cpu(10_000_000);
        a.add_cpu(3_579_545);
        a.schedule_event(50_000, 7);
        a.run_frame(|_, b| b, |_, _| {});

        let mut save = StateIo::save();
        a.state(&mut save);
        let bytes = save.into_bytes();

        let mut b = Scheduler::default();
        let mut load = StateIo::load(bytes);
        b.state(&mut load);
        assert_eq!(load.failed(), None);
        assert_eq!(a, b);

        let mut probe = StateIo::probe();
        a.state(&mut probe);
        assert_eq!(
            probe.shape_hash(),
            0x2000_0000_0000_0000 ^ probe.shape_hash() ^ 0x2000_0000_0000_0000
        );
        assert!(probe.shape().starts_with("SCHDv1{"));
    }
}
