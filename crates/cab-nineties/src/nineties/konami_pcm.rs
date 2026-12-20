//! The sound of Konami's Run and Gun and Premier Soccer: a Z80 at 8 MHz with one or two K054539, whose
//! timer interrupts it, and a K054321 with the latches and the volume.
//!
//! A port of MAME 0.289's `src/mame/konami/rungun.cpp` (BSD-3-Clause, R. Belmont) and
//! `src/mame/konami/tmnt2.cpp` (BSD-3-Clause, Nicola Salmoria).

use cab_konami::konami::chips::misc::K054321;
use cab_konami::konami::k056832::common::K054539Port;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

/// The Z80's clock in Hz.
const CLOCK: u64 = 8_000_000;
/// The K054539's samples a second: 18.432 MHz by 384.
const RATE: u64 = 48_000;

/// Which board it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Board {
    /// Two chips, the second one quieter; the left and right outputs are crossed.
    RunAndGun,
    /// One chip, whose timer always interrupts.
    PremierSoccer,
}

struct Parts {
    board: Board,
    rom: Vec<u8>,
    samples: Vec<u8>,
    ram: Box<[u8; 0x2000]>,
    /// RAM behind each chip's registers.
    behind: Box<[[u8; 0x200]; 2]>,
    chips: [K054539Port; 2],
    latches: K054321,
    /// The bank, and in bit 4 whether the timer interrupts.
    control: u8,
    interrupt: bool,
    nmi: bool,
    /// The first chip's timer: when it was set, how often its output has changed since, and the output.
    timer: (u64, u64, bool),
    /// When the output changes next.
    edge: u64,
    made: u64,
    out: Vec<i16>,
}

impl Parts {
    /// Makes the samples due at Z80 cycle `at`.
    fn run_chips(&mut self, at: u64) {
        let due = at * RATE / CLOCK;
        while self.made < due {
            self.made += 1;
            let (a, b) = self.chips[0].step_sample_stereo(&self.samples);
            let (mut l, mut r) = (i32::from(a), i32::from(b));
            if self.board == Board::RunAndGun {
                let (a, b) = self.chips[1].step_sample_stereo(&self.samples);
                // The music's level of 0.6 is MAME's, set by ear.
                (l, r) = (r + i32::from(b) * 154 / 256, l + i32::from(a) * 154 / 256);
            }
            let (gain_l, gain_r) = self.latches.stereo_gains_q8();
            let fit = |v: i32, gain: i32| ((v * gain) >> 8).clamp(-32_768, 32_767) as i16;
            self.out.extend([fit(l, gain_l), fit(r, gain_r)]);
        }
    }

    /// The timer's output changes twice a period of (38 + its register) * 10 / 3 Hz.
    fn set_edge(&mut self) {
        let (start, n, _) = self.timer;
        let rate = 38 + u64::from(self.chips[0].reg_227);
        self.edge = start + ((n + 1) * (CLOCK * 3 / 20)).div_ceil(rate);
    }

    fn run_timer(&mut self, at: u64) {
        while self.edge <= at {
            self.timer.1 += 1;
            if self.chips[0].reg_22f & 0x20 != 0 {
                self.timer.2 = !self.timer.2;
                let on = self.board == Board::PremierSoccer || self.control & 0x10 != 0;
                self.nmi |= self.timer.2 && on;
            }
            self.set_edge();
        }
    }

    /// The chip and register at `address`, if there is one.
    fn register(&self, address: u16) -> Option<(usize, u16)> {
        let place = address & 0x3FF;
        match self.board {
            Board::RunAndGun => (place < 0x230).then_some((usize::from(address >> 10 & 1), place)),
            Board::PremierSoccer => {
                (address < 0xE130).then_some((0, (place & 0x100) << 1 | place & 0xFF))
            }
        }
    }
}

impl Bus for Parts {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0x7FFF => self.rom[a],
            0x8000..=0xBFFF => self.rom[usize::from(self.control & 7) << 14 | a & 0x3FFF],
            0xC000..=0xDFFF => self.ram[a & 0x1FFF],
            0xE000..=0xE7FF => match self.register(address) {
                Some((chip, reg)) => {
                    self.run_chips(at);
                    self.chips[chip].read(reg, &self.samples)
                }
                None => self.behind[a >> 10 & 1][a & 0x1FF],
            },
            0xF000..=0xF003 => self.latches.sound_read(a),
            _ => 0xFF,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0xC000..=0xDFFF => self.ram[a & 0x1FFF] = value,
            0xE000..=0xE7FF => match self.register(address) {
                Some((chip, reg)) => {
                    self.run_chips(at);
                    self.chips[chip].write(reg, value, &self.samples);
                    if (chip, reg) == (0, 0x227) {
                        self.timer = (at, 0, false);
                        self.set_edge();
                    }
                }
                None => self.behind[a >> 10 & 1][a & 0x1FF] = value,
            },
            0xF000..=0xF003 => self.latches.sound_write(a, value),
            0xF800 => self.control = value,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.interrupt
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.interrupt { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.interrupt = false;
        0xFF
    }

    fn nmi(&mut self, at: u64) -> bool {
        self.run_timer(at);
        std::mem::take(&mut self.nmi)
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.nmi { at } else { self.edge.max(at) }
    }
}

/// The sound board.
pub struct KonamiPcm {
    cpu: Cpu,
    parts: Parts,
}

impl KonamiPcm {
    /// The board with its program and samples.
    #[must_use]
    pub fn new(board: Board, program: &[u8], samples: &[u8]) -> Self {
        let mut rom = program.to_vec();
        rom.resize(0x2_0000, 0);
        let mut sound = Self {
            cpu: cab_board::z80::power_on(),
            parts: Parts {
                board,
                rom,
                samples: samples.to_vec(),
                ram: Box::new([0; 0x2000]),
                behind: Box::new([[0; 0x200]; 2]),
                chips: [K054539Port::new(), K054539Port::new()],
                latches: K054321::new(),
                control: 0,
                interrupt: false,
                nmi: false,
                timer: (0, 0, false),
                edge: 0,
                made: 0,
                out: Vec::with_capacity(2048),
            },
        };
        sound.reset();
        sound
    }

    /// Power on. The board's time goes on.
    pub fn reset(&mut self) {
        let now = self.cpu.cycles();
        self.cpu = cab_board::z80::power_on();
        self.cpu.reset();
        self.cpu.set_cycles(now);
        let p = &mut self.parts;
        p.ram.fill(0);
        p.behind.iter_mut().for_each(|b| b.fill(0));
        p.chips.iter_mut().for_each(K054539Port::reset);
        p.latches.reset();
        (p.control, p.interrupt, p.nmi, p.timer) = (0, false, false, (now, 0, false));
        p.set_edge();
        p.made = now * RATE / CLOCK;
        p.out.clear();
    }

    /// Runs the Z80 up to the 68000's cycle `cycles` at `clock` Hz.
    #[inline]
    pub fn run_to(&mut self, cycles: u64, clock: u64) {
        let until = (u128::from(cycles) * u128::from(CLOCK) / u128::from(clock)) as u64;
        if self.cpu.cycles() < until {
            let rungun = self.parts.board == Board::RunAndGun;
            let tag = if rungun { "soundcpu" } else { "audiocpu" };
            crate::trace::run_z80_as(tag, &mut self.cpu, &mut self.parts, until);
        }
    }

    /// The 68000 interrupts the Z80; the board has run up to that cycle.
    pub fn interrupt(&mut self) {
        self.parts.interrupt = true;
    }

    /// The K054321 as the 68000 reads it.
    #[must_use]
    pub fn read(&self, reg: usize) -> u8 {
        self.parts.latches.main_read(reg)
    }

    /// The K054321 as the 68000 writes it.
    pub fn write(&mut self, reg: usize, value: u8) {
        self.parts.run_chips(self.cpu.cycles());
        self.parts.latches.main_write(reg, value);
    }

    /// Adds this frame's sound to `mixer`.
    pub fn mix(&mut self, mixer: &mut AudioMixer, on: bool) {
        self.parts.run_chips(self.cpu.cycles());
        mixer.mix_resampled_stereo(&self.parts.out, if on { 256 } else { 0 });
        self.parts.out.clear();
    }
}

impl Stateful for KonamiPcm {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        let p = &mut self.parts;
        io.bytes(&mut p.ram[..]);
        for bytes in p.behind.iter_mut() {
            io.bytes(bytes);
        }
        for chip in &mut p.chips {
            chip.state(io);
        }
        p.latches.state(io);
        p.control.state(io);
        p.interrupt.state(io);
        p.nmi.state(io);
        p.timer.state(io);
        p.made.state(io);
        if io.loading() {
            p.out.clear();
            p.set_edge();
        }
    }
}
