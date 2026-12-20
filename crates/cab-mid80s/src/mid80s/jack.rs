//! Noma's board that Hara Industries, Cinematronics and others sold: Jack the Giantkiller,
//! Zzyzzyxx, Freeze and Tri-Pool. Two Z80s at 3 MHz, the second one for an AY-3-8910, one tile
//! layer and 32 sprites of one tile each. From `cinematronics/jack.cpp` (MAME 0.289,
//! BSD-3-Clause, Brad Oliver).

use cab_board::ControlHint;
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
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput};

/// The board's identifier.
pub const DRIVER_ID: &str = "noma_jack";
/// Both CPUs' clock: 18 MHz / 6.
const CLOCK: u64 = 3_000_000;
const AY: u64 = CLOCK / 2;
/// Pixels a second (18 MHz / 3) over those of a frame.
pub const RATE: (u64, u64) = (6_000_000, 384 * 264);

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Noma Jack the Giantkiller", create };

/// The board's sets.
pub static SETS: &[&RomSetDesc] = &[
    &super::jack_roms::JACK,
    &super::jack_roms::ZZYZZYXX,
    &super::jack_roms::FREEZE,
    &super::jack_roms::TRIPOOL,
];

const PORT_TABLE: &str = include_str!("jack_ports.tsv");
/// In the order of their addresses from $B500.
const TAGS: [&str; 6] = ["DSW1", "DSW2", "IN0", "IN1", "IN2", "IN3"];

struct Ram {
    work: Box<[u8; 0x2000]>,
    sprites: [u8; 0x80],
    /// The codes, then the colours.
    tiles: Box<[u8; 0x800]>,
    flip: bool,
    irq: bool,
}

forge_state::state_struct!(Ram { work, sprites, tiles, flip, irq });

struct Main<'a> {
    rom: &'a [u8],
    opcodes: &'a [u8],
    ram: &'a mut Ram,
    palette: &'a mut [[u8; 4]],
    ports: &'a [u8; PORTS],
    /// Commands for the sound CPU, and when.
    sent: &'a mut Vec<(u64, u8)>,
}

impl Bus for Main<'_> {
    #[inline]
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        match self.opcodes.get(usize::from(address)) {
            Some(&v) => v,
            None => self.read(address, at),
        }
    }

    #[inline]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0x0000..=0x3FFF | 0xC000..=0xFFFF => self.rom[a],
            0x4000..=0x5FFF => self.ram.work[a & 0x1FFF],
            0xB000..=0xB07F => self.ram.sprites[a & 0x7F],
            0xB500..=0xB505 => self.ports[a & 7],
            0xB506 | 0xB507 => {
                self.ram.flip = a & 1 != 0;
                0
            }
            0xB800..=0xBFFF => self.ram.tiles[a & 0x7FF],
            _ => 0,
        }
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0x4000..=0x5FFF => self.ram.work[a & 0x1FFF] = value,
            0xB000..=0xB07F => self.ram.sprites[a & 0x7F] = value,
            0xB400 => self.sent.push((at, value)),
            0xB506 | 0xB507 => self.ram.flip = a & 1 != 0,
            0xB600..=0xB61F => {
                let v = !value;
                let three = |v: u8| v << 5 | v << 2 | v >> 1;
                self.palette[a & 0x1F] = [three(v & 7), three(v >> 3 & 7), (v >> 6) * 0x55, 0xFF];
            }
            0xB800..=0xBFFF => self.ram.tiles[a & 0x7FF] = value,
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

struct Audio {
    ram: [u8; 0x400],
    latch: u8,
    /// A command is in the latch that the CPU has not read.
    pending: bool,
    irq: bool,
}

forge_state::state_struct!(Audio { ram, latch, pending, irq });

impl Audio {
    fn new() -> Self {
        Self { ram: [0; 0x400], latch: 0, pending: false, irq: false }
    }

    fn take(&mut self, command: u8) {
        self.latch = command;
        self.irq |= !self.pending;
        self.pending = true;
    }
}

struct Sound<'a> {
    rom: &'a [u8],
    audio: &'a mut Audio,
    ay: &'a mut Ay,
    frame: Frame,
    /// The commands still to come in this frame.
    sent: &'a [(u64, u8)],
    /// Zzyzzyxx's port B counts the CPU's cycles.
    counts: bool,
}

impl Sound<'_> {
    #[inline]
    fn receive(&mut self, at: u64) {
        while let [(when, command), rest @ ..] = self.sent
            && *when <= at
        {
            self.audio.take(*command);
            self.sent = rest;
        }
    }

    /// Port B: a 74LS74 and a 74LS393 divide the CPU's clock by 1,024 for a 74LS90 that counts in
    /// fives, then in twos.
    fn timer(&self, at: u64) -> u8 {
        if self.counts {
            // What MAME found that the game's music needs.
            return (at / 32) as u8;
        }
        const COUNT: [u8; 10] = [0, 2, 4, 6, 8, 1, 3, 5, 7, 9];
        let n = at >> 9;
        let c = COUNT[(n / 2 % 10) as usize];
        (c & 1) << 7 | (c >> 3) << 6 | ((n & 1) << 4) as u8 | (c >> 2 & 1) << 3
    }
}

impl Bus for Sound<'_> {
    #[inline]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0x0000..=0x1FFF => self.rom[a],
            0x4000..=0x43FF => self.audio.ram[a & 0x3FF],
            _ => 0,
        }
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if let 0x4000..=0x43FF = address {
            self.audio.ram[usize::from(address) & 0x3FF] = value;
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        if port & 0xFF != 0x40 {
            return 0;
        }
        match self.ay.latch & 15 {
            14 => {
                self.receive(at);
                (self.audio.pending, self.audio.irq) = (false, false);
                self.audio.latch
            }
            15 => self.timer(at),
            _ => self.ay.read(),
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port & 0xFF {
            0x40 => self.ay.write(value, self.frame.on_chip(at, CLOCK, AY)),
            0x80 => self.ay.latch = value,
            _ => {}
        }
        0
    }

    #[inline]
    fn int(&mut self, at: u64) -> bool {
        self.receive(at);
        self.audio.irq
    }

    #[inline]
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.audio.irq { at } else { self.sent.first().map_or(u64::MAX, |s| s.0) }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.audio.irq = false;
        0xFF
    }
}

struct Jack {
    name: &'static str,
    rom: Vec<u8>,
    opcodes: Vec<u8>,
    sound_rom: Vec<u8>,
    gfx: Gfx,
    palette: Vec<[u8; 4]>,
    cpu: Cpu,
    sound: Cpu,
    ram: Ram,
    audio: Audio,
    ay: Ay,
    sent: Vec<(u64, u8)>,
}

/// The opcodes of Treasure Hunt, whose CPU sits behind a scrambler.
fn treasure_hunt(rom: &[u8]) -> Vec<u8> {
    let swap = |v: u8, order: [u8; 8]| order.iter().fold(0, |out, &b| out << 1 | (v >> b & 1));
    rom.iter()
        .enumerate()
        .map(|(a, &v)| match (a & 0x1000 != 0, a & 4 != 0) {
            (true, true) => swap(v, [0, 2, 5, 1, 3, 6, 4, 7]),
            (true, false) => swap(v, [0, 2, 5, 1, 3, 6, 4, 7]) ^ 0x81,
            (false, _) => swap(v, [7, 2, 5, 1, 3, 6, 4, 0]) ^ 0x81,
        })
        .collect()
}

impl Jack {
    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let rom = take(set, "maincpu")?;
        let gfx = take(set, "gfx")?;
        let half = gfx.len() / 2 * 8;
        let (x, y) = (steps(0, 8, 1), steps(0, 8, 8));
        let l = Layout { w: 8, h: 8, count: half / 64, planes: &[0, half], x: &x, y: &y, step: 64 };
        let scrambled = set.desc.shortname == "treahunt";
        Ok(Self {
            name: name_in(set, SETS),
            opcodes: if scrambled { treasure_hunt(&rom[..0x4000]) } else { Vec::new() },
            rom,
            sound_rom: take(set, "audiocpu")?,
            gfx: Gfx::decode(&gfx, &l),
            palette: vec![[0, 0, 0, 0xFF]; 32],
            cpu: crate::z80::power_on(),
            sound: crate::z80::power_on(),
            ram: Ram {
                work: Box::new([0; 0x2000]),
                sprites: [0; 0x80],
                tiles: Box::new([0; 0x800]),
                flip: false,
                irq: false,
            },
            audio: Audio::new(),
            ay: Ay::new(AY, 1.0),
            sent: Vec::with_capacity(64),
        })
    }
}

impl Board for Jack {
    fn summary(&self) -> String {
        String::from("Noma: 2x Z80 at 3 MHz, AY-3-8910")
    }

    fn run(&mut self, frame: Frame, ports: &[u8; PORTS], pads: &FrameInput) {
        let mut ports = *ports;
        if self.name == "tripool" {
            // The cabinet's buttons that choose a game sit on those of the cue, which the choice
            // does not read, and a match does not read the choice's.
            let held = |bit| u8::from(pads.pads[0].has(bit));
            ports[2] |= held(ArcadePad::BTN1) << 2
                | held(ArcadePad::BTN2) << 3
                | held(ArcadePad::BTN3) << 4;
        }
        self.ram.irq |= frame.index > 0;
        let (_, end) = frame.cycles(CLOCK);
        let mut bus = Main {
            rom: &self.rom,
            opcodes: &self.opcodes,
            ram: &mut self.ram,
            palette: &mut self.palette,
            ports: &ports,
            sent: &mut self.sent,
        };
        crate::trace::run_z80(&mut self.cpu, &mut bus, end);
        // The sound CPU gives nothing back.
        let mut bus = Sound {
            rom: &self.sound_rom,
            audio: &mut self.audio,
            ay: &mut self.ay,
            frame,
            sent: &self.sent,
            counts: self.name == "zzyzzyxx",
        };
        crate::trace::run_z80_as("audiocpu", &mut self.sound, &mut bus, end);
        // What the main CPU's last instruction sent.
        bus.receive(u64::MAX);
        self.sent.clear();
    }

    fn mix(&mut self, frame: Frame, mixer: &mut AudioMixer) {
        self.ay.finish(frame.chip_end(AY), mixer);
    }

    fn draw(&mut self, bitmap: &mut Bitmap) {
        let clip = bitmap.clip;
        let (codes, colors) = self.ram.tiles.split_at(0x400);
        draw_map(bitmap, &self.gfx, clip, (32, 32), (0, 0), |col, row| {
            let i = col * 32 + 31 - row;
            Some(Draw {
                code: usize::from(codes[i]) | usize::from(colors[i] & 0x18) << 5,
                base: u16::from(colors[i] & 7) << 2,
                flip_x: false,
                flip_y: false,
                x: 0,
                y: 0,
                skip: Skip::Nothing,
            })
        });
        for &[y, x, code, attr] in self.ram.sprites.as_chunks::<4>().0.iter().rev() {
            bitmap.draw(
                &self.gfx,
                clip,
                Draw {
                    code: usize::from(code) | usize::from(attr & 8) << 5,
                    base: u16::from(attr & 7) << 2,
                    flip_x: attr & 0x80 != 0,
                    flip_y: attr & 0x40 != 0,
                    x: i32::from(x),
                    y: i32::from(y),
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
        self.sound = crate::z80::power_on();
        self.ram.work.fill(0);
        self.ram.sprites.fill(0);
        self.ram.tiles.fill(0);
        (self.ram.flip, self.ram.irq) = (false, false);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.audio = Audio::new();
        self.ay = Ay::new(AY, 1.0);
    }

    fn set_speed(&mut self, frame: Frame) {
        let now = frame.part(CLOCK, 0, 1);
        self.cpu.set_cycles(now);
        self.sound.set_cycles(now);
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.sound.state(io);
        self.ram.state(io);
        self.palette.state(io);
        self.audio.state(io);
        self.ay.state(io);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.ram.work[..]
    }

    fn hints(&self) -> Vec<ControlHint> {
        if self.name != "tripool" {
            return Vec::new();
        }
        vec![
            ("Left stick, D-pad", "aim"),
            ("A, B, X", "choose the game, then buttons 1 to 3"),
            ("Y, L1", "buttons 4, 5"),
            ("Select", "coin"),
            ("Start", "start"),
        ]
    }
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let name = name_in(set, SETS);
    let dips = Dips {
        banks: [Some(0), Some(1)],
        free_play: match name {
            "zzyzzyxx" => Some((Dip { port: 0, mask: 0x80 }, 0x80)),
            "freeze" => Some((Dip { port: 0, mask: 0xC0 }, 0xC0)),
            _ => None,
        },
        difficulty: match name {
            "jack" => Some((Dip { port: 0, mask: 0x40 }, [0, 0, 0x40, 0x40, 0x40])),
            "zzyzzyxx" => Some((Dip { port: 1, mask: 0x10 }, [0, 0, 0x10, 0x10, 0x10])),
            "freeze" => Some((Dip { port: 0, mask: 0x04 }, [0, 0, 0x04, 0x04, 0x04])),
            _ => None,
        },
    };
    let inputs = Inputs::new(PORT_TABLE, name, &TAGS, dips);
    let bitmap = Bitmap::new(256, 256, Clip { x0: 0, x1: 255, y0: 16, y1: 239 });
    Ok(Box::new(Machine::new(set.desc, Jack::new(set)?, inputs, config, RATE, bitmap, *b"JACK")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_interrupts_once_until_the_sound_cpu_has_read_one() {
        let mut a = Audio::new();
        a.take(1);
        assert!(a.irq);
        a.irq = false;
        a.take(2);
        assert!(!a.irq && a.latch == 2);
    }
}
