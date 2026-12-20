//! Taito's FairyLand Story board: The FairyLand Story, Onna Sanshirou, Rumba Lumber, Victorious Nine.
//!
//! Port of MAME 0.289's `src/mame/taito/flstory.cpp` by Nicola Salmoria (BSD-3-Clause). A Z80 with a
//! 68705, one scrolling map whose tiles have a front and a back half, 32 sprites, and
//! [`TaitoSound`]. Two of the games draw sprites and map in another order and have other controls.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};
pub use roms::ROM_SETS;

use super::common::gfx::{Clip, Layout, Picture, Sheet, Tile, rgb444, steps};
use super::common::mcu::Taito68705;
use super::common::roms::fixed;
use super::common::sound::Psg;
use super::common::taito_sound::{Levels, Map, TaitoSound};
use super::common::{Board, Frame, Grid, create, region};
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory = DriverFactory {
    driver_id: "flstory",
    family_name: "Taito The FairyLand Story",
    create: create::<FairylandStory>,
};

const VIEW: Clip = Clip::new(0, 256, 16, 240);

/// How a game's sprites and map are made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A priority for each sprite, against each tile's front half.
    Fairyland,
    Rumba,
    Nine,
}

struct Main {
    rom: Box<[u8; 0xC000]>,
    work: Box<[u8; 0x800]>,
    video: Box<[u8; 0x800]>,
    /// `$DC00..$DD00`: the sprites, the columns' scroll and a little more.
    objects: Box<[u8; 0x100]>,
    /// The colours' low bytes, then their high ones.
    colours: Box<[u8; 0x400]>,
    kind: Kind,
    control: u8,
    flipped: bool,
    ports: [u8; 8],
    irq: bool,
    mcu: Taito68705,
    sound: TaitoSound,
}

impl Main {
    /// Where an address among the colours is.
    fn colour(&self, a: u16) -> usize {
        usize::from(a & 0xFF) | usize::from(self.control & 0x20) << 3 | usize::from(a & 0x100) << 1
    }

    fn device(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0xD000 => self.mcu.read(at),
            0xD400 => self.sound.read(at),
            0xD401 => self.sound.flags(at),
            0xD805 => {
                let (to_mcu, to_main) = self.mcu.flags(at);
                let flags = u8::from(!to_mcu) | u8::from(to_main) << 1;
                if self.kind == Kind::Nine { flags | self.ports[6] & 0xFC } else { flags }
            }
            0xD800..=0xD804 => self.ports[usize::from(address & 7)],
            0xD806 => self.ports[5],
            0xD807 => self.ports[7],
            0xDCE0 if self.kind != Kind::Fairyland => self.control,
            0xDC00..=0xDCFF => self.objects[usize::from(address & 0xFF)],
            0xDD00..=0xDEFF => self.colours[self.colour(address - 0xDD00)],
            _ => 0,
        }
    }

    fn device_write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0xD000 => self.mcu.write(value, at),
            0xD400 => self.sound.write(value, at),
            0xD403 => self.sound.hold(value & 1 != 0, at),
            0xDCE0 if self.kind != Kind::Fairyland => {
                self.control = value;
                if value & 4 != 0 {
                    self.flipped = value & 1 != 0;
                }
            }
            0xDC00..=0xDCFF => self.objects[usize::from(address & 0xFF)] = value,
            0xDD00..=0xDEFF => {
                let i = self.colour(address - 0xDD00);
                self.colours[i] = value;
            }
            0xDF03 if self.kind == Kind::Fairyland => {
                self.control = value;
                self.flipped = value & 1 == 0;
            }
            _ => {}
        }
    }
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0xBFFF => self.rom[a],
            0xE000.. => self.work[a & 0x7FF],
            0xC000..=0xCFFF => self.video[a & 0x7FF],
            _ => self.device(address, at),
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0..=0xBFFF => {}
            0xE000.. => self.work[a & 0x7FF] = value,
            0xC000..=0xCFFF => self.video[a & 0x7FF] = value,
            _ => self.device_write(address, value, at),
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.irq { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq = false;
        0xFF
    }
}

/// The board.
pub struct FairylandStory {
    cpu: Cpu,
    clock: u64,
    /// The main Z80's cycle at which the frame ended.
    now: u64,
    main: Main,
    tiles: Sheet,
    sprites: Sheet,
    picture: Picture,
}

impl FairylandStory {
    /// The tile at `index` of the map: the dots of its front half when `front` is set, or of its
    /// back half. Tiles are in two classes, which split their pens between the halves in two ways.
    fn map_tile(&self, index: usize, front: bool) -> Tile {
        let m = &self.main;
        let (low, attributes) = (usize::from(m.video[index * 2]), m.video[index * 2 + 1]);
        let a = usize::from(attributes);
        if m.kind == Kind::Nine {
            return Tile {
                code: low | (a & 0x38) << 5,
                pen: u16::from(attributes & 7) * 16,
                fx: a & 0x40 != 0,
                fy: a & 0x80 != 0,
                ..Tile::default()
            };
        }
        let upper = a & 0x20 != 0;
        let (clear, mark) = match (front, upper) {
            (false, false) => (0xC000, 1),
            (false, true) => (0x7FFF, 2),
            (true, false) => (0x3FFF, 4),
            (true, true) => (0x8000, 8),
        };
        let turns = m.kind == Kind::Fairyland;
        Tile {
            code: low | (a & 0xC0) << 2 | 0x400 | usize::from(m.control & 0x10) << 7,
            pen: u16::from(attributes & 15) * 16,
            clear,
            mark,
            fx: turns && a & 8 != 0,
            fy: turns && a & 0x10 != 0,
        }
    }

    /// Draws the map's back or front halves, of every tile or of those of one class.
    fn draw_map(&mut self, front: bool, class: Option<bool>) {
        let scroll: [i32; 32] = std::array::from_fn(|i| i32::from(self.main.objects[0xA0 + i]));
        let mut picture = std::mem::replace(&mut self.picture, Picture::new(0, 0));
        picture.map(VIEW, &self.tiles, (32, 32), &[0], &scroll, |col, row| {
            let t = self.map_tile(row * 32 + col, front);
            if class.is_some_and(|c| c != (t.mark & 10 != 0)) {
                Tile { clear: u32::MAX, ..t }
            } else {
                t
            }
        });
        self.picture = picture;
    }

    /// Sprite `slot` of the list at the end of their RAM: its priority byte, tile and place.
    fn sprite(&self, slot: usize) -> (u8, Tile, i32, i32) {
        let o = &self.main.objects;
        let list = o[0x9F - slot];
        let [y, attributes, low, x] = std::array::from_fn(|i| o[usize::from(list & 31) * 4 + i]);
        let a = usize::from(attributes);
        let nine = self.main.kind != Kind::Fairyland;
        let t = Tile {
            code: usize::from(low) | if nine { (a & 0x20) << 3 } else { (a & 0x30) << 4 },
            pen: 256 + u16::from(attributes & 15) * 16,
            clear: 1 << 15,
            fx: a & 0x40 != 0,
            fy: a & 0x80 != 0,
            mark: 0,
        };
        // The places are for an upright picture, which is turned round as a whole when the game flips
        // it; the hardware's two ways differ by a line or two.
        let (x, y) = (i32::from(x), i32::from(y));
        let (x, y) = match (nine, self.main.flipped) {
            (false, false) => (x, 239 - y),
            (false, true) => (240 - ((240 - x) & 0xFF), 241 - y),
            (true, false) => (x, 241 - y),
            (true, true) => (240 - ((241 - x) & 0xFF), 239 - y),
        };
        (list, t, x, y)
    }

    fn draw_sprites(&mut self) {
        if self.main.kind == Kind::Fairyland {
            for slot in (0..32).rev() {
                let (list, t, x, y) = self.sprite(slot);
                // Behind the upper class's front halves; without bit 7, behind the lower's too.
                let under = if list & 0x80 != 0 { 1 << 8 } else { 1 << 8 | 1 << 4 };
                for x in [x, x - 256, x + 256] {
                    self.picture.sprite(VIEW, &self.sprites, t, x, y, under);
                }
            }
        } else {
            for slot in 0..32 {
                let (_, t, x, y) = self.sprite(slot);
                for x in [x, x - 256, x + 256] {
                    self.picture.tile(VIEW, &self.sprites, t, x, y);
                }
            }
        }
    }
}

impl Board for FairylandStory {
    const PORTS: &'static [&'static str] =
        &["SWA", "SWB", "SWC", "SYSTEM", "P1", "P2", "EXTRA_P1", "EXTRA_P2"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let kind = match set.desc.canonical_parent() {
            "rumba" => Kind::Rumba,
            "victnine" => Kind::Nine,
            _ => Kind::Fairyland,
        };
        let clock = if kind == Kind::Fairyland { 5_366_500 } else { 4_000_000 };
        let gfx: Vec<u8> = region(set, "tiles")?.iter().map(|b| !b).collect();
        let half = gfx.len() as u32 * 4;
        let planes = [half, half + 4, 0, 4];
        let x: [u32; 16] = std::array::from_fn(|i| {
            let i = i as u32;
            (i >> 3) * 128 + (i >> 2 & 1) * 8 + (3 - (i & 3))
        });
        let y: [u32; 16] = std::array::from_fn(|i| (i as u32 >> 3) * 256 + (i as u32 & 7) * 16);
        let tiles = Layout { planes: &planes, x: &x[..8], y: &steps::<8>(0, 16), step: 128 };
        let sprites = Layout { planes: &planes, x: &x, y: &y, step: 512 };
        // 8 MHz over 65,536.
        let levels =
            Levels { psg: if kind == Kind::Nine { 0.5 } else { 0.1 }, tones: 1.0, dac: 0.1 };
        let sound = TaitoSound::new(
            Map::Fairyland,
            region(set, "audiocpu")?,
            vec![Psg::ym2149(2_000_000)],
            1e-6,
            Grid { num: 8_000_000, den: 0x1_0000 },
            clock,
            levels,
        );
        Ok(Self {
            cpu: crate::z80::power_on(),
            clock,
            now: 0,
            main: Main {
                rom: fixed(region(set, "maincpu")?),
                work: Box::new([0; 0x800]),
                video: Box::new([0; 0x800]),
                objects: Box::new([0; 0x100]),
                colours: Box::new([0; 0x400]),
                kind,
                control: 0x10,
                flipped: false,
                ports: [0xFF; 8],
                irq: false,
                mcu: Taito68705::new(region(set, "bmcu:mcu")?, 3_072_000, clock),
                sound,
            },
            tiles: Sheet::decode(&gfx, gfx.len() / 32, &tiles),
            sprites: Sheet::decode(&gfx, gfx.len() / 128, &sprites),
            picture: Picture::new(256, 256),
        })
    }

    fn grid(&self) -> Grid {
        Grid::raw(8_000_000, 510 * 262)
    }

    fn summary(&self) -> &'static str {
        "Taito The FairyLand Story (2x Z80, MC68705P5, YM2149, MSM5232, DAC)"
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.main.irq = false;
        self.main.control = 0x10;
        self.main.mcu.reset();
        self.main.sound.reset();
    }

    fn frame(&mut self, io: &Frame<'_>) {
        self.main.ports = std::array::from_fn(|i| io.ports[i] as u8);
        self.main.irq |= io.vblank();
        self.now = self.grid().at(self.clock, io.index + 1, 0, 1);
        io.run(&mut self.cpu, &mut self.main, self.now);
        self.main.mcu.run_to(self.now);
        self.main.sound.run_to(self.now);
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        self.picture.fill(0);
        match self.main.kind {
            Kind::Fairyland => {
                self.draw_map(false, None);
                self.draw_map(true, None);
                self.draw_sprites();
            }
            Kind::Nine => {
                self.draw_map(false, None);
                self.draw_sprites();
            }
            Kind::Rumba => {
                self.draw_map(false, None);
                self.draw_map(true, Some(false));
                self.draw_sprites();
                self.draw_map(true, Some(true));
            }
        }
        let c = &self.main.colours;
        let colours: [[u8; 4]; 512] = std::array::from_fn(|i| rgb444(c[i], c[i] >> 4, c[i + 512]));
        self.picture.show(VIEW, &colours, self.main.flipped, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        self.main.sound.mix(mixer, self.now);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.main.work[..]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"FLST", 1, |io, _| {
            self.cpu.state(io);
            self.now.state(io);
            let m = &mut self.main;
            m.work.state(io);
            m.video.state(io);
            m.objects.state(io);
            m.colours.state(io);
            m.control.state(io);
            m.flipped.state(io);
            m.irq.state(io);
            m.mcu.state(io);
            m.sound.state(io);
        });
    }
}
