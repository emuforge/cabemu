//! Taito's N.Y. Captor.
//!
//! Port of MAME 0.289's `src/mame/taito/nycaptor.cpp` by Tomasz Slanina (BSD-3-Clause). Two Z80s at
//! 4 MHz share the picture's RAM and 8 KiB more, a 68705 guards the coins and a third Z80 plays. The
//! picture is one layer of tiles whose dots are split into front and back ones, and objects that go
//! between them in an order that the program chooses.

mod roms;

use cab_board::gun;
use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::Cpu;
pub use roms::ROM_SETS;

use super::common::gfx::{ALL, Clip, Layout, Picture, Sheet, Tile, rgb444, steps};
use super::common::mcu::Taito68705;
use super::common::roms::fixed;
use super::common::sound::Psg;
use super::common::taito_sound::{self, Levels, TaitoSound};
use super::common::{Board, Frame, Grid, Lines, Map, On, Side, create, region};
use crate::ControlHint;
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory = DriverFactory {
    driver_id: "nycaptor",
    family_name: "Taito N.Y. Captor",
    create: create::<Captor>,
};

const CLOCK: u64 = 4_000_000;
const VIEW: Clip = Clip { x0: 0, x1: 256, y0: 16, y1: 240 };
/// The turns of the two Z80s in a frame.
const TURNS: u64 = 256;

struct Shared {
    map: Box<[u8; 0x800]>,
    objects: [u8; 0xA0],
    scroll: [u8; 0x20],
    palette: Box<[u8; 0x400]>,
    control: u8,
    ram: Box<[u8; 0x2000]>,
    bank: u8,
    stop_sub: bool,
    ports: [u8; 5],
    /// Where the gun points, as the second Z80 reads it.
    aim: [u8; 2],
    mcu: Taito68705,
    sound: TaitoSound,
}

impl Shared {
    /// A byte of the palette: `$DD00` has the low halves of 256 colours, `$DE00` the high ones.
    fn colour(&self, address: u16) -> usize {
        let a = usize::from(address) - 0xDD00;
        a & 0xFF | (a & 0x100) << 1 | usize::from(self.control >> 5 & 1) << 8
    }
}

/// One of the two Z80s' view.
struct View<'a> {
    rom: &'a [u8],
    shared: &'a mut Shared,
    lines: &'a mut Lines,
    main: bool,
}

impl Map for View<'_> {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        let s = &mut *self.shared;
        match address {
            0..=0x7FFF => self.rom[a],
            0x8000..=0xBFFF if self.main => {
                self.rom[0x1_0000 + usize::from(s.bank >> 3 & 1) * 0x4000 + (a & 0x3FFF)]
            }
            0xC000..=0xC7FF => s.map[a & 0x7FF],
            0xE000.. => s.ram[a & 0x1FFF],
            0xD000 if self.main => s.mcu.read(at),
            0xD002 if self.main => s.bank,
            0xD400 if self.main => s.sound.read(at),
            0xD800..=0xD804 => s.ports[a & 7],
            0xD805 if self.main => u8::from(s.mcu.flags(at).1) << 1,
            0xD806 if self.main => s.sound.flags(at) ^ 1,
            0xD807 if self.main => u8::from(!s.mcu.flags(at).0),
            0xDC00..=0xDC9F => s.objects[a & 0xFF],
            0xDCA0..=0xDCBF => s.scroll[a & 0x1F],
            0xDD00..=0xDEFF => s.palette[s.colour(address)],
            0xDF00..=0xDF01 if !self.main => s.aim[a & 1],
            0xDF02 if !self.main => 1,
            0xDF03 => s.control,
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        let s = &mut *self.shared;
        match address {
            0xC000..=0xC7FF => s.map[a & 0x7FF] = value,
            0xE000.. => s.ram[a & 0x1FFF] = value,
            0xD000 if self.main => s.mcu.write(value, at),
            0xD001 if self.main => s.stop_sub = value != 0,
            0xD002 if self.main => s.bank = value,
            0xD400 if self.main => s.sound.write(value, at),
            0xD403 if self.main => s.sound.hold(value & 1 != 0, at),
            0xDC00..=0xDC9F => s.objects[a & 0xFF] = value,
            0xDCA0..=0xDCBF => s.scroll[a & 0x1F] = value,
            0xDD00..=0xDEFF => {
                let at = s.colour(address);
                s.palette[at] = value;
            }
            0xDF03 if self.main => s.control = value,
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        self.lines
    }
}

/// The board.
pub struct Captor {
    cpu: Cpu,
    sub: Side,
    roms: [Vec<u8>; 2],
    lines: [Lines; 2],
    shared: Shared,
    now: u64,
    chars: Sheet,
    sprites: Sheet,
    picture: Picture,
}

/// What is drawn, one after another.
#[derive(Clone, Copy)]
enum Part {
    /// The back dots of the tiles of a category, and the front ones.
    Back(u8),
    Front(u8),
    /// The objects of a priority.
    Objects(u8),
}

/// The order of the picture's parts for each of the program's four choices.
const ORDERS: [&[Part]; 4] = {
    use Part::{Back, Front, Objects};
    [
        &[
            Back(3),
            Objects(6),
            Front(3),
            Back(2),
            Front(2),
            Back(1),
            Objects(3),
            Front(1),
            Objects(0),
            Objects(2),
            Back(0),
            Objects(1),
            Front(0),
        ],
        &[
            Back(3),
            Front(3),
            Objects(3),
            Objects(2),
            Back(2),
            Back(1),
            Objects(1),
            Front(1),
            Front(2),
            Objects(0),
            Back(0),
            Front(0),
        ],
        &[
            Back(3),
            Front(3),
            Back(1),
            Objects(1),
            Front(1),
            Back(2),
            Front(2),
            Objects(0),
            Back(0),
            Front(0),
        ],
        &[Back(1), Objects(1), Front(1), Objects(0), Back(0), Front(0)],
    ]
};

impl Captor {
    /// Draws a half of the tiles of a category.
    fn tiles(&mut self, spot: u8, category: u8, front: bool) {
        let s = &self.shared;
        let scroll = s.scroll.map(i32::from);
        let bank = usize::from(s.control >> 3 & 3) << 10;
        self.picture.map(VIEW, &self.chars, (32, 32), &[0], &scroll, |col, row| {
            let i = (row * 32 + col) * 2;
            let flags = s.map[i + 1];
            let colour = flags & 15;
            if flags >> 4 & 3 != category {
                return Tile { clear: ALL, ..Tile::default() };
            }
            // Which of the 16 dots are back ones.
            let back = match (spot, colour) {
                (1, _) if category == 2 => 0xFFF0,
                (3, 8) | (1, 12) => 0xFFFC,
                (0, 6) => 0xFE00,
                _ => 0xF800,
            };
            Tile {
                code: usize::from(s.map[i]) | usize::from(flags & 0xC0) << 2 | bank,
                pen: u16::from(colour) * 16,
                clear: if front { back } else { !back & 0xFFFF },
                ..Tile::default()
            }
        });
    }

    fn objects(&mut self, priority: u8) {
        let o = &self.shared.objects;
        for &which in o[0x80..].iter().rev() {
            if which >> 5 != priority {
                continue;
            }
            let i = usize::from(which & 31) * 4;
            let [y, flags, code, x] = [o[i], o[i + 1], o[i + 2], o[i + 3]];
            let t = Tile {
                code: usize::from(code) | usize::from(flags & 0x10) << 4,
                pen: 256 + u16::from(flags & 15) * 16,
                clear: 1 << 15,
                fx: flags & 0x40 != 0,
                fy: flags & 0x80 != 0,
                mark: 0,
            };
            for x in [i32::from(x), i32::from(x) - 256] {
                self.picture.tile(VIEW, &self.sprites, t, x, 240 - i32::from(y));
            }
        }
    }
}

impl Board for Captor {
    const PORTS: &'static [&'static str] = &["DSWA", "DSWB", "DSWC", "IN0", "IN1"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let gfx: Vec<u8> = region(set, "gfx")?.iter().map(|b| !b).collect();
        let half = gfx.len() as u32 * 4;
        let planes = [half, half + 4, 0, 4];
        let x: [u32; 16] = std::array::from_fn(|i| {
            let i = i as u32;
            (3 - (i & 3)) + (i >> 2 & 1) * 8 + (i >> 3) * 128
        });
        let y: [u32; 16] = std::array::from_fn(|i| (i as u32 & 7) * 16 + (i as u32 >> 3) * 256);
        let tile = Layout { planes: &planes, x: &x[..8], y: &steps::<8>(0, 16), step: 128 };
        let sprite = Layout { planes: &planes, x: &x, y: &y, step: 512 };
        let sound = TaitoSound::new(
            taito_sound::Map::Captor,
            region(set, "audiocpu")?,
            vec![Psg::ay(2_000_000), Psg::ay(2_000_000)],
            1e-6,
            (32_768, 1),
            CLOCK,
            Levels { psg: 0.15, tones: 1.0, dac: 0.25 },
        );
        Ok(Self {
            cpu: crate::z80::power_on(),
            sub: Side::default(),
            roms: [region(set, "maincpu")?.to_vec(), region(set, "sub")?.to_vec()],
            lines: [Lines::default(); 2],
            shared: Shared {
                map: Box::new([0; 0x800]),
                objects: [0; 0xA0],
                scroll: [0; 0x20],
                palette: Box::new([0; 0x400]),
                control: 0,
                ram: Box::new([0; 0x2000]),
                bank: 0,
                stop_sub: false,
                ports: [0xFF; 5],
                aim: [0; 2],
                mcu: Taito68705::new(
                    &fixed::<0x800>(region(set, "bmcu:mcu")?)[..],
                    2_000_000,
                    CLOCK,
                ),
                sound,
            },
            now: 0,
            chars: Sheet::decode(&gfx, gfx.len() / 32, &tile),
            sprites: Sheet::decode(&gfx, gfx.len() / 128, &sprite),
            picture: Picture::new(256, 256),
        })
    }

    fn grid(&self) -> Grid {
        Grid::hz(60)
    }

    fn summary(&self) -> &'static str {
        "Taito N.Y. Captor (3x Z80 at 4 MHz, MC68705P5, 2x AY-3-8910, MSM5232, DAC)"
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.sub.cpu.reset();
        self.lines = [Lines::default(); 2];
        self.shared.bank = 0;
        self.shared.control = 0;
        self.shared.stop_sub = false;
        self.shared.mcu.reset();
        self.shared.sound.reset();
    }

    fn frame(&mut self, io: &Frame<'_>) {
        let gun = &io.input.guns[0];
        let s = &mut self.shared;
        s.ports = std::array::from_fn(|i| io.ports[i] as u8);
        if gun.fire {
            s.ports[4] &= !1;
        }
        s.aim = [
            (gun.scale_x(0, 255) as u8).wrapping_add(0x27) | 1,
            (gun.scale_y(0, 255) as u8).wrapping_sub(8),
        ];
        for l in &mut self.lines {
            l.once |= io.vblank();
        }
        for turn in 0..TURNS {
            self.now = self.grid().at(CLOCK, io.index, turn + 1, TURNS);
            let [rom, sub_rom] = &self.roms;
            let [lines, sub_lines] = &mut self.lines;
            let mut view = View { rom, shared: &mut self.shared, lines, main: true };
            io.run(&mut self.cpu, &mut On(&mut view), self.now);
            if self.shared.stop_sub {
                self.sub.cpu.set_cycles(self.now.max(self.sub.cpu.cycles()));
                continue;
            }
            let mut view =
                View { rom: sub_rom, shared: &mut self.shared, lines: sub_lines, main: false };
            self.sub.run("sub", &mut On(&mut view), self.now);
        }
        self.shared.mcu.run_to(self.now);
        self.shared.sound.run_to(self.now);
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        // The program says with two bytes what is in front of what.
        let spot = if self.shared.ram[0x299] != 0 { self.shared.ram[0x298] } else { 0 };
        self.picture.fill(0);
        for part in ORDERS[usize::from(spot & 3)] {
            match *part {
                Part::Back(category) => self.tiles(spot, category, false),
                Part::Front(category) => self.tiles(spot, category, true),
                Part::Objects(priority) => self.objects(priority),
            }
        }
        let (low, high) = self.shared.palette.split_at(0x200);
        let colours: [[u8; 4]; 0x200] =
            std::array::from_fn(|i| rgb444(low[i] & 15, low[i] >> 4, high[i] & 15));
        self.picture.show(VIEW, &colours, false, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        self.shared.sound.mix(mixer, self.now);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.shared.ram[..]
    }

    fn guns(&self) -> usize {
        1
    }

    fn hints(&self) -> Vec<ControlHint> {
        gun::hints(false, false)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"NYCA", 1, |io, _| {
            self.cpu.state(io);
            self.sub.state(io);
            for l in &mut self.lines {
                l.state(io);
            }
            self.now.state(io);
            let s = &mut self.shared;
            s.map.state(io);
            s.objects.state(io);
            s.scroll.state(io);
            s.palette.state(io);
            s.control.state(io);
            s.ram.state(io);
            s.bank.state(io);
            s.stop_sub.state(io);
            s.mcu.state(io);
            s.sound.state(io);
        });
    }
}
