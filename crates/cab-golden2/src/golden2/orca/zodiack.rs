//! Orca's Zodiack and Dog Fight, with the OVG-40C video board.
//!
//! Port of MAME 0.289's `src/mame/orca/zodiack.cpp` and `orca40c.cpp` by Zsolt Vasvari (BSD-3-Clause).
//! A Z80 at 3 MHz, two layers of characters of which the front one scrolls in columns, eight sprites
//! and eight bullets.

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::sound::Sound;
use super::{DSW0, DSW1, IN0, IN1, PORTS, TAGS};
use crate::kit::canvas::{Canvas, Piece};
use crate::kit::gfx::{BLUE, decode, dots, lines, rgb332};
use crate::kit::{Board, Rgba, Screen, Shell, region, region_in, run_z80};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "zodiack", family_name: "Orca Zodiack", create };

const CLOCK: u64 = 3_072_000;
/// Cycles in a frame: 256 lines of 396 dots.
const FRAME: u64 = 198 * 256;

struct Main {
    rom: Box<[u8; 0x10000]>,
    ram: Box<[u8; 0x800]>,
    /// The columns, the sprites and the bullets, with RAM behind them.
    objects: Box<[u8; 0x400]>,
    front: Box<[u8; 0x400]>,
    back: Box<[u8; 0x400]>,
    ports: [u8; 10],
    turned: bool,
    nmis: bool,
    irqs: bool,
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
            0x6081 => self.ports[DSW0],
            0x6082 => self.ports[DSW1],
            0x6083 => self.ports[IN0],
            0x6084 => self.ports[IN1],
            0x6090 => self.sound.answer(at),
            0x9000..0x9400 => self.objects[a & 0x3FF],
            0xA000..0xA400 => self.front[a & 0x3FF],
            0xB000..0xB400 => self.back[a & 0x3FF],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match a {
            0x5800..0x6000 => self.ram[a & 0x7FF] = value,
            0x6090 => self.sound.command(value, at),
            0x7100 => self.nmis = value & 1 == 0,
            0x7200 => self.turned = value & 1 == 0,
            0x8000 => self.irqs = value & 1 != 0,
            0x9000..0x9400 => self.objects[a & 0x3FF] = value,
            0xA000..0xA400 => self.front[a & 0x3FF] = value,
            0xB000..0xB400 => self.back[a & 0x3FF] = value,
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

struct Zodiack {
    cpu: Cpu,
    main: Main,
    far: Vec<[u8; 64]>,
    near: Vec<[u8; 64]>,
    sprites: Vec<[u8; 256]>,
    colours: Vec<Rgba>,
    speed: u64,
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut sound = Box::new([0; 0x2000]);
    sound.copy_from_slice(&region(set, "audiocpu")?[..0x2000]);
    let rom = region(set, "videopcb")?;
    let proms = region(set, "videopcb:proms")?;
    let (across, down) = (dots(&[0], 8), lines(&[0], 8));
    let colour = |i: usize| rgb332(proms[i], BLUE[0]);
    let board = Zodiack {
        cpu: crate::z80::power_on(),
        main: Main {
            rom: region_in(set, "maincpu")?,
            ram: Box::new([0; 0x800]),
            objects: Box::new([0; 0x400]),
            front: Box::new([0; 0x400]),
            back: Box::new([0; 0x400]),
            ports: [0; 10],
            turned: false,
            nmis: false,
            irqs: false,
            nmi: false,
            irq: false,
            sound: Sound::new(sound, FRAME * 1_000, [(0xC0, 4), (0xE0, 8)]),
        },
        far: decode(rom, 256, &[0], &across, &down, 64),
        near: decode(&rom[0x1000..], 256, &[0, 0x8000], &across, &down, 64),
        sprites: decode(
            &rom[0x800..],
            64,
            &[0, 0x8000],
            &dots(&[0, 8], 8),
            &lines(&[0, 16], 8),
            256,
        ),
        // Four pens for each colour in front, two behind, and the bullets' white.
        colours: (0..0x32)
            .map(|i| match i {
                0..0x20 => colour(if i & 3 == 0 { 0 } else { i }),
                0x20..0x30 => colour(0x20 + (i & 1) * 8 + (i & 15) / 2),
                0x30 => colour(0),
                _ => [255; 4],
            })
            .collect(),
        speed: 100,
    };
    Shell::boxed(set, config, PORTS, &TAGS, board)
}

impl Zodiack {
    fn draw(&self, screen: &mut Screen<'_>) {
        let m = &self.main;
        let turned = (m.turned, m.turned);
        let mut c = Canvas::new(0);
        for front in [false, true] {
            for at in 0..0x400 {
                let x = at % 32;
                let [scroll, colour] = [m.objects[x * 2], m.objects[x * 2 + 1]];
                let y = (at / 32) as i32 * 8;
                let (code, width) = (if front { m.front[at] } else { m.back[at] }, 8);
                let piece = |set: &[[u8; 64]], pens: u16, y: i32, c: &mut Canvas| {
                    let dots = &set[usize::from(code)];
                    let p = Piece { dots, width, pens, turned: (false, false) };
                    c.tile(&p, (x as i32 * 8, y), turned, |dot| front && dot == 0);
                };
                if front {
                    piece(&self.near, u16::from(colour & 7) << 2, y - i32::from(scroll), &mut c);
                } else {
                    piece(&self.far, 0x20 | u16::from(colour >> 4 & 7) << 1, y, &mut c);
                }
            }
        }
        // A bullet is a single dot of a pattern's seven.
        for b in m.objects[0x60..0x80].as_chunks::<4>().0 {
            let p = Piece { dots: &[1], width: 1, pens: 0x30, turned: (false, false) };
            c.sprite(&p, (i32::from(b[3]) + 7, 255 - i32::from(b[1])), |_| false);
        }
        for s in m.objects[0x40..0x60].as_chunks::<4>().0.iter().rev() {
            let p = Piece {
                dots: &self.sprites[usize::from(s[1] & 0x3F)],
                width: 16,
                pens: u16::from(s[2] & 7) << 2,
                turned: (s[1] & 0x40 == 0, s[1] & 0x80 != 0),
            };
            c.sprite(&p, (240 - i32::from(s[3]), 240 - i32::from(s[0])), |dot| dot == 0);
        }
        c.show(screen, 0, 16, 224, &self.colours);
    }
}

impl Board for Zodiack {
    fn summary(&self) -> String {
        "Orca OVG-40C (2x Z80 at 3 MHz, AY-3-8910)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (CLOCK, FRAME)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        let m = &mut self.main;
        m.ports.copy_from_slice(ports);
        m.irq |= n > 0 && m.irqs;
        m.nmi |= n > 0 && m.nmis;
        let end = (n + 1) * FRAME;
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
        (m.nmis, m.irqs, m.nmi, m.irq, m.turned) = (false, false, false, false, false);
        m.sound.reset();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ZODI", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, m.ram, m.objects, m.front, m.back, m.ports, m.turned, m.nmis);
            state_all!(io, m.irqs, m.nmi, m.irq, m.sound);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }
}
