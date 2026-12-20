//! Nihon System's boards: Perfect Billiard, Gigas, Gigas Mark II, Omega, Free Kick and Counter
//! Run. A Z80 at 3 MHz (in an MC-8123 on some), four SN76489As, one tile layer, 64 sprites and,
//! on the ball games, a dial for each player. From `misc/freekick.cpp` (MAME 0.289,
//! BSD-3-Clause, Tomasz Slanina and David Haywood).

use cab_board::ControlHint;
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use cab_sega16::sega16::crypt315::mc8123_decode_rom;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::shared::dial::{Dial, Gear};
use super::shared::gfx::{Bitmap, Clip, Draw, Gfx, Layout, Skip, draw_map, steps};
use super::shared::inputs::{Dip, Dips, Inputs, PORTS};
use super::shared::machine::{Board, Frame, Machine};
use super::shared::roms::{name_in, take};
use super::shared::sound::Sn;
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput};

/// The board's identifier.
pub const DRIVER_ID: &str = "nihon_freekick";
/// Pixels a second over those of a frame, on the boards with a 12 MHz crystal.
pub const RATE: (u64, u64) = (6_000_000, 384 * 263);
/// The same for Omega's, with 18.432 MHz.
pub const OMEGA_RATE: (u64, u64) = (6_144_000, 384 * 263);
/// The timer interrupt's rate, measured on a board.
const TIMER: u64 = 120;

/// The D-pad turns the dial as fast as a key does in MAME.
const GEAR: Gear = Gear { stick: 12 * 256, pad: 1_152, mouse: 65_536.0 };

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Nihon System Free Kick", create };

/// The board's sets.
pub static SETS: &[&RomSetDesc] = &[
    &super::freekick_roms::FREEKICK,
    &super::freekick_roms::GIGAS,
    &super::freekick_roms::GIGASM2,
    &super::freekick_roms::PBILLRD,
    &super::freekick_roms::COUNTRUNB,
    &super::freekick_roms::OMEGA,
];

const PORT_TABLE: &str = include_str!("freekick_ports.tsv");
const TAGS: [&str; 7] = ["IN0", "IN1", "DSW1", "DSW2", "DSW3", "IN2", "IN3"];
const DSW1: usize = 2;

struct Ram {
    /// $C000 to $EFFF: work RAM, the tiles and the sprites, wherever the board has them.
    ram: Box<[u8; 0x3000]>,
    /// The ROM at $8000 on Perfect Billiard.
    bank: bool,
    flip: [bool; 2],
    second_dial: bool,
    nmi_on: bool,
    /// The NMI was on when VBLANK began.
    armed: bool,
    nmi_line: bool,
    nmi: bool,
    irq: bool,
    /// Timer interrupts since power on.
    ticks: u64,
    /// Free Kick's sound ROM address, and its latch at I/O port $FF.
    sound_at: u16,
    latch: u8,
    dials: [Dial; 2],
}

forge_state::state_struct!(Ram {
    ram,
    bank,
    flip,
    second_dial,
    nmi_on,
    armed,
    nmi_line,
    nmi,
    irq,
    ticks,
    sound_at,
    latch,
    dials
});

impl Ram {
    fn new() -> Self {
        Self {
            ram: Box::new([0; 0x3000]),
            bank: false,
            flip: [false; 2],
            second_dial: false,
            nmi_on: false,
            armed: false,
            nmi_line: false,
            nmi: false,
            irq: false,
            ticks: 0,
            sound_at: 0,
            latch: 0,
            dials: [Dial::default(); 2],
        }
    }
}

struct Lines<'a> {
    rom: &'a [u8],
    opcodes: &'a [u8],
    sound_rom: &'a [u8],
    kick: bool,
    ram: &'a mut Ram,
    sn: &'a mut [Sn; 4],
    ports: &'a [u8; PORTS],
    frame: Frame,
    clock: u64,
    /// The next timer interrupt.
    tick: u64,
    /// The frame's last cycle.
    vblank: u64,
}

impl Lines<'_> {
    fn dial(&self) -> u8 {
        // Turning to the right counts down.
        !self.ram.dials[usize::from(self.ram.second_dial)].count()
    }

    fn output_latch(&mut self, bit: u16, on: bool, at: u64) {
        match bit {
            0 => self.ram.flip[0] = !on,
            1 => self.ram.flip[1] = !on,
            4 => {
                self.ram.nmi_on = on;
                self.ram.nmi_line &= on;
                if at <= self.vblank {
                    self.ram.armed = on;
                }
            }
            6 if self.kick => self.ram.second_dial = on,
            _ => {}
        }
    }

    /// The address in the ROM behind the one the CPU gives.
    #[inline]
    fn rom_at(&self, a: usize) -> usize {
        if a >= 0x8000 && self.ram.bank { a + 0x4000 } else { a }
    }
}

impl Bus for Lines<'_> {
    #[inline]
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        if a < 0xC000 {
            return self.opcodes[self.rom_at(a)];
        }
        self.read(address, at)
    }

    #[inline]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        if self.kick {
            return match address {
                0x0000..=0xCFFF => self.rom[a],
                0xD000..=0xE8FF => self.ram.ram[a - 0xC000],
                0xEC00 => self.ram.sound_at as u8,
                0xEC01 => (self.ram.sound_at >> 8) as u8,
                0xEC02 => self.sound_rom[usize::from(self.ram.sound_at & 0x7FFF)],
                0xF000..=0xF002 => self.ports[DSW1 + (a & 3)],
                0xF800 | 0xF801 => self.ports[a & 1],
                0xF803 => self.dial(),
                _ => 0,
            };
        }
        match address {
            0x0000..=0xBFFF => self.rom[self.rom_at(a)],
            0xC000..=0xDFFF => self.ram.ram[a - 0xC000],
            0xE000 => self.ports[0],
            0xE800 => self.ports[1],
            0xF000 => self.ports[DSW1],
            0xF800 => self.ports[DSW1 + 1],
            _ => 0,
        }
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0xFC00..=0xFC03 => {
                self.sn[a & 3].write(value, self.frame.on_chip(at, self.clock, self.clock));
            }
            0xC000..=0xDFFF if !self.kick => self.ram.ram[a - 0xC000] = value,
            0xE000..=0xE007 if !self.kick => self.output_latch(address & 7, value & 1 != 0, at),
            0xF000 if !self.kick => self.ram.bank = value & 1 != 0 && self.rom.len() > 0xC000,
            0xD000..=0xE8FF if self.kick => self.ram.ram[a - 0xC000] = value,
            0xF800..=0xF807 if self.kick => self.output_latch(address & 7, value & 1 != 0, at),
            0xEC00 if self.kick => {
                self.ram.sound_at = self.ram.sound_at & 0xFF00 | u16::from(value)
            }
            0xEC01 if self.kick => {
                self.ram.sound_at = self.ram.sound_at & 0x00FF | u16::from(value) << 8;
            }
            // Setting an 8255's mode clears its outputs.
            0xEC03 if self.kick && value & 0x80 != 0 => self.ram.sound_at = 0,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match (port & 0xFF, self.kick) {
            (0xFF, true) => self.ram.latch,
            (0x00, false) => self.dial(),
            (0x01, false) => self.ports[DSW1 + 2],
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match (port & 0xFF, self.kick) {
            (0xFF, true) => self.ram.latch = value,
            (0x00, false) => self.ram.second_dial = value & 1 != 0,
            _ => {}
        }
        0
    }

    #[inline]
    fn int(&mut self, at: u64) -> bool {
        // Those that pass while interrupts are off are one.
        while at >= self.tick {
            self.ram.ticks += 1;
            self.tick = tick(self.ram.ticks, self.clock * self.frame.speed / 100);
            self.ram.irq = true;
        }
        self.ram.irq
    }

    #[inline]
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.ram.irq { at } else { self.tick }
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

/// The first cycle of a `hz` CPU that sees timer interrupt `n + 1` after power on.
const fn tick(n: u64, hz: u64) -> u64 {
    (n + 1) * hz / TIMER - 1
}

struct Nihon {
    name: &'static str,
    clock: u64,
    rom: Vec<u8>,
    opcodes: Vec<u8>,
    sound_rom: Vec<u8>,
    tiles: Gfx,
    sprites: Gfx,
    palette: Vec<[u8; 4]>,
    cpu: Cpu,
    ram: Ram,
    sn: [Sn; 4],
}

impl Nihon {
    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let name = name_in(set, SETS);
        let clock = if name == "omega" { 3_072_000 } else { 3_000_000 };
        let rom = take(set, "maincpu")?;
        let (opcodes, rom) = match set.region("maincpu:key") {
            Some(key) => mc8123_decode_rom(&rom[..0xC000], key),
            None => (rom.clone(), rom),
        };
        let gfx = take(set, "tiles")?;
        let third = gfx.len() / 3 * 8;
        let (x, y) = (steps(0, 8, 1), steps(0, 8, 8));
        let planes = [2 * third, third, 0];
        let l = Layout { w: 8, h: 8, count: third / 64, planes: &planes, x: &x, y: &y, step: 64 };
        let tiles = Gfx::decode(&gfx, &l);
        let gfx = take(set, "sprites")?;
        let third = gfx.len() / 3 * 8;
        let (x, y) = ([steps(0, 8, 1), steps(128, 8, 1)].concat(), steps(0, 16, 8));
        let planes = [0, 2 * third, third];
        let l =
            Layout { w: 16, h: 16, count: third / 256, planes: &planes, x: &x, y: &y, step: 256 };
        let prom = take(set, "proms")?;
        Ok(Self {
            name,
            clock,
            rom,
            opcodes,
            sound_rom: set.region("sound_data").unwrap_or_default().to_vec(),
            tiles,
            sprites: Gfx::decode(&gfx, &l),
            palette: (0..0x200)
                .map(|i| {
                    let of = |c: usize| (prom[i + c * 0x200] & 15) * 17;
                    [of(0), of(1), of(2), 0xFF]
                })
                .collect(),
            cpu: crate::z80::power_on(),
            ram: Ram::new(),
            sn: chips(clock),
        })
    }

    fn kick(&self) -> bool {
        matches!(self.name, "freekick" | "countrunb")
    }
}

/// Perfect Billiard and Counter Run have a stick.
fn has_dial(name: &str) -> bool {
    !matches!(name, "pbillrd" | "countrunb")
}

fn chips(clock: u64) -> [Sn; 4] {
    std::array::from_fn(|_| Sn::new(clock, 0.5))
}

impl Board for Nihon {
    fn summary(&self) -> String {
        let cpu = if self.rom.len() == 0xC000 { "MC-8123" } else { "Z80" };
        format!("Nihon System: {cpu} at 3 MHz, 4x SN76489A")
    }

    fn run(&mut self, frame: Frame, ports: &[u8; PORTS], pads: &FrameInput) {
        if has_dial(self.name) {
            for (player, dial) in self.ram.dials.iter_mut().enumerate() {
                // The stick that is pushed further.
                let [left, _, right, _] = pads.axes[player];
                let further = left.unsigned_abs() >= right.unsigned_abs();
                dial.turn(pads, player, if further { left } else { right }, GEAR);
            }
        }
        if frame.index > 0 && self.ram.armed && !self.ram.nmi_line {
            self.ram.nmi_line = self.ram.nmi_on;
            self.ram.nmi = true;
        }
        self.ram.armed = self.ram.nmi_on;
        let (_, end) = frame.cycles(self.clock);
        let mut bus = Lines {
            rom: &self.rom,
            opcodes: &self.opcodes,
            sound_rom: &self.sound_rom,
            kick: matches!(self.name, "freekick" | "countrunb"),
            tick: tick(self.ram.ticks, self.clock * frame.speed / 100),
            ram: &mut self.ram,
            sn: &mut self.sn,
            ports,
            frame,
            clock: self.clock,
            vblank: end,
        };
        crate::trace::run_z80(&mut self.cpu, &mut bus, end);
    }

    fn mix(&mut self, frame: Frame, mixer: &mut AudioMixer) {
        for sn in &mut self.sn {
            sn.finish(frame.chip_end(self.clock), mixer);
        }
    }

    fn draw(&mut self, bitmap: &mut Bitmap) {
        let clip = bitmap.clip;
        let kick = self.kick();
        let (tiles, sprites) = if kick { (0x2000, 0x2800) } else { (0x1000, 0x1800) };
        let ram = &self.ram.ram;
        draw_map(bitmap, &self.tiles, clip, (32, 32), (0, 0), |col, row| {
            let i = tiles + row * 32 + col;
            let attr = ram[i + 0x400];
            Some(Draw {
                code: usize::from(ram[i]) | usize::from(attr & 0xE0) << 3,
                base: u16::from(attr & 0x1F) << 3,
                flip_x: false,
                flip_y: false,
                x: 0,
                y: 0,
                skip: Skip::Nothing,
            })
        });
        for s in ram[sprites..sprites + 0x100].as_chunks::<4>().0 {
            // Free Kick's sprites have their place first.
            let (code, attr, y) = if kick {
                (s[1], s[2], 248 - i32::from(s[0]))
            } else {
                (s[0], s[1], 240 - i32::from(s[2]))
            };
            let more = if self.name == "pbillrd" { 0 } else { usize::from(attr & 0x20) << 3 };
            bitmap.draw(
                &self.sprites,
                clip,
                Draw {
                    code: usize::from(code) | more,
                    base: 0x100 + (u16::from(attr & 0x1F) << 3),
                    flip_x: kick && attr & 0x80 != 0,
                    flip_y: kick && attr & 0x40 != 0,
                    x: i32::from(s[3]),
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
        self.ram.flip[0] && (self.ram.flip[1] || self.name != "pbillrd")
    }

    fn reset(&mut self) {
        self.cpu = crate::z80::power_on();
        self.ram = Ram::new();
        self.sn = chips(self.clock);
    }

    fn set_speed(&mut self, frame: Frame) {
        self.cpu.set_cycles(frame.part(self.clock, 0, 1));
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.ram.state(io);
        self.sn.state(io);
    }

    fn ram(&mut self) -> &mut [u8] {
        let from = if self.kick() { 0x1000 } else { 0 };
        &mut self.ram.ram[from..from + 0x1000]
    }

    fn hints(&self) -> Vec<ControlHint> {
        if !has_dial(self.name) {
            return Vec::new();
        }
        vec![
            ("Left stick, D-pad, mouse", "turn the dial"),
            ("A, B", "buttons 1, 2"),
            ("Select", "coin"),
            ("Start", "start"),
        ]
    }
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let name = name_in(set, SETS);
    let dips = Dips {
        banks: [Some(DSW1), Some(DSW1 + 1)],
        free_play: None,
        difficulty: (name != "pbillrd")
            .then_some((Dip { port: DSW1, mask: 0x18 }, [0x18, 0x18, 0x10, 0x08, 0x00])),
    };
    let inputs = Inputs::new(PORT_TABLE, name, &TAGS, dips);
    let bitmap = Bitmap::new(256, 256, Clip { x0: 0, x1: 255, y0: 16, y1: 239 });
    let rate = if name == "omega" { OMEGA_RATE } else { RATE };
    Ok(Box::new(Machine::new(set.desc, Nihon::new(set)?, inputs, config, rate, bitmap, *b"NIHN")))
}
