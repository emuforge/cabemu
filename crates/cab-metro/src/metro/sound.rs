//! The sound side of each board: the uPD78C10 with a YM2413 or YM2151 and an MSM6295, the
//! YMF278B alone, the ES8712 with its MSM6585, the Z80 with a YM2610, and the chips that the
//! main processor drives itself.
//!
//! Ported from MAME 0.289 (`src/mame/metro/metro.cpp`, Luca Elia and David Haywood, and
//! `src/devices/sound/es8712.cpp`, Quench, David Graves and R. Belmont; BSD-3-Clause).
//!
//! Everything here runs behind the main processor and catches up when that looks, so that a
//! frame is a few long runs.

use cab_board::trace;
use cab_capcom::capcom::precps_8bit::common::YM2413_PATCHES;
use cab_sched::AudioMixer;
use forge_msm5205::{ChipVariant, Msm5205};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_upd7810::{Cpu as UpdCpu, Port};
use forge_ym2151::Ym2151;
use forge_ym2413::Opll;
use forge_ym2610::Ym2610;
use forge_ymf278b::{WaveMemory, Ymf278b};
use forge_z80::Cpu as Z80Cpu;

/// Crystal of the YM2413 and YM2151.
const COLOR_HZ: u64 = 3_579_545;

/// One clock counted on another: how many samples of a chip have passed at a cycle.
#[derive(Clone, Copy, Debug)]
struct Rate {
    num: u64,
    den: u64,
}

impl Rate {
    /// Samples of `per` clocks of `hz`, counted on a processor of `cpu_hz`.
    const fn new(hz: u64, per: u64, cpu_hz: u64) -> Self {
        Self { num: hz, den: per * cpu_hz }
    }

    #[inline(always)]
    const fn at(self, cycle: u64) -> u64 {
        (cycle as u128 * self.num as u128 / self.den as u128) as u64
    }

    /// The cycle just before which sample `n` is done, as the frame grid places events.
    const fn when(self, n: u64) -> u64 {
        ((n as u128 * self.den as u128).div_ceil(self.num as u128) as u64).saturating_sub(1)
    }
}

/// An MSM6295 and its ROM.
pub struct Oki {
    chip: Oki6295,
    rom: Box<[u8]>,
    rate: Rate,
    done: u64,
    out: Vec<i16>,
    gain: i32,
}

impl Oki {
    /// A chip on a processor of `cpu_hz`.
    #[must_use]
    pub fn new(rom: Box<[u8]>, hz: u64, pin7: bool, cpu_hz: u64, gain: i32) -> Self {
        let per = if pin7 { 132 } else { 165 };
        Self {
            chip: Oki6295::new(pin7),
            rom,
            rate: Rate::new(hz, per, cpu_hz),
            done: 0,
            out: Vec::with_capacity(1024),
            gain,
        }
    }

    /// Makes the sound up to `at`.
    pub fn run_to(&mut self, at: u64) {
        let to = self.rate.at(at);
        while self.done < to {
            self.out.push(self.chip.step_sample(&self.rom));
            self.done += 1;
        }
    }

    /// Writes a command byte.
    pub fn write(&mut self, val: u8, at: u64) {
        self.run_to(at);
        self.chip.write(val, &self.rom);
    }

    /// Which voices play.
    pub fn read(&mut self, at: u64) -> u8 {
        self.run_to(at);
        self.chip.read_status()
    }

    /// Adds its sound since the last call.
    pub fn mix(&mut self, mixer: &mut AudioMixer, on: bool) {
        if on {
            mixer.mix_resampled_mono(&self.out, self.gain);
        }
        self.out.clear();
    }

    /// Resets the chip.
    pub fn reset(&mut self) {
        self.chip.reset();
    }

    /// Its savestate.
    pub fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.done.state(io);
        if io.loading() {
            self.out.clear();
        }
    }
}

/// A YM2413 on a processor's clock.
pub struct Fm2413 {
    chip: Opll,
    clock: Rate,
    gain: i32,
}

impl Fm2413 {
    /// A chip on a processor of `cpu_hz`.
    #[must_use]
    pub fn new(cpu_hz: u64, gain: i32) -> Self {
        Self { chip: Opll::new(&YM2413_PATCHES), clock: Rate::new(COLOR_HZ, 1, cpu_hz), gain }
    }

    /// Writes its address (`data` false) or its data port.
    pub fn write(&mut self, data: bool, val: u8, at: u64) {
        let at = self.clock.at(at);
        if data { self.chip.write_data(val, at) } else { self.chip.write_address(val, at) }
    }

    /// Adds its sound up to `at` since the last call.
    pub fn mix(&mut self, mixer: &mut AudioMixer, at: u64, on: bool) {
        self.chip.run_to(self.clock.at(at));
        if on {
            mixer.mix_resampled_mono(self.chip.samples(), self.gain);
        }
        self.chip.clear();
    }

    /// The reset pin clears the registers; the chip's clock runs on.
    pub fn reset(&mut self, at: u64) {
        self.chip.clear_registers(self.clock.at(at));
    }

    /// Its savestate.
    pub fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
    }
}

/// A YM2151 on a processor's clock.
pub struct Fm2151 {
    chip: Ym2151,
    rate: Rate,
    done: u64,
    out: Vec<i16>,
    gain: i32,
}

impl Fm2151 {
    /// A chip of `hz` on a processor of `cpu_hz`.
    #[must_use]
    pub fn new(hz: u64, cpu_hz: u64, gain: i32) -> Self {
        Self {
            chip: Ym2151::new(),
            rate: Rate::new(hz, 64, cpu_hz),
            done: 0,
            out: Vec::with_capacity(4096),
            gain,
        }
    }

    /// Makes the sound up to `at`.
    pub fn run_to(&mut self, at: u64) {
        let to = self.rate.at(at);
        while self.done < to {
            let (l, r) = self.chip.step_sample();
            self.out.extend([l, r]);
            self.done += 1;
        }
    }

    /// Writes its address (`data` false) or its data port.
    pub fn write(&mut self, data: bool, val: u8, at: u64) {
        self.run_to(at);
        self.chip.write_port(u8::from(data), val);
    }

    /// Its status.
    pub fn read(&mut self, at: u64) -> u8 {
        self.run_to(at);
        self.chip.read_status()
    }

    /// Whether a timer holds the interrupt line.
    #[must_use]
    pub const fn irq(&self) -> bool {
        self.chip.irq()
    }

    /// The cycle at which a running timer raises the interrupt line next.
    #[must_use]
    pub fn next_irq(&self) -> u64 {
        let c = &self.chip;
        if c.irq() {
            return u64::MAX;
        }
        let a = if c.timer_ctrl & 0x05 == 0x05 {
            u64::from(c.timer_a_counter.max(1))
        } else {
            u64::MAX
        };
        let b = if c.timer_ctrl & 0x0A == 0x0A {
            u64::from(c.timer_b_counter.max(1) - 1) * 16 + 16 - u64::from(c.timer_b_sub)
        } else {
            u64::MAX
        };
        match a.min(b) {
            u64::MAX => u64::MAX,
            n => self.rate.when(self.done + n) + 1,
        }
    }

    /// Adds its sound since the last call.
    pub fn mix(&mut self, mixer: &mut AudioMixer, on: bool) {
        if on {
            mixer.mix_resampled_stereo(&self.out, self.gain);
        }
        self.out.clear();
    }

    /// Resets the chip.
    pub fn reset(&mut self) {
        self.chip.reset();
    }

    /// Its savestate.
    pub fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.done.state(io);
        if io.loading() {
            self.out.clear();
        }
    }
}

/// The FM chip beside the uPD78C10, whose port B strobes it in its own way.
pub enum UpdFm {
    /// YM2413, strobed by PB5.
    Opll(Box<Fm2413>),
    /// YM2151, strobed by PB6; its interrupt is `INT2`.
    Opm(Box<Fm2151>),
}

/// States of the uPD78C10 a second: 12 MHz by three.
const UPD_HZ: u64 = 4_000_000;

/// The uPD78C10's bus: the latches on ports A and B, and the chips.
pub struct UpdBoard {
    rom: Box<[u8]>,
    ram: Box<[u8; 0x800]>,
    bank: usize,
    bank_mask: u8,
    port_a: u8,
    port_b: u8,
    data: u8,
    /// The main processor's byte has not been taken.
    pub busy: bool,
    fm: UpdFm,
    oki: Oki,
}

impl UpdBoard {
    /// Port B's falling edges move bytes between port A and the chips.
    fn strobe(&mut self, val: u8, at: u64) {
        let fell = self.port_b & !val;
        self.port_b = val;
        if fell & 0x80 != 0 {
            self.busy = false;
            return;
        }
        let (a0, write, read) = (val & 2 != 0, val & 4 == 0, val & 8 == 0);
        match &mut self.fm {
            UpdFm::Opll(fm) if fell & 0x20 != 0 => {
                if write {
                    fm.write(a0, self.port_a, at);
                }
                return;
            }
            UpdFm::Opm(fm) if fell & 0x40 != 0 => {
                if write {
                    fm.write(a0, self.port_a, at);
                }
                if read {
                    self.port_a = fm.read(at);
                }
                return;
            }
            _ => {}
        }
        if val & 0x10 == 0 {
            if fell & 4 != 0 {
                self.oki.write(self.port_a, at);
            }
            if fell & 8 != 0 {
                self.port_a = self.oki.read(at);
            }
        }
    }
}

impl forge_upd7810::Bus for UpdBoard {
    #[inline(always)]
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x3FFF => self.rom.get(a).copied().unwrap_or(0xFF),
            0x4000..=0x7FFF => self.rom.get(self.bank + (a & 0x3FFF)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.ram[a & 0x7FF],
            _ => 0xFF,
        }
    }

    #[inline(always)]
    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        if (0x8000..0x8800).contains(&addr) {
            self.ram[usize::from(addr & 0x7FF)] = val;
        }
    }

    fn read_port(&mut self, port: Port, _at: u64) -> u8 {
        if port == Port::A { self.port_a } else { 0xFF }
    }

    fn write_port(&mut self, port: Port, val: u8, at: u64) {
        match port {
            Port::A => self.port_a = val,
            Port::B => self.strobe(val, at),
            Port::C => self.bank = usize::from(val >> 4 & self.bank_mask) * 0x4000,
            _ => {}
        }
    }

    fn serial_in(&mut self, _at: u64) -> bool {
        // The shift register on the board sends the top bit first, as the uPD78C10 takes it.
        let bit = self.data & 0x80 != 0;
        self.data <<= 1;
        bit
    }

    /// The YM2151's timers pull `INT2` down.
    fn next_int2(&mut self, at: u64) -> u64 {
        match &mut self.fm {
            UpdFm::Opll(_) => u64::MAX,
            UpdFm::Opm(fm) => {
                fm.run_to(at);
                fm.next_irq().max(at + 1)
            }
        }
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u16) -> bool {
        addr < 0x8800
    }
}

/// The uPD78C10 board.
pub struct Upd {
    cpu: UpdCpu,
    /// What is on its bus.
    pub board: UpdBoard,
    scale: Rate,
}

/// Runs the uPD78C10, writing `PC VA BC DE HL EA SP PSW cycles` before each instruction while it is
/// traced, as `trace.lua` has MAME do.
fn run_upd(cpu: &mut UpdCpu, board: &mut UpdBoard, until: u64) {
    if !trace::active_for("audiocpu") {
        cpu.run(board, until);
        return;
    }
    use std::fmt::Write as _;
    let mut lines = String::new();
    while cpu.cycles() < until {
        if !cpu.halted() {
            let _ = writeln!(
                lines,
                "{:04X} {:02X}{:02X} {:04X} {:04X} {:04X} {:04X} {:04X} {:02X} {}",
                cpu.pc,
                cpu.r[0],
                cpu.r[1],
                cpu.pair(1),
                cpu.pair(2),
                cpu.pair(3),
                cpu.ea,
                cpu.sp,
                cpu.psw,
                cpu.cycles()
            );
        }
        cpu.step(board);
    }
    trace::write_lines(&lines);
}

/// The YMF278B's ROM, which its memory port cannot write.
struct WaveRom<'a>(&'a [u8]);

impl WaveMemory for WaveRom<'_> {
    #[inline(always)]
    fn read_u8(&self, addr: u32) -> u8 {
        self.0.read_u8(addr)
    }
}

/// The YMF278B, on the main processor's bus.
pub struct Opl4 {
    chip: Box<Ymf278b>,
    rom: Box<[u8]>,
    rate: Rate,
    done: u64,
    out: Vec<i16>,
    gain: i32,
}

impl Opl4 {
    fn run_to(&mut self, at: u64) {
        let to = self.rate.at(at);
        while self.done < to {
            let (l, r) = self.chip.step_sample(&self.rom[..]);
            self.out.extend([l, r]);
            self.done += 1;
        }
    }

    fn next_irq(&self) -> u64 {
        self.chip.samples_to_irq().map_or(u64::MAX, |n| self.rate.when(self.done + n) + 1)
    }
}

/// The ES8712, a counter that feeds the MSM6585 from its ROM, and the MSM6295 beside it.
pub struct Es8712 {
    /// The MSM6295.
    pub oki: Oki,
    msm: Msm5205,
    rom: Box<[u8]>,
    rate: Rate,
    done: u64,
    out: Vec<i16>,
    gain: i32,
    playing: bool,
    low_nibble: bool,
    at: u32,
    start: u32,
    end: u32,
    /// The second half of the ROM.
    bank: bool,
    /// The sample ended: the interrupt line.
    ended: bool,
    gate: bool,
}

/// The bytes that the ES8712 can count.
const ES_BYTES: u32 = 0x10_0000;

impl Es8712 {
    /// One sample: the MSM6585's clock has the counter give the next nibble, which it then takes.
    fn step(&mut self) {
        self.done += 1;
        if self.playing && (self.at >= ES_BYTES || self.at > self.end) {
            self.playing = false;
            self.low_nibble = false;
            self.msm.set_reset(true);
            self.ended = true;
        }
        if !self.playing {
            self.out.push(0);
            return;
        }
        let at = self.at as usize + if self.bank { ES_BYTES as usize } else { 0 };
        let b = self.rom.get(at).copied().unwrap_or(0);
        self.msm.write_data(if self.low_nibble { b & 15 } else { b >> 4 });
        self.at += u32::from(self.low_nibble);
        self.low_nibble = !self.low_nibble;
        self.out.push(self.msm.step_vck());
    }

    fn run_to(&mut self, at: u64) {
        let to = self.rate.at(at);
        while self.done < to {
            self.step();
        }
        self.oki.run_to(at);
    }

    /// The cycle at which the sample ends.
    fn next_irq(&self) -> u64 {
        if !self.playing || !self.gate {
            return u64::MAX;
        }
        let bytes = u64::from((self.end + 1).min(ES_BYTES).saturating_sub(self.at));
        let nibbles = (bytes * 2).saturating_sub(u64::from(self.low_nibble));
        self.rate.when(self.done + nibbles + 1) + 1
    }

    fn write(&mut self, reg: u8, val: u8) {
        match reg {
            0..=5 => {
                let shift = u32::from(reg % 3) * 8;
                let w = if reg < 3 { &mut self.start } else { &mut self.end };
                *w = (*w & !(0xFF << shift) | u32::from(val) << shift) & (ES_BYTES - 1);
            }
            6 if self.start < self.end => {
                if !self.playing {
                    self.playing = true;
                    self.msm.set_reset(false);
                    self.ended = false;
                    self.at = self.start;
                }
            }
            6 => {
                if self.playing {
                    self.playing = false;
                    self.ended = true;
                }
            }
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.playing = false;
        self.msm.set_reset(true);
        self.ended = false;
    }
}

/// The Z80 with its YM2610.
pub struct Z80Board {
    cpu: Z80Cpu,
    bus: Z80BoardBus,
    scale: Rate,
}

struct Z80BoardBus {
    rom: Box<[u8]>,
    ram: Box<[u8; 0x2000]>,
    bank: u8,
    latch: u8,
    ym: Box<Ym2610>,
    mono: bool,
    adpcm: [Box<[u8]>; 2],
    rate: Rate,
    done: u64,
    out: Vec<i16>,
    gain: i32,
}

impl Z80BoardBus {
    fn run_to(&mut self, at: u64) {
        let to = self.rate.at(at);
        while self.done < to {
            let (l, r) = self.ym.step_sample(&self.adpcm[0], &self.adpcm[1]);
            if self.mono {
                self.out.push(((i32::from(l) + i32::from(r)) / 2) as i16);
            } else {
                self.out.extend([l, r]);
            }
            self.done += 1;
        }
    }

    fn next_irq(&self) -> u64 {
        let c = &self.ym;
        if c.irq() {
            return u64::MAX;
        }
        let a = if c.timer_ctrl & 0x05 == 0x05 {
            u64::from(c.timer_a_counter.max(1))
        } else {
            u64::MAX
        };
        let b = if c.timer_ctrl & 0x0A == 0x0A {
            u64::from(c.timer_b_counter.max(1) - 1) * 16 + 16 - u64::from(c.timer_b_sub)
        } else {
            u64::MAX
        };
        match a.min(b) {
            u64::MAX => u64::MAX,
            n => self.rate.when(self.done + n) + 1,
        }
    }
}

impl forge_z80::Bus for Z80BoardBus {
    #[inline(always)]
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x7FFF => self.rom.get(a).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let at = usize::from(self.bank) * 0x4000 + (a & 0x3FFF);
                self.rom.get(at).copied().unwrap_or(0xFF)
            }
            0xE000..=0xFFFF => self.ram[a & 0x1FFF],
            _ => 0xFF,
        }
    }

    #[inline(always)]
    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        if addr >= 0xE000 {
            self.ram[usize::from(addr & 0x1FFF)] = val;
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match port & 0xFF {
            0x40 => self.latch,
            p @ 0x80..=0x83 => {
                self.run_to(at);
                self.ym.read_port((p & 3) as u8)
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, val: u8, at: u64) -> u32 {
        match port & 0xFF {
            0x00 => self.bank = val & 7,
            p @ 0x80..=0x83 => {
                self.run_to(at);
                self.ym.write_port((p & 3) as u8, val);
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        if at >= self.next_irq() {
            self.run_to(at);
        }
        self.ym.irq()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.ym.irq() { at } else { self.next_irq() }
    }
}

/// A board's sound.
pub enum Sound {
    /// uPD78C10, YM2413 or YM2151, MSM6295.
    Upd(Box<Upd>),
    /// YMF278B.
    Opl4(Box<Opl4>),
    /// ES8712 with an MSM6585, MSM6295.
    Es8712(Box<Es8712>),
    /// Z80 and YM2610.
    Z80(Box<Z80Board>),
    /// YM2413 and MSM6295 on the main processor's bus.
    Direct(Box<(Fm2413, Oki, Box<[u8]>)>),
}

/// The ROMs a board's sound has, by MAME's region names.
pub type Region<'a> = &'a dyn Fn(&str) -> Box<[u8]>;

impl Sound {
    /// The uPD78C10 board beside a main processor of `main_hz`; `opm` for the YM2151.
    #[must_use]
    pub fn upd(region: Region, main_hz: u64, opm: bool, oki_pin7: bool) -> Self {
        let (fm, bank_mask, oki_gain) = if opm {
            (UpdFm::Opm(Box::new(Fm2151::new(COLOR_HZ, UPD_HZ, gain(0.80, OPM)))), 7, 0.40)
        } else {
            (UpdFm::Opll(Box::new(Fm2413::new(UPD_HZ, gain(0.90, OPLL)))), 3, 0.10)
        };
        Self::Upd(Box::new(Upd {
            cpu: UpdCpu::new(),
            board: UpdBoard {
                rom: region("audiocpu"),
                ram: Box::new([0; 0x800]),
                bank: 0,
                bank_mask,
                port_a: 0,
                port_b: 0,
                data: 0,
                busy: false,
                fm,
                oki: Oki::new(region("oki"), 1_200_000, oki_pin7, UPD_HZ, gain(oki_gain, OKI)),
            },
            scale: Rate::new(UPD_HZ, 1, main_hz),
        }))
    }

    /// The YMF278B.
    #[must_use]
    pub fn opl4(region: Region, main_hz: u64) -> Self {
        Self::Opl4(Box::new(Opl4 {
            chip: Box::new(Ymf278b::new()),
            rom: region("ymf"),
            rate: Rate::new(33_868_800, 768, main_hz),
            done: 0,
            out: Vec::with_capacity(4096),
            gain: gain(1.0, OPL4),
        }))
    }

    /// The ES8712 board.
    #[must_use]
    pub fn es8712(region: Region, main_hz: u64) -> Self {
        let mut msm = Msm5205::with_variant(ChipVariant::Msm6585);
        msm.set_s1_s2(true, false);
        msm.set_reset(true);
        Self::Es8712(Box::new(Es8712 {
            oki: Oki::new(region("oki"), 1_000_000, true, main_hz, gain(0.50, OKI)),
            msm,
            rom: region("essnd"),
            rate: Rate::new(640_000, 40, main_hz),
            done: 0,
            out: Vec::with_capacity(1024),
            gain: gain(1.0, MSM),
            playing: false,
            low_nibble: false,
            at: 0,
            start: 0,
            end: 0,
            bank: false,
            ended: false,
            gate: false,
        }))
    }

    /// The Z80 board, its Z80 at 8 MHz: Blazing Tornado's in stereo, Grand Striker 2's with both
    /// sides on one speaker (`mono`).
    #[must_use]
    pub fn z80(region: Region, main_hz: u64, mono: bool) -> Self {
        let mut ym = Box::new(Ym2610::new());
        ym.set_adpcm_a_level(489);
        Self::Z80(Box::new(Z80Board {
            cpu: cab_board::z80::power_on(),
            bus: Z80BoardBus {
                rom: region("audiocpu"),
                ram: Box::new([0; 0x2000]),
                bank: 0,
                latch: 0,
                ym,
                mono,
                adpcm: [region("ymsnd:adpcma"), region("ymsnd:adpcmb")],
                rate: Rate::new(8_000_000, 144, 8_000_000),
                done: 0,
                out: Vec::with_capacity(4096),
                gain: if mono { gain(0.25, 1.0) } else { gain(1.0, 1.0) },
            },
            scale: Rate::new(8_000_000, 1, main_hz),
        }))
    }

    /// YM2413 and banked MSM6295 on the main processor's bus (Mouja).
    #[must_use]
    pub fn direct(region: Region, main_hz: u64) -> Self {
        let all = region("oki");
        let mut window = vec![0; 0x4_0000];
        for (w, b) in window.iter_mut().zip(all.iter()) {
            *w = *b;
        }
        window.copy_within(0..0x2_0000, 0x2_0000);
        Self::Direct(Box::new((
            Fm2413::new(main_hz, gain(1.0, OPLL)),
            Oki::new(
                window.into_boxed_slice(),
                16_000_000 / 1024 * 132,
                true,
                main_hz,
                gain(0.25, OKI),
            ),
            all,
        )))
    }

    /// Puts bank `bank` of the sample ROM in the upper half of the MSM6295's window.
    pub fn set_oki_bank(&mut self, bank: usize, at: u64) {
        if let Self::Direct(d) = self {
            let (_, oki, all) = &mut **d;
            oki.run_to(at);
            if let Some(part) = all.get(bank * 0x2_0000..(bank + 1) * 0x2_0000) {
                oki.rom[0x2_0000..].copy_from_slice(part);
            }
        }
    }

    /// Runs everything up to the main processor's cycle `at`.
    pub fn run_to(&mut self, at: u64) {
        match self {
            Self::Upd(u) => {
                let to = u.scale.at(at);
                run_upd(&mut u.cpu, &mut u.board, to);
            }
            Self::Opl4(o) => o.run_to(at),
            Self::Es8712(e) => e.run_to(at),
            Self::Z80(z) => trace::run_z80_as("audiocpu", &mut z.cpu, &mut z.bus, z.scale.at(at)),
            Self::Direct(d) => d.1.run_to(at),
        }
    }

    /// The main processor's byte for the sound processor.
    pub fn command(&mut self, val: u8, at: u64) {
        self.run_to(at);
        match self {
            Self::Upd(u) => {
                u.board.data = val;
                u.board.busy = true;
                u.cpu.nmi();
            }
            Self::Z80(z) => {
                z.bus.latch = val;
                z.cpu.nmi();
            }
            _ => {}
        }
    }

    /// Whether the sound processor has not taken the last byte.
    pub fn busy(&mut self, at: u64) -> bool {
        self.run_to(at);
        matches!(self, Self::Upd(u) if u.board.busy)
    }

    /// A read by the main processor from register `reg` of the chips on its bus.
    pub fn read(&mut self, reg: u8, at: u64) -> u8 {
        self.run_to(at);
        match self {
            Self::Opl4(o) => o.chip.read_port_mem(reg, &o.rom[..]),
            Self::Es8712(e) => e.oki.read(at),
            Self::Direct(d) => d.1.read(at),
            _ => 0xFF,
        }
    }

    /// A write by the main processor to register `reg` of the chips on its bus. The MSM6295 is
    /// register `10`, the ES8712's reset `11`.
    pub fn write(&mut self, reg: u8, val: u8, at: u64) {
        self.run_to(at);
        match self {
            // A voice takes its header from the ROM at once, before the program changes parts of it.
            Self::Opl4(o) => o.chip.write_port_mem(reg, val, &mut WaveRom(&o.rom)),
            Self::Es8712(e) => match reg {
                0x10 => e.oki.write(val, at),
                0x11 => e.reset(),
                _ => e.write(reg, val),
            },
            Self::Direct(d) => match reg {
                0x10 => d.1.write(val, at),
                _ => d.0.write(reg & 1 != 0, val, at),
            },
            _ => {}
        }
    }

    /// Varia Metal's control register: the ES8712's interrupt gate and ROM half.
    pub fn es_control(&mut self, val: u8, at: u64) {
        self.run_to(at);
        if let Self::Es8712(e) = self {
            e.gate = val & 0x40 != 0;
            e.bank = val & 0x10 != 0;
        }
    }

    /// Whether the sound hardware holds its interrupt line to the main processor.
    #[must_use]
    pub fn irq(&self) -> bool {
        match self {
            Self::Opl4(o) => o.chip.irq(),
            Self::Es8712(e) => e.ended && e.gate,
            _ => false,
        }
    }

    /// The main processor's cycle at which [`Sound::irq`] next changes by itself.
    #[must_use]
    pub fn next_irq(&self) -> u64 {
        match self {
            Self::Opl4(o) => o.next_irq(),
            Self::Es8712(e) if !e.ended => e.next_irq(),
            _ => u64::MAX,
        }
    }

    /// Adds the sound made since the last call; `at` is the main processor's cycle.
    pub fn mix(&mut self, mixer: &mut AudioMixer, at: u64, on: bool) {
        self.run_to(at);
        match self {
            Self::Upd(u) => {
                let now = u.scale.at(at);
                u.board.oki.run_to(now);
                match &mut u.board.fm {
                    UpdFm::Opll(fm) => fm.mix(mixer, now, on),
                    UpdFm::Opm(fm) => {
                        fm.run_to(now);
                        fm.mix(mixer, on);
                    }
                }
                u.board.oki.mix(mixer, on);
            }
            Self::Opl4(o) => {
                if on {
                    mixer.mix_resampled_stereo(&o.out, o.gain);
                }
                o.out.clear();
            }
            Self::Es8712(e) => {
                if on {
                    mixer.mix_resampled_mono(&e.out, e.gain);
                }
                e.out.clear();
                e.oki.mix(mixer, on);
            }
            Self::Z80(z) => {
                z.bus.run_to(z.scale.at(at));
                if on {
                    if z.bus.mono {
                        mixer.mix_resampled_mono(&z.bus.out, z.bus.gain * 2);
                    } else {
                        mixer.mix_resampled_stereo(&z.bus.out, z.bus.gain);
                    }
                }
                z.bus.out.clear();
            }
            Self::Direct(d) => {
                d.0.mix(mixer, at, on);
                d.1.mix(mixer, on);
            }
        }
    }

    /// Resets the processor and chips.
    pub fn reset(&mut self, at: u64) {
        match self {
            Self::Upd(u) => {
                u.cpu.reset();
                let b = &mut u.board;
                (b.bank, b.port_a, b.port_b, b.data, b.busy) = (0, 0, 0, 0, false);
                b.oki.reset();
                match &mut b.fm {
                    UpdFm::Opll(fm) => fm.reset(u.scale.at(at)),
                    UpdFm::Opm(fm) => fm.reset(),
                }
            }
            Self::Opl4(o) => o.chip.reset(),
            Self::Es8712(e) => {
                e.reset();
                e.oki.reset();
                (e.bank, e.gate) = (false, false);
            }
            Self::Z80(z) => {
                z.cpu.reset();
                z.bus.ym.reset();
                z.bus.bank = 0;
            }
            Self::Direct(d) => {
                d.0.reset(at);
                d.1.reset();
            }
        }
    }

    /// The savestate. `bank` is the MSM6295's bank of a board that has one.
    pub fn state(&mut self, io: &mut StateIo, bank: usize) {
        match self {
            Self::Upd(u) => io.section(*b"MTSU", 1, |io, _| {
                u.cpu.state(io);
                let b = &mut u.board;
                io.bytes(&mut b.ram[..]);
                b.bank.state(io);
                b.port_a.state(io);
                b.port_b.state(io);
                b.data.state(io);
                b.busy.state(io);
                match &mut b.fm {
                    UpdFm::Opll(fm) => fm.state(io),
                    UpdFm::Opm(fm) => fm.state(io),
                }
                b.oki.state(io);
            }),
            Self::Opl4(o) => io.section(*b"MTSO", 1, |io, _| {
                o.chip.state(io);
                o.done.state(io);
                if io.loading() {
                    o.out.clear();
                }
            }),
            Self::Es8712(e) => io.section(*b"MTSE", 1, |io, _| {
                e.oki.state(io);
                e.msm.state(io);
                for v in [&mut e.at, &mut e.start, &mut e.end] {
                    v.state(io);
                }
                for v in [&mut e.playing, &mut e.low_nibble, &mut e.bank, &mut e.ended, &mut e.gate]
                {
                    v.state(io);
                }
                e.done.state(io);
                if io.loading() {
                    e.out.clear();
                }
            }),
            Self::Z80(z) => io.section(*b"MTSZ", 1, |io, _| {
                z.cpu.state(io);
                let b = &mut z.bus;
                io.bytes(&mut b.ram[..]);
                b.bank.state(io);
                b.latch.state(io);
                b.ym.state(io);
                b.done.state(io);
                if io.loading() {
                    b.bank &= 7;
                    b.out.clear();
                }
            }),
            Self::Direct(_) => {
                io.section(*b"MTSD", 1, |io, _| {
                    if let Self::Direct(d) = self {
                        d.0.state(io);
                        d.1.state(io);
                    }
                });
                if io.loading() {
                    self.set_oki_bank(bank, 0);
                }
            }
        }
    }
}

/// How loud forge's chips are for a MAME route of 1, as both play the same music.
pub(super) const OPLL: f64 = 4.88;
/// See [`OPLL`].
pub(super) const OPM: f64 = 7.5;
/// See [`OPLL`].
pub(super) const OKI: f64 = 4.0;
/// See [`OPLL`].
const OPL4: f64 = 2.03;
/// See [`OPLL`].
const MSM: f64 = 0.5;

/// The mixer's gain, with 8 fraction bits, for a MAME route of `of` to a chip of `level`.
pub(super) const fn gain(of: f64, level: f64) -> i32 {
    (of * level * 256.0) as i32
}
