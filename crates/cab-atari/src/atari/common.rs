//! What Atari's 68000 boards have in common: the frame cut in lines, the interrupt lines, the
//! link to the sound computer, the watchdog, the EEPROM, the picture and its colours.
//!
//! A board is a [`Machine`]: its memory map (the 68000's `Bus`), its video, and what it does
//! when a line starts. [`Cabinet`] runs it.

use cab_board::m68k::{self, Irqs};
use cab_board::{frame, trace};
use cab_rom::RomSetDesc;
use cab_sched::AudioMixer;
use forge_m68000::{Bus, Cpu};
use forge_state::{StateIo, Stateful};

use super::eeprom::Eeprom;
use super::sound::SoundBoard;
use crate::{ArcadeDriver, ArcadePad, ControlHint, FrameInput, VideoFrame};

/// The sound computer's clock, the 14.318181 MHz crystal's eighth, in Hz (as 8ths of it).
const SOUND_CLOCK: u64 = 14_318_181;

/// How a board's screen is timed. Everything is in cycles of the 68000.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    /// The 68000's clock, in eighths of a Hz.
    pub clock8: u64,
    /// Cycles in a line.
    pub line: u64,
    /// Lines in a frame.
    pub lines: u64,
    /// The picture.
    pub width: usize,
    /// The picture's lines; the vertical blank starts after them.
    pub height: usize,
}

impl Timing {
    /// Atari's usual screen on a 68000 at half the 14.318181 MHz crystal: 336 by 240 pixels, in
    /// 456 by 262.
    pub const NTSC: Self =
        Self { clock8: 14_318_181 * 4, line: 456, lines: 262, width: 336, height: 240 };

    /// Cycles in a frame.
    #[must_use]
    pub const fn frame(&self) -> u64 {
        self.line * self.lines
    }

    /// Frames a second.
    #[must_use]
    pub const fn refresh_hz(&self) -> f64 {
        self.clock8 as f64 / 8.0 / self.frame() as f64
    }

    /// The screen of a ROM set on the board.
    #[must_use]
    pub const fn screen(&self, orientation: cab_rom::Orientation) -> cab_rom::ScreenSpec {
        cab_rom::ScreenSpec {
            width: self.width as u32,
            height: self.height as u32,
            refresh_hz: self.refresh_hz(),
            orientation,
        }
    }

    /// The sound computer's cycle at the 68000's cycle `at`.
    #[must_use]
    pub const fn sound(&self, at: u64) -> u64 {
        if self.clock8 == SOUND_CLOCK * 4 {
            return at / 4;
        }
        (at as u128 * SOUND_CLOCK as u128 / self.clock8 as u128) as u64
    }
}

/// The parts around a board's 68000.
pub struct Common {
    /// The screen's timing.
    pub timing: Timing,
    /// The interrupt lines.
    pub irqs: Irqs,
    /// The sound computer, where the board has one.
    pub sound: Option<SoundBoard>,
    /// The interrupts are lines of the 68000's level rather than levels: 1 and 2 at once are 3.
    pub encoded: bool,
    /// The level at which the sound computer's answer interrupts.
    pub sound_level: u8,
    /// The settings and high scores.
    pub eeprom: Eeprom,
    /// Frames since the watchdog was kicked, and how many it waits for.
    watchdog: u8,
    watchdog_frames: u8,
    /// The cycle the frame started at, at its vertical blank.
    frame: i64,
    /// The self-test switch.
    pub service: bool,
}

impl Common {
    /// The parts after power on, with an EEPROM of `eeprom` bytes.
    #[must_use]
    pub fn new(
        timing: Timing,
        sound: Option<SoundBoard>,
        sound_level: u8,
        eeprom: usize,
        watchdog_frames: u8,
    ) -> Self {
        Self {
            timing,
            irqs: Irqs::default(),
            sound,
            encoded: false,
            sound_level,
            eeprom: Eeprom::new(eeprom, 0xFF),
            watchdog: 0,
            watchdog_frames,
            frame: -1,
            service: false,
        }
    }

    /// The same on a board whose bus reads 0 when nothing drives it.
    #[must_use]
    pub fn idle_low(mut self) -> Self {
        self.eeprom = Eeprom::new(self.eeprom.data().len(), 0);
        self
    }

    /// The level the 68000 latches at cycle `sample`.
    #[inline(always)]
    #[must_use]
    pub fn ipl(&self, sample: u64) -> u8 {
        let level = self.irqs.ipl(sample);
        if self.encoded && level == 2 && self.irqs.held & 2 != 0 && sample > self.irqs.at[1] {
            return 3;
        }
        level
    }

    /// Interrupt level `level` alone, as a 68000 that sees no other latches it at cycle `sample`.
    #[inline(always)]
    #[must_use]
    pub fn only(&self, level: u8, sample: u64) -> u8 {
        let up = self.irqs.held & 1 << level != 0 && sample > self.irqs.at[usize::from(level)];
        if up { level } else { 0 }
    }

    /// The line the beam is on at cycle `at`; the vertical blank's come after the picture's.
    #[must_use]
    pub fn line(&self, at: u64) -> i32 {
        self.beam(at).0
    }

    /// The line the beam is on at cycle `at`, and how many cycles of it are over.
    #[must_use]
    pub fn beam(&self, at: u64) -> (i32, u64) {
        let into = (at as i64 - self.frame).max(0) as u64;
        let line = into / self.timing.line + self.timing.height as u64;
        ((line % self.timing.lines) as i32, into % self.timing.line)
    }

    /// Whether the beam is in the vertical blank at cycle `at`.
    #[must_use]
    pub fn vblank(&self, at: u64) -> bool {
        self.line(at) >= self.timing.height as i32
    }

    /// Kicks the watchdog.
    pub fn kick(&mut self) {
        self.watchdog = 0;
    }

    /// Runs the sound computer to the 68000's cycle `at`.
    pub fn catch_up(&mut self, at: u64) {
        if let Some(s) = &mut self.sound {
            s.run(self.timing.sound(at));
        }
    }

    /// The 68000 gives the sound computer a command.
    pub fn command(&mut self, v: u8, at: u64) {
        self.catch_up(at);
        if let Some(s) = &mut self.sound {
            s.command(v);
        }
    }

    /// The 68000 takes the sound computer's answer, which ends its interrupt.
    pub fn answer(&mut self, at: u64) -> u8 {
        self.catch_up(at);
        self.irqs.clear(self.sound_level);
        self.sound.as_mut().map_or(0xFF, SoundBoard::take_answer)
    }

    /// The 68000 resets a JSA board.
    pub fn reset_sound(&mut self, at: u64) {
        self.catch_up(at);
        self.irqs.clear(self.sound_level);
        if let Some(s) = &mut self.sound {
            s.pulse_reset();
        }
    }

    /// Whether the last command waits for the sound computer, and an answer for the 68000.
    pub fn waiting(&mut self, at: u64) -> (bool, bool) {
        self.catch_up(at);
        self.sound.as_ref().map_or((false, false), |s| (s.command_waits(), s.answer_waits()))
    }

    /// Gives a JSA board the coin switches: the coin of player `p` is its bit `bits[p]`.
    pub fn coins<const N: usize>(&mut self, input: &FrameInput, bits: [u8; N]) {
        let coin = |p: usize| u8::from(input.pads[p].has(ArcadePad::COIN)) << bits[p];
        if let Some(s) = &mut self.sound {
            s.set_switches((0..N).fold(0, |v, p| v | coin(p)));
        }
    }

    /// Whether the watchdog resets the board at this vertical blank.
    fn starve(&mut self) -> bool {
        self.watchdog += 1;
        self.watchdog >= self.watchdog_frames
    }
}

impl Stateful for Common {
    fn state(&mut self, io: &mut StateIo) {
        self.irqs.held.state(io);
        self.irqs.at.state(io);
        if let Some(s) = &mut self.sound {
            s.state(io);
        }
        self.eeprom.state(io);
        self.watchdog.state(io);
    }
}

/// The picture, drawn from the top in pieces as the beam goes down.
pub struct Raster {
    /// Pixels across.
    pub width: usize,
    height: usize,
    rgba: Vec<u8>,
    /// The next line to draw, and whether this frame is drawn at all.
    next: i32,
    render: bool,
    /// The vertical blank is on, which comes before the picture.
    pub(super) blank: bool,
}

impl Raster {
    /// A black picture for `timing`'s screen.
    #[must_use]
    pub fn new(timing: &Timing) -> Self {
        Self {
            width: timing.width,
            height: timing.height,
            rgba: [0, 0, 0, 0xFF].repeat(timing.width * timing.height),
            next: 0,
            render: true,
            blank: false,
        }
    }

    /// Starts a frame, which is drawn or not.
    pub fn begin(&mut self, render: bool) {
        self.next = 0;
        self.render = render;
    }

    /// The whole picture.
    #[must_use]
    pub fn frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.width as u32, height: self.height as u32, rgba: &self.rgba }
    }

    /// The lines from the first undrawn one to `last`, which count as drawn then; `None` when
    /// there are none to draw, as in the vertical blank.
    pub fn take(&mut self, last: i32) -> Option<(i32, i32)> {
        let last = last.min(self.height as i32 - 1);
        let first = self.next;
        if self.blank || last < first {
            return None;
        }
        self.next = last + 1;
        self.render.then_some((first, last))
    }

    /// Line `y` of the picture, to draw in.
    pub fn line(&mut self, y: i32) -> &mut [[u8; 4]] {
        let out = &mut self.rgba[y as usize * self.width * 4..][..self.width * 4];
        out.as_chunks_mut::<4>().0
    }

    /// Puts line `y` into the picture: each entry of `line` through `colors`, whose length is a
    /// power of two.
    #[inline]
    pub fn put(&mut self, y: i32, line: &[u16], colors: &[[u8; 4]]) {
        let out = &mut self.rgba[y as usize * self.width * 4..][..self.width * 4];
        let mask = colors.len() - 1;
        for (d, &p) in out.as_chunks_mut::<4>().0.iter_mut().zip(line) {
            *d = colors[usize::from(p) & mask];
        }
    }
}

/// Colour RAM, and the colours it stands for.
pub struct Colors {
    /// The RAM.
    pub ram: Vec<u16>,
    /// Each word's colour.
    pub rgba: Vec<[u8; 4]>,
    decode: fn(u16) -> [u8; 4],
}

impl Colors {
    /// `count` colours (a power of two) that `decode` reads.
    #[must_use]
    pub fn new(count: usize, decode: fn(u16) -> [u8; 4]) -> Self {
        Self { ram: vec![0; count], rgba: vec![decode(0); count], decode }
    }

    /// Sets word `i`.
    pub fn set(&mut self, i: usize, v: u16) {
        self.ram[i] = v;
        self.rgba[i] = (self.decode)(v);
    }
}

impl Stateful for Colors {
    fn state(&mut self, io: &mut StateIo) {
        for v in &mut self.ram {
            v.state(io);
        }
        if io.loading() {
            for (c, &v) in self.rgba.iter_mut().zip(&self.ram) {
                *c = (self.decode)(v);
            }
        }
    }
}

/// `old` with the bits of `new` that `mask` covers.
#[inline(always)]
#[must_use]
pub const fn merge(old: u16, new: u16, mask: u16) -> u16 {
    old & !mask | new & mask
}

/// `port` (with nothing pressed, every bit set) with the bits cleared whose buttons the pad of
/// player `p` holds.
#[must_use]
pub fn press(input: &FrameInput, p: usize, port: u16, switches: &[(u16, u16)]) -> u16 {
    switches.iter().fold(
        port,
        |v, &(bit, button)| {
            if input.pads[p].has(button) { v & !bit } else { v }
        },
    )
}

/// A board that [`Cabinet`] runs. Its `Bus` is the 68000's.
pub trait Machine: Bus + Send {
    /// The tag of its savestate section, and the section's version.
    const STATE: ([u8; 4], u32);

    /// How many pieces a line is cut in when the board has more than one 68000.
    const SLICES: u64 = 1;

    /// Runs the board's other 68000 to cycle `until`.
    fn run_second(&mut self, _until: u64) {}

    /// The parts around the 68000.
    fn common(&mut self) -> &mut Common;

    /// What the EEPROM holds.
    fn eeprom(&self) -> &[u8];

    /// Puts back what the EEPROM held.
    fn load_eeprom(&mut self, data: &[u8]) {
        self.common().eeprom.load(data);
    }

    /// The picture.
    fn raster(&self) -> &Raster;

    /// The picture.
    fn raster_mut(&mut self) -> &mut Raster;

    /// Takes the controls for the frame.
    fn input(&mut self, input: &FrameInput);

    /// Line `y` starts, at cycle `at`: the one after the picture's last is the vertical blank's
    /// first.
    fn line(&mut self, y: i32, at: u64);

    /// Draws the picture's lines up to `last` as everything stands now.
    fn draw_to(&mut self, last: i32);

    /// Draws what the beam has passed, before something changes at cycle `at`: to the line it is
    /// on, or `less` lines before that.
    fn draw_before(&mut self, at: u64, less: i32) {
        let common = self.common();
        let line = common.line(at);
        if line < common.timing.height as i32 {
            self.draw_to(line - less);
        }
    }

    /// Ends the frame's sound at cycle `at` and mixes it.
    fn end_sound(&mut self, at: u64, mixer: &mut AudioMixer, render: bool) {
        let common = self.common();
        let now = common.timing.sound(at);
        if let Some(s) = &mut common.sound {
            s.end_frame(now, mixer, render);
        }
    }

    /// Puts the board in its power-on state but for its memories.
    fn restart(&mut self);

    /// Clears the board's memories.
    fn clear(&mut self);

    /// What the board adds to a savestate.
    fn state(&mut self, io: &mut StateIo);

    /// The 68000's RAM, for developer tools.
    fn ram(&self) -> &[u16];

    /// How the loaded game is played, for the menu.
    fn hints(&self) -> Vec<ControlHint>;
}

/// A board, its 68000 and what comes out of it.
pub struct Cabinet<M: Machine> {
    desc: &'static RomSetDesc,
    summary: &'static str,
    cpu: Cpu,
    board: M,
    mixer: AudioMixer,
    audio: Vec<i16>,
    /// What is left over of the frame's sound samples, in the clock's units.
    rest: u64,
}

impl<M: Machine> Cabinet<M> {
    /// Powers the board on.
    pub fn new(desc: &'static RomSetDesc, summary: &'static str, cpu: Cpu, board: M) -> Self {
        let mut c = Self {
            desc,
            summary,
            cpu,
            board,
            mixer: AudioMixer::default(),
            audio: Vec::with_capacity(2048),
            rest: 0,
        };
        m68k::reset(&mut c.cpu, &mut c.board);
        c
    }

    fn restart(&mut self) {
        let common = self.board.common();
        common.irqs = Irqs::default();
        common.eeprom.reset();
        common.watchdog = 0;
        if let Some(s) = &mut common.sound {
            s.reset();
        }
        self.board.restart();
        m68k::reset(&mut self.cpu, &mut self.board);
    }
}

impl<M: Machine> ArcadeDriver for Cabinet<M> {
    /// Cyberball has two monitors side by side.
    fn monitors(&self) -> (u32, u32) {
        if self.rom_set().screen.width > 1_000 { (2, 1) } else { (1, 1) }
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        self.summary.into()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.input(input);
        let common = self.board.common();
        common.service = input.service_active;
        let t = common.timing;
        let (start, end) = frame::bounds(self.cpu.cycles(), t.frame());
        common.frame = start;
        self.board.raster_mut().begin(render_video);
        if start >= 0 && self.board.common().starve() {
            self.restart();
        }
        for n in 0..t.lines {
            let at = frame::at(start, n * t.line);
            let y = ((n + t.height as u64) % t.lines) as i32;
            self.board.raster_mut().blank = y >= t.height as i32;
            // There is no vertical blank at power on.
            if n > 0 || start >= 0 {
                self.board.line(y, at);
                self.cpu.invalidate_irq_cache();
            }
            let mut until = at;
            for slice in 1..=M::SLICES {
                until = frame::at(start, n * t.line + t.line * slice / M::SLICES).min(end);
                trace::run_m68k(&mut self.cpu, &mut self.board, until, |_| true);
                if M::SLICES > 1 {
                    self.board.run_second(until);
                    self.cpu.invalidate_irq_cache();
                }
            }
            let common = self.board.common();
            common.catch_up(until);
            let level = common.sound_level;
            if common.sound.as_ref().is_some_and(SoundBoard::answer_waits)
                && common.irqs.held & 1 << level == 0
            {
                common.irqs.raise_on(&mut self.cpu, level, until);
            }
        }
        self.board.draw_to(t.height as i32 - 1);

        self.rest += u64::from(cab_sched::DEFAULT_SAMPLE_RATE) * 8 * t.frame();
        let count = (self.rest / t.clock8) as usize;
        self.rest %= t.clock8;
        self.mixer.begin_frame(count);
        self.board.end_sound(self.cpu.cycles(), &mut self.mixer, render_audio);
        self.audio.clear();
        self.audio.extend_from_slice(self.mixer.finish_frame(false));
    }

    fn reset(&mut self) {
        self.board.clear();
        self.restart();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.board.raster().frame()
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio
    }

    fn state(&mut self, io: &mut StateIo) {
        let (tag, version) = M::STATE;
        io.section(tag, version, |io, _| {
            self.cpu.state(io);
            self.board.common().state(io);
            self.board.state(io);
            self.mixer.state(io);
            self.rest.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.board.eeprom())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.board.load_eeprom(data);
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(self.board.ram())
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        self.board.hints()
    }
}

/// The 68000's side of a board's `Bus` that is the same on all: bytes as halves of words, and the
/// interrupt lines of [`Common`]. The board gives `read(address, at)` and `write(address, value,
/// mask, at)` for words, `pure(address)` for plain memory, and `quiet(address)` for writes that
/// cannot change an interrupt line.
/// With `stall`, the board's method of that name says how many cycles the 68000 stands still
/// before an access.
macro_rules! bus {
    ($board:ty $(, $stall:ident)? $(; $fetch:ident)?) => {
        impl forge_m68000::Bus for $board {
            #[inline(always)]
            fn read_byte(&mut self, a: u32, at: u64) -> u8 {
                let v = self.read(a & !1, at);
                if a & 1 == 0 { (v >> 8) as u8 } else { v as u8 }
            }

            #[inline(always)]
            fn read_word(&mut self, a: u32, at: u64) -> u16 {
                self.read(a, at)
            }

            #[inline(always)]
            fn write_byte(&mut self, a: u32, v: u8, at: u64) {
                let mask = if a & 1 == 0 { 0xFF00 } else { 0x00FF };
                self.write(a & !1, u16::from(v) * 0x101, mask, at);
            }

            #[inline(always)]
            fn write_word(&mut self, a: u32, v: u16, at: u64) {
                self.write(a, v, 0xFFFF, at);
            }

            #[inline(always)]
            fn ipl(&mut self, at: u64) -> u8 {
                self.common.ipl(at)
            }

            #[inline(always)]
            fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
                self.common.ipl(sample)
            }

            #[inline(always)]
            fn next_interrupt(&mut self, at: u64) -> u64 {
                self.common.irqs.next(at)
            }

            $(
                #[inline(always)]
                fn fetch_word(&mut self, a: u32, at: u64) -> u16 {
                    self.$fetch(a, at)
                }
            )?

            $(
                #[inline(always)]
                fn wait_cycles(&mut self, _a: u32, at: u64) -> u64 {
                    self.$stall(at)
                }
            )?

            #[inline(always)]
            fn write_may_affect_ipl(&self, a: u32) -> bool {
                !self.quiet(a)
            }

            #[inline(always)]
            fn read_is_pure(&self, a: u32) -> bool {
                self.pure(a)
            }
        }
    };
}
pub(super) use bus;

/// A board as its second 68000 sees it: `Second`, whose words the board's `second_read(address,
/// at)` and `second_write(address, value, mask, at)` give, and `second_level(sample)` its
/// interrupts.
macro_rules! second_bus {
    ($board:ty) => {
        struct Second<'a>(&'a mut $board);

        impl forge_m68000::Bus for Second<'_> {
            #[inline(always)]
            fn read_byte(&mut self, a: u32, at: u64) -> u8 {
                let v = self.0.second_read(a & !1, at);
                if a & 1 == 0 { (v >> 8) as u8 } else { v as u8 }
            }

            #[inline(always)]
            fn read_word(&mut self, a: u32, at: u64) -> u16 {
                self.0.second_read(a, at)
            }

            #[inline(always)]
            fn write_byte(&mut self, a: u32, v: u8, at: u64) {
                let mask = if a & 1 == 0 { 0xFF00 } else { 0x00FF };
                self.0.second_write(a & !1, u16::from(v) * 0x101, mask, at);
            }

            #[inline(always)]
            fn write_word(&mut self, a: u32, v: u16, at: u64) {
                self.0.second_write(a, v, 0xFFFF, at);
            }

            #[inline(always)]
            fn ipl(&mut self, at: u64) -> u8 {
                self.0.second_level(at)
            }

            #[inline(always)]
            fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
                self.0.second_level(sample)
            }
        }
    };
}
pub(super) use second_bus;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_taken_once_from_the_top_and_not_in_the_vertical_blank() {
        let mut r = Raster::new(&Timing::NTSC);
        r.blank = true;
        assert_eq!(r.take(255), None);
        r.blank = false;
        assert_eq!(r.take(-1), None);
        assert_eq!(r.take(63), Some((0, 63)));
        assert_eq!(r.take(40), None);
        assert_eq!(r.take(999), Some((64, 239)));
        assert_eq!(r.take(239), None);
    }

    #[test]
    fn the_sound_computer_keeps_time_with_any_68000() {
        let t = Timing { clock8: 64_000_000, ..Timing::NTSC };
        assert_eq!(t.sound(8_000_000), 14_318_181 / 8);
        assert_eq!(Timing::NTSC.sound(400), 100);
    }
}
