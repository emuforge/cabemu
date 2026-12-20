//! The sound half of Taito's boards of 1983 to 1985: a Z80 at 4 MHz with one or two PSGs, an MSM5232
//! and a DAC, a latch each way to the main processor, and TA7630 volume controls.
//!
//! From MAME 0.289's `src/mame/taito/flstory.cpp` by Nicola Salmoria, `buggychl.cpp` by Ernesto Corvi
//! and Nicola Salmoria, `nycaptor.cpp` by Tomasz Slanina and `src/devices/sound/ta7630.cpp` by Angelo
//! Salese (BSD-3-Clause), and `msisaac.cpp` and `40love.cpp` by Jarek Burczynski (GPL-2.0+).

use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::Bus;

use super::roms::fixed;
use super::sound::{Level, Psg, Tones};
use super::{Side, convert};

/// The Z80's clock; the sound chips have half of it.
const CLOCK: u64 = 4_000_000;

/// The TA7630's 16 steps of volume, the loudest last: 1.5 dB under it, then each step an eighth of a
/// decibel larger.
const VOLUMES: [f32; 16] = [
    0.016_548, 0.024_057, 0.034_475, 0.048_697, 0.067_803, 0.093_057, 0.125_893, 0.167_880,
    0.220_673, 0.285_924, 0.365_174, 0.459_727, 0.570_493, 0.697_831, 0.841_395, 1.000_000,
];

/// What an address of the sound Z80 is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum At {
    Rom,
    Ram,
    /// A PSG's address (even) or data port.
    Psg(usize),
    Tones(u8),
    /// The volume of the MSM5232's groups.
    Volume(Volume),
    Latch,
    /// The flags on a read, the NMI's gate on a write.
    Open,
    Shut,
    Dac,
    Nothing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Volume {
    /// One group, in the high nibble.
    Group(usize),
    /// Both, in the high nibble.
    Both,
    /// The first in the low nibble and the second in the high one.
    Pair,
}

/// Whose map the sound Z80 has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Map {
    /// The FairyLand Story and Forty-Love.
    Fairyland,
    /// Buggy Challenge.
    Buggy,
    /// N.Y. Captor.
    Captor,
    /// Metal Soldier Isaac II.
    Isaac,
}

impl Map {
    #[inline(always)]
    fn at(self, a: u16) -> At {
        match self {
            Self::Fairyland | Self::Captor if a < 0xC000 => At::Rom,
            Self::Fairyland | Self::Captor if a < 0xC800 => At::Ram,
            Self::Buggy | Self::Isaac if a < 0x4000 => At::Rom,
            Self::Buggy | Self::Isaac if (0x4000..0x4800).contains(&a) => At::Ram,
            Self::Fairyland => match a {
                0xC800..=0xC801 => At::Psg(usize::from(a & 1)),
                0xCA00..=0xCA0D => At::Tones(a as u8 & 15),
                0xCC00 => At::Volume(Volume::Group(0)),
                0xCE00 => At::Volume(Volume::Group(1)),
                0xD800 => At::Latch,
                0xDA00 => At::Open,
                0xDC00 => At::Shut,
                0xDE00 => At::Dac,
                _ => At::Nothing,
            },
            Self::Captor => match a {
                0xC800..=0xC803 => At::Psg(usize::from(a & 3)),
                0xC900..=0xC90D => At::Tones(a as u8 & 15),
                0xD000 => At::Latch,
                0xD200 => At::Open,
                0xD400 => At::Shut,
                0xD600 => At::Dac,
                _ => At::Nothing,
            },
            Self::Buggy => match a {
                0x4800..=0x4803 => At::Psg(usize::from(a & 3)),
                0x4810..=0x481D => At::Tones(a as u8 & 15),
                0x4820 => At::Volume(Volume::Both),
                0x5000 => At::Latch,
                0x5001 => At::Open,
                0x5002 => At::Shut,
                _ => At::Nothing,
            },
            Self::Isaac => match a {
                0x8000..=0x8003 => At::Psg(usize::from(a & 3)),
                0x8010..=0x801D => At::Tones(a as u8 & 15),
                0x8020 => At::Volume(Volume::Pair),
                0xC000 => At::Latch,
                0xC001 => At::Open,
                0xC002 => At::Shut,
                _ => At::Nothing,
            },
        }
    }
}

/// A byte on its way, and whether it was read.
#[derive(Clone, Copy, Debug, Default)]
struct Latch {
    value: u8,
    waits: bool,
}

struct Chips {
    map: Map,
    rom: Box<[u8; 0xC000]>,
    ram: Box<[u8; 0x800]>,
    psg: Vec<Psg>,
    tones: Tones,
    dac: Level,
    to_sound: Latch,
    to_main: Latch,
    nmi_open: bool,
    nmi_fell: bool,
    /// The timer's interrupt: its period in cycles as a fraction, and how many have come.
    period: (u64, u64),
    ticks: u64,
    irq: bool,
}

impl Chips {
    fn flags(&self) -> u8 {
        u8::from(!self.to_sound.waits) | u8::from(self.to_main.waits) << 1
    }

    /// The main processor's command. Isaac's NMI comes with each one, and at once or when the gate
    /// opens, and the other boards' with the first that waits.
    fn command(&mut self, value: u8) {
        if self.map == Map::Isaac {
            self.nmi_fell |= self.nmi_open;
            self.to_sound = Latch { value, waits: self.to_sound.waits || !self.nmi_open };
        } else {
            self.nmi_from(|c| c.to_sound = Latch { value, waits: true });
        }
    }

    /// The program opens the NMI's gate.
    fn open(&mut self) {
        self.nmi_from(|c| c.nmi_open = true);
        if self.map == Map::Isaac {
            self.to_sound.waits = false;
        }
    }

    /// A change of what makes the NMI: the latch is full and the gate open.
    fn nmi_from(&mut self, change: impl FnOnce(&mut Self)) {
        let before = self.to_sound.waits && self.nmi_open;
        change(self);
        self.nmi_fell |= !before && self.to_sound.waits && self.nmi_open;
    }

    /// The cycle of the timer's next interrupt.
    fn tick(&self) -> u64 {
        ((self.ticks + 1) * self.period.0).div_ceil(self.period.1)
    }

    fn psg_write(&mut self, port: usize, value: u8, at: u64) {
        let Some(p) = self.psg.get_mut(port / 2) else { return };
        if port & 1 == 0 {
            p.address(value);
            return;
        }
        p.write(value, at / 2);
        // Port A, when it is an output, sets the PSG's own volume.
        if p.latched() == 14 && matches!(self.map, Map::Fairyland | Map::Buggy) {
            p.gain = VOLUMES[usize::from(value >> 4)];
        }
    }
}

impl Bus for Chips {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match self.map.at(address) {
            At::Rom => self.rom[usize::from(address)],
            At::Ram => self.ram[usize::from(address & 0x7FF)],
            At::Latch => {
                self.to_sound.waits &= self.map == Map::Isaac;
                self.to_sound.value
            }
            At::Open => self.flags(),
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        match self.map.at(address) {
            At::Ram => self.ram[usize::from(address & 0x7FF)] = value,
            At::Psg(port) => self.psg_write(port, value, at),
            At::Tones(r) => self.tones.write(r, value, at / 2),
            At::Volume(v) => {
                let high = VOLUMES[usize::from(value >> 4)];
                match v {
                    Volume::Group(g) => self.tones.volume(g, high, at / 2),
                    Volume::Both | Volume::Pair => {
                        let low = VOLUMES[usize::from(value & 15)];
                        self.tones.volume(0, if v == Volume::Both { high } else { low }, at / 2);
                        self.tones.volume(1, high, at / 2);
                    }
                }
            }
            At::Latch => self.to_main = Latch { value, waits: true },
            At::Open => self.open(),
            At::Shut => self.nmi_open = false,
            At::Dac => self.dac.set((i32::from(value) - 128) * 256, at),
            At::Rom | At::Nothing => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, at: u64) -> bool {
        while self.tick() <= at {
            self.ticks += 1;
            self.irq = true;
        }
        self.irq
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.irq { at } else { self.tick() }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq = false;
        0xFF
    }

    fn nmi(&mut self, _at: u64) -> bool {
        std::mem::take(&mut self.nmi_fell)
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.nmi_fell { at } else { u64::MAX }
    }
}

/// The levels of the parts, as shares of full scale: one PSG channel, one MSM5232 output's full scale
/// and the DAC.
#[derive(Clone, Copy, Debug)]
pub struct Levels {
    /// A PSG channel.
    pub psg: f32,
    /// The MSM5232's outputs.
    pub tones: f32,
    /// The DAC.
    pub dac: f32,
}

/// The sound half.
pub struct TaitoSound {
    side: Side,
    chips: Chips,
    /// The main processor's clock.
    main: u64,
    levels: Levels,
}

impl TaitoSound {
    /// The sound half with its program, its PSGs, the MSM5232's capacitors in farads and the timer's
    /// period in cycles as a fraction, beside a processor at `main` Hz.
    #[must_use]
    pub fn new(
        map: Map,
        rom: &[u8],
        psg: Vec<Psg>,
        farads: f32,
        period: (u64, u64),
        main: u64,
        levels: Levels,
    ) -> Self {
        Self {
            side: Side::default(),
            chips: Chips {
                map,
                rom: fixed(rom),
                ram: Box::new([0; 0x800]),
                psg,
                tones: Tones::new(CLOCK as u32 / 2, farads),
                dac: Level::new(CLOCK, 64),
                to_sound: Latch::default(),
                to_main: Latch::default(),
                nmi_open: false,
                nmi_fell: false,
                period,
                ticks: 0,
                irq: false,
            },
            main,
            levels,
        }
    }

    /// Runs it to the main processor's cycle `at`.
    pub fn run_to(&mut self, at: u64) {
        self.side.run("audiocpu", &mut self.chips, convert(at, self.main, CLOCK));
    }

    /// The main processor's command.
    pub fn write(&mut self, value: u8, at: u64) {
        self.run_to(at);
        self.chips.command(value);
    }

    /// The main processor reads the answer.
    pub fn read(&mut self, at: u64) -> u8 {
        self.run_to(at);
        self.chips.to_main.waits = false;
        self.chips.to_main.value
    }

    /// Bit 0: the last command was read; bit 1: an answer waits.
    pub fn flags(&mut self, at: u64) -> u8 {
        self.run_to(at);
        self.chips.flags()
    }

    /// The Z80's reset line.
    pub fn hold(&mut self, on: bool, at: u64) {
        self.run_to(at);
        self.side.hold(on);
    }

    /// The board's reset.
    pub fn reset(&mut self) {
        self.side.hold(true);
        self.side.hold(false);
        let c = &mut self.chips;
        c.to_sound = Latch::default();
        c.to_main = Latch::default();
        (c.nmi_open, c.nmi_fell, c.irq) = (false, false, false);
        c.tones.chip.reset();
    }

    /// Adds the sound up to the main processor's cycle `at`.
    pub fn mix(&mut self, mixer: &mut AudioMixer, at: u64) {
        let at = convert(at, self.main, CLOCK);
        let (c, l) = (&mut self.chips, self.levels);
        for p in &mut c.psg {
            p.run_to(at / 2);
            p.mix(mixer, l.psg);
        }
        c.tones.run_to(at / 2);
        c.tones.mix(mixer, l.tones);
        c.dac.run_to(at);
        c.dac.mix(mixer, l.dac);
    }
}

impl Stateful for TaitoSound {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TSND", 1, |io, _| {
            self.side.state(io);
            let c = &mut self.chips;
            c.ram.state(io);
            for p in &mut c.psg {
                p.state(io);
            }
            c.tones.state(io);
            c.dac.state(io);
            for l in [&mut c.to_sound, &mut c.to_main] {
                l.value.state(io);
                l.waits.state(io);
            }
            c.nmi_open.state(io);
            c.nmi_fell.state(io);
            c.ticks.state(io);
            c.irq.state(io);
        });
    }
}
