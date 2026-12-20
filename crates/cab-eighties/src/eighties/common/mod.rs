//! What these boards share: the shell that makes an [`ArcadeDriver`] of a [`Board`], its clock
//! grid, input ports, tiles and sprites, sound streams and the Taito 68705 interface.

pub mod gfx;
pub mod mcu;
pub mod namco_io;
pub mod pc060ha;
pub mod ports;
pub mod roms;
pub mod sound;
pub mod taito_sound;
pub mod upi;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_state::{StateIo, Stateful};
use ports::Ports;

use crate::{ArcadeDriver, ControlHint, DriverConfig, FrameInput, VideoFrame};

/// The frame rate as a fraction, and where its frames and lines fall on a CPU's clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid {
    /// Frames in `den` seconds.
    pub num: u64,
    /// Seconds of `num` frames.
    pub den: u64,
}

impl Grid {
    /// `pixel_clock` Hz with `pixels` a frame.
    #[must_use]
    pub const fn raw(pixel_clock: u64, pixels: u64) -> Self {
        Self { num: pixel_clock, den: pixels }
    }

    /// A whole number of frames a second.
    #[must_use]
    pub const fn hz(rate: u64) -> Self {
        Self { num: rate, den: 1 }
    }

    /// The cycle of a `clock` Hz CPU at whose first instruction's end part `part` of `parts` of frame
    /// `frame` starts. An event that falls on a cycle belongs to the instruction that starts with it,
    /// or to the one that ends there: MAME counts time in attoseconds and drops what is left of a
    /// cycle's and of a pixel's length, and whichever loses more decides.
    #[must_use]
    pub fn at(self, clock: u64, frame: u64, part: u64, parts: u64) -> u64 {
        const SECOND: u128 = 1_000_000_000_000_000_000;
        let period = SECOND / u128::from(self.num) * u128::from(self.den);
        let within =
            if part == parts { period } else { period / u128::from(parts) * u128::from(part) };
        let cycle = SECOND / u128::from(clock);
        ((u128::from(frame) * period + within) / cycle) as u64
    }

    /// The output samples of frame `frame`.
    fn samples(self, frame: u64) -> usize {
        let upto = |k: u64| {
            (u128::from(k) * u128::from(DEFAULT_SAMPLE_RATE) * u128::from(self.den)
                / u128::from(self.num)) as u64
        };
        (upto(frame + 1) - upto(frame)) as usize
    }
}

/// The cycle of a `to` Hz clock at cycle `at` of a `from` Hz one.
#[inline]
#[must_use]
pub fn convert(at: u64, from: u64, to: u64) -> u64 {
    (u128::from(at) * u128::from(to) / u128::from(from)) as u64
}

/// What a board gets for a frame.
pub struct Frame<'a> {
    /// The frame's number from power on.
    pub index: u64,
    /// The input ports, in the order of [`Board::PORTS`].
    pub ports: &'a [u16],
    /// The controls themselves, for dials, pedals and guns.
    pub input: &'a FrameInput,
    /// The main CPU's speed in percent.
    pub percent: u64,
}

impl Frame<'_> {
    /// Whether the frame starts with a vertical blank: each but the first, as power on is not one.
    #[must_use]
    pub const fn vblank(&self) -> bool {
        self.index > 0
    }

    /// Runs the main CPU to `until`, at the speed the player chose.
    pub fn run(&self, cpu: &mut forge_z80::Cpu, bus: &mut impl forge_z80::Bus, until: u64) {
        self.run_as(crate::trace::MAIN, cpu, bus, until);
    }

    /// As [`Frame::run`], for a main CPU that MAME calls `tag`.
    pub fn run_as(
        &self,
        tag: &str,
        cpu: &mut forge_z80::Cpu,
        bus: &mut impl forge_z80::Bus,
        until: u64,
    ) {
        if self.percent == 100 {
            crate::trace::run_z80_as(tag, cpu, bus, until);
        } else {
            let from = cpu.cycles();
            cpu.run(bus, from + until.saturating_sub(from) * self.percent / 100);
            cpu.set_cycles(until.max(from));
        }
    }
}

/// A Z80's interrupt lines.
#[derive(Clone, Copy, Debug, Default)]
pub struct Lines {
    /// An interrupt that ends as the processor takes it.
    pub once: bool,
    /// One whose line a device holds until it is served.
    pub held: bool,
    /// What the bus holds as the interrupt is taken: an address's low byte or an instruction.
    pub vector: Option<u8>,
    /// The NMI has come and was not taken yet.
    pub nmi: bool,
}

impl Stateful for Lines {
    fn state(&mut self, io: &mut StateIo) {
        self.once.state(io);
        self.held.state(io);
        self.vector.state(io);
        self.nmi.state(io);
    }
}

/// What a Z80 reaches, for boards whose interrupts come between its runs or from its own accesses.
/// [`On`] makes a bus of it.
pub trait Map {
    /// Fetches an opcode, where an encrypted processor sees another byte.
    #[inline(always)]
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        self.read(address, at)
    }

    /// Reads memory.
    fn read(&mut self, address: u16, at: u64) -> u8;

    /// Writes memory.
    fn write(&mut self, address: u16, value: u8, at: u64);

    /// Reads an I/O port.
    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    /// Writes an I/O port.
    fn output(&mut self, _port: u16, _value: u8, _at: u64) {}

    /// Its interrupt lines.
    fn lines(&mut self) -> &mut Lines;
}

/// The bus of a [`Map`].
pub struct On<'a, M: Map>(pub &'a mut M);

impl<M: Map> forge_z80::Bus for On<'_, M> {
    #[inline(always)]
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        self.0.fetch(address, at)
    }

    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        self.0.read(address, at)
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        self.0.write(address, value, at);
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        self.0.input(port, at)
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        self.0.output(port, value, at);
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        let l = self.0.lines();
        l.once || l.held
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.int(at) { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        let l = self.0.lines();
        l.once = false;
        l.vector.unwrap_or(0xFF)
    }

    fn nmi(&mut self, _at: u64) -> bool {
        std::mem::take(&mut self.0.lines().nmi)
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.lines().nmi { at } else { u64::MAX }
    }
}

/// A Z80 beside the main one, with its reset line.
#[derive(Clone, Copy, Debug)]
pub struct Side {
    /// The processor.
    pub cpu: forge_z80::Cpu,
    held: bool,
}

impl Default for Side {
    fn default() -> Self {
        Self { cpu: crate::z80::power_on(), held: false }
    }
}

impl Side {
    /// Runs it to its cycle `until`; `tag` is MAME's name for it, for traces.
    #[inline]
    pub fn run(&mut self, tag: &str, bus: &mut impl forge_z80::Bus, until: u64) {
        if self.held {
            self.cpu.set_cycles(until.max(self.cpu.cycles()));
        } else {
            crate::trace::run_z80_as(tag, &mut self.cpu, bus, until);
        }
    }

    /// Its reset line.
    pub fn hold(&mut self, on: bool) {
        if on {
            self.cpu.reset();
        }
        self.held = on;
    }

    /// Its reset line, changed at its cycle `at`: one let go starts there.
    pub fn hold_at(&mut self, on: bool, at: u64) {
        if self.held && !on {
            self.cpu.set_cycles(at);
        }
        self.hold(on);
    }

    /// Whether it is held in reset.
    #[must_use]
    pub const fn held(&self) -> bool {
        self.held
    }
}

impl Stateful for Side {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.held.state(io);
    }
}

/// What a 6809 is connected to, with its interrupt lines.
pub trait Bus6809: forge_m6809::Bus {
    /// Its IRQ line. A board that drops the line as the interrupt is taken does so when the vector
    /// at `$FFF8` is read.
    fn irq(&self) -> bool;

    /// Its FIRQ line.
    fn firq(&self) -> bool {
        false
    }

    /// Whether its run ends here, before its time: after a write that stops or starts another
    /// processor, say.
    fn pauses(&self) -> bool {
        false
    }

    /// The board's cycle at which the next instruction starts.
    fn clock(&mut self, _at: u64) {}
}

/// Runs a 6809 to its cycle `until`. What its bus calls pure must not change before then but by its
/// own writes. A trace gets the cycles with `ahead` added.
fn run_6809(tag: &str, cpu: &mut forge_m6809::Cpu, bus: &mut impl Bus6809, until: u64, ahead: u64) {
    let traced = crate::trace::active_for(tag);
    while cpu.cycles() < until && !bus.pauses() {
        cpu.set_irq(bus.irq());
        cpu.set_firq(bus.firq());
        bus.clock(cpu.cycles().wrapping_add(ahead));
        if traced {
            let line = format!(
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
                cpu.cycles().wrapping_add(ahead)
            );
            let s = cpu.s;
            // An interrupt's entry stacks every register in 19 cycles, and a fast one's three bytes in 10.
            let entry = matches!((cpu.step(bus), s.wrapping_sub(cpu.s)), (19, 12) | (10, 3));
            crate::trace::write_lines(&(line + if entry { " int\n" } else { "\n" }));
            continue;
        }
        let from = cpu.pc;
        cpu.step(bus);
        if cpu.branched_back(from) {
            cpu.pass_wait(bus, until.saturating_sub(cpu.cycles()) as u32);
        }
    }
}

/// The cycles from a 6809's reset to its first instruction, as MAME's trace shows them.
const RESET_6809: u64 = 4;

/// A 6809 with its reset line and a clock that a board can set apart from its own count.
#[derive(Clone, Debug, Default)]
pub struct Side6809 {
    /// The processor.
    pub cpu: forge_m6809::Cpu,
    held: bool,
    /// What the board's clock is ahead of the processor's count, modulo 2^64.
    ahead: u64,
}

impl Side6809 {
    /// Its time on the board's clock.
    #[must_use]
    pub fn now(&self) -> u64 {
        self.cpu.cycles().wrapping_add(self.ahead)
    }

    /// The processor starts at the address in its reset vector, [`RESET_6809`] cycles later.
    pub fn restart(&mut self, bus: &mut impl Bus6809) {
        self.cpu.reset(bus);
        self.ahead = self.ahead.wrapping_add(RESET_6809);
    }

    /// Runs it to its cycle `until`, counted from power on.
    pub fn run(&mut self, tag: &str, bus: &mut impl Bus6809, until: u64) {
        if self.held {
            self.ahead = self.now().max(until).wrapping_sub(self.cpu.cycles());
        } else {
            run_6809(tag, &mut self.cpu, bus, until.wrapping_sub(self.ahead), self.ahead);
        }
    }

    /// As [`Side6809::run`], at `percent` of its speed.
    pub fn run_at(&mut self, tag: &str, bus: &mut impl Bus6809, until: u64, percent: u64) {
        if percent == 100 || self.held {
            return self.run(tag, bus, until);
        }
        let budget = until.saturating_sub(self.now()) * percent / 100;
        let end = self.cpu.cycles() + budget;
        run_6809(tag, &mut self.cpu, bus, end, self.ahead);
        if !bus.pauses() {
            self.ahead = until.wrapping_sub(self.cpu.cycles());
        }
    }

    /// Its reset line.
    pub fn hold(&mut self, on: bool, bus: &mut impl Bus6809) {
        if self.held && !on {
            self.restart(bus);
        }
        self.held = on;
    }
}

impl Stateful for Side6809 {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.held.state(io);
        self.ahead.state(io);
    }
}

/// Steps a 6800 family processor and writes its trace line, `PC A B X S CC cycles`; an interrupt's
/// entry has none.
pub fn trace_m6800(cpu: &mut forge_m6800::Cpu, bus: &mut impl forge_m6800::Bus) {
    let line = format!(
        "{:04X} {:02X} {:02X} {:04X} {:04X} {:02X} {}\n",
        cpu.pc, cpu.a, cpu.b, cpu.x, cpu.sp, cpu.cc, cpu.cycles
    );
    let sp = cpu.sp;
    cpu.step(bus);
    if cpu.sp != sp.wrapping_sub(7) {
        crate::trace::write_lines(&line);
    }
}

/// Steps an MCS-48 processor that MAME calls `tag`, and writes its trace line, `PC A R0..R7 P1 P2 cycles`, while it is traced.
pub fn step_mcs48(tag: &str, cpu: &mut forge_mcs48::Cpu, bus: &mut impl forge_mcs48::Bus) {
    if crate::trace::active_for(tag) {
        use std::fmt::Write;
        let mut line = format!("{:04X} {:02X} ", cpu.pc, cpu.a);
        for r in 0..8 {
            let _ = write!(line, "{:02X}", cpu.register(r));
        }
        let _ = writeln!(line, " {:02X} {:02X} {}", cpu.p1, cpu.p2, cpu.cycles());
        crate::trace::write_lines(&line);
    }
    cpu.step(bus);
}

/// A board: its processors, picture and sound. [`Shell`] does the rest.
pub trait Board: Send + Sized {
    /// The tags of the input ports the board reads, in the order it gets them.
    const PORTS: &'static [&'static str];

    /// The board of `set` at power on.
    ///
    /// # Errors
    /// When a ROM region is missing.
    fn new(set: &LoadedRomSet) -> Result<Self, String>;

    /// Its frame rate.
    fn grid(&self) -> Grid;

    /// What it is made of, for the menu.
    fn summary(&self) -> &'static str;

    /// The reset line.
    fn reset(&mut self);

    /// Runs a frame, which starts at vertical blank.
    fn frame(&mut self, io: &Frame<'_>);

    /// Draws the picture.
    fn draw(&mut self, rgba: &mut [u8]);

    /// Adds the frame's sound.
    fn mix(&mut self, mixer: &mut AudioMixer);

    /// The work RAM.
    fn ram(&mut self) -> &mut [u8];

    /// Saves or restores the board.
    fn state(&mut self, io: &mut StateIo);

    /// Battery-backed RAM.
    fn saved(&mut self) -> Option<&mut [u8]> {
        None
    }

    /// The controls, when they are not the standard layout's.
    fn hints(&self) -> Vec<ControlHint> {
        Vec::new()
    }

    /// The light guns.
    fn guns(&self) -> usize {
        0
    }
}

/// An [`ArcadeDriver`] of a [`Board`].
pub struct Shell<B: Board> {
    desc: &'static RomSetDesc,
    board: B,
    ports: Ports,
    config: DriverConfig,
    frames: u64,
    rgba: Vec<u8>,
    mixer: AudioMixer,
    saved: Vec<u8>,
}

/// Makes the driver of a board; `create` of a [`crate::registry::DriverFactory`].
///
/// # Errors
/// When the set misses a region, or the table of input ports the set.
pub fn create<B: Board + 'static>(
    set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Shell::<B>::new(set.desc, B::new(set)?, *config)?))
}

/// The region `name` of `set`.
///
/// # Errors
/// When there is none.
pub fn region<'a>(set: &'a LoadedRomSet, name: &str) -> Result<&'a [u8], String> {
    set.region(name).ok_or_else(|| format!("{}: no region {name}", set.desc.shortname))
}

impl<B: Board> Shell<B> {
    /// The driver of `board`.
    ///
    /// # Errors
    /// When the table of input ports has no line for the set.
    pub fn new(desc: &'static RomSetDesc, board: B, config: DriverConfig) -> Result<Self, String> {
        let ports = Ports::find(desc.shortname, B::PORTS)
            .or_else(|| Ports::find(desc.canonical_parent(), B::PORTS))
            .ok_or_else(|| format!("{}: no input ports", desc.shortname))?;
        let size = (desc.screen.width * desc.screen.height * 4) as usize;
        Ok(Self {
            desc,
            board,
            ports,
            config,
            frames: 0,
            rgba: vec![0; size],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            saved: Vec::new(),
        })
    }

    fn keep_saved(&mut self) {
        self.saved.clear();
        if let Some(s) = self.board.saved() {
            self.saved.extend_from_slice(s);
        }
    }
}

impl<B: Board> ArcadeDriver for Shell<B> {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        self.board.summary().to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let ports = self.ports.read(input, &self.config);
        self.mixer.begin_frame(self.board.grid().samples(self.frames));
        self.board.frame(&Frame {
            index: self.frames,
            ports,
            input,
            percent: u64::from(self.config.cpu_speed_percent.clamp(25, 400)),
        });
        self.frames += 1;
        if render_video {
            self.board.draw(&mut self.rgba);
        }
        // The chips make their samples in any case, and only a mix uses them up.
        self.board.mix(&mut self.mixer);
        if !render_audio {
            self.mixer.begin_frame(0);
        }
        let _ = self.mixer.finish_frame(false);
        self.keep_saved();
    }

    fn reset(&mut self) {
        self.board.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        let s = &self.desc.screen;
        VideoFrame { width: s.width, height: s.height, rgba: &self.rgba }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SH80", 1, |io, _| {
            self.frames.state(io);
            self.ports.state(io);
        });
        self.board.state(io);
        self.mixer.state(io);
    }

    fn nvram(&self) -> Option<&[u8]> {
        (!self.saved.is_empty()).then_some(&self.saved[..])
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if let Some(s) = self.board.saved() {
            let n = s.len().min(data.len());
            s[..n].copy_from_slice(&data[..n]);
        }
        self.keep_saved();
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(self.board.ram())
    }

    fn light_guns(&self) -> usize {
        self.board.guns()
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        self.board.hints()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_event_on_a_cycle_goes_to_the_side_that_mame_gives_it() {
        // Dynamic Ski's 16th blank, seen in a trace of MAME: the instruction that ends at 799,999 is
        // not yet interrupted. At 4 MHz a cycle is a whole number of attoseconds, and a frame is not.
        assert_eq!(Grid::hz(60).at(3_000_000, 16, 0, 1), 800_000);
        assert_eq!(Grid::hz(60).at(4_000_000, 3, 0, 1), 199_999);
        // Between two cycles it is the last one before.
        assert_eq!(Grid::hz(60).at(4_000_000, 1, 0, 1), 66_666);
        let g = Grid::raw(6_000_000, 384 * 264);
        assert_eq!(g.at(6_000_000, 2, 0, 1), 2 * 384 * 264);
        assert_eq!(g.at(3_000_000, 2, 0, 1), 384 * 264 - 1);
    }

    #[test]
    fn the_parts_of_a_frame_meet() {
        for g in [Grid::raw(6_000_000, 384 * 264), Grid::hz(60), Grid { num: 119, den: 2 }] {
            for clock in [1_664_000, 3_072_000, 6_000_000] {
                assert_eq!(g.at(clock, 7, 5, 5), g.at(clock, 8, 0, 5));
                assert!((1..=264).all(|i| g.at(clock, 7, i - 1, 264) <= g.at(clock, 7, i, 264)));
            }
        }
    }

    /// A Z80 that halts with its interrupts on, and counts those it takes.
    struct Sleeper {
        rom: [u8; 0x70],
        count: u8,
        lines: Lines,
    }

    impl Map for Sleeper {
        fn read(&mut self, address: u16, _at: u64) -> u8 {
            match usize::from(address) {
                a @ 0..0x70 => self.rom[a],
                0x8000 => self.count,
                _ => 0,
            }
        }

        fn write(&mut self, address: u16, value: u8, _at: u64) {
            if address == 0x8000 {
                self.count = value;
            }
        }

        fn lines(&mut self) -> &mut Lines {
            &mut self.lines
        }
    }

    #[test]
    fn a_halted_z80_takes_an_interrupt_that_came_before_its_run() {
        let mut m = Sleeper { rom: [0; 0x70], count: 0, lines: Lines::default() };
        // LD SP,$9000; LD HL,$8000; IM 1; EI; HALT; JR -4
        m.rom[..12]
            .copy_from_slice(&[0x31, 0, 0x90, 0x21, 0, 0x80, 0xED, 0x56, 0xFB, 0x76, 0x18, 0xFC]);
        // INC (HL); EI; RETI, and INC (HL) twice; RETN
        m.rom[0x38..0x3C].copy_from_slice(&[0x34, 0xFB, 0xED, 0x4D]);
        m.rom[0x66..0x6A].copy_from_slice(&[0x34, 0x34, 0xED, 0x45]);
        let mut z80 = Side::default();
        z80.run("maincpu", &mut On(&mut m), 1000);
        m.lines.once = true;
        z80.run("maincpu", &mut On(&mut m), 2000);
        assert_eq!(m.count, 1);
        m.lines.nmi = true;
        z80.run("maincpu", &mut On(&mut m), 3000);
        assert_eq!(m.count, 3);
    }

    #[test]
    fn a_6809_at_another_speed_keeps_the_boards_clock() {
        struct Nops(bool);
        impl forge_m6809::Bus for Nops {
            fn read(&mut self, _addr: u16) -> u8 {
                0x12
            }
            fn write(&mut self, _addr: u16, _val: u8) {}
        }
        impl Bus6809 for Nops {
            fn irq(&self) -> bool {
                self.0
            }
        }
        for (percent, ran) in [(50, 500), (100, 1000), (200, 2000)] {
            let mut s = Side6809::default();
            let before = s.cpu.cycles();
            for until in (100..=1000).step_by(100) {
                s.run_at("maincpu", &mut Nops(false), until, percent);
            }
            assert_eq!((s.now(), s.cpu.cycles() - before), (1000, ran));
        }
    }

    #[test]
    fn a_second_of_frames_has_a_second_of_samples() {
        let g = Grid::raw(6_000_000, 384 * 264);
        let n: usize = (0..59_186).map(|k| g.samples(k)).sum();
        assert_eq!(n as u64, 59_186 * 44_100 * g.den / g.num);
    }
}
