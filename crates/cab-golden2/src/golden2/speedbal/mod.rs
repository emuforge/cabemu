//! Tecfri's Speed Ball.
//!
//! Port of MAME 0.289's `src/mame/tecfri/speedbal.cpp` by Joseba Epalza and Andreas Naive
//! (BSD-3-Clause). Two Z80s at 4 MHz share a RAM; a background of 16x16 tiles and characters, whose
//! parts of one colour cover the sprites, and a YM3812.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};
pub use roms::ROM_SETS;

use crate::frame::line_end;
use crate::kit::canvas::{Canvas, Piece};
use crate::kit::gfx::{decode, lines};
use crate::kit::{Board, Screen, Shell, region, region_in, run_z80};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ControlHint, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "speedbal", family_name: "Tecfri Speed Ball", create };

const CLOCK: u64 = 4_000_000;
/// The music's interrupts a second, and the clocks of one of its samples.
const TICKS: u64 = 500;
const SAMPLE: u64 = 72;

struct Second {
    rom: Box<[u8; 0x8000]>,
    ram: Box<[u8; 0x400]>,
    shared: Box<[u8; 0x400]>,
    irq: bool,
    ticks: u64,
    opl: Opl,
    made: u64,
    out: Stream,
}

impl Second {
    fn sound_to(&mut self, at: u64) {
        while (self.made + 1) * SAMPLE <= at {
            self.made += 1;
            self.out.push([self.opl.step_sample_stereo().0]);
        }
    }
}

impl Bus for Second {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match a {
            0..0x8000 => self.rom[a],
            0xD800..0xDC00 => self.ram[a & 0x3FF],
            0xDC00..0xE000 => self.shared[a & 0x3FF],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        match a {
            0xD800..0xDC00 => self.ram[a & 0x3FF] = value,
            0xDC00..0xE000 => self.shared[a & 0x3FF] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        if port & 0xFE == 0 {
            self.sound_to(at);
            return self.opl.read_status();
        }
        0
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        // The others light the cabinet's digits.
        if port & 0xFE == 0 {
            self.sound_to(at);
            self.opl.write_port(port as u8 & 1, value);
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        while self.ticks * (CLOCK / TICKS) <= at {
            self.ticks += 1;
            self.irq = true;
        }
        self.irq
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        self.ticks * (CLOCK / TICKS)
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq = false;
        0xFF
    }
}

struct Main {
    rom: Box<[u8; 0x10000]>,
    back: Box<[u8; 0x200]>,
    front: Box<[u8; 0x800]>,
    /// The colours, with RAM behind them and the sprites at the end.
    ram: Box<[u8; 0x1000]>,
    ports: [u8; 4],
    turned: bool,
    irq: bool,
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
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match a {
            0..0xDC00 => self.rom[a],
            0xDC00..0xE000 => {
                self.second_to(at);
                self.second.shared[a & 0x3FF]
            }
            0xE000..0xE200 => self.back[a & 0x1FF],
            0xE800..0xF000 => self.front[a & 0x7FF],
            0xF000.. => self.ram[a & 0xFFF],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match a {
            0xDC00..0xE000 => {
                self.second_to(at);
                self.second.shared[a & 0x3FF] = value;
            }
            0xE000..0xE200 => self.back[a & 0x1FF] = value,
            0xE800..0xF000 => self.front[a & 0x7FF] = value,
            0xF000.. => self.ram[a & 0xFFF] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x00 => self.ports[3],
            0x10 => self.ports[2],
            0x20 => self.ports[0],
            0x30 => self.ports[1],
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        if port & 0xFF == 0x40 {
            self.turned = value & 8 != 0;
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

struct SpeedBall {
    cpu: Cpu,
    main: Main,
    characters: Vec<[u8; 64]>,
    tiles: Vec<[u8; 256]>,
    sprites: Vec<[u8; 256]>,
    speed: u64,
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    // The sprites' ROMs are inverted, and the lines of their numbers come the other way round.
    let from = region(set, "sprites")?;
    let sprites: Vec<u8> = (0..0x200)
        .flat_map(|i: usize| {
            let j = i & 0x100 | usize::from((i as u8).reverse_bits());
            from[j * 128..][..128].iter().map(|v| !v)
        })
        .collect();
    let pairs = |bytes: [usize; 8], order: [usize; 2]| -> Vec<usize> {
        bytes.into_iter().flat_map(|b| order.map(|n| b * 8 + n)).collect()
    };
    let planes = [0, 2, 4, 6];
    let down: Vec<usize> = (0..16).map(|y| y * 64).collect();
    let characters = region(set, "chars")?;
    let half = characters.len() * 4;
    let board = SpeedBall {
        cpu: crate::z80::power_on(),
        main: Main {
            rom: region_in(set, "maincpu")?,
            back: Box::new([0; 0x200]),
            front: Box::new([0; 0x800]),
            ram: Box::new([0; 0x1000]),
            ports: [0; 4],
            turned: false,
            irq: false,
            second_cpu: crate::z80::power_on(),
            second: Second {
                rom: {
                    let mut rom = Box::new([0; 0x8000]);
                    rom.copy_from_slice(&region(set, "audiocpu")?[..0x8000]);
                    rom
                },
                ram: Box::new([0; 0x400]),
                shared: Box::new([0; 0x400]),
                irq: false,
                ticks: 1,
                opl: Opl::ym3812(),
                made: 0,
                out: Stream::new(CLOCK / SAMPLE, DEFAULT_SAMPLE_RATE),
            },
        },
        characters: decode(
            characters,
            1024,
            &[half + 4, half, 4, 0],
            &[11, 10, 9, 8, 3, 2, 1, 0],
            &lines(&[0, 2, 4, 6, 8, 10, 12, 14], 1),
            128,
        ),
        tiles: decode(
            region(set, "bgtiles")?,
            1024,
            &planes,
            &pairs([0, 7, 6, 5, 4, 3, 2, 1], [0, 1]),
            &down,
            1024,
        ),
        sprites: decode(
            &sprites,
            512,
            &planes,
            &pairs([7, 6, 5, 4, 3, 2, 1, 0], [1, 0]),
            &down,
            1024,
        ),
        speed: 100,
    };
    let tags = ["P1", "P2", "DSW1", "DSW2"];
    Shell::boxed(set, config, include_str!("ports.tsv"), &tags, board)
}

impl SpeedBall {
    /// Both layers behind the sprites, or their parts over them.
    fn layers(&self, c: &mut Canvas, over: bool) {
        let m = &self.main;
        let turned = (m.turned, m.turned);
        for at in 0..0x100 {
            let [code, look] = [m.back[at * 2], m.back[at * 2 + 1]];
            if over && look & 15 != 8 {
                continue;
            }
            let p = Piece {
                dots: &self.tiles[usize::from(code) | usize::from(look & 0x30) << 4],
                width: 16,
                pens: 0x200 | u16::from(look & 15) << 4,
                turned: (false, false),
            };
            let place = ((15 - at / 16) as i32 * 16, (at % 16) as i32 * 16);
            c.tile(&p, place, turned, |dot| over && dot != 3 && dot < 8);
        }
        for at in 0..0x400 {
            let [code, look] = [m.front[at * 2], m.front[at * 2 + 1]];
            if over && look & 15 != 9 {
                continue;
            }
            let p = Piece {
                dots: &self.characters[usize::from(code) | usize::from(look & 0x30) << 4],
                width: 8,
                pens: 0x100 | u16::from(look & 15) << 4,
                turned: (false, false),
            };
            let place = ((31 - at / 32) as i32 * 8, (at % 32) as i32 * 8);
            c.tile(&p, place, turned, |dot| dot == 0);
        }
    }

    fn draw(&self, screen: &mut Screen<'_>) {
        let m = &self.main;
        let mut c = Canvas::new(0);
        self.layers(&mut c, false);
        for s in m.ram[0xF00..].as_chunks::<4>().0 {
            let [y, code, look, x] = *s;
            if look & 0x80 == 0 {
                continue;
            }
            let p = Piece {
                dots: &self.sprites[usize::from(code) | usize::from(look & 0x40) << 2],
                width: 16,
                pens: u16::from(look & 15) << 4,
                turned: (m.turned, m.turned),
            };
            let (x, y) = (243 - i32::from(x), 239 - i32::from(y));
            let at = if m.turned { (246 - x, 238 - y) } else { (x, y) };
            c.sprite(&p, at, |dot| dot == 0);
        }
        self.layers(&mut c, true);
        c.show_with(screen, 0, 16, 224, |pen| {
            let [rg, b] = [0, 1].map(|n| m.ram[usize::from(pen) * 2 + n]);
            [(rg >> 4) * 17, (rg & 15) * 17, (b >> 4) * 17, 255]
        });
    }
}

impl Board for SpeedBall {
    fn summary(&self) -> String {
        "Tecfri Speed Ball (2x Z80 at 4 MHz, YM3812)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (564, 10)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        let m = &mut self.main;
        m.ports.copy_from_slice(ports);
        m.irq |= n > 0;
        let end = line_end(n + 1, CLOCK, 564, 10) + 1;
        run_z80("maincpu", &mut self.cpu, m, end, self.speed);
        m.second_to(end);
        m.second.sound_to(end);
        if let Some(mut s) = screen {
            self.draw(&mut s);
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        mixer.mix_stream(&mut self.main.second.out, 65_536);
    }

    fn reset(&mut self) {
        let m = &mut self.main;
        self.cpu.reset();
        m.second_cpu.reset();
        (m.irq, m.second.irq) = (false, false);
        m.second.opl.reset();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SPBL", 1, |io, _| {
            let m = &mut self.main;
            let s = &mut m.second;
            state_all!(io, self.cpu, m.back, m.front, m.ram, m.ports, m.turned, m.irq);
            state_all!(io, m.second_cpu, s.ram, s.shared, s.irq, s.ticks, s.opl, s.made, s.out);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.second.shared[..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![("A, B, X, Y", "the flippers")]
    }
}
