//! Orca's Espial.
//!
//! Port of MAME 0.289's `src/mame/orca/espial.cpp` by Brad Oliver (BSD-3-Clause). A Z80 at 3 MHz, 32x28
//! characters in columns that scroll, and sixteen sprites of 16x16 or 16x32 dots.

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::sound::Sound;
use super::{DSW1, IN0, IN1, IN2, PORTS, TAGS, colours};
use crate::frame::line_end;
use crate::kit::canvas::{Canvas, Piece};
use crate::kit::gfx::{decode, dots, lines};
use crate::kit::{Board, Rgba, Screen, Shell, region, region_in, run_z80};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "espial", family_name: "Orca Espial", create };

const CLOCK: u64 = 3_000_000;
/// Frames a second.
const HZ: u64 = 59;

struct Main {
    rom: Box<[u8; 0x10000]>,
    ram: Box<[u8; 0x800]>,
    /// 0x8000 to 0x97FF: sprites, characters, sprites' turns, attributes, sprites, scrolling and
    /// colours.
    video: Box<[u8; 0x1800]>,
    ports: [u8; 10],
    turned: bool,
    /// Vertical blanks interrupt, once the program has written there.
    nmis: bool,
    nmi: bool,
    irq: bool,
    sound: Sound,
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match a {
            0..0x5000 | 0xC000..0xD000 => self.rom[a],
            0x5800..0x6000 => self.ram[a & 0x7FF],
            0x6081 => self.ports[IN0],
            0x6082 => self.ports[DSW1],
            0x6083 => self.ports[IN1],
            0x6084 => self.ports[IN2],
            0x6090 => self.sound.answer(at),
            0x8000..0x9800 => self.video[a - 0x8000],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match a {
            0x5800..0x6000 => self.ram[a & 0x7FF] = value,
            0x6090 => self.sound.command(value, at),
            0x7100 => self.nmis = true,
            0x7200 => self.turned = value != 0,
            0x8000..0x8020 | 0x8400..0x8810 | 0x8C00..0x9040 | 0x9400..0x9800 => {
                self.video[a - 0x8000] = value;
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq = false;
        0xFF
    }

    fn nmi(&mut self, _at: u64) -> bool {
        std::mem::take(&mut self.nmi)
    }
}

struct Espial {
    cpu: Cpu,
    main: Main,
    characters: Vec<[u8; 64]>,
    sprites: Vec<[u8; 256]>,
    colours: Vec<Rgba>,
    speed: u64,
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut sound = Box::new([0; 0x2000]);
    sound.copy_from_slice(&region(set, "audiocpu")?[..0x2000]);
    let sprites = region(set, "sprites")?;
    let board = Espial {
        cpu: crate::z80::power_on(),
        main: Main {
            rom: region_in(set, "maincpu")?,
            ram: Box::new([0; 0x800]),
            video: Box::new([0; 0x1800]),
            ports: [0; 10],
            turned: false,
            nmis: false,
            nmi: false,
            irq: false,
            sound: Sound::new(sound, CLOCK * 1_000 / HZ, [(0xFE, 4), (0xF8, 32)]),
        },
        characters: decode(
            region(set, "tiles")?,
            768,
            &[0, 4],
            &dots(&[0, 8], 4),
            &lines(&[0], 8),
            128,
        ),
        sprites: decode(
            sprites,
            128,
            &[0, sprites.len() * 4],
            &dots(&[0, 8], 8),
            &lines(&[0, 16], 8),
            256,
        ),
        colours: colours(region(set, "proms")?),
        speed: 100,
    };
    Shell::boxed(set, config, PORTS, &TAGS, board)
}

impl Espial {
    fn draw(&self, screen: &mut Screen<'_>) {
        let v = &self.main.video;
        let turned = (self.main.turned, self.main.turned);
        let mut c = Canvas::new(0);
        for at in 0..0x400 {
            let (x, y) = (at % 32, at / 32);
            let more = v[0xC00 + at];
            let code = usize::from(v[0x400 + at]) | usize::from(more & 3) << 8;
            let p = Piece {
                dots: &self.characters[code % self.characters.len()],
                width: 8,
                pens: u16::from(v[0x1400 + at] & 0x3F) << 2,
                turned: (more & 4 != 0, more & 8 != 0),
            };
            let y = y as i32 * 8 - i32::from(v[0x1020 + x]);
            c.tile(&p, (x as i32 * 8, y), turned, |_| false);
        }
        for n in 0..16 {
            let (code, turn) = (v[n], v[0x800 + n]);
            let x = i32::from(v[0x10 + n]);
            let y = i32::from(v[0x1000 + n]);
            let y = if turned.0 { y } else { 240 - y };
            let mut draw = |code: u8, y: i32| {
                let p = Piece {
                    dots: &self.sprites[usize::from(code & 0x7F)],
                    width: 16,
                    pens: u16::from(v[0x1010 + n] & 0x3F) << 2,
                    turned: ((turn & 4 != 0) != turned.0, (turn & 8 != 0) != turned.0),
                };
                c.sprite(&p, (x, y), |dot| dot == 0);
            };
            if code & 1 != 0 {
                draw(code >> 1, if turned.0 { y + 16 } else { y - 16 });
                draw((code >> 1) + 1, y);
            } else {
                draw(code >> 1, y);
            }
        }
        c.show(screen, 0, 16, 224, &self.colours);
    }
}

impl Board for Espial {
    fn summary(&self) -> String {
        "Orca Espial (2x Z80 at 3 MHz, AY-3-8910)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (HZ, 1)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        let m = &mut self.main;
        m.ports.copy_from_slice(ports);
        m.irq |= n > 0;
        m.nmi |= n > 0 && m.nmis;
        let end = line_end(n + 1, CLOCK, HZ, 1) + 1;
        run_z80("maincpu", &mut self.cpu, m, end, self.speed);
        m.sound.run_to(end);
        if let Some(mut s) = screen {
            self.draw(&mut s);
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.sound.mix(mixer);
    }

    fn reset(&mut self) {
        let m = &mut self.main;
        self.cpu.reset();
        (m.nmis, m.nmi, m.irq, m.turned) = (false, false, false, false);
        m.sound.reset();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ESPI", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, m.ram, m.video, m.ports, m.turned, m.nmis, m.nmi, m.irq);
            m.sound.state(io);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }
}
