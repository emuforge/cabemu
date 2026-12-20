//! Taito's Pit & Run.
//!
//! Port of MAME 0.289's `src/mame/taito/pitnrun.cpp` by Tomasz Slanina and Pierpaolo Prazzoli
//! (BSD-3-Clause). A Z80 at 3.072 MHz runs the game, a 68705 reaches into its memory, and another
//! Z80 plays two AY-3-8910s. The engines, skids and crashes come from analog circuits that are not
//! emulated. The picture has a layer that a headlight can be shone on, objects and a layer for text.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_m6805::{Model, port};
use forge_state::{StateIo, Stateful};
use forge_z80::Cpu;
pub use roms::ROM_SETS;

use super::common::gfx::{Clip, Layout, Picture, Sheet, Tile, rgb332, steps};
use super::common::roms::fixed;
use super::common::sound::Psg;
use super::common::{Board, Frame, Grid, Lines, Map, On, Side, convert, create, region};
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "pitnrun", family_name: "Taito Pit & Run", create: create::<Pit> };

const CLOCK: u64 = 3_072_000;
const SOUND_CLOCK: u64 = 2_500_000;
const PSG_CLOCK: u64 = 1_536_000;
const VIEW: Clip = Clip { x0: 0, x1: 256, y0: 16, y1: 240 };
/// How often in a frame the 68705 catches up.
const TURNS: u64 = 64;

struct Sound {
    rom: Box<[u8; 0x1000]>,
    ram: Box<[u8; 0x400]>,
    latch: u8,
    psgs: [Psg; 2],
    lines: Lines,
}

impl Sound {
    fn set_latch(&mut self, value: u8) {
        self.latch = value;
        for p in &mut self.psgs {
            p.chip.set_port_a(value);
            p.chip.set_port_b(value);
        }
    }
}

impl Map for Sound {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0..=0x0FFF => self.rom[usize::from(address)],
            0x3800..=0x3BFF => self.ram[usize::from(address & 0x3FF)],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if let 0x3800..=0x3BFF = address {
            self.ram[usize::from(address & 0x3FF)] = value;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if port as u8 == 0x8F { self.psgs[0].read() } else { 0 }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) {
        match port as u8 {
            0 => self.set_latch(0),
            p @ 0x8C..=0x8F => {
                let psg = &mut self.psgs[usize::from(p < 0x8E)];
                if p & 1 == 0 {
                    psg.address(value);
                } else {
                    psg.write(value, convert(at, SOUND_CLOCK, PSG_CLOCK));
                }
            }
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

/// The latches between the Z80 and the 68705.
#[derive(Clone, Copy)]
struct Latches {
    to_mcu: u8,
    to_main: u8,
    /// A byte waits for the 68705, and the Z80 has taken the last one.
    waits: bool,
    taken: bool,
    /// The 68705's ports, and the address in the Z80's memory that it has put together.
    a_in: u8,
    a_out: u8,
    b: u8,
    address: u16,
}

/// Everything but the main Z80 and the 68705.
struct Memory {
    rom: Box<[u8; 0x8000]>,
    ram: Box<[u8; 0x800]>,
    text: Box<[u8; 0x800]>,
    map: Box<[u8; 0x1000]>,
    objects: [u8; 0x100],
    /// `$B000..$B008`, a bit each.
    latch: u8,
    /// `$C800..$C808`: where the back layer is, the light's place and its shape.
    video: [u8; 8],
    nmi_line: bool,
    ports: [u8; 4],
    links: Latches,
    mcu_rom: Box<[u8; 0x800]>,
    sound_cpu: Side,
    sound: Sound,
    lines: Lines,
}

impl Memory {
    fn sound_to(&mut self, at: u64) {
        let until = convert(at, CLOCK, SOUND_CLOCK);
        self.sound_cpu.run("audiocpu", &mut On(&mut self.sound), until);
    }

    fn read(&self, address: u16) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0x7FFF => self.rom[a],
            0x8000..=0x87FF => self.ram[a & 0x7FF],
            0x8800..=0x8FFF => self.text[a & 0x7FF],
            0x9000..=0x9FFF => self.map[a & 0xFFF],
            0xA000..=0xA0FF => self.objects[a & 0xFF],
            0xA800 => self.ports[0],
            0xB000 => self.ports[1],
            0xB800 => !self.ports[2 + usize::from(self.latch >> 6 & 1)],
            _ => 0,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0x8000..=0x87FF => self.ram[a & 0x7FF] = value,
            0x8800..=0x8FFF => self.text[a & 0x7FF] = value,
            0x9000..=0x9FFF => self.map[a & 0xFFF] = value,
            0xA000..=0xA0FF => self.objects[a & 0xFF] = value,
            0xB000..=0xB007 => {
                let bit = 1 << (a & 7);
                self.latch = self.latch & !bit | if value & 1 != 0 { bit } else { 0 };
                self.nmi_line &= self.latch & 1 != 0;
            }
            0xB800 => {
                self.sound_to(at);
                self.sound.set_latch(value);
            }
            0xC800..=0xC807 => self.video[a & 7] = value,
            _ => {}
        }
    }
}

/// The 68705's view.
struct Mcu<'a> {
    board: &'a mut Memory,
}

impl forge_m6805::Bus for Mcu<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.board.mcu_rom[usize::from(address & 0x7FF)]
    }

    fn read_port(&mut self, number: u8, _at: u64) -> u8 {
        let l = &self.board.links;
        match number {
            port::A => l.a_in,
            port::C => 0xF0 | u8::from(l.waits) | u8::from(l.taken) << 1,
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, number: u8, value: u8, ddr: u8, at: u64) {
        let value = value | !ddr;
        let l = &mut self.board.links;
        if number == port::A {
            l.a_out = value;
        }
        if number != port::B || value == l.b {
            return;
        }
        l.b = value;
        let low = !value;
        if low & 2 != 0 {
            l.waits = false;
            l.a_in = l.to_mcu;
        }
        if low & 4 != 0 {
            l.to_main = l.a_out;
            l.taken = false;
        }
        let Latches { address, a_out, .. } = *l;
        if low & 0x10 != 0 {
            // The Z80's clock is four of its cycles.
            self.board.write(address, a_out, at * 4);
        }
        if low & 0x20 != 0 {
            self.board.links.a_in = self.board.read(address);
        }
        let l = &mut self.board.links;
        if low & 0x40 != 0 {
            l.address = l.address & 0xFF00 | u16::from(a_out);
        }
        if low & 0x80 != 0 {
            l.address = l.address & 0xFF | u16::from(a_out) << 8;
        }
    }

    fn irq(&mut self, _at: u64) -> bool {
        self.board.links.waits
    }
}

struct Main {
    board: Memory,
    mcu: forge_m6805::Cpu,
}

impl Main {
    fn mcu_to(&mut self, at: u64) {
        self.mcu.run(&mut Mcu { board: &mut self.board }, at / 4);
    }
}

impl Map for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0xD000 => {
                self.mcu_to(at);
                self.board.links.taken = true;
                self.board.links.to_main
            }
            0xD800 => {
                self.mcu_to(at);
                let l = &self.board.links;
                !(u8::from(l.waits) << 1 | u8::from(l.taken))
            }
            _ => self.board.read(address),
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        if address == 0xC804 {
            self.mcu_to(at);
            self.board.links.to_mcu = value;
            self.board.links.waits = true;
        }
        self.board.write(address, value, at);
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.board.lines
    }
}

/// The board.
pub struct Pit {
    cpu: Cpu,
    main: Main,
    now: u64,
    chars: Sheet,
    tiles: Sheet,
    sprites: Sheet,
    /// The shapes of the light: 128 dots square, a bit each.
    lights: Box<[u8; 0x2000]>,
    colours: Vec<[u8; 4]>,
    picture: Picture,
}

impl Board for Pit {
    const PORTS: &'static [&'static str] = &["SYSTEM", "DSW", "INPUTS", "COCKTAIL"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let chars = |name: &str| {
            let rom = region(set, name)?;
            let half = rom.len() as u32 * 4;
            let layout = Layout {
                planes: &[half, half + 4, 0, 4],
                x: &[0, 1, 2, 3, 8, 9, 10, 11],
                y: &steps::<8>(0, 16),
                step: 128,
            };
            Ok::<_, String>(Sheet::decode(rom, rom.len() / 32, &layout))
        };
        let sprites = region(set, "sprites")?;
        let third = sprites.len() as u32 / 3 * 8;
        let sprite = Layout {
            planes: &[0, third, 2 * third],
            x: &std::array::from_fn::<u32, 16, _>(|i| i as u32 + (i as u32 >> 3) * 56),
            y: &std::array::from_fn::<u32, 16, _>(|i| (i as u32 + (i as u32 >> 3) * 8) * 8),
            step: 256,
        };
        let mut colours: Vec<_> = region(set, "proms")?.iter().map(|&v| rgb332(v)).collect();
        // The back layer's second colour is the first at a third of its light.
        for i in 32..48 {
            colours[i + 16] = colours[i].map(|v| v / 3);
            colours[i + 16][3] = 0xFF;
        }
        colours.resize(128, [0, 0, 0, 0xFF]);
        Ok(Self {
            cpu: crate::z80::power_on(),
            main: Main {
                board: Memory {
                    rom: fixed(region(set, "maincpu")?),
                    ram: Box::new([0; 0x800]),
                    text: Box::new([0; 0x800]),
                    map: Box::new([0; 0x1000]),
                    objects: [0; 0x100],
                    latch: 0,
                    video: [0; 8],
                    nmi_line: false,
                    ports: [0xFF; 4],
                    links: Latches {
                        to_mcu: 0,
                        to_main: 0,
                        waits: false,
                        taken: true,
                        a_in: 0,
                        a_out: 0xFF,
                        b: 0xFF,
                        address: 0,
                    },
                    mcu_rom: fixed(region(set, "mcu")?),
                    sound_cpu: Side::default(),
                    sound: Sound {
                        rom: fixed(region(set, "audiocpu")?),
                        ram: Box::new([0; 0x400]),
                        latch: 0,
                        psgs: std::array::from_fn(|_| Psg::ay(PSG_CLOCK)),
                        lines: Lines::default(),
                    },
                    lines: Lines::default(),
                },
                mcu: forge_m6805::Cpu::new(Model::Mc68705P3),
            },
            now: 0,
            chars: chars("fgtiles")?,
            tiles: chars("bgtiles")?,
            sprites: Sheet::decode(sprites, 256, &sprite),
            lights: fixed(region(set, "spot")?),
            colours,
            picture: Picture::new(256, 256),
        })
    }

    fn grid(&self) -> Grid {
        Grid::raw(2 * CLOCK, 384 * 264)
    }

    fn summary(&self) -> &'static str {
        "Taito Pit & Run (Z80 at 3.072 MHz, Z80 at 2.5 MHz, MC68705P5, 2x AY-3-8910)"
    }

    fn reset(&mut self) {
        self.cpu.reset();
        let b = &mut self.main.board;
        b.lines = Lines::default();
        (b.latch, b.nmi_line) = (0, false);
        (b.links.waits, b.links.taken) = (false, true);
        b.sound_cpu.cpu.reset();
        b.sound.lines = Lines::default();
        b.sound.set_latch(0);
        for p in &mut b.sound.psgs {
            p.reset(convert(self.now, CLOCK, PSG_CLOCK));
        }
        self.main.mcu.reset(&mut Mcu { board: &mut self.main.board });
    }

    fn frame(&mut self, io: &Frame<'_>) {
        if io.index == 0 {
            self.main.mcu.reset(&mut Mcu { board: &mut self.main.board });
        }
        let b = &mut self.main.board;
        b.ports = std::array::from_fn(|i| io.ports[i] as u8);
        if io.vblank() {
            let line = b.latch & 1 != 0;
            b.lines.nmi |= line && !b.nmi_line;
            b.nmi_line = line;
            b.sound.lines.once = true;
        }
        for turn in 0..TURNS {
            self.now = self.grid().at(CLOCK, io.index, turn + 1, TURNS);
            io.run(&mut self.cpu, &mut On(&mut self.main), self.now);
            self.main.mcu_to(self.now);
        }
        self.main.board.sound_to(self.now);
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        let b = &self.main.board;
        let v = &b.video;
        let lit = v[7] & 4 != 0;
        let (x, y) = (
            131 - i32::from(v[5]) + (i32::from(v[7] & 8) << 5),
            128 - i32::from(v[6]) + (i32::from(v[7] & 0x10) << 4),
        );
        let clip = if lit {
            Clip { x0: x.max(0), x1: (x + 128).min(256), y0: y.max(16), y1: (y + 128).min(240) }
        } else {
            VIEW
        };
        self.picture.fill(0);
        if clip.x0 < clip.x1 && clip.y0 < clip.y1 {
            let scroll = i32::from(u16::from_le_bytes([v[0], v[1]]));
            let bank = usize::from(b.latch >> 5 & 1) << 8;
            let pen = 32 + u16::from(b.latch >> 1 & 1) * 16;
            let down = i32::from(v[2]);
            self.picture.map(clip, &self.tiles, (128, 32), &[scroll], &[down], |col, row| Tile {
                code: usize::from(b.map[row * 128 + col]) | bank,
                pen,
                ..Tile::default()
            });
            for o in b.objects.as_chunks::<4>().0 {
                let [oy, code, flags, ox] = *o;
                let high = usize::from(flags & 0x80) >> 1 | usize::from(flags & 0x40) << 1;
                let t = Tile {
                    code: usize::from(code & 0x3F) | high,
                    pen: u16::from(flags & 3) * 8,
                    clear: 1,
                    fx: code & 0x40 != 0,
                    fy: code & 0x80 != 0,
                    mark: 0,
                };
                let (x, y) = (i32::from(ox) + 1, 240 - i32::from(oy));
                self.picture.tile(clip, &self.sprites, t, x, y);
            }
            if lit {
                let shape = &self.lights[usize::from(v[7] & 3) * 0x800..][..0x800];
                for py in clip.y0..clip.y1 {
                    for px in clip.x0..clip.x1 {
                        let (lx, ly) = ((px - x) as usize, (py - y) as usize);
                        if shape[ly * 16 + lx / 8] & 0x80 >> (lx & 7) == 0 {
                            self.picture.pens[(py * 256 + px) as usize] = 0;
                        }
                    }
                }
            }
        }
        self.picture.map(VIEW, &self.chars, (32, 32), &[0], &[0], |col, row| Tile {
            code: usize::from(b.text[row * 32 + col]),
            pen: 64,
            clear: 1,
            ..Tile::default()
        });
        self.picture.show(VIEW, &self.colours, b.latch & 0x40 != 0, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        for p in &mut self.main.board.sound.psgs {
            p.run_to(convert(self.now, CLOCK, PSG_CLOCK));
            p.mix(mixer, 0.5);
        }
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.main.board.ram[..]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PITR", 1, |io, _| {
            self.cpu.state(io);
            self.main.mcu.state(io);
            self.now.state(io);
            let b = &mut self.main.board;
            b.ram.state(io);
            b.text.state(io);
            b.map.state(io);
            b.objects.state(io);
            b.latch.state(io);
            b.video.state(io);
            b.nmi_line.state(io);
            let l = &mut b.links;
            l.to_mcu.state(io);
            l.to_main.state(io);
            l.waits.state(io);
            l.taken.state(io);
            l.a_in.state(io);
            l.a_out.state(io);
            l.b.state(io);
            l.address.state(io);
            b.sound_cpu.state(io);
            b.sound.ram.state(io);
            b.sound.latch.state(io);
            for p in &mut b.sound.psgs {
                p.state(io);
            }
            b.sound.lines.state(io);
            b.lines.state(io);
        });
    }
}
