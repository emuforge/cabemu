//! The sound halves: a Z80 with a YM3812 and an AY-3-8910, and either samples of four bits that the
//! AY's ports start, or a third Z80 that feeds four DACs of four bits.

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::Bus;

use super::{CLOCK, Game};
use crate::eighties::common::roms::fixed;
use crate::eighties::common::sound::{Level, Opl, Psg};
use crate::eighties::common::{Grid, Lines, Map, On, Side, region};

/// The YM3812's clock; the AY-3-8910 has half of it.
const CHIP_CLOCK: u64 = 3_000_000;
/// The nibbles of a sample, 8,000 a second.
const LENGTH: usize = 0x1000;

/// The samples that the AY's ports start.
struct Samples {
    rom: Vec<u8>,
    /// Port B: two numbers of a sample. Port A last: a fall and rise of one of two bits starts one.
    number: u8,
    strobe: u8,
    /// The next nibble and the last.
    playing: (u32, u32),
    /// How many were played, at this many cycles each.
    ticks: u64,
    cycles: u64,
    level: Level,
}

impl Samples {
    fn run_to(&mut self, at: u64) {
        while (self.ticks + 1) * self.cycles <= at {
            self.ticks += 1;
            let (next, end) = &mut self.playing;
            let v = if *next < *end {
                let byte = self.rom.get((*next / 2) as usize).copied().unwrap_or(0x88);
                let nibble = if *next & 1 == 0 { byte & 15 } else { byte >> 4 };
                *next += 1;
                (i32::from(nibble) - 8) * 4096
            } else {
                0
            };
            self.level.set(v, self.ticks * self.cycles);
        }
        self.level.run_to(at);
    }

    fn ports(&mut self, [a, b]: [Option<u8>; 2], at: u64) {
        if let Some(v) = b {
            self.number = v;
        }
        let Some(v) = a else { return };
        let which = match (self.strobe, v) {
            (0xE9, 0xF9) => usize::from(self.number & 15),
            (0xB9, 0xF9) => usize::from(self.number >> 4) + 16,
            _ => usize::MAX,
        };
        self.strobe = v;
        if which < self.rom.len() * 2 / LENGTH {
            self.run_to(at);
            let start = (which * LENGTH) as u32;
            self.playing = (start, start + LENGTH as u32);
        }
    }
}

/// The third Z80.
struct Pcm {
    rom: Vec<u8>,
    latch: u8,
    levels: [Level; 4],
    lines: Lines,
}

impl Map for Pcm {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.rom[usize::from(address)]
    }

    fn write(&mut self, _address: u16, _value: u8, _at: u64) {}

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if port as u8 == 0 { self.latch } else { 0 }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) {
        if let p @ 0..=3 = port as u8 {
            self.levels[usize::from(p)].set((i32::from(value & 15) - 8) * 4096, at);
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

/// What the sound Z80 reaches.
struct Chips {
    rom: Box<[u8; 0xC000]>,
    ram: Box<[u8; 0x800]>,
    latch: u8,
    /// To the main Z80, or to the third.
    answer: u8,
    ym: Opl,
    psg: Psg,
    /// The Z80's cycles for one of the YM3812's.
    ratio: u64,
    /// The interrupt, 240 a second, where it is not the YM3812's.
    beats: u64,
    due: bool,
    samples: Option<Samples>,
    pcm: Option<(Side, Pcm)>,
}

impl Chips {
    fn pcm_to(&mut self, at: u64) {
        if let Some((cpu, pcm)) = &mut self.pcm {
            cpu.run("pcm", &mut On(pcm), at);
        }
    }

    /// The cycle of the next of the 240 interrupts a second.
    fn beat(&self) -> u64 {
        Grid::hz(240).at(CHIP_CLOCK * self.ratio, self.beats + 1, 0, 1)
    }

    fn psg_write(&mut self, value: u8, at: u64) {
        let ports = self.psg.write_ports(value, at / (2 * self.ratio));
        if let Some(s) = &mut self.samples {
            s.ports(ports, at);
        }
    }
}

impl Bus for Chips {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        if self.pcm.is_some() {
            return match address {
                0..=0xBFFF => self.rom[a],
                0xE000..=0xE7FF => self.ram[a & 0x7FF],
                0xF800 => self.latch,
                _ => 0,
            };
        }
        match address {
            0..=0x7FFF => self.rom[a],
            0xA000 | 0xC800 => self.ym.status(at / self.ratio),
            0xA001 => 0xFF,
            0xC000..=0xC7FF => self.ram[a & 0x7FF],
            0xD800 => self.latch,
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        // The later boards have the same at other places.
        let (chips, ram, answer) =
            if self.pcm.is_some() { (0xC000, 0xE000, 0xF000) } else { (0xA000, 0xC000, 0xD000) };
        if address & !3 == chips {
            match address & 3 {
                n @ (0 | 1) => self.ym.write(n as u8, value, at / self.ratio),
                2 => self.psg.address(value),
                _ => self.psg_write(value, at),
            }
        } else if address & !0x7FF == ram {
            self.ram[a & 0x7FF] = value;
        } else if address == answer {
            self.pcm_to(at);
            self.answer = value;
            if let Some((_, pcm)) = &mut self.pcm {
                pcm.latch = value;
            }
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, at: u64) -> bool {
        if self.pcm.is_some() {
            return self.ym.irq(at / self.ratio);
        }
        while self.beat() <= at {
            self.beats += 1;
            self.due = true;
        }
        self.due
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        match (self.pcm.is_some(), self.due) {
            (true, _) if self.ym.chip.irq() => at,
            (true, _) => self.ym.next() * self.ratio,
            (_, true) => at,
            _ => self.beat(),
        }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.due = false;
        0xFF
    }
}

/// The sound half.
pub struct Sound {
    cpu: Side,
    chips: Chips,
    /// The AY-3-8910's share of full scale.
    psg_gain: f32,
}

impl Sound {
    pub fn new(set: &LoadedRomSet, game: Game) -> Result<Self, String> {
        let third = matches!(game, Game::HardHead2 | Game::BrickZone);
        let ratio = if game == Game::HardHead { 1 } else { 2 };
        let clock = CHIP_CLOCK * ratio;
        let pcm = if third {
            let mut rom = region(set, "pcm")?.to_vec();
            rom.resize(0x1_0000, 0xFF);
            let levels = std::array::from_fn(|_| Level::new(clock, 128));
            let pcm = Pcm { rom, latch: 0, levels, lines: Lines::default() };
            Some((Side::default(), pcm))
        } else {
            None
        };
        let samples = if third {
            None
        } else {
            Some(Samples {
                rom: region(set, "samples")?.to_vec(),
                number: 0,
                strobe: 0,
                playing: (0, 0),
                ticks: 0,
                cycles: clock / 8000,
                level: Level::new(clock, 64),
            })
        };
        Ok(Self {
            cpu: Side::default(),
            chips: Chips {
                rom: fixed(region(set, "audiocpu")?),
                ram: Box::new([0; 0x800]),
                latch: 0,
                answer: 0,
                ym: Opl::ym3812(CHIP_CLOCK),
                psg: Psg::ay(CHIP_CLOCK / 2),
                ratio,
                beats: 0,
                due: false,
                samples,
                pcm,
            },
            psg_gain: match game {
                Game::StarFighter => 0.5,
                Game::HardHead | Game::SparkMan => 0.3,
                _ => 0.33,
            },
        })
    }

    /// The sound Z80's cycle at the main Z80's cycle `at`.
    const fn at(&self, at: u64) -> u64 {
        at * self.chips.ratio / (CLOCK / CHIP_CLOCK)
    }

    /// Runs it to the main Z80's cycle `at`.
    pub fn run_to(&mut self, at: u64) {
        let at = self.at(at);
        self.cpu.run("audiocpu", &mut self.chips, at);
        self.chips.pcm_to(at);
    }

    /// The main Z80's command.
    pub fn command(&mut self, value: u8, at: u64) {
        self.run_to(at);
        self.chips.latch = value;
    }

    /// The main Z80 reads the answer.
    pub fn answer(&mut self, at: u64) -> u8 {
        self.run_to(at);
        self.chips.answer
    }

    pub fn reset(&mut self, at: u64) {
        let t = self.at(at);
        self.cpu.cpu.reset();
        let c = &mut self.chips;
        c.due = false;
        c.ym.chip.reset();
        c.psg.reset(t / (2 * c.ratio));
        if let Some((cpu, _)) = &mut c.pcm {
            cpu.cpu.reset();
        }
        if let Some(s) = &mut c.samples {
            s.playing = (0, 0);
        }
    }

    /// Adds the sound up to the main Z80's cycle `at`.
    pub fn mix(&mut self, mixer: &mut AudioMixer, at: u64) {
        let at = self.at(at);
        let c = &mut self.chips;
        c.ym.run_to(at / c.ratio);
        c.ym.mix(mixer, 1.0);
        c.psg.run_to(at / (2 * c.ratio));
        c.psg.mix(mixer, self.psg_gain);
        if let Some(s) = &mut c.samples {
            s.run_to(at);
            s.level.mix(mixer, 0.5);
        }
        if let Some((_, pcm)) = &mut c.pcm {
            for l in &mut pcm.levels {
                l.run_to(at);
                l.mix(mixer, 0.17);
            }
        }
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        let c = &mut self.chips;
        c.ram.state(io);
        c.latch.state(io);
        c.answer.state(io);
        c.ym.state(io);
        c.psg.state(io);
        c.beats.state(io);
        c.due.state(io);
        if let Some(s) = &mut c.samples {
            s.number.state(io);
            s.strobe.state(io);
            s.playing.0.state(io);
            s.playing.1.state(io);
            s.ticks.state(io);
            s.level.state(io);
        }
        if let Some((cpu, pcm)) = &mut c.pcm {
            cpu.state(io);
            pcm.latch.state(io);
            for l in &mut pcm.levels {
                l.state(io);
            }
        }
    }
}
