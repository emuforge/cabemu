//! Taito's Halley's Comet and Ben Bero Beh.
//!
//! Port of MAME 0.289's `src/mame/taito/halleys.cpp` by Phil Stroffolino and Acho A. Tang
//! (BSD-3-Clause). A 6809 gives orders to a blitter, whose six layers make the picture, and a Z80
//! plays three YM2149s.

mod blitter;
mod roms;

use blitter::Blitter;
use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
pub use roms::ROM_SETS;

use super::common::gfx::{rgb, rgb444};
use super::common::roms::fixed;
use super::common::sound::Psg;
use super::common::{
    Board, Bus6809, Frame, Grid, Lines, Map, On, Side, Side6809, convert, create, region,
};
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory = DriverFactory {
    driver_id: "halleys",
    family_name: "Taito Halley's Comet",
    create: create::<Halley>,
};

/// The 6809's cycles a second, and the Z80's.
const CLOCK: u64 = 1_664_000;
const SOUND_CLOCK: u64 = 3_000_000;
/// The Z80's interrupt: its clock over 81,920.
const BEAT: u64 = 81_920;
/// The lines of a frame, which starts at line 248.
const LINES: u64 = 256;
/// What the picture has where no layer has anything.
const NOTHING: u16 = 0xFFFF;

struct Sound {
    rom: Box<[u8; 0x4000]>,
    ram: Box<[u8; 0x800]>,
    latch: u8,
    psgs: [Psg; 3],
    lines: Lines,
    beat: u64,
}

impl Map for Sound {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0..=0x3FFF => self.rom[usize::from(address)],
            0x4000..=0x47FF => self.ram[usize::from(address & 0x7FF)],
            0x4801 | 0x4803 | 0x4805 => self.psgs[usize::from(address >> 1 & 3)].read(),
            0x5000 => self.latch,
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x4000..=0x47FF => self.ram[usize::from(address & 0x7FF)] = value,
            0x4800..=0x4805 => {
                let p = &mut self.psgs[usize::from(address >> 1 & 3)];
                if address & 1 == 0 { p.address(value) } else { p.write(value, at / 2) }
            }
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

/// What the 6809 reaches.
struct Main {
    halley: bool,
    rom: Box<[u8; 0x1_0000]>,
    /// `$F000..$FF00`, and the registers as they were written.
    ram: Box<[u8; 0xF00]>,
    io: [u8; 0xC0],
    blitter: Blitter,
    ports: [u8; 8],
    firq: bool,
    /// Which of two tables the vectors come from.
    second_table: bool,
    /// Ben Bero Beh's blitter is at work until then, and interrupts that came meanwhile wait.
    busy_until: u64,
    waiting: u8,
    /// Where the last byte of the program came from.
    fetched: u16,
    at: u64,
    sound_cpu: Side,
    sound: Sound,
}

impl Main {
    fn sound_to(&mut self, at: u64) {
        let until = convert(at, CLOCK, SOUND_CLOCK);
        while self.sound.beat <= until {
            let beat = self.sound.beat;
            self.sound_cpu.run("audiocpu", &mut On(&mut self.sound), beat);
            self.sound.lines.once = true;
            self.sound.beat += BEAT;
        }
        self.sound_cpu.run("audiocpu", &mut On(&mut self.sound), until);
    }

    fn register(&mut self, address: u16) -> u8 {
        let p = &self.ports;
        match address as u8 {
            // The program looks for what was hit in a way that is not known.
            0x66 if self.halley && self.fetched == 0xB113 => self.blitter.hits.pop().unwrap_or(0),
            // A test of the RAM goes over the blitter's status.
            0x71 => u8::from(self.halley && self.fetched == 0x8016) * 0x55,
            a @ (0x80..=0x83 | 0x90..=0x93) => p[usize::from(a & 3)],
            0x94 => p[7] >> 5 & 1 | p[0] >> 6 & 2 | p[0] >> 4 & 4,
            a @ 0x95..=0x97 => p[usize::from(a) - 0x91],
            a @ 0xC0..=0xDF => self.blitter.palette[usize::from(a & 31)],
            a @ 0xE0.. => {
                let a = if self.second_table { a ^ 0x10 } else { a };
                self.rom[0xFF00 | usize::from(a)]
            }
            a => self.io[usize::from(a)],
        }
    }

    fn write_register(&mut self, address: u16, value: u8) {
        let a = usize::from(address & 0xFF);
        match a {
            0xC0..=0xDF => self.blitter.palette[a & 31] = value,
            0..=0xBF => self.io[a] = value,
            _ => {}
        }
        match a {
            0x8A => {
                self.sound_to(self.at);
                self.sound.latch = value;
                self.sound.lines.nmi = true;
            }
            0x9C => {
                self.waiting = self.waiting.saturating_sub(1);
                self.firq = false;
            }
            _ => {}
        }
    }

    fn blit(&mut self, address: u16, value: u8) {
        let a = usize::from(address);
        self.blitter.ram[a] = value;
        if a & 15 == 0 {
            let rom = &self.rom;
            self.blitter.draw(a, |at| rom[usize::from(at)]);
        }
        if self.halley {
            return;
        }
        if a & 15 == 0 || a & 15 == 4 && value == 0 {
            self.busy_until = 0;
            self.firq |= self.waiting != 0;
        } else {
            self.busy_until = self.at + 100;
        }
    }
}

impl forge_m6809::Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16) -> u8 {
        let a = usize::from(address);
        match address {
            0x1000..=0xEFFF => self.rom[a],
            0xF000..=0xFEFF => self.ram[a - 0xF000],
            0xFF00.. => self.register(address),
            // Two of the registers say that the blitter is ready.
            _ if a & 11 == 0 => 1,
            _ => self.blitter.ram[a],
        }
    }

    #[inline(always)]
    fn fetch(&mut self, address: u16) -> u8 {
        self.fetched = address;
        self.read(address)
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8) {
        let a = usize::from(address);
        match address {
            0xF000..=0xFEFF => self.ram[a - 0xF000] = value,
            0xFF00.. => self.write_register(address, value),
            0..=0xFFF => self.blit(address, value),
            0x1F00..=0x1FFF => {
                self.rom[a] = value;
                self.blitter.block(a & 0xFF, value);
            }
            _ => {}
        }
    }
}

impl Bus6809 for Main {
    fn irq(&self) -> bool {
        false
    }

    fn firq(&self) -> bool {
        self.firq
    }

    fn clock(&mut self, at: u64) {
        self.at = at;
    }
}

/// The board.
pub struct Halley {
    cpu: Side6809,
    main: Main,
    now: u64,
    picture: Vec<u16>,
}

/// The program ROM with its address and data lines as the processor sees them.
fn decrypt(rom: &[u8]) -> Box<[u8; 0x1_0000]> {
    let rom: Box<[u8; 0x1_0000]> = fixed(rom);
    let pick = |v: usize, order: &[u32]| order.iter().fold(0, |o, b| o << 1 | v >> b & 1);
    let mut out = Box::new([0; 0x1_0000]);
    for (i, d) in out.iter_mut().enumerate() {
        let at = pick(i, &[15, 14, 13, 12, 11, 10, 1, 0, 4, 5, 6, 3, 7, 8, 9, 2]);
        *d = pick(usize::from(rom[at]), &[0, 7, 6, 5, 1, 4, 2, 3]) as u8;
    }
    out
}

impl Halley {
    /// The colour of a dot.
    fn colour(&self, dot: u16) -> [u8; 4] {
        let v = match dot >> 8 {
            0xFF => 0,
            4 => {
                let grey = (dot >> 4 & 15) as u8 * 0x11;
                return rgb(grey, grey, grey);
            }
            5 => dot as u8,
            _ if dot & 0xE0 != 0 => 0,
            _ => self.main.blitter.palette[usize::from(dot & 31)],
        };
        // Two bits of each of the three, and two that all of them share.
        let shared = v >> 6;
        rgb444(v >> 2 & 12 | shared, v & 12 | shared, v << 2 & 12 | shared)
    }

    /// Puts a layer on the picture, moved right and down: the rows wrap round the picture and not the
    /// layer.
    fn scrolled(&mut self, layer: usize, x: u8, y: u8, opaque: bool) {
        let source = &self.main.blitter.layers[layer];
        let (x, y) = (usize::from(x.wrapping_neg()), usize::from(y.wrapping_neg()));
        for (row, line) in self.picture.as_chunks_mut::<256>().0.iter_mut().enumerate() {
            let from = if row + y < 240 { row + y } else { row - 240usize.saturating_sub(y) };
            let source = &source[(from + 8) * 256..][..256];
            for (col, d) in line.iter_mut().enumerate() {
                let v = source[(col + x) & 0xFF];
                if opaque || v != 0 {
                    *d = v;
                }
            }
        }
    }

    /// Puts a layer on the picture as it is, all but what is behind.
    fn fixed(&mut self, layer: usize, back: bool) {
        let source = &self.main.blitter.layers[layer][8 * 256..248 * 256];
        for (d, &v) in self.picture.iter_mut().zip(source) {
            if v != 0 && !(back && v & blitter::BACK != 0) || back && *d == 0 {
                *d = v;
            }
        }
    }
}

impl Board for Halley {
    const PORTS: &'static [&'static str] =
        &["IN0", "IN1", "IN2", "IN3", "DSW1", "DSW2", "DSW3", "DSW4"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let halley = set.desc.shortname != "benberob";
        Ok(Self {
            cpu: Side6809::default(),
            main: Main {
                halley,
                rom: decrypt(region(set, "maincpu")?),
                ram: Box::new([0; 0xF00]),
                io: [0xFF; 0xC0],
                blitter: Blitter::new(region(set, "gfx1")?, halley),
                ports: [0xFF; 8],
                firq: false,
                second_table: false,
                busy_until: 0,
                waiting: 0,
                fetched: 0,
                at: 0,
                sound_cpu: Side::default(),
                sound: Sound {
                    rom: fixed(region(set, "audiocpu")?),
                    ram: Box::new([0; 0x800]),
                    latch: 0,
                    psgs: std::array::from_fn(|_| Psg::ym2149(SOUND_CLOCK / 2)),
                    lines: Lines::default(),
                    beat: BEAT,
                },
            },
            now: 0,
            picture: vec![NOTHING; 256 * 240],
        })
    }

    fn grid(&self) -> Grid {
        Grid { num: 119, den: 2 }
    }

    fn summary(&self) -> &'static str {
        "Taito Halley's Comet (6809 at 1.664 MHz, Z80 at 3 MHz, 3x YM2149)"
    }

    fn reset(&mut self) {
        let m = &mut self.main;
        m.io.fill(0xFF);
        m.blitter.reset();
        m.firq = false;
        m.second_table = false;
        m.busy_until = 0;
        m.waiting = 0;
        m.sound_cpu.cpu.reset();
        m.sound.lines = Lines::default();
        for p in &mut m.sound.psgs {
            p.reset(convert(self.now, CLOCK, SOUND_CLOCK / 2));
        }
        self.cpu.restart(&mut self.main);
    }

    fn frame(&mut self, io: &Frame<'_>) {
        self.main.ports = std::array::from_fn(|i| io.ports[i] as u8);
        if io.index == 0 {
            self.cpu.restart(&mut self.main);
        }
        self.main.blitter.hits.clear();
        for (line, next) in [(0, 56), (56, 112), (112, 168), (168, LINES + 248)] {
            // The frame starts at line 248.
            let end = (next + 8).min(LINES);
            let m = &mut self.main;
            match line {
                0 => {}
                168 => {
                    self.cpu.cpu.set_nmi(true);
                    self.cpu.cpu.set_nmi(false);
                }
                _ if m.halley => {
                    m.second_table = line == 112;
                    m.firq = true;
                }
                _ if m.busy_until > self.now => m.waiting += 1,
                _ => m.firq = true,
            }
            self.now = self.grid().at(CLOCK, io.index, end, LINES);
            self.cpu.run_at("maincpu", &mut self.main, self.now, io.percent);
        }
        self.main.sound_to(self.now);
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        let io = |a: usize| self.main.io[a];
        let (first, second) = ((io(0x9A), io(0x8E)), (io(0xA3), io(0xA2)));
        self.picture.fill(NOTHING);
        if self.main.halley {
            if self.main.blitter.stars {
                self.scrolled(5, first.0, first.1, true);
                self.scrolled(4, second.0, second.1, false);
            }
            self.scrolled(2, second.0, second.1, false);
            self.fixed(1, true);
        } else {
            if io(0xA0) & 0x80 != 0 {
                self.scrolled(2, second.0, second.1, true);
            }
            self.fixed(1, false);
        }
        self.fixed(0, false);
        for (d, &v) in rgba.as_chunks_mut::<4>().0.iter_mut().zip(&self.picture) {
            *d = self.colour(v);
        }
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        for p in &mut self.main.sound.psgs {
            p.run_to(convert(self.now, CLOCK, SOUND_CLOCK / 2));
            p.mix(mixer, 0.15);
        }
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.main.ram[..]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"HALL", 1, |io, _| {
            self.cpu.state(io);
            self.now.state(io);
            let m = &mut self.main;
            io.bytes(&mut m.rom[0x1F00..0x2000]);
            m.ram.state(io);
            m.io.state(io);
            m.blitter.state(io);
            m.firq.state(io);
            m.second_table.state(io);
            m.busy_until.state(io);
            m.waiting.state(io);
            m.fetched.state(io);
            m.sound_cpu.state(io);
            let s = &mut m.sound;
            s.ram.state(io);
            s.latch.state(io);
            for p in &mut s.psgs {
                p.state(io);
            }
            s.lines.state(io);
            s.beat.state(io);
        });
    }
}
