//! Developer instruction trace, for comparing a board's CPU with a reference
//! emulator's trace instruction by instruction (`cabemu-dev --trace`).
//!
//! Off unless a developer tool starts it. Inside the frame window, [`run_z80`] steps the CPU
//! one instruction at a time and writes `PC AF BC DE HL IX IY SP` (hexadecimal) and the cycle
//! count before each, the layout `docs/development.md` gives for MAME's trace.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static ACTIVE: AtomicBool = AtomicBool::new(false);
static FRAME: AtomicU64 = AtomicU64::new(0);
static SINK: Mutex<Option<Sink>> = Mutex::new(None);

struct Sink {
    from: u64,
    to: u64,
    out: BufWriter<File>,
}

/// Starts writing a trace to `path` for the frames `from..=to` (counted from 0).
///
/// # Errors
///
/// When the file cannot be created.
pub fn start(path: &str, from: u64, to: u64) -> std::io::Result<()> {
    let out = BufWriter::new(File::create(path)?);
    if let Ok(mut sink) = SINK.lock() {
        *sink = Some(Sink { from, to, out });
    }
    update(FRAME.load(Ordering::Relaxed));
    Ok(())
}

/// Tells the trace which frame runs next.
pub fn set_frame(frame: u64) {
    FRAME.store(frame, Ordering::Relaxed);
    update(frame);
}

/// Flushes and closes the trace.
pub fn finish() {
    ACTIVE.store(false, Ordering::Relaxed);
    if let Ok(mut sink) = SINK.lock()
        && let Some(mut s) = sink.take()
    {
        let _ = s.out.flush();
    }
}

fn update(frame: u64) {
    let on = SINK
        .lock()
        .ok()
        .and_then(|s| s.as_ref().map(|s| (s.from..=s.to).contains(&frame)))
        .unwrap_or(false);
    ACTIVE.store(on, Ordering::Relaxed);
}

/// Whether the current frame is traced.
#[inline]
#[must_use]
pub fn active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

/// Writes lines a board's own tracer made (for a CPU this module does not step).
pub fn write_lines(lines: &str) {
    if let Ok(mut sink) = SINK.lock()
        && let Some(s) = sink.as_mut()
    {
        let _ = s.out.write_all(lines.as_bytes());
    }
}

/// Runs a Z80 until `until`, as [`forge_z80::Cpu::run`] does, writing a line
/// before each instruction while the trace is active.
pub fn run_z80(cpu: &mut forge_z80::Cpu, bus: &mut impl forge_z80::Bus, until: u64) {
    if !active() {
        cpu.run(bus, until);
        return;
    }
    let mut lines = String::new();
    while cpu.cycles() < until {
        if cpu.halted {
            cpu.step(bus);
            continue;
        }
        let line = format!(
            "{:04X} {:02X}{:02X} {:04X} {:04X} {:04X} {:04X} {:04X} {:04X} {}",
            cpu.pc,
            cpu.a,
            cpu.f,
            cpu.bc,
            cpu.de,
            cpu.hl,
            cpu.ix,
            cpu.iy,
            cpu.sp,
            cpu.cycles()
        );
        let (sp, cycles) = (cpu.sp, cpu.cycles());
        cpu.step(bus);
        // Interrupt entries are marked: NMI lands on 0066, mode 1 on 0038 in 13 cycles
        // (RST 38h takes 11), mode 2 takes 19.
        let took = cpu.cycles() - cycles;
        let pushed = cpu.sp == sp.wrapping_sub(2);
        let entry = pushed
            && ((cpu.pc == 0x0066 && took == 11) || (cpu.pc == 0x0038 && took == 13) || took == 19);
        lines.push_str(&line);
        lines.push_str(if entry { " int\n" } else { "\n" });
    }
    if let Ok(mut sink) = SINK.lock()
        && let Some(s) = sink.as_mut()
    {
        let _ = s.out.write_all(lines.as_bytes());
    }
}
