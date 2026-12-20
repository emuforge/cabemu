//! Orca's Vastar.
//!
//! Port of MAME 0.289's `src/mame/orca/vastar.cpp` and `vastar_viddev.cpp` by Allard van der Bas
//! (BSD-3-Clause). Two Z80s at 3 MHz share a RAM: one draws, the other reads the controls and plays.
//! Three layers of characters, two of which scroll in columns, and sixteen sprites.

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::{DSW1, DSW2, P1, P2, PORTS, SYSTEM, TAGS};
use crate::frame::line_end;
use crate::kit::canvas::{Canvas, Piece};
use crate::kit::chips::Ay;
use crate::kit::gfx::{decode, dots, lines};
use crate::kit::{Board, Rgba, Screen, Shell, region, region_in, run_z80};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "vastar", family_name: "Orca Vastar", create };

const CLOCK: u64 = 3_072_000;
/// Interrupts a second of the second processor.
const TICKS: u64 = 242;

/// What both processors reach, and what the second one has for itself.
struct Second {
    rom: Box<[u8; 0x10000]>,
    shared: Box<[u8; 0x800]>,
    ports: [u8; 10],
    irq: bool,
    ticks: u64,
    ay: Ay,
}

impl Second {
    fn tick(&self) -> u64 {
        (self.ticks * CLOCK).div_ceil(TICKS)
    }
}

impl Bus for Second {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match a {
            0..0x2000 => self.rom[a],
            0x4000..0x4800 => self.shared[a & 0x7FF],
            0x8000 => self.ports[P2],
            0x8040 => self.ports[P1],
            0x8080 => self.ports[SYSTEM],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if let 0x4000..0x4800 = address {
            self.shared[usize::from(address & 0x7FF)] = value;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match (port & 15, self.ay.latched()) {
            (2, 14) => self.ports[DSW1],
            (2, 15) => self.ports[DSW2],
            (2, _) => self.ay.read(),
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port & 15 {
            0 => self.ay.address(value),
            1 => self.ay.write(value, at / 2),
            _ => {}
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        while self.tick() <= at {
            self.ticks += 1;
            self.irq = true;
        }
        self.irq
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        self.tick()
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq = false;
        0xFF
    }
}

struct Main {
    rom: Box<[u8; 0x10000]>,
    /// The two layers behind, and the one in front with the sprites and the scrolling.
    back: Box<[u8; 0x2000]>,
    front: Box<[u8; 0xC00]>,
    order: u8,
    latches: [bool; 8],
    nmi: bool,
    second_cpu: Cpu,
    second: Second,
}

impl Main {
    /// The second processor waits while its latch is low.
    fn second_to(&mut self, at: u64) {
        if self.latches[2] {
            run_z80("sub", &mut self.second_cpu, &mut self.second, at, 100);
        } else {
            self.second_cpu.set_cycles(at.max(self.second_cpu.cycles()));
            self.second.int(at);
            self.second.irq = false;
        }
    }
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match a {
            0..0x8000 => self.rom[a],
            0x8000..0xC000 => self.back[a & 0x1FFF],
            0xC400..0xD000 => self.front[a - 0xC400],
            0xF000..0xF800 => {
                self.second_to(at);
                self.second.shared[a & 0x7FF]
            }
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match a {
            0x8000..0xC000 => self.back[a & 0x1FFF] = value,
            0xC000 => self.order = value,
            0xC400..0xD000 => self.front[a - 0xC400] = value,
            0xF000..0xF800 => {
                self.second_to(at);
                self.second.shared[a & 0x7FF] = value;
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        let n = usize::from(port & 15);
        if n < 8 {
            self.second_to(at);
            let on = value & 1 != 0;
            if n == 2 && on && !self.latches[2] {
                self.second_cpu.reset();
            }
            self.latches[n] = on;
        }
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

struct Vastar {
    cpu: Cpu,
    main: Main,
    /// The characters in front, and of the two layers behind.
    characters: [Vec<[u8; 64]>; 3],
    small: Vec<[u8; 256]>,
    tall: Vec<[u8; 512]>,
    colours: Vec<Rgba>,
    speed: u64,
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let sprites = region(set, "sprites")?;
    let wide = dots(&[0, 8, 16, 24], 4);
    let characters = |name: &str| -> Result<Vec<[u8; 64]>, String> {
        Ok(decode(region(set, name)?, 512, &[0, 4], &dots(&[0, 8], 4), &lines(&[0], 8), 128))
    };
    let proms = region(set, "vasvid:proms")?;
    let board = Vastar {
        cpu: crate::z80::power_on(),
        main: Main {
            rom: region_in(set, "maincpu")?,
            back: Box::new([0; 0x2000]),
            front: Box::new([0; 0xC00]),
            order: 0,
            latches: [false; 8],
            nmi: false,
            second_cpu: crate::z80::power_on(),
            second: Second {
                rom: region_in(set, "sub")?,
                shared: Box::new([0; 0x800]),
                ports: [0; 10],
                irq: false,
                ticks: 1,
                ay: Ay::ay38910(),
            },
        },
        characters: [characters("fgtiles")?, characters("bgtiles1")?, characters("bgtiles0")?],
        small: decode(sprites, 256, &[0, 4], &wide, &lines(&[0, 32], 8), 512),
        tall: decode(sprites, 128, &[0, 4], &wide, &lines(&[0, 32, 64, 96], 8), 1024),
        colours: (0..256)
            .map(|i| {
                let [r, g, b] = [0, 0x100, 0x200].map(|p| (proms[p + i] & 15) * 17);
                [r, g, b, 255]
            })
            .collect(),
        speed: 100,
    };
    Shell::boxed(set, config, PORTS, &TAGS, board)
}

impl Vastar {
    /// Draws the layer in front (0) or one behind.
    fn layer(&self, c: &mut Canvas, n: usize, opaque: bool) {
        let m = &self.main;
        let flip = m.latches[1];
        for at in 0..0x400 {
            let (code, more, look, scroll) = match n {
                0 => (m.front[0x800 + at], m.front[0x400 + at], m.front[at], 0),
                _ => {
                    // The first layer is at 0x9000, the second at 0x8000.
                    let b = &m.back[(2 - n) * 0x1000..];
                    let scroll = m.front[0x3C0 + (n - 1) * 0x20 + at % 32];
                    (b[0x800 + at], b[at], b[0xC00 + at], i32::from(scroll))
                }
            };
            let p = Piece {
                dots: &self.characters[n][usize::from(code) | usize::from(more & 1) << 8],
                width: 8,
                pens: u16::from(look & 0x3F) << 2,
                turned: (more & 8 != 0, more & 4 != 0),
            };
            let place = ((at % 32) as i32 * 8, (at / 32) as i32 * 8 - scroll);
            c.tile(&p, place, (flip, flip), |dot| dot == 0 && !opaque);
        }
    }

    fn sprites(&self, c: &mut Canvas) {
        let m = &self.main;
        let flip = m.latches[1];
        for (base, bank) in [(0x30, 0x80), (0x10, 0)] {
            for at in (base..base + 16).step_by(2) {
                let [y, look] = [m.front[at], m.front[at + 1]];
                let more = m.front[0x400 + at];
                let [code, x] = [m.front[0x800 + at], m.front[0x800 + at + 1]];
                let number = usize::from(code >> 2) + (usize::from(more & 1) << 6) + bank;
                let tall = more & 8 != 0;
                let dots: &[u8] = if tall { &self.tall[number / 2] } else { &self.small[number] };
                let p = Piece {
                    dots,
                    width: 16,
                    pens: u16::from(look & 0x3F) << 2,
                    turned: ((code & 2 != 0) != flip, (code & 1 != 0) != flip),
                };
                let y = match (flip, tall) {
                    (true, _) => i32::from(y),
                    (_, true) => 224 - i32::from(y),
                    _ => 240 - i32::from(y),
                };
                for x in [i32::from(x), i32::from(x) - 256] {
                    c.sprite(&p, (x, y), |dot| dot == 0);
                    if tall {
                        c.sprite(&p, (x, y + 256), |dot| dot == 0);
                    }
                }
            }
        }
    }

    fn draw(&self, screen: &mut Screen<'_>) {
        let mut c = Canvas::new(0);
        let c = &mut c;
        match self.main.order {
            1 => {
                self.layer(c, 1, true);
                self.layer(c, 2, false);
                self.sprites(c);
                self.layer(c, 0, false);
            }
            3 => {
                self.layer(c, 1, true);
                self.layer(c, 2, false);
                self.layer(c, 0, false);
                self.sprites(c);
            }
            4 => {
                self.layer(c, 0, true);
                self.sprites(c);
                self.layer(c, 1, false);
                self.layer(c, 2, false);
            }
            n => {
                self.layer(c, 1, true);
                self.sprites(c);
                if n == 2 {
                    self.layer(c, 1, false);
                }
                self.layer(c, 2, false);
                self.layer(c, 0, false);
            }
        }
        c.show(screen, 0, 16, 224, &self.colours);
    }
}

impl Board for Vastar {
    fn summary(&self) -> String {
        "Orca Vastar (2x Z80 at 3 MHz, AY-3-8910)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (6_058, 100)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        let m = &mut self.main;
        m.second.ports.copy_from_slice(ports);
        m.nmi |= n > 0 && m.latches[0];
        let end = line_end(n + 1, CLOCK, 6_058, 100) + 1;
        run_z80("maincpu", &mut self.cpu, m, end, self.speed);
        m.second_to(end);
        m.second.ay.run_to(end / 2);
        if let Some(mut s) = screen {
            self.draw(&mut s);
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.second.ay.mix(mixer, 183);
    }

    fn reset(&mut self) {
        let m = &mut self.main;
        self.cpu.reset();
        m.second_cpu.reset();
        (m.latches, m.nmi, m.second.irq) = ([false; 8], false, false);
        m.second.ay.reset();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"VAST", 1, |io, _| {
            let m = &mut self.main;
            let s = &mut m.second;
            state_all!(io, self.cpu, m.back, m.front, m.order, m.latches, m.nmi, m.second_cpu);
            state_all!(io, s.shared, s.ports, s.irq, s.ticks, s.ay);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.second.shared[..])
    }
}
