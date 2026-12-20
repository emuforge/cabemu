//! Taito's boards after Space Invaders: Space Invaders Part II, Lunar Rescue, Space Chaser, Polaris,
//! Balloon Bomber, Lupin III and Indian Battle.
//!
//! Port of MAME 0.289's `src/mame/midw8080/8080bw.cpp`, `8080bw_v.cpp` and `mw8080bw.cpp` by Nicola
//! Salmoria, Tormod Tjaberg, Mirko Buffoni, Lee Taylor, Valerio Verrando, Zsolt Vasvari, Aaron Giles,
//! Jonathan Gevaryahu, hap and Robbbert (BSD-3-Clause). An 8080 at 2 MHz, a picture of 256x224 with a
//! bit a dot, a shifter, and colours for each 8x8 or 8x4 dots from a PROM or a RAM.

mod polaris;
mod roms;
mod sound;

use cab_golden::golden::invaders::Mb14241;
use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_i8080::{Bus, Cpu};
use forge_state::{StateIo, Stateful};
pub use roms::ROM_SETS;
use sound::Sound;

use crate::frame::line_end;
use crate::kit::gfx::RGB3;
use crate::kit::{Board, Rgba, Screen, Shell, region_in};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ControlHint, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "taito8080", family_name: "Taito 8080", create };

/// The 8080's clock, 19.968 MHz over 10, and its cycles in a line.
pub const CLOCK: u64 = 1_996_800;
const LINE: u64 = 128;
/// Lines in a frame, which starts with the 38 of vertical blank.
const LINES: u64 = 262;
const BLANK: u64 = 38;
/// The line of the interrupt in the middle of the picture, from its top.
const MIDDLE: u64 = 96;
/// Dots of a line: the picture's, and four that the monitor still shows.
const WIDTH: usize = 260;

/// Which board it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Game {
    /// Space Invaders Part II.
    Invaders2,
    /// Lunar Rescue.
    Rescue,
    /// Space Chaser.
    Chaser,
    /// Polaris.
    Polaris,
    /// Balloon Bomber.
    Balloon,
    /// Lupin III.
    Lupin,
    /// Indian Battle.
    Indian,
}

impl Game {
    /// A RAM has the colours.
    fn colour_ram(self) -> bool {
        matches!(self, Self::Chaser | Self::Polaris)
    }
}

const TAGS: [&str; 7] = ["IN0", "IN1", "IN2", "CONTP1", "VR1", "VR2", "VR3"];

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let game = match set.desc.canonical_parent() {
        "lrescue" => Game::Rescue,
        "schaser" => Game::Chaser,
        "polaris" => Game::Polaris,
        "ballbomb" => Game::Balloon,
        "lupin3" => Game::Lupin,
        "indianbt" => Game::Indian,
        _ => Game::Invaders2,
    };
    // The volume controls where MAME has them, in percent.
    let volume = match game {
        Game::Polaris => [80, 70, 90],
        _ => [70, 90, 70],
    };
    let board = Board8080 {
        cpu: Cpu::new(),
        main: Main {
            game,
            rom: region_in(set, "maincpu")?,
            ram: Box::new([0; 0x2000]),
            colours: Box::new([0; 0x800]),
            shifter: Mb14241::default(),
            ports: [0; 7],
            latches: [0; 8],
            fetched: 0,
            frame: 0,
            sound: Sound::new(game, volume),
        },
        prom: region_in(set, "proms")?,
        clouds: if set.region("user1").is_some() {
            region_in(set, "user1")?
        } else {
            Box::new([0; 0x100])
        },
        drift: 0,
        speed: 100,
    };
    Shell::boxed(set, config, include_str!("ports.tsv"), &TAGS, board)
}

struct Main {
    game: Game,
    rom: Box<[u8; 0x10000]>,
    ram: Box<[u8; 0x2000]>,
    /// The colour RAM, without the address lines that it leaves out.
    colours: Box<[u8; 0x800]>,
    shifter: Mb14241,
    ports: [u8; 7],
    /// What each output port was last given.
    latches: [u8; 8],
    /// The last byte of the program that was fetched.
    fetched: u16,
    /// The line count at the start of the frame.
    frame: u64,
    sound: Sound,
}

/// The colour RAM's address of `a`.
fn colour_at(a: usize) -> usize {
    a & 0x1F | (a & 0x1F80) >> 2
}

impl Main {
    fn port_in(&self, port: u8) -> u8 {
        let [in0, in1, in2, panel, ..] = self.ports;
        // The older boards' panel is in the middle of two ports.
        let panel = (panel & 7) << 4;
        match (self.game, port) {
            (_, 3) => self.shifter.read_result(),
            (Game::Indian, 0) => match self.fetched {
                // The protection answers by the place in the program that asks.
                0x5FEB | 0x5FEC => 0x10,
                _ => 0,
            },
            (Game::Polaris, 0) => in0 & 7 | in1 & 0xF8,
            (_, 0) => in0,
            (Game::Chaser | Game::Polaris | Game::Lupin, 1) => in1,
            (_, 1) => in1 & 0x8F | panel,
            (Game::Chaser | Game::Polaris | Game::Lupin, 2) => in2,
            (_, 2) => in2 & 0x8F | panel,
            _ => 0,
        }
    }

    fn port_out(&mut self, port: u8, value: u8, at: u64) {
        let polaris = self.game == Game::Polaris;
        match (port, polaris) {
            (2, false) | (0, true) => self.shifter.write_count(value),
            (4, false) | (3, true) => self.shifter.write_data(value),
            _ => {
                let old = std::mem::replace(&mut self.latches[usize::from(port & 7)], value);
                self.sound.write(port, old, value, at);
            }
        }
    }
}

impl Bus for Main {
    #[inline(always)]
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        self.fetched = address;
        self.read(address, at)
    }

    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        if self.game.colour_ram() && a >= 0xC000 {
            return if a < 0xE000 { self.colours[colour_at(a)] } else { 0 };
        }
        match a >> 13 & 3 {
            1 | 3 => self.ram[a & 0x1FFF],
            _ => self.rom[a & 0x7FFF],
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        if self.game.colour_ram() && a >= 0xC000 {
            if a < 0xE000 {
                self.colours[colour_at(a)] = value;
            }
        } else if a & 0x2000 != 0 {
            self.ram[a & 0x1FFF] = value;
        }
    }

    fn input(&mut self, port: u8, _at: u64) -> u8 {
        self.port_in(port)
    }

    fn output(&mut self, port: u8, value: u8, at: u64) {
        self.port_out(port, value, at);
    }

    fn acknowledge(&mut self, at: u64) -> u8 {
        // Bit 6 of the line counter, which starts at 0xDA in vertical blank and 0x20 below it.
        let line = (at + 1) / LINE - self.frame;
        let counter = if line < BLANK { 0xDA + line } else { line - BLANK + 0x20 };
        0xC7 | if counter & 0x40 != 0 { 0x10 } else { 0x08 }
    }
}

struct Board8080 {
    cpu: Cpu,
    main: Main,
    prom: Box<[u8; 0x800]>,
    clouds: Box<[u8; 0x100]>,
    /// Polaris's clouds: frames since power on, four for each line that they move.
    drift: u32,
    speed: u64,
}

impl Board8080 {
    /// The colour of the lit dots and the others in the eight dots of byte `at`.
    fn pair(&self, at: usize) -> [u8; 2] {
        let m = &self.main;
        let cell = at >> 8 << 5 | at & 0x1F;
        match m.game {
            Game::Chaser => {
                let latch = m.latches[5];
                let sky = self.prom[cell] & 0x0C == 0x0C && latch & 0x10 != 0;
                let back = match (latch & 8 != 0, sky) {
                    (true, _) => 0,
                    (_, true) => 4,
                    _ => 2,
                };
                [m.colours[colour_at(at)] & 7, back]
            }
            Game::Polaris => {
                [!m.colours[colour_at(at)] & 7, if self.prom[cell] & 1 != 0 { 6 } else { 2 }]
            }
            game => {
                let latch = m.latches[5];
                let second = match game {
                    Game::Invaders2 => latch & 0x20 != 0,
                    Game::Lupin => latch & 0x40 != 0,
                    _ => false,
                };
                let colour = self.prom[if second { 0x400 } else { 0 } | cell] & 7;
                let red = matches!(game, Game::Invaders2 | Game::Rescue | Game::Balloon)
                    && m.latches[3] & 4 != 0;
                let back = if game == Game::Balloon { 2 } else { 0 };
                [if red { 1 } else { colour }, back]
            }
        }
    }

    fn draw(&self, mut screen: Screen<'_>) {
        // Bit 0 is red; green and blue are the other way round on the two last boards.
        let swap = matches!(self.main.game, Game::Lupin | Game::Indian);
        let pens: [Rgba; 8] = std::array::from_fn(|c| {
            let c = if swap { c } else { c & 1 | c >> 1 & 2 | (c & 2) << 1 };
            RGB3[c]
        });
        let edge = match self.main.game {
            Game::Chaser if self.main.latches[5] & 8 == 0 => 2,
            Game::Balloon => 2,
            Game::Polaris => 6,
            _ => 0,
        };
        for y in 0..224 {
            let row = screen.row(y);
            let from = (y + 32) * 32;
            let bytes = &self.main.ram[from..from + 32];
            for (n, to) in row[..256].as_chunks_mut::<8>().0.iter_mut().enumerate() {
                let [fore, back] = self.pair(from + n);
                let pair = [pens[usize::from(back)], pens[usize::from(fore)]];
                let dots = bytes[n];
                *to = std::array::from_fn(|x| pair[usize::from(dots >> x & 1)]);
                if self.main.game == Game::Polaris {
                    self.cloud(from + n, y + 32, dots, pens[7], to);
                }
            }
            row[256..WIDTH].fill(pens[edge]);
        }
    }

    /// Polaris's clouds, behind the picture, where the colour PROM lets them be.
    fn cloud(&self, at: usize, y: usize, dots: u8, white: Rgba, to: &mut [Rgba; 8]) {
        let cell = at >> 8 << 5 | at & 0x1F;
        let line = (y as u8).wrapping_sub((self.drift / 4) as u8);
        if self.prom[cell] & 8 != 0 || line >= 64 {
            return;
        }
        for (x, to) in to.iter_mut().enumerate() {
            let x = (at & 0x1F) * 8 + x;
            let picture = self.clouds[x >> 2 & 3 | usize::from(!line & 0x3F) << 2];
            if dots >> (x & 7) & 1 == 0 && picture & 1 << (!x & 3) != 0 {
                *to = white;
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

    /// The interrupt's flip-flop is held clear while the CPU does not want any.
    fn interrupt(&mut self) {
        if self.cpu.inte {
            let opcode = self.main.acknowledge(self.cpu.cycles());
            self.cpu.interrupt(opcode);
        } else {
            self.cpu.clear_interrupt();
        }
    }
}

impl Board for Board8080 {
    fn summary(&self) -> String {
        "Taito 8080 (8080 at 2 MHz, analog sound)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (CLOCK, LINE * LINES)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        self.main.ports.copy_from_slice(ports);
        let start = n * LINES;
        self.main.frame = start;
        self.drift += 1;
        if n > 0 {
            self.interrupt();
        }
        self.run(start + BLANK + MIDDLE);
        self.interrupt();
        self.run(start + LINES);
        self.main.sound.run_to((start + LINES) * LINE);
        if let Some(s) = screen {
            self.draw(s);
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.sound.mix(mixer);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.main.latches = [0; 8];
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"T808", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, self.drift, m.ram, m.colours, m.shifter, m.ports, m.latches);
            state_all!(io, m.fetched, m.frame, m.sound);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        let move_ = ("Left stick, D-pad", "move");
        match self.main.game {
            Game::Invaders2 | Game::Balloon => vec![move_, ("A", "fire")],
            Game::Rescue => vec![move_, ("A", "drop the lander, thrust, fire")],
            Game::Chaser => vec![move_, ("A", "boost")],
            Game::Polaris => vec![move_, ("A", "launch a missile")],
            Game::Lupin => vec![move_, ("A", "kick")],
            Game::Indian => vec![move_, ("A", "throw the lasso, shoot")],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_colour_rams_address_leaves_out_two_lines() {
        assert_eq!(colour_at(0x1FFF), 0x7FF);
        assert_eq!(colour_at(0x0060), 0);
        assert_eq!(colour_at(0x0080), 0x20);
    }
}
