//! Big Karnak's sound board: a 68B09E at 2 MHz with a YM3812 at 4 MHz and an MSM6295 at 1 MHz,
//! told what to play through a latch that raises its fast interrupt until it is read.
//!
//! A port of MAME 0.289's `src/mame/gaelco/gaelco.cpp` (BSD-3-Clause, Manuel Abadia).

use cab_sched::AudioMixer;
use forge_m6809::{Bus, Cpu};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};

use super::common::{BankedOki, OKI_GAIN};

/// The 6809's clock in Hz.
const CLOCK: u64 = 2_000_000;
/// 6809 cycles a YM3812 sample: 72 clocks at 4 MHz.
const YM_CYCLES: u64 = 36;

/// What the 6809 is connected to.
struct Parts {
    rom: Vec<u8>,
    ram: [u8; 0x800],
    ym: Opl,
    ym_made: u64,
    ym_buf: Vec<i16>,
    oki: BankedOki,
    latch: u8,
    pending: bool,
    /// The 6809's cycle count.
    now: u64,
}

impl Parts {
    fn run_ym(&mut self) {
        let due = self.now / YM_CYCLES;
        while self.ym_made < due {
            self.ym_made += 1;
            self.ym_buf.push(self.ym.step_sample());
        }
    }

    #[cold]
    fn read_chip(&mut self, addr: u16) -> u8 {
        match addr {
            0x0800 | 0x0801 => {
                self.oki.run_to(self.now, CLOCK);
                self.oki.read()
            }
            0x0A00 | 0x0A01 => {
                self.run_ym();
                self.ym.read_status()
            }
            0x0B00 => {
                self.pending = false;
                self.latch
            }
            _ => 0,
        }
    }
}

impl Bus for Parts {
    #[inline(always)]
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0C00.. => self.rom[usize::from(addr)],
            0..=0x07FF => self.ram[usize::from(addr)],
            _ => self.read_chip(addr),
        }
    }

    #[inline(always)]
    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0..=0x07FF => self.ram[usize::from(addr)] = val,
            0x0800 | 0x0801 => {
                self.oki.run_to(self.now, CLOCK);
                self.oki.write(val);
            }
            0x0A00 | 0x0A01 => {
                self.run_ym();
                self.ym.write_port(addr as u8 & 1, val);
            }
            _ => {}
        }
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u16) -> bool {
        !(0x0800..0x0C00).contains(&addr)
    }
}

/// The sound board.
pub struct KarnakSound {
    cpu: Cpu,
    parts: Parts,
}

impl KarnakSound {
    /// The board with its program and its samples.
    #[must_use]
    pub fn new(program: &[u8], samples: &[u8]) -> Self {
        let mut rom = program.to_vec();
        rom.resize(0x1_0000, 0);
        let mut sound = Self {
            cpu: Cpu::new(),
            parts: Parts {
                rom,
                ram: [0; 0x800],
                ym: Opl::ym3812(),
                ym_made: 0,
                ym_buf: Vec::with_capacity(1024),
                oki: BankedOki::new(samples, 0),
                latch: 0,
                pending: false,
                now: 0,
            },
        };
        sound.reset(0);
        sound
    }

    /// Power on at the 6809's cycle `now`.
    pub fn reset(&mut self, now: u64) {
        let p = &mut self.parts;
        p.ram.fill(0);
        p.ym.reset();
        p.ym_made = now / YM_CYCLES;
        p.ym_buf.clear();
        p.oki.reset(now, CLOCK);
        (p.latch, p.pending, p.now) = (0, false, now);
        self.cpu = Cpu::new();
        self.cpu.reset(&mut self.parts);
    }

    /// Runs the 6809 up to the 68000's cycle `cycles` at `clock` Hz.
    pub fn run_to(&mut self, cycles: u64, clock: u64) {
        let until = cycles * CLOCK / clock;
        while self.parts.now < until {
            self.cpu.set_firq(self.parts.pending);
            let from = self.cpu.pc;
            self.parts.now += u64::from(self.cpu.step(&mut self.parts));
            if self.cpu.branched_back(from) && self.parts.now < until {
                let left = (until - self.parts.now).min(u64::from(u32::MAX)) as u32;
                self.parts.now += u64::from(self.cpu.pass_wait(&mut self.parts, left));
            }
        }
    }

    /// The 68000 writes the latch; the board has run up to that cycle.
    pub fn send(&mut self, val: u8) {
        self.parts.latch = val;
        self.parts.pending = true;
    }

    /// Adds this frame's sound to `mixer`.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        self.parts.run_ym();
        self.parts.oki.run_to(self.parts.now, CLOCK);
        mixer.mix_resampled_mono(&self.parts.ym_buf, 256);
        self.parts.ym_buf.clear();
        self.parts.oki.mix(mixer, OKI_GAIN);
    }
}

impl Stateful for KarnakSound {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        let p = &mut self.parts;
        io.bytes(&mut p.ram);
        p.ym.state(io);
        p.ym_made.state(io);
        p.oki.state(io);
        p.latch.state(io);
        p.pending.state(io);
        p.now.state(io);
        if io.loading() {
            p.ym_buf.clear();
        }
    }
}
