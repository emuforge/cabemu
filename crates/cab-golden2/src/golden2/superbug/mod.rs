//! Atari's Super Bug.
//!
//! Port of MAME 0.289's `src/mame/atari/firetrk.cpp` by Phil Stroffolino (BSD-3-Clause). A 6800 at 1
//! MHz, a map of 16x16 characters of 16x16 dots that scrolls under the car, which is 32x32 dots, and
//! two lines of text. The board notes what the car touches.

mod roms;
mod sound;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_m6800::{Bus, Cpu, Variant};
use forge_state::{StateIo, Stateful};
pub use roms::ROM_SETS;
use sound::Sound;

use crate::drive::{Drive, Shifter, hints};
use crate::kit::gfx::decode;
use crate::kit::{BLACK, Board, Rgba, Screen, Shell, region, region_in};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "superbug", family_name: "Atari Super Bug", create };

const CLOCK: u64 = 1_008_000;
/// Cycles in a line, and lines in a frame, which starts at line 240.
const LINE: u64 = 64;
const LINES: u64 = 262;
const FIRST: u64 = 240;
/// The stick's travel for a step of the wheel: three frames at its end.
const TURN: i32 = 96_000;
const WIDTH: usize = 320;
/// Where the map is seen, and where the car is.
const MAP: std::ops::Range<usize> = 0x2A..0x116;
const CAR: (usize, usize) = (144, 104);
/// The four greys, and which the pairs of pens have.
const GREYS: [u8; 4] = [0, 0x5B, 0xA4, 0xFF];
const PENS: [u8; 28] =
    [0, 0, 1, 0, 2, 0, 3, 0, 3, 3, 2, 3, 1, 3, 0, 3, 0, 0, 1, 0, 2, 0, 0, 3, 3, 0, 0, 3];

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let nibbles = |from: [usize; 4]| -> Vec<usize> {
        from.into_iter().flat_map(|f| [0, 1, 2, 3].map(|n| f + n)).collect()
    };
    let back: Vec<usize> =
        [7, 15, 23, 31].into_iter().flat_map(|f| [0, 1, 2, 3].map(|n| f - n)).collect();
    let rows: Vec<usize> = (0..16).map(|y| y * 32).collect();
    let (near, far): (Vec<usize>, Vec<usize>) = (0..32).map(|n| (n * 8 + 4, n * 0x100)).unzip();
    let cars = region(set, "cars")?;
    let mut board = SuperBug {
        cpu: Cpu::new(Variant::M6800),
        main: Main {
            rom: region_in(set, "maincpu")?,
            ram: Box::new([0; 0x100]),
            text: [0; 0x20],
            map: Box::new([0; 0x100]),
            scroll: [0; 2],
            car: 0,
            blink: false,
            flash: false,
            met: [false; 2],
            wheel: 0,
            still: false,
            left: false,
            gear: 0,
            ports: [0; 4],
            at: 0,
            sound: Sound::new(),
        },
        text: decode(region(set, "chars")?, 32, &[0], &nibbles([12, 20, 28, 4]), &rows, 512),
        tiles: decode(region(set, "tiles")?, 64, &[0], &back, &rows, 512),
        cars: [decode(cars, 4, &[0], &far, &near, 1), decode(cars, 4, &[0], &near, &far, 1)],
        shifted: [false; 2],
        part: 0,
        irq_until: 0,
        speed: 100,
    };
    board.cpu.reset(&mut board.main);
    let tags = ["DIP_0", "DIP_1", "BIT_0", "BIT_7"];
    Shell::boxed(set, config, include_str!("ports.tsv"), &tags, board)
}

struct Main {
    rom: Box<[u8; 0x2000]>,
    ram: Box<[u8; 0x100]>,
    text: [u8; 0x20],
    map: Box<[u8; 0x100]>,
    /// Down and across.
    scroll: [u8; 2],
    /// The car's picture, inverted, and how it is turned.
    car: u8,
    blink: bool,
    flash: bool,
    /// The car crashed, and it is off the road.
    met: [bool; 2],
    /// The way that the wheel turned since the program looked, whether it saw that, and which way
    /// it was.
    wheel: i32,
    still: bool,
    left: bool,
    gear: u8,
    ports: [u8; 4],
    at: u64,
    sound: Sound,
}

impl Main {
    fn input(&mut self, n: u16) -> u8 {
        if self.wheel != 0 {
            (self.still, self.left) = (false, self.wheel < 0);
            self.wheel = 0;
        }
        let bit = |on: bool, n: u8| u8::from(on) << n;
        let one = self.ports[2] & !0x45
            | bit(self.gear == 1, 0)
            | bit(self.left, 2)
            | bit(self.met[1], 6);
        let two = self.ports[3] & !0x47
            | bit(self.gear == 2, 0)
            | bit(self.gear == 0, 1)
            | bit(self.still, 2)
            | bit(self.met[0], 6);
        one >> (n & 7) & 1 | (two >> (n & 7) & 1) << 7
    }
}

impl Bus for Main {
    fn read(&mut self, address: u16) -> u8 {
        let a = usize::from(address & 0x1FFF);
        match a >> 5 {
            0..8 => self.ram[a],
            0x10 => self.input(address),
            0x12 => self.ports[1] & !3 | self.ports[0] >> ((a & 3) * 2) & 3,
            0x20 => self.text[a & 0x1F],
            0x28..0x30 => self.map[a & 0xFF],
            0x40.. => self.rom[a],
            _ => 0,
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        let a = usize::from(address & 0x1FFF);
        self.sound.run_to(self.at, CLOCK);
        match a >> 5 {
            0..8 => self.ram[a] = value,
            n @ 8..=9 => self.scroll[n - 8] = value,
            0x0A => self.met[0] = false,
            0x0B => {
                self.met[1] = false;
                self.sound.skid = false;
            }
            0x0C => self.car = value,
            0x0D => self.still = true,
            0x0F => self.blink = true,
            0x11 => self.sound.extended = value != 0,
            0x13 => {
                self.sound.quiet = a & 2 != 0;
                self.flash = a & 4 != 0;
            }
            0x14 => self.sound.speed = value & 15,
            0x15 => self.sound.crash = value >> 4,
            0x16 => self.sound.skid = true,
            0x20 => self.text[a & 0x1F] = value,
            0x28..0x30 => self.map[a & 0xFF] = value,
            _ => {}
        }
    }
}

struct SuperBug {
    cpu: Cpu,
    main: Main,
    text: Vec<[u8; 256]>,
    tiles: Vec<[u8; 256]>,
    /// The car lying and standing.
    cars: [Vec<[u8; 1024]>; 2],
    shifted: [bool; 2],
    /// What of a step the wheel has turned.
    part: i32,
    /// When the interrupt's pulse ends.
    irq_until: u64,
    speed: u64,
}

impl SuperBug {
    fn controls(&mut self, i: &FrameInput) {
        let m = &mut self.main;
        let d = Drive::read(i, 0);
        self.part += i32::from(d.steer) + (i.pointer.dx * 180.0 * 32_767.0) as i32;
        if self.part.abs() >= TURN {
            m.wheel = self.part.signum();
            self.part = (self.part - m.wheel * TURN).clamp(-5 * TURN, 5 * TURN);
        }
        let now = [d.gear_up, d.gear_down];
        if now[0] && !self.shifted[0] {
            m.gear = (m.gear + 1).min(3);
        }
        if now[1] && !self.shifted[1] {
            m.gear = m.gear.saturating_sub(1);
        }
        self.shifted = now;
        m.ports[2] = m.ports[2] & !2 | u8::from(d.gas_on()) << 1;
        let track = i.pads[0].has(ArcadePad::BTN3);
        m.ports[3] = m.ports[3] & 0x7F | u8::from(track) << 7;
    }

    fn car(&self, x: usize, y: usize) -> bool {
        let c = self.main.car;
        let x = if c & 4 != 0 { 31 - x } else { x };
        let y = if c & 8 != 0 { 31 - y } else { y };
        self.cars[usize::from(c & 0x10 != 0)][usize::from(!c & 3)][y * 32 + x] != 0
    }

    /// The map's dot at a place of the picture: its code, its colours and whether it is lit.
    fn tile(&self, x: usize, y: usize) -> (u8, u8) {
        let m = &self.main;
        let x = (x + usize::from(m.scroll[1])).wrapping_sub(37) & 0xFF;
        let y = (y + usize::from(m.scroll[0])) & 0xFF;
        let tile = m.map[y / 16 * 16 + x / 16];
        (tile, self.tiles[usize::from(tile & 0x3F)][y % 16 * 16 + x % 16])
    }

    /// Notes what the car touches.
    fn touch(&mut self) {
        for y in 0..32 {
            for x in 0..32 {
                if !self.car(x, y) {
                    continue;
                }
                let (tile, lit) = self.tile(CAR.0 + x, CAR.1 + y);
                let code = tile & 0x3F;
                let colour = match code {
                    0..8 => 2,
                    0x10.. => 1,
                    _ => 0,
                };
                match PENS[usize::from(16 + colour * 2 + lit)] {
                    1 => self.main.met[0] = true,
                    2 => self.main.met[1] = true,
                    _ => {}
                }
            }
        }
    }

    fn draw(&self, mut screen: Screen<'_>) {
        let m = &self.main;
        let pens: [Rgba; 28] = std::array::from_fn(|i| {
            let v = GREYS[usize::from(PENS[i])];
            [v, v, v, 255]
        });
        for y in 0..240 {
            let out = screen.row(y);
            out.fill(BLACK);
            for x in MAP {
                let (tile, lit) = self.tile(x, y);
                let blinks = m.blink && (8..16).contains(&(tile & 0x3F));
                let colour = if blinks { 0 } else { tile >> 6 } | if m.flash { 4 } else { 0 };
                out[x] = pens[usize::from(colour * 2 + lit)];
            }
            if (CAR.1..CAR.1 + 32).contains(&y) {
                for x in (0..32).filter(|&x| self.car(x, y - CAR.1)) {
                    out[CAR.0 + x] = pens[if m.flash { 25 } else { 23 }];
                }
            }
            for (left, from) in [(296, 0), (8, 16)] {
                let code = usize::from(m.text[from + y / 16] & 0x1F);
                for x in 0..16 {
                    out[left + x] = pens[26 + usize::from(self.text[code][y % 16 * 16 + x])];
                }
            }
            sheet(out, y);
        }
    }
}

/// The sheet over the picture, from `src/mame/layout/superbug.lay` (CC0-1.0): green strips over the
/// text, and a yellow disc over the car.
fn sheet(line: &mut [Rgba], y: usize) {
    for (x, dot) in line.iter_mut().enumerate().take(WIDTH) {
        let (dx, dy) = (x as f32 + 0.5 - 160.0, y as f32 + 0.5 - 120.0);
        let tint = if dx.abs() > 133.6 {
            [32, 223, 0]
        } else if dx * dx + dy * dy < 26.4 * 26.4 {
            [223, 255, 32]
        } else {
            continue;
        };
        for (v, t) in dot.iter_mut().zip(tint) {
            *v = (u32::from(*v) * t / 255) as u8;
        }
    }
}

impl Board for SuperBug {
    fn summary(&self) -> String {
        "Atari Super Bug (6800 at 1 MHz, analog sound)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (CLOCK, LINE * LINES)
    }

    fn frame(&mut self, n: u64, i: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        self.main.ports.copy_from_slice(ports);
        self.controls(i);
        let start = n * LINE * LINES;
        // The service switch keeps the interrupt of the vertical blank away.
        self.cpu.set_nmi(n > 0 && ports[2] & 0x20 == 0);
        for since in 0..LINES {
            let line = (FIRST + since) % LINES;
            if line.is_multiple_of(32) && line != 0 {
                self.irq_until = start + since * LINE + 11;
            }
            let end = start + (since + 1) * LINE;
            while self.main.at < end {
                self.cpu.set_irq(self.main.at < self.irq_until);
                let ran = u64::from(self.cpu.step(&mut self.main)) * 100 / self.speed.max(1);
                self.main.at += ran.max(1);
            }
            self.cpu.set_nmi(false);
        }
        let at = self.main.at;
        self.main.sound.run_to(at, CLOCK);
        if let Some(s) = screen {
            self.draw(s);
        }
        self.touch();
        self.main.blink = false;
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.sound.mix(mixer);
    }

    fn reset(&mut self) {
        self.cpu.reset(&mut self.main);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SBUG", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, self.shifted, self.part, self.irq_until, m.ram, m.text, m.map);
            state_all!(io, m.scroll, m.car, m.blink, m.flash, m.met, m.wheel, m.still, m.left);
            state_all!(io, m.gear, m.ports, m.at, m.sound);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        hints(Shifter::UpDown, false, &["choose the track"])
    }
}
