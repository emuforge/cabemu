//! Kyugo's boards: Gyrodine, Repulse, Flashgal, S.R.D. Mission, Legend and Airwolf. Two Z80s at
//! 3.072 MHz that share 2 KiB, two AY-3-8910s, a scrolling layer, sprites 16 tiles tall, and a
//! text layer whose unseen part holds sprites. From `orca/kyugo.cpp` (MAME 0.289, BSD-3-Clause,
//! Ernesto Corvi).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::shared::gfx::{Bitmap, Clip, Draw, Gfx, Layout, Skip, draw_map, steps};
use super::shared::inputs::{Dip, Dips, Inputs, PORTS};
use super::shared::machine::{Board, Frame, Machine};
use super::shared::roms::{name_in, take};
use super::shared::sound::Ay;
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput};

/// The board's identifier.
pub const DRIVER_ID: &str = "kyugo";
/// Both CPUs' clock: 18.432 MHz / 6.
const CLOCK: u64 = 3_072_000;
const AY: u64 = CLOCK / 2;
/// Pixels a second (18.432 MHz / 3) over those of a frame.
pub const RATE: (u64, u64) = (6_144_000, 396 * LINES);
const LINES: u64 = 260;

/// Cycles from the write that lets the second CPU go to its first fetch.
const START: u64 = 3;

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Kyugo", create };

/// The board's sets.
pub static SETS: &[&RomSetDesc] = &[
    &super::kyugo_roms::GYRODINE,
    &super::kyugo_roms::REPULSE,
    &super::kyugo_roms::FLASHGAL,
    &super::kyugo_roms::FLASHGALA,
    &super::kyugo_roms::SRDMISSN,
    &super::kyugo_roms::LEGEND,
    &super::kyugo_roms::AIRWOLF,
];

const PORT_TABLE: &str = include_str!("kyugo_ports.tsv");
const TAGS: [&str; 5] = ["P1", "P2", "SYSTEM", "DSW1", "DSW2"];

/// Where the second CPU finds things.
#[derive(Clone, Copy, Debug)]
struct Map {
    /// The page of the shared 2 KiB.
    shared: u16,
    /// The addresses of SYSTEM, P1 and P2.
    inputs: [u16; 3],
    /// The I/O ports of the two sound chips.
    ay: [u16; 2],
    /// RAM of its own at $8800.
    own_ram: bool,
}

const GYRODINE: Map =
    Map { shared: 0x4000, inputs: [0x8080, 0x8040, 0x8000], ay: [0x00, 0xC0], own_ram: false };
const REPULSE: Map =
    Map { shared: 0xA000, inputs: [0xC080, 0xC040, 0xC000], ay: [0x00, 0x40], own_ram: false };
const FLASHGALA: Map =
    Map { shared: 0xE000, inputs: [0xC040, 0xC080, 0xC0C0], ay: [0x40, 0x80], own_ram: false };
const SRDMISSN: Map =
    Map { shared: 0x8000, inputs: [0xF400, 0xF401, 0xF402], ay: [0x80, 0x84], own_ram: true };
const LEGEND: Map =
    Map { shared: 0xC000, inputs: [0xF800, 0xF801, 0xF802], ay: [0x80, 0x84], own_ram: false };

struct Ram {
    /// The rear layer, its attributes, the text layer and the sprites' two areas: $8000 to $A7FF.
    video: Box<[u8; 0x2800]>,
    shared: Box<[u8; 0x800]>,
    own: Box<[u8; 0x800]>,
    scroll_x: u16,
    scroll_y: u8,
    rear_bank: bool,
    text_color: bool,
    nmi_on: bool,
    /// The NMI was on when VBLANK began.
    armed: bool,
    flip: bool,
    nmi: bool,
    irq: bool,
    /// The second CPU runs, and the cycle it was let go at.
    running: bool,
    since: u64,
}

forge_state::state_struct!(Ram {
    video,
    shared,
    own,
    scroll_x,
    scroll_y,
    rear_bank,
    text_color,
    nmi_on,
    armed,
    flip,
    nmi,
    irq,
    running,
    since
});

impl Ram {
    fn new() -> Self {
        Self {
            video: Box::new([0; 0x2800]),
            shared: Box::new([0; 0x800]),
            own: Box::new([0; 0x800]),
            scroll_x: 0,
            scroll_y: 0,
            rear_bank: false,
            text_color: false,
            nmi_on: false,
            armed: false,
            flip: false,
            nmi: false,
            irq: false,
            running: false,
            since: 0,
        }
    }
}

struct First<'a> {
    rom: &'a [u8],
    ram: &'a mut Ram,
    /// The shared RAM is at $E000 as well as at $F000.
    twice: bool,
    /// The frame's last cycle.
    vblank: u64,
}

impl First<'_> {
    #[inline]
    const fn shares(&self, address: u16) -> bool {
        matches!(address >> 11, 0x1E) || self.twice && matches!(address >> 11, 0x1C)
    }
}

impl Bus for First<'_> {
    #[inline]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0x0000..=0x7FFF => self.rom[a],
            // Half of this RAM's data lines are not connected.
            0x9800..=0x9FFF => self.ram.video[a & 0x7FFF] | 0xF0,
            0x8000..=0xA7FF => self.ram.video[a & 0x7FFF],
            _ if self.shares(address) => self.ram.shared[a & 0x7FF],
            _ => 0,
        }
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        match address {
            0x8000..=0xA7FF => self.ram.video[a & 0x7FFF] = value,
            _ if self.shares(address) => self.ram.shared[a & 0x7FF] = value,
            0xA800 => self.ram.scroll_x = self.ram.scroll_x & 0x100 | u16::from(value),
            0xB000 => {
                self.ram.scroll_x = self.ram.scroll_x & 0xFF | u16::from(value & 1) << 8;
                self.ram.text_color = value & 0x20 != 0;
                self.ram.rear_bank = value & 0x40 != 0;
            }
            0xB800 => self.ram.scroll_y = value,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        let on = value & 1 != 0;
        match port & 7 {
            0 => {
                self.ram.nmi_on = on;
                if at <= self.vblank {
                    self.ram.armed = on;
                }
            }
            1 => self.ram.flip = on,
            2 => {
                if on && !self.ram.running {
                    self.ram.since = at + START;
                }
                self.ram.running = on;
            }
            _ => {}
        }
        0
    }

    #[inline]
    fn int(&mut self, _at: u64) -> bool {
        false
    }

    #[inline]
    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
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

struct Second<'a> {
    map: Map,
    rom: &'a [u8],
    ram: &'a mut Ram,
    ay: &'a mut [Ay; 2],
    ports: &'a [u8; PORTS],
    frame: Frame,
}

impl Bus for Second<'_> {
    #[inline]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        if address & 0xF800 == self.map.shared {
            return self.ram.shared[a & 0x7FF];
        }
        if address < 0x8000 {
            return self.rom[a];
        }
        if self.map.own_ram && address & 0xF800 == 0x8800 {
            return self.ram.own[a & 0x7FF];
        }
        let [system, p1, p2] = self.map.inputs;
        match address {
            x if x == p1 => self.ports[0],
            x if x == p2 => self.ports[1],
            x if x == system => self.ports[2],
            _ => 0,
        }
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address & 0x7FF);
        if address & 0xF800 == self.map.shared {
            self.ram.shared[a] = value;
        } else if self.map.own_ram && address & 0xF800 == 0x8800 {
            self.ram.own[a] = value;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if port & 0xFF != self.map.ay[0] + 2 {
            return 0;
        }
        match self.ay[0].latch & 15 {
            14 => self.ports[3],
            15 => self.ports[4],
            _ => self.ay[0].read(),
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        let port = port & 0xFF;
        for (ay, &first) in self.ay.iter_mut().zip(&self.map.ay) {
            if port == first {
                ay.latch = value;
            } else if port == first + 1 {
                ay.write(value, self.frame.on_chip(at, CLOCK, AY));
            }
        }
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

struct Kyugo {
    map: Map,
    rom: Vec<u8>,
    second_rom: Vec<u8>,
    text: Gfx,
    tiles: Gfx,
    sprites: Gfx,
    /// The text colour of each eight characters.
    text_colors: Vec<u8>,
    palette: Vec<[u8; 4]>,
    cpu: Cpu,
    second: Cpu,
    ram: Ram,
    ay: [Ay; 2],
}

fn chips() -> [Ay; 2] {
    [Ay::new(AY, 0.30), Ay::new(AY, 0.30)]
}

impl Kyugo {
    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let name = name_in(set, SETS);
        let map = match name {
            "gyrodine" => GYRODINE,
            "flashgala" => FLASHGALA,
            "srdmissn" | "airwolf" => SRDMISSN,
            "legend" => LEGEND,
            _ => REPULSE,
        };
        let y8 = steps(0, 8, 8);
        let x = [steps(0, 4, 1), steps(64, 4, 1)].concat();
        let l = Layout { w: 8, h: 8, count: 256, planes: &[0, 4], x: &x, y: &y8, step: 128 };
        let text = Gfx::decode(&take(set, "gfx1")?, &l);
        let planes = |rom: &[u8]| [0, rom.len() / 3 * 8, rom.len() / 3 * 16];
        let rom = take(set, "gfx2")?;
        let (p, x8) = (planes(&rom), steps(0, 8, 1));
        let l = Layout { w: 8, h: 8, count: 1024, planes: &p, x: &x8, y: &y8, step: 64 };
        let tiles = Gfx::decode(&rom, &l);
        let mut rom = take(set, "gfx3")?;
        if name == "airwolf" {
            // Its 32 KiB sprite ROMs have the middle address lines the other way round.
            for plane in rom.as_chunks_mut::<0x8000>().0 {
                let (a, b) = plane[0x2000..0x6000].split_at_mut(0x2000);
                a.swap_with_slice(b);
            }
        }
        let p = planes(&rom);
        let x = [steps(0, 8, 1), steps(64, 8, 1)].concat();
        let y = [steps(0, 8, 8), steps(128, 8, 8)].concat();
        let l = Layout { w: 16, h: 16, count: 1024, planes: &p, x: &x, y: &y, step: 256 };
        let sprites = Gfx::decode(&rom, &l);
        let prom = take(set, "proms")?;
        Ok(Self {
            map,
            rom: take(set, "maincpu")?,
            second_rom: take(set, "sub")?,
            text,
            tiles,
            sprites,
            text_colors: prom[0x300..0x320].to_vec(),
            palette: (0..256)
                .map(|i| {
                    let of = |c: usize| (prom[i + c * 0x100] & 15) * 17;
                    [of(0), of(1), of(2), 0xFF]
                })
                .collect(),
            cpu: crate::z80::power_on(),
            second: crate::z80::power_on(),
            ram: Ram::new(),
            ay: chips(),
        })
    }
}

impl Board for Kyugo {
    fn summary(&self) -> String {
        "Kyugo: 2x Z80 at 3.072 MHz, 2x AY-3-8910".to_owned()
    }

    fn run(&mut self, frame: Frame, ports: &[u8; PORTS], _pads: &FrameInput) {
        if frame.index > 0 && self.ram.armed {
            self.ram.nmi = true;
        }
        self.ram.armed = self.ram.nmi_on;
        let vblank = frame.cycles(CLOCK).1;
        // The CPUs talk through the shared RAM, so the one that is behind always goes on.
        for line in 0..LINES {
            // The frame starts at line 240; the second CPU is interrupted at lines 32, 96, 160
            // and 224.
            if ((line + 240) % LINES) & 0x3F == 0x20 {
                self.ram.irq = true;
            }
            let until = frame.part(CLOCK, line + 1, LINES);
            while self.cpu.cycles() < until {
                if !self.ram.running {
                    let now = self.cpu.cycles();
                    self.second = crate::z80::power_on();
                    self.second.set_cycles(now);
                    self.ram.since = now;
                    let mut bus = First {
                        rom: &self.rom,
                        ram: &mut self.ram,
                        twice: self.map.own_ram,
                        vblank,
                    };
                    crate::trace::run_z80(&mut self.cpu, &mut bus, now + 1);
                    continue;
                }
                if self.second.cycles() < self.ram.since {
                    self.second.set_cycles(self.ram.since);
                }
                let ahead = self.second.cycles().min(until);
                let mut bus =
                    First { rom: &self.rom, ram: &mut self.ram, twice: self.map.own_ram, vblank };
                crate::trace::run_z80(&mut self.cpu, &mut bus, ahead.max(1));
                let ahead = self.cpu.cycles().min(until) + 1;
                let mut bus = Second {
                    map: self.map,
                    rom: &self.second_rom,
                    ram: &mut self.ram,
                    ay: &mut self.ay,
                    ports,
                    frame,
                };
                crate::trace::run_z80_as("sub", &mut self.second, &mut bus, ahead);
            }
        }
    }

    fn mix(&mut self, frame: Frame, mixer: &mut AudioMixer) {
        for ay in &mut self.ay {
            ay.finish(frame.chip_end(AY), mixer);
        }
    }

    fn draw(&mut self, bitmap: &mut Bitmap) {
        let clip = bitmap.clip;
        let ram = &self.ram;
        let video = &ram.video;
        let blank = Draw {
            code: 0,
            base: 0,
            flip_x: false,
            flip_y: false,
            x: 0,
            y: 0,
            skip: Skip::Nothing,
        };
        // On a turned screen the rear layer still counts its scroll from the left, so it runs the
        // other way here, before the picture is turned.
        let x = i32::from(ram.scroll_x);
        let scroll = (if ram.flip { 192 - x } else { x + 32 }, i32::from(ram.scroll_y));
        let bank = u16::from(ram.rear_bank) << 4;
        draw_map(bitmap, &self.tiles, clip, (64, 32), scroll, |col, row| {
            let i = row * 64 + col;
            let attr = video[0x800 + i];
            Some(Draw {
                code: usize::from(video[i]) | usize::from(attr & 3) << 8,
                base: (u16::from(attr >> 4) | bank) << 3,
                flip_x: attr & 4 != 0,
                flip_y: attr & 8 != 0,
                ..blank
            })
        });
        for n in 0..24 {
            let at = 0x28 + 2 * (n % 12) + 64 * (n / 12);
            let (text, low, high) = (&video[0x1000..], &video[0x1800..], &video[0x2000..]);
            let x = i32::from(text[at + 1]) + 256 * i32::from(low[at + 1] & 1);
            let x = if x > 320 { x - 512 } else { x };
            let y = 257 - i32::from(high[at]);
            let y = if y > 0xF0 { y - 256 } else { y };
            // The picture is turned at the end, which a sprite's row already allows for.
            let x = if ram.flip { 272 - x } else { x };
            let color = u16::from(high[at + 1] & 0x1F) << 3;
            for part in 0..16 {
                let attr = usize::from(low[at + 128 * part]);
                bitmap.draw(
                    &self.sprites,
                    clip,
                    Draw {
                        code: usize::from(text[at + 128 * part])
                            | (attr & 1) << 9
                            | (attr & 2) << 7,
                        base: color,
                        flip_x: attr & 8 != 0,
                        flip_y: attr & 4 != 0,
                        x,
                        y: y + 16 * part as i32,
                        skip: Skip::Pen(0),
                    },
                );
            }
        }
        let shade = u16::from(ram.text_color);
        draw_map(bitmap, &self.text, clip, (64, 32), (0, 0), |col, row| {
            let code = video[0x1000 + row * 64 + col];
            let color = u16::from(self.text_colors[usize::from(code >> 3)]) << 1 | shade;
            Some(Draw {
                code: usize::from(code),
                base: (color & 63) << 2,
                skip: Skip::Pen(0),
                ..blank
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
        self.ay = chips();
    }

    fn set_speed(&mut self, frame: Frame) {
        let now = frame.part(CLOCK, 0, 1);
        self.cpu.set_cycles(now);
        self.second.set_cycles(now);
        self.ram.since = 0;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.second.state(io);
        self.ram.state(io);
        self.ay.state(io);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.ram.shared[..]
    }
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let name = name_in(set, SETS);
    let dip = |mask| Dip { port: 4, mask };
    let dips = Dips {
        banks: [Some(3), Some(4)],
        free_play: Some((dip(0x07), 0)),
        difficulty: match name {
            "gyrodine" => Some((Dip { port: 3, mask: 0x10 }, [0x10, 0x10, 0x10, 0, 0])),
            "repulse" => Some((dip(0xC0), [0xC0, 0xC0, 0x80, 0x40, 0])),
            _ => None,
        },
    };
    let inputs = Inputs::new(PORT_TABLE, name, &TAGS, dips);
    let bitmap = Bitmap::new(288, 256, Clip { x0: 0, x1: 287, y0: 16, y1: 239 });
    Ok(Box::new(Machine::new(set.desc, Kyugo::new(set)?, inputs, config, RATE, bitmap, *b"KYUG")))
}
