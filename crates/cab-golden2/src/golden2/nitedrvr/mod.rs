//! Atari's Night Driver.
//!
//! Port of MAME 0.289's `src/mame/atari/nitedrvr.cpp` and `nitedrvr_a.cpp` by Mike Balfour
//! (BSD-3-Clause). A 6502 at 1 MHz, four rows of characters, and sixteen boxes that are the posts
//! beside the road. The car is painted on the cabinet's screen.

mod roms;
mod sound;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_state::{StateIo, Stateful};
pub use roms::ROM_SETS;
use sound::Sound;

use crate::drive::{Drive, Shifter, hints};
use crate::frame::line_end;
use crate::kit::mos6502::{self, START, Side};
use crate::kit::{BLACK, Board, Screen, Shell, region_in};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "nitedrvr", family_name: "Atari Night Driver", create };

const CLOCK: u64 = 1_008_000;
/// Cycles in a line, and lines in a frame, which starts with the 22 blank ones.
const LINE: u64 = 64;
const LINES: u64 = 262;
const BLANK: u64 = 22;
/// The cycles between two steps of a crash, from a 555 with 180k, 330 ohms and 1 uF.
const STEP: u64 = 126_224;

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let board = NightDriver {
        cpu: Cpu::new(Variant::Nmos),
        main: Main {
            rom: region_in(set, "maincpu")?,
            ram: Box::new([0; 0x100]),
            video: [0; 0x80],
            posts: [0; 0x30],
            ports: [0; 4],
            gear: 0,
            track: 0,
            wheel: 0,
            turned: 0,
            reads: 0,
            shown: 0,
            crash: false,
            left: 15,
            counts: false,
            inverse: false,
            irq: false,
            due: u64::MAX,
            now: START,
            sound: Sound::new(),
        },
        characters: region_in(set, "gfx")?,
        shifted: [false; 2],
        part: 0,
        speed: 100,
    };
    Shell::boxed(set, config, include_str!("ports.tsv"), &["DSW0", "DSW1", "DSW2", "IN0"], board)
}

struct Main {
    rom: Box<[u8; 0x10000]>,
    ram: Box<[u8; 0x100]>,
    video: [u8; 0x80],
    /// The posts' places across and down, and their sizes.
    posts: [u8; 0x30],
    ports: [u8; 4],
    gear: usize,
    track: u8,
    /// Steps that the wheel has turned and the program has not seen, and what it saw last.
    wheel: i32,
    turned: u8,
    /// The line that the mains' frequency is on changes with every third read.
    reads: u8,
    /// The cycle where the picture starts.
    shown: u64,
    crash: bool,
    /// The crash's volume, which counts down, and whether it does.
    left: u8,
    counts: bool,
    inverse: bool,
    irq: bool,
    due: u64,
    now: u64,
    sound: Sound,
}

impl Main {
    /// The 555 moves a crash on: its sound fades and the picture flashes.
    fn step(&mut self, at: u64) {
        if !self.crash || !self.counts {
            return;
        }
        self.sound.run_to(at, CLOCK);
        self.left -= 1;
        self.sound.bang = self.left;
        self.counts = self.left != 0;
        self.inverse = self.left & 1 != 0;
    }
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16) -> u8 {
        let at = self.now;
        self.now += 1;
        let a = usize::from(address);
        match a {
            0..0x200 => self.ram[a & 0xFF],
            0x9000..0xA000 => self.rom[a],
            0xFFF0.. => {
                // The interrupt is held until it is taken.
                self.irq &= a != 0xFFFE;
                self.rom[a]
            }
            0x600..0x800 => match a & 3 {
                0 => self.ports[0],
                1 => self.ports[1] & !0x40 | u8::from(at < self.shown) << 6,
                2 => [0xE0, 0xD0, 0xB0, 0x70][self.gear & 3],
                _ => {
                    self.turned = match self.wheel.signum() {
                        1 => 0xC0,
                        -1 => 0x80,
                        _ => 0,
                    };
                    self.wheel -= self.wheel.signum();
                    self.ports[2] | self.turned
                }
            },
            0x800..0xA00 => {
                self.reads = (self.reads + 1) % 3;
                let on = match a & 7 {
                    n @ 0..=3 => self.ports[3] >> n & 1 != 0,
                    4 => self.track == 1,
                    5 => self.track == 0,
                    6 => self.reads == 0,
                    _ => false,
                };
                u8::from(on) << 7
            }
            0x8000..0x8400 => self.video[a & 0x7F],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8) {
        let at = self.now;
        self.now += 1;
        let a = usize::from(address);
        match a {
            0..0x200 => self.ram[a & 0xFF] = value,
            0x200..0x400 => self.video[a & 0x7F] = value,
            0x400..0x600 if a & 0x3F < 0x30 => self.posts[a & 0x3F] = value,
            0xA00..0xC00 => {
                self.sound.run_to(at, CLOCK);
                self.sound.motor = value & 15;
                self.sound.skids = [value & 0x10 != 0, value & 0x20 != 0];
            }
            0xC00..0xE00 => {
                self.sound.run_to(at, CLOCK);
                self.crash = value & 1 != 0;
                self.sound.crash = self.crash;
                self.sound.quiet = value & 2 != 0;
                if !self.crash {
                    (self.counts, self.left, self.inverse) = (true, 15, true);
                }
                self.sound.bang = if self.counts { self.left } else { 0 };
            }
            _ => {}
        }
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
        let a = usize::from(address);
        match a {
            0..0x200 => Some(self.ram[a & 0xFF]),
            0x9000..0xA000 => Some(self.rom[a]),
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

struct NightDriver {
    cpu: Cpu,
    main: Main,
    characters: Box<[u8; 0x200]>,
    /// The shift buttons were held.
    shifted: [bool; 2],
    /// What of a step the wheel has turned.
    part: i32,
    speed: u64,
}

impl NightDriver {
    fn controls(&mut self, i: &FrameInput) {
        let m = &mut self.main;
        let d = Drive::read(i, 0);
        // Up to three of the wheel's steps a frame.
        self.part += i32::from(d.steer) * 3 + (i.pointer.dx * 60.0 * 32_767.0) as i32;
        m.wheel = (m.wheel + self.part / 32_767).clamp(-24, 24);
        self.part %= 32_767;
        let now = [d.gear_up, d.gear_down];
        if now[0] && !self.shifted[0] {
            m.gear = (m.gear + 1).min(3);
        }
        if now[1] && !self.shifted[1] {
            m.gear = m.gear.saturating_sub(1);
        }
        self.shifted = now;
        m.ports[3] |= 8;
        if d.gas_on() {
            m.ports[3] &= !8;
        }
        let tracks = [ArcadePad::BTN3, ArcadePad::BTN4, ArcadePad::BTN2];
        if let Some(t) = tracks.iter().position(|&b| i.pads[0].has(b)) {
            m.track = t as u8;
        }
    }

    fn draw(&self, mut screen: Screen<'_>) {
        let m = &self.main;
        let [off, on] = if m.inverse { [[255; 4], BLACK] } else { [BLACK, [255; 4]] };
        for y in 0..240 {
            let out = screen.row(y);
            if y < 64 && y % 16 < 8 {
                let codes = &m.video[y / 16 * 32..][..32];
                for (cell, &code) in out.as_chunks_mut::<8>().0.iter_mut().zip(codes) {
                    let dots = self.characters[usize::from(code & 0x3F) * 8 + y % 8];
                    *cell = std::array::from_fn(|x| if dots << x & 0x80 != 0 { on } else { off });
                }
            } else {
                out.fill(off);
            }
            for n in 0..16 {
                let (top, size) = (usize::from(m.posts[16 + n]), m.posts[32 + n]);
                if (top..top + 16 - usize::from(size & 15)).contains(&y) {
                    let width = usize::from(size >> 4);
                    out.iter_mut().skip(usize::from(m.posts[n])).take(width).for_each(|p| *p = on);
                }
            }
        }
    }

    fn run(&mut self, until: u64, irq: bool) {
        self.main.due = if irq { mos6502::irq_at(until, self.speed) } else { u64::MAX };
        mos6502::run_at("maincpu", &mut self.cpu, &mut self.main, until, self.speed);
        self.main.due = u64::MAX;
        self.main.irq |= irq;
    }
}

impl Board for NightDriver {
    fn summary(&self) -> String {
        "Atari Night Driver (6502 at 1 MHz, analog sound)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (CLOCK, LINE * LINES)
    }

    fn frame(&mut self, n: u64, i: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        self.main.ports.copy_from_slice(ports);
        self.controls(i);
        let start = n * LINES;
        self.main.shown = line_end(start + BLANK, CLOCK, CLOCK, LINE);
        let end = line_end(start + LINES, CLOCK, CLOCK, LINE);
        let step = (start * LINE).div_ceil(STEP) * STEP;
        if step > 0 && step < end {
            self.run(step, false);
            self.main.step(step);
        }
        self.run(end, true);
        self.main.sound.run_to(end, CLOCK);
        if let Some(s) = screen {
            self.draw(s);
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.sound.mix(mixer);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.main.irq = false;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"NITE", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, self.shifted, self.part, m.ram, m.video, m.posts, m.ports);
            state_all!(io, m.gear, m.track, m.wheel, m.turned, m.reads, m.shown, m.crash, m.left);
            state_all!(io, m.counts, m.inverse, m.irq, m.now, m.sound);
            m.left = m.left.clamp(u8::from(m.counts), 15);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        hints(Shifter::UpDown, false, &["easy track", "middle track", "hard track"])
    }
}
