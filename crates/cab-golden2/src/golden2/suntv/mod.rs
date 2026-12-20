//! Sun Electronics' boards with two Z80s: Markham, Strength & Skill and Ikki.
//!
//! Port of MAME 0.289's `src/mame/sunelectronics/markham.cpp` and `ikki.cpp` by Uki (BSD-3-Clause).
//! Two Z80s at 4 MHz share a RAM: one runs the game, the other places the sprites or plays two
//! SN76489s. 30x28 characters of eight colours that scroll in parts, and sprites of 16x16 or 16x32.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_sn76489::{DIVIDER, Kind as Maker, Psg};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};
pub use roms::ROM_SETS;

use crate::kit::canvas::{Canvas, Piece};
use crate::kit::gfx::decode;
use crate::kit::{Board, Rgba, Screen, Shell, region, region_in, run_z80};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "ikki", family_name: "Sun Electronics Markham", create };

const CLOCK: u64 = 4_000_000;
/// Cycles in a line of 320 dots, and in a frame, which starts with line 240.
const LINE: u64 = 256;
const FRAME: u64 = LINE * 262;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Markham,
    Skill,
    Ikki,
}

/// A sound chip with its own clock.
struct Sn {
    chip: Psg,
    clock: u64,
    out: Stream,
}

impl Sn {
    fn new(clock: u64) -> Self {
        let out = Stream::new(clock / DIVIDER, DEFAULT_SAMPLE_RATE);
        Self { chip: Psg::new(Maker::Ti), clock, out }
    }

    /// Runs to the processors' cycle `at`.
    fn run_to(&mut self, at: u64) -> u64 {
        let at = at * self.clock / CLOCK;
        self.chip.run_to(at);
        self.out.push(self.chip.samples().iter().step_by(2).copied());
        self.chip.clear();
        at
    }

    fn write(&mut self, value: u8, at: u64) {
        let at = self.run_to(at);
        self.chip.write(value, at);
    }
}

struct Second {
    rom: Box<[u8; 0x10000]>,
    shared: Box<[u8; 0x800]>,
    sprites: Box<[u8; 0x800]>,
    kind: Kind,
    irq: bool,
    /// Half frames, each of which interrupts it but in Markham.
    halves: u64,
    chips: [Sn; 2],
}

impl Bus for Second {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match a {
            0..0x6000 => self.rom[a],
            0x8000..0x8800 if self.kind == Kind::Markham => self.shared[a & 0x7FF],
            0xC000..0xC800 if self.kind != Kind::Markham => self.sprites[a & 0x7FF],
            0xC800..0xD000 if self.kind != Kind::Markham => self.shared[a & 0x7FF],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match (a, self.kind == Kind::Markham) {
            (0x8000..0x8800, true) | (0xC800..0xD000, false) => self.shared[a & 0x7FF] = value,
            (0xC000..=0xC001, true) => self.chips[a & 1].write(value, at),
            (0xC000..0xC800, false) => self.sprites[a & 0x7FF] = value,
            (0xD801..=0xD802, false) => self.chips[a - 0xD801].write(value, at),
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, at: u64) -> bool {
        while self.kind != Kind::Markham && self.halves * (FRAME / 2) <= at {
            self.halves += 1;
            self.irq = true;
        }
        self.irq
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        if self.kind == Kind::Markham { u64::MAX } else { self.halves * (FRAME / 2) }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq = false;
        0xFF
    }
}

struct Main {
    rom: Box<[u8; 0x10000]>,
    ram: Box<[u8; 0x800]>,
    video: Box<[u8; 0x800]>,
    ports: [u8; 5],
    scroll: [u8; 2],
    control: u8,
    irq: bool,
    /// The interrupt is the one in the middle of the picture.
    middle: bool,
    second_cpu: Cpu,
    second: Second,
}

impl Main {
    fn second_to(&mut self, at: u64) {
        run_z80("subcpu", &mut self.second_cpu, &mut self.second, at, 100);
    }

    fn port(&self, a: usize) -> u8 {
        let [p1, p2, system, one, two] = self.ports;
        let source = u8::from(self.middle);
        let list = match self.second.kind {
            Kind::Markham => [two, one, p1, p2, 0, system],
            Kind::Skill => [source, one, two, system, p1, p2],
            Kind::Ikki => [source << 1, one, two, system, p1, p2],
        };
        list.get(a & 0xF).copied().unwrap_or(0)
    }
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match (a, self.second.kind) {
            (0..0x6000, _) | (0x6000..0xA000, Kind::Skill | Kind::Ikki) => self.rom[a],
            (0xC000..0xC800, _) => self.ram[a & 0x7FF],
            (0xC800..0xD000, Kind::Markham) => self.second.sprites[a & 0x7FF],
            (0xC800..0xD000, _) | (0xD800..0xE000, Kind::Markham) => {
                self.second_to(at);
                self.second.shared[a & 0x7FF]
            }
            (0xD000..0xD800, _) => self.video[a & 0x7FF],
            (0xD800..0xD810, Kind::Skill) | (0xE000..0xE010, Kind::Markham | Kind::Ikki) => {
                self.port(a)
            }
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match (a, self.second.kind) {
            (0xC000..0xC800, _) => self.ram[a & 0x7FF] = value,
            (0xC800..0xD000, Kind::Markham) => self.second.sprites[a & 0x7FF] = value,
            (0xC800..0xD000, _) | (0xD800..0xE000, Kind::Markham) => {
                self.second_to(at);
                self.second.shared[a & 0x7FF] = value;
            }
            (0xD000..0xD800, _) => self.video[a & 0x7FF] = value,
            (0xE00C..=0xE00D, Kind::Markham)
            | (0xD80A..=0xD80B, Kind::Skill)
            | (0xE00A..=0xE00B, Kind::Ikki) => self.scroll[a & 1] = value,
            (0xE00E, Kind::Markham) | (0xD808, Kind::Skill) | (0xE008, Kind::Ikki) => {
                self.control = value;
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq = false;
        0xFF
    }
}

struct Sun {
    cpu: Cpu,
    main: Main,
    characters: Vec<[u8; 64]>,
    small: Vec<[u8; 256]>,
    tall: Vec<[u8; 512]>,
    /// The colours, one more for a hole in Ikki's sprites, and the one of each pen.
    colours: Vec<Rgba>,
    pens: Vec<u16>,
    /// How Ikki's columns and Strength & Skill's rows move.
    moves: Vec<u8>,
    speed: u64,
}

/// No colour: what is behind shows.
const HOLE: u16 = 0x100;

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let kind = match set.desc.canonical_parent() {
        "markham" => Kind::Markham,
        "strnskil" => Kind::Skill,
        _ => Kind::Ikki,
    };
    let ikki = kind == Kind::Ikki;
    let mut rom: Box<[u8; 0x10000]> = region_in(set, "maincpu")?;
    if kind != Kind::Markham {
        // The first chip has the first 8 KiB and the last.
        rom.copy_within(0xC000..0xE000, 0);
        rom.copy_within(0xE000.., 0x8000);
    }
    let tiles = region(set, if ikki { "tiles" } else { "gfx2" })?;
    let sprites = region(set, if ikki { "sprites" } else { "gfx1" })?;
    let third = |rom: &[u8], backwards: bool| {
        let n = rom.len() / 3 * 8;
        if backwards { [2 * n, n, 0] } else { [0, n, 2 * n] }
    };
    let wide: Vec<usize> = (0..8).rev().chain((128..136).rev()).collect();
    let rows = |from: usize, n: usize| (from..from + n).map(|y| y * 8);
    let (small, tall) = if ikki {
        let wide = &wide;
        let down: Vec<usize> = rows(0, 16).chain(rows(32, 16)).collect();
        (Vec::new(), decode(sprites, 256, &third(sprites, false), wide, &down, 512))
    } else {
        let down: Vec<usize> = rows(0, 16).collect();
        (decode(sprites, 256, &third(sprites, true), &wide, &down, 256), Vec::new())
    };
    let proms = region(set, "proms")?;
    let pen = |i: usize| match u16::from(proms[0x300 + i]) {
        v if ikki && i < 0x200 => {
            let v = v ^ 0xFF;
            if i & 7 == 7 && v == 0 { HOLE } else { v }
        }
        v => v,
    };
    let moves = match kind {
        Kind::Markham => Vec::new(),
        Kind::Skill => region(set, "scroll_prom")?.to_vec(),
        Kind::Ikki => region(set, "videoattr_proms")?.to_vec(),
    };
    let chips = if kind == Kind::Markham { [CLOCK, CLOCK] } else { [CLOCK / 2, CLOCK] };
    let board = Sun {
        cpu: crate::z80::power_on(),
        main: Main {
            rom,
            ram: Box::new([0; 0x800]),
            video: Box::new([0; 0x800]),
            ports: [0; 5],
            scroll: [0; 2],
            control: 0,
            irq: false,
            middle: false,
            second_cpu: crate::z80::power_on(),
            second: Second {
                rom: region_in(set, if ikki { "sub" } else { "subcpu" })?,
                shared: Box::new([0; 0x800]),
                sprites: Box::new([0; 0x800]),
                kind,
                irq: false,
                halves: 1,
                chips: chips.map(Sn::new),
            },
        },
        characters: decode(
            tiles,
            tiles.len() / 24,
            &third(tiles, false),
            &(0..8).rev().collect::<Vec<_>>(),
            &rows(0, 8).collect::<Vec<_>>(),
            64,
        ),
        small,
        tall,
        colours: (0..0x100)
            .map(|i| {
                let [r, g, b] = [0, 0x100, 0x200].map(|p| (proms[p + i] & 15) * 17);
                [r, g, b, 255]
            })
            .chain([[0, 0, 0, 255]])
            .collect(),
        pens: (0..0x400).map(pen).collect(),
        moves,
        speed: 100,
    };
    let tags = ["P1", "P2", "SYSTEM", "DSW1", "DSW2"];
    Shell::boxed(set, config, include_str!("ports.tsv"), &tags, board)
}

impl Sun {
    /// The character in column `x` and row `y`.
    fn character(&self, x: usize, y: usize) -> Piece<'_> {
        let [look, code] = [0, 1].map(|n| self.main.video[(x * 32 + y) * 2 + n]);
        let many = if self.main.second.kind == Kind::Ikki { 0xE0 } else { 0x60 };
        let code = usize::from(code) | usize::from(look & many) << 3;
        Piece {
            dots: &self.characters[code % self.characters.len()],
            width: 8,
            pens: 0x200 | u16::from(look & 0x1F | (look & 0x80) >> 2) << 3,
            turned: (false, false),
        }
    }

    /// Ikki: columns that move together, and columns that cover the sprites.
    fn columns(&self, c: &mut Canvas, over: bool, flip: bool) {
        let [down, across] = self.main.scroll.map(i32::from);
        for x in 0..32 {
            let way = self.moves[x];
            if over && !matches!(way, 0 | 0xD) {
                continue;
            }
            for y in 0..32 {
                let (mut to_x, mut to_y) = (x as i32 * 8, y as i32 * 8);
                if way == 2 {
                    to_x -= across;
                    to_x += if to_x < 0 { 8 * 22 } else { 0 };
                    to_y = (to_y + !down) & 0xFF;
                }
                let mut p = self.character(x, y);
                if flip {
                    (to_x, to_y, p.turned) = (248 - to_x, 248 - to_y, (true, true));
                }
                c.sprite(&p, (to_x, to_y), |_| false);
            }
        }
    }

    /// The other games: rows that scroll.
    fn rows(&self, c: &mut Canvas, flip: bool) {
        let m = &self.main;
        for y in 0..32 {
            let by = match (m.second.kind, y) {
                (Kind::Markham, 0..4) => 0,
                (Kind::Markham, 4..16) => i32::from(m.scroll[0]),
                (Kind::Markham, _) => i32::from(m.scroll[1]),
                _ => match self.moves[usize::from(m.control >> 5) * 32 + y] {
                    2 => i32::from(m.scroll[1]) + 1,
                    4 => i32::from(m.scroll[0]) + 1,
                    _ => 0,
                },
            };
            for x in 0..32 {
                let at = (x as i32 * 8 - by, y as i32 * 8);
                c.tile(&self.character(x, y), at, (flip, flip), |_| false);
            }
        }
    }

    /// Draws the sprites with their colours, where the characters' are pens.
    fn sprites(&self, c: &mut Canvas, flip: bool) {
        let m = &self.main;
        let ikki = m.second.kind == Kind::Ikki;
        let list = if ikki { &m.second.sprites[..] } else { &m.second.sprites[0x60..0x100] };
        for s in list.as_chunks::<4>().0 {
            let [y, code, look, x] = s.map(i32::from);
            let wrap =
                |v: i32, last: i32| if v & 0xFF > last { v & 0xFF | !0xFF } else { v & 0xFF };
            let (dots, at): (&[u8], _) = if ikki {
                let code = look as usize & 0x80 | code as usize >> 1;
                let (x, y) = if flip { (240 - x, y) } else { (x, 224 - y) };
                (&self.tall[code], (wrap(x, 248), wrap(y, 240)))
            } else {
                let (x, y) = if flip { (240 - x, y) } else { (x - 2, 240 - y) };
                (&self.small[code as usize], (wrap(x, 248), y))
            };
            let pens = (look as u16 & 0x3F) << 3;
            let p = Piece { dots, width: 16, pens, turned: (flip, flip) };
            c.sprite(&p, at, |dot| self.pens[usize::from(pens + u16::from(dot))] == 0);
        }
    }

    fn draw(&self, screen: &mut Screen<'_>) {
        let m = &self.main;
        let flip = match m.second.kind {
            Kind::Markham => m.control & 1 != 0,
            Kind::Skill => m.control & 8 != 0,
            Kind::Ikki => m.control & 4 != 0,
        };
        let mut c = Canvas::new(0);
        if m.second.kind == Kind::Ikki {
            self.columns(&mut c, false, flip);
            // A sprite's hole opens the sprites under it, too.
            let hole = (0..0x200).rev().find(|&i| self.pens[i] == HOLE).unwrap_or(0);
            let mut s = Canvas::new(hole as u16);
            self.sprites(&mut s, flip);
            c.lay(&s, |pen| self.pens[usize::from(pen)] == HOLE);
            self.columns(&mut c, true, flip);
        } else {
            self.rows(&mut c, flip);
            self.sprites(&mut c, flip);
        }
        c.show_with(screen, 8, 16, 224, |pen| {
            self.colours[usize::from(self.pens[usize::from(pen)])]
        });
    }
}

impl Board for Sun {
    fn summary(&self) -> String {
        "Sun Electronics Markham (2x Z80 at 4 MHz, 2x SN76489A)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (CLOCK, FRAME)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        let m = &mut self.main;
        m.ports.copy_from_slice(ports);
        let start = n * FRAME;
        if n > 0 {
            m.second_to(start);
            (m.irq, m.middle) = (true, false);
            m.second.irq |= m.second.kind == Kind::Markham;
        }
        let middle = match m.second.kind {
            Kind::Markham => None,
            Kind::Skill => Some(131),
            Kind::Ikki => Some(142),
        };
        if let Some(line) = middle {
            run_z80("maincpu", &mut self.cpu, m, start + line * LINE, self.speed);
            (m.irq, m.middle) = (true, true);
        }
        let end = start + FRAME;
        run_z80("maincpu", &mut self.cpu, m, end, self.speed);
        m.second_to(end);
        for chip in &mut m.second.chips {
            chip.run_to(end);
        }
        if let Some(mut s) = screen {
            self.draw(&mut s);
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        let gains = if self.main.second.kind == Kind::Ikki { [0.75, 0.75] } else { [0.2, 1.0] };
        for (chip, gain) in self.main.second.chips.iter_mut().zip(gains) {
            mixer.mix_stream(&mut chip.out, (gain * 65_536.0) as i32);
        }
    }

    fn reset(&mut self) {
        let m = &mut self.main;
        self.cpu.reset();
        m.second_cpu.reset();
        (m.irq, m.second.irq, m.control) = (false, false, 0);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SUNT", 1, |io, _| {
            let m = &mut self.main;
            let s = &mut m.second;
            state_all!(io, self.cpu, m.ram, m.video, m.ports, m.scroll, m.control, m.irq, m.middle);
            state_all!(io, m.second_cpu, s.shared, s.sprites, s.irq, s.halves);
            for chip in &mut s.chips {
                state_all!(io, chip.chip, chip.out);
            }
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }
}
