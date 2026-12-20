//! Irem's Red Alert.
//!
//! Port of MAME 0.289's `src/mame/irem/redalert.cpp` and `redalert_v.cpp` by Mike Balfour
//! (BSD-3-Clause). A 6502 at 781 kHz with a bitmap of a bit a dot, whose colour is latched for each
//! eight bytes, and characters of three colours in RAM over or under it.

mod roms;
mod sound;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_state::{StateIo, Stateful};
pub use roms::ROM_SETS;
use sound::Sound;

use crate::frame::line_end;
use crate::kit::mos6502::{self, START, Side};
use crate::kit::{Board, Rgba, Screen, Shell, region, region_in};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "redalert", family_name: "Irem Red Alert", create };

/// The 6502's clock, 12.5 MHz over 16, and frames a second.
const CLOCK: u64 = 781_250;
const RATE: u64 = 60;
/// The level of each of the bitmap's colours, which are low when they are lit, and what is behind it.
const LIT: u8 = 241;
const BEHIND: Rgba = [87, 132, 132, 255];

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let prom: Box<[u8; 0x200]> = region_in(set, "proms")?;
    let audio = region(set, "soundboard:audiocpu")?;
    let mut music = Box::new([0; 0x800]);
    music.copy_from_slice(&audio[0x7000..0x7800]);
    let board = RedAlert {
        cpu: Cpu::new(Variant::Nmos),
        main: Main {
            rom: region_in(set, "maincpu")?,
            ram: Box::new([0; 0x5000]),
            colours: Box::new([0; 0x400]),
            control: 0,
            colour: 0,
            ports: [0; 4],
            irq: false,
            due: u64::MAX,
            nmi: false,
            now: START,
            sound: Sound::new(music, region_in(set, "soundboard:voice")?),
        },
        pens: prom.iter().map(|&p| pen(p)).collect(),
        coin: [false; 2],
        speed: 100,
    };
    Shell::boxed(set, config, include_str!("ports.tsv"), &["DSW", "KEY1", "KEY2", "COIN"], board)
}

/// The PROM's colours go through 390, 220 and 180 ohms, or 220 and 100 for blue, into 470.
fn pen(data: u8) -> Rgba {
    let on = |bit: u8, level: f64| if data >> bit & 1 != 0 { level } else { 0.0 };
    let r = on(2, 50.67) + on(6, 89.81) + on(4, 109.78);
    let g = on(1, 50.67) + on(3, 89.81) + on(5, 109.78);
    let b = on(0, 79.69) + on(7, 175.31);
    [(r + 0.5) as u8, (g + 0.5) as u8, (b + 0.5) as u8, 255]
}

struct Main {
    rom: Box<[u8; 0x10000]>,
    /// The work RAM, the bitmap at 0x2000 and the characters at 0x4000.
    ram: Box<[u8; 0x5000]>,
    colours: Box<[u8; 0x400]>,
    control: u8,
    colour: u8,
    ports: [u8; 4],
    irq: bool,
    due: u64,
    nmi: bool,
    now: u64,
    sound: Sound,
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16) -> u8 {
        let at = self.now;
        self.now += 1;
        let a = usize::from(address);
        match a {
            0..0x5000 => self.ram[a],
            0x5000..0xC000 => self.rom[a],
            0xF000.. => self.rom[a - 0x7000],
            0xD000.. => 0,
            _ => match a >> 4 & 7 {
                0 => self.ports[0],
                1 => self.ports[1],
                2 => {
                    self.sound.run_to(at, CLOCK);
                    self.ports[2] & !1 | u8::from(self.sound.waits())
                }
                7 => {
                    self.irq = false;
                    0
                }
                _ => 0,
            },
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8) {
        let at = self.now;
        self.now += 1;
        let a = usize::from(address);
        match a {
            0..0x5000 => {
                self.ram[a] = value;
                if a >> 13 == 1 {
                    self.colours[a >> 3 & 0x3FF] = self.colour;
                }
            }
            0xC000..0xD000 => match a >> 4 & 7 {
                3 => self.sound.command(value, at, CLOCK),
                4 => self.control = value,
                5 => self.colour = value & 7,
                6 => self.sound.speak(value, at, CLOCK),
                7 => self.irq = false,
                _ => {}
            },
            _ => {}
        }
    }

    fn nmi(&mut self) -> bool {
        self.nmi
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
            0..0x5000 => Some(self.ram[a]),
            0x5000..0xC000 => Some(self.rom[a]),
            0xF000.. => Some(self.rom[a - 0x7000]),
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

struct RedAlert {
    cpu: Cpu,
    main: Main,
    pens: Vec<Rgba>,
    /// The coin switch in this frame and the one before.
    coin: [bool; 2],
    speed: u64,
}

impl RedAlert {
    fn draw(&self, mut screen: Screen<'_>) {
        let m = &self.main;
        let flip = m.control & 4 == 0;
        let chars = &m.ram[0x4000..];
        for row in 0..240 {
            let y = if flip { 247 - row } else { row + 8 };
            let out = screen.row(row);
            for column in 0..32 {
                let at = (31 - column) << 8 | y;
                let dots = m.ram[0x2000 | at];
                let lit = m.colours[at >> 3];
                let lit = [2, 1, 0].map(|b| if lit >> b & 1 == 0 { LIT } else { 0 });
                let lit = [lit[0], lit[1], lit[2], 255];
                let code = chars[at >> 3];
                let data = usize::from(code & 0x7F) << 3 | y & 7;
                let (one, two) = if code & 0x80 != 0 {
                    (chars[0x400 | data], chars[0xC00 | data])
                } else {
                    (0, chars[0x800 | data])
                };
                for n in 0..8 {
                    let bit = |v: u8| v >> (7 - n) & 1;
                    let part = bit(two) << 1 | bit(one);
                    let shown = bit(dots) != 0;
                    let pen = if part == 0 || shown && code >= 0xC0 {
                        if shown { lit } else { BEHIND }
                    } else {
                        self.pens[usize::from(code & 0xFE) << 1 | usize::from(part)]
                    };
                    let x = column * 8 + n;
                    out[if flip { 255 - x } else { x }] = pen;
                }
            }
        }
    }
}

impl Board for RedAlert {
    fn summary(&self) -> String {
        "Irem Red Alert (6502; sound: 6502, AY-3-8910; speech: 8085, HC-55516)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (RATE, 1)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        self.main.ports.copy_from_slice(ports);
        // The switch holds the pin off for a frame, and its end is the edge.
        let now = ports[3] & 7 != 0;
        let pressed = now && !self.coin[1];
        if pressed {
            self.main.nmi = false;
        } else if self.coin[0] {
            self.main.nmi = true;
        }
        self.coin = [pressed, now];
        let until = line_end(n + 1, CLOCK, RATE, 1);
        self.main.due = mos6502::irq_at(until, self.speed);
        mos6502::run_at("maincpu", &mut self.cpu, &mut self.main, until, self.speed);
        self.main.due = u64::MAX;
        self.main.irq = true;
        let now = self.main.now;
        self.main.sound.run_to(now, CLOCK);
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
        self.main.sound.reset();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"REDA", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, self.coin, m.ram, m.colours, m.control, m.colour, m.ports);
            state_all!(io, m.irq, m.nmi, m.now, m.sound);
            m.colour &= 7;
            m.colours.iter_mut().for_each(|c| *c &= 7);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..0x2000])
    }
}
