//! Taito's Chack'n Pop.
//!
//! Port of MAME 0.289's `src/mame/taito/chaknpop.cpp` by BUT (BSD-3-Clause). A Z80 at 3 MHz with a
//! 68705 and two AY-3-8910s; the picture is a map of characters, 48 sprites and four planes of dots
//! (the cage) that change the colours under them.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};
pub use roms::ROM_SETS;

use super::common::gfx::{Clip, Layout, Picture, Sheet, Tile, rgb, steps};
use super::common::mcu::Taito68705;
use super::common::roms::fixed;
use super::common::sound::Psg;
use super::common::{Board, Frame, Grid, create, region};
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory = DriverFactory {
    driver_id: "chaknpop",
    family_name: "Taito Chack'n Pop",
    create: create::<ChacknPop>,
};

const CLOCK: u64 = 3_000_000;
const VIEW: Clip = Clip::new(0, 256, 16, 240);

struct Main {
    rom: Box<[u8; 0xC000]>,
    work: Box<[u8; 0x800]>,
    chars: Box<[u8; 0x400]>,
    /// The colours' registers and, from `$40`, the sprites.
    objects: Box<[u8; 0x100]>,
    /// Four planes of 8 KiB, in two banks.
    planes: Box<[u8; 0x8000]>,
    mode: u8,
    ports: [u8; 4],
    irq: bool,
    mcu: Taito68705,
    psg: [Psg; 2],
}

impl Main {
    const fn plane(&self, a: u16) -> usize {
        (a & 0x3FFF) as usize | ((self.mode & 4) as usize) << 12
    }

    fn device(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0x8800 => self.mcu.read(at),
            0x8801 => {
                let (to_mcu, to_main) = self.mcu.flags(at);
                u8::from(!to_mcu) | u8::from(to_main) << 1
            }
            0x8804..=0x8807 => self.psg[usize::from(address >> 1 & 1)].read(),
            0x8808..=0x880B => self.ports[usize::from(address & 3)],
            0x880C => self.mode,
            _ => 0,
        }
    }

    fn device_write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x8800 => self.mcu.write(value, at),
            0x8804..=0x8807 => {
                let p = &mut self.psg[usize::from(address >> 1 & 1)];
                if address & 1 == 0 { p.address(value) } else { p.write(value, at / 2) }
            }
            0x880C => self.mode = value,
            _ => {}
        }
    }
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0x7FFF | 0xA000..=0xBFFF => self.rom[a],
            0x8000..=0x87FF => self.work[a & 0x7FF],
            0xC000.. => self.planes[self.plane(address)],
            0x9000..=0x93FF => self.chars[a & 0x3FF],
            0x9800..=0x98FF => self.objects[a & 0xFF],
            _ => self.device(address, at),
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0..=0x7FFF | 0xA000..=0xBFFF => {}
            0x8000..=0x87FF => self.work[a & 0x7FF] = value,
            0xC000.. => {
                let i = self.plane(address);
                self.planes[i] = value;
            }
            0x9000..=0x93FF => self.chars[a & 0x3FF] = value,
            0x9800..=0x98FF => self.objects[a & 0xFF] = value,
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
pub struct ChacknPop {
    cpu: Cpu,
    main: Main,
    now: u64,
    chars: Sheet,
    sprites: Sheet,
    colours: Vec<[u8; 4]>,
    picture: Picture,
}

/// The pen bits that each plane of dots sets.
const PLANES: [u16; 4] = [0x200, 0x080, 0x100, 0x040];

impl ChacknPop {
    /// Sets the planes' bits in the pens. A byte is eight dots, its highest bit the leftmost.
    fn draw_planes(&mut self) {
        // The planes are drawn turned round against the rest: the first byte is the last one shown.
        for (row, pens) in
            self.picture.pens.as_chunks_mut::<256>().0.iter_mut().enumerate().skip(16).take(224)
        {
            let from = (255 - row) * 32;
            for (x, dots) in pens.as_chunks_mut::<8>().0.iter_mut().enumerate() {
                let byte = PLANES.iter().enumerate();
                for (plane, bits) in byte {
                    let b = self.main.planes[plane * 0x2000 + from + (31 - x)];
                    if b == 0 {
                        continue;
                    }
                    for (i, d) in dots.iter_mut().enumerate() {
                        if b << i & 0x80 != 0 {
                            *d |= bits;
                        }
                    }
                }
            }
        }
    }
}

impl Board for ChacknPop {
    const PORTS: &'static [&'static str] = &["DSWC", "P1", "SYSTEM", "P2", "DSWA", "DSWB"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let x: [u32; 16] = std::array::from_fn(|i| (i as u32 >> 3) * 64 + (i as u32 & 7));
        let y: [u32; 16] = std::array::from_fn(|i| (i as u32 >> 3) * 128 + (i as u32 & 7) * 8);
        let planes = [0, 0x1_0000];
        let chars = Layout { planes: &planes, x: &x[..8], y: &steps::<8>(0, 8), step: 64 };
        let sprites = Layout { planes: &planes, x: &x, y: &y, step: 256 };
        let proms = region(set, "proms")?;
        let colour = |i: usize| {
            let c = proms[i] & 15 | proms[i + 1024] << 4;
            let level = |c: u8| 0x21 * (c & 1) + 0x47 * (c >> 1 & 1) + 0x97 * (c >> 2 & 1);
            rgb(level(c), level(c >> 3), 0x52 * (c >> 6 & 1) + 0xAD * (c >> 7))
        };
        Ok(Self {
            cpu: crate::z80::power_on(),
            main: Main {
                rom: fixed(region(set, "maincpu")?),
                work: Box::new([0; 0x800]),
                chars: Box::new([0; 0x400]),
                objects: Box::new([0; 0x100]),
                planes: Box::new([0; 0x8000]),
                mode: 0,
                ports: [0xFF; 4],
                irq: false,
                mcu: Taito68705::new(region(set, "bmcu:mcu")?, 3_000_000, CLOCK),
                psg: [Psg::ay(CLOCK / 2), Psg::ay(CLOCK / 2)],
            },
            now: 0,
            chars: Sheet::decode(region(set, "chars")?, 1024, &chars),
            sprites: Sheet::decode(region(set, "sprites")?, 256, &sprites),
            colours: (0..1024).map(colour).collect(),
            picture: Picture::new(256, 256),
        })
    }

    fn grid(&self) -> Grid {
        Grid { num: 591_828, den: 10_000 }
    }

    fn summary(&self) -> &'static str {
        "Taito Chack'n Pop (Z80 at 3 MHz, MC68705P5, 2x AY-3-8910)"
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.main.irq = false;
        self.main.mode = 0;
        self.main.mcu.reset();
    }

    fn frame(&mut self, io: &Frame<'_>) {
        self.main.ports = std::array::from_fn(|i| io.ports[i] as u8);
        self.main.psg[0].chip.set_port_a(io.ports[4] as u8);
        self.main.psg[0].chip.set_port_b(io.ports[5] as u8);
        self.main.irq |= io.vblank();
        self.now = self.grid().at(CLOCK, io.index + 1, 0, 1);
        io.run(&mut self.cpu, &mut self.main, self.now);
        self.main.mcu.run_to(self.now);
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        let m = &self.main;
        self.picture.map(VIEW, &self.chars, (32, 32), &[0], &[0], |col, row| {
            let low = usize::from(m.chars[row * 32 + col]);
            let colour = m.objects[if low == 0x74 { 0x0B } else { 0x01 }];
            let low = if m.mode & 0x20 != 0 && low >= 0xC0 { low + 0xC0 } else { low };
            Tile {
                code: low | usize::from(m.mode & 0x80) << 2,
                pen: 32 + u16::from(colour & 7) * 4,
                ..Tile::default()
            }
        });
        for s in m.objects[0x40..].as_chunks::<4>().0 {
            let t = Tile {
                code: usize::from(s[1] & 0x3F) | usize::from(s[2] & 0x38) << 3,
                pen: u16::from(s[2] & 7) * 4,
                clear: 1,
                fx: s[1] & 0x40 != 0,
                fy: s[1] & 0x80 != 0,
                ..Tile::default()
            };
            let (x, y) = (i32::from(s[3]), 241 - i32::from(s[0]));
            self.picture.tile(VIEW, &self.sprites, t, x, y);
        }
        self.draw_planes();
        self.picture.show(VIEW, &self.colours, self.main.mode & 3 != 0, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        for (p, gain) in self.main.psg.iter_mut().zip([0.15, 0.10]) {
            p.run_to(self.now / 2);
            p.mix(mixer, gain);
        }
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.main.work[..]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CHAK", 1, |io, _| {
            self.cpu.state(io);
            self.now.state(io);
            let m = &mut self.main;
            m.work.state(io);
            m.chars.state(io);
            m.objects.state(io);
            m.planes.state(io);
            m.mode.state(io);
            m.irq.state(io);
            m.mcu.state(io);
            for p in &mut m.psg {
                p.state(io);
            }
        });
    }
}
