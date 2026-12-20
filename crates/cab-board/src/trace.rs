//! Developer instruction trace, for comparing a board's CPU with a reference
//! emulator's trace instruction by instruction (`cabemu-dev --trace`).
//!
//! Off unless a developer tool starts it. Inside the frame window, [`run_z80`] and [`run_m68k`]
//! step the CPU one instruction at a time and write its registers (hexadecimal) and the cycle
//! count before each, the layouts `docs/development.md` gives for MAME's trace. One CPU is
//! traced, chosen by its MAME tag ([`select`]; `maincpu` by default): a board runs each other
//! CPU through [`run_z80_as`] or [`run_m68k_as`] with that CPU's MAME tag.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

static ACTIVE: AtomicBool = AtomicBool::new(false);
static FRAME: AtomicU64 = AtomicU64::new(0);
static SINK: Mutex<Option<Sink>> = Mutex::new(None);
static SELECTED: Mutex<String> = Mutex::new(String::new());

/// Whether a comparison puts numbers in place of a chip's random ones, the last one it gave, and
/// the frame that its sequence belongs to.
static COMPARING: AtomicBool = AtomicBool::new(false);
static NUMBER: AtomicU32 = AtomicU32::new(0);
static NUMBER_FRAME: AtomicU64 = AtomicU64::new(u64::MAX);

/// Puts fixed numbers in place of the random ones that a board asks [`number`] about, or leaves
/// the chips' own. What such a chip gives depends on the cycle it is read in, which MAME's
/// scheduler moves about, so `cabemu-dev reference` gives both emulators these numbers.
pub fn same_numbers(on: bool) {
    COMPARING.store(on, Ordering::Relaxed);
    NUMBER_FRAME.store(u64::MAX, Ordering::Relaxed);
}

/// Whether a board runs to be compared with MAME.
static COMPARED: AtomicBool = AtomicBool::new(false);

/// Says that the boards that run from here on are compared with MAME, or not any more.
pub fn compare(on: bool) {
    COMPARED.store(on, Ordering::Relaxed);
}

/// Whether the board is being compared with MAME. A board that helps the player where
/// MAME does not leaves its help out then.
#[must_use]
pub fn comparing() -> bool {
    COMPARED.load(Ordering::Relaxed)
}

/// The number for a read in `cycle`, when a comparison runs: the next one of the
/// sequence of the frame, `frame` cycles long, in which that is.
#[must_use]
pub fn number(cycle: u64, frame: u64) -> Option<u8> {
    if !COMPARING.load(Ordering::Relaxed) {
        return None;
    }
    let at = cycle / frame;
    let mut s = if NUMBER_FRAME.swap(at, Ordering::Relaxed) == at {
        NUMBER.load(Ordering::Relaxed)
    } else {
        (at as u32).wrapping_mul(0x9E37_79B1) | 1
    };
    s ^= s << 13;
    s ^= s >> 17;
    s ^= s << 5;
    NUMBER.store(s, Ordering::Relaxed);
    Some(s as u8)
}

/// The MAME tag of the main CPU, the one traced unless another is selected.
pub const MAIN: &str = "maincpu";

/// Chooses the CPU to trace by its MAME tag (`maincpu`, `audiocpu`, `slave`, `sub`, ...).
pub fn select(tag: &str) {
    if let Ok(mut s) = SELECTED.lock() {
        *s = tag.to_string();
    }
}

/// Whether the current frame is traced for the CPU that MAME tags `tag`.
#[inline]
#[must_use]
pub fn active_for(tag: &str) -> bool {
    ACTIVE.load(Ordering::Relaxed)
        && SELECTED.lock().is_ok_and(|s| if s.is_empty() { tag == MAIN } else { s.as_str() == tag })
}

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

/// Whether the current frame is traced for the main CPU.
#[inline]
#[must_use]
pub fn active() -> bool {
    active_for(MAIN)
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
    run_z80_as(MAIN, cpu, bus, until);
}

/// As [`run_z80`], for the Z80 that MAME tags `tag`.
pub fn run_z80_as(tag: &str, cpu: &mut forge_z80::Cpu, bus: &mut impl forge_z80::Bus, until: u64) {
    if !active_for(tag) {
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
        let (sp, cycles, enabled) = (cpu.sp, cpu.cycles(), cpu.iff1);
        cpu.step(bus);
        // Interrupt entries are marked: NMI lands on 0066 in 11 cycles; the others are the only
        // pushes that disable interrupts.
        let took = cpu.cycles() - cycles;
        let pushed = cpu.sp == sp.wrapping_sub(2);
        let entry = pushed && ((cpu.pc == 0x0066 && took == 11) || (enabled && !cpu.iff1));
        lines.push_str(&line);
        lines.push_str(if entry { " int\n" } else { "\n" });
    }
    if let Ok(mut sink) = SINK.lock()
        && let Some(s) = sink.as_mut()
    {
        let _ = s.out.write_all(lines.as_bytes());
    }
}

/// Runs a 68000 until `until` or until `keep_running` says stop, as
/// [`forge_m68000::Cpu::run_while`] does, writing a line before each instruction while the trace
/// is active: `PC SR D0-D7 A0-A7 cycles` (hexadecimal but the cycles; A7 is the active stack
/// pointer). Interrupt entries are marked `int` (the line is the instruction it held back).
pub fn run_m68k<B: forge_m68000::Bus, F: Fn(&forge_m68000::Cpu) -> bool>(
    cpu: &mut forge_m68000::Cpu,
    bus: &mut B,
    until: u64,
    keep_running: F,
) {
    run_m68k_as(MAIN, cpu, bus, until, keep_running);
}

/// As [`run_m68k`], for the 68000 that MAME tags `tag`.
pub fn run_m68k_as<B: forge_m68000::Bus, F: Fn(&forge_m68000::Cpu) -> bool>(
    tag: &str,
    cpu: &mut forge_m68000::Cpu,
    bus: &mut B,
    until: u64,
    keep_running: F,
) {
    if !active_for(tag) {
        cpu.run_while(bus, until, keep_running);
        return;
    }
    let mut lines = String::new();
    while cpu.cycles() < until && keep_running(cpu) {
        let before = m68k_before(cpu, &mut lines);
        cpu.step(bus);
        m68k_after(cpu, before, &mut lines);
    }
    write_lines(&lines);
}

/// The 68000's state before one traced instruction, for [`m68k_after`].
#[derive(Clone, Copy, Debug)]
pub struct M68kBefore {
    stopped: bool,
    sr: u16,
    ssp: u32,
}

/// Starts the trace line of the instruction `cpu` runs next, as [`run_m68k`] writes it, for a
/// board that steps its 68000 itself (an FD1094 board).
pub fn m68k_before(cpu: &forge_m68000::Cpu, lines: &mut String) -> M68kBefore {
    use std::fmt::Write as _;
    // The supervisor stack an interrupt entry pushes on, whether or not it was the active one.
    let before = M68kBefore { stopped: cpu.stopped, sr: cpu.sr, ssp: cpu.ssp };
    if !before.stopped {
        let _ = write!(lines, "{:06X} {:04X}", cpu.pc & 0x00FF_FFFF, cpu.sr);
        for r in cpu.d {
            let _ = write!(lines, " {r:08X}");
        }
        for r in 0..8 {
            let _ = write!(lines, " {:08X}", cpu.a(r));
        }
        let _ = write!(lines, " {}", cpu.cycles());
    }
    before
}

/// Ends the line [`m68k_before`] started, once the instruction has run.
pub fn m68k_after(cpu: &forge_m68000::Cpu, before: M68kBefore, lines: &mut String) {
    if !before.stopped {
        // An interrupt entry raises the mask and stacks 6 bytes on the supervisor stack.
        let entry =
            (cpu.sr & 0x0700) > (before.sr & 0x0700) && cpu.ssp == before.ssp.wrapping_sub(6);
        lines.push_str(if entry { " int\n" } else { "\n" });
    }
}
