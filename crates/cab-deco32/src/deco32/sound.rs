//! The boards' sound: a YM2151 and two MSM6295 played by a HuC6280 or a Z80, all divided from one
//! 32.22 MHz crystal, whose ticks are this module's time.
//!
//! The sound processor runs when the main one writes or looks at the command latch, and at
//! the end of a frame, each time up to the main processor's time. The chips follow the sound
//! processor: each is brought up to its time when it is written or read, and when the YM2151's
//! timers are due to interrupt.
//!
//! From MAME 0.289's `captaven.cpp`, `fghthist.cpp` and `dragngun.cpp` (BSD-3-Clause).

use cab_board::z80::power_on;
use cab_sched::AudioMixer;
use forge_huc6280::{Bus as HucBus, Huc6280, irq};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_ymz280b::Ymz280b;
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

/// The sound crystal in Hz: the ticks of this module.
pub const CRYSTAL: u64 = 32_220_000;
/// Ticks of a HuC6280 master clock (its input clock, a third of a fast cycle).
const HUC_MASTER: u64 = 4;
/// Ticks of a Z80 cycle.
const Z80_CYCLE: u64 = 9;
/// Ticks of a YM2151 sample (64 of its clocks).
const YM_SAMPLE: u64 = 9 * 64;
/// Ticks of a clock of each MSM6295.
const OKI_CLOCK: [u64; 2] = [32, 16];

/// What forge's YM2151 and MSM6295 leave above one voice: their samples are a quarter of full scale.
pub const HEADROOM: f64 = 4.0;

/// An MSM6295 with its sample ROM, on a clock that counts the board's sound ticks.
pub struct Adpcm {
    chip: Oki6295,
    rom: Vec<u8>,
    /// The 256 KiB bank of the ROM that it sees.
    bank: u8,
    /// Ticks of a sample, and when the next is due.
    period: u64,
    due: u64,
    out: Vec<i16>,
}

impl Adpcm {
    /// A chip whose clock is the ticks' divided by `divider`, with pin 7 high.
    #[must_use]
    pub fn new(rom: &[u8], divider: u64) -> Self {
        let period = divider * 132;
        let mut chip = Oki6295::new(true);
        chip.set_phrase_zero(true);
        Self { chip, rom: rom.to_vec(), bank: 0, period, due: period, out: Vec::with_capacity(512) }
    }

    /// Back to power on.
    pub fn reset(&mut self) {
        self.chip.reset();
        (self.bank, self.due) = (0, self.period);
        self.out.clear();
    }

    /// Brings the chip up to time `to`, at `volume` of [`FULL`]; its samples are kept when `render`.
    pub fn run_to(&mut self, to: u64, volume: u32, render: bool) {
        while self.due <= to {
            self.due += self.period;
            let s = self.chip.step_sample(bank(&self.rom, self.bank));
            if render {
                self.out.push(scaled(s, volume));
            }
        }
    }

    /// The processor writes `val`.
    pub fn write(&mut self, val: u8) {
        self.chip.write(val, bank(&self.rom, self.bank));
    }

    /// The processor reads which voices play.
    #[must_use]
    pub fn read(&self) -> u8 {
        self.chip.read_status()
    }

    /// Chooses the bank of the ROM.
    pub fn set_bank(&mut self, bank: u8) {
        self.bank = bank;
    }

    /// Mixes the frame's samples into `mixer` at `level` (256 is full).
    pub fn mix(&mut self, mixer: &mut AudioMixer, level: i32) {
        mixer.mix_resampled_mono(&self.out, level);
        self.out.clear();
    }
}

impl Stateful for Adpcm {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.bank.state(io);
        self.due.state(io);
    }
}

/// A YMZ280B with its sample ROM, on a clock that counts the board's sound ticks.
pub struct Pcm {
    chip: Ymz280b,
    rom: Vec<u8>,
    /// Ticks of a sample, and when the next is due.
    period: u64,
    due: u64,
    out: Vec<i16>,
}

impl Pcm {
    /// A chip whose clock is the ticks' divided by `divider`.
    #[must_use]
    pub fn new(rom: Vec<u8>, divider: u64) -> Self {
        let period = divider * 384;
        Self { chip: Ymz280b::new(), rom, period, due: period, out: Vec::with_capacity(2048) }
    }

    /// Back to power on.
    pub fn reset(&mut self) {
        self.chip.reset();
        self.due = self.period;
        self.out.clear();
    }

    /// Brings the chip up to time `to`, at `volume` of [`FULL`]; its samples are kept when `render`.
    /// `joined` puts both channels on both speakers.
    pub fn run_to(&mut self, to: u64, volume: u32, joined: bool, render: bool) {
        while self.due <= to {
            self.due += self.period;
            let (l, r) = self.chip.step_sample_stereo(&self.rom[..]);
            if render {
                let (l, r) = (scaled(l, volume), scaled(r, volume));
                let both = l.saturating_add(r);
                self.out.extend(if joined { [both; 2] } else { [l, r] });
            }
        }
    }

    /// The processor writes `val` to `port`.
    pub fn write(&mut self, port: u8, val: u8) {
        self.chip.write_port(port, val);
    }

    /// The processor reads `port`.
    pub fn read(&mut self, port: u8) -> u8 {
        self.chip.read_port(port, &self.rom[..])
    }

    /// Mixes the frame's samples into `mixer` at `level` (256 is full).
    pub fn mix(&mut self, mixer: &mut AudioMixer, level: i32) {
        mixer.mix_resampled_stereo(&self.out, level);
        self.out.clear();
    }
}

impl Stateful for Pcm {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.due.state(io);
    }
}

/// The 256 KiB of `rom` at `bank`, or all of a smaller one.
#[inline]
fn bank(rom: &[u8], bank: u8) -> &[u8] {
    let at = usize::from(bank) * 0x4_0000;
    rom.get(at..).filter(|r| !r.is_empty()).map_or(rom, |r| &r[..r.len().min(0x4_0000)])
}

/// The volume that leaves samples as they are.
pub const FULL: u32 = 255 << 8;

/// The volume of step `step` of 255.
#[must_use]
pub const fn linear(step: u8) -> u32 {
    (step as u32) << 8
}

/// A sample at `volume` of [`FULL`].
#[inline(always)]
fn scaled(s: i16, volume: u32) -> i16 {
    if volume == FULL {
        return s;
    }
    let v = i64::from(s) * i64::from(volume) / i64::from(FULL);
    v.clamp(i16::MIN.into(), i16::MAX.into()) as i16
}

/// A mixer level from MAME's route gain (1.0 is full scale).
#[must_use]
pub fn level(gain: f64) -> i32 {
    (gain * HEADROOM * 256.0).round() as i32
}

/// The sound processor.
enum Processor {
    /// A HuC6280, its ROM at `$000000` and its RAM at `$1F0000`; the latch on IRQ1.
    Huc(Box<Huc6280>),
    /// A Z80, its ROM at `$0000` and in I/O space, and its RAM at `$8000`.
    Z80(Box<Z80>),
}

/// The chips and the memory: what the sound processor sees.
struct Board {
    huc: bool,
    rom: Box<[u8; 0x10000]>,
    ram: Box<[u8; 0x2000]>,
    ym: Ym2151,
    oki: [Adpcm; 2],
    latch: u8,
    pending: bool,
    /// Master volume, of [`FULL`].
    volume: u32,
    /// The second MSM6295's bank bit above the YM2151's.
    bank_high: bool,
    /// The second MSM6295 has 1 MiB of samples, and the board that bank bit.
    big_samples: bool,
    /// The sound processor's time.
    now: u64,
    /// When the YM2151's next sample is due.
    due: u64,
    /// When the YM2151 may next raise its interrupt.
    ym_irq: u64,
    /// Whether samples are kept.
    render: bool,
    ym_out: Vec<i16>,
}

impl Board {
    /// Brings the chips up to time `to`.
    fn chips_to(&mut self, to: u64) {
        while self.due <= to {
            self.due += YM_SAMPLE;
            if self.render {
                let (l, r) = self.ym.step_sample();
                self.ym_out.extend([scaled(l, self.volume), scaled(r, self.volume)]);
            } else {
                self.ym.step_timers_only(1);
            }
        }
        for oki in &mut self.oki {
            oki.run_to(to, self.volume, self.render);
        }
    }

    fn plan_ym_irq(&mut self) {
        self.ym_irq = match self.ym.samples_to_irq() {
            u32::MAX => u64::MAX,
            n => self.due + u64::from(n - 1) * YM_SAMPLE,
        };
    }

    /// Brings the YM2151 to `now` when its interrupt is due.
    #[inline]
    fn check_ym(&mut self, now: u64) {
        if now >= self.ym_irq {
            self.chips_to(now);
            self.plan_ym_irq();
        }
    }

    fn ym_write(&mut self, port: u8, val: u8) {
        self.chips_to(self.now);
        self.ym.write_port(port, val);
        self.plan_ym_irq();
        // The chip's two output pins choose the MSM6295s' banks.
        self.oki[0].set_bank(self.ym.ct1().into());
        self.oki[1].set_bank(u8::from(self.ym.ct2()) | u8::from(self.bank_high) << 1);
    }

    fn bank_high(&mut self, val: u8) {
        self.chips_to(self.now);
        self.bank_high = val & 1 != 0;
        self.oki[1].set_bank(u8::from(self.ym.ct2()) | (val & 1) << 1);
    }

    fn ym_read(&mut self, port: u8) -> u8 {
        self.chips_to(self.now);
        self.plan_ym_irq();
        self.ym.read_port(port)
    }

    fn oki_write(&mut self, n: usize, val: u8) {
        self.chips_to(self.now);
        self.oki[n].write(val);
    }

    fn oki_read(&mut self, n: usize) -> u8 {
        self.chips_to(self.now);
        self.oki[n].read()
    }

    fn take_latch(&mut self) -> u8 {
        self.pending = false;
        self.latch
    }
}

/// The HuC6280's view.
impl HucBus for Board {
    fn read(&mut self, phys: u32) -> u8 {
        match phys >> 16 {
            0x00 => self.rom[phys as usize & 0xFFFF],
            0x1F if phys & 0xFFFF < 0x2000 => self.ram[phys as usize & 0x1FFF],
            0x11 => self.ym_read((phys & 1) as u8),
            0x12 => self.oki_read(0),
            0x13 => self.oki_read(1),
            0x14 => self.take_latch(),
            // No YM2203 at 100000: its busy flag reads clear.
            _ => 0,
        }
    }

    fn write(&mut self, phys: u32, val: u8) {
        match phys >> 16 {
            0x1F if phys & 0xFFFF < 0x2000 => self.ram[phys as usize & 0x1FFF] = val,
            0x11 => self.ym_write((phys & 1) as u8, val),
            0x12 => self.oki_write(0, val),
            0x13 => self.oki_write(1, val),
            0x15 if self.big_samples => self.bank_high(val),
            _ => {}
        }
    }

    fn irq_lines(&self) -> u8 {
        (if self.pending { irq::IRQ1 } else { 0 }) | if self.ym.irq() { irq::IRQ2 } else { 0 }
    }

    #[inline(always)]
    fn program_ahead(&self, phys: u32) -> Option<&[u8; 4]> {
        if phys < 0x10000 { self.rom[phys as usize..].first_chunk() } else { None }
    }

    #[inline(always)]
    fn read_is_pure(&self, phys: u32) -> bool {
        phys < 0x10000 || phys >> 13 == 0x1F_0000 >> 13
    }

    fn advance_master(&mut self, delta: u32) {
        self.now += u64::from(delta) * HUC_MASTER;
        self.check_ym(self.now);
    }
}

/// The Z80's view.
impl Z80Bus for Board {
    #[inline]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address >> 12 {
            0..=7 => self.rom[usize::from(address)],
            8 if address < 0x8800 => self.ram[usize::from(address & 0x7FF)],
            0xA..=0xD => {
                self.now = at * Z80_CYCLE;
                match address {
                    0xA000 | 0xA001 => self.ym_read((address & 1) as u8),
                    0xB000 => self.oki_read(0),
                    0xC000 => self.oki_read(1),
                    0xD000 => self.take_latch(),
                    _ => 0,
                }
            }
            _ => 0,
        }
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        if (0x8000..0x8800).contains(&address) {
            self.ram[usize::from(address & 0x7FF)] = value;
            return;
        }
        self.now = at * Z80_CYCLE;
        match address {
            0xA000 | 0xA001 => self.ym_write((address & 1) as u8, value),
            0xB000 => self.oki_write(0, value),
            0xC000 => self.oki_write(1, value),
            0xE000 if self.big_samples => self.bank_high(value),
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        self.rom[usize::from(port)]
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.check_ym(at * Z80_CYCLE);
        self.pending || self.ym.irq()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.ym_irq == u64::MAX { u64::MAX } else { (self.ym_irq / Z80_CYCLE).max(at) }
    }
}

/// A board's sound.
pub struct Sound {
    processor: Processor,
    board: Board,
    /// Each source's level: the YM2151's, then the MSM6295s', 256 for full.
    levels: [i32; 3],
}

impl Sound {
    /// Sound hardware with a HuC6280 (`huc`) or a Z80, the program `rom`, the MSM6295s' `samples`
    /// and each source's level in MAME's terms (1.0 is full scale).
    #[must_use]
    pub fn new(huc: bool, rom: &[u8], samples: [&[u8]; 2], levels: [f64; 3]) -> Self {
        let mut program = vec![0; 0x10000];
        let len = rom.len().min(program.len());
        program[..len].copy_from_slice(&rom[..len]);
        let mut ym = Ym2151::new();
        ym.set_free_prescaler(true);
        let mut sound = Self {
            processor: if huc {
                Processor::Huc(Box::new(Huc6280::new()))
            } else {
                Processor::Z80(Box::new(Z80::new()))
            },
            board: Board {
                huc,
                rom: program.into_boxed_slice().try_into().expect("64 KiB"),
                ram: super::arm::ram(),
                ym,
                oki: [0, 1].map(|n| Adpcm::new(samples[n], OKI_CLOCK[n])),
                latch: 0,
                pending: false,
                volume: FULL,
                bank_high: false,
                big_samples: samples[1].len() > 0x8_0000,
                now: 0,
                due: YM_SAMPLE,
                ym_irq: u64::MAX,
                render: true,
                ym_out: Vec::with_capacity(4096),
            },
            levels: levels.map(level),
        };
        sound.reset();
        sound
    }

    /// Back to power on.
    pub fn reset(&mut self) {
        let b = &mut self.board;
        b.ram.fill(0);
        b.ym.reset();
        b.oki.iter_mut().for_each(Adpcm::reset);
        (b.latch, b.pending, b.volume, b.bank_high) = (0, false, FULL, false);
        (b.now, b.ym_irq) = (0, u64::MAX);
        b.due = YM_SAMPLE;
        match &mut self.processor {
            Processor::Huc(cpu) => {
                **cpu = Huc6280::new();
                cpu.internal_io = true;
                cpu.reset(b);
            }
            Processor::Z80(cpu) => **cpu = power_on(),
        }
    }

    /// Runs the sound processor up to time `to` (in ticks of [`CRYSTAL`]).
    pub fn run_to(&mut self, to: u64) {
        let b = &mut self.board;
        match &mut self.processor {
            Processor::Huc(cpu) => {
                while b.now < to {
                    // A wait loop is passed only up to the end of a run: stop at the YM2151's
                    // interrupt, and look again soon when a run may start a timer.
                    let end = if b.ym.irq() { to } else { to.min(b.ym_irq) };
                    let master = (end.max(b.now + 1) - b.now).div_ceil(HUC_MASTER).min(2048);
                    cpu.run_budget(b, master as u32);
                }
            }
            Processor::Z80(cpu) => {
                cpu.run(b, to / Z80_CYCLE);
                b.now = b.now.max(cpu.cycles() * Z80_CYCLE);
            }
        }
    }

    /// The main processor writes `val` to the command latch at time `at`.
    pub fn command(&mut self, val: u8, at: u64) {
        self.run_to(at);
        self.board.latch = val;
        self.board.pending = true;
    }

    /// Whether the last command is still unread at time `at`.
    pub fn busy(&mut self, at: u64) -> bool {
        self.run_to(at);
        self.board.pending
    }

    /// The main processor sets the master volume (of [`FULL`]) at time `at`.
    pub fn set_volume(&mut self, volume: u32, at: u64) {
        if volume != self.board.volume {
            self.run_to(at);
            self.board.chips_to(at);
            self.board.volume = volume;
        }
    }

    /// Ends a frame at time `at`: runs up to it and mixes what it made into `mixer`.
    pub fn end_frame(&mut self, at: u64, mixer: &mut AudioMixer) {
        self.run_to(at);
        let b = &mut self.board;
        b.chips_to(at);
        b.plan_ym_irq();
        mixer.mix_resampled_stereo(&b.ym_out, self.levels[0]);
        b.oki[0].mix(mixer, self.levels[1]);
        b.oki[1].mix(mixer, self.levels[2]);
        b.ym_out.clear();
    }

    /// Whether the next frame's samples are made, or only its timers run.
    pub fn set_render(&mut self, render: bool) {
        self.board.render = render;
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        match &mut self.processor {
            Processor::Huc(cpu) => cpu.state(io),
            Processor::Z80(cpu) => cpu.state(io),
        }
        let b = &mut self.board;
        io.bytes(&mut b.ram[..if b.huc { 0x2000 } else { 0x800 }]);
        b.ym.state(io);
        b.oki.iter_mut().for_each(|o| o.state(io));
        b.latch.state(io);
        b.pending.state(io);
        b.volume.state(io);
        b.bank_high.state(io);
        b.now.state(io);
        b.due.state(io);
        if io.loading() {
            b.plan_ym_irq();
        }
    }
}
