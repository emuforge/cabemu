//! Technosoft's two boards with an I4220: Hyper Duel (TEC442-A) and Magical Error wo Sagase
//! (TEC5000). One 68000 runs the game and the picture, and another the sound and whatever work the
//! first leaves to it in their shared memory.
//!
//! Ported from MAME 0.289 (`src/mame/metro/hyprduel.cpp`, BSD-3-Clause, Luca Elia and Hau).
//! MAME stops the main processor at three addresses until the other one has read them, to keep
//! the two in step; here they take turns every [`TURN`] cycles instead, as they run side by side
//! on the board.

use cab_board::frame::{bounds_rate, index_rate, line_end};
use cab_board::m68k::{self, Irqs};
use cab_board::trace;
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus, Cpu};
use forge_state::{StateIo, Stateful};

use super::games::{Io, hyprduel_video};
use super::i4100::{Effect, I4100, gfx_rom};
use super::i4100_draw::Picture;
use super::inputs::Inputs;
use super::sound::{Fm2151, Fm2413, OKI, OPLL, OPM, Oki, gain};
use crate::{ArcadeDriver, DriverConfig, FrameInput, VideoFrame};

/// Both 68000s' clock.
const HZ: u64 = 10_000_000;
/// Lines of a frame, as MAME has them: none are blank.
const LINES: u64 = 224;
/// Cycles that each processor runs before the other has its turn.
const TURN: u64 = 128;
/// The sound interrupt's rate on Magical Error, a guess of MAME's from the music's tempo.
const TEMPO_HZ: u64 = 968;

/// The sound chips.
enum Fm {
    /// Hyper Duel's YM2151, which interrupts the second processor.
    Opm(Box<Fm2151>),
    /// Magical Error's YM2413.
    Opll(Box<Fm2413>),
}

/// What both processors see.
struct Board {
    magerror: bool,
    rom: Box<[u8]>,
    /// The three shared memories, one after the other.
    ram: Box<[u16]>,
    /// Words of the first one, and where the third begins.
    first: usize,
    third: usize,
    vdp: I4100,
    inputs: Inputs,
    main_irqs: Irqs,
    sub_irqs: Irqs,
    /// The second processor is held in reset.
    held: bool,
    /// It comes out of reset before its next turn.
    started: bool,
    /// The second processor's interrupt lines changed while the first one ran.
    sub_changed: bool,
    blit_at: u64,
    blank_end_at: u64,
    tempo: u64,
    tempo_at: u64,
    fm: Fm,
    oki: Oki,
    pic: Picture,
    fb: Framebuffer,
    drawn: usize,
    begun: usize,
    render: bool,
}

/// Words of the second shared memory.
const SECOND: usize = 0x2000;

impl Board {
    fn update_main(&mut self, at: u64) {
        if self.vdp.irq() {
            self.main_irqs.raise(3, at);
        } else {
            self.main_irqs.clear(3);
        }
    }

    fn catch_up(&mut self, at: u64) {
        if at >= self.blit_at {
            self.vdp.blit_done();
            let now = self.blit_at;
            self.blit_at = u64::MAX;
            self.update_main(now);
        }
        if at >= self.blank_end_at {
            self.vdp.requested &= !(1 << 5);
            let now = self.blank_end_at;
            self.blank_end_at = u64::MAX;
            self.update_main(now);
        }
    }

    /// Line `line` of the frame starts.
    fn start_line(&mut self, line: usize, at: u64) {
        if line == 0 {
            self.vdp.vblank();
            self.vdp.requested |= 1 << 5;
            self.main_irqs.raise(2, at);
            self.blank_end_at = at + HZ / 400;
        } else {
            self.vdp.requested |= 1 << 1 | 1 << 4;
        }
        self.begun = line + 1;
        self.update_main(at);
    }

    /// Draws the lines that have begun with the chip as it was then.
    #[inline(always)]
    fn before_write(&mut self, offs: u32, val: u16, mask: u16) {
        if self.drawn < self.begun && self.vdp.shows(offs, val, mask) {
            self.draw();
        }
    }

    #[inline(never)]
    fn draw(&mut self) {
        let (from, to) = (self.drawn, self.begun);
        self.drawn = to;
        if self.render {
            self.pic.clear(&self.vdp, from, to);
            self.pic.draw(&self.vdp, from, to);
            self.pic.colors(&self.vdp, self.fb.rgba_mut(), from, to);
        }
    }

    /// The word of the shared memories at an address from `C00000` or `FE0000` on.
    #[inline(always)]
    fn shared(&self, addr: u32) -> Option<usize> {
        let w = (addr >> 1) as usize;
        match addr >> 16 & 0xFF {
            0xC0 | 0xC1 => (w & 0xFFFF < self.first).then_some(w & 0xFFFF),
            0xFE | 0xFF => Some(self.first + (w & 0xFFFF)),
            _ => None,
        }
    }

    /// The second processor's reset line resets the sound chips too. Hyper Duel shows it: it
    /// restarts that processor before each stage and at once gives it a command, which the program
    /// takes from an interrupt and then forgets as it ends its start-up, if a timer of the YM2151
    /// still holds the line from before.
    fn reset_sound(&mut self, at: u64) {
        self.oki.run_to(at);
        self.oki.reset();
        match &mut self.fm {
            Fm::Opm(fm) => {
                fm.run_to(at);
                fm.reset();
            }
            Fm::Opll(fm) => fm.reset(at),
        }
        self.sub_irqs = Irqs::default();
    }

    fn control(&mut self, val: u16, at: u64) {
        self.sub_changed = true;
        match val {
            0x0D | 0x0F | 0x01 => {
                if !self.held {
                    self.held = true;
                    self.reset_sound(at);
                }
            }
            0x00 => {
                self.started |= self.held;
                self.held = false;
            }
            0x0C | 0x80 => self.sub_irqs.raise(2, at),
            _ => {}
        }
    }

    #[inline(never)]
    fn vdp_write(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let offs = addr & 0x7_FFFF;
        self.before_write(offs, val, mask);
        if offs < 0x7_8000 {
            self.vdp.write(offs, val, mask);
            return;
        }
        self.catch_up(at);
        if offs & !1 == 0x7_88A4 {
            if mask & 0xFF != 0 {
                // The board wires one source through: the line's, or vertical blank.
                self.vdp.disabled = val as u8 | if self.magerror { 0xFE } else { 0xFD };
            }
        } else if self.vdp.write(offs, val, mask) == Effect::Blit {
            self.blit_at = at + 16 + HZ / 2000;
        }
        self.update_main(at);
    }

    #[inline(never)]
    fn input(&self, addr: u32) -> u16 {
        let p = self.inputs.ports;
        match addr >> 1 & 3 {
            0 => p.dsw[1],
            1 => p.dsw[0],
            2 => p.p1 & 0xFF | p.p2 << 8,
            _ => p.coins,
        }
    }
}

/// The main processor's bus.
struct MainBus<'a>(&'a mut Board);

impl MainBus<'_> {
    #[inline(always)]
    fn read(&mut self, addr: u32, at: u64) -> u16 {
        let b = &mut *self.0;
        let a = (addr & 0xFF_FFFE) as usize;
        if let Some(r) = b.rom.get(a..a + 2) {
            return u16::from_be_bytes([r[0], r[1]]);
        }
        if let Some(i) = b.shared(addr) {
            return b.ram[i];
        }
        let video = if b.magerror { 0x8 } else { 0x4 };
        match addr >> 20 & 15 {
            p if p == video => {
                let offs = addr & 0x7_FFFF;
                if offs >= 0x7_8800 {
                    b.catch_up(at);
                }
                b.vdp.read(offs)
            }
            0xE => b.input(addr),
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let b = &mut *self.0;
        if let Some(i) = b.shared(addr) {
            let w = &mut b.ram[i];
            *w = *w & !mask | val & mask;
            return;
        }
        let (video, control) = if b.magerror { (0x8, 0x4) } else { (0x4, 0x8) };
        match addr >> 20 & 15 {
            p if p == video => b.vdp_write(addr, val, mask, at),
            p if p == control => b.control(val, at),
            _ => {}
        }
    }
}

/// The second processor's bus: the first shared memory is its vectors and program, with the
/// start of the third over the upper half of its 32 KiB.
struct SubBus<'a>(&'a mut Board);

impl SubBus<'_> {
    #[inline(always)]
    fn read(&mut self, addr: u32, at: u64) -> u16 {
        let b = &mut *self.0;
        match addr >> 16 & 0xFF {
            0x00 => match addr & 0xC000 {
                0x0000 => b.ram[(addr >> 1 & 0x1FFF) as usize],
                0x4000 => b.ram[b.third + (addr >> 1 & 0x1FFF) as usize],
                _ => 0,
            },
            0xC0 | 0xC1 | 0xFE | 0xFF => b.shared(addr).map_or(0, |i| b.ram[i]),
            _ => self.chip_read(addr, at),
        }
    }

    #[inline(never)]
    fn chip_read(&mut self, addr: u32, at: u64) -> u16 {
        let b = &mut *self.0;
        let page = if b.magerror { 0x80 } else { 0x40 };
        if addr >> 16 & 0xFF != page {
            return 0;
        }
        u16::from(match (addr & 6, &mut b.fm) {
            (0 | 2, Fm::Opm(fm)) => fm.read(at),
            (4, _) => b.oki.read(at),
            _ => 0,
        })
    }

    #[inline(always)]
    fn write(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let b = &mut *self.0;
        let i = match addr >> 16 & 0xFF {
            0x00 if addr & 0xC000 == 0 => (addr >> 1 & 0x1FFF) as usize,
            0xC0 | 0xC1 | 0xFE | 0xFF => match b.shared(addr) {
                Some(i) => i,
                None => return,
            },
            page => {
                if page == if b.magerror { 0x80 } else { 0x40 } && mask & 0xFF != 0 {
                    match (addr & 6, &mut b.fm) {
                        (a @ (0 | 2), Fm::Opm(fm)) => {
                            fm.write(a != 0, val as u8, at);
                            b.sound_irq(at);
                        }
                        (a @ (0 | 2), Fm::Opll(fm)) => fm.write(a != 0, val as u8, at),
                        (4, _) => b.oki.write(val as u8, at),
                        _ => {}
                    }
                }
                return;
            }
        };
        let w = &mut b.ram[i];
        *w = *w & !mask | val & mask;
    }
}

impl Board {
    /// The YM2151's interrupt line, as it is at `at`.
    fn sound_irq(&mut self, at: u64) {
        if let Fm::Opm(fm) = &self.fm {
            if fm.irq() {
                self.sub_irqs.raise(1, at);
            } else {
                self.sub_irqs.clear(1);
            }
        }
    }

    /// When the second processor is next interrupted by time.
    fn sub_due(&self) -> u64 {
        match &self.fm {
            Fm::Opm(fm) => fm.next_irq(),
            Fm::Opll(_) => self.tempo_at,
        }
    }

    fn sub_catch_up(&mut self, at: u64) {
        let due = self.sub_due();
        if at < due {
            return;
        }
        match &mut self.fm {
            Fm::Opm(fm) => {
                fm.run_to(due);
                self.sound_irq(due);
            }
            Fm::Opll(_) => {
                self.sub_irqs.raise(1, due);
                self.tempo += 1;
                self.tempo_at = line_end(self.tempo + 1, HZ, TEMPO_HZ, 1);
            }
        }
    }
}

macro_rules! word_bus {
    () => {
        #[inline(always)]
        fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
            let w = self.read(addr, at);
            if addr & 1 == 0 { (w >> 8) as u8 } else { w as u8 }
        }

        #[inline(always)]
        fn read_word(&mut self, addr: u32, at: u64) -> u16 {
            self.read(addr, at)
        }

        #[inline(always)]
        fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
            let mask = if addr & 1 == 0 { 0xFF00 } else { 0x00FF };
            self.write(addr, u16::from(val) * 0x101, mask, at);
        }

        #[inline(always)]
        fn write_word(&mut self, addr: u32, val: u16, at: u64) {
            self.write(addr, val, 0xFFFF, at);
        }
    };
}

impl Bus for MainBus<'_> {
    word_bus!();

    #[inline(always)]
    fn fetch_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = (addr & 0xFF_FFFE) as usize;
        match self.0.rom.get(a..a + 2) {
            Some(r) => u16::from_be_bytes([r[0], r[1]]),
            None => self.read(addr, at),
        }
    }

    fn ipl_sampled(&mut self, sample: u64, at: u64) -> u8 {
        self.0.catch_up(at);
        self.0.main_irqs.ipl(sample)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.0.main_irqs.next(at).min(self.0.blit_at.min(self.0.blank_end_at).max(at))
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 2 {
            self.0.main_irqs.clear(2);
        }
        None
    }

    #[inline(always)]
    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        addr >> 20 & 15 == 0x4 || addr >> 20 & 15 == 0x8
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        (addr as usize) < self.0.rom.len() || self.0.shared(addr).is_some()
    }
}

impl Bus for SubBus<'_> {
    word_bus!();

    #[inline(always)]
    fn fetch_word(&mut self, addr: u32, at: u64) -> u16 {
        if addr & 0xFF_C000 == 0 {
            return self.0.ram[(addr >> 1 & 0x1FFF) as usize];
        }
        self.read(addr, at)
    }

    fn ipl_sampled(&mut self, sample: u64, at: u64) -> u8 {
        self.0.sub_catch_up(at);
        self.0.sub_irqs.ipl(sample)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.0.sub_irqs.next(at).min(self.0.sub_due().max(at))
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 2 || self.0.magerror {
            self.0.sub_irqs.clear(level);
        }
        None
    }

    #[inline(always)]
    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        addr >> 20 & 15 == 0x4
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        matches!(addr >> 16 & 0xFF, 0x00 | 0xC0 | 0xC1 | 0xFE | 0xFF)
    }
}

/// Hyper Duel's or Magical Error's board.
pub struct Hyprduel {
    desc: &'static RomSetDesc,
    main: Cpu,
    sub: Cpu,
    board: Board,
    mixer: AudioMixer,
    frames: u64,
}

impl Hyprduel {
    /// The board `rom_set` runs on.
    ///
    /// # Errors
    /// When a ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let magerror = desc.canonical_parent() == "magerror";
        let raw = rom_set.require_region("vdp")?;
        let first = if magerror { 0x1_0000 } else { 0x4000 };
        let (w, h) = (desc.screen.width, desc.screen.height);
        let oki = rom_set.require_region("oki")?.into();
        let mut duel = Self {
            desc,
            main: Cpu::new(),
            sub: Cpu::new(),
            board: Board {
                magerror,
                rom: rom_set.require_region("maincpu")?.into(),
                ram: vec![0; first + 0x1_0000].into_boxed_slice(),
                first,
                third: first + SECOND,
                vdp: I4100::new(hyprduel_video(), gfx_rom(raw, raw.len() / 4, false)),
                inputs: Inputs::of(Io::Hyprduel, [0xFFBF, 0xBFFF], config),
                main_irqs: Irqs::default(),
                sub_irqs: Irqs::default(),
                held: true,
                started: false,
                sub_changed: true,
                blit_at: u64::MAX,
                blank_end_at: u64::MAX,
                tempo: 0,
                tempo_at: u64::MAX,
                fm: if magerror {
                    Fm::Opll(Box::new(Fm2413::new(HZ, gain(1.0, OPLL))))
                } else {
                    Fm::Opm(Box::new(Fm2151::new(4_000_000, HZ, gain(0.80, OPM))))
                },
                oki: Oki::new(oki, 4_000_000 / 256 * 132, true, HZ, gain(0.57, OKI)),
                pic: Picture::new(w as usize, h as usize, [w as i32, h as i32]),
                fb: Framebuffer::new(w, h),
                drawn: 0,
                begun: 0,
                render: true,
            },
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frames: 0,
        };
        duel.reset();
        Ok(duel)
    }

    /// Runs both processors to `until`, taking turns.
    fn run(&mut self, until: u64) {
        while self.main.cycles() < until {
            let to = (self.main.cycles() + TURN).min(until);
            trace::run_m68k(&mut self.main, &mut MainBus(&mut self.board), to, |_| true);
            if self.board.held {
                continue;
            }
            if self.board.started {
                self.board.started = false;
                self.board.sub_irqs = Irqs::default();
                self.sub.set_cycles(self.main.cycles());
                m68k::reset(&mut self.sub, &mut SubBus(&mut self.board));
            }
            if std::mem::take(&mut self.board.sub_changed) {
                self.sub.invalidate_irq_cache();
            }
            trace::run_m68k_as("sub", &mut self.sub, &mut SubBus(&mut self.board), to, |_| true);
        }
    }
}

impl ArcadeDriver for Hyprduel {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let fm = if self.board.magerror { "YM2413" } else { "YM2151" };
        format!("2x 68000 @ 10 MHz, Imagetek I4220, {fm}, MSM6295")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.inputs.latch(input);
        self.board.render = render_video;
        let (_, end) = bounds_rate(self.main.cycles(), HZ, 60, 1);
        let start = (index_rate(end, HZ, 60, 1) - 1) * LINES;
        (self.board.drawn, self.board.begun) = (0, 0);
        for line in 0..LINES {
            let n = start + line;
            let at = if n == 0 { 0 } else { line_end(n, HZ, 60 * LINES, 1) };
            self.run(at);
            self.board.catch_up(at);
            // At power on no interrupt comes.
            if n == 0 {
                self.board.begun = 1;
            } else {
                self.board.start_line(line as usize, at);
            }
            self.main.invalidate_irq_cache();
        }
        self.run(end);
        self.board.draw();

        if render_audio {
            self.mixer.begin_frame((self.mixer.sample_rate() / 60) as usize);
        }
        match &mut self.board.fm {
            Fm::Opm(fm) => {
                fm.run_to(end);
                fm.mix(&mut self.mixer, render_audio);
            }
            Fm::Opll(fm) => fm.mix(&mut self.mixer, end, render_audio),
        }
        self.board.oki.run_to(end);
        self.board.oki.mix(&mut self.mixer, render_audio);
        if render_audio {
            self.mixer.finish_frame(false);
        }
        self.board.sound_irq(end);
        self.board.sub_changed = true;
        self.frames += 1;
    }

    fn reset(&mut self) {
        let at = self.main.cycles();
        let b = &mut self.board;
        b.vdp.reset();
        b.oki.reset();
        match &mut b.fm {
            Fm::Opm(fm) => fm.reset(),
            Fm::Opll(fm) => {
                fm.reset(at);
                b.tempo = (at + 1) * TEMPO_HZ / HZ;
                b.tempo_at = line_end(b.tempo + 1, HZ, TEMPO_HZ, 1);
            }
        }
        (b.main_irqs, b.sub_irqs) = (Irqs::default(), Irqs::default());
        (b.blit_at, b.blank_end_at) = (u64::MAX, u64::MAX);
        (b.held, b.started) = (true, false);
        m68k::reset(&mut self.main, &mut MainBus(&mut self.board));
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        let fb = &self.board.fb;
        VideoFrame { width: fb.width(), height: fb.height(), rgba: fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.board.inputs.configure(config);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"HYPD", 1, |io, _| {
            self.main.state(io);
            self.sub.state(io);
            let b = &mut self.board;
            b.ram.iter_mut().for_each(|w| w.state(io));
            b.vdp.state(io);
            b.inputs.state(io);
            for irqs in [&mut b.main_irqs, &mut b.sub_irqs] {
                irqs.held.state(io);
                for t in &mut irqs.at {
                    t.state(io);
                }
            }
            b.held.state(io);
            b.started.state(io);
            for t in [&mut b.blit_at, &mut b.blank_end_at, &mut b.tempo, &mut b.tempo_at] {
                t.state(io);
            }
            match &mut b.fm {
                Fm::Opm(fm) => fm.state(io),
                Fm::Opll(fm) => fm.state(io),
            }
            b.oki.state(io);
            self.mixer.state(io);
            self.frames.state(io);
        });
        if io.loading() {
            self.board.sub_changed = true;
            self.main.invalidate_irq_cache();
            self.sub.invalidate_irq_cache();
        }
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.ram)
    }
}
