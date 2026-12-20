//! Mr. Do! (Universal 8201): a Z80 at 4.1 MHz, two SN76489s, two tile layers of which the rear
//! one scrolls, and 64 sprites. From `universal/mrdo.cpp` and `mrdo_v.cpp` (MAME 0.289,
//! BSD-3-Clause, Nicola Salmoria).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::shared::gfx::{Bitmap, Clip, Draw, Gfx, Layout, Skip, draw_map, steps};
use super::shared::inputs::{Dip, Dips, Inputs, PORTS};
use super::shared::machine::{Board, Frame, Machine};
use super::shared::roms::{name_in, take};
use super::shared::sound::Sn;
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput};

/// The board's identifier.
pub const DRIVER_ID: &str = "mrdo";

/// The CPU's and the sound chips' clock: 8.2 MHz halved.
const CLOCK: u64 = 4_100_000;
/// Pixels a second (19.6 MHz / 4) over those of a frame.
pub const RATE: (u64, u64) = (4_900_000, 312 * 262);

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Universal Mr. Do!", create };

/// The board's sets.
pub static SETS: &[&RomSetDesc] =
    &[&super::mrdo_roms::MRDO, &super::mrdo_roms::MRDOT, &super::mrdo_roms::MRDOFIX];

const PORT_TABLE: &str = include_str!("mrdo_ports.tsv");

/// What the PAL at U001 answers with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pal {
    /// Universal's: the byte after the one that the game read from its table and wrote to the
    /// front layer, which is the one it compares the answer with. The PAL's own feedback terms
    /// are not known.
    Table,
    /// Taito's: its equations, as MAME has them from the dump.
    Taito,
}

struct Ram {
    work: Box<[u8; 0x1000]>,
    back: Box<[u8; 0x800]>,
    front: Box<[u8; 0x800]>,
    sprites: [u8; 0x100],
    scroll_x: u8,
    scroll_y: u8,
    flip: bool,
    irq: bool,
    /// The last address below $8000 that was read as data.
    table: u16,
    pal: u8,
}

forge_state::state_struct!(Ram {
    work,
    back,
    front,
    sprites,
    scroll_x,
    scroll_y,
    flip,
    irq,
    table,
    pal
});

impl Ram {
    fn new() -> Self {
        Self {
            work: Box::new([0; 0x1000]),
            back: Box::new([0; 0x800]),
            front: Box::new([0; 0x800]),
            sprites: [0; 0x100],
            scroll_x: 0,
            scroll_y: 0,
            flip: false,
            irq: false,
            table: 0,
            pal: 0xFF,
        }
    }
}

/// Taito's PAL16R6 at U001 after a write of `data`.
fn taito_pal(data: u8) -> u8 {
    let is = |mask: u8, value: u8| data & mask == value;
    // Data bits 0 to 7 are pins 9 to 2; pin 7 (bit 2) is in no term.
    let t1 = is(0xFB, 0xA1);
    let t2 = is(0xFB, 0x32);
    let t3 = is(0xFB, 0xC9);
    let t4 = is(0xFB, 0x6B);
    let mut low = 0;
    for (term, pins) in [(t1, 0x3E), (t2, 0x04), (t3, 0x68), (t4, 0x40)] {
        if term {
            low |= pins;
        }
    }
    !low
}

struct Lines<'a> {
    rom: &'a [u8],
    ram: &'a mut Ram,
    sn: &'a mut [Sn; 2],
    ports: &'a [u8; PORTS],
    frame: Frame,
    kind: Pal,
}

impl Bus for Lines<'_> {
    #[inline]
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        match self.rom.get(usize::from(address)) {
            Some(&v) => v,
            None => self.read(address, at),
        }
    }

    #[inline]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if let Some(&v) = self.rom.get(usize::from(address)) {
            self.ram.table = address;
            return v;
        }
        let a = usize::from(address);
        match address {
            0xE000..=0xEFFF => self.ram.work[a & 0xFFF],
            0x8000..=0x87FF => self.ram.back[a & 0x7FF],
            0x8800..=0x8FFF => self.ram.front[a & 0x7FF],
            0x9803 => self.ram.pal,
            0xA000..=0xA003 => self.ports[a & 3],
            _ => 0,
        }
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0xE000..=0xEFFF => self.ram.work[a & 0xFFF] = value,
            0x8000..=0x87FF => self.ram.back[a & 0x7FF] = value,
            0x8800..=0x8FFF => {
                self.ram.front[a & 0x7FF] = value;
                self.ram.pal = match self.kind {
                    Pal::Table => self.rom[(usize::from(self.ram.table) + 1) & 0x7FFF],
                    Pal::Taito => taito_pal(value),
                };
            }
            0x9000..=0x90FF => self.ram.sprites[a & 0xFF] = value,
            0x9800 => self.ram.flip = value & 1 != 0,
            0x9801 | 0x9802 => {
                let at = self.frame.on_chip(at, CLOCK, CLOCK);
                self.sn[a - 0x9801].write(value, at);
            }
            0xF000..=0xF7FF => self.ram.scroll_x = value,
            0xF800..=0xFFFF => self.ram.scroll_y = value,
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
}

struct MrDo {
    rom: Vec<u8>,
    kind: Pal,
    back: Gfx,
    front: Gfx,
    sprites: Gfx,
    palette: Vec<[u8; 4]>,
    cpu: Cpu,
    ram: Ram,
    sn: [Sn; 2],
}

/// The levels of the four bits that drive each colour: resistors of 150, 120, 100 and 75 ohms
/// with a diode's drop and 220 ohms to ground.
fn levels() -> [u8; 16] {
    let mut pot = [0f32; 16];
    for (i, p) in pot.iter_mut().enumerate() {
        let par: f32 = [150f32, 120.0, 100.0, 75.0]
            .iter()
            .enumerate()
            .filter(|&(b, _)| i >> b & 1 != 0)
            .map(|(_, r)| 1.0 / r)
            .sum();
        if par > 0.0 {
            *p = 220.0 / (220.0 + 1.0 / par) - 0.7;
        }
    }
    pot.map(|p| (255.0 * p / pot[15]).max(0.0) as u8)
}

/// The 256 tile pens, then 64 sprite pens that the lookup PROM points at tile pens.
fn colors(prom: &[u8]) -> Vec<[u8; 4]> {
    let levels = levels();
    let mut out: Vec<[u8; 4]> = (0..0x100usize)
        .map(|i| {
            let low = prom[((i >> 3) & 0x1C) + (i & 3) + 0x20];
            let high = prom[(i & 0x1C) + (i & 3)];
            let of = |s: u32| levels[usize::from((low >> s & 3) | (high >> s & 3) << 2)];
            [of(0), of(2), of(4), 0xFF]
        })
        .collect();
    for i in 0..0x40 {
        let v = prom[0x40 + (i & 0x1F)] >> if i & 0x20 != 0 { 4 } else { 0 } & 15;
        out.push(out[usize::from(v + ((v & 0x0C) << 3))]);
    }
    out
}

impl MrDo {
    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let tiles = |rom: &[u8]| {
            let (x, y) = (steps(7, 8, -1), steps(0, 8, 8));
            let l = Layout { w: 8, h: 8, count: 512, planes: &[0, 0x8000], x: &x, y: &y, step: 64 };
            Gfx::decode(rom, &l)
        };
        let x: Vec<usize> = [3, 11, 19, 27].iter().flat_map(|&b| steps(b, 4, -1)).collect();
        let y = steps(0, 16, 32);
        let sprites = Layout { w: 16, h: 16, count: 128, planes: &[4, 0], x: &x, y: &y, step: 512 };
        let mut rom = take(set, "maincpu")?;
        rom.truncate(0x8000);
        Ok(Self {
            rom,
            kind: if name_in(set, SETS) == "mrdo" { Pal::Table } else { Pal::Taito },
            back: tiles(&take(set, "gfx2")?),
            front: tiles(&take(set, "gfx1")?),
            sprites: Gfx::decode(&take(set, "gfx3")?, &sprites),
            palette: colors(&take(set, "proms")?),
            cpu: crate::z80::power_on(),
            ram: Ram::new(),
            sn: chips(),
        })
    }
}

fn chips() -> [Sn; 2] {
    [Sn::new(CLOCK, 0.5), Sn::new(CLOCK, 0.5)]
}

fn layer(bitmap: &mut Bitmap, gfx: &Gfx, ram: &[u8; 0x800], scroll: (i32, i32)) {
    let clip = bitmap.clip;
    draw_map(bitmap, gfx, clip, (32, 32), scroll, |col, row| {
        let i = row * 32 + col;
        let attr = usize::from(ram[i]);
        Some(Draw {
            code: usize::from(ram[i + 0x400]) + ((attr & 0x80) << 1),
            base: ((attr & 0x3F) << 2) as u16,
            flip_x: false,
            flip_y: false,
            x: 0,
            y: 0,
            skip: if attr & 0x40 != 0 { Skip::Nothing } else { Skip::Pen(0) },
        })
    });
}

impl Board for MrDo {
    fn summary(&self) -> String {
        "Universal 8201: Z80 at 4.1 MHz, 2x SN76489".to_owned()
    }

    fn run(&mut self, frame: Frame, ports: &[u8; PORTS], _pads: &FrameInput) {
        let (start, end) = frame.cycles(CLOCK);
        if start >= 0 {
            self.ram.irq = true;
        }
        let mut bus = Lines {
            rom: &self.rom,
            ram: &mut self.ram,
            sn: &mut self.sn,
            ports,
            frame,
            kind: self.kind,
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
        let ram = &self.ram;
        // The front layer and the sprites turn with the screen; the rear one's vertical scroll
        // does not.
        let y = if ram.flip { ram.scroll_y.wrapping_neg() } else { ram.scroll_y };
        layer(bitmap, &self.back, &ram.back, (i32::from(ram.scroll_x), i32::from(y)));
        layer(bitmap, &self.front, &ram.front, (0, 0));
        for s in ram.sprites.as_chunks::<4>().0.iter().rev().filter(|s| s[1] != 0) {
            let (x, y) = (i32::from(s[3]), 256 - i32::from(s[1]));
            // The whole picture is turned at the end, which the sprites' places already allow for.
            let (x, y) = if ram.flip { (240 - x, 240 - y) } else { (x, y) };
            bitmap.draw(
                &self.sprites,
                clip,
                Draw {
                    code: usize::from(s[0]),
                    base: 0x100 + (u16::from(s[2] & 0x0F) << 2),
                    flip_x: (s[2] & 0x10 != 0) != ram.flip,
                    flip_y: (s[2] & 0x20 != 0) != ram.flip,
                    x,
                    y,
                    skip: Skip::Pen(0),
                },
            );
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
    let dip = |port, mask| Dip { port, mask };
    let dips = Dips {
        banks: [Some(2), Some(3)],
        free_play: Some((dip(3, 0xFF), 0)),
        difficulty: Some((dip(2, 0x03), [3, 3, 2, 1, 0])),
    };
    let tags = ["P1", "P2", "DSW1", "DSW2"];
    let inputs = Inputs::new(PORT_TABLE, name_in(set, SETS), &tags, dips).four_way(true);
    let bitmap = Bitmap::new(256, 256, Clip { x0: 8, x1: 247, y0: 32, y1: 223 });
    Ok(Box::new(Machine::new(set.desc, MrDo::new(set)?, inputs, config, RATE, bitmap, *b"MRDO")))
}
