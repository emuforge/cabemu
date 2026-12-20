//! Taito's Buggy Challenge.
//!
//! Port of MAME 0.289's `src/mame/taito/buggychl.cpp` by Ernesto Corvi and Nicola Salmoria
//! (BSD-3-Clause). A Z80 at 6 MHz runs the game with a 68705 beside it, and another Z80 plays. The
//! picture is a layer of tiles bent line by line and column by column, objects of 64 lines that a
//! table in ROM shrinks, a sky whose colour fades across, and a layer for the score.

mod roms;

use cab_board::drive::{self, Drive, LowHigh, Shifter};
use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::Cpu;
pub use roms::ROM_SETS;

use super::common::gfx::{Clip, Layout, Picture, Sheet, Tile, rgb, rgb444, steps};
use super::common::mcu::Taito68705;
use super::common::roms::fixed;
use super::common::sound::Psg;
use super::common::taito_sound::{self, Levels, TaitoSound};
use super::common::{Board, Frame, Grid, Lines, Map, On, create, region};
use crate::ControlHint;
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory = DriverFactory {
    driver_id: "buggychl",
    family_name: "Taito Buggy Challenge",
    create: create::<Buggy>,
};

const CLOCK: u64 = 6_000_000;
const VIEW: Clip = Clip { x0: 0, x1: 256, y0: 16, y1: 240 };
/// The pen of the sky.
const SKY: u16 = 0x20;
/// The counts from the middle of the wheel's way to its end: the program takes no more.
const TURN: i32 = 8;

struct Main {
    rom: Box<[u8; 0x1_C000]>,
    ram: Box<[u8; 0x1000]>,
    /// The tiles, which the program writes.
    tiles: Box<[u8; 0x2000]>,
    tiles_new: bool,
    map: Box<[u8; 0x800]>,
    /// What each object is made of.
    parts: Box<[u8; 0x2000]>,
    part_bank: usize,
    objects: [u8; 0x80],
    palette: [u8; 0x80],
    scroll_down: [u8; 0x20],
    scroll_across: [u8; 0x100],
    scroll: u8,
    /// `$D820..$D840`, RAM whose use is not known.
    spare: [u8; 0x20],
    control: u8,
    bank: u8,
    /// `DSW1` to `DSW3`, `IN0`, `WHEEL` and `IN1`.
    ports: [u8; 6],
    mcu: Taito68705,
    sound: TaitoSound,
    lines: Lines,
}

impl Map for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0x7FFF => self.rom[a],
            0x8000..=0x8FFF => self.ram[a & 0xFFF],
            0xA000..=0xBFFF => {
                let bank = usize::from(self.bank & 7) * 0x2000;
                self.rom.get(0x1_0000 + bank + (a & 0x1FFF)).copied().unwrap_or(0)
            }
            0xC800..=0xCFFF => self.map[a & 0x7FF],
            0xD400..=0xD4FF => match address & 3 {
                0 => self.mcu.read(at),
                1 => {
                    let (to_mcu, to_main) = self.mcu.flags(at);
                    u8::from(!to_mcu) | u8::from(to_main) << 1
                }
                _ => 0,
            },
            0xD600..=0xD6FF => match address & 0x1B {
                n @ 0..=3 => self.ports[usize::from(n)],
                n @ 8..=9 => self.ports[usize::from(n) - 4],
                0x10 => self.sound.read(at),
                0x11 => {
                    let flags = self.sound.flags(at);
                    flags >> 1 | (flags & 1) << 1
                }
                _ => 0,
            },
            0xD820..=0xD83F => self.spare[a & 0x1F],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0x8000..=0x8FFF => self.ram[a & 0xFFF] = value,
            0x9000..=0x9FFF => self.parts[self.part_bank + (a & 0xFFF)] = value,
            0xA000..=0xBFFF => {
                self.tiles_new |= self.tiles[a & 0x1FFF] != value;
                self.tiles[a & 0x1FFF] = value;
            }
            0xC800..=0xCFFF => self.map[a & 0x7FF] = value,
            0xD100..=0xD1FF => self.control = value,
            0xD200..=0xD2FF => self.bank = value,
            0xD300..=0xD3FF if address & 7 == 3 => {
                self.part_bank = usize::from(value & 0x10) << 8;
            }
            0xD400..=0xD4FF if address & 3 == 0 => self.mcu.write(value, at),
            0xD500..=0xD57F => self.objects[a & 0x7F] = value,
            0xD600..=0xD6FF if address & 0x1B == 0x10 => self.sound.write(value, at),
            0xD700..=0xD77F => self.palette[a & 0x7F] = value,
            0xD820..=0xD83F => self.spare[a & 0x1F] = value,
            0xD840..=0xD85F => self.scroll_down[a & 0x1F] = value,
            0xDB00..=0xDBFF => self.scroll_across[a & 0xFF] = value,
            0xDC06 => self.scroll = value,
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

/// The board.
pub struct Buggy {
    cpu: Cpu,
    main: Main,
    now: u64,
    gear: LowHigh,
    tiles: Sheet,
    /// The objects' lines of 16 dots.
    lines: Sheet,
    /// Which of an object's lines is shown on each line, and which of its dots are shown, for 64 sizes.
    zoom: Box<[u8; 0x4000]>,
    picture: Picture,
}

fn tiles(ram: &[u8; 0x2000]) -> Sheet {
    let plane = 0x800 * 8;
    let layout = Layout {
        planes: &[3 * plane, 2 * plane, plane, 0],
        x: &[7, 6, 5, 4, 3, 2, 1, 0],
        y: &steps::<8>(0, 8),
        step: 64,
    };
    Sheet::decode(ram, 256, &layout)
}

impl Buggy {
    fn ground(&mut self) {
        let m = &self.main;
        let right = if m.control & 4 != 0 { 192 } else { 256 };
        for y in 16..240 {
            let across = usize::from(m.scroll_across[y]) + usize::from(m.scroll) + 256 - 0x12;
            let line = &mut self.picture.pens[y * 256..][..right];
            for (x, pen) in line.iter_mut().enumerate() {
                let sx = (x + across) & 0xFF;
                let sy = (y + usize::from(m.scroll_down[sx >> 3])) & 0xFF;
                let tile = self.tiles.tile(usize::from(m.map[0x400 + (sy >> 3) * 32 + (sx >> 3)]));
                let dot = tile[(sy & 7) * 8 + (sx & 7)];
                if dot != 0 {
                    *pen = SKY + u16::from(dot);
                }
            }
        }
    }

    fn objects(&mut self) {
        let m = &self.main;
        let base = if m.control & 0x10 != 0 { 0x10 } else { 0x30 };
        for o in m.objects.as_chunks::<4>().0 {
            let [y, size, number, x] = *o;
            let x = i32::from(x) - (i32::from(number & 0x80) << 1);
            let top = 192 - i32::from(y) + (i32::from(size & 0x80) << 1);
            let turned = size & 0x40 != 0;
            let size = usize::from(size & 0x3F);
            let shown: &[u8] = &self.zoom[0x2000 + size * 8..][..8];
            let parts = &m.parts[usize::from(number & 0x7F) * 64..][..64];
            for (line, &from) in self.zoom[size * 64..][..64].iter().enumerate() {
                let y = top + line as i32;
                if !(16..240).contains(&y) {
                    continue;
                }
                let row = &mut self.picture.pens[y as usize * 256..][..256];
                let at = usize::from(from & 0x38) ^ if turned { 0x38 } else { 0 };
                let mut x = x;
                for part in 0..4 {
                    let [low, high] = [parts[at + part * 2], parts[at + part * 2 + 1]];
                    let flip = (high & 0x80 != 0) != turned;
                    let line = usize::from(from & 7) ^ if flip { 7 } else { 0 };
                    let code = usize::from(low) | usize::from(high & 7) << 8;
                    for (i, &dot) in self.lines.tile(code * 8 + line).iter().enumerate() {
                        if dot != 0 && (0..256).contains(&x) {
                            row[x as usize] = base + u16::from(dot);
                        }
                        x += i32::from(shown[7 - (2 * part + i / 8)] >> (i & 7) & 1);
                    }
                }
            }
        }
    }
}

impl Board for Buggy {
    const PORTS: &'static [&'static str] = &["DSW1", "DSW2", "DSW3", "IN0", "WHEEL", "IN1"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let sprites = region(set, "sprites")?;
        let eighth = sprites.len() as u32;
        let line = Layout {
            planes: &[6 * eighth, 4 * eighth, 2 * eighth, 0],
            x: &std::array::from_fn::<u32, 16, _>(|i| {
                let i = i as u32;
                if i < 8 { eighth + 7 - i } else { 15 - i }
            }),
            y: &[0],
            step: 8,
        };
        let sound = TaitoSound::new(
            taito_sound::Map::Buggy,
            region(set, "audiocpu")?,
            vec![Psg::ym2149(2_000_000), Psg::ym2149(2_000_000)],
            1e-6,
            Grid { num: 8_000_000, den: 0x1_0000 },
            CLOCK,
            Levels { psg: 0.5, tones: 1.0, dac: 0.0 },
        );
        Ok(Self {
            cpu: crate::z80::power_on(),
            main: Main {
                rom: fixed(region(set, "maincpu")?),
                ram: Box::new([0; 0x1000]),
                tiles: Box::new([0; 0x2000]),
                tiles_new: true,
                map: Box::new([0; 0x800]),
                parts: Box::new([0; 0x2000]),
                part_bank: 0,
                objects: [0; 0x80],
                palette: [0; 0x80],
                scroll_down: [0; 0x20],
                scroll_across: [0; 0x100],
                scroll: 0,
                spare: [0; 0x20],
                control: 0,
                bank: 0,
                ports: [0xFF; 6],
                mcu: Taito68705::new(region(set, "bmcu:mcu")?, CLOCK / 2, CLOCK),
                sound,
                lines: Lines::default(),
            },
            now: 0,
            gear: LowHigh::default(),
            tiles: tiles(&[0; 0x2000]),
            lines: Sheet::decode(sprites, 0x4000, &line),
            zoom: fixed(region(set, "sprite_zoom_table")?),
            picture: Picture::new(256, 256),
        })
    }

    fn grid(&self) -> Grid {
        Grid::hz(60)
    }

    fn summary(&self) -> &'static str {
        "Taito Buggy Challenge (Z80 at 6 MHz, Z80 at 4 MHz, MC68705P5, 2x YM2149, MSM5232)"
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.main.lines = Lines::default();
        self.main.bank = 0;
        self.main.control = 0;
        self.main.mcu.reset();
        self.main.sound.reset();
        self.gear.reset();
    }

    fn frame(&mut self, io: &Frame<'_>) {
        let drive = Drive::read(io.input, 0);
        // The wheel's count falls to the right.
        let wheel = -(i32::from(drive.steer) * TURN / 32_767) as u8;
        self.gear.step(drive);
        self.main.ports = std::array::from_fn(|i| io.ports[i] as u8);
        let p = &mut self.main.ports;
        p[3] &= !8;
        p[3] |= u8::from(self.gear.high()) << 3 | u8::from(io.input.service_active) << 4;
        p[4] = wheel;
        p[5] = p[5] & 15 | drive.gas & 0xF0;
        self.main.lines.once |= io.vblank();
        self.now = self.grid().at(CLOCK, io.index, 1, 1);
        io.run(&mut self.cpu, &mut On(&mut self.main), self.now);
        self.main.mcu.run_to(self.now);
        self.main.sound.run_to(self.now);
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        if std::mem::take(&mut self.main.tiles_new) {
            self.tiles = tiles(&self.main.tiles);
        }
        self.picture.fill(SKY);
        self.ground();
        self.objects();
        let m = &self.main;
        self.picture.map(VIEW, &self.tiles, (32, 32), &[0], &[0], |col, row| Tile {
            code: usize::from(m.map[row * 32 + col]),
            clear: 1,
            ..Tile::default()
        });
        let colours: [[u8; 4]; 64] = std::array::from_fn(|i| {
            let [a, b] = [m.palette[i * 2], m.palette[i * 2 + 1]];
            rgb444(a & 15, b >> 4, b & 15)
        });
        self.picture.show(VIEW, &colours, m.control & 3 == 3, rgba);
        if m.control & 8 == 0 {
            return;
        }
        // The sky gets greener to the left.
        let [red, green, _, _] = colours[usize::from(SKY)];
        let turned = m.control & 3 == 3;
        for (i, &pen) in self.picture.pens[16 * 256..240 * 256].iter().enumerate() {
            if pen == SKY {
                let bend =
                    i32::from(m.scroll_across[16 + i / 256] as i8) + i32::from(m.scroll as i8);
                let g = i32::from(green) + 0x200 - bend - (i % 256) as i32;
                let colour = rgb(red, (g / 2).clamp(0, 255) as u8, 0xFF);
                let at = if turned { 224 * 256 - 1 - i } else { i };
                rgba[at * 4..][..4].copy_from_slice(&colour);
            }
        }
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        self.main.sound.mix(mixer, self.now);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.main.ram[..]
    }

    fn hints(&self) -> Vec<ControlHint> {
        drive::hints(Shifter::LowHigh, false, &[])
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BUGG", 1, |io, _| {
            self.cpu.state(io);
            self.now.state(io);
            self.gear.state(io);
            let m = &mut self.main;
            m.ram.state(io);
            m.tiles.state(io);
            m.map.state(io);
            m.parts.state(io);
            let mut upper = m.part_bank != 0;
            upper.state(io);
            m.part_bank = usize::from(upper) << 12;
            m.objects.state(io);
            m.palette.state(io);
            m.scroll_down.state(io);
            m.scroll_across.state(io);
            m.scroll.state(io);
            m.spare.state(io);
            m.control.state(io);
            m.bank.state(io);
            m.mcu.state(io);
            m.sound.state(io);
            m.lines.state(io);
            if io.loading() {
                m.tiles_new = true;
            }
        });
    }
}
