//! Atari's Super Breakout.
//!
//! Port of MAME 0.289's `src/mame/atari/sbrkout.cpp` by Mike Balfour (BSD-3-Clause). A 6502 at 756 kHz,
//! 32x28 characters and three balls of 3x3 dots behind coloured strips, and sound that is one of the
//! picture's own line counters. The paddle's potentiometer ends the charge of a capacitor, which
//! interrupts the program: it reads the line then.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_state::{StateIo, Stateful};
pub use roms::ROM_SETS;

use crate::frame::line_end;
use crate::kit::chips::Level;
use crate::kit::mos6502::{self, START, Side};
use crate::kit::paddle::Paddle;
use crate::kit::{BLACK, Board, Rgba, Screen, Shell, region_in};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "sbrkout", family_name: "Atari Super Breakout", create };

const CLOCK: u64 = 756_000;
/// Cycles in a line of 384 dots, and lines in a frame, which starts at line 224.
const LINE: u64 = 48;
const LINES: u64 = 262;
const FIRST: u64 = 224;
/// Where the program finds the balls in the picture's RAM: their places across and down, and behind
/// each one its picture; and the mask of the sound.
const BALLS: usize = 0x390;
const SOUND: usize = 0x391;

/// The strips over the picture, from `src/mame/layout/sbrkout.lay` (CC0-1.0): where each ends from
/// the top of the standing picture, and its colour in percent.
const STRIPS: [(f32, [u16; 3]); 6] = [
    (41.0, [30, 33, 100]),
    (72.5, [95, 55, 15]),
    (105.0, [25, 90, 30]),
    (231.5, [98, 100, 33]),
    (240.0, [30, 33, 100]),
    (256.0, [100, 100, 100]),
];

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let board = Breakout {
        cpu: Cpu::new(Variant::Nmos),
        main: Main {
            rom: region_in(set, "maincpu")?,
            ram: Box::new([0; 0x400]),
            ports: [0; 5],
            game: 0,
            pot: [false; 2],
            masks: [true; 2],
            start: 0,
            late: false,
            irq: false,
            due: u64::MAX,
            now: START,
        },
        characters: region_in(set, "gfx1")?,
        balls: region_in(set, "gfx2")?,
        tints: std::array::from_fn(|x| {
            // The picture stands on its right side.
            let top = 256.0 - x as f32 - 0.5;
            let strip = STRIPS.iter().find(|s| top < s.0).unwrap_or(&STRIPS[5]);
            let [r, g, b] = strip.1.map(|v| (v * 255 / 100) as u8);
            [r, g, b, 255]
        }),
        paddle: Paddle::new(0x80, 0, 0xFF, false, 30),
        chosen: false,
        speaker: Level::new(16),
        speed: 100,
    };
    let tags = ["DIPS", "COIN", "START", "SERVICE", "SERVE"];
    Shell::boxed(set, config, include_str!("ports.tsv"), &tags, board)
}

struct Main {
    rom: Box<[u8; 0x4000]>,
    /// The picture; its last 128 bytes are the zero page and the stack, too.
    ram: Box<[u8; 0x400]>,
    ports: [u8; 5],
    /// The dial with the three games.
    game: u8,
    /// The two potentiometers' capacitors are charged, and what keeps that from the program.
    pot: [bool; 2],
    masks: [bool; 2],
    /// The cycle where line 0 of the frame starts.
    start: u64,
    /// The beam was past the middle when the line was read.
    late: bool,
    irq: bool,
    due: u64,
    now: u64,
}

impl Main {
    /// The beam's dot and line.
    fn beam(&self, at: u64) -> (u64, u64) {
        let x = at + LINE * LINES - self.start;
        (x % LINE * 8, x / LINE % LINES)
    }

    fn switches(&self, n: usize) -> u8 {
        let dips = self.ports[0];
        let mut value = match n & 0x0B {
            0 => dips << 6 | 0x3F,
            1 => dips << 4 | 0x3F,
            2 => dips | 0x3F,
            3 => dips << 2 | 0x3F,
            _ => 0xFF,
        };
        let pot = |n: usize| u8::from(self.pot[n] && !self.masks[n]) << 7 | 0x7F;
        value &= match n & 0x17 {
            0 => self.game << 7 | 0x7F,
            4 => pot(0),
            5 => pot(1),
            6 => self.ports[4],
            7 => self.game << 6 | 0x7F,
            _ => 0xFF,
        };
        value
    }
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16) -> u8 {
        let at = self.now;
        self.now += 1;
        let a = usize::from(address & 0x3FFF);
        match a {
            0..0x400 => self.ram[0x380 | a & 0x7F],
            0x400..0x800 => self.ram[a & 0x3FF],
            0x2800.. => self.rom[a],
            0x800..0x840 => self.switches(a & 0x3F),
            0x840..0x880 => self.ports[1],
            0x880..0x8C0 => self.ports[2],
            0x8C0..0x900 => self.ports[3],
            0xC00..0x1000 => {
                let (dot, line) = self.beam(at);
                self.late = (128..256).contains(&dot);
                line as u8
            }
            0x1000..0x1400 => u8::from(self.late) << 7 | 0x7F,
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8) {
        self.now += 1;
        let a = usize::from(address & 0x3FFF);
        match a {
            0..0x400 => self.ram[0x380 | a & 0x7F] = value,
            0x400..0x800 => self.ram[a & 0x3FF] = value,
            // A latch of eight bits, which the address sets.
            0xC50..0xC70 => {
                let n = (a >> 4 & 7) - 5;
                self.masks[n] = a & 1 == 0;
                self.pot[n] = false;
            }
            0xE00..0xE80 => self.irq = false,
            _ => {}
        }
    }

    fn nmi(&mut self) -> bool {
        (0..2).any(|n| self.pot[n] && !self.masks[n])
    }

    fn irq(&mut self) -> bool {
        self.irq || self.now >= self.due
    }
}

impl Side for Main {
    fn now(&self) -> u64 {
        self.now
    }

    fn quiet_until(&self, until: u64) -> u64 {
        until
    }

    fn peek(&self, address: u16) -> Option<u8> {
        let a = usize::from(address & 0x3FFF);
        match a {
            0..0x400 => Some(self.ram[0x380 | a & 0x7F]),
            0x400..0x800 => Some(self.ram[a & 0x3FF]),
            0x2800.. => Some(self.rom[a]),
            _ => None,
        }
    }

    fn pass(&mut self, cycles: u64) {
        self.now += cycles;
    }

    fn set_now(&mut self, at: u64) {
        self.now = at;
    }
}

struct Breakout {
    cpu: Cpu,
    main: Main,
    characters: Box<[u8; 0x400]>,
    balls: Box<[u8; 0x20]>,
    /// The strips' colour of each column.
    tints: [Rgba; 256],
    paddle: Paddle,
    /// The button that turns the dial was held.
    chosen: bool,
    speaker: Level,
    speed: u64,
}

impl Breakout {
    fn draw(&self, screen: &mut Screen<'_>, from: usize, to: usize) {
        let ram = &self.main.ram;
        for y in from..to.min(224) {
            let out = screen.row(y);
            for (column, cell) in out.as_chunks_mut::<8>().0.iter_mut().enumerate() {
                let code = ram[y / 8 * 32 + column];
                let code = if code & 0x80 != 0 { usize::from(code & 0x3F) } else { 0 };
                let at = code * 8 + y % 8;
                // Each chip has half of a character.
                let dots = self.characters[at] << 4 | self.characters[0x200 + at] & 15;
                for (n, to) in cell.iter_mut().enumerate() {
                    let lit = dots << n & 0x80 != 0;
                    *to = if lit { self.tints[column * 8 + n] } else { BLACK };
                }
            }
            for ball in ram[BALLS..BALLS + 6]
                .as_chunks::<2>()
                .0
                .iter()
                .zip(ram[BALLS + 8..BALLS + 14].as_chunks::<2>().0)
            {
                let ([across, _], [down, picture]) = ball;
                let row = y as i32 - (240 - i32::from(*down));
                if (0..3).contains(&row) {
                    let dots = self.balls[usize::from(picture >> 7) * 3 + row as usize];
                    for n in (0..3).filter(|n| dots << n & 0x80 != 0) {
                        if let Ok(x) = usize::try_from(248 - i32::from(*across) + n)
                            && x < 256
                        {
                            out[x] = self.tints[x];
                        }
                    }
                }
            }
        }
    }

    /// Runs to a place in the frame, in dots since its start.
    fn run(&mut self, dots: u64, irq: bool) {
        let until = line_end(dots, CLOCK, CLOCK * 8, 1);
        self.main.due = if irq { mos6502::irq_at(until, self.speed) } else { u64::MAX };
        mos6502::run_at("maincpu", &mut self.cpu, &mut self.main, until, self.speed);
        self.main.due = u64::MAX;
        self.main.irq |= irq;
    }
}

impl Board for Breakout {
    fn summary(&self) -> String {
        "Atari Super Breakout (6502 at 756 kHz)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (CLOCK, LINE * LINES)
    }

    fn frame(&mut self, n: u64, i: &FrameInput, ports: &[u8], mut screen: Option<Screen<'_>>) {
        self.main.ports.copy_from_slice(ports);
        let pad = i.pads[0];
        if pad.has(ArcadePad::BTN1) || i.pointer.left {
            self.main.ports[4] |= 0x80;
        }
        let choose = pad.has(ArcadePad::BTN2) || pad.has(ArcadePad::BTN3) || i.pointer.right;
        if choose && !self.chosen {
            // Progressive, double, cavity.
            self.main.game = [2, 0, 1][usize::from(self.main.game) % 3];
        }
        self.chosen = choose;
        self.paddle.turn(i, 0, true);
        let start = n * LINES;
        self.main.start = (start + LINES - FIRST) * LINE;
        // The capacitor is charged on this line and in this half of it.
        let pot = u64::from(self.paddle.value());
        let charged = (LINES - FIRST + 56 + pot / 2) * 384 + pot % 2 * 128;
        let mut charged = (n > 0).then_some(start * 384 + charged);
        let mut shown = 0;
        for step in 0..=LINES / 4 {
            // Lines 224, 228, ... 260, 0, 4, ... 220.
            let line = if step < 10 { FIRST + step * 4 } else { (step - 10) * 4 };
            let since = if step < 10 { step * 4 } else { LINES - FIRST + line };
            let at = (start + since) * 384;
            if let Some(dot) = charged.filter(|&d| d < at) {
                self.run(dot, false);
                self.main.pot[0] = true;
                charged = None;
            }
            if n > 0 || since > 0 {
                self.run(at, line % 32 == 16);
            }
            if step > 10
                && let Some(s) = &mut screen
            {
                self.draw(s, shown, line as usize);
                shown = line as usize;
            }
            let on = self.main.ram[SOUND] & (line >> 2) as u8 != 0;
            self.speaker.set(i32::from(on) * 32_000, (start + since) * LINE);
        }
        self.run((start + LINES) * 384, false);
        if let Some(s) = &mut screen {
            self.draw(s, shown, 224);
        }
        self.speaker.run_to((start + LINES) * LINE);
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.speaker.mix(mixer, 256);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.main.irq = false;
        (self.main.pot, self.main.masks) = ([false; 2], [true; 2]);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SBRK", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, m.ram, m.ports, m.game, m.pot, m.masks, m.start, m.late);
            state_all!(io, m.irq, m.now, self.paddle, self.chosen, self.speaker);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![
            ("Left stick, D-pad, mouse", "move the paddle"),
            ("A, click", "serve"),
            ("B, X, second click", "choose progressive, double or cavity"),
        ]
    }
}
