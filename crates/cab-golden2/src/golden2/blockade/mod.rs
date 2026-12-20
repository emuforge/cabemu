//! Gremlin's Blockade.
//!
//! Port of MAME 0.289's `src/mame/sega/blockade.cpp` by Frank Palazzolo and Dirk Best (BSD-3-Clause).
//! An 8080 at 2 MHz and 32x28 characters behind a green sheet. A write to the characters while they are
//! shown stops the processor until the vertical blank, which is how the game keeps its pace. A coin
//! resets it. The crash's circuit is not in MAME, which has a recording: it is an approximation.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_i8080::{Bus, Cpu};
use forge_state::{StateIo, Stateful};
pub use roms::ROM_SETS;

use crate::kit::cues::{Cue, Cues};
use crate::kit::discrete::{Note, Rc, Samples, k, u};
use crate::kit::{BLACK, Board, Rgba, Screen, Shell, region};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ControlHint, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "blockade", family_name: "Gremlin Blockade", create };

const CLOCK: u64 = 2_079_000;
/// Cycles in a line, and lines in a frame, which starts with the 38 blank ones.
const LINE: u64 = 132;
const LINES: u64 = 262;
const BLANK: u64 = 38;
/// Frames that the coin switch lasts.
const COIN: u8 = 24;
/// The sheet's green, from `src/mame/layout/blockade.lay` (CC0-1.0).
const GREEN: Rgba = [63, 255, 51, 255];

static BOOM: [Cue; 1] = [Cue {
    tone: (0.0, 0.0),
    noise: 1.0,
    hiss: (3_500.0, 700.0),
    low_pass: 1_800.0,
    envelope: (0.002, 0.15, 0.25),
    length: 1.0,
    level: 20_000.0,
    ..Cue::BASE
}];

/// Two ROMs with half a byte each.
fn halves<const N: usize>(set: &LoadedRomSet, name: &str) -> Result<Box<[u8; N]>, String> {
    let both = region(set, name)?;
    Ok(Box::new(std::array::from_fn(|i| both[i] << 4 | both[N + i] & 15)))
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let board = Blockade {
        cpu: Cpu::new(),
        main: Main {
            rom: halves(set, "maincpu")?,
            ram: Box::new([0; 0x100]),
            video: Box::new([0; 0x400]),
            ports: [0; 3],
            inserted: false,
            latch: false,
            shown: 0,
            stopped: false,
            tune: 0,
            note: Note::new(93_681.5, 1),
            out: Rc::new(k(35.0), u(0.01)),
            samples: Samples::default(),
            cues: Cues::new(&BOOM, 1),
        },
        characters: halves(set, "gfx1")?,
        held: false,
        coin: 0,
        speed: 100,
    };
    Shell::boxed(set, config, include_str!("ports.tsv"), &["IN0", "IN1", "IN2", "coin"], board)
}

struct Main {
    rom: Box<[u8; 0x400]>,
    ram: Box<[u8; 0x100]>,
    video: Box<[u8; 0x400]>,
    ports: [u8; 3],
    /// A coin came, and the program took note of it.
    inserted: bool,
    latch: bool,
    /// The cycle where the picture starts.
    shown: u64,
    stopped: bool,
    tune: u8,
    note: Note,
    out: Rc,
    samples: Samples,
    cues: Cues,
}

impl Main {
    fn sound_to(&mut self, at: u64) {
        let Self { tune, note, out, samples, .. } = self;
        samples.run_to(at, CLOCK, || {
            let (count, x) = note.run(*tune);
            let x = if x == 0.0 { 1.0 } else { x };
            let level = if count == 1 { x } else { 1.0 - x };
            out.high(level) * 7_500.0
        });
        self.cues.run_to(at, CLOCK);
    }
}

impl Bus for Main {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match a >> 12 & 9 {
            8 => self.video[a & 0x3FF],
            9 => self.ram[a & 0xFF],
            _ if a & 0x400 == 0 => self.rom[a & 0x3FF],
            _ => 0,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match a >> 12 & 9 {
            8 => {
                self.video[a & 0x3FF] = value;
                self.stopped |= at >= self.shown;
            }
            9 => self.ram[a & 0xFF] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u8, _at: u64) -> u8 {
        match port {
            1 => self.ports[0] & 0x7F | u8::from(!self.latch) << 7,
            2 => self.ports[1],
            4 => self.ports[2],
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u8, value: u8, at: u64) {
        match port {
            1 if value & 0x80 != 0 => self.latch = std::mem::take(&mut self.inserted),
            2 => {
                self.sound_to(at);
                self.tune = value;
            }
            4 => {
                self.sound_to(at);
                self.cues.start(0, 0, false);
            }
            _ => {}
        }
    }
}

struct Blockade {
    cpu: Cpu,
    main: Main,
    characters: Box<[u8; 0x100]>,
    /// The coin switch in the last frame, and the frames that its pulse still lasts.
    held: bool,
    coin: u8,
    speed: u64,
}

impl Board for Blockade {
    fn summary(&self) -> String {
        "Gremlin Blockade (8080 at 2 MHz)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (CLOCK, LINE * LINES)
    }

    fn one_panel(&self) -> bool {
        false
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        let m = &mut self.main;
        m.ports.copy_from_slice(&ports[..3]);
        let pressed = ports[3] & 1 != 0 && !self.held;
        self.held = ports[3] & 1 != 0;
        if pressed && self.coin == 0 {
            self.coin = COIN;
            m.inserted = true;
            m.latch = false;
            self.cpu.reset();
        } else if self.coin > 0 {
            self.coin -= 1;
            m.inserted &= self.coin > 0;
        }
        let start = n * LINE * LINES;
        let end = start + LINE * LINES;
        m.shown = start + BLANK * LINE;
        m.stopped = false;
        let now = self.cpu.cycles();
        let until = now + end.saturating_sub(now) * self.speed / 100;
        while self.cpu.cycles() < until && !m.stopped {
            self.cpu.step(m);
        }
        if m.stopped || self.speed != 100 {
            self.cpu.set_cycles(end);
        }
        m.sound_to(end);
        if let Some(mut s) = screen {
            for y in 0..224 {
                let codes = &m.video[y / 8 * 32..][..32];
                for (cell, &code) in s.row(y).as_chunks_mut::<8>().0.iter_mut().zip(codes) {
                    let dots = self.characters[usize::from(code & 0x1F) * 8 + y % 8];
                    *cell =
                        std::array::from_fn(|x| if dots << x & 0x80 != 0 { GREEN } else { BLACK });
                }
            }
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.samples.mix(mixer, 256);
        self.main.cues.mix(mixer, 128);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        (self.main.latch, self.main.inserted) = (false, false);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BLCK", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, self.held, self.coin, m.ram, m.video, m.ports, m.inserted);
            state_all!(io, m.latch, m.shown, m.stopped, m.tune, m.note, m.out, m.samples, m.cues);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![("Left stick, D-pad", "turn"), ("A second pad", "the other player")]
    }
}
