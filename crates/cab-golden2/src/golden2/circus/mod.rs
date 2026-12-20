//! Exidy's first 6502 board: Circus, Robot Bowl, Crash and Rip Cord.
//!
//! Port of MAME 0.289's `src/mame/exidy/circus.cpp`, `circus_v.cpp` and `circus_a.cpp` by Mike
//! Coates (BSD-3-Clause). A 6502 at 705.6 kHz, 32x32 characters and one object of 16x16 dots. On
//! Circus and Rip Cord a line where the object meets the background interrupts the CPU. The
//! sounds are a one-bit output and analog effects of which MAME has recordings; here they are
//! approximations, as no circuit of them is published.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_state::{StateIo, Stateful};
pub use roms::ROM_SETS;

use crate::kit::cues::{Cue, Cues, Wave};
use crate::kit::discrete::{Astable, Mixer, MixerParts, Monostable, Rc, Samples, k, u};
use crate::kit::mos6502::{self, Side};
use crate::kit::paddle::Paddle;
use crate::kit::{BLACK, Board, Rgba, Screen, Shell, region, region_in};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "circus", family_name: "Exidy 6502 V1", create };

/// The CPU's clock, 11.289 MHz over 16 in whole Hz as MAME has it, and the dots', over 2.
const CLOCK: u64 = 705_562;
const DOTS: u64 = 5_644_500;
/// Dots in a line, and lines in a frame, which starts with its 24 blank ones.
const LINE: u64 = 336;
const LINES: u64 = 280;
const BLANK: u64 = 24;
const FRAME: u64 = LINE * LINES;
const WIDTH: usize = 248;
const HEIGHT: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Game {
    Circus,
    RobotBowl,
    Crash,
    RipCord,
}

/// Noise alone, for a cue.
const NOISE: Cue = Cue { tone: (0.0, 0.0), noise: 1.0, ..Cue::BASE };

/// Circus: a balloon's pop, a miss, a bounce.
static CIRCUS: [Cue; 3] = [
    Cue {
        hiss: (12_000.0, 6_000.0),
        low_pass: 5_000.0,
        envelope: (0.001, 0.008, 0.014),
        length: 0.09,
        level: 16_000.0,
        ..NOISE
    },
    Cue {
        tone: (700.0, 70.0),
        wave: Wave::Triangle,
        noise: 0.1,
        low_pass: 3_000.0,
        envelope: (0.004, 0.7, 0.15),
        length: 1.2,
        level: 14_000.0,
        ..Cue::BASE
    },
    Cue {
        tone: (170.0, 560.0),
        wave: Wave::Triangle,
        wobble: (16.0, 0.25),
        low_pass: 3_500.0,
        envelope: (0.002, 0.12, 0.08),
        length: 0.42,
        level: 15_000.0,
        ..Cue::BASE
    },
];

/// Robot Bowl: the pins, the ball on the alley, the ball dropped, demerit and reward.
static ROBOT_BOWL: [Cue; 5] = [
    Cue {
        hiss: (7_000.0, 2_500.0),
        low_pass: 3_500.0,
        envelope: (0.001, 0.05, 0.12),
        length: 0.5,
        level: 9_000.0,
        ..NOISE
    },
    Cue {
        hiss: (900.0, 900.0),
        low_pass: 350.0,
        envelope: (0.05, 1.2, 0.2),
        length: 1.8,
        level: 9_000.0,
        ..NOISE
    },
    Cue {
        tone: (110.0, 55.0),
        wave: Wave::Triangle,
        noise: 0.25,
        hiss: (2_000.0, 800.0),
        low_pass: 700.0,
        envelope: (0.001, 0.03, 0.07),
        length: 0.3,
        level: 11_000.0,
        ..Cue::BASE
    },
    Cue {
        tone: (130.0, 80.0),
        low_pass: 1_500.0,
        envelope: (0.004, 0.6, 0.1),
        length: 0.9,
        level: 5_000.0,
        ..Cue::BASE
    },
    Cue {
        tone: (900.0, 900.0),
        wobble: (9.0, 0.3),
        low_pass: 4_000.0,
        envelope: (0.004, 0.8, 0.1),
        length: 1.1,
        level: 4_500.0,
        ..Cue::BASE
    },
];

/// Crash: the crash, tyres that skid, and the motor at two speeds.
static CRASH: [Cue; 4] = [
    Cue {
        hiss: (7_000.0, 1_500.0),
        low_pass: 2_200.0,
        envelope: (0.003, 0.2, 0.35),
        length: 1.6,
        level: 14_000.0,
        ..NOISE
    },
    Cue {
        tone: (1_450.0, 1_250.0),
        wobble: (31.0, 0.12),
        noise: 0.3,
        low_pass: 4_000.0,
        envelope: (0.004, 0.12, 0.06),
        length: 0.3,
        level: 2_600.0,
        ..Cue::BASE
    },
    Cue {
        tone: (92.0, 92.0),
        wobble: (23.0, 0.1),
        low_pass: 420.0,
        envelope: (0.0, 0.0, 0.0),
        length: 1.0,
        level: 2_600.0,
        ..Cue::BASE
    },
    Cue {
        tone: (58.0, 58.0),
        wobble: (14.0, 0.1),
        low_pass: 420.0,
        envelope: (0.0, 0.0, 0.0),
        length: 1.0,
        level: 2_600.0,
        ..Cue::BASE
    },
];

/// Rip Cord: the splash, the scream, the parachute and the whistle of the fall.
static RIP_CORD: [Cue; 4] = [
    Cue {
        hiss: (9_000.0, 3_000.0),
        low_pass: 3_000.0,
        envelope: (0.01, 0.1, 0.3),
        length: 1.4,
        level: 18_000.0,
        ..NOISE
    },
    Cue {
        tone: (1_300.0, 700.0),
        wave: Wave::Triangle,
        wobble: (7.0, 0.15),
        low_pass: 4_000.0,
        envelope: (0.02, 0.9, 0.2),
        length: 1.4,
        level: 12_000.0,
        ..Cue::BASE
    },
    Cue {
        hiss: (4_000.0, 1_500.0),
        low_pass: 1_800.0,
        envelope: (0.002, 0.05, 0.08),
        length: 0.35,
        level: 18_000.0,
        ..NOISE
    },
    Cue {
        tone: (1_900.0, 900.0),
        wave: Wave::Triangle,
        low_pass: 5_000.0,
        envelope: (0.03, 1.2, 0.2),
        length: 1.7,
        level: 10_000.0,
        ..Cue::BASE
    },
];

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let (game, cues, channels) = match set.desc.canonical_parent() {
        "robotbwl" => (Game::RobotBowl, &ROBOT_BOWL[..], 5),
        "crash" => (Game::Crash, &CRASH[..], 2),
        "ripcord" => (Game::RipCord, &RIP_CORD[..], 4),
        _ => (Game::Circus, &CIRCUS[..], 3),
    };
    let side = Map {
        game,
        rom: region_in(set, "maincpu")?,
        ram: Box::new(std::array::from_fn(|i| if i & 1 != 0 { 0xF0 } else { 0 })),
        video: Box::new([0; 0x400]),
        object: [0; 3],
        ports: [0; 2],
        paddle: Paddle::new(115, 64, 167, game == Game::RipCord, 26),
        irq: false,
        due: u64::MAX,
        blank: false,
        now: mos6502::START,
        last: 0,
        music: Music::new(game),
        cues: Cues::new(cues, channels),
    };
    let object = region(set, "gfx2")?;
    let board = Circus {
        cpu: Cpu::new(Variant::Nmos),
        side,
        characters: region_in(set, "gfx1")?,
        objects: objects(object, game),
        lines: lines(game),
        sheet: (0..HEIGHT).map(|y| std::array::from_fn(|x| sheet(game, x, y))).collect(),
        speed: 100,
    };
    Shell::boxed(set, config, include_str!("ports.tsv"), &["INPUTS", "DSW", "PADDLE"], board)
}

/// The coloured sheets of MAME 0.289's `src/mame/layout/circus.lay` and `crash.lay` (CC0-1.0).
fn sheet(game: Game, x: usize, y: usize) -> Rgba {
    match game {
        Game::Circus => match y {
            20..=35 => [54, 165, 233, 255],
            36..=48 => [82, 255, 82, 255],
            49..=64 => [255, 255, 82, 255],
            _ => [255; 4],
        },
        Game::Crash if (87..160).contains(&x) && (86..169).contains(&y) => [102, 255, 153, 255],
        Game::Crash => [102, 242, 255, 255],
        _ => [255; 4],
    }
}

/// The object's pictures, a word a row with the leftmost dot on top.
fn objects(rom: &[u8], game: Game) -> Vec<[u16; 16]> {
    let at = |i: usize| rom.get(i).copied().unwrap_or(0);
    if game == Game::RobotBowl {
        // One ball of 8x8, inverted in its PROM.
        return vec![std::array::from_fn(|y| if y < 8 { u16::from(!at(y)) << 8 } else { 0 })];
    }
    let row = |n: usize, y: usize| u16::from_be_bytes([at(n * 32 + y), at(n * 32 + 16 + y)]);
    (0..16).map(|n| std::array::from_fn(|y| row(n, y))).collect()
}

/// The lines that the board's sync PROMs draw, a word for each 8 dots of a row.
fn lines(game: Game) -> Vec<[u8; 32]> {
    let mut out = vec![[0u8; 32]; HEIGHT];
    let mut line = |x1: usize, y1: usize, x2: usize, y2: usize, dotted: bool| {
        let skip = if dotted { 2 } else { 1 };
        let mut put = |x: usize, y: usize| {
            if x < 256 && y < HEIGHT {
                out[y][x / 8] |= 0x80 >> (x % 8);
            }
        };
        if x1 == x2 {
            (y1..=y2).rev().step_by(skip).for_each(|y| put(x1, y));
        } else {
            (x1..=x2).rev().step_by(skip).for_each(|x| put(x, y1));
        }
    };
    match game {
        Game::Circus => {
            line(0, 16, 255, 16, false);
            line(0, 248, 255, 248, true);
            line(0, 16, 0, 255, false);
            line(247, 16, 247, 255, false);
            for y in [136, 192] {
                line(0, y, 17, y, false);
                line(231, y, 248, y, false);
            }
        }
        Game::RipCord => {
            line(0, 16, 255, 16, false);
            line(0, 16, 0, 255, false);
            line(247, 16, 247, 255, false);
        }
        Game::RobotBowl => {
            let mut card = |x: usize, y: usize| {
                let (ex, ey) = (x + 24, y + 26);
                line(x, y, ex, y, false);
                line(x, ey, ex, ey, false);
                line(x, y, x, ey, false);
                line(ex, y, ex, ey, false);
                let ey = y + 10;
                line(x + 8, ey, ex, ey, false);
                line(x + 8, y, x + 8, ey, false);
                line(x + 16, y, x + 16, ey, false);
            };
            for x in [0, 152] {
                for y in [31, 63, 95] {
                    for n in [15, 39, 63] {
                        card(x + n, y);
                    }
                }
                card(x + 39, 127);
            }
            for x in [39, 191] {
                line(x, 137, x + 8, 137, false);
            }
            line(103, 17, 103, 205, false);
            line(111, 17, 111, 203, true);
            line(152, 17, 152, 205, false);
            line(144, 17, 144, 203, true);
        }
        Game::Crash => {}
    }
    out
}

/// The one-bit output behind its filter, and Crash's beeper.
struct Music {
    game: Game,
    /// The amplifier is on, and the output's level.
    on: bool,
    bit: bool,
    beep: bool,
    low: Rc,
    high: Rc,
    /// Crash: a 555 gates another one.
    gate: Monostable,
    tone: Astable,
    mixer: Mixer,
    samples: Samples,
}

impl Music {
    fn new(game: Game) -> Self {
        Self {
            game,
            on: false,
            bit: false,
            beep: false,
            low: Rc::new(k(10.0), u(0.47)),
            high: Rc::new(if game == Game::RobotBowl { k(32.0) } else { k(50.0) }, u(0.1)),
            gate: Monostable::new(5.0, k(22.0), u(0.47)),
            tone: Astable::new(5.0, k(4.7), k(4.7), u(0.1)),
            mixer: Mixer::new(&MixerParts {
                inputs: &[(k(22.0), u(0.1)), (k(5.0), u(0.1))],
                r_f: k(100.0),
                c_amp: u(0.1),
                gain: 10_000.0,
                ..MixerParts::NONE
            }),
            samples: Samples::default(),
        }
    }

    fn run_to(&mut self, at: u64) {
        let Self { game, on, bit, beep, low, high, gate, tone, mixer, samples } = self;
        let level = if *bit { 1.0 } else { 0.0 };
        samples.run_to(at, CLOCK, || {
            let v = match game {
                Game::Circus | Game::RipCord => high.high((1.0 - level) * 20_000.0),
                Game::RobotBowl => high.high(low.low(level * 30_000.0)),
                Game::Crash => {
                    // R63 at 90% and R39 at 40%, as MAME sets them.
                    let music = level * 0.9 * (5.0 * 100.0 / 147.0 - 0.5) + 0.5;
                    let open = gate.step(true, std::mem::take(beep));
                    let tone = tone.step(open, None).square(3.8) * 0.4;
                    mixer.step(&[music, tone])
                }
            };
            if *on { v } else { 0.0 }
        });
    }
}

impl Stateful for Music {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.on, self.bit, self.beep, self.low, self.high, self.gate, self.tone);
        state_all!(io, self.mixer, self.samples);
    }
}

/// Everything on the 6502's bus.
struct Map {
    game: Game,
    rom: Box<[u8; 0x1000]>,
    ram: Box<[u8; 0x200]>,
    video: Box<[u8; 0x400]>,
    /// The object's X and Y, counted from the far corner, and its picture.
    object: [u8; 3],
    ports: [u8; 2],
    paddle: Paddle,
    irq: bool,
    /// The cycle of an interrupt that is certain to come, for an instruction that runs past it.
    due: u64,
    blank: bool,
    now: u64,
    /// The last byte of the sound latch.
    last: u8,
    music: Music,
    cues: Cues,
}

impl Map {
    fn sound_sync(&mut self) {
        self.music.run_to(self.now);
        self.cues.run_to(self.now, CLOCK);
    }

    fn sound(&mut self, value: u8) {
        self.sound_sync();
        self.object[2] = value;
        // Bit 7 takes the amplifier's power.
        self.music.on = value & 0x80 == 0;
        self.cues.mute(value & 0x80 != 0);
        let old = std::mem::replace(&mut self.last, value);
        if self.game == Game::RobotBowl {
            let cues = [(0x40, 0), (0x20, 1), (0x10, 2), (0x02, 3), (0x01, 4)];
            for (bit, cue) in cues {
                if value & bit != 0 {
                    self.cues.start(cue, cue, false);
                }
            }
            self.music.bit = value & 8 != 0;
            return;
        }
        let what = value >> 4 & 7;
        if what < 2 {
            self.music.bit = what == 1;
        }
        match (self.game, what) {
            (Game::Crash, 2) => self.cues.start(0, 0, false),
            (Game::Crash, 3 | 5) => self.music.beep = true,
            (Game::Crash, 4) => self.cues.start(1, 1, false),
            (Game::Crash, 6 | 7) if old >> 4 & 7 != what => {
                self.cues.start(1, usize::from(what) - 4, true);
            }
            (Game::Circus | Game::RipCord, 2) => self.cues.start(0, 0, false),
            (Game::Circus | Game::RipCord, 4) => self.cues.start(1, 1, false),
            (Game::Circus | Game::RipCord, 6) => self.cues.start(2, 2, false),
            (Game::RipCord, 7) => self.cues.start(3, 3, false),
            _ => {}
        }
    }
}

impl Bus for Map {
    #[inline(always)]
    fn read(&mut self, address: u16) -> u8 {
        self.now += 1;
        let a = usize::from(address);
        match address >> 12 {
            0 => self.ram[a & 0x1FF],
            1 | 0xE | 0xF => self.rom[a & 0xFFF],
            4 | 5 => self.video[a & 0x3FF],
            0xA | 0xB => self.ports[0],
            0xC => {
                // Bit 7 is vertical blank; on Circus and Rip Cord it is inverted.
                let low = matches!(self.game, Game::Circus | Game::RipCord);
                self.ports[1] & 0x7F | u8::from(self.blank != low) << 7
            }
            0xD => {
                self.irq = false;
                if matches!(self.game, Game::Circus | Game::RipCord) {
                    self.paddle.value()
                } else {
                    0
                }
            }
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8) {
        self.now += 1;
        let a = usize::from(address);
        match address >> 12 {
            0 => self.ram[a & 0x1FF] = value,
            2 => self.object[0] = value,
            3 => self.object[1] = value,
            4 | 5 => self.video[a & 0x3FF] = value,
            8 | 9 => self.sound(value),
            _ => {}
        }
    }

    fn irq(&mut self) -> bool {
        self.irq || self.now >= self.due
    }
}

impl Side for Map {
    fn now(&self) -> u64 {
        self.now
    }

    fn quiet_until(&self, until: u64) -> u64 {
        until
    }

    fn peek(&self, address: u16) -> Option<u8> {
        let a = usize::from(address);
        match address >> 12 {
            0 => Some(self.ram[a & 0x1FF]),
            1 | 0xE | 0xF => Some(self.rom[a & 0xFFF]),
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

struct Circus {
    cpu: Cpu,
    side: Map,
    characters: Box<[u8; 0x800]>,
    objects: Vec<[u16; 16]>,
    lines: Vec<[u8; 32]>,
    /// The colour of each dot behind the cabinet's coloured sheet.
    sheet: Vec<[Rgba; WIDTH]>,
    speed: u64,
}

impl Circus {
    /// Draws row `y`; true where the object meets something that is lit.
    fn row(&self, y: usize, out: Option<&mut [Rgba]>) -> bool {
        let s = &self.side;
        let codes = &s.video[y / 8 * 32..][..32];
        let mut dots: [u8; 32] = std::array::from_fn(|n| {
            self.characters[usize::from(codes[n]) * 8 + y % 8] | self.lines[y][n]
        });
        let size = if s.game == Game::RobotBowl { 8 } else { 16 };
        let left = 256 - i32::from(s.object[1]) - size;
        let top = 256 - i32::from(s.object[0]) - size - 1;
        let row = (y as i32 - top) & 0xFF;
        let mut met = false;
        if row < size {
            let picture = &self.objects[usize::from(s.object[2]) % self.objects.len()];
            let line = picture[row as usize];
            for x in (0..16).filter(|x| line << x & 0x8000 != 0) {
                let at = (left + x) as usize & 0xFF;
                if at < WIDTH {
                    let (byte, bit) = (at / 8, 0x80 >> (at % 8));
                    met |= dots[byte] & bit != 0;
                    dots[byte] |= bit;
                }
            }
        }
        if let Some(out) = out {
            let cells = out.as_chunks_mut::<8>().0.iter_mut();
            for ((to, d), tint) in cells.zip(dots).zip(self.sheet[y].as_chunks::<8>().0) {
                *to = std::array::from_fn(|x| if d << x & 0x80 != 0 { tint[x] } else { BLACK });
            }
        }
        met
    }

    fn run(&mut self, dot: u64, irq: bool) {
        let until = crate::frame::line_end(dot, CLOCK, DOTS, 1);
        self.side.due = if irq { mos6502::irq_at(until, self.speed) } else { u64::MAX };
        mos6502::run_at("maincpu", &mut self.cpu, &mut self.side, until, self.speed);
        self.side.due = u64::MAX;
        self.side.irq |= irq;
    }
}

impl Board for Circus {
    fn summary(&self) -> String {
        "Exidy 6502 V1 (6502 at 706 kHz, one-bit music and analog effects)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (DOTS, FRAME)
    }

    fn frame(&mut self, n: u64, i: &FrameInput, ports: &[u8], mut screen: Option<Screen<'_>>) {
        self.side.ports.copy_from_slice(&ports[..2]);
        self.side.paddle.turn(i, 0, true);
        if self.side.game == Game::RobotBowl {
            for (button, bit) in [(ArcadePad::BTN3, 8), (ArcadePad::BTN4, 4)] {
                self.side.ports[0] |= if i.pads[0].has(button) { bit } else { 0 };
            }
        }
        let start = n * FRAME;
        self.side.blank = true;
        // Crash is interrupted as vertical blank starts and as it ends.
        let crash = self.side.game == Game::Crash;
        self.side.irq |= crash && n > 0;
        self.run(start + BLANK * LINE, crash);
        self.side.blank = false;
        let meets = matches!(self.side.game, Game::Circus | Game::RipCord);
        if meets {
            for y in 0..HEIGHT {
                let met = self.row(y, screen.as_mut().map(|s| s.row(y)));
                self.side.irq |= met;
                self.run(start + (BLANK + y as u64 + 1) * LINE, false);
            }
        } else {
            self.run(start + FRAME, false);
            if let Some(s) = &mut screen {
                for y in 0..HEIGHT {
                    self.row(y, Some(s.row(y)));
                }
            }
        }
        let s = &mut self.side;
        s.sound_sync();
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        let gain = match self.side.game {
            Game::Circus | Game::RipCord => 128,
            Game::RobotBowl => 256,
            Game::Crash => 205,
        };
        self.side.music.samples.mix(mixer, gain);
        self.side.cues.mix(mixer, 205);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.side.irq = false;
        self.side.object = [0; 3];
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CRCS", 1, |io, _| {
            let s = &mut self.side;
            state_all!(io, self.cpu, s.ram, s.video, s.object, s.ports, s.paddle, s.irq, s.blank);
            state_all!(io, s.now, s.last, s.music, s.cues);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.side.ram[..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        match self.side.game {
            Game::Circus => vec![("Left stick, D-pad, mouse", "move the seesaw")],
            Game::RobotBowl => vec![
                ("Left stick, D-pad", "move along the line"),
                ("A", "bowl"),
                ("X, Y", "hook left, hook right"),
                ("B", "button 2"),
            ],
            Game::Crash => vec![("Left stick, D-pad", "change lanes"), ("A", "speed up")],
            Game::RipCord => vec![
                ("Left stick, D-pad, mouse", "steer the parachute"),
                ("A", "jump"),
                ("B", "pull the rip cord"),
            ],
        }
    }
}
