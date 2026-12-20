//! Exidy's Victory.
//!
//! Port of MAME 0.289's `src/mame/exidy/victory.cpp` and `victory_v.cpp` by Aaron Giles
//! (BSD-3-Clause). A Z80 at 4 MHz with a background of characters in RAM and a foreground bitmap of
//! three planes, which a small processor of its own draws: it copies, draws sprites and lines with
//! XOR, and runs lists of commands from the planes' second halves.

mod micro;
mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};
use micro::Micro;
pub use roms::ROM_SETS;

use super::exidy::sound::{self, SoundBoard};
use crate::kit::dial::Dial;
use crate::kit::{Board, Rgba, Screen, Shell, region_in, run_z80};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ControlHint, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "victory", family_name: "Exidy Victory", create };

/// The Z80's clock, and the dots'.
const CLOCK: u64 = 4_000_000;
const DOTS: u64 = 5_644_500;
/// Dots in a line, lines in a frame, and the blank ones that each starts with.
const LINE: u64 = 336;
const LINES: u64 = 280;
const BLANK: u64 = 24;
const FRAME: u64 = LINE * LINES;
/// The most collisions with the background that a frame notes.
const COLLISIONS: usize = 128;

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let board = Victory {
        cpu: crate::z80::power_on(),
        main: Main {
            rom: region_in(set, "maincpu")?,
            video: Box::new([0; 0x400]),
            characters: Box::new([0; 0x1800]),
            ram: Box::new([0; 0x1000]),
            saved: Box::new([0; 0x800]),
            palette: [0; 64],
            scroll: [0; 2],
            control: 0,
            vblank: false,
            met: false,
            met_at: [0; 2],
            high_line: false,
            ports: [0; 4],
            dial: Dial::new(-5.0, -220.0),
            micro: Micro::default(),
            sound: SoundBoard::new(set)?,
        },
        events: Vec::new(),
        speed: 100,
    };
    let tags = ["SW1", "SW2", "COIN", "BUTTONS"];
    Shell::boxed(set, config, include_str!("ports.tsv"), &tags, board)
}

struct Main {
    rom: Box<[u8; 0xC000]>,
    video: Box<[u8; 0x400]>,
    characters: Box<[u8; 0x1800]>,
    ram: Box<[u8; 0x1000]>,
    saved: Box<[u8; 0x800]>,
    palette: [u16; 64],
    scroll: [u8; 2],
    control: u8,
    /// The interrupt of vertical blank, and the one where foreground meets background.
    vblank: bool,
    met: bool,
    met_at: [u8; 2],
    /// The beam is in the lines from 256.
    high_line: bool,
    ports: [u8; 4],
    dial: Dial,
    micro: Micro,
    sound: SoundBoard,
}

/// The sound board's cycle at the Z80's cycle `at`.
fn sound_cycle(at: u64) -> u64 {
    (u128::from(at) * u128::from(sound::CLOCK) / u128::from(CLOCK)) as u64
}

impl Main {
    fn video_read(&mut self, reg: u8, at: u64) -> u8 {
        match reg {
            0 => self.micro.met_at[0],
            1 => {
                self.micro.met = false;
                self.micro.met_at[1]
            }
            2 => self.met_at[0] & 0xFC,
            3 => {
                self.met = false;
                self.met_at[1]
            }
            4 => {
                u8::from(self.micro.busy(at)) << 7
                    | u8::from(!self.micro.met) << 6
                    | u8::from(!self.vblank) << 5
                    | u8::from(!self.met) << 4
                    | u8::from(self.high_line) << 3
            }
            _ => 0,
        }
    }

    fn video_write(&mut self, reg: u8, value: u8, at: u64) {
        match reg {
            0..=7 => self.micro.write(reg, value, at),
            8 | 9 => self.scroll[usize::from(reg & 1)] = value,
            10 => self.control = value,
            11 => self.vblank = false,
            _ => {}
        }
    }
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match address >> 8 {
            0..=0xBF => self.rom[a],
            0xC0 => self.video_read(address as u8, at),
            0xC4..=0xC7 => self.video[a & 0x3FF],
            0xC8..=0xDF => self.characters[a - 0xC800],
            0xE0..=0xEF => self.ram[a & 0xFFF],
            0xF0..=0xF7 => self.saved[a & 0x7FF],
            0xF8.. => {
                self.sound.run_to(sound_cycle(at));
                match a & 3 {
                    0 => self.sound.answer(),
                    1 => self.sound.status(),
                    _ => 0,
                }
            }
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address >> 8 {
            0xC1 => self.video_write(address as u8, value, at),
            0xC2 | 0xC3 => {
                self.palette[a & 0x3F] = (a as u16 & 0x80) << 1 | u16::from(value);
            }
            0xC4..=0xC7 => self.video[a & 0x3FF] = value,
            0xC8..=0xDF => self.characters[a - 0xC800] = value,
            0xE0..=0xEF => self.ram[a & 0xFFF] = value,
            0xF0..=0xF7 => self.saved[a & 0x7FF] = value,
            0xF8.. if a & 3 == 0 => {
                self.sound.run_to(sound_cycle(at));
                self.sound.command(value);
            }
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port as u8 {
            0..=3 => self.ports[1],
            4..=7 => self.ports[0],
            // Two PIOs: the dial and the coins, then the buttons.
            8 => self.dial.value() as u8,
            10 => self.ports[2],
            12 => self.ports[3],
            _ => 0xFF,
        }
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.vblank || self.micro.met || self.met && self.control & 0x20 != 0
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }
}

struct Victory {
    cpu: Cpu,
    main: Main,
    /// Where the two pictures meet in the next frame: the dot since its start, and X and Y.
    events: Vec<(u32, [u8; 2])>,
    speed: u64,
}

impl Victory {
    /// Draws the frame and finds where the pictures meet.
    fn draw(&mut self, mut screen: Option<Screen<'_>>) {
        let m = &self.main;
        let three = |v: u16| {
            let v = (v & 7) as u8;
            v << 5 | v << 2 | v >> 1
        };
        let pens: [Rgba; 64] = std::array::from_fn(|n| m.palette[n])
            .map(|c| [three(c >> 6), three(c), three(c >> 3), 255]);
        let solid = if m.control & 4 != 0 { 4 } else { 7 };
        self.events.clear();
        for y in 0..256usize {
            let from = usize::from(m.scroll[1].wrapping_add(y as u8));
            let codes = &m.video[from / 8 * 32..][..32];
            let mut behind = [0u8; 256];
            for (cell, &code) in behind.as_chunks_mut::<8>().0.iter_mut().zip(codes) {
                let at = usize::from(code) * 8 + from % 8;
                let planes =
                    [m.characters[0x1000 + at], m.characters[0x800 + at], m.characters[at]];
                *cell = unplane(planes);
            }
            behind.rotate_left(usize::from(m.scroll[0]));
            let front = m.micro.row(y);
            let row = screen.as_mut().map(|s| s.row(y));
            if let Some(row) = row {
                for ((to, &f), &b) in row.iter_mut().zip(&front).zip(&behind) {
                    *to = pens[usize::from(b | f << 3)];
                }
            }
            if self.events.len() < COLLISIONS {
                let met = front.iter().zip(&behind).enumerate();
                for (x, _) in met.filter(|(_, (f, b))| **f != 0 && **b & solid != 0) {
                    if self.events.len() == COLLISIONS {
                        break;
                    }
                    let dot = (BLANK as u32 + y as u32) * LINE as u32 + x as u32;
                    self.events.push((dot, [x as u8, y as u8]));
                }
            }
        }
    }

    fn run(&mut self, dot: u64) {
        let until = crate::frame::line_end(dot, CLOCK, DOTS, 1);
        run_z80("maincpu", &mut self.cpu, &mut self.main, until, self.speed);
    }
}

/// Eight dots from a byte of each plane, the first plane lowest.
fn unplane(planes: [u8; 3]) -> [u8; 8] {
    let [a, b, c] = planes;
    std::array::from_fn(|x| {
        let bit = |v: u8| v >> (7 - x) & 1;
        bit(a) | bit(b) << 1 | bit(c) << 2
    })
}

impl Board for Victory {
    fn summary(&self) -> String {
        "Exidy Victory (Z80 at 4 MHz; sound: 6502, 8253, 6840 and noise, TMS5220)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (DOTS, FRAME)
    }

    fn frame(&mut self, n: u64, i: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        self.main.ports.copy_from_slice(ports);
        self.main.dial.turn(i, 0, true);
        let start = n * FRAME;
        self.main.vblank |= n > 0;
        self.main.high_line = true;
        let mut blank = true;
        for (dot, at) in std::mem::take(&mut self.events) {
            if blank {
                self.run(start + BLANK * LINE);
                (self.main.high_line, blank) = (false, false);
            }
            self.run(start + u64::from(dot));
            (self.main.met, self.main.met_at) = (true, at);
        }
        if blank {
            self.run(start + BLANK * LINE);
            self.main.high_line = false;
        }
        self.run(start + FRAME);
        let end = self.cpu.cycles();
        self.main.sound.end_frame(sound_cycle(end));
        self.draw(screen);
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.sound.mix(mixer);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.main.sound.reset();
        (self.main.vblank, self.main.met, self.main.micro.met) = (false, false, false);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"VICT", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, m.video, m.characters, m.ram, m.saved, m.palette, m.scroll);
            state_all!(io, m.control, m.vblank, m.met, m.met_at, m.high_line, m.ports, m.dial);
            state_all!(io, m.micro, m.sound);
            let mut n = self.events.len() as u32;
            n.state(io);
            self.events.resize(n.min(COLLISIONS as u32) as usize, (0, [0; 2]));
            self.events.iter_mut().for_each(|e| e.state(io));
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.main.saved[..])
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(0x800);
        self.main.saved[..n].copy_from_slice(&data[..n]);
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![
            ("Left stick, D-pad, mouse", "turn the ship"),
            ("A", "fire"),
            ("B", "thrust"),
            ("X", "shield"),
            ("Y", "doomsday device"),
        ]
    }
}
