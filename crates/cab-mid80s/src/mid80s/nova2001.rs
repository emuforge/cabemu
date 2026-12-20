//! UPL's boards of 1983 to 1985: Nova 2001, Ninjakun Majou no Bouken, Penguin-Kun Wars and
//! Raiders5. One or two Z80s at 3 MHz, two AY-3-8910s, one or two tile layers and 64 sprites
//! whose sixteen palettes differ only in their second colour. From `upl/nova2001.cpp` and
//! `nova2001_v.cpp` (MAME 0.289, BSD-3-Clause, Howie Cohen, Frank Palazzolo, Alex Pasadyn, David
//! Haywood, Phil Stroffolino, Uki and Stephane Humbert).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::ninjakd2::unswap;
use super::shared::gfx::{Bitmap, Clip, Draw, Gfx, Layout, Skip, draw_map, steps};
use super::shared::inputs::{Dip, Dips, Inputs, PORTS};
use super::shared::machine::{Board, Frame, Machine};
use super::shared::roms::{name_in, take};
use super::shared::sound::Ay;
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput};

/// The board's identifier.
pub const DRIVER_ID: &str = "upl_nova2001";
/// Both CPUs' clock: 12 MHz / 4.
const CLOCK: u64 = 3_000_000;
/// Frames a second: 60, with VBLANK a hair after the cycle it falls on, as in MAME.
pub const RATE: (u64, u64) = (6_000_000_000_000, 100_000_000_001);
/// The second CPU's interrupts a second, whose source on the board is not known.
const TICKS: u64 = 240;

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "UPL Nova 2001", create };

/// The board's sets.
pub static SETS: &[&RomSetDesc] = &[
    &super::nova2001_roms::NOVA2001,
    &super::nova2001_roms::NINJAKUN,
    &super::nova2001_roms::PKUNWAR,
    &super::nova2001_roms::RAIDERS5,
];

const PORT_TABLE: &str = include_str!("nova2001_ports.tsv");
const TAGS: [&str; 5] = ["IN0", "IN1", "IN2", "DSW1", "DSW2"];
const IN2: usize = 2;
const DSW1: usize = 3;
const DSW2: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Game {
    Nova,
    Ninjakun,
    Penguin,
    Raiders,
}

impl Game {
    const fn two_cpus(self) -> bool {
        matches!(self, Self::Ninjakun | Self::Raiders)
    }

    /// The input that goes low in VBLANK: the port and its bit.
    const fn vblank(self) -> (usize, u8) {
        match self {
            Self::Nova => (IN2, 0x80),
            Self::Ninjakun => (IN2, 0x02),
            Self::Penguin | Self::Raiders => (0, 0x80),
        }
    }

    const fn ay_clock(self) -> u64 {
        match self {
            Self::Nova => 2_000_000,
            Self::Ninjakun => 3_000_000,
            Self::Penguin | Self::Raiders => 1_500_000,
        }
    }

    /// What AY-3-8910 `n`'s port A reads; port B reads the next one.
    const fn ay_port(self, n: usize) -> Option<usize> {
        match (self, n) {
            (Self::Nova, 1) | (Self::Ninjakun, 0) => Some(DSW1),
            (Self::Penguin | Self::Raiders, 0) => Some(0),
            (Self::Penguin | Self::Raiders, 1) => Some(IN2),
            _ => None,
        }
    }

    const fn palette_ram(self) -> bool {
        self.two_cpus()
    }
}

/// What lies at an address behind the ROM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Front(usize),
    Rear(usize),
    Sprites(usize),
    Palette(usize),
    Work(usize),
    /// An AY-3-8910's address and data.
    Address(usize),
    Data(usize),
    Port(usize),
    /// Ninjakun's latch between the CPUs, which is read with the third port.
    Mail,
    ScrollX,
    ScrollY,
    /// The flip-flop that turns the picture, and the bit that does.
    Flip(u8),
    Nothing,
}

const fn place(game: Game, second: bool, address: u16) -> Place {
    let a = address as usize & 0x7FF;
    match game {
        Game::Nova => match address {
            0xA000..=0xA7FF => Place::Front(a),
            0xA800..=0xAFFF => Place::Rear(a),
            0xB000..=0xB7FF => Place::Sprites(a),
            0xB800..=0xBFFF => Place::Flip(0),
            0xC000 | 0xC001 => Place::Data(a),
            0xC002 | 0xC003 => Place::Address(a - 2),
            0xC006 | 0xC007 => Place::Port(a - 6),
            0xC00E => Place::Port(IN2),
            0xE000..=0xE7FF => Place::Work(a),
            _ => Place::Nothing,
        },
        Game::Ninjakun => match address {
            0x8000 | 0x8002 => Place::Address(a >> 1),
            0x8001 | 0x8003 => Place::Data(a >> 1),
            0xA000 | 0xA001 => Place::Port(a),
            0xA002 => Place::Mail,
            0xA003 => Place::Flip(if second { 0 } else { 1 }),
            0xC000..=0xC7FF => Place::Front(a),
            0xC800..=0xCFFF => Place::Rear(a),
            0xD000..=0xD7FF => Place::Sprites(a),
            0xD800..=0xD9FF => Place::Palette(a),
            // Each CPU sees the two halves the other way round.
            0xE000..=0xE7FF => Place::Work(if second { a ^ 0x400 } else { a }),
            _ => Place::Nothing,
        },
        Game::Penguin => match address {
            0x8000..=0x87FF => Place::Sprites(a),
            0x8800..=0x8FFF => Place::Rear(a),
            0xA000 | 0xA002 => Place::Address(a >> 1),
            0xA001 | 0xA003 => Place::Data(a >> 1),
            0xC000..=0xC7FF => Place::Work(a),
            _ => Place::Nothing,
        },
        Game::Raiders if second => match address {
            0x8000 | 0x8002 => Place::Address(a >> 1),
            0x8001 | 0x8003 => Place::Data(a >> 1),
            0xA000..=0xA7FF => Place::Work(a),
            0xE000 => Place::ScrollX,
            0xE001 => Place::ScrollY,
            0xE002 => Place::Flip(1),
            _ => Place::Nothing,
        },
        Game::Raiders => match address {
            0x8000..=0x87FF => Place::Sprites(a),
            0x8800..=0x8FFF => Place::Front(a),
            0x9000..=0x97FF => Place::Rear(a),
            0xA000 => Place::ScrollX,
            0xA001 => Place::ScrollY,
            0xA002 => Place::Flip(1),
            0xC000 | 0xC002 => Place::Address(a >> 1),
            0xC001 | 0xC003 => Place::Data(a >> 1),
            0xD000..=0xD1FF => Place::Palette(a),
            0xE000..=0xE7FF => Place::Work(a),
            _ => Place::Nothing,
        },
    }
}

struct Ram {
    work: Box<[u8; 0x800]>,
    front: Box<[u8; 0x800]>,
    rear: Box<[u8; 0x800]>,
    sprites: Box<[u8; 0x800]>,
    colors: Box<[u8; 0x200]>,
    scroll: [u8; 2],
    flip: bool,
    /// Ninjakun's latch: a bit for each CPU's message to the other.
    mail: u8,
    irq: [bool; 2],
    /// The second CPU's interrupts since power on.
    ticks: u64,
}

forge_state::state_struct!(Ram {
    work,
    front,
    rear,
    sprites,
    colors,
    scroll,
    flip,
    mail,
    irq,
    ticks
});

impl Ram {
    fn new() -> Self {
        Self {
            work: Box::new([0; 0x800]),
            front: Box::new([0; 0x800]),
            rear: Box::new([0; 0x800]),
            sprites: Box::new([0; 0x800]),
            colors: Box::new([0; 0x200]),
            scroll: [0; 2],
            flip: false,
            mail: 0,
            irq: [false; 2],
            ticks: 0,
        }
    }

    /// The later boards add the scroll to the CPU's address of a rear tile too.
    const fn rear_at(&self, game: Game, a: usize) -> usize {
        if !game.two_cpus() {
            return a;
        }
        let moved = a + (self.scroll[0] >> 3) as usize + ((self.scroll[1] >> 3) as usize) * 32;
        moved & 0x3FF | a & 0x400
    }
}

struct Lines<'a> {
    game: Game,
    second: bool,
    rom: &'a [u8],
    /// The ROM from $E000 on Penguin-Kun Wars.
    high: &'a [u8],
    ram: &'a mut Ram,
    ay: &'a mut [Ay; 2],
    palette: &'a mut [[u8; 4]],
    ports: &'a [u8; PORTS],
    frame: Frame,
    /// The cycle VBLANK ends at, and the last one before the next.
    drawing: u64,
    vblank: u64,
    /// The second CPU's next interrupt.
    tick: u64,
}

impl Lines<'_> {
    fn port(&self, n: usize, at: u64) -> u8 {
        let (port, bit) = self.game.vblank();
        let v = self.ports[n];
        if n == port && (at <= self.drawing + 1 || at > self.vblank) {
            v & !bit
        } else {
            v | if n == port { bit } else { 0 }
        }
    }

    #[cold]
    fn read_device(&mut self, place: Place, at: u64) -> u8 {
        match place {
            Place::Port(n) => self.port(n, at),
            Place::Mail => self.port(IN2, at) & !0x0C | self.ram.mail << 2,
            Place::Data(n) => {
                let ay = &mut self.ay[n];
                match (ay.latch & 15, self.game.ay_port(n)) {
                    (r @ (14 | 15), Some(port)) => self.port(port + usize::from(r & 1), at),
                    _ => ay.read(),
                }
            }
            _ => 0,
        }
    }

    #[cold]
    fn write_device(&mut self, place: Place, value: u8, at: u64) {
        match place {
            Place::Address(n) => self.ay[n].latch = value,
            Place::Data(n) => {
                let r = self.ay[n].latch & 15;
                if r >= 14 && self.game.ay_port(n).is_none() {
                    self.ram.scroll[usize::from(r & 1)] = value;
                }
                self.ay[n].write(value, self.frame.on_chip(at, CLOCK, self.game.ay_clock()));
            }
            Place::ScrollX => self.ram.scroll[0] = value,
            Place::ScrollY => self.ram.scroll[1] = value,
            Place::Flip(bit) => self.ram.flip = value & 1 == bit,
            Place::Mail => match (self.second, value) {
                (false, 0x80) => self.ram.mail |= 1,
                (false, 0x40) => self.ram.mail &= !2,
                (true, 0x40) => self.ram.mail |= 2,
                (true, 0x80) => self.ram.mail &= !1,
                _ => {}
            },
            Place::Palette(a) => {
                self.ram.colors[a] = value;
                set_color(self.palette, a, value);
            }
            _ => {}
        }
    }
}

/// Puts a byte of the palette RAM in the palette: the tiles' 512 colours, then the sprites' 256.
fn set_color(palette: &mut [[u8; 4]], a: usize, value: u8) {
    let rgba = color(value);
    palette[a] = rgba;
    if a < 16 {
        // Each sprite palette is the first sixteen colours, its second one its own number's.
        palette[0x200 + a * 16 + 1] = rgba;
        if a != 1 {
            for row in palette[0x200..].as_chunks_mut::<16>().0 {
                row[a] = rgba;
            }
        }
    }
}

/// BBGGRRII: two bits of each colour over two they share.
pub fn color(v: u8) -> [u8; 4] {
    let of = |shift: u8| ((v >> shift & 3) << 2 | v & 3) * 17;
    [of(2), of(4), of(6), 0xFF]
}

impl Bus for Lines<'_> {
    #[inline]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        if let Some(&v) = self.rom.get(usize::from(address)) {
            return v;
        }
        match place(self.game, self.second, address) {
            Place::Work(a) => self.ram.work[a],
            Place::Front(a) => self.ram.front[a],
            Place::Rear(a) => self.ram.rear[self.ram.rear_at(self.game, a)],
            Place::Sprites(a) => self.ram.sprites[a],
            Place::Palette(a) => self.ram.colors[a],
            Place::Nothing if address >= 0xE000 => {
                self.high.get(usize::from(address - 0xE000)).copied().unwrap_or(0)
            }
            place => self.read_device(place, at),
        }
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        if usize::from(address) < self.rom.len() {
            return;
        }
        match place(self.game, self.second, address) {
            Place::Work(a) => self.ram.work[a] = value,
            Place::Front(a) => self.ram.front[a] = value,
            Place::Rear(a) => self.ram.rear[self.ram.rear_at(self.game, a)] = value,
            Place::Sprites(a) => self.ram.sprites[a] = value,
            place => self.write_device(place, value, at),
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        if self.game == Game::Penguin && port & 0xFF == 0 {
            self.ram.flip = value & 1 != 0;
        }
        0
    }

    #[inline]
    fn int(&mut self, at: u64) -> bool {
        if self.second {
            while at >= self.tick {
                self.ram.ticks += 1;
                self.tick = tick(self.ram.ticks, self.frame);
                self.ram.irq[1] = true;
            }
        }
        self.ram.irq[usize::from(self.second)]
    }

    #[inline]
    fn next_interrupt(&mut self, at: u64) -> u64 {
        match (self.ram.irq[usize::from(self.second)], self.second) {
            (true, _) => at,
            (_, true) => self.tick,
            _ => u64::MAX,
        }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.ram.irq[usize::from(self.second)] = false;
        0xFF
    }
}

/// The first cycle that sees the second CPU's interrupt `n + 1` after power on.
const fn tick(n: u64, frame: Frame) -> u64 {
    (n + 1) * (CLOCK * frame.speed / 100) / TICKS - 1
}

struct Nova {
    game: Game,
    rom: Vec<u8>,
    high: Vec<u8>,
    second_rom: Vec<u8>,
    front: Gfx,
    rear: Gfx,
    sprites: Gfx,
    palette: Vec<[u8; 4]>,
    cpu: Cpu,
    second: Cpu,
    ram: Ram,
    ay: [Ay; 2],
}

fn chips(game: Game) -> [Ay; 2] {
    let level = if game == Game::Ninjakun { 0.2 } else { 0.25 };
    std::array::from_fn(|_| Ay::new(game.ay_clock(), level))
}

fn tiles(rom: &[u8]) -> Gfx {
    let (x, y) = (steps(0, 8, 4), steps(0, 8, 32));
    let count = rom.len() / 32;
    let l = Layout { w: 8, h: 8, count, planes: &[0, 1, 2, 3], x: &x, y: &y, step: 256 };
    Gfx::decode(rom, &l)
}

impl Nova {
    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let game = match name_in(set, SETS) {
            "ninjakun" => Game::Ninjakun,
            "pkunwar" => Game::Penguin,
            "raiders5" => Game::Raiders,
            _ => Game::Nova,
        };
        let rom = take(set, "maincpu")?;
        let second_rom = match game {
            Game::Ninjakun => [&take(set, "sub")?, &rom[0x2000..0x8000]].concat(),
            // Both CPUs read the same chip.
            Game::Raiders => rom[0x4000..0x8000].to_vec(),
            _ => Vec::new(),
        };
        // The ROMs hold a tile's two halves 8 KiB apart.
        let sheet = |name: &str| -> Result<Vec<u8>, String> {
            let rom = take(set, name)?;
            Ok(if matches!(game, Game::Penguin | Game::Raiders) { unswap(&rom, 13) } else { rom })
        };
        let first = sheet("gfx1")?;
        let (x, y) = (
            [steps(0, 8, 4), steps(256, 8, 4)].concat(),
            [steps(0, 8, 32), steps(512, 8, 32)].concat(),
        );
        let l = Layout {
            w: 16,
            h: 16,
            count: first.len() / 128,
            planes: &[0, 1, 2, 3],
            x: &x,
            y: &y,
            step: 1024,
        };
        let sprites = Gfx::decode(&first, &l);
        let palette = if game.palette_ram() {
            vec![[0, 0, 0, 0xFF]; 0x300]
        } else {
            let prom = take(set, "proms")?;
            (0..0x200)
                .map(|i| {
                    let pen = if i & 15 == 1 { i >> 4 & 15 } else { i & 15 };
                    color(prom[pen | i >> 4 & 16])
                })
                .collect()
        };
        Ok(Self {
            game,
            high: if game == Game::Penguin { rom[0xE000..].to_vec() } else { Vec::new() },
            rom: rom[..0x8000].to_vec(),
            second_rom,
            rear: match game {
                Game::Nova => tiles(&first[0x4000..]),
                Game::Penguin => tiles(&first),
                _ => tiles(&sheet("gfx2")?),
            },
            front: tiles(&first),
            sprites,
            palette,
            cpu: crate::z80::power_on(),
            second: crate::z80::power_on(),
            ram: Ram::new(),
            ay: chips(game),
        })
    }

    fn draw_rear(&self, bitmap: &mut Bitmap, above: bool) {
        let ram = &self.ram;
        let game = self.game;
        // The layer sits 7 pixels off one way up.
        let off = match (game, ram.flip) {
            (Game::Nova, true) => -7,
            (Game::Ninjakun | Game::Raiders, false) => 7,
            _ => 0,
        };
        let scroll = match game {
            Game::Penguin => (0, 0),
            _ => (i32::from(ram.scroll[0]) - off, i32::from(ram.scroll[1])),
        };
        draw_map(bitmap, &self.rear, bitmap.clip, (32, 32), scroll, |col, row| {
            let i = row * 32 + col;
            let attr = usize::from(ram.rear[i + 0x400]);
            let (more, color) = match game {
                Game::Nova => (0, attr & 15),
                Game::Ninjakun => ((attr & 0xC0) << 2, attr & 15),
                Game::Penguin => ((attr & 7) << 8, attr >> 4),
                Game::Raiders => ((attr & 1) << 8, attr >> 4),
            };
            if above && attr & 8 == 0 {
                return None;
            }
            Some(Draw {
                code: usize::from(ram.rear[i]) | more,
                base: 0x100 | (color as u16) << 4,
                flip_x: false,
                flip_y: false,
                x: 0,
                y: 0,
                skip: if above { Skip::Pen(0) } else { Skip::Nothing },
            })
        });
    }

    /// The front layer's tiles whose priority bit is `priority`, or all of them.
    fn draw_front(&self, bitmap: &mut Bitmap, priority: Option<bool>) {
        let ram = &self.ram;
        draw_map(bitmap, &self.front, bitmap.clip, (32, 32), (0, 0), |col, row| {
            let i = row * 32 + col;
            let attr = usize::from(ram.front[i + 0x400]);
            if priority.is_some_and(|p| p != (attr & 0x10 != 0)) {
                return None;
            }
            let (more, color) = match self.game {
                Game::Ninjakun => ((attr & 0x20) << 3, attr & 15),
                Game::Raiders => (0, attr >> 4),
                _ => (0, attr & 15),
            };
            Some(Draw {
                code: usize::from(ram.front[i]) | more,
                base: (color as u16) << 4,
                flip_x: false,
                flip_y: false,
                x: 0,
                y: 0,
                skip: Skip::Pen(0),
            })
        });
    }

    fn draw_sprites(&self, bitmap: &mut Bitmap) {
        let later = matches!(self.game, Game::Penguin | Game::Raiders);
        let base = if self.game.palette_ram() { 0x200 } else { 0 };
        for &[first, x, y, attr, ..] in self.ram.sprites.as_chunks::<32>().0 {
            let (off, code, color, flip_x, flip_y) = if later {
                let code = usize::from(first >> 2) | usize::from(attr & 7) << 6;
                (attr & 8 != 0, code, attr >> 4, first & 1 != 0, first & 2 != 0)
            } else {
                (attr & 0x80 != 0, usize::from(first), attr & 15, attr & 16 != 0, attr & 32 != 0)
            };
            if off {
                continue;
            }
            let x = i32::from(x) - if later { 0 } else { i32::from(attr & 0x40) << 2 };
            let mut d = Draw {
                code,
                base: base | u16::from(color) << 4,
                flip_x,
                flip_y,
                x,
                y: i32::from(y),
                skip: Skip::Pen(0),
            };
            bitmap.draw(&self.sprites, bitmap.clip, d);
            if later && x > 240 && !self.ram.flip {
                d.x -= 256;
                bitmap.draw(&self.sprites, bitmap.clip, d);
            }
        }
    }
}

impl Board for Nova {
    fn summary(&self) -> String {
        let cpus = if self.game.two_cpus() { "2x Z80" } else { "Z80" };
        format!("UPL: {cpus} at 3 MHz, 2x AY-3-8910")
    }

    fn run(&mut self, frame: Frame, ports: &[u8; PORTS], _pads: &FrameInput) {
        self.ram.irq[0] |= frame.index > 0;
        let (_, end) = frame.cycles(CLOCK);
        // 64 of 256 lines are not drawn.
        let drawing = frame.part(CLOCK, 1, 4);
        let mut lines = Lines {
            game: self.game,
            second: false,
            rom: &self.rom,
            high: &self.high,
            tick: tick(self.ram.ticks, frame),
            ram: &mut self.ram,
            ay: &mut self.ay,
            palette: &mut self.palette,
            ports,
            frame,
            drawing,
            vblank: end,
        };
        if !self.game.two_cpus() {
            crate::trace::run_z80(&mut self.cpu, &mut lines, end);
            return;
        }
        // The CPUs talk through the shared RAM, so the one that is behind always goes on.
        while self.cpu.cycles() < end {
            (lines.second, lines.rom) = (false, &self.rom);
            crate::trace::run_z80(&mut self.cpu, &mut lines, (self.second.cycles() + 1).min(end));
            (lines.second, lines.rom) = (true, &self.second_rom);
            crate::trace::run_z80_as("sub", &mut self.second, &mut lines, self.cpu.cycles());
        }
    }

    fn mix(&mut self, frame: Frame, mixer: &mut AudioMixer) {
        for ay in &mut self.ay {
            ay.finish(frame.chip_end(self.game.ay_clock()), mixer);
        }
    }

    fn draw(&mut self, bitmap: &mut Bitmap) {
        self.draw_rear(bitmap, false);
        match self.game {
            // The schematics put the front layer's tiles without the priority bit behind the
            // sprites, which hides the score at the end of a level; MAME found the same.
            Game::Nova | Game::Raiders => {
                self.draw_sprites(bitmap);
                self.draw_front(bitmap, None);
            }
            Game::Ninjakun => {
                self.draw_front(bitmap, Some(true));
                self.draw_sprites(bitmap);
                self.draw_front(bitmap, Some(false));
            }
            Game::Penguin => {
                self.draw_sprites(bitmap);
                self.draw_rear(bitmap, true);
            }
        }
    }

    fn palette(&self) -> &[[u8; 4]] {
        &self.palette
    }

    fn upside_down(&self) -> bool {
        self.ram.flip
    }

    fn reset(&mut self) {
        self.cpu = crate::z80::power_on();
        self.second = crate::z80::power_on();
        self.ram = Ram::new();
        self.ay = chips(self.game);
        if self.game.palette_ram() {
            self.palette.fill([0, 0, 0, 0xFF]);
        }
    }

    fn set_speed(&mut self, frame: Frame) {
        let now = frame.part(CLOCK, 0, 1);
        self.cpu.set_cycles(now);
        self.second.set_cycles(now);
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.second.state(io);
        self.ram.state(io);
        self.ay.state(io);
        if io.loading() && self.game.palette_ram() {
            // The second colour last: the first one's write fills a column with it.
            for a in 0..0x200 {
                set_color(&mut self.palette, a, self.ram.colors[a]);
            }
        }
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.ram.work[..]
    }
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let name = name_in(set, SETS);
    let (banks, free_play, difficulty) = match name {
        "ninjakun" => (
            [Some(DSW1), Some(DSW2)],
            (Dip { port: DSW2, mask: 0x40 }, 0),
            (Dip { port: DSW1, mask: 0x80 }, [0x80, 0x80, 0x80, 0, 0]),
        ),
        "pkunwar" => (
            [Some(DSW1), None],
            (Dip { port: DSW1, mask: 0x80 }, 0),
            (Dip { port: DSW1, mask: 0x30 }, [0x10, 0x10, 0x30, 0x20, 0x00]),
        ),
        "raiders5" => (
            [Some(IN2), Some(DSW1)],
            (Dip { port: DSW1, mask: 0x40 }, 0),
            (Dip { port: IN2, mask: 0x80 }, [0x80, 0x80, 0x80, 0, 0]),
        ),
        _ => (
            [Some(DSW1), Some(DSW2)],
            (Dip { port: DSW1, mask: 0x80 }, 0),
            (Dip { port: DSW2, mask: 0x03 }, [0x00, 0x00, 0x03, 0x02, 0x01]),
        ),
    };
    let dips = Dips { banks, free_play: Some(free_play), difficulty: Some(difficulty) };
    let inputs = Inputs::new(PORT_TABLE, name, &TAGS, dips)
        .four_way(name == "raiders5")
        // Nova 2001 starts again when a coin stays in its switch for too long or too short.
        .coin_frames(match name {
            "nova2001" => 4,
            "raiders5" => 5,
            _ => 0,
        });
    let bitmap = Bitmap::new(256, 256, Clip { x0: 0, x1: 255, y0: 32, y1: 223 });
    Ok(Box::new(Machine::new(set.desc, Nova::new(set)?, inputs, config, RATE, bitmap, *b"NOVA")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sprite_palette_has_the_first_colours_but_for_its_second_one() {
        let mut palette = vec![[0; 4]; 0x300];
        for a in 0..16 {
            set_color(&mut palette, a, a as u8 * 4);
        }
        for p in 0..16 {
            assert_eq!(palette[0x200 + p * 16 + 5], color(20));
            assert_eq!(palette[0x200 + p * 16 + 1], color(p as u8 * 4));
        }
    }
}
