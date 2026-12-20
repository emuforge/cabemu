//! The sound of Fuuki's boards: a Z80 at 6 MHz with a YMF278B and RAM that the 68020 shares (FG-3), or
//! with a YM2203, a YM3812 and an MSM6295 and a latch that interrupts it (FG-2).
//!
//! A port of MAME 0.289's `src/mame/fuuki/fuukifg2.cpp` (BSD-3-Clause, Luca Elia, Paul
//! Priest) and `fuukifg3.cpp` (BSD-3-Clause, Paul Priest, David Haywood, Luca Elia).

use cab_gaelco::gaelco::common::BankedOki;
use cab_sched::AudioMixer;
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;
use forge_z80::{Bus, Cpu};

use super::kit::{Clocked, Opl4};

/// The Z80's clock in Hz.
const CLOCK: u64 = 6_000_000;

/// A board's chips.
enum Chips {
    Fg2 { opn: Box<Clocked<Ym2203>>, opl: Box<Clocked<Opl>>, oki: BankedOki },
    Fg3(Box<Clocked<Opl4>>),
}

struct Parts {
    rom: Vec<u8>,
    ram: Box<[u8; 0x2000]>,
    bank: u8,
    chips: Chips,
    /// FG-3: the RAM that the 68020 sees too.
    shared: [u8; 16],
    /// FG-2: the latch, and the edge of its interrupt.
    latch: u8,
    nmi: bool,
}

impl Parts {
    fn second(&self) -> bool {
        matches!(self.chips, Chips::Fg2 { .. })
    }
}

impl Bus for Parts {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0x5FFF => self.rom[a],
            0x8000.. => {
                // FG-2's window starts behind the fixed part.
                let first = if self.second() { 1 } else { 0 };
                let at = (usize::from(self.bank) + first) << 15 | a & 0x7FFF;
                self.rom[at & (self.rom.len() - 1)]
            }
            0x7FF0.. if !self.second() => self.shared[a & 15],
            _ => self.ram[a & 0x1FFF],
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        match address {
            0x7FF0..=0x7FFF if !self.second() => self.shared[a & 15] = value,
            0x6000..=0x7FFF => self.ram[a & 0x1FFF] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match (&mut self.chips, port & 0xFF) {
            (Chips::Fg2 { .. }, 0x11) => self.latch,
            (Chips::Fg2 { opl, .. }, p @ (0x50 | 0x51)) => opl.read(p as u8 & 1, at),
            (Chips::Fg2 { oki, .. }, 0x60) => {
                oki.run_to(at, CLOCK);
                oki.read()
            }
            (Chips::Fg3(opl), p @ 0x40..=0x45) => opl.read(p as u8 & 7, at),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match (&mut self.chips, port & 0xFF) {
            (Chips::Fg2 { .. }, 0) => {
                if value <= 2 {
                    self.bank = value;
                }
            }
            (Chips::Fg3(_), 0) => self.bank = value & 0x0F,
            (Chips::Fg2 { oki, .. }, 0x20) => {
                oki.run_to(at, CLOCK);
                oki.set_bank(value >> 1 & 3);
            }
            (Chips::Fg2 { opn, .. }, p @ (0x40 | 0x41)) => opn.write(p as u8 & 1, value, at),
            (Chips::Fg2 { opl, .. }, p @ (0x50 | 0x51)) => opl.write(p as u8 & 1, value, at),
            (Chips::Fg2 { oki, .. }, 0x61) => {
                oki.run_to(at, CLOCK);
                oki.write(value);
            }
            (Chips::Fg3(opl), p @ 0x40..=0x45) => opl.write(p as u8 & 7, value, at),
            _ => {}
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        match &mut self.chips {
            Chips::Fg2 { opl, .. } => opl.irq(at),
            Chips::Fg3(opl) => opl.irq(at),
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        match &self.chips {
            Chips::Fg2 { opl, .. } => opl.next_irq(at),
            Chips::Fg3(opl) => opl.next_irq(at),
        }
    }

    fn nmi(&mut self, _at: u64) -> bool {
        std::mem::take(&mut self.nmi)
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.nmi { at } else { u64::MAX }
    }
}

/// The sound board.
pub struct Sound {
    cpu: Cpu,
    parts: Parts,
}

impl Sound {
    fn new(program: &[u8], chips: Chips) -> Self {
        let mut rom = program.to_vec();
        rom.resize(program.len().next_power_of_two().max(0x1_0000), 0);
        let parts = Parts {
            rom,
            ram: Box::new([0; 0x2000]),
            bank: 0,
            chips,
            shared: [0; 16],
            latch: 0,
            nmi: false,
        };
        let mut sound = Self { cpu: cab_board::z80::power_on(), parts };
        sound.reset();
        sound
    }

    /// FG-2's, with its program and the MSM6295's samples.
    #[must_use]
    pub fn fg2(program: &[u8], samples: &[u8]) -> Self {
        // The FM chips' crystal is 28.64 MHz. Levels of the mix in 1/256: 0.15, 0.3 and 0.85.
        const FM: u64 = 3_580_000;
        let opn = Clocked::new(Ym2203::new(), FM, 72, CLOCK, 38);
        let opl = Clocked::new(Opl::ym3812(), FM, 72, CLOCK, 77);
        let oki = BankedOki::new(samples, 0x4_0000);
        Self::new(program, Chips::Fg2 { opn: Box::new(opn), opl: Box::new(opl), oki })
    }

    /// FG-3's, with its program and the YMF278B's samples.
    #[must_use]
    pub fn fg3(program: &[u8], samples: &[u8]) -> Self {
        let opl = Clocked::new(Opl4::new(samples), 33_868_800, 768, CLOCK, 128);
        Self::new(program, Chips::Fg3(Box::new(opl)))
    }

    /// Power on. The board's time goes on.
    pub fn reset(&mut self) {
        let now = self.cpu.cycles();
        self.cpu = cab_board::z80::power_on();
        self.cpu.reset();
        self.cpu.set_cycles(now);
        let p = &mut self.parts;
        p.ram.fill(0);
        (p.bank, p.shared, p.latch, p.nmi) = (0, [0; 16], 0, false);
        match &mut p.chips {
            Chips::Fg2 { opn, opl, oki } => {
                opn.reset(now);
                opl.reset(now);
                oki.reset(now, CLOCK);
            }
            Chips::Fg3(opl) => opl.reset(now),
        }
    }

    /// Runs the Z80 up to the main processor's cycle `cycles` at `clock` Hz.
    #[inline]
    pub fn run_to(&mut self, cycles: u64, clock: u64) {
        let until = (u128::from(cycles) * u128::from(CLOCK) / u128::from(clock)) as u64;
        if self.cpu.cycles() < until {
            let tag = if self.parts.second() { "audiocpu" } else { "soundcpu" };
            crate::trace::run_z80_as(tag, &mut self.cpu, &mut self.parts, until);
        }
    }

    /// FG-2: the 68000 sends a command, which interrupts the Z80.
    pub fn send(&mut self, value: u8) {
        self.parts.latch = value;
        self.parts.nmi = true;
    }

    /// FG-3: a byte of the shared RAM.
    pub fn shared(&mut self, place: usize) -> &mut u8 {
        &mut self.parts.shared[place & 15]
    }

    /// Adds this frame's sound to `mixer`.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        /// The MSM6295's level: 0.85 of full scale for a voice.
        const OKI: i32 = 870;
        let now = self.cpu.cycles();
        match &mut self.parts.chips {
            Chips::Fg2 { opn, opl, oki } => {
                opn.mix(mixer, now);
                opl.mix(mixer, now);
                oki.run_to(now, CLOCK);
                oki.mix(mixer, OKI);
            }
            Chips::Fg3(opl) => opl.mix(mixer, now),
        }
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        let p = &mut self.parts;
        io.bytes(&mut p.ram[..]);
        p.bank.state(io);
        match &mut p.chips {
            Chips::Fg2 { opn, opl, oki } => {
                opn.state(io);
                opl.state(io);
                oki.state(io);
            }
            Chips::Fg3(opl) => opl.state(io),
        }
        p.shared.state(io);
        p.latch.state(io);
        p.nmi.state(io);
    }
}
