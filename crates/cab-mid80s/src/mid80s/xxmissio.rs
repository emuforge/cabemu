//! UPL's XX Mission: two Z80s at 3 MHz that see each other's RAM, two YM2203s, two tile layers and
//! 64 sprites on a picture of 512 by 192 narrow pixels. From `upl/xxmissio.cpp` (MAME 0.289,
//! BSD-3-Clause, Uki).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::nova2001::color;
use super::shared::gfx::{Bitmap, Clip, Draw, Gfx, Layout, Skip, draw_map, steps};
use super::shared::inputs::{Dip, Dips, Inputs, PORTS};
use super::shared::machine::{Board, Frame, Machine};
use super::shared::opn::Opn;
use super::shared::roms::take;
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput};

/// The board's identifier.
pub const DRIVER_ID: &str = "upl_xxmissio";
/// Both CPUs' clock: 12 MHz / 4.
const CLOCK: u64 = 3_000_000;
const OPN: u64 = CLOCK / 2;
/// Frames a second, as [`super::nova2001::RATE`].
pub const RATE: (u64, u64) = super::nova2001::RATE;
/// VBLANK's length in cycles: 2.5 ms, MAME's estimate.
const VBLANK: u64 = 7_500;
/// The second CPU's interrupts a second.
const TICKS: u64 = 120;

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "UPL XX Mission", create };

/// The board's set.
pub static SETS: &[&RomSetDesc] = &[&super::xxmissio_roms::XXMISSIO];

const PORT_TABLE: &str = include_str!("xxmissio_ports.tsv");
const TAGS: [&str; 4] = ["P1", "P2", "DSW1", "DSW2"];
const DSW1: usize = 2;

/// Status bits: what each CPU has told the other, and that its timer's interrupt is taken.
const TO_FIRST: u8 = 0x04;
const TO_SECOND: u8 = 0x08;
const SECOND_TOOK: u8 = 0x10;
const FIRST_TOOK: u8 = 0x20;

struct Ram {
    /// The first CPU's, then the second's: each sees its own at $E000 and the other at $F000.
    work: Box<[u8; 0x2000]>,
    front: Box<[u8; 0x800]>,
    rear: Box<[u8; 0x800]>,
    sprites: Box<[u8; 0x800]>,
    colors: Box<[u8; 0x300]>,
    scroll: [u8; 2],
    bank: u8,
    status: u8,
    flip: bool,
    irq: [bool; 2],
    /// Each YM2203's address latch.
    latch: [u8; 2],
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
    bank,
    status,
    flip,
    irq,
    latch,
    ticks
});

impl Ram {
    fn new() -> Self {
        Self {
            work: Box::new([0; 0x2000]),
            front: Box::new([0; 0x800]),
            rear: Box::new([0; 0x800]),
            sprites: Box::new([0; 0x800]),
            colors: Box::new([0; 0x300]),
            scroll: [0; 2],
            bank: 0,
            status: 0,
            flip: false,
            irq: [false; 2],
            latch: [0; 2],
            ticks: 0,
        }
    }

    /// The CPUs reach the rear layer with the scroll added to the column.
    const fn rear_at(&self, a: usize) -> usize {
        a & 0x7E0 | (a + (self.scroll[0] >> 3) as usize) & 0x1F
    }
}

struct Lines<'a> {
    second: bool,
    rom: &'a [u8],
    banks: &'a [u8],
    ram: &'a mut Ram,
    opn: &'a mut [Opn; 2],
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
    #[cold]
    fn read_device(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0x8000..=0x8003 => {
                let n = usize::from(address >> 1 & 1);
                match (address & 1, self.ram.latch[n], n) {
                    (1, r @ (14 | 15), 0) => self.ports[DSW1 + usize::from(r & 1)],
                    _ => self.opn[n].read(address, self.frame.on_chip(at, CLOCK, OPN)),
                }
            }
            0xA000 | 0xA001 => self.ports[usize::from(address & 1)],
            0xA002 => {
                let blank = at <= self.drawing + 1 || at > self.vblank;
                self.ram.status | if blank { 0 } else { 2 }
            }
            _ => 0,
        }
    }

    #[cold]
    fn write_device(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x8000..=0x8003 => {
                let n = usize::from(address >> 1 & 1);
                if address & 1 == 0 {
                    self.ram.latch[n] = value;
                } else if n == 1 && matches!(self.ram.latch[1], 14 | 15) {
                    self.ram.scroll[usize::from(self.ram.latch[1] & 1)] = value;
                }
                self.opn[n].write(address, value, self.frame.on_chip(at, CLOCK, OPN));
            }
            0x8006 if self.second => self.ram.bank = value & 7,
            0xA002 => match (self.second, value) {
                (false, 0x00) => self.ram.status |= FIRST_TOOK,
                (false, 0x40) => {
                    self.ram.status &= !TO_SECOND;
                    self.ram.irq[1] = true;
                }
                (false, 0x80) => self.ram.status |= TO_FIRST,
                (true, 0x00) => self.ram.status |= SECOND_TOOK,
                (true, 0x40) => self.ram.status |= TO_SECOND,
                (true, 0x80) => {
                    self.ram.status &= !TO_FIRST;
                    self.ram.irq[0] = true;
                }
                _ => {}
            },
            0xA003 => self.ram.flip = value & 1 != 0,
            0xD800..=0xDAFF => {
                let a = usize::from(address - 0xD800);
                self.ram.colors[a] = value;
                self.palette[a] = color(value);
            }
            _ => {}
        }
    }

    const fn work(&self, address: u16) -> usize {
        (address & 0x1FFF) as usize ^ if self.second { 0x1000 } else { 0 }
    }
}

impl Bus for Lines<'_> {
    #[inline]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        if let Some(&v) = self.rom.get(a) {
            return v;
        }
        match address {
            0x4000..=0x7FFF => {
                let at = (usize::from(self.ram.bank) * 0x4000) | (a & 0x3FFF);
                self.banks.get(at).copied().unwrap_or(0)
            }
            0xC000..=0xC7FF => self.ram.front[a & 0x7FF],
            0xC800..=0xCFFF => self.ram.rear[self.ram.rear_at(a & 0x7FF)],
            0xD000..=0xD7FF => self.ram.sprites[a & 0x7FF],
            0xD800..=0xDAFF => self.ram.colors[a - 0xD800],
            0xE000..=0xFFFF => self.ram.work[self.work(address)],
            _ => self.read_device(address, at),
        }
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0xC000..=0xC7FF => self.ram.front[a & 0x7FF] = value,
            0xC800..=0xCFFF => self.ram.rear[self.ram.rear_at(a & 0x7FF)] = value,
            0xD000..=0xD7FF => self.ram.sprites[a & 0x7FF] = value,
            0xE000..=0xFFFF => self.ram.work[self.work(address)] = value,
            _ => self.write_device(address, value, at),
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    #[inline]
    fn int(&mut self, at: u64) -> bool {
        if self.second {
            while at >= self.tick {
                self.ram.ticks += 1;
                self.tick = tick(self.ram.ticks, self.frame);
                self.ram.status &= !SECOND_TOOK;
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

struct Mission {
    rom: Vec<u8>,
    second_rom: Vec<u8>,
    banks: Vec<u8>,
    front: Gfx,
    sprites: Gfx,
    rear: Gfx,
    palette: Vec<[u8; 4]>,
    cpu: Cpu,
    second: Cpu,
    ram: Ram,
    opn: [Opn; 2],
}

fn chips() -> [Opn; 2] {
    std::array::from_fn(|_| Opn::new(OPN, 0.4, 0.15))
}

impl Mission {
    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let planes = [0, 1, 2, 3];
        let (x, y) = (steps(0, 16, 4), steps(0, 8, 64));
        let wide = [x.clone(), steps(512, 16, 4)].concat();
        let high = [y.clone(), steps(1_024, 8, 64)].concat();
        let chars = take(set, "chars_sprites")?;
        let tiles = take(set, "tiles")?;
        let sheet = |rom: &[u8]| {
            let count = rom.len() / 64;
            Gfx::decode(
                rom,
                &Layout { w: 16, h: 8, count, planes: &planes, x: &x, y: &y, step: 512 },
            )
        };
        let l = Layout {
            w: 32,
            h: 16,
            count: chars.len() / 256,
            planes: &planes,
            x: &wide,
            y: &high,
            step: 2_048,
        };
        Ok(Self {
            rom: take(set, "maincpu")?[..0x8000].to_vec(),
            second_rom: take(set, "sub")?[..0x4000].to_vec(),
            banks: take(set, "bankedroms")?,
            front: sheet(&chars),
            sprites: Gfx::decode(&chars, &l),
            rear: sheet(&tiles),
            palette: vec![[0, 0, 0, 0xFF]; 0x300],
            cpu: crate::z80::power_on(),
            second: crate::z80::power_on(),
            ram: Ram::new(),
            opn: chips(),
        })
    }
}

impl Board for Mission {
    fn summary(&self) -> String {
        String::from("UPL: 2x Z80 at 3 MHz, 2x YM2203")
    }

    fn run(&mut self, frame: Frame, ports: &[u8; PORTS], _pads: &FrameInput) {
        let (start, end) = frame.cycles(CLOCK);
        if frame.index > 0 {
            self.ram.status &= !FIRST_TOOK;
            self.ram.irq[0] = true;
        }
        let mut lines = Lines {
            second: false,
            rom: &self.rom,
            banks: &self.banks,
            tick: tick(self.ram.ticks, frame),
            ram: &mut self.ram,
            opn: &mut self.opn,
            palette: &mut self.palette,
            ports,
            frame,
            drawing: start.max(0) as u64 + VBLANK,
            vblank: end,
        };
        // The CPUs talk through the shared RAM, so the one that is behind always goes on.
        while self.cpu.cycles() < end {
            (lines.second, lines.rom) = (false, &self.rom);
            let until = (self.second.cycles() + 1).min(end);
            crate::trace::run_z80(&mut self.cpu, &mut lines, until);
            (lines.second, lines.rom) = (true, &self.second_rom);
            crate::trace::run_z80_as("sub", &mut self.second, &mut lines, self.cpu.cycles());
        }
    }

    fn mix(&mut self, frame: Frame, mixer: &mut AudioMixer) {
        for opn in &mut self.opn {
            opn.finish(frame.chip_end(OPN), mixer);
        }
    }

    fn draw(&mut self, bitmap: &mut Bitmap) {
        let clip = bitmap.clip;
        let ram = &self.ram;
        // The rear layer sits 2 pixels off, or 12 upside down.
        let off = if ram.flip { 12 } else { 2 };
        let scroll = (i32::from(ram.scroll[0]) * 2 - off, i32::from(ram.scroll[1]));
        draw_map(bitmap, &self.rear, clip, (32, 32), scroll, |col, row| {
            let i = row * 32 + col;
            let attr = ram.rear[i + 0x400];
            Some(Draw {
                code: usize::from(ram.rear[i]) | usize::from(attr & 0xC0) << 2,
                base: 0x200 | u16::from(attr & 15) << 4,
                flip_x: false,
                flip_y: false,
                x: 0,
                y: 0,
                skip: Skip::Nothing,
            })
        });
        for &[code, x, y, attr, ..] in ram.sprites.as_chunks::<32>().0 {
            // Upside down they sit 14 pixels off, and come in at the other side.
            let x = i32::from(x) * 2;
            let (x, other) = if ram.flip {
                (480 - ((474 - x) & 0x1FF), 0x200)
            } else {
                ((x - 8) & 0x1FF, -0x200)
            };
            let mut d = Draw {
                code: usize::from(code) | usize::from(attr & 0x40) << 2,
                base: u16::from(attr & 7) << 4,
                flip_x: attr & 0x10 != 0,
                flip_y: attr & 0x20 != 0,
                x,
                y: i32::from(y),
                skip: Skip::Pen(0),
            };
            bitmap.draw(&self.sprites, clip, d);
            if !(0..=0x1E0).contains(&x) {
                d.x += other;
                bitmap.draw(&self.sprites, clip, d);
            }
        }
        draw_map(bitmap, &self.front, clip, (32, 32), (0, 0), |col, row| {
            let i = row * 32 + col;
            Some(Draw {
                code: usize::from(ram.front[i]),
                base: 0x100 | u16::from(ram.front[i + 0x400] & 7) << 4,
                flip_x: false,
                flip_y: false,
                x: 0,
                y: 0,
                skip: Skip::Pen(0),
            })
        });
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
        self.opn = chips();
        self.palette.fill([0, 0, 0, 0xFF]);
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
        self.opn.state(io);
        if io.loading() {
            for (rgba, &v) in self.palette.iter_mut().zip(self.ram.colors.iter()) {
                *rgba = color(v);
            }
        }
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.ram.work[..]
    }
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let dips = Dips {
        banks: [Some(DSW1), Some(DSW1 + 1)],
        free_play: None,
        difficulty: Some((Dip { port: DSW1, mask: 0x10 }, [0x10, 0x10, 0x10, 0, 0])),
    };
    let inputs = Inputs::new(PORT_TABLE, "xxmissio", &TAGS, dips);
    let bitmap = Bitmap::new(512, 256, Clip { x0: 0, x1: 511, y0: 32, y1: 223 });
    let board = Mission::new(set)?;
    Ok(Box::new(Machine::new(set.desc, board, inputs, config, RATE, bitmap, *b"XXMI")))
}
