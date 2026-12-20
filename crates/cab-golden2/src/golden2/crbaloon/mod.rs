//! Taito's Crazy Balloon.
//!
//! Port of MAME 0.289's `src/mame/taito/crbaloon.cpp` and `crbaloon_v.cpp` by Nicola Salmoria, and of
//! `crbaloon_a.cpp` by Nicola Salmoria and Derrick Renaud (BSD-3-Clause). A Z80 at 2.5 MHz, 32x28
//! characters of one colour, and one object of 32x32 dots, the balloon. The board notes the character
//! that it touches.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_sn76477::{Envelope, Mixer as Pick, Parts, Pins, REST, Sn76477};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};
pub use roms::ROM_SETS;

use crate::kit::discrete::{Astable, Ladder, Note, RATE, Rc, Samples, TTL, k, m, p, parallel, u};
use crate::kit::{BLACK, Board, Rgba, Screen, Shell, region_in, run_z80};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ControlHint, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "crbaloon", family_name: "Taito Crazy Balloon", create };

/// The processor's clock, 9.987 MHz over 4, and its cycles in a frame of 262 lines, which starts with
/// the 38 blank ones.
const CLOCK: u64 = 2_496_750;
const FRAME: u64 = 160 * 262;
/// The music's clock.
const MUSIC: f64 = 9_987_000.0 / 2.0 / 2.0 / 16.0 / 2.0;

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let board = Balloon {
        cpu: crate::z80::power_on(),
        main: Main {
            rom: region_in(set, "maincpu")?,
            ram: Box::new([0; 0x400]),
            video: Box::new([0; 0x400]),
            colours: Box::new([0; 0x400]),
            object: [0; 3],
            keys: [0; 5],
            control: 0,
            ports: [0; 5],
            touched: None,
            irq: false,
            sound: Sound::new(),
        },
        characters: region_in(set, "gfx1")?,
        balloons: region_in(set, "gfx2")?,
        lines: vec![[0; 256]; 256],
        speed: 100,
    };
    let tags = ["DSW0", "IN0", "DSW1", "IN1", "PC3092"];
    Shell::boxed(set, config, include_str!("ports.tsv"), &tags, board)
}

/// The melody, the laugh and the SN76477, which breathes, explodes and announces.
struct Sound {
    /// The melody's divider: the board's latch.
    tune: u8,
    note: Note,
    ladder: Ladder,
    slow: Astable,
    bend: Rc,
    laugh: Astable,
    out: [Rc; 3],
    chip: Sn76477,
    samples: Samples,
}

impl Sound {
    fn new() -> Self {
        let parts = Parts {
            slf: (k(20.0), p(420.0)),
            vco: (k(330.0), p(470.0)),
            noise_clock: k(47.0),
            noise_filter: (k(330.0), p(470.0)),
            one_shot: (k(47.0), u(1.0)),
            envelope: u(1.0),
            attack: k(4.7),
            decay: k(220.0),
            amplitude: m(1.0),
            feedback: k(200.0),
        };
        // The resistors inside and around the second 555's control pin.
        let control = 1.0 / (1.0 / k(5.0) + 1.0 / k(10.0) + 1.0 / k(100.0));
        Self {
            tune: 0,
            note: Note::new(MUSIC, 7),
            ladder: Ladder::new(TTL, &[0.0, k(470.0), k(120.0)], (k(470.0), 5.0), 0.0, 0.0),
            slow: Astable::new(5.0, k(10.0), k(100.0), u(1.0)),
            bend: Rc::new(control, u(10.0)),
            laugh: Astable::new(5.0, k(1.0), k(22.0), u(0.1)),
            out: [Rc::new(k(20.0), u(1.0)), Rc::new(k(50.0), u(1.0)), Rc::new(k(100.0), u(1.0))],
            chip: Sn76477::new(parts, f64::from(RATE)),
            samples: Samples::default(),
        }
    }

    /// Runs to the cycle `at` with the board's latch at `control`.
    fn run_to(&mut self, at: u64, control: u8) {
        let mut samples = std::mem::take(&mut self.samples);
        samples.run_to(at, CLOCK, || self.step(control));
        self.samples = samples;
    }

    fn step(&mut self, control: u8) -> f64 {
        let on = |bit: u8| control >> bit & 1 != 0;
        let (data, x) = self.note.run(self.tune);
        let tune = self.ladder.step(data, x);
        let tune = self.out[1].high(if on(2) { tune } else { 0.0 });
        let around = parallel(k(10.0), k(100.0));
        let rest = 5.0 * around / (k(5.0) + around);
        let wave = self.slow.step(true, None);
        let bend = self.bend.high(wave.square(self.slow.v_high()) - rest) + rest;
        let laugh = self.laugh.step(on(6), Some(bend)).energy(self.laugh.v_high());
        let laugh = self.out[0].high(laugh / 2.0);
        let discrete = self.out[2].high(laugh + tune) * 32_500.0 / 12.0;

        self.chip.parts.slf.0 = if on(4) { k(10.0) } else { k(20.0) };
        let pins = Pins {
            inhibit: on(3),
            // The slow oscillator runs at 76 kHz or twice that: nobody hears it.
            mixer: if on(5) { Pick::Vco } else { Pick::Noise },
            envelope: Envelope::OneShot,
            vco_voltage: 5.0,
            pitch_voltage: 5.0,
            ..Pins::default()
        };
        let chip = (self.chip.step(&pins) - REST) * 2.0 * 13_107.0;
        if on(1) { discrete + chip } else { 0.0 }
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.tune, self.note, self.ladder, self.slow, self.bend, self.laugh);
        self.out.iter_mut().for_each(|o| o.state(io));
        state_all!(io, self.chip, self.samples);
    }
}

struct Main {
    rom: Box<[u8; 0x4000]>,
    ram: Box<[u8; 0x400]>,
    video: Box<[u8; 0x400]>,
    colours: Box<[u8; 0x400]>,
    /// The balloon's picture and colour, and its place across and down.
    object: [u8; 3],
    /// The PC3092, through which the program reads the coin and the start buttons.
    keys: [u8; 5],
    /// Bit 0 lets the interrupt and the touch in, 1 the sound; the others are sounds.
    control: u8,
    ports: [u8; 5],
    /// The character that the balloon touches, plus one.
    touched: Option<u16>,
    irq: bool,
    sound: Sound,
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address & 0x7FFF);
        match a >> 11 {
            0..8 => self.rom[a],
            8 => self.ram[a & 0x3FF],
            9 => self.video[a & 0x3FF],
            10 => self.colours[a & 0x3FF],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address & 0x7FFF);
        match a >> 11 {
            8 => self.ram[a & 0x3FF] = value,
            9 => self.video[a & 0x3FF] = value,
            10 => self.colours[a & 0x3FF] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 3 {
            0 => self.ports[0],
            1 => self.ports[1],
            2 => {
                let place = self.touched.filter(|_| self.control & 1 != 0);
                let value = match port >> 2 & 3 {
                    3 => {
                        if place.is_some() {
                            8
                        } else {
                            7
                        }
                    }
                    n => (place.unwrap_or(0) >> (n * 4)) as u8 & 15,
                };
                value | self.ports[2] & 0xF0
            }
            _ => {
                let keys = if self.keys[1] & 2 != 0 { self.ports[4] } else { 0 };
                self.ports[3] & 15 | keys << 4
            }
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port & 15 {
            n @ 2..=4 => self.object[usize::from(n) - 2] = value,
            5 => {
                self.sound.run_to(at, self.control);
                self.sound.tune = value;
            }
            6 => {
                self.sound.run_to(at, self.control);
                self.control = value;
                self.irq &= value & 1 != 0;
            }
            n @ 7..=11 => self.keys[usize::from(n) - 7] = value & 15,
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }
}

struct Balloon {
    cpu: Cpu,
    main: Main,
    characters: Box<[u8; 0x800]>,
    balloons: Box<[u8; 0x800]>,
    /// The dots' pens: the colour, and whether the dot is lit.
    lines: Vec<[u8; 256]>,
    speed: u64,
}

fn pen(n: usize) -> Rgba {
    let c = if n & 1 != 0 { n >> 1 } else { 15 };
    let level = if c & 8 == 0 { 0xFF } else { 0x55 };
    let on = |bit: usize| if c >> bit & 1 == 0 { level } else { 0 };
    [on(0), on(1), on(2), 255]
}

impl Balloon {
    /// Puts the picture together, and notes what the balloon touches.
    fn draw(&mut self) {
        let m = &mut self.main;
        let flip = m.keys[1] & 1 != 0;
        for (y, line) in self.lines.iter_mut().enumerate() {
            let row = if flip { 255 - y } else { y };
            for column in 0..32 {
                let at = (31 - row / 8) * 32 + (31 - column);
                let dots = self.characters[usize::from(m.video[at]) * 8 + 7 - row % 8];
                let colour = m.colours[at] << 1 & 0x1E;
                for n in 0..8 {
                    let x = column * 8 + n;
                    line[if flip { 255 - x } else { x }] = colour | dots >> (7 - n) & 1;
                }
            }
        }
        let [what, across, down] = m.object;
        let dots = &self.balloons[usize::from(what & 15) << 7..][..128];
        let moved = u8::from(flip);
        m.touched = None;
        for y in 0..32u8 {
            let line = down.wrapping_sub(32).wrapping_add(moved).wrapping_add(y);
            if line >= 0xE0 {
                continue;
            }
            for x in 0..32u8 {
                let (byte, bit) = (usize::from(31 - x) >> 3 << 5 | usize::from(31 - y), x & 7);
                if dots[byte] << bit & 0x80 == 0 {
                    continue;
                }
                let at = across.wrapping_add(moved).wrapping_add(x);
                let to = &mut self.lines[usize::from(line)][usize::from(at)];
                if *to & 1 != 0 {
                    let cell = u16::from(line ^ 0xFF) >> 3 << 5 | u16::from(at ^ 0xFF) >> 3;
                    m.touched = Some(cell + 1);
                }
                *to = what >> 4 << 1 | 1;
            }
        }
    }
}

impl Board for Balloon {
    fn summary(&self) -> String {
        "Taito Crazy Balloon (Z80 at 2.5 MHz, SN76477 and 555s)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (CLOCK, FRAME)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        self.main.ports.copy_from_slice(ports);
        self.main.irq |= n > 0 && self.main.control & 1 != 0;
        let end = (n + 1) * FRAME;
        run_z80("maincpu", &mut self.cpu, &mut self.main, end, self.speed);
        self.main.sound.run_to(end, self.main.control);
        self.draw();
        if let Some(mut s) = screen {
            let pens: [Rgba; 32] = std::array::from_fn(pen);
            for (y, line) in self.lines.iter().take(224).enumerate() {
                for (to, &p) in s.row(y).iter_mut().zip(line) {
                    *to = pens.get(usize::from(p)).copied().unwrap_or(BLACK);
                }
            }
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.sound.samples.mix(mixer, 256);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.main.irq = false;
        self.main.control = 0;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CRBL", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, m.ram, m.video, m.colours, m.object, m.keys, m.control);
            state_all!(io, m.ports, m.touched, m.irq, m.sound);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![("Left stick, D-pad", "move the balloon"), ("A", "clear the name")]
    }
}
