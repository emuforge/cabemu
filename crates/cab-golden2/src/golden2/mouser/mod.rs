//! UPL's Mouser.
//!
//! Port of MAME 0.289's `src/mame/upl/mouser.cpp` by Frank Palazzolo (BSD-3-Clause). A Z80 at 4 MHz
//! whose opcodes go through a PROM, 32x28 characters in columns that scroll, sixteen sprites, and a
//! second Z80 with two AY-3-8910s.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};
pub use roms::ROM_SETS;

use crate::kit::canvas::{Canvas, Piece};
use crate::kit::chips::Ay;
use crate::kit::gfx::{BLUE, decode, dots, lines, rgb332};
use crate::kit::{Board, Rgba, Screen, Shell, region, region_in, run_z80};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "mouser", family_name: "UPL Mouser", create };

const CLOCK: u64 = 4_000_000;
/// The music's interrupts a second.
const TICKS: u64 = 240;

struct Second {
    rom: Box<[u8; 0x1000]>,
    ram: Box<[u8; 0x400]>,
    command: u8,
    waits: bool,
    /// The game lets interrupts in, and the line of the music's one.
    on: bool,
    line: bool,
    ticks: u64,
    ays: [Ay; 2],
}

impl Second {
    fn tick(&self) -> u64 {
        (self.ticks * CLOCK).div_ceil(TICKS)
    }
}

impl Bus for Second {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0..0x1000 => self.rom[usize::from(address)],
            0x2000..0x2400 => self.ram[usize::from(address & 0x3FF)],
            0x3000 => {
                self.waits = false;
                self.command
            }
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x2000..0x2400 => self.ram[usize::from(address & 0x3FF)] = value,
            0x4000 => self.line = false,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        let ay = &mut self.ays[usize::from(port >> 7 & 1)];
        match port & 0x7F {
            0 => ay.write(value, at / 2),
            1 => ay.address(value),
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.waits
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }

    fn nmi(&mut self, at: u64) -> bool {
        let mut falls = false;
        while self.tick() <= at {
            self.ticks += 1;
            if self.on && !self.line {
                (self.line, falls) = (true, true);
            }
        }
        falls
    }

    fn next_nmi(&mut self, _at: u64) -> u64 {
        self.tick()
    }
}

struct Main {
    rom: Box<[u8; 0x6000]>,
    opcodes: Box<[u8; 0x6000]>,
    ram: Box<[u8; 0xC00]>,
    codes: Box<[u8; 0x400]>,
    /// The columns' places and the sprites.
    objects: Box<[u8; 0x400]>,
    looks: Box<[u8; 0x400]>,
    ports: [u8; 4],
    latches: [bool; 8],
    line: bool,
    nmi: bool,
    second_cpu: Cpu,
    second: Second,
}

impl Main {
    fn second_to(&mut self, at: u64) {
        run_z80("audiocpu", &mut self.second_cpu, &mut self.second, at, 100);
    }
}

impl Bus for Main {
    #[inline(always)]
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        match self.opcodes.get(usize::from(address)) {
            Some(&op) => op,
            None => self.read(address, at),
        }
    }

    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match a {
            0..0x6000 => self.rom[a],
            0x6000..0x6C00 => self.ram[a - 0x6000],
            0x9000..0x9400 => self.codes[a & 0x3FF],
            0x9800..0x9C00 => self.objects[a & 0x3FF],
            0x9C00..0xA000 => self.looks[a & 0x3FF],
            0xA000 => self.ports[0],
            0xA800 => self.ports[2],
            0xB000 => self.ports[3],
            0xB800 => self.ports[1],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match a {
            0x6000..0x6C00 => self.ram[a - 0x6000] = value,
            0x9000..0x9400 => self.codes[a & 0x3FF] = value,
            0x9800..0x9C00 => self.objects[a & 0x3FF] = value,
            0x9C00..0xA000 => self.looks[a & 0x3FF] = value,
            0xA000..0xA008 => {
                self.latches[a & 7] = value & 1 != 0;
                if a == 0xA000 {
                    self.second_to(at);
                    self.second.on = self.latches[0];
                    self.line &= self.latches[0];
                }
            }
            0xB800 => {
                self.second_to(at);
                (self.second.command, self.second.waits) = (value, true);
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
        false
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }

    fn nmi(&mut self, _at: u64) -> bool {
        std::mem::take(&mut self.nmi)
    }
}

struct Mouser {
    cpu: Cpu,
    main: Main,
    characters: Vec<[u8; 64]>,
    sprites: Vec<[u8; 256]>,
    colours: Vec<Rgba>,
    speed: u64,
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let rom: Box<[u8; 0x6000]> = region_in(set, "maincpu")?;
    let table = region(set, "user1")?;
    let mut opcodes = rom.clone();
    for op in opcodes.iter_mut() {
        let i = usize::from(*op);
        *op = table[i] << 4 | table[0x100 + i] & 15;
    }
    let gfx = region(set, "gfx")?;
    let board = Mouser {
        cpu: crate::z80::power_on(),
        main: Main {
            rom,
            opcodes,
            ram: Box::new([0; 0xC00]),
            codes: Box::new([0; 0x400]),
            objects: Box::new([0; 0x400]),
            looks: Box::new([0; 0x400]),
            ports: [0; 4],
            latches: [false; 8],
            line: false,
            nmi: false,
            second_cpu: crate::z80::power_on(),
            second: Second {
                rom: region_in(set, "audiocpu")?,
                ram: Box::new([0; 0x400]),
                command: 0,
                waits: false,
                on: false,
                line: false,
                ticks: 1,
                ays: [Ay::ay38910(), Ay::ay38910()],
            },
        },
        characters: decode(gfx, 1024, &[0x1_0000, 0], &dots(&[0], 8), &lines(&[0], 8), 64),
        // Two sets of 64.
        sprites: decode(
            &gfx[0x1000..],
            128,
            &[0x1_0000, 0],
            &dots(&[0, 8], 8),
            &lines(&[0, 16], 8),
            256,
        ),
        colours: region(set, "proms")?.iter().map(|&v| rgb332(v, BLUE[1])).collect(),
        speed: 100,
    };
    let tags = ["P1", "P2", "SYSTEM", "DSW"];
    Shell::boxed(set, config, include_str!("ports.tsv"), &tags, board)
}

impl Mouser {
    fn draw(&self, screen: &mut Screen<'_>) {
        let m = &self.main;
        // The latches are low while the picture is turned.
        let turned = (!m.latches[1], !m.latches[2]);
        let mut c = Canvas::new(0);
        for at in (0..0x400).rev() {
            let (x, y, scroll) = (at % 32, at / 32, usize::from(m.objects[at % 32]));
            let look = usize::from(m.looks[x + (256 + y * 8 - scroll) % 256 / 8 * 32]);
            let code = usize::from(m.codes[at]) | (look >> 5) << 8 | (look >> 4 & 1) << 9;
            let p = Piece {
                dots: &self.characters[code % 0x400],
                width: 8,
                pens: (look as u16 & 15) << 2,
                turned,
            };
            let x = if turned.0 { 31 - x } else { x };
            let y = if turned.1 { 31 - y } else { y };
            c.sprite(&p, (x as i32 * 8, ((256 + y * 8 - scroll) % 256) as i32), |_| false);
        }
        for s in m.objects[0x84..0xA0]
            .as_chunks::<4>()
            .0
            .iter()
            .chain(m.objects[0xC4..0xE4].as_chunks::<4>().0)
        {
            let [code, look, y, x] = *s;
            if look & 0x10 == 0 {
                continue;
            }
            let p = Piece {
                dots: &self.sprites[usize::from(code & 0x3F | (look & 0x20) << 1)],
                width: 16,
                pens: u16::from(look & 15) << 2,
                turned: ((code & 0x40 != 0) != turned.0, (code & 0x80 != 0) != turned.1),
            };
            let x = if turned.0 { 240 - i32::from(x) } else { i32::from(x) };
            let y = 0xEF - i32::from(y);
            c.sprite(&p, (x, if turned.1 { 238 - y } else { y }), |dot| dot == 0);
        }
        c.show(screen, 0, 16, 224, &self.colours);
    }
}

impl Board for Mouser {
    fn summary(&self) -> String {
        "UPL Mouser (2x Z80 at 4 MHz, 2x AY-3-8910)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (60, 1)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        let m = &mut self.main;
        m.ports.copy_from_slice(ports);
        if n > 0 && m.latches[0] {
            m.nmi |= !m.line;
            m.line = true;
        }
        let end = crate::frame::line_end(n + 1, CLOCK, 60, 1) + 1;
        run_z80("maincpu", &mut self.cpu, m, end, self.speed);
        m.second_to(end);
        m.second.ays.iter_mut().for_each(|ay| ay.run_to(end / 2));
        if let Some(mut s) = screen {
            self.draw(&mut s);
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.second.ays.iter_mut().for_each(|ay| ay.mix(mixer, 183));
    }

    fn reset(&mut self) {
        let m = &mut self.main;
        self.cpu.reset();
        m.second_cpu.reset();
        (m.latches, m.line, m.nmi) = ([false; 8], false, false);
        (m.second.on, m.second.line, m.second.waits) = (false, false, false);
        m.second.ays.iter_mut().for_each(Ay::reset);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MOUS", 1, |io, _| {
            let m = &mut self.main;
            let s = &mut m.second;
            state_all!(io, self.cpu, m.ram, m.codes, m.objects, m.looks, m.ports, m.latches);
            state_all!(io, m.line, m.nmi, m.second_cpu, s.ram, s.command, s.waits, s.on, s.line);
            s.ticks.state(io);
            s.ays.iter_mut().for_each(|ay| ay.state(io));
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }
}
