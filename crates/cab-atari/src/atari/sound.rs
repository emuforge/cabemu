//! Atari's sound computers of 1985 to 1991: a 6502 with a YM2151 and, by board, a POKEY, a
//! TMS5220C and an MSM6295, which take commands from the 68000 and read the coin switches.
//!
//! Four boards: Gauntlet's own, and the JSA I, II and III ("Jammable Stereo Audio"). Their maps
//! follow MAME 0.289's `atari/gauntlet.cpp`, `atari/atarijsa.cpp` and `atari/atariscom.cpp`
//! (BSD-3-Clause, Aaron Giles). Time is the 6502's clock, 1.789772 MHz; every chip's clock is a
//! fraction of the same crystal.

use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_oki6295::Oki6295;
use forge_pokey::{Load, Pokey};
use forge_state::{StateIo, Stateful};
use forge_tms5220::{NoVsm, Tms5220, Variant as Speech};
use forge_ym2151::Ym2151;

/// 6502 cycles in one sample of the YM2151.
pub(super) const YM_CYCLES: u64 = 32;
/// Samples a second of the YM2151, with which speech is brought out too.
pub(super) const YM_RATE: f64 = 14_318_181.0 / 4.0 / 64.0;
/// The YM2151's full scale here is a quarter of the converter's, which the boards' levels count in.
pub(super) const YM_LEVEL: f64 = 4.0;
/// The same for the MSM6295.
const OKI_LEVEL: f64 = 4.0;
/// 6502 cycles between the JSA boards' timed interrupts (the crystal's 3.58 MHz / 14336).
const JSA_TIMER: u64 = 7168;

/// Which board it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The sound half of the Gauntlet board.
    Gauntlet,
    /// JSA I: YM2151, with a POKEY and a TMS5220C where a game has them.
    Jsa1,
    /// JSA II: YM2151 and MSM6295.
    Jsa2,
    /// Bad Lands' own: a YM2151 alone, on the JSA boards' map.
    BadLands,
    /// JSA III: as JSA II, with more memory for the MSM6295 and a volume for everything.
    Jsa3,
}

impl Kind {
    /// Whether it makes its own timed interrupt, and takes the YM2151's: the JSA boards. The
    /// others are interrupted by the picture's lines.
    const fn keeps_time(self) -> bool {
        matches!(self, Self::Jsa1 | Self::Jsa2 | Self::Jsa3)
    }
}

/// What a board is made of.
#[derive(Clone, Debug)]
pub struct Parts {
    /// The board.
    pub kind: Kind,
    /// The 6502's 64 KiB program.
    pub program: Vec<u8>,
    /// Whether a POKEY is there.
    pub pokey: bool,
    /// Whether a TMS5220C is there.
    pub speech: bool,
    /// The MSM6295's memory; empty: no MSM6295.
    pub samples: Vec<u8>,
    /// The YM2151's two outputs go to the other sides.
    pub swapped: bool,
    /// The board's outputs go to one speaker together.
    pub mono: bool,
    /// How loud the whole board is, 256 for the levels of its own mixer.
    pub level: i32,
}

/// The chips that make sound, and what they have made this frame.
struct Chips {
    kind: Kind,
    swapped: bool,
    /// Both outputs go to one speaker.
    joined: bool,
    level: i32,
    ym: Ym2151,
    pokey: Option<Pokey>,
    tms: Option<Tms5220>,
    oki: Option<Oki6295>,
    /// What the MSM6295 sees now: 256 KiB of `samples`.
    window: Vec<u8>,
    samples: Vec<u8>,
    sample_bank: u8,
    /// The cycle of the YM2151's next sample, and the one that the POKEY has reached.
    ym_at: u64,
    pokey_at: u64,
    /// What is left over of the speech chips' clocks, in their own units.
    tms_rest: u32,
    oki_rest: u32,
    /// The speech chip's clock: the crystal's half divided by this.
    tms_divider: u32,
    volume_ym: i32,
    volume_pokey: i32,
    volume_voice: i32,
    volume_all: i32,
    filter: LowPass,
    /// The frame's samples: the YM2151 with speech, and the POKEY, as many of both.
    stereo: Vec<i16>,
    mono: Vec<i16>,
}

/// Volumes and levels are in 1/65536ths.
const ONE: i32 = 1 << 16;

impl Chips {
    /// Runs the YM2151 and the speech chips to cycle `now`.
    fn run_voices(&mut self, now: u64) {
        if self.ym_at > now {
            return;
        }
        let base = match self.kind {
            Kind::Gauntlet => (0.48 * YM_LEVEL, 0.80),
            Kind::BadLands => (0.30 * YM_LEVEL, 0.0),
            Kind::Jsa1 => (0.60 * YM_LEVEL, 1.0),
            Kind::Jsa2 | Kind::Jsa3 => (0.60 * YM_LEVEL, 0.75 * OKI_LEVEL),
        };
        let level =
            |v: f64, volume: i32| (v * f64::from(volume)) as i64 * i64::from(self.level) / 256;
        let ym_gain = level(base.0, self.volume_ym) * i64::from(self.volume_all) / i64::from(ONE);
        let gated = self.kind == Kind::Gauntlet || self.ym.ct1();
        let voice_gain = if gated {
            level(base.1, self.volume_voice) * i64::from(self.volume_all) / i64::from(ONE)
        } else {
            0
        };
        while self.ym_at <= now {
            self.ym_at += YM_CYCLES;
            let (a, b) = self.ym.step_sample();
            let (l, r) = if self.swapped { (b, a) } else { (a, b) };
            let mut voice = 0;
            if let Some(tms) = &mut self.tms {
                self.tms_rest += YM_CYCLES as u32 * 4;
                let clocks = self.tms_rest / self.tms_divider;
                self.tms_rest %= self.tms_divider;
                tms.run(clocks, &mut NoVsm, |_| {});
                voice = i32::from(tms.level());
            }
            if let Some(oki) = &mut self.oki {
                // Three halves of a 6502 cycle to one of the chip's clocks.
                self.oki_rest += YM_CYCLES as u32 * 2;
                let sample = oki.clocks_per_sample() * 3;
                if self.oki_rest >= sample {
                    self.oki_rest -= sample;
                    oki.step_sample(&self.window);
                }
                voice = i32::from(oki.output());
            }
            let voice = i64::from(self.filter.run(voice)) * voice_gain * self.sides();
            let mix = |v: i32| ((i64::from(v) * ym_gain + voice) >> 16).clamp(-32768, 32767) as i16;
            let (l, r) = (i32::from(l), i32::from(r));
            let (l, r) = if self.joined { (l + r, l + r) } else { (l, r) };
            self.stereo.push(mix(l));
            self.stereo.push(mix(r));
        }
    }

    /// How often the speech and the POKEY come out of one speaker: a JSA I gives them to both of
    /// its outputs.
    const fn sides(&self) -> i64 {
        if self.joined && matches!(self.kind, Kind::Jsa1) { 2 } else { 1 }
    }

    /// Runs the POKEY to cycle `now`.
    fn run_pokey(&mut self, now: u64) {
        let sides = self.sides();
        let Some(pokey) = &mut self.pokey else { return };
        let cycles = now.saturating_sub(self.pokey_at) as u32;
        if cycles == 0 {
            return;
        }
        self.pokey_at = now;
        pokey.tick(cycles);
        let gated = self.kind == Kind::Gauntlet || self.ym.ct1();
        let base = if self.kind == Kind::Gauntlet { 0.32 } else { 0.40 };
        let gain = if gated {
            (base * f64::from(self.volume_pokey)) as i64 * i64::from(self.level) / 256 * sides
        } else {
            0
        };
        self.mono.extend(pokey.audio().iter().map(|&s| ((i64::from(s) * gain) >> 16) as i16));
        pokey.clear_audio();
    }

    fn run(&mut self, now: u64) {
        self.run_voices(now);
        self.run_pokey(now);
    }

    /// Samples until the YM2151's next timer interrupt, if its timers run and may ask for one.
    fn ym_interrupt_in(&self) -> Option<u64> {
        let ym = &self.ym;
        let a = (ym.timer_ctrl & 5 == 5).then(|| u64::from(ym.timer_a_counter.max(1)));
        let b = (ym.timer_ctrl & 10 == 10)
            .then(|| u64::from(ym.timer_b_counter.max(1)) * 16 - u64::from(ym.timer_b_sub.min(15)));
        a.into_iter().chain(b).min()
    }

    fn set_sample_bank(&mut self, bank: u8) {
        self.sample_bank = bank & 3;
        if self.kind == Kind::Jsa3 && self.samples.len() >= 0x8_0000 {
            // The first bank has two numbers.
            let from = usize::from(self.sample_bank.saturating_sub(1)) * 0x2_0000;
            self.window[..0x2_0000].copy_from_slice(&self.samples[from..from + 0x2_0000]);
            self.window[0x2_0000..].copy_from_slice(&self.samples[0x6_0000..0x8_0000]);
        }
    }

    fn reset(&mut self) {
        self.ym.reset();
        if let Some(p) = &mut self.pokey {
            p.reset();
        }
        if let Some(t) = &mut self.tms {
            t.reset();
        }
        if let Some(o) = &mut self.oki {
            o.reset();
        }
    }
}

/// A POKEY that gives a sample with each of the YM2151's.
pub(super) fn pokey() -> Pokey {
    let mut p = Pokey::new();
    // MAME's level for a step of a channel's volume, at which the boards' mixers were set.
    p.set_output(1_789_773, YM_CYCLES as u32, Load::Linear(745));
    for i in 0..8 {
        // Nothing is on its pot inputs.
        p.set_pot(i, 228);
    }
    p
}

/// Everything on the board but its processor.
struct Board {
    chips: Chips,
    program: Vec<u8>,
    bank: u8,
    ram: Box<[u8; 0x2000]>,
    /// The 68000's command, and whether the 6502 has still to take it (its NMI).
    command: u8,
    command_waits: bool,
    /// The answer, and whether the 68000 has still to take it (its interrupt).
    answer: u8,
    answer_waits: bool,
    /// The timed interrupt, and the line as the 6502 sees it.
    timed: bool,
    /// The speech chip's data and its strobes (true: low).
    speech: u8,
    write_strobe: bool,
    read_strobe: bool,
    /// The coin switches and the self-test switch, as the board's port has them.
    switches: u8,
    /// The YM2151 was written: its timers may have changed.
    ym_written: bool,
    now: u64,
}

impl Board {
    fn latch(&self, speech_bit: u8) -> u8 {
        let mut v = 0;
        if self.command_waits {
            v |= 0x80;
        }
        if self.answer_waits {
            v |= 0x40;
        }
        if self.chips.tms.as_ref().is_some_and(Tms5220::ready) {
            v |= speech_bit;
        }
        v
    }

    /// The speech chip's two strobes. Both at once reset it.
    fn strobes(&mut self, write: bool, read: bool) {
        let (wrote, was_read) = (self.write_strobe, self.read_strobe);
        self.write_strobe = write;
        self.read_strobe = read;
        let Some(tms) = &mut self.chips.tms else { return };
        if write && read {
            tms.reset();
        } else if write && !wrote {
            tms.write(self.speech);
        } else if read && !was_read {
            let _ = tms.read();
        }
    }

    fn set_tms_divider(&mut self, squeak: bool) {
        self.chips.tms_divider = if squeak { 9 } else { 11 };
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u16) -> u8 {
        if self.chips.kind == Kind::Gauntlet {
            return match a & 0x0830 {
                0x0010 => self.take_command(),
                0x0020 => self.switches | 0xF0,
                0x0030 => {
                    self.chips.run_voices(self.now);
                    (0x30 ^ self.latch(0x20)) ^ if self.switches_test() { 0x10 } else { 0 }
                }
                0x0800 => {
                    self.chips.run_pokey(self.now);
                    self.chips.pokey.as_ref().map_or(0xFF, |p| p.read(a))
                }
                0x0810 => self.read_ym(a),
                0x0830 => {
                    self.timed = false;
                    0xFF
                }
                _ => 0xFF,
            };
        }
        match a & 0x0E06 {
            0x0000..=0x0006 => self.read_ym(a),
            0x0800 => {
                self.chips.run_voices(self.now);
                self.chips.oki.as_ref().map_or(0xFF, Oki6295::read_status)
            }
            0x0802 => self.take_command(),
            0x0804 => {
                self.chips.run_voices(self.now);
                let mut v = self.switches;
                if self.answer_waits {
                    v |= 0x20;
                }
                if !self.command_waits {
                    v |= 0x40;
                }
                if self.chips.tms.as_ref().is_some_and(Tms5220::ready) {
                    v |= 0x10;
                }
                v
            }
            0x0806 => {
                self.timed = false;
                0
            }
            0x0C00..=0x0C06 if self.chips.kind == Kind::Jsa1 => {
                self.chips.run_pokey(self.now);
                self.chips.pokey.as_ref().map_or(0xFF, |p| p.read(a))
            }
            _ => 0xFF,
        }
    }

    fn switches_test(&self) -> bool {
        self.switches & 0x80 == 0
    }

    fn read_ym(&mut self, a: u16) -> u8 {
        self.chips.run_voices(self.now);
        self.chips.ym.read_port(a as u8 & 1)
    }

    fn take_command(&mut self) -> u8 {
        self.command_waits = false;
        self.command
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u16, v: u8) {
        self.chips.run(self.now);
        let thirds = |v: u8| i32::from(v & 3) * ONE / 3;
        let sevenths = |v: u8| i32::from(v & 7) * ONE / 7;
        if self.chips.kind == Kind::Gauntlet {
            match a & 0x0830 {
                0x0000 => self.reply(v),
                0x0020 => self.mix_gauntlet(v),
                0x0030 => {
                    let on = v & 0x80 != 0;
                    match a & 7 {
                        0 if !on => self.chips.ym.reset(),
                        1 => self.strobes(!on, self.read_strobe),
                        2 => self.strobes(self.write_strobe, !on),
                        3 => self.set_tms_divider(on),
                        _ => {}
                    }
                }
                0x0800 => {
                    if let Some(p) = &mut self.chips.pokey {
                        p.write(a, v);
                    }
                }
                0x0810 => self.chips.ym.write_port(a as u8 & 1, v),
                0x0820 => self.speech = v,
                0x0830 => self.timed = false,
                _ => {}
            }
            return;
        }
        match a & 0x0E06 {
            0x0000..=0x0006 => {
                self.chips.ym.write_port(a as u8 & 1, v);
                self.ym_written = true;
            }
            0x0800 if self.chips.kind == Kind::Jsa3 => {
                self.chips.volume_all = i32::from(v) * ONE / 127;
            }
            0x0806 => self.timed = false,
            0x0A00 => {
                self.speech = v;
                if let Some(oki) = &mut self.chips.oki {
                    oki.write(v, &self.chips.window);
                }
            }
            0x0A02 => self.reply(v),
            0x0A04 => {
                self.bank = v >> 6;
                if v & 1 == 0 {
                    self.chips.ym.reset();
                }
                if self.chips.tms.is_some() {
                    self.set_tms_divider(v & 8 != 0);
                    self.strobes(v & 2 == 0, v & 4 == 0);
                }
                if let Some(oki) = &mut self.chips.oki {
                    oki.set_pin7(v & 8 != 0);
                    if v & 4 == 0 {
                        oki.reset();
                    }
                }
                if self.chips.kind == Kind::Jsa3 {
                    self.chips.set_sample_bank(self.chips.sample_bank & 2 | v >> 1 & 1);
                }
            }
            0x0A06 if self.chips.kind != Kind::BadLands => {
                self.chips.volume_ym = sevenths(v >> 1);
                if self.chips.kind == Kind::Jsa1 {
                    self.chips.volume_voice = thirds(v >> 6);
                    self.chips.volume_pokey = thirds(v >> 4);
                } else {
                    self.chips.volume_voice = if v & 1 != 0 { ONE } else { ONE / 2 };
                    if self.chips.kind == Kind::Jsa3 {
                        self.chips.set_sample_bank(self.chips.sample_bank & 1 | v >> 3 & 2);
                    }
                }
            }
            0x0C00..=0x0C06 if self.chips.kind == Kind::Jsa1 => {
                if let Some(p) = &mut self.chips.pokey {
                    p.write(a, v);
                }
            }
            _ => {}
        }
    }

    fn mix_gauntlet(&mut self, v: u8) {
        self.chips.volume_ym = i32::from(v & 7) * ONE / 7;
        self.chips.volume_pokey = i32::from(v >> 3 & 3) * ONE / 3;
        self.chips.volume_voice = i32::from(v >> 5) * ONE / 7;
    }

    fn reply(&mut self, v: u8) {
        self.answer = v;
        self.answer_waits = true;
    }

    /// Where `a` is in the program, if it is there.
    #[inline(always)]
    fn rom(&self, a: u16) -> Option<usize> {
        if a >= 0x4000 {
            Some(usize::from(a))
        } else if a >= 0x3000 && self.chips.kind != Kind::Gauntlet {
            Some(usize::from(self.bank) << 12 | usize::from(a & 0xFFF))
        } else {
            None
        }
    }

    /// Where `a` is in the RAM, if it is there. Gauntlet has 4 KiB, seen twice.
    #[inline(always)]
    fn ram_at(&self, a: u16) -> Option<usize> {
        if self.chips.kind == Kind::Gauntlet {
            (a < 0x4000 && a & 0x1000 == 0).then(|| usize::from(a & 0xFFF))
        } else {
            (a < 0x2000).then(|| usize::from(a))
        }
    }
}

impl Bus for Board {
    #[inline(always)]
    fn read(&mut self, a: u16) -> u8 {
        self.now += 1;
        if let Some(i) = self.rom(a) {
            self.program[i]
        } else if let Some(i) = self.ram_at(a) {
            self.ram[i & 0x1FFF]
        } else {
            self.io_read(a)
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u16, v: u8) {
        self.now += 1;
        if let Some(i) = self.ram_at(a) {
            self.ram[i & 0x1FFF] = v;
        } else if a < 0x3000 || (a < 0x4000 && self.chips.kind == Kind::Gauntlet) {
            self.io_write(a, v);
        }
    }

    #[inline(always)]
    fn nmi(&mut self) -> bool {
        self.command_waits
    }

    #[inline(always)]
    fn irq(&mut self) -> bool {
        self.timed || (self.chips.ym.irq() && self.chips.kind.keeps_time())
    }
}

/// One sound computer.
pub struct SoundBoard {
    cpu: Cpu,
    board: Board,
    /// The 68000 holds the board in reset.
    held: bool,
    /// The cycle of the next timed interrupt of a JSA board.
    timer_at: u64,
}

impl SoundBoard {
    /// The board after power on.
    #[must_use]
    pub fn new(parts: Parts) -> Self {
        let gauntlet = parts.kind == Kind::Gauntlet;
        let mut window = parts.samples.clone();
        window.resize(0x4_0000, 0);
        let mut program = parts.program;
        program.resize(0x1_0000, 0xFF);
        let chips = Chips {
            kind: parts.kind,
            swapped: parts.swapped,
            joined: parts.mono,
            level: parts.level,
            ym: Ym2151::new(),
            pokey: parts.pokey.then(pokey),
            tms: parts.speech.then(|| Tms5220::new(Speech::Tms5220C)),
            oki: (!parts.samples.is_empty()).then(|| Oki6295::new(true)),
            window,
            samples: parts.samples,
            sample_bank: 0,
            ym_at: YM_CYCLES,
            pokey_at: 0,
            tms_rest: 0,
            oki_rest: 0,
            tms_divider: 11,
            volume_ym: ONE,
            volume_pokey: ONE,
            volume_voice: ONE,
            volume_all: ONE,
            filter: LowPass::new(4000.0 / YM_RATE),
            stereo: Vec::with_capacity(2048),
            mono: Vec::with_capacity(1024),
        };
        let board = Board {
            chips,
            program,
            bank: 0,
            ram: Box::new([0; 0x2000]),
            command: 0,
            command_waits: false,
            answer: 0,
            answer_waits: false,
            timed: false,
            speech: 0,
            write_strobe: false,
            read_strobe: false,
            switches: if gauntlet { 0xFF } else { 0 },
            ym_written: false,
            now: 0,
        };
        let mut s =
            Self { cpu: Cpu::new(Variant::Nmos), board, held: gauntlet, timer_at: JSA_TIMER };
        s.board.chips.set_sample_bank(0);
        s
    }

    /// Puts the board in its power-on state; its clock goes on.
    pub fn reset(&mut self) {
        let b = &mut self.board;
        b.chips.reset();
        b.ram.fill(0);
        b.bank = 0;
        b.command_waits = false;
        b.answer_waits = false;
        b.timed = false;
        b.strobes(false, false);
        b.chips.volume_ym = ONE;
        b.chips.volume_pokey = ONE;
        b.chips.volume_voice = ONE;
        b.chips.volume_all = ONE;
        b.chips.tms_divider = 11;
        b.chips.set_sample_bank(0);
        self.held = b.chips.kind == Kind::Gauntlet;
        self.cpu.reset();
    }

    /// The level of Gauntlet's sound reset line (true: the board runs).
    pub fn set_running(&mut self, run: bool) {
        if run == !self.held {
            return;
        }
        self.held = !run;
        if run {
            self.cpu.reset();
        } else {
            // The latch of the chips' control lines is cleared with the processor.
            let b = &mut self.board;
            b.chips.run(b.now);
            b.answer_waits = false;
            b.chips.ym.reset();
            b.strobes(true, true);
            b.set_tms_divider(false);
            b.mix_gauntlet(0);
        }
    }

    /// The line that holds a JSA board in reset, on boards that have a latch for it.
    pub fn hold(&mut self, held: bool) {
        if held == self.held {
            return;
        }
        self.held = held;
        let b = &mut self.board;
        b.chips.run(b.now);
        if held {
            b.answer_waits = false;
            b.command_waits = false;
            b.timed = false;
            b.chips.reset();
        } else {
            while self.timer_at <= b.now {
                self.timer_at += JSA_TIMER;
            }
            self.cpu.reset();
        }
    }

    /// The 68000's write to a JSA board's reset address.
    pub fn pulse_reset(&mut self) {
        self.board.answer_waits = false;
        self.cpu.reset();
    }

    /// The coin switches and the self-test switch as the board reads them, without the bits of
    /// its latches.
    pub fn set_switches(&mut self, v: u8) {
        self.board.switches = v;
    }

    /// The 68000 gives a command.
    pub fn command(&mut self, v: u8) {
        self.board.command = v;
        self.board.command_waits = true;
    }

    /// The 68000 takes the answer.
    pub fn take_answer(&mut self) -> u8 {
        self.board.answer_waits = false;
        self.board.answer
    }

    /// Whether the 6502 has not taken the last command yet.
    #[must_use]
    pub const fn command_waits(&self) -> bool {
        self.board.command_waits
    }

    /// Whether an answer waits for the 68000: its interrupt line.
    #[must_use]
    pub const fn answer_waits(&self) -> bool {
        self.board.answer_waits
    }

    /// The timed interrupt of Gauntlet and Bad Lands, from a line of every 64.
    pub fn raise_timed(&mut self) {
        self.board.timed = true;
    }

    /// Runs the board to 6502 cycle `until`.
    pub fn run(&mut self, until: u64) {
        if self.held {
            self.board.now = self.board.now.max(until);
            return;
        }
        let jsa = self.board.chips.kind.keeps_time();
        while self.board.now < until {
            let mut stop = until;
            if jsa {
                if self.board.now >= self.timer_at {
                    self.timer_at += JSA_TIMER;
                    self.board.timed = true;
                }
                self.board.chips.run_voices(self.board.now);
                stop = stop.min(self.timer_at);
                if let Some(n) = self.board.chips.ym_interrupt_in() {
                    stop = stop.min(self.board.chips.ym_at + (n - 1) * YM_CYCLES);
                }
            }
            self.run_to(stop.max(self.board.now + 1));
        }
    }

    /// Runs the 6502 while nothing outside it changes. A write to the YM2151 may bring its next
    /// interrupt nearer, so it ends the run.
    fn run_to(&mut self, stop: u64) {
        let board = &mut self.board;
        while board.now < stop {
            let from = self.cpu.pc;
            self.cpu.step(board);
            if std::mem::take(&mut board.ym_written) {
                return;
            }
            if self.cpu.branched_back(from) && board.now < stop {
                let b = &*board;
                let skipped = self.cpu.pass_wait(stop - b.now, |a| {
                    if let Some(i) = b.rom(a) {
                        Some(b.program[i])
                    } else {
                        b.ram_at(a).map(|i| b.ram[i & 0x1FFF])
                    }
                });
                board.now += skipped;
            }
        }
    }

    /// Ends a frame at 6502 cycle `now`: the chips catch up, and their sound goes into `mixer`.
    pub fn end_frame(&mut self, now: u64, mixer: &mut AudioMixer, render: bool) {
        let chips = &mut self.board.chips;
        chips.run(now);
        if render {
            for (pair, &m) in chips.stereo.as_chunks_mut::<2>().0.iter_mut().zip(&chips.mono) {
                *pair = pair.map(|v| v.saturating_add(m));
            }
            mixer.mix_resampled_stereo(&chips.stereo, 256);
        }
        chips.stereo.clear();
        chips.mono.clear();
    }
}

impl Stateful for SoundBoard {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ASND", 1, |io, _| {
            self.cpu.state(io);
            self.held.state(io);
            self.timer_at.state(io);
            let b = &mut self.board;
            b.bank.state(io);
            b.ram.state(io);
            b.command.state(io);
            b.command_waits.state(io);
            b.answer.state(io);
            b.answer_waits.state(io);
            b.timed.state(io);
            b.speech.state(io);
            b.write_strobe.state(io);
            b.read_strobe.state(io);
            b.switches.state(io);
            b.now.state(io);
            let c = &mut b.chips;
            c.ym.state(io);
            if let Some(p) = &mut c.pokey {
                p.state(io);
            }
            if let Some(t) = &mut c.tms {
                t.state(io);
            }
            if let Some(o) = &mut c.oki {
                o.state(io);
            }
            c.sample_bank.state(io);
            c.ym_at.state(io);
            c.pokey_at.state(io);
            c.tms_rest.state(io);
            c.oki_rest.state(io);
            c.tms_divider.state(io);
            c.volume_ym.state(io);
            c.volume_pokey.state(io);
            c.volume_voice.state(io);
            c.volume_all.state(io);
            c.filter.state.state(io);
            if io.loading() {
                b.bank &= 3;
                c.tms_divider = c.tms_divider.max(1);
                let bank = c.sample_bank;
                c.set_sample_bank(bank);
                c.stereo.clear();
                c.mono.clear();
            }
        });
    }
}

/// Cycles of a 7.16 MHz 68000 in one sample of the YM2151, which [`Voice`] keeps to too.
const VOICE_CYCLES: u64 = 128;

/// An MSM6295 that a 68000 at half the 14.318181 MHz crystal plays itself.
pub struct Voice {
    oki: Oki6295,
    samples: Vec<u8>,
    /// 68000 cycles to one of the chip's clocks.
    divider: u32,
    level: i64,
    /// The cycle of the next sample, and the chip's clocks left over.
    at: u64,
    rest: u32,
    filter: LowPass,
    out: Vec<i16>,
}

impl Voice {
    /// The chip after power on with `samples` as its memory, its clock the 68000's by `divider`,
    /// `level` loud (256 for all of it). Its pin 7 says whether it takes 132 clocks for a sample
    /// (high) or 165.
    #[must_use]
    pub fn new(mut samples: Vec<u8>, divider: u32, pin7: bool, level: i64) -> Self {
        samples.resize(samples.len().max(0x4_0000), 0);
        let oki = Oki6295::new(pin7);
        let rate = 14_318_181.0 / 2.0 / f64::from(divider * oki.clocks_per_sample());
        Self {
            oki,
            samples,
            divider,
            level,
            at: VOICE_CYCLES,
            rest: 0,
            filter: LowPass::new(rate * 0.46 / YM_RATE),
            out: Vec::with_capacity(1024),
        }
    }

    /// Silences the chip.
    pub fn reset(&mut self) {
        self.oki.reset();
    }

    /// Sets how loud it is from cycle `at` on, 256 for all of it.
    pub fn set_volume(&mut self, level: i64, at: u64) {
        self.run(at);
        self.level = level;
    }

    fn run(&mut self, now: u64) {
        while self.at <= now {
            self.at += VOICE_CYCLES;
            self.rest += VOICE_CYCLES as u32;
            let sample = self.oki.clocks_per_sample() * self.divider;
            if self.rest >= sample {
                self.rest -= sample;
                self.oki.step_sample(&self.samples);
            }
            let v = i64::from(self.filter.run(i32::from(self.oki.output())));
            let v = (v * OKI_LEVEL as i64 * self.level) >> 8;
            self.out.push(v.clamp(-32768, 32767) as i16);
        }
    }

    /// The chip's status at cycle `at`.
    pub fn status(&mut self, at: u64) -> u8 {
        self.run(at);
        self.oki.read_status()
    }

    /// Gives the chip a command at cycle `at`.
    pub fn write(&mut self, v: u8, at: u64) {
        self.run(at);
        self.oki.write(v, &self.samples);
    }

    /// Ends a frame at cycle `at`: the frame's sound goes into `mixer`.
    pub fn end_frame(&mut self, at: u64, mixer: &mut AudioMixer, render: bool) {
        self.run(at);
        if render {
            mixer.mix_resampled_mono(&self.out, 256);
        }
        self.out.clear();
    }
}

impl Stateful for Voice {
    fn state(&mut self, io: &mut StateIo) {
        self.oki.state(io);
        self.at.state(io);
        self.rest.state(io);
        self.level.state(io);
        self.filter.state.state(io);
        if io.loading() {
            self.out.clear();
        }
    }
}

/// A fourth-order Butterworth low-pass for the speech chips: they hold each sample for an eighth
/// of a millisecond, and a board's filter takes off what that puts above the sound.
#[derive(Clone, Debug)]
pub(super) struct LowPass {
    /// Two sections of `b0 a1 a2`, in 1/2^20ths.
    sections: [[i64; 3]; 2],
    /// Each section's last two inputs and outputs, in 1/256ths.
    pub(super) state: [[i32; 4]; 2],
}

impl LowPass {
    /// Passes what is below `cutoff`, a fraction of the sample rate.
    pub(super) fn new(cutoff: f64) -> Self {
        let w = (std::f64::consts::PI * cutoff).tan();
        let section = |q: f64| {
            let n = 1.0 / (1.0 + w / q + w * w);
            let fixed = |v: f64| (v * f64::from(1 << 20)).round() as i64;
            [fixed(w * w * n), fixed(2.0 * (w * w - 1.0) * n), fixed((1.0 - w / q + w * w) * n)]
        };
        Self { sections: [section(0.541_196_1), section(1.306_563)], state: [[0; 4]; 2] }
    }

    #[inline]
    pub(super) fn run(&mut self, v: i32) -> i32 {
        if v == 0 && self.state == [[0; 4]; 2] {
            return 0;
        }
        let mut x = v << 8;
        for (c, s) in self.sections.iter().zip(&mut self.state) {
            let [x1, x2, y1, y2] = *s;
            let fed = i64::from(x) + 2 * i64::from(x1) + i64::from(x2);
            let y = (c[0] * fed - c[1] * i64::from(y1) - c[2] * i64::from(y2)) >> 20;
            let y = y as i32;
            *s = [x, x1, y, y1];
            x = y;
        }
        // What rounding keeps going after the sound is over.
        if v == 0 && self.state.iter().flatten().all(|s| s.abs() < 256) {
            self.state = [[0; 4]; 2];
        }
        x >> 8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 6502 program at $4000 with the vectors behind it.
    fn program(code: &[u8], nmi: &[u8], irq: &[u8]) -> Vec<u8> {
        let mut p = vec![0xEA; 0x1_0000];
        p[0x4000..0x4000 + code.len()].copy_from_slice(code);
        p[0x5000..0x5000 + nmi.len()].copy_from_slice(nmi);
        p[0x6000..0x6000 + irq.len()].copy_from_slice(irq);
        p[0xFFFA..].copy_from_slice(&[0x00, 0x50, 0x00, 0x40, 0x00, 0x60]);
        p
    }

    fn board(kind: Kind, program: Vec<u8>) -> SoundBoard {
        let voice = kind == Kind::Gauntlet || kind == Kind::Jsa1;
        SoundBoard::new(Parts {
            kind,
            program,
            pokey: voice,
            speech: voice,
            samples: Vec::new(),
            swapped: false,
            mono: false,
            level: 256,
        })
    }

    #[test]
    fn a_command_interrupts_the_6502_and_its_answer_waits_for_the_68000() {
        // NMI: LDA $1010; STA $1000; RTI. JSA: LDA $2802; STA $2A02; RTI.
        let spin = [0x4C, 0x00, 0x40];
        for (kind, nmi) in [
            (Kind::Gauntlet, [0xAD, 0x10, 0x10, 0x8D, 0x00, 0x10, 0x40]),
            (Kind::Jsa1, [0xAD, 0x02, 0x28, 0x8D, 0x02, 0x2A, 0x40]),
        ] {
            let mut s = board(kind, program(&spin, &nmi, &[0x40]));
            s.set_running(true);
            s.run(1000);
            s.command(0x5A);
            assert!(s.command_waits());
            s.run(1100);
            assert!(!s.command_waits() && s.answer_waits(), "{kind:?}");
            assert_eq!(s.take_answer(), 0x5A);
            assert!(!s.answer_waits());
        }
    }

    #[test]
    fn the_jsa_timer_interrupts_250_times_a_second() {
        // CLI, spin; IRQ: BIT $2806; INC $10; RTI.
        let code = [0x58, 0x4C, 0x01, 0x40];
        let irq = [0x2C, 0x06, 0x28, 0xE6, 0x10, 0x40];
        let mut s = board(Kind::Jsa1, program(&code, &[0x40], &irq));
        s.run(1_789_772);
        assert_eq!(s.board.ram[0x10], 249);
    }

    #[test]
    fn a_skipped_wait_is_the_same_as_one_that_runs() {
        // Waits for $10 to change, which the IRQ does.
        let code = [0x58, 0xA5, 0x10, 0xF0, 0xFC, 0xC6, 0x10, 0x4C, 0x01, 0x40];
        let irq = [0x2C, 0x06, 0x28, 0xE6, 0x10, 0xE6, 0x11, 0x40];
        let mut a = board(Kind::Jsa1, program(&code, &[0x40], &irq));
        let mut b = board(Kind::Jsa1, program(&code, &[0x40], &irq));
        a.run(100_000);
        for t in (40..=100_000).step_by(40) {
            b.run(t);
        }
        assert_eq!(a.board.ram, b.board.ram);
        assert_eq!((a.board.now, &a.cpu), (b.board.now, &b.cpu));
    }

    #[test]
    fn the_low_pass_keeps_speech_and_takes_off_what_is_above_it() {
        let level = |hz: f64| {
            let mut f = LowPass::new(4000.0 / YM_RATE);
            let mut peak = 0;
            for i in 0..4000 {
                let t = f64::from(i) * hz / YM_RATE * std::f64::consts::TAU;
                let y = f.run((t.sin() * 10_000.0) as i32);
                if i > 2000 {
                    peak = peak.max(y.abs());
                }
            }
            peak
        };
        assert!(level(1000.0) > 9_900, "{}", level(1000.0));
        assert!((6_500..7_600).contains(&level(4000.0)), "{}", level(4000.0));
        assert!(level(8000.0) < 800, "{}", level(8000.0));
        let mut f = LowPass::new(0.07);
        f.run(5000);
        for _ in 0..5000 {
            f.run(0);
        }
        assert_eq!(f.state, [[0; 4]; 2]);
    }

    #[test]
    fn a_loaded_board_goes_on_as_the_saved_one_does() {
        let code = [0x58, 0xEE, 0x00, 0x02, 0x4C, 0x01, 0x40];
        let irq = [0x2C, 0x06, 0x28, 0xE6, 0x10, 0x40];
        let mut a = board(Kind::Jsa1, program(&code, &[0x40], &irq));
        a.run(50_000);
        let mut io = StateIo::save();
        a.state(&mut io);
        let mut b = board(Kind::Jsa1, program(&code, &[0x40], &irq));
        let mut io = StateIo::load(io.into_bytes());
        b.state(&mut io);
        assert!(io.failed().is_none());
        a.run(90_000);
        b.run(90_000);
        assert_eq!(a.board.ram, b.board.ram);
        assert_eq!(a.cpu, b.cpu);
    }
}
