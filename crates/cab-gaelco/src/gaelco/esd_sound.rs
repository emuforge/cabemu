//! The sound board of ESD's 68000 games: a Z80 with a YM3812 and an MSM6295, told what to play
//! through a latch that interrupts it until it is read, and paced by 1,920 NMIs a second.
//!
//! A port of MAME 0.289's `src/mame/misc/esd16.cpp` (BSD-3-Clause, Luca Elia, David Haywood).

use cab_sched::AudioMixer;
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::common::BankedOki;

/// Z80 cycles a YM3812 sample: both run on one clock, which the chip divides by 72.
const YM_CYCLES: u64 = 72;
/// NMIs a second.
const NMI_HZ: u64 = 1_920;
/// The levels of the FM chip and the samples, in 1/256: 0.3 and 0.6 of full scale.
const GAINS: (i32, i32) = (77, 614);

struct Parts {
    /// Clock of the Z80 and the YM3812 in Hz; the MSM6295 has a quarter of it.
    clock: u64,
    rom: Vec<u8>,
    ram: [u8; 0x800],
    bank: u8,
    ym: Opl,
    ym_made: u64,
    ym_buf: Vec<i16>,
    oki: BankedOki,
    latch: u8,
    pending: bool,
    /// NMIs so far.
    nmis: u64,
}

impl Parts {
    fn run_ym(&mut self, at: u64) {
        while self.ym_made < at / YM_CYCLES {
            self.ym_made += 1;
            self.ym_buf.push(self.ym.step_sample());
        }
    }

    /// The cycle of NMI `n`, counted from 1.
    fn nmi_at(&self, n: u64) -> u64 {
        (n * self.clock).div_ceil(NMI_HZ)
    }
}

impl Bus for Parts {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0x7FFF => self.rom[a],
            0x8000..=0xBFFF => self.rom[usize::from(self.bank) * 0x4000 + (a & 0x3FFF)],
            0xF800.. => self.ram[a & 0x7FF],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if address >= 0xF800 {
            self.ram[usize::from(address) & 0x7FF] = value;
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match port & 0xFF {
            2 => {
                self.oki.run_to(at, self.clock);
                self.oki.read()
            }
            3 => {
                self.pending = false;
                self.latch
            }
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port & 0xFF {
            p @ (0 | 1) => {
                self.run_ym(at);
                self.ym.write_port(p as u8, value);
            }
            2 => {
                self.oki.run_to(at, self.clock);
                self.oki.write(value);
            }
            5 => self.bank = value & 0x0F,
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.pending { at } else { u64::MAX }
    }

    fn nmi(&mut self, at: u64) -> bool {
        let due = at >= self.nmi_at(self.nmis + 1);
        self.nmis += u64::from(due);
        due
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        self.nmi_at(self.nmis + 1).max(at)
    }
}

/// The sound board.
pub struct EsdSound {
    cpu: Cpu,
    parts: Parts,
}

impl EsdSound {
    /// The board with its program and samples, its Z80 at `clock` Hz.
    #[must_use]
    pub fn new(program: &[u8], samples: &[u8], clock: u64) -> Self {
        let mut rom = program.to_vec();
        rom.resize(0x4_0000, 0);
        let mut sound = Self {
            cpu: cab_board::z80::power_on(),
            parts: Parts {
                clock,
                rom,
                ram: [0; 0x800],
                bank: 0,
                ym: Opl::ym3812(),
                ym_made: 0,
                ym_buf: Vec::with_capacity(1024),
                oki: BankedOki::new(samples, 0).at(clock / 4),
                latch: 0,
                pending: false,
                nmis: 0,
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
        p.bank = 0;
        p.ym.reset();
        p.ym_made = now / YM_CYCLES;
        p.ym_buf.clear();
        p.oki.reset(now, p.clock);
        (p.latch, p.pending) = (0, false);
        p.nmis = now * NMI_HZ / p.clock;
    }

    /// Runs the Z80 up to the 68000's cycle `cycles` at `clock` Hz.
    pub fn run_to(&mut self, cycles: u64, clock: u64) {
        let until = (u128::from(cycles) * u128::from(self.parts.clock) / u128::from(clock)) as u64;
        crate::trace::run_z80_as("audiocpu", &mut self.cpu, &mut self.parts, until);
    }

    /// The 68000 writes the latch; the board has run up to that cycle.
    pub fn send(&mut self, value: u8) {
        self.parts.latch = value;
        self.parts.pending = true;
    }

    /// Adds this frame's sound to `mixer`.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        let now = self.cpu.cycles();
        self.parts.run_ym(now);
        self.parts.oki.run_to(now, self.parts.clock);
        mixer.mix_resampled_mono(&self.parts.ym_buf, GAINS.0);
        self.parts.ym_buf.clear();
        self.parts.oki.mix(mixer, GAINS.1);
    }
}

impl Stateful for EsdSound {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        let p = &mut self.parts;
        io.bytes(&mut p.ram);
        p.bank.state(io);
        p.ym.state(io);
        p.ym_made.state(io);
        p.oki.state(io);
        p.latch.state(io);
        p.pending.state(io);
        p.nmis.state(io);
        if io.loading() {
            p.bank &= 0x0F;
            p.ym_buf.clear();
        }
    }
}
