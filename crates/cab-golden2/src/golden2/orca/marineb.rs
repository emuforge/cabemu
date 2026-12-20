//! Orca's board for Marine Boy, Springer, Hoccer and Wanted.
//!
//! Port of MAME 0.289's `src/mame/orca/marineb.cpp` by Zsolt Vasvari (BSD-3-Clause). A Z80 at 3 MHz,
//! 32x28 characters, and sprites of 16x16 and 32x32 dots that a part of the characters' RAM places.

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::{DSW, P1, P2, PORTS, SYSTEM, TAGS, colours};
use crate::kit::canvas::{Canvas, Piece};
use crate::kit::chips::Ay;
use crate::kit::gfx::{decode, dots, lines};
use crate::kit::{Board, Rgba, Screen, Shell, region, region_in, run_z80};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "marineb", family_name: "Orca Marine Boy", create };

const CLOCK: u64 = 3_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    MarineBoy,
    Springer,
    Hoccer,
    Wanted,
}

struct Main {
    rom: Box<[u8; 0x10000]>,
    ram: Box<[u8; 0x800]>,
    codes: Box<[u8; 0x400]>,
    looks: Box<[u8; 0x400]>,
    /// Hoccer's sprites.
    sprites: [u8; 0x40],
    ports: [u8; 10],
    scroll: u8,
    bank: [bool; 2],
    /// Interrupts are let in, and the pins that turn the picture.
    latches: [bool; 8],
    /// Wanted has `/INT` where the others have `/NMI`: the line, and its edge.
    maskable: bool,
    line: bool,
    edge: bool,
    ays: Vec<Ay>,
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match a {
            0..0x8000 => self.rom[a],
            0x8000..0x8800 => self.ram[a & 0x7FF],
            0x8800..0x8C00 => self.codes[a & 0x3FF],
            0x8C00..0x8C40 => self.sprites[a & 0x3F],
            0x9000..0x9400 => self.looks[a & 0x3FF],
            0xA000 => self.ports[P2],
            0xA800 => self.ports[P1],
            0xB000 => self.ports[DSW],
            0xB800 => self.ports[SYSTEM],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        match a {
            0x8000..0x8800 => self.ram[a & 0x7FF] = value,
            0x8800..0x8C00 => self.codes[a & 0x3FF] = value,
            0x8C00..0x8C40 => self.sprites[a & 0x3F] = value,
            0x9000..0x9400 => self.looks[a & 0x3FF] = value,
            0x9800 => self.scroll = value,
            0x9A00 => self.bank[0] = value & 1 != 0,
            0x9C00 => self.bank[1] = value & 1 != 0,
            0xA000..0xA008 => {
                self.latches[a & 7] = value & 1 != 0;
                self.line &= self.latches[0];
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        let first = if self.maskable { 0 } else { 8 };
        let n = (port & 0xFF).wrapping_sub(first);
        if let Some(ay) = self.ays.get_mut(usize::from(n / 2)) {
            if n & 1 == 0 { ay.address(value) } else { ay.write(value, at / 2) }
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.maskable && self.line
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }

    fn nmi(&mut self, _at: u64) -> bool {
        std::mem::take(&mut self.edge)
    }
}

struct Marine {
    cpu: Cpu,
    main: Main,
    kind: Kind,
    characters: Vec<[u8; 64]>,
    small: Vec<[u8; 256]>,
    large: Vec<[u8; 1024]>,
    colours: Vec<Rgba>,
    speed: u64,
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let kind = match set.desc.canonical_parent() {
        "marineb" => Kind::MarineBoy,
        "springer" => Kind::Springer,
        "hoccer" => Kind::Hoccer,
        _ => Kind::Wanted,
    };
    let (tiles, sprites) = (region(set, "tiles")?, region(set, "sprites")?);
    let planes = if kind == Kind::Wanted { [4, 0] } else { [0, 4] };
    let (small, large) = if kind == Kind::Hoccer {
        let across = dots(&[0, 8, 16, 24], 4);
        (decode(sprites, 64, &[0, 4], &across, &lines(&[0, 32], 8), 512), Vec::new())
    } else {
        let down = lines(&[0, 16, 64, 80], 8);
        (
            decode(sprites, 64, &[0, 0x1_0000], &dots(&[0, 8], 8), &lines(&[0, 16], 8), 256),
            decode(sprites, 64, &[0, 0x1_0000], &dots(&[0, 8, 32, 40], 8), &down, 1024),
        )
    };
    let chips = if kind == Kind::Wanted { 2 } else { 1 };
    let board = Marine {
        cpu: crate::z80::power_on(),
        main: Main {
            rom: region_in(set, "maincpu")?,
            ram: Box::new([0; 0x800]),
            codes: Box::new([0; 0x400]),
            looks: Box::new([0; 0x400]),
            sprites: [0; 0x40],
            ports: [0; 10],
            scroll: 0,
            bank: [false; 2],
            latches: [false; 8],
            maskable: kind == Kind::Wanted,
            line: false,
            edge: false,
            ays: (0..chips).map(|_| Ay::ay38910()).collect(),
        },
        kind,
        characters: decode(
            tiles,
            tiles.len() / 16,
            &planes,
            &dots(&[0, 8], 4),
            &lines(&[0], 8),
            128,
        ),
        small,
        large,
        colours: colours(region(set, "proms")?),
        speed: 100,
    };
    Shell::boxed(set, config, PORTS, &TAGS, board)
}

impl Marine {
    /// The places of a sprite's bytes and whether it is one of 32x32 dots.
    fn sprite(&self, c: &mut Canvas, at: usize, large: bool, turned: (bool, bool)) {
        let m = &self.main;
        let codes: &[u8] = if self.kind == Kind::Hoccer { &m.sprites } else { &m.codes[..] };
        let code = codes[at];
        let (mut x, y) = (i32::from(codes[at + 0x20]), i32::from(m.looks[at]));
        let bank = (u16::from(m.bank[0]) | u16::from(m.bank[1]) << 1) << 4;
        let bank = if self.kind == Kind::Hoccer { 0 } else { bank };
        let size = if large { 32 } else { 16 };
        let mut turn = (code & 2 != 0, (code & 1 == 0) != !turned.1);
        match self.kind {
            Kind::Springer | Kind::Wanted => {
                x = 240 - x - if large { 16 } else { 0 } - i32::from(!turned.0);
                turn.0 = !turn.0;
            }
            Kind::Hoccer if turned.0 => {
                x = 240 - x;
                turn.0 = !turn.0;
            }
            Kind::Hoccer => {}
            Kind::MarineBoy => x += i32::from(turned.0),
        }
        let dots: &[u8] = if large {
            &self.large[usize::from(code >> 4 | (code & 0xC) << 2)]
        } else {
            &self.small[usize::from(code >> 2)]
        };
        let pens = (u16::from(m.looks[at + 0x20] & 15) | bank) << 2;
        let p = Piece { dots, width: size as usize, pens, turned: turn };
        c.sprite(&p, (x, if turned.1 { y } else { 256 - size - y }), |dot| dot == 0);
    }

    fn draw(&self, screen: &mut Screen<'_>) {
        let m = &self.main;
        let springer = self.kind == Kind::Springer;
        let turned = (m.latches[2] != springer, m.latches[1] != springer);
        let bank = (u16::from(m.bank[0]) | u16::from(m.bank[1]) << 1) << 4;
        let columns = if self.kind == Kind::MarineBoy { 24 } else { 0 };
        let mut c = Canvas::new(0);
        for at in 0..0x400 {
            let (code, look) = (m.codes[at], m.looks[at]);
            let code = usize::from(code) | usize::from(look & 0xC0) << 2;
            let p = Piece {
                dots: &self.characters[code % self.characters.len()],
                width: 8,
                pens: (u16::from(look & 15) | bank) << 2,
                turned: (look & 0x20 != 0, look & 0x10 != 0),
            };
            let x = at % 32;
            let scroll = if x < columns { i32::from(m.scroll) } else { 0 };
            c.tile(&p, (x as i32 * 8, (at / 32) as i32 * 8 - scroll), turned, |_| false);
        }
        if self.kind == Kind::Hoccer {
            (0x18..0x20).rev().for_each(|at| self.sprite(&mut c, at, false, turned));
        } else {
            for n in (0..16).rev().filter(|&n| n != 0 && n != 2) {
                let at = match self.kind {
                    Kind::MarineBoy if n < 8 => 0x18 + n,
                    Kind::MarineBoy => 0x3D0 + n,
                    _ => 0x10 + n,
                };
                self.sprite(&mut c, at, n < 4, turned);
            }
        }
        c.show(screen, 0, 16, 224, &self.colours);
    }
}

impl Board for Marine {
    fn summary(&self) -> String {
        let chips = if self.kind == Kind::Wanted { "2x AY-3-8912" } else { "AY-3-8910" };
        format!("Orca Marine Boy (Z80 at 3 MHz, {chips})")
    }

    fn rate(&self) -> (u64, u64) {
        (60, 1)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        let m = &mut self.main;
        m.ports.copy_from_slice(ports);
        if n > 0 && m.latches[0] {
            m.edge |= !m.line && !m.maskable;
            m.line = true;
        }
        let end = (n + 1) * (CLOCK / 60);
        run_z80("maincpu", &mut self.cpu, m, end, self.speed);
        m.ays.iter_mut().for_each(|ay| ay.run_to(end / 2));
        if let Some(mut s) = screen {
            self.draw(&mut s);
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        let gain = if self.kind == Kind::Wanted { 92 } else { 183 };
        self.main.ays.iter_mut().for_each(|ay| ay.mix(mixer, gain));
    }

    fn reset(&mut self) {
        let m = &mut self.main;
        self.cpu.reset();
        (m.latches, m.line, m.edge, m.scroll, m.bank) = ([false; 8], false, false, 0, [false; 2]);
        m.ays.iter_mut().for_each(Ay::reset);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MARB", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, m.ram, m.codes, m.looks, m.sprites, m.ports, m.scroll, m.bank);
            state_all!(io, m.latches, m.line, m.edge);
            m.ays.iter_mut().for_each(|ay| ay.state(io));
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }
}
