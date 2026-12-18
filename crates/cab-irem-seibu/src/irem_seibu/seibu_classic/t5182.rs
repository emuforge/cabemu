//! Toshiba T5182 sound MCU (custom Z80 + internal 8 KiB ROM + 256-byte shared
//! RAM + semaphores + YM2151) used by Seibu Kaihatsu boards (`mustache`,
//! `panicr`, `darkmist`, `metlfrzr`).
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/seibu/t5182.cpp`, `src/mame/seibu/t5182.h` [BSD-3-Clause]).

use cab_rom::{RomEntry, RomFlags, RomRegionDesc};
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{CoinImpulse, bitswap8};

/// Standard BIOS archive name for the Toshiba T5182 internal ROM.
pub const T5182_BIOS_NAME: &str = "t5182";

/// Mixer gain for a board that routes both YM2151 outputs to its mono speaker at 1.0 (MAME
/// `darkmist`, `panicr`): measured against MAME's level, it makes up for `forge-ym2151`'s
/// output scale and the stereo downmix.
pub const T5182_GAIN_ROUTE_FULL: i32 = 2048;
/// Mixer gain for a board that routes them at 0.5 (MAME `mustache`, `metlfrzr`).
pub const T5182_GAIN_ROUTE_HALF: i32 = 1024;

/// Standard `t5182.rom` ROM region descriptor (optional BIOS fallback so games
/// still boot gracefully if the user lacks `t5182.zip`).
pub const T5182_CPU_REGION: RomRegionDesc = RomRegionDesc {
    name: "t5182:cpu",
    total_size: 0x2000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "t5182.rom",
        size: 0x2000,
        crc32: 0xD354_C8FC,
        offset: 0x0000,
        flags: RomFlags::BIOS_OPTIONAL,
    }],
};

/// Descrambles the SEI8608B external ROM data lines used by *Dark Mist*
/// (`D7, D1, D2, D3, D4, D5, D6, D0`).
pub fn descramble_darkmist_t5182_rom(rom: &mut [u8]) {
    for b in rom.iter_mut() {
        *b = bitswap8(*b, 7, 1, 2, 3, 4, 5, 6, 0);
    }
}

/// Toshiba T5182 sound MCU + Yamaha YM2151 subsystem.
#[derive(Clone)]
pub struct T5182 {
    /// Internal NMOS Z80 core.
    pub cpu: Z80Cpu,
    /// Clock rate in Hz (typically `14_318_180 / 4 = 3_579_545`).
    pub clock_hz: u32,
    /// 8 KiB internal program ROM (`0x0000..=0x1FFF`).
    internal_rom: Vec<u8>,
    /// True when a valid non-empty internal ROM was loaded.
    has_internal_rom: bool,
    /// 32 KiB external sound data ROM (`0x8000..=0xFFFF`).
    external_rom: Vec<u8>,
    /// 2 KiB internal RAM (`0x2000..=0x27FF`, mirrored to `0x3FFF`).
    ram: [u8; 0x800],
    /// 256-byte shared RAM (`0x4000..=0x40FF`, mirrored to `0x7FFF`).
    pub shared_ram: [u8; 0x100],
    /// Combined IRQ state bits: bit 0 = YM2151 level, bit 1 = main CPU IRQ, bit 2 = YM2151 latch.
    irq_state: u8,
    /// Shared RAM semaphore acquired by main CPU.
    semaphore_main: bool,
    /// Shared RAM semaphore acquired by T5182.
    semaphore_snd: bool,
    /// Coin input byte read at I/O port `0x30` (active high, bits 0..1).
    coin_byte: u8,
    /// Coin impulse shapers (2-frame impulse matching MAME `t5182.cpp`).
    coin1_impulse: CoinImpulse,
    coin2_impulse: CoinImpulse,
    /// Yamaha YM2151 OPM sound chip.
    pub ym2151: Ym2151,
    /// YM2151 sample accumulator.
    ym_accum: f64,
    /// Per-frame native stereo YM2151 sample buffer.
    ym_buf: Vec<i16>,
}

impl T5182 {
    /// Creates a new Toshiba T5182 + YM2151 subsystem.
    #[must_use]
    pub fn new(clock_hz: u32, internal_rom: Vec<u8>, external_rom: Vec<u8>) -> Self {
        let has_internal_rom = internal_rom.iter().any(|&b| b != 0);
        let mut s = Self {
            cpu: crate::z80::power_on(),
            clock_hz: clock_hz.max(1),
            internal_rom,
            has_internal_rom,
            external_rom,
            ram: [0; 0x800],
            shared_ram: [0; 0x100],
            irq_state: 0,
            semaphore_main: false,
            semaphore_snd: false,
            coin_byte: 0,
            coin1_impulse: CoinImpulse::default(),
            coin2_impulse: CoinImpulse::default(),
            ym2151: Ym2151::new(),
            ym_accum: 0.0,
            ym_buf: Vec::with_capacity(2048),
        };
        s.reset();
        s
    }

    /// Resets the T5182 MCU, shared RAM, semaphores, and YM2151.
    pub fn reset(&mut self) {
        self.cpu.reset();
        self.ram.fill(0);
        self.shared_ram.fill(0);
        self.irq_state = 0;
        self.semaphore_main = false;
        self.semaphore_snd = false;
        self.coin_byte = 0;
        self.coin1_impulse.reset();
        self.coin2_impulse.reset();
        self.ym2151.reset();
        self.ym_accum = 0.0;
        self.ym_buf.clear();
    }

    /// Main CPU read from 256-byte shared RAM.
    #[inline]
    #[must_use]
    pub fn sharedram_r(&self, offset: u8) -> u8 {
        self.shared_ram[usize::from(offset)]
    }

    /// Main CPU write to 256-byte shared RAM.
    #[inline]
    pub fn sharedram_w(&mut self, offset: u8, data: u8) {
        self.shared_ram[usize::from(offset)] = data;
    }

    /// Main CPU triggers sound IRQ on T5182 (`CPU_ASSERT`).
    pub fn sound_irq_w(&mut self) {
        self.irq_state |= 2;
    }

    /// Main CPU reads T5182 semaphore (`1` if T5182 holds shared RAM).
    #[inline]
    #[must_use]
    pub fn semaphore_snd_r(&self) -> u8 {
        if !self.has_internal_rom {
            return 0;
        }
        u8::from(self.semaphore_snd)
    }

    /// Main CPU acquires shared RAM semaphore.
    pub fn semaphore_main_acquire_w(&mut self) {
        self.semaphore_main = true;
    }

    /// Main CPU releases shared RAM semaphore.
    pub fn semaphore_main_release_w(&mut self) {
        self.semaphore_main = false;
    }

    /// Updates coin inputs (2-frame active-high impulse).
    pub fn set_coins(&mut self, coin1: bool, coin2: bool) {
        let c1 = self.coin1_impulse.update(coin1, 2);
        let c2 = self.coin2_impulse.update(coin2, 2);
        self.coin_byte = u8::from(c1) | (u8::from(c2) << 1);
    }

    /// Clears the per-frame stereo sample buffer.
    pub fn begin_frame(&mut self) {
        self.ym_buf.clear();
    }

    /// Advances the T5182 Z80 and YM2151 by `cycles` clocks.
    pub fn step_cycles(&mut self, cycles: u32, render_audio: bool) {
        if cycles == 0 || !self.has_internal_rom {
            return;
        }
        let target = self.cpu.cycles().saturating_add(u64::from(cycles));
        let mut cpu = std::mem::take(&mut self.cpu);
        cpu.run(self, target);
        self.cpu = cpu;

        let ym_rate = f64::from(self.clock_hz) / f64::from(forge_ym2151::CLOCKS_PER_SAMPLE);
        self.ym_accum += (f64::from(cycles) / f64::from(self.clock_hz)) * ym_rate;
        let steps = self.ym_accum as u32;
        self.ym_accum -= f64::from(steps);
        if steps > 0 {
            let prev_irq = self.ym2151.irq();
            if render_audio {
                for _ in 0..steps {
                    let (l, r) = self.ym2151.step_sample();
                    self.ym_buf.push(l);
                    self.ym_buf.push(r);
                }
            } else {
                self.ym2151.step_timers_only(steps);
            }
            let cur_irq = self.ym2151.irq();
            if cur_irq && !prev_irq {
                self.irq_state |= 1 | 4;
            } else if !cur_irq {
                self.irq_state &= !1;
            }
        }
    }

    /// Mixes the current frame's YM2151 stereo audio into `mixer`.
    /// `gain_q8` is [`T5182_GAIN_ROUTE_FULL`] or [`T5182_GAIN_ROUTE_HALF`] as the board routes
    /// the chip.
    pub fn mix_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        if !self.ym_buf.is_empty() {
            mixer.mix_resampled_stereo(&self.ym_buf, gain_q8);
        }
    }
}

impl Z80Bus for T5182 {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x1FFF => self.internal_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x2000..=0x3FFF => self.ram[usize::from(address & 0x07FF)],
            0x4000..=0x7FFF => self.shared_ram[usize::from(address & 0x00FF)],
            0x8000..=0xFFFF => {
                let off = usize::from(address & 0x7FFF);
                self.external_rom.get(off).copied().unwrap_or(0xFF)
            }
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x2000..=0x3FFF => self.ram[usize::from(address & 0x07FF)] = value,
            0x4000..=0x7FFF => self.shared_ram[usize::from(address & 0x00FF)] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x00..=0x01 => self.ym2151.read_port((port & 1) as u8),
            0x20 => u8::from(self.semaphore_main) | (self.irq_state & 2),
            0x30 => self.coin_byte,
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x00..=0x01 => {
                let prev_irq = self.ym2151.irq();
                self.ym2151.write_port((port & 1) as u8, value);
                let cur_irq = self.ym2151.irq();
                if cur_irq && !prev_irq {
                    self.irq_state |= 1 | 4;
                } else if !cur_irq {
                    self.irq_state &= !1;
                }
            }
            0x10 => self.semaphore_snd = true,
            0x11 => self.semaphore_snd = false,
            0x12 => self.irq_state &= !4,
            0x13 => self.irq_state &= !2,
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq_state != 0
    }
}

impl Stateful for T5182 {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.ram.state(io);
        self.shared_ram.state(io);
        self.irq_state.state(io);
        self.semaphore_main.state(io);
        self.semaphore_snd.state(io);
        self.coin_byte.state(io);
        self.coin1_impulse.state(io);
        self.coin2_impulse.state(io);
        self.ym2151.state(io);
        self.ym_accum.state(io);
    }
}
