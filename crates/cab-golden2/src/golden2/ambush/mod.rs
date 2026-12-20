//! Tecfri's Ambush.
//!
//! Port of MAME 0.289's `src/mame/tecfri/ambush.cpp` by Zsolt Vasvari and Dirk Best
//! (BSD-3-Clause). A Z80 at 3 MHz, 32x28 characters in columns that scroll, some of them over the
//! sprites, and two AY-3-8912s that read the controls.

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
    DriverFactory { driver_id: "ambush", family_name: "Tecfri Ambush", create };

const CLOCK: u64 = 3_072_000;
/// Cycles in a frame: 264 lines of 384 dots.
const FRAME: u64 = 192 * 264;

struct Main {
    rom: Box<[u8; 0x8000]>,
    ram: Box<[u8; 0x800]>,
    /// Scrolling at 0x80, looks at 0x100, sprites at 0x200 and characters at 0x400.
    video: Box<[u8; 0x800]>,
    ports: [u8; 3],
    /// Two bits for each address.
    latches: [u8; 8],
    irq: bool,
    ays: [Ay; 2],
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match a {
            0..0x8000 => self.rom[a],
            0x8000..0x8800 => self.ram[a & 0x7FF],
            0xC000..0xC800 => self.video[a & 0x7FF],
            0xC800 => self.ports[2],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        match a {
            0x8000..0x8800 => self.ram[a & 0x7FF] = value,
            0xC000..0xC800 => self.video[a & 0x7FF] = value,
            0xCC00..0xCC08 => self.latches[a & 7] = value & 3,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let n = usize::from(port >> 7 & 1);
        match (port & 0x7F, self.ays[n].latched()) {
            (0, 14) => self.ports[n],
            (0, _) => self.ays[n].read(),
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        let ay = &mut self.ays[usize::from(port >> 7 & 1)];
        match port & 0x7F {
            0 => ay.address(value),
            1 => ay.write(value, at / 2),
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

struct Ambush {
    cpu: Cpu,
    main: Main,
    characters: Vec<[u8; 64]>,
    sprites: Vec<[u8; 256]>,
    colours: Vec<Rgba>,
    speed: u64,
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let gfx = region(set, "gfx1")?;
    let planes = [0x1_0000, 0];
    let board = Ambush {
        cpu: crate::z80::power_on(),
        main: Main {
            rom: region_in(set, "maincpu")?,
            ram: Box::new([0; 0x800]),
            video: Box::new([0; 0x800]),
            ports: [0; 3],
            latches: [0; 8],
            irq: false,
            ays: [Ay::ay38910(), Ay::ay38910()],
        },
        characters: decode(gfx, 1024, &planes, &dots(&[0], 8), &lines(&[0], 8), 64),
        sprites: decode(gfx, 256, &planes, &dots(&[0, 8], 8), &lines(&[0, 16], 8), 256),
        colours: region(set, "colors")?.iter().map(|&v| rgb332(v, BLUE[1])).collect(),
        speed: 100,
    };
    let tags = ["buttons", "joystick", "sw1"];
    Shell::boxed(set, config, include_str!("ports.tsv"), &tags, board)
}

impl Ambush {
    fn characters(&self, c: &mut Canvas, over: bool, bank: u16, flip: bool) {
        let v = &self.main.video;
        for at in 0..0x400 {
            let x = at % 32;
            let look = v[0x100 + (at >> 2 & 0xE0 | x)];
            if over && look & 0x10 == 0 {
                continue;
            }
            let p = Piece {
                dots: &self.characters[usize::from(v[0x400 + at]) | usize::from(look & 0x60) << 3],
                width: 8,
                pens: (bank | u16::from(look & 15)) << 2,
                turned: (false, false),
            };
            let y = (at / 32) as i32 * 8 - i32::from(v[0x80 + x]) - 1;
            c.tile(&p, (x as i32 * 8, y), (flip, flip), |dot| over && dot == 0);
        }
    }

    fn draw(&self, screen: &mut Screen<'_>) {
        let m = &self.main;
        let flip = m.latches[4] & 1 != 0;
        let bank = u16::from(m.latches[5]) << 4;
        let mut c = Canvas::new(0);
        self.characters(&mut c, false, bank, flip);
        for s in m.video[0x200..0x400].as_chunks::<4>().0.iter().rev() {
            let [y, code, look, x] = *s;
            let wraps = look & 0x10 != 0;
            if y == 0 || y == 0xFF || x < 0x40 && wraps || x >= 0xC0 && !wraps {
                continue;
            }
            let number = usize::from(look & 0x60) << 1 | usize::from(code & 0x3F);
            // A small one is a character.
            let large = look & 0x80 != 0;
            let (dots, size): (&[u8], _) = if large {
                (&self.sprites[number], 240)
            } else {
                (&self.characters[number << 2], 248)
            };
            let p = Piece {
                dots,
                width: if large { 16 } else { 8 },
                pens: (bank | u16::from(look & 15)) << 2,
                turned: ((code & 0x40 != 0) != flip, (code & 0x80 != 0) != flip),
            };
            let (x, y) = (i32::from(x), i32::from(y));
            let at = if flip { (size - x, y) } else { (x, size - y) };
            c.sprite(&p, at, |dot| dot == 0);
        }
        self.characters(&mut c, true, bank, flip);
        c.show(screen, 0, 16, 224, &self.colours);
    }
}

impl Board for Ambush {
    fn summary(&self) -> String {
        "Tecfri Ambush (Z80 at 3 MHz, 2x AY-3-8912)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (CLOCK, FRAME)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        let m = &mut self.main;
        m.ports.copy_from_slice(ports);
        m.irq |= n > 0;
        let end = (n + 1) * FRAME;
        run_z80("maincpu", &mut self.cpu, m, end, self.speed);
        m.ays.iter_mut().for_each(|ay| ay.run_to(end / 2));
        if let Some(mut s) = screen {
            self.draw(&mut s);
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.ays.iter_mut().for_each(|ay| ay.mix(mixer, 121));
    }

    fn reset(&mut self) {
        self.cpu.reset();
        (self.main.irq, self.main.latches) = (false, [0; 8]);
        self.main.ays.iter_mut().for_each(Ay::reset);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"AMBU", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, m.ram, m.video, m.ports, m.latches, m.irq);
            m.ays.iter_mut().for_each(|ay| ay.state(io));
            m.latches.iter_mut().for_each(|v| *v &= 3);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }
}
