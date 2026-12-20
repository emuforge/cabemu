//! Nintendo's Monkey Magic.
//!
//! Port of MAME 0.289's `src/mame/nintendo/mmagic.cpp` by Dirk Best (GPL-2.0-or-later). An 8085A at 3
//! MHz with 32x16 characters of 8x12 dots and a ball of four dots. MAME has recordings for the eight
//! sounds, whose circuit nobody has published: they are approximations here.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_i8080::{Bus, Cpu};
use forge_state::{StateIo, Stateful};
pub use roms::ROM_SETS;

use crate::kit::cues::{Cue, Cues};
use crate::kit::gfx::RGB3;
use crate::kit::paddle::Paddle;
use crate::kit::{BLACK, Board, Screen, Shell, region_in};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "mmagic", family_name: "Nintendo Monkey Magic", create };

/// The 8085's clock, and its cycles in a line.
const CLOCK: u64 = 3_072_000;
const LINE: u64 = 192;
/// Lines in a frame, which starts with the 72 blank ones.
const LINES: u64 = 264;
const BLANK: u64 = 72;
const FRAME: u64 = LINE * LINES;

const BEEP: Cue = Cue { low_pass: 5_000.0, level: 10_000.0, ..Cue::BASE };

/// The bricks by their rows, the walls, the bat, the monkey's parts and the lost ball.
static SOUNDS: [Cue; 8] = [
    Cue { tone: (880.0, 880.0), envelope: (0.001, 0.04, 0.015), length: 0.09, ..BEEP },
    Cue { tone: (660.0, 660.0), envelope: (0.001, 0.04, 0.015), length: 0.09, ..BEEP },
    Cue { tone: (1_100.0, 1_100.0), envelope: (0.001, 0.04, 0.015), length: 0.09, ..BEEP },
    Cue { tone: (440.0, 440.0), envelope: (0.001, 0.05, 0.02), length: 0.11, ..BEEP },
    Cue { tone: (440.0, 880.0), envelope: (0.001, 0.2, 0.04), length: 0.3, ..BEEP },
    Cue { tone: (1_320.0, 1_320.0), envelope: (0.001, 0.05, 0.02), length: 0.11, ..BEEP },
    Cue {
        tone: (700.0, 1_400.0),
        wobble: (14.0, 0.25),
        envelope: (0.002, 0.6, 0.06),
        length: 0.8,
        ..BEEP
    },
    Cue { tone: (330.0, 90.0), envelope: (0.002, 0.4, 0.1), length: 0.7, ..BEEP },
];

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut rom: Box<[u8; 0x1800]> = region_in(set, "maincpu")?;
    rom[0x1400..].fill(0xFF);
    let mut tiles: Box<[u8; 0x800]> = region_in(set, "tiles")?;
    tiles[0x600..].fill(0xFF);
    let colours: Box<[u8; 0x200]> = region_in(set, "colors")?;
    let board = MonkeyMagic {
        cpu: Cpu::new_8085(),
        main: Main {
            rom,
            ram: Box::new([0; 0x200]),
            video: Box::new([0; 0x200]),
            ball: [0; 2],
            control: 0,
            ports: [0; 4],
            paddle: Paddle::new(0x80, 0, 255, false, 30),
            blank: true,
            latch: 0,
            cues: Cues::new(&SOUNDS, 1),
        },
        tiles,
        // The PROM's outputs are inverted.
        colours: colours.map(|c| !c & 7),
        speed: 100,
    };
    let tags = ["IN0", "IN1", "DIPSW", "ANALOG1"];
    Shell::boxed(set, config, include_str!("ports.tsv"), &tags, board)
}

struct Main {
    rom: Box<[u8; 0x1800]>,
    ram: Box<[u8; 0x200]>,
    video: Box<[u8; 0x200]>,
    ball: [u8; 2],
    /// Bit 3 turns the picture, bit 6 chooses the colours.
    control: u8,
    ports: [u8; 4],
    paddle: Paddle,
    blank: bool,
    latch: u8,
    cues: Cues,
}

impl Bus for Main {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match a {
            0..0x1800 => self.rom[a],
            0x2000..0x2200 => self.ram[a & 0x1FF],
            0x3000..0x3200 => self.video[a & 0x1FF],
            0x8004 => 0xFE | u8::from(self.blank),
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        match a {
            0x2000..0x2200 => self.ram[a & 0x1FF] = value,
            0x3000..0x3200 => self.video[a & 0x1FF] = value,
            0x8002 | 0x8003 => self.ball[a & 1] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u8, _at: u64) -> u8 {
        match port {
            0x85 => self.paddle.value(),
            // Turned for the second player, the board reads the other half.
            0x86 if self.control & 8 != 0 => self.ports[0],
            0x86 => self.ports[1] | self.ports[0] & !1,
            0x87 => self.ports[2],
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u8, value: u8, at: u64) {
        match port {
            0x80 => self.control = value,
            0x81 => {
                let value = !value;
                if value != self.latch {
                    self.cues.run_to(at, CLOCK);
                    if value & 0x80 != 0 {
                        self.cues.start(0, usize::from(self.latch & 7), false);
                    }
                    self.latch = value;
                }
            }
            _ => {}
        }
    }
}

struct MonkeyMagic {
    cpu: Cpu,
    main: Main,
    tiles: Box<[u8; 0x800]>,
    colours: [u8; 0x200],
    speed: u64,
}

impl MonkeyMagic {
    fn draw(&self, mut screen: Screen<'_>) {
        let m = &self.main;
        let flip = m.control & 8 != 0;
        let base = if m.control & 0x40 != 0 { 0x80 } else { 0 };
        let mut lines = vec![[BLACK; 256]; 192];
        for (n, &code) in m.video.iter().enumerate() {
            let code = usize::from(code & 0x7F);
            let pen = RGB3[usize::from(self.colours[code | base])];
            for y in 0..12 {
                // Each half of a byte is drawn from its lowest bit.
                let dots = self.tiles[code * 16 + y];
                let cell = &mut lines[n / 32 * 12 + y][n % 32 * 8..][..8];
                for (x, to) in cell.iter_mut().enumerate() {
                    // Bit 0 of an offset is a byte's highest bit.
                    *to = if dots >> (4 + (x & 3)) & 1 == 0 && x < 4
                        || x >= 4 && dots >> (x & 3) & 1 == 0
                    {
                        pen
                    } else {
                        BLACK
                    };
                }
            }
        }
        let [x, y] = m.ball.map(usize::from);
        if x != 0xFF {
            let y = (y >> 4) * 12 + (y & 15);
            for line in lines.iter_mut().skip(y).take(4) {
                for to in line.iter_mut().skip(x).take(4) {
                    *to = [255; 4];
                }
            }
        }
        for (y, mut line) in lines.into_iter().enumerate() {
            if flip {
                line.reverse();
            }
            screen.row(if flip { 191 - y } else { y }).copy_from_slice(&line);
        }
    }

    fn run(&mut self, until: u64) {
        if self.speed == 100 {
            self.cpu.run(&mut self.main, until);
            return;
        }
        let now = self.cpu.cycles();
        let end = now + until.saturating_sub(now) * self.speed / 100;
        self.cpu.run(&mut self.main, end);
        self.cpu.set_cycles(until);
    }
}

impl Board for MonkeyMagic {
    fn summary(&self) -> String {
        "Nintendo Monkey Magic (8085A at 3 MHz, analog effects)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (CLOCK, FRAME)
    }

    fn frame(&mut self, n: u64, i: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        self.main.ports.copy_from_slice(ports);
        if i.pads[0].has(ArcadePad::BTN1) || i.pointer.left {
            self.main.ports[0] &= !1;
            self.main.ports[1] &= !1;
        }
        self.main.paddle.turn(i, 0, true);
        self.main.blank = true;
        self.run(n * FRAME + BLANK * LINE);
        self.main.blank = false;
        self.run((n + 1) * FRAME);
        self.main.cues.run_to((n + 1) * FRAME, CLOCK);
        if let Some(s) = screen {
            self.draw(s);
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.cues.mix(mixer, 128);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.main.control = 0;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MMAG", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, m.ram, m.video, m.ball, m.control, m.ports, m.paddle);
            state_all!(io, m.blank, m.latch, m.cues);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![("Left stick, D-pad, mouse", "move the bat"), ("A or click", "serve")]
    }
}
