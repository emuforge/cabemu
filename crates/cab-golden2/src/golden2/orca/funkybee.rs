//! Orca's Funky Bee.
//!
//! Port of MAME 0.289's `src/mame/orca/funkybee.cpp` by Zsolt Vasvari (BSD-3-Clause). A Z80 at 3 MHz,
//! 32x28 characters that scroll, sixteen sprites of 8x32 dots, and two columns of characters that go
//! their own ways.

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::{DSW, IN0, IN1, IN2, PORTS, TAGS};
use crate::kit::canvas::{Canvas, Piece};
use crate::kit::chips::Ay;
use crate::kit::gfx::{BLUE, decode, dots, lines, rgb332};
use crate::kit::{Board, Rgba, Screen, Shell, region, region_in, run_z80};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "funkybee", family_name: "Orca Funky Bee", create };

const CLOCK: u64 = 3_072_000;
const FRAME: u64 = CLOCK / 60;
const AY: u64 = 1_500_000;

struct Main {
    rom: Box<[u8; 0x10000]>,
    ram: Box<[u8; 0x800]>,
    codes: Box<[u8; 0x2000]>,
    looks: Box<[u8; 0x2000]>,
    ports: [u8; 10],
    scroll: u8,
    latches: [bool; 8],
    irq: bool,
    ay: Ay,
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match a {
            0..0x5000 => self.rom[a],
            0x8000..0x8800 => self.ram[a & 0x7FF],
            0xA000..0xC000 => self.codes[a & 0x1FFF],
            0xC000..0xE000 => self.looks[a & 0x1FFF],
            0xF800 => self.ports[IN0],
            0xF801 => self.ports[IN1],
            0xF802 => self.ports[IN2],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        match a {
            0x8000..0x8800 => self.ram[a & 0x7FF] = value,
            0xA000..0xC000 => self.codes[a & 0x1FFF] = value,
            0xC000..0xE000 => self.looks[a & 0x1FFF] = value,
            0xE000 => self.scroll = value,
            0xE800..0xE808 => self.latches[a & 7] = value & 1 != 0,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            2 if self.ay.latched() == 14 => self.ports[DSW],
            2 => self.ay.read(),
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port & 0xFF {
            0 => self.ay.address(value),
            1 => self.ay.write(value, at * AY / CLOCK),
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

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq = false;
        0xFF
    }
}

struct FunkyBee {
    cpu: Cpu,
    main: Main,
    characters: [Vec<[u8; 64]>; 2],
    sprites: [Vec<[u8; 256]>; 2],
    colours: Vec<Rgba>,
    speed: u64,
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let banks = [region(set, "gfxbank1")?, region(set, "gfxbank2")?];
    let across = dots(&[0, 8], 4);
    let board = FunkyBee {
        cpu: crate::z80::power_on(),
        main: Main {
            rom: region_in(set, "maincpu")?,
            ram: Box::new([0; 0x800]),
            codes: Box::new([0; 0x2000]),
            looks: Box::new([0; 0x2000]),
            ports: [0; 10],
            scroll: 0,
            latches: [false; 8],
            irq: false,
            ay: Ay::ay38910(),
        },
        characters: banks.map(|b| decode(b, 512, &[0, 4], &across, &lines(&[0], 8), 128)),
        sprites: banks.map(|b| decode(b, 128, &[0, 4], &across, &lines(&[0, 16, 32, 48], 8), 512)),
        colours: region(set, "proms")?.iter().map(|&v| rgb332(v, BLUE[0])).collect(),
        speed: 100,
    };
    Shell::boxed(set, config, PORTS, &TAGS, board)
}

impl FunkyBee {
    fn draw(&self, screen: &mut Screen<'_>) {
        let m = &self.main;
        let (flip, bank) = (m.latches[0], usize::from(m.latches[5]));
        let characters = &self.characters[bank];
        let mut c = Canvas::new(0);
        for y in 0..32 {
            for x in 0..32 {
                let at = y * 256 + x;
                let look = m.looks[at];
                let p = Piece {
                    dots: &characters[usize::from(m.codes[at]) | usize::from(look & 0x80) << 1],
                    width: 8,
                    pens: u16::from(look & 3) << 2,
                    turned: (false, false),
                };
                let at = (x as i32 * 8 - i32::from(m.scroll), y as i32 * 8);
                c.tile(&p, at, (flip, flip), |_| false);
            }
        }
        for at in (0x1E00..0x1E10).rev() {
            let look = m.codes[at];
            let p = Piece {
                dots: &self.sprites[bank][usize::from(look >> 2 | (look & 2) << 5)],
                width: 8,
                pens: 16 | u16::from(m.looks[at + 0x10] & 3) << 2,
                turned: (flip, look & 1 != 0),
            };
            let y = 224 - i32::from(m.looks[at]) + if flip { 32 } else { 0 };
            c.sprite(&p, (i32::from(m.codes[at + 0x10]), y), |dot| dot == 0);
        }
        for n in (0..32).rev() {
            for column in 0..2 {
                let p = Piece {
                    dots: &characters[usize::from(m.codes[0x1C00 + column * 0x100 + n])],
                    width: 8,
                    pens: u16::from(m.looks[0x1F10 + column] & 3) << 2,
                    turned: (flip, flip),
                };
                let x = m.codes[if flip { 0x1F1F - column } else { 0x1F10 + column }];
                let y = n as i32 * 8;
                let at = (i32::from(x), if flip { 248 - y } else { y });
                c.sprite(&p, at, |dot| dot == 0);
            }
        }
        c.show(screen, 12, 0, 224, &self.colours);
    }
}

impl Board for FunkyBee {
    fn summary(&self) -> String {
        "Orca Funky Bee (Z80 at 3 MHz, AY-3-8912)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (60, 1)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        let m = &mut self.main;
        m.ports.copy_from_slice(ports);
        m.irq |= n > 0;
        let end = (n + 1) * FRAME;
        run_z80("maincpu", &mut self.cpu, m, end, self.speed);
        m.ay.run_to(end * AY / CLOCK);
        if let Some(mut s) = screen {
            self.draw(&mut s);
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.ay.mix(mixer, 183);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        (self.main.latches, self.main.irq) = ([false; 8], false);
        self.main.ay.reset();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"FBEE", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, m.ram, m.codes, m.looks, m.ports, m.scroll, m.latches, m.irq);
            m.ay.state(io);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }
}
