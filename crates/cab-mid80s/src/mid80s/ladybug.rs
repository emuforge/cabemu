//! Lady Bug, Snap Jack, Cosmic Avenger and Dorodon (Universal 8106): a Z80 at 4 MHz without a
//! VBLANK interrupt, two SN76489s, one tile layer whose rows scroll, and sprites of 8 and 16
//! pixels. The coin switches are the CPU's interrupts. From `universal/ladybug.cpp` and
//! `ladybug_video.cpp` (MAME 0.289, BSD-3-Clause, Nicola Salmoria).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::shared::colors::{level, weights};
use super::shared::gfx::{Bitmap, Clip, Draw, Gfx, Layout, Skip, draw_map, steps};
use super::shared::inputs::{Dip, Dips, Inputs, PORTS};
use super::shared::machine::{Board, Frame, Machine};
use super::shared::roms::{name_in, take};
use super::shared::sound::Sn;
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput};

/// The board's identifier.
pub const DRIVER_ID: &str = "ladybug";

const CLOCK: u64 = 4_000_000;
/// Pixels a second (9.828 MHz / 2) over those of a frame.
pub const RATE: (u64, u64) = (4_914_000, 312 * 262);

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Universal Lady Bug", create };

/// The board's sets.
pub static SETS: &[&RomSetDesc] = &[
    &super::ladybug_roms::LADYBUG,
    &super::ladybug_roms::SNAPJACK,
    &super::ladybug_roms::CAVENGER,
    &super::ladybug_roms::DORODON,
];

const PORT_TABLE: &str = include_str!("ladybug_ports.tsv");
const TAGS: [&str; 8] = ["IN0", "IN1", "DSW0", "DSW1", "IN2", "COIN", "CONTP1", "CONTP2"];
const IN0: usize = 0;
const IN1: usize = 1;
const DSW0: usize = 2;
const COIN: usize = 5;
const CONTP1: usize = 6;
const CONTP2: usize = 7;

struct Ram {
    work: Box<[u8; 0x1000]>,
    sprites: Box<[u8; 0x400]>,
    tiles: Box<[u8; 0x800]>,
    flip: bool,
    irq: bool,
    nmi: bool,
    coins: u8,
}

forge_state::state_struct!(Ram { work, sprites, tiles, flip, irq, nmi, coins });

impl Ram {
    fn new() -> Self {
        Self {
            work: Box::new([0; 0x1000]),
            sprites: Box::new([0; 0x400]),
            tiles: Box::new([0; 0x800]),
            flip: false,
            irq: false,
            nmi: false,
            coins: 0,
        }
    }
}

struct Lines<'a> {
    rom: &'a [u8],
    opcodes: &'a [u8],
    ram: &'a mut Ram,
    sn: &'a mut [Sn; 2],
    ports: &'a [u8; PORTS],
    frame: Frame,
    /// The last cycle of VBLANK, and the first of the next one.
    active: (u64, u64),
}

impl Bus for Lines<'_> {
    #[inline]
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        match self.opcodes.get(usize::from(address)) {
            Some(&v) => v,
            None => self.read(address, at),
        }
    }

    #[inline]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        if let Some(&v) = self.rom.get(usize::from(address)) {
            return v;
        }
        let a = usize::from(address);
        match address {
            0x6000..=0x6FFF => self.ram.work[a & 0xFFF],
            0xD000..=0xD7FF => self.ram.tiles[a & 0x7FF],
            0x9001 => {
                // Taken at the start of the read cycle, as MAME does. The CPU and the video have
                // crystals of their own, so nothing fixes their phase.
                let t = at - 1;
                let blank = t <= self.active.0 || t >= self.active.1;
                self.ports[IN1] & 0x3F | if blank { 0x80 } else { 0x40 }
            }
            0x9000..=0x9003 => self.ports[a & 3],
            0xE000 => self.ports[4],
            _ => 0,
        }
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0x6000..=0x6FFF => self.ram.work[a & 0xFFF] = value,
            0x7000..=0x73FF => self.ram.sprites[a & 0x3FF] = value,
            0xD000..=0xD7FF => self.ram.tiles[a & 0x7FF] = value,
            0xA000 => self.ram.flip = value & 1 != 0,
            0xB000..=0xCFFF => {
                let at = self.frame.on_chip(at, CLOCK, CLOCK);
                self.sn[(a - 0xB000) >> 12].write(value, at);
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

    #[inline]
    fn int(&mut self, _at: u64) -> bool {
        self.ram.irq
    }

    #[inline]
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.ram.irq { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.ram.irq = false;
        0xFF
    }

    #[inline]
    fn nmi(&mut self, _at: u64) -> bool {
        std::mem::take(&mut self.ram.nmi)
    }

    #[inline]
    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.ram.nmi { at } else { u64::MAX }
    }
}

struct LadyBug {
    rom: Vec<u8>,
    opcodes: Vec<u8>,
    tiles: Gfx,
    large: Gfx,
    small: Gfx,
    palette: Vec<[u8; 4]>,
    /// The sticks are read through both input ports (Lady Bug's own port table).
    shared_sticks: bool,
    cpu: Cpu,
    ram: Ram,
    sn: [Sn; 2],
}

/// The 32 tile pens, then the sprites' 64.
fn colors(prom: &[u8]) -> Vec<[u8; 4]> {
    let w = weights([470.0, 220.0], 470.0);
    let rgb: Vec<[u8; 4]> = prom[..0x20]
        .iter()
        .map(|v| {
            let of = |a: u8, b: u8| level(&w, (!v >> a & 1) | (!v >> b & 1) << 1);
            [of(0, 5), of(2, 6), of(4, 7), 0xFF]
        })
        .collect();
    let tiles = (0..0x20usize).map(|i| (i << 3 & 0x18) | (i >> 2 & 7));
    let sprites = |shift: u8| {
        prom[0x20..0x40].iter().map(move |v| usize::from((v >> shift & 15).reverse_bits() >> 4))
    };
    tiles.chain(sprites(0)).chain(sprites(4)).map(|i| rgb[i]).collect()
}

impl LadyBug {
    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let mut rom = take(set, "maincpu")?;
        rom.truncate(0x6000);
        let opcodes = match set.region("user1") {
            // Dorodon's opcodes go through two 4-bit PROMs, the high half's after the low one's.
            Some(t) => {
                rom.iter().map(|&v| usize::from(v)).map(|v| t[v] & 15 | t[v + 0x100] << 4).collect()
            }
            None => rom.clone(),
        };
        let (x, y) = (steps(7, 8, -1), steps(0, 8, 8));
        let tiles = Layout { w: 8, h: 8, count: 512, planes: &[0, 0x8000], x: &x, y: &y, step: 64 };
        let gfx2 = take(set, "gfx2")?;
        let x: Vec<usize> = [steps(0, 8, 2), steps(128, 8, 2)].concat();
        let y: Vec<usize> = [steps(368, 8, -16), steps(112, 8, -16)].concat();
        let large = Layout { w: 16, h: 16, count: 128, planes: &[1, 0], x: &x, y: &y, step: 512 };
        let small =
            Layout { w: 8, h: 8, count: 512, planes: &[1, 0], x: &x, y: &y[8..], step: 128 };
        Ok(Self {
            opcodes,
            rom,
            tiles: Gfx::decode(&take(set, "gfx1")?, &tiles),
            large: Gfx::decode(&gfx2, &large),
            small: Gfx::decode(&gfx2, &small),
            palette: colors(&take(set, "proms")?),
            shared_sticks: name_in(set, SETS) == "ladybug",
            cpu: crate::z80::power_on(),
            ram: Ram::new(),
            sn: chips(),
        })
    }
}

fn chips() -> [Sn; 2] {
    [Sn::new(CLOCK, 0.5), Sn::new(CLOCK, 0.5)]
}

impl Board for LadyBug {
    fn summary(&self) -> String {
        "Universal 8106: Z80 at 4 MHz, 2x SN76489".to_owned()
    }

    fn run(&mut self, frame: Frame, ports: &[u8; PORTS], _pads: &FrameInput) {
        let (_, end) = frame.cycles(CLOCK);
        let mut ports = *ports;
        if self.shared_sticks {
            // An upright cabinet has one stick for both players.
            let second = if ports[DSW0] & 0x20 != 0 { CONTP2 } else { CONTP1 };
            ports[IN0] = ports[IN0] & 0xE0 | ports[CONTP1] & 0x1F;
            ports[IN1] = ports[IN1] & 0xE0 | ports[second] & 0x1F;
        }
        let closed = ports[COIN] & !self.ram.coins;
        self.ram.coins = ports[COIN];
        self.ram.nmi |= closed & 1 != 0;
        self.ram.irq |= closed & 2 != 0;
        let mut bus = Lines {
            rom: &self.rom,
            opcodes: &self.opcodes,
            ram: &mut self.ram,
            sn: &mut self.sn,
            ports: &ports,
            frame,
            active: (frame.part(CLOCK, 70, 262), end),
        };
        crate::trace::run_z80(&mut self.cpu, &mut bus, end);
    }

    fn mix(&mut self, frame: Frame, mixer: &mut AudioMixer) {
        let end = frame.chip_end(CLOCK);
        for sn in &mut self.sn {
            sn.finish(end, mixer);
        }
    }

    fn draw(&mut self, bitmap: &mut Bitmap) {
        bitmap.fill(0);
        let clip = bitmap.clip;
        let (ram, flip) = (&self.ram, self.ram.flip);
        for line in (clip.y0 >> 3)..=(clip.y1 >> 3) {
            let row = line as usize;
            let scroll = i32::from(ram.tiles[(row & 3) << 5 | row >> 2]);
            let clip = Clip { y0: line * 8, y1: line * 8 + 7, ..clip };
            draw_map(bitmap, &self.tiles, clip, (32, 32), (scroll, 0), |col, row| {
                let i = row * 32 + col;
                let attr = usize::from(ram.tiles[i + 0x400]);
                Some(Draw {
                    code: usize::from(ram.tiles[i]) + ((attr & 8) << 5),
                    base: ((attr & 7) << 2) as u16,
                    flip_x: false,
                    flip_y: false,
                    x: 0,
                    y: 0,
                    skip: Skip::Pen(0),
                })
            });
        }
        for block in (0x80..=0x380).rev().step_by(0x40) {
            let entries = ram.sprites[block..block + 0x40].as_chunks::<4>().0;
            let used = entries.iter().position(|s| s[0] == 0).unwrap_or(entries.len());
            for s in entries[..used].iter().rev().filter(|s| s[0] & 0x80 != 0) {
                let big = s[0] & 0x40 != 0;
                let code = usize::from(s[1]) | usize::from(s[2] & 0x10) << 4;
                let size = if big { 16 } else { 8 };
                let x = i32::from(s[3]);
                let y = (block >> 2) as i32 | i32::from(s[0] & 15);
                let y = if big { y - 8 } else { y };
                let (x, y) = if flip { (256 - size - x, 256 - size - y) } else { (x, y) };
                bitmap.draw(
                    if big { &self.large } else { &self.small },
                    clip,
                    Draw {
                        code: if big { code >> 2 } else { code },
                        base: 0x20 + (u16::from(s[2] & 15) << 2),
                        flip_x: (s[0] & 0x20 != 0) != flip,
                        flip_y: (s[0] & 0x10 != 0) != flip,
                        x,
                        y,
                        skip: Skip::Pen(0),
                    },
                );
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
        self.ram = Ram::new();
        self.sn = chips();
    }

    fn set_speed(&mut self, frame: Frame) {
        self.cpu.set_cycles(frame.part(CLOCK, 0, 1));
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.ram.state(io);
        self.sn.state(io);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.ram.work[..]
    }
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let name = name_in(set, SETS);
    let dip = |port, mask| Dip { port, mask };
    let maze = matches!(name, "ladybug" | "dorodon");
    let dips = Dips {
        banks: [Some(DSW0), Some(3)],
        free_play: maze.then_some((dip(DSW0, 0x40), 0)),
        difficulty: Some((dip(DSW0, 0x03), [3, 3, 2, 1, 0])),
    };
    let inputs = Inputs::new(PORT_TABLE, name, &TAGS, dips).four_way(maze);
    let bitmap = Bitmap::new(256, 256, Clip { x0: 8, x1: 247, y0: 32, y1: 223 });
    Ok(Box::new(Machine::new(set.desc, LadyBug::new(set)?, inputs, config, RATE, bitmap, *b"LBUG")))
}
