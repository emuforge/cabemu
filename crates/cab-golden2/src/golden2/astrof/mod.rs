//! Data East's first board: Astro Fighter and Tomahawk 777.
//!
//! Port of MAME 0.289's `src/mame/dataeast/astrof.cpp` and `astrof_a.cpp` by Lee Taylor
//! (BSD-3-Clause). A 6502 at 662 kHz with a bitmap of 256x256, a bit a dot, whose colour is latched for
//! each two bytes. Tomahawk 777 has an SN76477. Astro Fighter's circuits are not published, and MAME
//! has recordings of them: its effects are approximations here.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_sn76477::{Envelope, Mixer as Pick, Parts, Pins, REST, Sn76477};
use forge_state::{StateIo, Stateful};
pub use roms::ROM_SETS;

use crate::frame::line_end;
use crate::kit::cues::{Cue, Cues};
use crate::kit::discrete::{RATE, Samples, k, u};
use crate::kit::mos6502::{self, START, Side};
use crate::kit::{BLACK, Board, Rgba, Screen, Shell, region_in};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "astrof", family_name: "Data East Astro Fighter", create };

/// The 6502's clock, 10.595 MHz over 16, and the dots'.
const CLOCK: u64 = 662_187;
const DOTS: u64 = 5_297_500;
/// Dots in a line, and lines in a frame, which starts with the 24 blank ones.
const LINE: u64 = 336;
const LINES: u64 = 280;
const BLANK: u64 = 24;

const TONE: Cue = Cue { low_pass: 5_000.0, level: 9_000.0, ..Cue::BASE };
const NOISE: Cue = Cue { tone: (0.0, 0.0), noise: 1.0, level: 15_000.0, ..Cue::BASE };

/// The shot, a hit, the four waves, the boss's shot, the fuel, the player's death, the boss hit and
/// the boss destroyed.
static SOUNDS: [Cue; 11] = [
    Cue { tone: (1_900.0, 350.0), noise: 0.2, envelope: (0.001, 0.12, 0.06), length: 0.3, ..TONE },
    Cue {
        hiss: (7_000.0, 1_500.0),
        low_pass: 3_000.0,
        envelope: (0.001, 0.05, 0.09),
        length: 0.35,
        ..NOISE
    },
    wave(88.0, 0.30),
    wave(98.0, 0.25),
    wave(110.0, 0.20),
    wave(124.0, 0.16),
    Cue {
        tone: (900.0, 180.0),
        wobble: (30.0, 0.2),
        envelope: (0.001, 0.25, 0.08),
        length: 0.45,
        ..TONE
    },
    Cue { tone: (700.0, 1_400.0), envelope: (0.002, 0.5, 0.05), length: 0.6, ..TONE },
    Cue {
        hiss: (4_000.0, 400.0),
        low_pass: 1_500.0,
        envelope: (0.002, 0.4, 0.4),
        length: 1.6,
        level: 20_000.0,
        ..NOISE
    },
    Cue { tone: (500.0, 250.0), noise: 0.5, envelope: (0.001, 0.08, 0.08), length: 0.3, ..TONE },
    Cue {
        tone: (300.0, 60.0),
        noise: 0.7,
        hiss: (5_000.0, 500.0),
        low_pass: 2_000.0,
        envelope: (0.002, 0.8, 0.4),
        length: 2.0,
        level: 18_000.0,
        ..NOISE
    },
];

const fn wave(hz: f32, length: f32) -> Cue {
    Cue {
        tone: (hz, hz * 0.8),
        low_pass: 900.0,
        envelope: (0.004, length * 0.4, 0.03),
        length,
        level: 12_000.0,
        ..Cue::BASE
    }
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let tomahawk = set.desc.canonical_parent() == "tomahawk";
    // The chip has the parts of its slow oscillator and of the VCO, and no others.
    let parts = Parts {
        slf: (k(47.0), u(2.2)),
        vco: (k(33.0), u(0.033)),
        amplitude: k(47.0),
        feedback: k(47.0),
        ..Parts::default()
    };
    let board = Astro {
        cpu: Cpu::new(Variant::Nmos),
        main: Main {
            rom: region_in(set, "maincpu")?,
            ram: Box::new([0; 0x400]),
            video: Box::new([0; 0x2000]),
            colours: Box::new([0; 0x1000]),
            prom: region_in(set, "proms")?,
            tomahawk,
            colour: 0,
            control: [0, 0xFF],
            answer: 0,
            ports: [0; 5],
            irq: false,
            due: u64::MAX,
            now: START,
            start: 0,
            latches: [0; 2],
            exploding: false,
            cues: Cues::new(&SOUNDS, 4),
            chip: tomahawk.then(|| Box::new(Sn76477::new(parts, f64::from(RATE)))),
            samples: Samples::default(),
            picture: vec![[BLACK; 256]; 256],
            drawn: 0,
        },
        speed: 100,
    };
    let tags = ["DSW", "IN", "P1", "P2", "COIN"];
    Shell::boxed(set, config, include_str!("ports.tsv"), &tags, board)
}

struct Main {
    rom: Box<[u8; 0x10000]>,
    ram: Box<[u8; 0x400]>,
    video: Box<[u8; 0x2000]>,
    colours: Box<[u8; 0x1000]>,
    prom: Box<[u8; 0x20]>,
    tomahawk: bool,
    colour: u8,
    /// Bit 1 of the first blanks the picture; the second has the PROM's bank and the red screen.
    control: [u8; 2],
    /// What Tomahawk 777 gets back with its bits turned round.
    answer: u8,
    ports: [u8; 5],
    irq: bool,
    due: u64,
    now: u64,
    /// The cycle where line 0 starts.
    start: u64,
    latches: [u8; 2],
    /// An explosion whose kind the second latch says.
    exploding: bool,
    cues: Cues,
    chip: Option<Box<Sn76477>>,
    samples: Samples,
    picture: Vec<[Rgba; 256]>,
    drawn: usize,
}

const EXPLOSION: usize = 1;

impl Main {
    /// Draws up to line `to`, not included.
    fn draw_to(&mut self, to: usize) {
        let bank = if self.control[1] & 4 != 0 && !self.tomahawk { 0x10 } else { 0 };
        let red = self.control[1] & 8 != 0;
        let pens: [Rgba; 32] = std::array::from_fn(|i| {
            let p = self.prom[i | bank];
            let level = |two: u8| (two & 1) * 0xC0 + (two >> 1 & 1) * 0x3F;
            [if red { 0xFF } else { level(p) }, level(p >> 2), level(p >> 4), 255]
        });
        let off = self.control[0] & 2 != 0;
        // The first and the last line are not shown.
        for y in self.drawn.max(1)..to.min(255) {
            let line = &mut self.picture[y];
            for (column, out) in line.as_chunks_mut::<8>().0.iter_mut().enumerate() {
                let at = column << 8 | (255 - y);
                let colour = usize::from(self.colours[at >> 1]);
                let dots = if off { 0 } else { self.video[at] };
                *out = std::array::from_fn(|n| pens[colour | usize::from(dots >> n & 1)]);
            }
        }
        self.drawn = self.drawn.max(to);
    }

    fn sync(&mut self, at: u64) {
        let line = at.saturating_sub(self.start) * DOTS / CLOCK / LINE;
        if at > self.start {
            self.draw_to((line as usize + 1).min(256));
        }
    }

    fn sound_to(&mut self, at: u64) {
        self.cues.run_to(at, CLOCK);
        let on = self.latches[0] & 0xA0 == 0xA0;
        if let Some(chip) = &mut self.chip {
            self.samples.run_to(at, CLOCK, || {
                let pins = Pins {
                    inhibit: !on,
                    vco_by_slf: true,
                    mixer: Pick::Vco,
                    envelope: Envelope::Vco,
                    pitch_voltage: 5.0,
                    ..Pins::default()
                };
                (chip.step(&pins) - REST) * 13_107.0
            });
        }
    }

    fn sound(&mut self, n: usize, value: u8, at: u64) {
        self.sound_to(at);
        let was = std::mem::replace(&mut self.latches[n], value);
        if self.tomahawk {
            return;
        }
        let rose = value & !was;
        let c = &mut self.cues;
        let last = |c: &Cues, cue: usize| c.playing(EXPLOSION) && c.last(EXPLOSION) == Some(cue);
        if n == 0 {
            self.exploding |= rose & 4 != 0;
            let boss = last(c, 10);
            if rose & 8 != 0 {
                c.start(2, 2 + usize::from(value & 3), true);
            } else if !value & was & 8 != 0 {
                c.stop(2);
            }
            if rose & 0x10 != 0 && !boss {
                c.start(2, 6, false);
            }
            if rose & 0x20 != 0 && !boss {
                c.start(0, 0, false);
            }
            c.mute(value & 0x80 == 0);
            return;
        }
        if std::mem::take(&mut self.exploding) {
            let (kind, once) = match value & 7 {
                4.. => (10, true),
                2 | 3 => (9, false),
                1 => (1, false),
                _ => (8, true),
            };
            if !(once && last(c, kind)) {
                c.start(EXPLOSION, kind, false);
            }
        }
        if rose & 8 != 0 {
            c.start(3, 7, false);
        }
    }
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16) -> u8 {
        let at = self.now;
        self.now += 1;
        let a = usize::from(address);
        match a >> 13 {
            0 => self.ram[a & 0x3FF],
            2 => self.video[a & 0x1FFF],
            6 | 7 => self.rom[a],
            5 => match a & 7 {
                0 if self.tomahawk => self.ports[1] & 0xE0 | self.ports[2] & 0x1F,
                0 => {
                    let stick = self.ports[2] & 7;
                    self.ports[1] & 3 | stick << 2 | stick << 5
                }
                // Bit 7 is low in vertical blank.
                1 => self.ports[0] & 0x7F | u8::from(at >= self.start) << 7,
                2 => {
                    self.irq = false;
                    0
                }
                3 if self.tomahawk => self.answer.reverse_bits(),
                _ => 0,
            },
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8) {
        let at = self.now;
        self.now += 1;
        let a = usize::from(address);
        match a >> 13 {
            0 => self.ram[a & 0x3FF] = value,
            2 => {
                self.video[a & 0x1FFF] = value;
                let more = if self.tomahawk { (self.colour & 1) << 4 } else { 0 };
                self.colours[a >> 1 & 0xFFF] = self.colour & 0x0E | more;
            }
            4 => match a & 7 {
                3 => self.colour = value,
                n @ 4..=5 => {
                    self.sync(at);
                    self.control[n - 4] = value;
                }
                7 if self.tomahawk => self.answer = value,
                n @ 6..=7 => self.sound(n - 6, value, at),
                _ => {}
            },
            _ => {}
        }
    }

    fn nmi(&mut self) -> bool {
        self.ports[4] & 3 != 0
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
        match a >> 13 {
            0 => Some(self.ram[a & 0x3FF]),
            6 | 7 => Some(self.rom[a]),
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

struct Astro {
    cpu: Cpu,
    main: Main,
    speed: u64,
}

impl Board for Astro {
    fn summary(&self) -> String {
        match self.main.tomahawk {
            true => "Data East Tomahawk 777 (6502 at 662 kHz, SN76477)".to_owned(),
            false => "Data East Astro Fighter (6502 at 662 kHz, analog effects)".to_owned(),
        }
    }

    fn rate(&self) -> (u64, u64) {
        (DOTS, LINE * LINES)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        let m = &mut self.main;
        m.ports.copy_from_slice(ports);
        m.drawn = 0;
        m.start = line_end(n * LINES + BLANK, CLOCK, DOTS, LINE);
        let until = line_end((n + 1) * LINES, CLOCK, DOTS, LINE);
        m.due = mos6502::irq_at(until, self.speed);
        mos6502::run_at("maincpu", &mut self.cpu, m, until, self.speed);
        m.due = u64::MAX;
        m.irq = true;
        m.draw_to(256);
        m.sound_to(until);
        if let Some(mut s) = screen {
            for (y, line) in m.picture.iter().enumerate() {
                s.row(y).copy_from_slice(line);
            }
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.cues.mix(mixer, 192);
        self.main.samples.mix(mixer, 256);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.main.irq = false;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ASTF", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, m.ram, m.video, m.colours, m.colour, m.control, m.answer);
            state_all!(io, m.ports, m.irq, m.now, m.start, m.latches, m.exploding, m.cues);
            m.samples.state(io);
            if let Some(chip) = &mut m.chip {
                chip.state(io);
            }
            m.colours.iter_mut().for_each(|c| *c &= 0x1E);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }
}
