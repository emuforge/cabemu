//! Century's Convertible Video System: Hunchback, Logger, Dazzler, Gold Bug and Superbike.
//!
//! Port of MAME 0.289's `src/mame/misc/cvs.cpp` by Mike Coates and Couriersud
//! (BSD-3-Clause). An S2650 at 1.8 MHz with characters in ROM and RAM, three 2636s for the objects,
//! eight bullets a line apart, stars, and bits that say what touched what.

mod pvi;
mod roms;
mod sound;
mod tms5100;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_s2650::{Bus, Cpu};
use forge_state::{StateIo, Stateful};
use pvi::{Pvi, SOLID};
pub use roms::ROM_SETS;
use sound::Sound;

use crate::frame::line_end;
use crate::kit::{BLACK, Board, Rgba, Screen, Shell, region, region_in};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "cvs", family_name: "Century CVS", create };

/// The processor's cycles a second, 14.318181 MHz over 8 and 3, and frames a second, which start with the vertical
/// blank of 2.5 ms.
const CLOCK: u64 = 596_591;
const RATE: u64 = 50;
const WIDTH: usize = 240;
const HEIGHT: usize = 248;
/// The first line that is shown.
const TOP: usize = 8;
/// The pen of bullets and stars.
const WHITE: u8 = 7;

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let chips = region(set, "maincpu")?;
    // Each kilobyte of a chip is in another bank.
    let mut rom = Box::new([0; 0x8000]);
    for part in 0..20 {
        let to = part % 4 * 0x2000 + part / 4 * 0x400;
        rom[to..to + 0x400].copy_from_slice(&chips[part * 0x400..][..0x400]);
    }
    let prom = region(set, "proms")?;
    let board = Cvs {
        cpu: Cpu::default(),
        main: Main {
            rom,
            ram: Box::new([0; 0x400]),
            video: Box::new([0; 0x400]),
            colours: Box::new([0; 0x400]),
            bullets: Box::new([0; 0x100]),
            palette: [0; 16],
            characters: Box::new([0xFF; 0x1800]),
            pvis: [const { Pvi::new((-26, -5)) }; 3],
            flag: false,
            bank: 0,
            page: 0,
            scroll: 0,
            effects: 0,
            met: 0,
            ports: [0; 6],
            irq: false,
            blank_end: 0,
            reads: 0,
            guarded: set.desc.canonical_parent() == "superbik",
            sound: Sound::new(
                region_in(set, "audiocpu")?,
                region_in(set, "speechcpu")?,
                region_in(set, "speechdata")?,
            ),
        },
        tiles: region_in(set, "tiles")?,
        pens: std::array::from_fn(|i| {
            let p = prom[(i & 7) << 8 | i >> 3];
            p & 2 | p >> 2 & 1 | p << 2 & 4
        }),
        stars: stars(),
        drift: 0,
        picture: vec![[0; WIDTH]; HEIGHT],
        speed: 100,
    };
    let tags = ["IN0", "IN1", "IN2", "IN3", "DSW2", "DSW3"];
    Shell::boxed(set, config, include_str!("ports.tsv"), &tags, board)
}

/// The sound board's cycle at the game board's.
fn half(at: u64) -> u64 {
    (u128::from(at) * u128::from(sound::CLOCK) / u128::from(CLOCK)) as u64
}

/// A shift register places the stars.
fn stars() -> Vec<(u16, u8)> {
    let mut out = Vec::new();
    let mut s = 0u32;
    for y in 0..=255 {
        for x in 0..480 {
            s = s << 1 | (!(s << 1) >> 17 ^ (s << 1) >> 5) & 1;
            if s & 0x1_00FE == 0xFE && out.len() < 0x800 {
                out.push((x, y));
            }
        }
    }
    out
}

struct Main {
    rom: Box<[u8; 0x8000]>,
    ram: Box<[u8; 0x400]>,
    video: Box<[u8; 0x400]>,
    colours: Box<[u8; 0x400]>,
    bullets: Box<[u8; 0x100]>,
    palette: [u8; 16],
    /// Three planes; the program reaches the second half of each.
    characters: Box<[u8; 0x1800]>,
    pvis: [Pvi; 3],
    /// The processor's flag pin, which chooses what is at 0x1400 to 0x1BFF.
    flag: bool,
    /// From which code characters are in RAM, and the part of it that the program reaches.
    bank: u8,
    page: usize,
    scroll: u8,
    effects: u8,
    met: u8,
    ports: [u8; 6],
    irq: bool,
    /// When the vertical blank ends.
    blank_end: u64,
    /// Superbike's program wants an answer at the second read of sixteen.
    reads: u8,
    guarded: bool,
    sound: Sound,
}

impl Main {
    fn page_read(&mut self, a: usize) -> u8 {
        let low = a & 0xFF;
        match (a >> 8 & 0x1F, self.flag) {
            (0x14, false) => self.bullets[low],
            (0x14, true) => self.palette[low & 15],
            (n @ 0x15..=0x17, false) => self.pvis[0x17 - n].read(low as u16),
            (n @ 0x15..=0x17, true) => {
                self.characters[((0x17 - n) * 0x800) | 0x400 | self.page | low]
            }
            (0x18..=0x1B, false) => self.colours[a & 0x3FF],
            (0x18..=0x1B, true) => self.video[a & 0x3FF],
            _ => self.ram[a & 0x3FF],
        }
    }

    fn page_write(&mut self, a: usize, value: u8) {
        let low = a & 0xFF;
        match (a >> 8 & 0x1F, self.flag) {
            (0x14, false) => self.bullets[low] = value,
            (0x14, true) => self.palette[low & 15] = value,
            (n @ 0x15..=0x17, false) => self.pvis[0x17 - n].write(low as u16, value),
            (n @ 0x15..=0x17, true) => {
                self.characters[((0x17 - n) * 0x800) | 0x400 | self.page | low] = value;
            }
            (0x18..=0x1B, false) => self.colours[a & 0x3FF] = value,
            (0x18..=0x1B, true) => self.video[a & 0x3FF] = value,
            _ => self.ram[a & 0x3FF] = value,
        }
    }
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address & 0x7FFF);
        if a & 0x1FFF < 0x1400 {
            if self.guarded && matches!(a, 0x73F1 | 0x73F2) {
                self.reads = self.reads.wrapping_add(1);
                return if self.reads & 15 == 2 { 0 } else { 0xFF };
            }
            return self.rom[a];
        }
        self.page_read(a)
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address & 0x7FFF);
        if a & 0x1FFF >= 0x1400 {
            self.page_write(a, value);
        }
    }

    fn read_ctrl(&mut self, _at: u64) -> u8 {
        self.met
    }

    fn write_ctrl(&mut self, value: u8, at: u64) {
        self.sound.command(value, half(at));
    }

    fn read_data(&mut self, _at: u64) -> u8 {
        self.met = 0;
        0
    }

    fn write_data(&mut self, value: u8, _at: u64) {
        self.effects = value;
    }

    fn read_ext(&mut self, port: u8, _at: u64) -> u8 {
        self.bank = port >> 4 & 3;
        self.page = usize::from(port) << 2 & 0x300;
        match port & 15 {
            0 => self.ports[0],
            n @ 2..=4 => self.ports[usize::from(n) - 1],
            6 => self.ports[5],
            7 => self.ports[4],
            _ => 0,
        }
    }

    fn write_ext(&mut self, _port: u8, value: u8, _at: u64) {
        self.scroll = 255 - value;
    }

    fn sense(&mut self, at: u64) -> bool {
        at < self.blank_end
    }

    fn set_flag(&mut self, flag: bool, _at: u64) {
        self.flag = flag;
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }

    fn int_vector(&mut self, _at: u64) -> u8 {
        self.irq = false;
        3
    }
}

struct Cvs {
    cpu: Cpu,
    main: Main,
    tiles: Box<[u8; 0x1800]>,
    /// A character's colours, eight for each attribute.
    pens: [u8; 0x800],
    stars: Vec<(u16, u8)>,
    drift: u16,
    /// Colours of the board's sixteen.
    picture: Vec<[u8; WIDTH]>,
    speed: u64,
}

impl Cvs {
    /// Puts the picture together, and notes what touches what.
    fn draw(&mut self) {
        let m = &mut self.main;
        let from_ram = [0xE0, 0xC0, 0x100, 0x80][usize::from(m.bank)];
        let mut objects = [const { [[0_u8; WIDTH]; HEIGHT] }; 3];
        for (p, lines) in m.pvis.iter_mut().zip(&mut objects) {
            p.draw(lines);
        }
        for (n, line) in self.picture.iter_mut().enumerate() {
            let y = n + TOP;
            // The background's dots that count as solid.
            let mut solid = [false; WIDTH];
            for column in 0..WIDTH / 8 {
                let scrolls = (1..6).contains(&(column / 4));
                let row = if scrolls { y.wrapping_sub(usize::from(m.scroll)) & 0xFF } else { y };
                let cell = row / 8 * 32 + column;
                let code = usize::from(m.video[cell]);
                let colour = usize::from(m.colours[cell]);
                let dots = if code < from_ram { &self.tiles } else { &m.characters };
                let [a, b, c] = [0, 0x800, 0x1000].map(|p| dots[p | (code * 8) | row & 7]);
                let hit = match colour {
                    0x80.. => a | b,
                    _ if colour & 3 == 3 => a,
                    _ if colour & 1 == 0 => b,
                    _ => 0,
                };
                for x in 0..8 {
                    let bit = |v: u8| usize::from(v >> (7 - x) & 1);
                    line[column * 8 + x] =
                        self.pens[colour * 8 + (bit(a) << 2 | bit(b) << 1 | bit(c))];
                    solid[column * 8 + x] = bit(hit) != 0;
                }
            }
            let [one, two, three] = [0, 1, 2].map(|p| &objects[p][n]);
            let shot = usize::from(m.bullets[y]);
            if shot != 0 {
                for x in (245 - shot as i32..249 - shot as i32).filter(|x| (0..240).contains(x)) {
                    let x = x as usize;
                    m.met |= if one[x] | two[x] | three[x] != 0 { 8 } else { 0 };
                    m.met |= if solid[x] { 0x80 } else { 0 };
                    line[x] = WHITE;
                }
            }
            for (x, to) in line.iter_mut().enumerate() {
                let dots = [one[x], two[x], three[x]];
                let all = dots[0] | dots[1] | dots[2];
                if all & SOLID != 0 {
                    *to = all;
                    let [a, b, c] = dots.map(|d| d >> 3);
                    m.met |= a & b | (b & c) << 1 | (a & c) << 2;
                    if solid[x] {
                        m.met |= a << 4 | b << 5 | c << 6;
                    }
                }
            }
        }
        if m.effects & 1 != 0 {
            for &(x, y) in &self.stars {
                let x = ((x + self.drift) >> 1) as u8 % 240;
                if y >> 4 & 1 != x >> 5 & 1 && usize::from(y) >= TOP {
                    let to = &mut self.picture[usize::from(y) - TOP][usize::from(x)];
                    if *to == 0 {
                        *to = WHITE;
                    }
                }
            }
        }
    }

    fn run(&mut self, part: u64) {
        let until = line_end(part, CLOCK, RATE * 8, 1);
        if self.speed == 100 {
            self.cpu.run(&mut self.main, until);
            return;
        }
        let now = self.cpu.cycles();
        let end = now + until.saturating_sub(now) * self.speed / 100;
        self.cpu.run(&mut self.main, end);
        self.cpu.set_cycles(until);
    }
}

impl Board for Cvs {
    fn summary(&self) -> String {
        "Century CVS (3x S2650, 3x 2636, TMS5100, DACs)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (RATE, 1)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        self.main.ports.copy_from_slice(ports);
        self.main.irq |= n > 0;
        self.drift = (self.drift + u16::from(n > 0)) % 480;
        self.main.blank_end = line_end(n * 8 + 1, CLOCK, RATE * 8, 1);
        self.run(n * 8 + 8);
        self.draw();
        if let Some(mut s) = screen {
            let colours: [Rgba; 16] = std::array::from_fn(|i| {
                let v = u32::from(!self.main.palette[i]);
                let [r, g, b] = [(v & 3) * 85, ((v >> 2 & 7) * 73) >> 1, ((v >> 5) * 73) >> 1];
                [r as u8, g as u8, b as u8, BLACK[3]]
            });
            for (y, line) in self.picture.iter().enumerate() {
                for (to, &c) in s.row(y).iter_mut().zip(line) {
                    *to = colours[usize::from(c)];
                }
            }
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        let at = half(self.cpu.cycles());
        self.main.sound.run_to(at);
        self.main.sound.mix(mixer, at);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        let m = &mut self.main;
        (m.page, m.bank, m.scroll, m.met, m.effects) = (0, 0, 0, 0, 0);
        m.irq = false;
        m.sound.reset();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CVS ", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, self.drift, m.ram, m.video, m.colours, m.bullets, m.palette);
            state_all!(io, m.characters, m.pvis, m.flag, m.bank, m.page, m.scroll, m.effects);
            state_all!(io, m.met, m.ports, m.irq, m.blank_end, m.reads, m.sound);
            m.bank &= 3;
            m.page &= 0x300;
            self.drift %= 480;
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }
}
