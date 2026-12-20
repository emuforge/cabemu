//! Taito's Land Sea Air Squad and Daikaiju no Gyakushu.
//!
//! Port of MAME 0.289's `src/mame/taito/lsasquad.cpp` by Tomasz Slanina and Nicola Salmoria
//! (BSD-3-Clause). A Z80 at 6 MHz runs the game, a 68705 guards the coins, and another Z80 plays a
//! YM2203 and a YM2149. The picture is made of columns of tiles, each with its own place.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};
pub use roms::ROM_SETS;

use super::common::gfx::{Clip, Picture, Sheet, Tile, rgb444_proms, taito_sheets};
use super::common::mcu::Taito68705;
use super::common::roms::fixed;
use super::common::sound::{Opn, Psg};
use super::common::{Board, Frame, Grid, Lines, Map, On, Side, create, region};
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory = DriverFactory {
    driver_id: "lsasquad",
    family_name: "Taito LSA Squad",
    create: create::<Squad>,
};

const CLOCK: u64 = 6_000_000;
/// The sound Z80's, the sound chips' and the 68705's clock.
const HALF: u64 = 3_000_000;
const VIEW: Clip = Clip { x0: 0, x1: 256, y0: 16, y1: 240 };

#[derive(Clone, Copy, Default)]
struct Latch {
    value: u8,
    waits: bool,
}

struct Sound {
    daikaiju: bool,
    rom: Box<[u8; 0x8000]>,
    ram: Box<[u8; 0x800]>,
    ym: Opn,
    psg: Psg,
    command: Latch,
    answer: Latch,
    nmi_open: bool,
    nmi_fell: bool,
}

impl Sound {
    fn status(&self) -> u8 {
        u8::from(self.command.waits) | u8::from(self.answer.waits) << 1
    }

    /// A change of what makes the NMI: a command waits and the gate is open.
    fn nmi_from(&mut self, change: impl FnOnce(&mut Self)) {
        let before = self.command.waits && self.nmi_open;
        change(self);
        self.nmi_fell |= !before && self.command.waits && self.nmi_open;
    }
}

impl Bus for Sound {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0..=0x7FFF => self.rom[usize::from(address)],
            0x8000..=0x87FF => self.ram[usize::from(address & 0x7FF)],
            0xA000 | 0xA001 => self.ym.read(address as u8 & 1, at),
            0xD000 => {
                self.command.waits = false;
                self.command.value
            }
            0xD800 if self.daikaiju => 1 << u8::from(self.command.waits),
            0xD800 => self.status(),
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x8000..=0x87FF => self.ram[usize::from(address & 0x7FF)] = value,
            0xA000 | 0xA001 => self.ym.write(address as u8 & 1, value, at),
            0xC000 => self.psg.address(value),
            0xC001 => self.psg.write(value, at),
            0xD000 => self.answer = Latch { value, waits: true },
            0xD400 => self.nmi_open = false,
            0xD800 => self.nmi_from(|s| s.nmi_open = true),
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.ym.irq(at)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.ym.chip.irq() { at } else { self.ym.next() }
    }

    fn nmi(&mut self, _at: u64) -> bool {
        std::mem::take(&mut self.nmi_fell)
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.nmi_fell { at } else { u64::MAX }
    }
}

struct Main {
    rom: Box<[u8; 0x1_8000]>,
    ram: Box<[u8; 0x2000]>,
    map: Box<[u8; 0x2000]>,
    columns: Box<[u8; 0x400]>,
    objects: Box<[u8; 0x400]>,
    bank: u8,
    ports: [u8; 8],
    mcu: Taito68705,
    sound_cpu: Side,
    sound: Sound,
    lines: Lines,
}

impl Main {
    fn sound_to(&mut self, at: u64) {
        self.sound_cpu.run("audiocpu", &mut self.sound, at / 2);
    }
}

impl Map for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0x7FFF => self.rom[a],
            0x8000..=0x9FFF => {
                self.rom[0x8000 + usize::from(self.bank & 7) * 0x2000 + (a & 0x1FFF)]
            }
            0xA000..=0xBFFF => self.ram[a & 0x1FFF],
            0xC000..=0xDFFF => self.map[a & 0x1FFF],
            0xE000..=0xE3FF => self.columns[a & 0x3FF],
            0xE400..=0xE7FF => self.objects[a & 0x3FF],
            0xE803 => {
                let (to_mcu, to_main) = self.mcu.flags(at);
                let sound = u8::from(self.sound.daikaiju) << 4;
                self.ports[3] | u8::from(!to_mcu) | u8::from(!to_main) << 1 | sound
            }
            0xE800..=0xE807 => self.ports[a & 7],
            0xEC00 => {
                self.sound_to(at);
                self.sound.answer.waits = false;
                self.sound.answer.value
            }
            0xEC01 => {
                self.sound_to(at);
                self.sound.status()
            }
            0xEE00 => self.mcu.read(at),
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0xA000..=0xBFFF => self.ram[a & 0x1FFF] = value,
            0xC000..=0xDFFF => self.map[a & 0x1FFF] = value,
            0xE000..=0xE3FF => self.columns[a & 0x3FF] = value,
            0xE400..=0xE7FF => self.objects[a & 0x3FF] = value,
            0xEA00 => self.bank = value,
            0xEC00 => {
                self.sound_to(at);
                self.sound.nmi_from(|s| s.command = Latch { value, waits: true });
            }
            0xEE00 => self.mcu.write(value, at),
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

/// The board.
pub struct Squad {
    cpu: Cpu,
    main: Main,
    now: u64,
    chars: Sheet,
    sprites: Sheet,
    colours: Vec<[u8; 4]>,
    picture: Picture,
}

impl Squad {
    /// A column of 32 tiles, number `which` of the map, with its top at `y` and wrapped round, of those
    /// whose colour `seen` lets through.
    fn column(&mut self, which: u8, x: i32, y: i32, seen: impl Fn(u8) -> bool) {
        let x = x & 0xFF;
        for row in 0..32 {
            let i = (usize::from(which) * 64 + row * 2) & 0x1FFF;
            let [code, flags] = [self.main.map[i], self.main.map[i + 1]];
            if !seen(flags >> 4) {
                continue;
            }
            let t = Tile {
                code: usize::from(code) | usize::from(flags & 15) << 8,
                pen: u16::from(flags >> 4) * 16,
                clear: 1 << 15,
                ..Tile::default()
            };
            let y = (y + row as i32 * 8) & 0xFF;
            self.picture.tile(VIEW, &self.chars, t, x, y);
            if x > 248 {
                self.picture.tile(VIEW, &self.chars, t, x - 256, y);
            }
        }
    }

    /// Land Sea Air Squad's layers of 32 columns that move as one.
    fn layer(&mut self, from: usize) {
        let [y, x] = [0, 3].map(|i| i32::from(self.main.columns[from + i]));
        for n in 0..32 {
            self.column(self.main.columns[from + n * 4 + 1], x + n as i32 * 8, -y, |_| true);
        }
    }

    /// Daikaiju's columns: those that follow each other with the same mark move together, but for
    /// those after a mark of 1. `top` has only the colour that is in front of the objects.
    fn columns(&mut self, top: bool) {
        let mut before = None;
        let mut groups = [[0; 4]; 256];
        for (g, c) in groups.iter_mut().zip(self.main.columns.as_chunks::<4>().0) {
            *g = *c;
        }
        let mut from = 0;
        while let Some(&[_, _, mark, first_x]) = groups.get(from) {
            let end = from + groups[from..].iter().take_while(|c| c[2] == mark).count();
            if mark & 1 != 0 {
                before = Some(mark);
                from += 1;
                continue;
            }
            for (n, &c) in groups[from..end].iter().enumerate() {
                let [y, which, _, x] = c;
                if c == [0; 4] {
                    continue;
                }
                let along = if before != Some(1) && n > 0 { i32::from(first_x) } else { 0 };
                self.column(which, i32::from(x) + along, -i32::from(y), |c| (c == 13) == top);
            }
            before = Some(mark);
            from = end;
        }
    }

    fn objects(&mut self) {
        let n = if self.main.sound.daikaiju { 0x400 } else { 0x200 };
        for o in self.main.objects[..n].as_chunks::<4>().0.iter().rev() {
            let [y, flags, code, x] = *o;
            let t = Tile {
                code: usize::from(code) | usize::from(flags & 0x30) << 4,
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

impl Board for Squad {
    const PORTS: &'static [&'static str] =
        &["DSWA", "DSWB", "DSWC", "MCU", "P1", "P2", "START", "SERVICE"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let [chars, _] = taito_sheets(region(set, "gfx1")?, true);
        let [_, sprites] = taito_sheets(region(set, "gfx2")?, true);
        Ok(Self {
            cpu: crate::z80::power_on(),
            main: Main {
                rom: fixed(region(set, "maincpu")?),
                ram: Box::new([0; 0x2000]),
                map: Box::new([0; 0x2000]),
                columns: Box::new([0; 0x400]),
                objects: Box::new([0; 0x400]),
                bank: 0,
                ports: [0xFF; 8],
                mcu: Taito68705::new(region(set, "bmcu:mcu")?, HALF, CLOCK),
                sound_cpu: Side::default(),
                sound: Sound {
                    daikaiju: set.desc.shortname == "daikaiju",
                    rom: fixed(region(set, "audiocpu")?),
                    ram: Box::new([0; 0x800]),
                    ym: Opn::new(HALF),
                    psg: Psg::ym2149(HALF),
                    command: Latch::default(),
                    answer: Latch::default(),
                    nmi_open: false,
                    nmi_fell: false,
                },
                lines: Lines::default(),
            },
            now: 0,
            chars,
            sprites,
            colours: rgb444_proms(region(set, "proms")?, 512),
            picture: Picture::new(256, 256),
        })
    }

    fn grid(&self) -> Grid {
        Grid::hz(60)
    }

    fn summary(&self) -> &'static str {
        "Taito LSA Squad (Z80 at 6 MHz, Z80 at 3 MHz, MC68705P5, YM2203, YM2149)"
    }

    fn reset(&mut self) {
        self.cpu.reset();
        let m = &mut self.main;
        m.lines = Lines::default();
        m.bank = 0;
        m.mcu.reset();
        m.sound_cpu.cpu.reset();
        let s = &mut m.sound;
        s.ym.chip.reset();
        s.psg.reset(self.now / 2);
        s.command = Latch::default();
        s.answer = Latch::default();
        (s.nmi_open, s.nmi_fell) = (false, false);
    }

    fn frame(&mut self, io: &Frame<'_>) {
        self.main.ports = std::array::from_fn(|i| io.ports[i] as u8);
        self.main.lines.once |= io.vblank();
        self.now = self.grid().at(CLOCK, io.index, 1, 1);
        io.run(&mut self.cpu, &mut On(&mut self.main), self.now);
        self.main.mcu.run_to(self.now);
        self.main.sound_to(self.now);
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        self.picture.fill(511);
        if self.main.sound.daikaiju {
            self.columns(false);
            self.objects();
            self.columns(true);
        } else {
            self.layer(0);
            self.layer(0x80);
            self.objects();
            self.layer(0x100);
        }
        self.picture.show(VIEW, &self.colours, self.main.bank & 0x10 != 0, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        let s = &mut self.main.sound;
        s.ym.run_to(self.now / 2);
        s.ym.mix(mixer, 0.63, 0.12);
        s.psg.run_to(self.now / 2);
        s.psg.mix(mixer, 0.12);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.main.ram[..]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"LSAS", 1, |io, _| {
            self.cpu.state(io);
            self.now.state(io);
            let m = &mut self.main;
            m.ram.state(io);
            m.map.state(io);
            m.columns.state(io);
            m.objects.state(io);
            m.bank.state(io);
            m.mcu.state(io);
            m.sound_cpu.state(io);
            m.lines.state(io);
            let s = &mut m.sound;
            s.ram.state(io);
            s.ym.state(io);
            s.psg.state(io);
            for l in [&mut s.command, &mut s.answer] {
                l.value.state(io);
                l.waits.state(io);
            }
            s.nmi_open.state(io);
            s.nmi_fell.state(io);
        });
    }
}
