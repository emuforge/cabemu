//! Nintendo's 8080 boards: Sheriff, HeliFire, Space Fever, Hi-Splitter and Space Launcher.
//!
//! Port of MAME 0.289's `src/mame/nintendo/n8080.cpp` by Pierpaolo Prazzoli (BSD-3-Clause). An 8080
//! at 2 MHz with a picture of 256x224, a bit a dot, whose colours come from a PROM, or on HeliFire
//! from a RAM, over a sky and a sea that counters draw.

mod roms;
mod sound;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_i8080::{Bus, Cpu};
use forge_state::{StateIo, Stateful};
pub use roms::ROM_SETS;
use sound::Sound;

use crate::frame::line_end;
use crate::kit::gfx::RGB3;
use crate::kit::inputs::eight_ways;
use crate::kit::{BLACK, Board, Rgba, Screen, Shell, region_in};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "n8080", family_name: "Nintendo 8080", create };

/// The 8080's clock, 20.16 MHz over 10, and its cycles in a line.
pub const CLOCK: u64 = 2_016_000;
const LINE: u64 = 128;
/// Lines in a frame, which starts at line 240 with the 32 that are blank.
const LINES: u64 = 256;
const BLANK: u64 = 32;
/// The line of the interrupt in the middle of the picture.
const MIDDLE: u64 = 128 - 16;
/// Space Fever's cannon is red for this many cycles after a shot: a one-shot of 68k and 10 uF.
const RED_CANNON: u64 = CLOCK * 374 / 1_000;

/// Which board it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Game {
    /// Space Fever, Hi-Splitter and Space Launcher.
    SpaceFever,
    /// Sheriff.
    Sheriff,
    /// HeliFire.
    HeliFire,
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let game = match set.desc.canonical_parent() {
        "sheriff" => Game::Sheriff,
        "helifire" => Game::HeliFire,
        _ => Game::SpaceFever,
    };
    let sky = (game == Game::HeliFire).then(|| Box::new(Sky::default()));
    let board = Board8080 {
        cpu: Cpu::new(),
        main: Main {
            game,
            rom: region_in(set, "maincpu")?,
            ram: Box::new([0; 0x4000]),
            colours: Box::new([0; 0x2000]),
            shift: 0,
            shift_by: 0,
            ports: [0; 4],
            latches: [0; 2],
            control: 0,
            red_until: 0,
            sound: Sound::new(game, region_in(set, "soundboard:cpu")?),
        },
        prom: if game == Game::HeliFire { Box::new([0; 0x400]) } else { region_in(set, "proms")? },
        sky,
        frames: 0,
        speed: 100,
    };
    let tags = ["IN0", "IN1", "IN2", "IN3"];
    Shell::boxed(set, config, include_str!("ports.tsv"), &tags, board)
}

struct Main {
    game: Game,
    rom: Box<[u8; 0x8000]>,
    ram: Box<[u8; 0x4000]>,
    colours: Box<[u8; 0x2000]>,
    shift: u16,
    shift_by: u8,
    ports: [u8; 4],
    /// The two latches to the sound board, of which the picture takes some bits.
    latches: [u8; 2],
    /// Sheriff's colour latch.
    control: u8,
    red_until: u64,
    sound: Sound,
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        if self.game == Game::HeliFire && a >= 0x8000 {
            return if a >> 13 == 6 { self.colours[a & 0x1FFF] } else { 0 };
        }
        if a & 0x4000 != 0 { self.ram[a & 0x3FFF] } else { self.rom[a & 0x3FFF] }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        if self.game == Game::HeliFire && a >= 0x8000 {
            if a >> 13 == 6 {
                self.colours[a & 0x1FFF] = value;
            }
        } else if a & 0x4000 != 0 {
            self.ram[a & 0x3FFF] = value;
        }
    }

    fn input(&mut self, port: u8, _at: u64) -> u8 {
        match port & 7 {
            n @ 0..=2 => self.ports[usize::from(n)],
            3 => (self.shift >> (8 - self.shift_by)) as u8,
            4 => self.ports[3],
            _ => 0,
        }
    }

    fn output(&mut self, port: u8, value: u8, at: u64) {
        match port & 7 {
            2 => self.shift_by = value & 7,
            3 => self.shift = self.shift >> 8 | u16::from(value) << 8,
            n @ 4..=5 => {
                let n = usize::from(n - 4);
                if n == 0 && value & !self.latches[0] & 0x10 != 0 {
                    self.red_until = at + RED_CANNON;
                }
                self.latches[n] = value;
                self.sound.run_to(at);
                self.sound.write(n, value);
            }
            6 => self.control = value,
            _ => {}
        }
    }
}

/// HeliFire's sky and sea: a counter of lines, and the stars' shift register.
struct Sky {
    /// Blues and reds that fade, each without and with a star's green.
    shades: Box<[[Rgba; 256]; 4]>,
    stars: [u8; 63],
    line: u32,
    count: u32,
    pens: [Rgba; 8],
}

impl Default for Sky {
    fn default() -> Self {
        // A capacitor that discharges along the line.
        let shade = |n: usize, i: usize| {
            let level = (255.0 * (-3.0 * i as f64 / 255.0).exp()) as u8;
            let green = if n & 1 != 0 { 0xC0 } else { 0 };
            if n & 2 == 0 { [0, green, level, 255] } else { [level, green, 0, 255] }
        };
        let mut data = 0u8;
        let stars = std::array::from_fn(|_| {
            data = data << 1 | (data >> 6 ^ data >> 7 ^ 1) & 1;
            data
        });
        Self {
            shades: Box::new(std::array::from_fn(|n| std::array::from_fn(|i| shade(n, i)))),
            stars,
            line: 0,
            count: 0,
            pens: RGB3,
        }
    }
}

impl Sky {
    fn next(line: &mut u32, count: &mut u32, flip: bool) {
        *line += 1;
        // Three frames of four are a line longer, or shorter when flipped, so the waves move.
        *line %= match (*count % 4, flip) {
            (2, _) => 256,
            (_, false) => 257,
            (_, true) => 255,
        };
        if *line == 128 {
            *count += 1;
        }
    }

    /// Vertical blank ends: the palette flashes, and the counter goes on.
    fn frame(&mut self, n: u64, flash: bool, flip: bool) {
        let star = self.stars[(n >> 1) as usize % 63];
        self.pens = std::array::from_fn(|i| {
            let (mut r, mut g, b) = (i & 1 != 0, i & 2 != 0, i & 4 != 0);
            if flash {
                g |= b && star & 0x20 != 0;
                r |= g && n & 4 != 0;
            }
            let on = |v: bool| if v { 255 } else { 0 };
            [on(r), on(g), on(b), 255]
        });
        if n > 0 {
            for _ in 0..256 {
                Self::next(&mut self.line, &mut self.count, flip);
            }
        }
    }

    /// The line of the sky behind the picture, with the counter at `line`.
    fn row(&self, line: u32, out: &mut [Rgba; 256]) {
        const WAVE: [u32; 8] = [0, 1, 2, 2, 2, 1, 0, 0];
        // The sun's brightness is at 80 of 255, the sea's at 0.
        let level = (120 + WAVE[line as usize & 7]) as usize;
        for (x, to) in out.iter_mut().enumerate() {
            *to = if x < level {
                self.shades[0][x]
            } else {
                let i = 80 + x - level;
                if i < 256 { self.shades[2][i] } else { self.shades[3][i - 256] }
            };
        }
        let star = |line: u32| {
            let s = usize::from(self.stars[(320 * line) as usize % 63]);
            (s & 1) << 6 | (s & 2) << 4 | (s & 4) << 2 | s & 8
        };
        match line % 8 {
            4 => {
                let x = 0x80 + star(line);
                if x >= level {
                    out[x] = self.shades[3][(80 + x - level) & 0xFF];
                }
            }
            // The sea covers the lower half's star.
            5 if star(line - 1) >= level => {
                let x = star(line - 1);
                out[x] = self.shades[3][(80 + x - level) & 0xFF];
            }
            _ => {}
        }
    }
}

struct Board8080 {
    cpu: Cpu,
    main: Main,
    prom: Box<[u8; 0x400]>,
    sky: Option<Box<Sky>>,
    frames: u64,
    speed: u64,
}

impl Board8080 {
    /// Space Fever's colour of column `x`.
    fn fever(&self, x: usize, at: u64) -> u8 {
        let m = &self.main;
        if m.latches[0] & 8 != 0 {
            return 1;
        }
        let first = match x {
            6 if at < m.red_until => 1,
            6 => 7,
            0x1B => [1, 2, 7, 3, 5, 6][(self.frames / 32 % 6) as usize],
            _ => 0,
        };
        // The PROM's low bits ask for colours, the highest wins.
        let asked = !self.prom[x];
        (first + 1..8).rev().find(|&n| asked >> n & 1 != 0).unwrap_or(first)
    }

    /// Sheriff's colour of a cell.
    fn sheriff(&self, cell: usize) -> u8 {
        let c = self.prom[cell];
        let latch = !self.main.control & 7;
        match self.main.control >> 3 & 3 {
            1 if c & 8 == 0 => latch,
            2 => latch,
            3 => 7,
            _ => c & 7,
        }
    }

    fn draw(&self, mut screen: Screen<'_>, at: u64) {
        let m = &self.main;
        let flip = match m.game {
            Game::SpaceFever => m.latches[1] & 0x20 != 0,
            _ => m.control & 0x20 != 0,
        };
        let columns: [u8; 32] = std::array::from_fn(|x| self.fever(x, at));
        let mut counter = self.sky.as_ref().map_or((0, 0), |s| (s.line, s.count));
        for y in 0..256usize {
            let mut line = [BLACK; 256];
            if let Some(sky) = &self.sky {
                sky.row(counter.0, &mut line);
                Sky::next(&mut counter.0, &mut counter.1, flip);
            }
            let from = if flip { 255 - y } else { y };
            for x in 0..32 {
                let dots = m.ram[from * 32 + x];
                if dots == 0 {
                    continue;
                }
                let pen = match m.game {
                    Game::SpaceFever => RGB3[usize::from(columns[x])],
                    Game::Sheriff => RGB3[usize::from(self.sheriff(from / 8 * 32 + x))],
                    Game::HeliFire => {
                        let c = usize::from(m.colours[from * 32 + x] & 7);
                        self.sky.as_ref().map_or(BLACK, |s| s.pens[c])
                    }
                };
                for n in (0..8).filter(|n| dots >> n & 1 != 0) {
                    let x = x * 8 + n;
                    line[if flip { 255 - x } else { x }] = pen;
                }
            }
            if (16..240).contains(&y) {
                screen.row(y - 16).copy_from_slice(&line);
            }
        }
    }

    fn run(&mut self, lines: u64) {
        let until = line_end(lines, CLOCK, CLOCK, LINE);
        if self.speed == 100 {
            self.cpu.run(&mut self.main, until);
            return;
        }
        let now = self.cpu.cycles();
        let end = now + until.saturating_sub(now) * self.speed / 100;
        self.cpu.run(&mut self.main, end);
        self.cpu.set_cycles(until);
    }

    fn interrupt(&mut self, opcode: u8) {
        if self.cpu.inte {
            self.cpu.interrupt(opcode);
        } else {
            self.cpu.clear_interrupt();
        }
    }

    /// Sheriff's second stick: the right one, which also fires, or the way that the left one goes
    /// while the gun fires. A shot needs a new press, so a stick that is held presses again.
    fn aim(&mut self, n: u64, i: &FrameInput) {
        let (p, axes) = (i.pads[0], i.axes[0]);
        let mut way = eight_ways(axes[2], axes[3]);
        let fires = p.has(ArcadePad::BTN1) || p.has(ArcadePad::BTN6) || i.triggers[0][1] >= 64;
        if fires || way != (0, 0) && n & 4 == 0 {
            self.main.ports[2] |= 1;
        }
        if way == (0, 0) && fires {
            way = eight_ways(axes[0], axes[1]);
            let on = |b: u16| i32::from(p.has(b));
            if way == (0, 0) {
                way.0 = on(ArcadePad::RIGHT) - on(ArcadePad::LEFT);
                way.1 = on(ArcadePad::UP) - on(ArcadePad::DOWN);
            }
        }
        let ways = [(way.0 > 0, 0x10), (way.0 < 0, 0x20), (way.1 > 0, 0x40), (way.1 < 0, 0x80)];
        for (on, bit) in ways {
            self.main.ports[0] |= if on { bit } else { 0 };
        }
    }
}

impl Board for Board8080 {
    fn summary(&self) -> String {
        match self.main.game {
            Game::HeliFire => "Nintendo HeliFire (8080 at 2 MHz; sound: 8035, DAC)".to_owned(),
            _ => "Nintendo 8080 (8080 at 2 MHz; sound: 8035, SN76477)".to_owned(),
        }
    }

    fn rate(&self) -> (u64, u64) {
        (CLOCK, LINE * LINES)
    }

    fn frame(&mut self, n: u64, i: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        self.main.ports.copy_from_slice(ports);
        if self.main.game == Game::Sheriff {
            self.aim(n, i);
        }
        self.frames = n;
        let start = n * LINES;
        if n > 0 {
            self.interrupt(0xD7);
        }
        if let Some(sky) = &mut self.sky {
            let m = &self.main;
            sky.frame(n, m.latches[1] & 0x20 != 0, m.control & 0x20 != 0);
        }
        self.run(start + BLANK + MIDDLE);
        self.interrupt(0xCF);
        self.run(start + LINES);
        let end = (start + LINES) * LINE;
        self.main.sound.run_to(end);
        if let Some(s) = screen {
            self.draw(s, end);
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.sound.mix(mixer);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.main.sound.reset();
        self.main.control = 0;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"N808", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, self.frames, m.ram, m.colours, m.shift, m.shift_by, m.ports);
            state_all!(io, m.latches, m.control, m.red_until, m.sound);
            m.shift_by &= 7;
            if let Some(s) = &mut self.sky {
                state_all!(io, s.line, s.count, s.pens);
            }
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        match self.main.game {
            Game::Sheriff => vec![
                ("Left stick, D-pad", "walk"),
                ("Right stick", "shoot that way"),
                ("A, R1 or R2", "shoot where you walk"),
            ],
            Game::HeliFire => vec![("Left stick, D-pad", "fly"), ("A", "fire")],
            Game::SpaceFever => vec![
                ("Left stick, D-pad", "move"),
                ("A", "fire"),
                ("B, X, Y", "choose game A, B or C before you start"),
            ],
        }
    }
}
