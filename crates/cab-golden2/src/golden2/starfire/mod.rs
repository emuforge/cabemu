//! Exidy's Star Fire.
//!
//! Port of MAME 0.289's `src/mame/exidy/starfire.cpp` and `starfire_v.cpp` by Dan Boris, Olivier
//! Galibert, Aaron Giles and Ryan Holtz (BSD-3-Clause). A Z80 at 2.5 MHz draws a 256x224 picture of
//! one bit a dot through a shifter and an ALU; a second RAM has the colour of each eight dots.

mod roms;
mod sound;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};
pub use roms::ROM_SETS;
use sound::Sound;

use crate::kit::{BLACK, Board, Rgba, Screen, Shell, region_in, run_z80};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "starfire", family_name: "Exidy Star Fire", create };

/// The Z80's clock, two dots a cycle.
const CLOCK: u64 = 2_500_000;
/// Dots in a line, lines in a frame, and the blank ones that each starts with.
const LINE: u64 = 319;
const LINES: u64 = 262;
const BLANK: u64 = 38;
const TOP: usize = 32;

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let board = StarFire {
        cpu: crate::z80::power_on(),
        main: Main {
            rom: region_in(set, "maincpu")?,
            video: Box::new([0; 0x2000]),
            colour: Box::new([0; 0x2000]),
            palette: [0; 64],
            control: [0; 2],
            last_colour: 0,
            ports: [0; 5],
            sound: Sound::default(),
        },
        throttle: 0x80 * 256,
        speed: 100,
    };
    let tags = ["DSW", "SYSTEM", "STICKX", "STICKY", "STICKZ"];
    Shell::boxed(set, config, include_str!("ports.tsv"), &tags, board)
}

struct Main {
    rom: Box<[u8; 0x8000]>,
    video: Box<[u8; 0x2000]>,
    colour: Box<[u8; 0x2000]>,
    /// Three bits each of red, green and blue.
    palette: [u16; 64],
    /// The shifter's and the ALU's control.
    control: [u8; 2],
    last_colour: u8,
    /// The switches, the buttons, and the stick's three ways.
    ports: [u8; 5],
    sound: Sound,
}

/// The scratch RAM's place among the picture's, where the picture does not show.
fn scratch(a: usize) -> usize {
    a & 0x31F | (a & 0xE0) << 5
}

impl Main {
    fn set_palette(&mut self, a: usize) {
        if self.control[1] & 0x40 != 0 {
            let at = a & 0x1F | (a & 0x200) >> 4;
            let left = u16::from(self.colour[a & !0x100]);
            let right = u16::from(self.colour[a | 0x100]);
            self.palette[at] = (left & 3) << 7 | (right & 15) << 3 | (left & 0x1C) >> 2;
        }
    }

    fn colour_write(&mut self, a: usize, value: u8) {
        let keep = self.control[1] & 0x80 != 0;
        let colour = if keep { self.last_colour } else { value & 0x1F };
        if a & 0xE0 == 0 {
            let high = if keep { self.last_colour } else { value } & 0x10;
            self.colour[a & !0x100] = colour;
            self.colour[a | 0x100] = value >> 5 | (a >> 5 & 8) as u8 | high;
            self.last_colour = colour;
            self.set_palette(a);
        } else {
            self.colour[a] = colour;
            self.last_colour = colour;
        }
    }

    fn colour_read(&mut self, a: usize) -> u8 {
        if a & 0xE0 != 0 {
            return self.colour[a];
        }
        self.set_palette(a);
        self.colour[a & !0x100] | (self.colour[a | 0x100] & 7) << 5
    }

    /// The shift, and the dots of the two bytes that it reaches.
    fn window(&self, a: usize) -> (u32, u16) {
        let c = self.control[0];
        let shift = u32::from(if a & 0x2000 != 0 { c >> 1 } else { c >> 5 } & 7);
        let mut mask = 0xFF00 >> shift;
        if a & 0x1F00 == 0x1F00 {
            mask &= if self.control[1] & 0x10 != 0 { 0x00FF } else { 0xFF00 };
        }
        (shift, mask)
    }

    fn video_write(&mut self, a: usize, value: u8) {
        if a & 0xE0 == 0 && self.control[1] & 0x20 == 0 {
            return;
        }
        let (one, two) = (a & 0x1FFF, (a + 0x100) & 0x1FFF);
        let (shift, mask) = self.window(a);
        let mirror = if a & 0x2000 != 0 { self.control[0] & 1 } else { self.control[0] >> 4 & 1 };
        let value = if mirror != 0 { value.reverse_bits() } else { value };
        let source = (u16::from(value) << 8 >> shift) & mask;
        let old = u16::from_be_bytes([self.video[one], self.video[two]]);
        let (keep, d) = (old & !mask, old & mask);
        // The 74181's logic functions.
        let new = match self.control[1] & 15 {
            15 => source ^ mask,
            14 => (source | d) ^ mask,
            13 => (source ^ mask) & d,
            12 => 0,
            11 => (source & d) ^ mask,
            10 => d ^ mask,
            9 => source ^ d,
            8 => source & (d ^ mask),
            7 => (source ^ mask) | d,
            6 => (source ^ d) ^ mask,
            5 => d,
            4 => source & d,
            3 => mask,
            2 => source | (d ^ mask),
            1 => source | d,
            _ => source,
        };
        let [high, low] = (keep | new).to_be_bytes();
        self.video[one] = high;
        self.video[two] = low;
        if a & 0x2000 == 0 && self.control[1] & 0x80 == 0 {
            if mask & 0xFF00 != 0 {
                self.colour[one] = self.last_colour;
            }
            if mask & 0x00FF != 0 {
                self.colour[two] = self.last_colour;
            }
        }
    }

    fn video_read(&self, a: usize) -> u8 {
        let (shift, mask) = self.window(a);
        let [high, low] = mask.to_be_bytes();
        let d = self.video[a & 0x1FFF] & high | self.video[(a + 0x100) & 0x1FFF] & low;
        d.rotate_left(shift)
    }

    fn input(&mut self, a: usize, at: u64) -> u8 {
        match a & 15 {
            0 => self.ports[0],
            1 => {
                self.sound.run_to(at, CLOCK);
                self.ports[1] & 0xE7 | self.sound.busy()
            }
            5 => self.ports[4],
            6 => self.ports[2],
            7 => self.ports[3],
            _ => 0xFF,
        }
    }
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match address >> 13 {
            0..=3 => self.rom[a],
            4 if a & 0x800 != 0 => self.input(a, at),
            4 => self.video[scratch(a)],
            5 => self.colour_read(a & 0x1FFF),
            _ => self.video_read(a & 0x3FFF),
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address >> 13 {
            0..=3 => {}
            4 => {
                if a & 0x1008 == 0x1000 {
                    match a & 7 {
                        0 | 1 => self.control[a & 1] = value,
                        2 | 3 => {
                            self.sound.run_to(at, CLOCK);
                            self.sound.write(value);
                        }
                        _ => {}
                    }
                }
                self.video[scratch(a)] = value;
            }
            5 => self.colour_write(a & 0x1FFF, value),
            _ => self.video_write(a & 0x3FFF, value),
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }
}

struct StarFire {
    cpu: Cpu,
    main: Main,
    /// The throttle's place, in 256ths.
    throttle: i32,
    speed: u64,
}

impl StarFire {
    fn pens(&self) -> [Rgba; 64] {
        let three = |v: u16| {
            let v = (v & 7) as u8;
            v << 5 | v << 2 | v >> 1
        };
        self.main.palette.map(|c| [three(c >> 6), three(c >> 3), three(c), 255])
    }

    fn line(&self, y: usize, out: &mut [Rgba]) {
        let pens = self.pens();
        for (n, to) in out.as_chunks_mut::<8>().0.iter_mut().enumerate() {
            let at = y + n * 256;
            let dots = self.main.video[at];
            let colour = usize::from(self.main.colour[at] & 0x1F);
            let two = [pens[colour], pens[colour | 32]];
            *to = std::array::from_fn(|x| two[usize::from(dots >> (7 - x) & 1)]);
        }
    }

    /// The stick's three ways; the throttle stays where it is left.
    fn stick(&mut self, i: &FrameInput) {
        let pad = i.pads[0];
        let way = |axis: i16, up: u16, down: u16| {
            let v = i32::from(axis);
            let v = if v.abs() > 2_500 {
                (v.abs() - 2_500) * 127 / (32_767 - 2_500) * v.signum()
            } else {
                127 * (i32::from(pad.has(up)) - i32::from(pad.has(down)))
            };
            (0x80 + v) as u8
        };
        self.main.ports[2] = way(i.axes[0][0], ArcadePad::RIGHT, ArcadePad::LEFT);
        self.main.ports[3] = way(i.axes[0][1], ArcadePad::UP, ArcadePad::DOWN);
        let [slow, fast] = i.triggers[0].map(i32::from);
        let button = |b: u16| if pad.has(b) { 255 } else { 0 };
        let right = i32::from(i.axes[0][3]);
        let right = if right.abs() > 4_000 { right / 129 } else { 0 };
        let more = fast.max(button(ArcadePad::BTN4)) - slow.max(button(ArcadePad::BTN3)) + right;
        // From stop to full in about a second.
        self.throttle = (self.throttle + more * 4).clamp(0, 0xFF00);
        self.main.ports[4] = (self.throttle >> 8) as u8;
    }
}

impl Board for StarFire {
    fn summary(&self) -> String {
        "Exidy Star Fire (Z80 at 2.5 MHz, analog sound)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (2 * CLOCK, LINE * LINES)
    }

    fn frame(&mut self, n: u64, i: &FrameInput, ports: &[u8], mut screen: Option<Screen<'_>>) {
        self.main.ports.copy_from_slice(ports);
        self.stick(i);
        let cycle = |line: u64| (n * LINES + line) * LINE / 2;
        if n > 0 {
            self.cpu.nmi();
        }
        for line in BLANK..LINES {
            run_z80("maincpu", &mut self.cpu, &mut self.main, cycle(line), self.speed);
            if let Some(s) = &mut screen {
                let y = (line - BLANK) as usize;
                self.line(TOP + y, s.row(y));
            }
        }
        run_z80("maincpu", &mut self.cpu, &mut self.main, cycle(LINES), self.speed);
        self.main.sound.run_to(cycle(LINES), CLOCK);
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.sound.mix(mixer);
    }

    fn reset(&mut self) {
        self.cpu.reset();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"STFR", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, self.throttle, m.video, m.colour, m.palette, m.control);
            state_all!(io, m.last_colour, m.ports, m.sound);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.video[..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![
            ("Left stick, D-pad", "steer"),
            ("A", "fire"),
            ("R2, L2 or right stick", "faster, slower"),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sound_board_says_while_the_laser_and_the_enemy_sound() {
        let mut s = Sound::default();
        s.run_to(1, CLOCK);
        s.run_to(CLOCK / 100, CLOCK);
        assert_eq!(s.busy(), 0x18);
        s.write(0x08);
        s.run_to(CLOCK / 50, CLOCK);
        assert_eq!(s.busy(), 0x08);
        s.run_to(CLOCK, CLOCK);
        assert_eq!(s.busy(), 0x18, "a held latch makes one shot");
        assert_eq!(BLACK[3], 255);
    }
}
