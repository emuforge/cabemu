//! Universal's Cheeky Mouse.
//!
//! Port of MAME 0.289's `src/mame/universal/cheekyms.cpp` by Lee Taylor and Chris Moore
//! (BSD-3-Clause). A Z80 at 2.5 MHz with characters over sprites; a band of the picture scrolls by
//! itself.

mod roms;
mod sound;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};
pub use roms::ROM_SETS;
use sound::{Line, Sound};

use crate::frame::line_end;
use crate::kit::gfx::{RGB3, decode};
use crate::kit::{BLACK, Board, Rgba, Screen, Shell, region, region_in, run_z80};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ControlHint, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "cheekyms", family_name: "Universal Cheeky Mouse", create };

const CLOCK: u64 = 2_500_000;
/// The dots' clock, the dots in a line and the lines in a frame, which starts at line 224.
const DOTS: u64 = 5_408_000;
const LINE: u64 = 352;
const LINES: u64 = 262;
const BLANK: u64 = 70;

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let prom = region(set, "proms")?;
    let columns: Vec<usize> = (0..16).collect();
    let rows = |n: usize, bits: usize| (0..n).map(|y| y * bits).collect::<Vec<_>>();
    let chars = region(set, "chars")?;
    let sprites = region(set, "sprites")?;
    let board = CheekyMouse {
        cpu: crate::z80::power_on(),
        main: Main {
            rom: region_in(set, "maincpu")?,
            ram: Box::new([0; 0x400]),
            video: Box::new([0; 0x400]),
            sprites: [0; 32],
            control: 0,
            open: 0,
            ports: [0; 3],
            irq: false,
            sound: Sound::new(),
        },
        coin: false,
        chars: decode(
            chars,
            chars.len() / 16,
            &[chars.len() * 4, 0],
            &columns[..8],
            &rows(8, 8),
            64,
        ),
        pictures: decode(
            sprites,
            sprites.len() / 64,
            &[sprites.len() * 4, 0],
            &columns,
            &rows(16, 16),
            256,
        ),
        pens: (0..0xC0)
            .map(|i| RGB3[usize::from(prom[i / 64 * 32 + i % 32] >> (i / 32 % 2 * 4) & 7)])
            .collect(),
        speed: 100,
    };
    Shell::boxed(set, config, include_str!("ports.tsv"), &["DSW", "INPUTS", "COIN"], board)
}

struct Main {
    rom: Box<[u8; 0x2000]>,
    ram: Box<[u8; 0x400]>,
    video: Box<[u8; 0x400]>,
    sprites: [u8; 32],
    /// Bit 2 lets the interrupt in, 3 to 5 scroll, 6 chooses the colours, 7 turns the picture.
    control: u8,
    /// When bit 2 rose.
    open: u64,
    ports: [u8; 3],
    irq: bool,
    sound: Sound,
}

/// The cycle where a line ends.
fn end_of(lines: u64) -> u64 {
    line_end(lines, CLOCK, DOTS, LINE)
}

impl Main {
    /// The vertical blank's edge at the end of `lines`.
    fn ask(&mut self, lines: u64) {
        self.irq |= self.control & 4 != 0 && self.open <= end_of(lines);
    }
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match a {
            0..0x2000 => self.rom[a],
            0x3000..0x3400 => self.ram[a & 0x3FF],
            0x3800..0x3C00 => self.video[a & 0x3FF],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        match a {
            0x3000..0x3400 => self.ram[a & 0x3FF] = value,
            0x3800..0x3C00 => self.video[a & 0x3FF] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            n @ 0..=1 => self.ports[usize::from(n)],
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        let on = |n: u8| value >> n & 1 != 0;
        match port as u8 {
            n @ 0x20..0x40 => self.sprites[usize::from(n & 31)] = value,
            0x40 => {
                self.sound.run_to(at, CLOCK);
                let lines = [
                    Line::Pest,
                    Line::Mouse,
                    Line::PestDies,
                    Line::MouseDies,
                    Line::Hammer,
                    Line::Cheese,
                    Line::Music,
                ];
                for (n, line) in (1..).zip(lines) {
                    self.sound.set(line, on(n));
                }
            }
            0x80 => {
                self.sound.run_to(at, CLOCK);
                self.sound.set(Line::Amplifier, on(0));
                self.sound.set(Line::Coin, on(1));
                if on(2) && self.control & 4 == 0 {
                    self.open = at;
                }
                self.control = value;
                self.irq &= on(2);
            }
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
}

struct CheekyMouse {
    cpu: Cpu,
    main: Main,
    coin: bool,
    chars: Vec<[u8; 64]>,
    pictures: Vec<[u8; 256]>,
    pens: Vec<Rgba>,
    speed: u64,
}

type Picture = [[Rgba; 256]; 256];

impl CheekyMouse {
    fn sprite(&self, out: &mut Picture, code: usize, colour: usize, x: usize, y: usize) {
        let pens = &self.pens[0x80 + colour * 4..][..4];
        let dots = &self.pictures[code % self.pictures.len()];
        for (line, row) in out.iter_mut().skip(y).zip(dots.as_chunks::<16>().0) {
            for (to, &p) in line.iter_mut().skip(x).zip(row) {
                if p != 0 {
                    *to = pens[usize::from(p)];
                }
            }
        }
    }

    /// The colour of the character at `x`, `y`.
    fn colour(&self, x: usize, y: usize) -> usize {
        let set = usize::from(self.main.control >> 2 & 0x10);
        match (x, y) {
            (30.., ..12) => 0x15,
            (30.., 12..20) => 0x16,
            (30.., _) => 0x14,
            (_, 4 | 27) => set | 12,
            _ => set | x >> 1,
        }
    }

    fn draw(&self, mut screen: Screen<'_>) {
        let m = &self.main;
        let flip = m.control & 0x80 != 0;
        let mut out: Box<Picture> = Box::new([[BLACK; 256]; 256]);
        for s in m.sprites.as_chunks::<4>().0.iter().filter(|s| s[3] & 8 != 0) {
            let (x, y) = (256 - usize::from(s[2]), usize::from(s[1]));
            let (code, colour) = (usize::from(!s[0] & 15) << 1, usize::from(!s[3] & 7));
            if s[0] & 0x80 != 0 {
                self.sprite(&mut out, code | usize::from(!flip), colour, x, y);
            } else {
                let across = s[0] & 2 != 0;
                let (dx, dy) = if across { (16, 0) } else { (0, 16) };
                self.sprite(&mut out, code | 0x20, colour, x, y);
                self.sprite(&mut out, code | 0x21, colour, x + dx, y + dy);
            }
        }
        let scroll = usize::from(m.control >> 3 & 7);
        let flipped = |v: usize| if flip { 255 - v } else { v };
        // The man's columns scroll.
        let man = if flip { 152..192 } else { 64..96 };
        for (y, line) in out.iter_mut().enumerate().skip(32).take(192) {
            for (x, to) in line.iter_mut().enumerate() {
                let mut from = y;
                if man.contains(&x) && y > 40 && y < 216 {
                    from += scroll;
                    if from >= 216 {
                        continue;
                    }
                }
                let (x, y) = (flipped(x), flipped(from));
                let code = usize::from(m.video[y / 8 * 32 + x / 8]);
                let p = self.chars[code][y % 8 * 8 + x % 8];
                if p != 0 {
                    *to = self.pens[self.colour(x / 8, y / 8) * 4 + usize::from(p)];
                }
            }
        }
        for y in 0..192 {
            screen.row(y).copy_from_slice(&out[y + 32]);
        }
    }

    fn run(&mut self, lines: u64) {
        let until = end_of(lines);
        run_z80("maincpu", &mut self.cpu, &mut self.main, until, self.speed);
    }
}

impl Board for CheekyMouse {
    fn summary(&self) -> String {
        "Universal Cheeky Mouse (Z80 at 2.5 MHz, analog sound)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (DOTS, LINE * LINES)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        self.main.ports.copy_from_slice(ports);
        let coin = ports[2] & 1 != 0;
        if coin && !self.coin {
            self.cpu.nmi();
        }
        self.coin = coin;
        // Both ends of the vertical blank ask for the interrupt.
        if n > 0 {
            self.main.ask(n * LINES);
        }
        self.run(n * LINES + BLANK);
        self.main.ask(n * LINES + BLANK);
        self.run((n + 1) * LINES);
        self.main.sound.run_to(self.cpu.cycles(), CLOCK);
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
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CHKY", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, self.coin, m.ram, m.video, m.sprites, m.control, m.open);
            state_all!(io, m.ports, m.irq, m.sound);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![("Left stick, D-pad", "move"), ("A", "hit")]
    }
}
