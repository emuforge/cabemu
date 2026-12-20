//! Universal's Z80 boards: Space Panic, Cosmic Alien, Magical Spot, Devil Zone and No Man's Land.
//!
//! Port of MAME 0.289's `src/mame/universal/cosmic.cpp` and `cosmic_v.cpp` by Lee Taylor, Nicola
//! Salmoria and Zsolt Vasvari (BSD-3-Clause). A Z80 with a picture of a bit a dot, whose colours a
//! PROM gives to blocks of 16x8 dots, and eight sprites of three colours. Cosmic Alien has stars
//! behind it, Devil Zone a grid, and No Man's Land trees and water, all from PROMs.

mod cues;
mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};
pub use roms::ROM_SETS;

use crate::frame::line_end;
use crate::kit::chips::Level;
use crate::kit::cues::Cues;
use crate::kit::gfx::{RGB3, decode};
use crate::kit::{BLACK, Board, Rgba, Screen, Shell, region, region_in, run_z80};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ControlHint, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "cosmic", family_name: "Universal Cosmic", create };

/// The dots' clock, and the dots in a line.
const DOTS: u64 = 5_408_000;
const LINE: u64 = 352;
/// Lines in a frame, which starts at line 224 with the blank ones.
const LINES: u64 = 262;
const FIRST: u64 = 224;

/// Which game it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Game {
    Panic,
    Alien,
    Spot,
    Zone,
    NoMans,
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let game = match set.desc.canonical_parent() {
        "panic" => Game::Panic,
        "cosmica" => Game::Alien,
        "magspot" => Game::Spot,
        "devzone" => Game::Zone,
        _ => Game::NoMans,
    };
    let later = !matches!(game, Game::Panic | Game::Alien);
    let prom = region(set, "proms")?;
    // Sixteen colours with half a blue, or half a red.
    let colours: [Rgba; 16] = std::array::from_fn(|i| {
        let mut c = RGB3[i & 7];
        match game {
            Game::Panic if i & 12 == 8 => c[2] = 0xAA,
            Game::Spot | Game::Zone if i & 9 == 8 => c[0] = 0xAA,
            _ => {}
        }
        c
    });
    let pens = (0..64)
        .map(|i| {
            let c = prom[i & 31] >> if i < 32 { 0 } else { 4 };
            let wide = matches!(game, Game::Spot | Game::Zone);
            colours[usize::from(c & if wide { 15 } else { 7 })]
        })
        .collect();
    let gfx = region(set, "gfx1")?;
    let half = gfx.len() * 4;
    let block = |n: usize, bits: usize| (0..n).map(|x| x / 8 * bits + x % 8).collect::<Vec<_>>();
    let rows = |n: usize| (0..n).map(|y| y * 8).collect::<Vec<_>>();
    let backdrop = |name: &str| set.region(name).map(<[u8]>::to_vec).unwrap_or_default();
    let board = Cosmic {
        cpu: crate::z80::power_on(),
        main: Main {
            game,
            clock: if later { 2_704_000 } else { 1_802_666 },
            rom: region_in(set, "maincpu")?,
            ram: Box::new([0; 0x2000]),
            sprites: [0; 32],
            colour: [0; 3],
            flip: false,
            behind: false,
            ports: [0; 7],
            coins: 0,
            irq: None,
            frame: 0,
            enabled: true,
            dive: 0,
            cues: Cues::new(if game == Game::Panic { &cues::PANIC } else { &cues::ALIEN }, 12),
            dac: Level::new(if later { 56 } else { 37 }),
        },
        map: region(set, "user1")?.to_vec(),
        small: decode(gfx, gfx.len() / 64, &[0, half], &block(16, 128), &rows(16), 256),
        large: decode(gfx, gfx.len() / 256, &[0, half], &block(32, 256), &rows(32), 1024),
        colours,
        pens,
        backdrop: [backdrop("user2"), backdrop("user3")],
        speed: 100,
    };
    if later {
        let tags = ["IN0", "IN1", "IN2", "IN3", "DSW", "COINS", "COIN"];
        Shell::boxed(set, config, include_str!("magspot.tsv"), &tags, board)
    } else {
        let tags = ["P1", "P2", "DSW", "SYSTEM", "FAKE"];
        Shell::boxed(set, config, include_str!("panic.tsv"), &tags, board)
    }
}

struct Main {
    game: Game,
    clock: u64,
    rom: Box<[u8; 0x4000]>,
    ram: Box<[u8; 0x2000]>,
    sprites: [u8; 32],
    /// The bank, the half and the second bank of the colour PROM.
    colour: [u8; 3],
    flip: bool,
    /// The backdrop is on.
    behind: bool,
    ports: [u8; 7],
    /// The coin switches in the last frame.
    coins: u8,
    /// The byte that the interrupt asks for.
    irq: Option<u8>,
    frame: u64,
    /// The amplifier is on.
    enabled: bool,
    /// Which of the dives the latch chooses.
    dive: u8,
    cues: Cues,
    dac: Level,
}

impl Main {
    /// The line that the beam is in.
    fn line(&self, at: u64) -> u64 {
        let dots = u128::from(at) * u128::from(DOTS) / u128::from(self.clock);
        let lines = dots as u64 / LINE;
        (lines.saturating_sub(self.frame * LINES) + FIRST) % LINES
    }

    fn blank(&self, at: u64) -> bool {
        !(32..FIRST).contains(&self.line(at))
    }

    /// No Man's Land's joystick has a contact for each diagonal.
    fn diagonals(&self, n: usize) -> u8 {
        let (way, fire) = (self.ports[n], self.ports[3]);
        let corner = [(0x82, 0xFE), (0x0A, 0xFB), (0x28, 0xEF), (0xA0, 0xBF)];
        if fire & 0xC0 == 0 {
            return 0xFF;
        }
        corner.into_iter().find(|&(m, _)| way & m == 0).map_or(way, |(_, v)| v)
    }

    fn panic_sound(&mut self, n: u16, value: u8, at: u64) {
        let on = value != 0;
        if n == 11 {
            if !on {
                (0..9).for_each(|c| self.cues.stop(c));
            }
            self.enabled = on;
        }
        if !self.enabled {
            return;
        }
        let c = &mut self.cues;
        match n {
            0 if on => c.start(0, 0, false),
            1 | 5 if on => c.start(0, 5, false),
            2 if !on => c.stop(1),
            2 if !c.playing(1) => {
                c.stop(2);
                c.start(1, 3, false);
            }
            3 if on && !c.playing(6) => c.start(6, 9, true),
            6 if on && !c.playing(1) && !c.playing(3) => c.start(2, 2, false),
            7 if on => {
                c.stop(2);
                c.start(3, 4, false);
            }
            7 => c.stop(3),
            8 if on => c.start(0, 1, false),
            9 if on => c.start(4, 8, false),
            9 => c.stop(4),
            10 => self.dac.set(i32::from(value >> 7) * 32_767, at),
            // Two lines of the other latch.
            0x800 if on => c.start(0, 6, false),
            0x801 if on => c.start(5, 7, false),
            _ => {}
        }
    }

    fn alien_sound(&mut self, n: u16, value: u8) {
        let on = value != 0;
        if n == 11 {
            if on {
                self.cues.start(0, 0, true);
            } else {
                (0..12).for_each(|c| self.cues.stop(c));
            }
            self.enabled = on;
        }
        if !self.enabled {
            return;
        }
        let c = &mut self.cues;
        match n {
            0 if on => c.start(1, 2, false),
            2 if on && self.dive >= 2 => {
                let n = usize::from(self.dive);
                c.start(n, n + 1, false);
            }
            3..=5 => {
                let bit = 4 >> (n - 3);
                self.dive = self.dive & !bit | if on { bit } else { 0 };
            }
            6..=8 if on => c.start(usize::from(n) + 2, usize::from(n) + 3, false),
            9 if on => c.start(11, 1, true),
            9 => c.stop(11),
            _ => {}
        }
    }
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        if matches!(self.game, Game::Panic | Game::Alien) {
            return match a {
                0..0x4000 => self.rom[a],
                0x4000..0x6000 => self.ram[a & 0x1FFF],
                0x6803 if self.game == Game::Alien => (self.line(at) >> 2 & 0x3F) as u8,
                0x6800..0x6804 => self.ports[a & 3],
                _ => 0,
            };
        }
        match a {
            0..0x3000 => self.rom[a],
            0x6000..0x8000 => self.ram[a & 0x1FFF],
            0x3800..0x3808 => u8::from(self.ports[4] >> (7 - (a & 7)) & 1 == 0),
            0x5000 | 0x5001 if self.game == Game::NoMans => self.diagonals(a & 1),
            0x5003 => self.ports[3] ^ u8::from(!self.blank(at)),
            0x5000..0x5003 => self.ports[a & 3],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        if matches!(self.game, Game::Panic | Game::Alien) {
            match address {
                0x4000..0x6000 => self.ram[a & 0x1FFF] = value,
                0x6000..0x6020 => self.sprites[a & 31] = value,
                0x700C..0x700F => self.colour[a & 3] = u8::from(value != 0),
                0x700F => self.flip = value & 0x80 != 0,
                0x7000..0x700C | 0x7800..0x7802 => {
                    self.cues.run_to(at, self.clock);
                    if self.game == Game::Panic {
                        self.panic_sound(address & 0xFFF, value, at);
                    } else {
                        self.alien_sound(address & 0xFFF, value);
                    }
                }
                _ => {}
            }
            return;
        }
        let dac = if self.game == Game::NoMans { 0x480A } else { 0x4800 };
        match address {
            0x6000..0x8000 => self.ram[a & 0x1FFF] = value,
            0x4000..0x4020 => self.sprites[a & 31] = value,
            0x4807 => self.behind = value != 0,
            0x480C | 0x480D => self.colour[a & 3] = u8::from(value != 0),
            0x480F => self.flip = value & 0x80 != 0,
            _ if address == dac => self.dac.set(i32::from(value >> 7) * 32_767, at),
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
        self.irq.is_some()
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq.take().unwrap_or(0xFF)
    }
}

struct Cosmic {
    cpu: Cpu,
    main: Main,
    /// The colour of each block.
    map: Vec<u8>,
    small: Vec<[u8; 256]>,
    large: Vec<[u8; 1024]>,
    colours: [Rgba; 16],
    /// The sprites' colours, four each.
    pens: Vec<Rgba>,
    /// The PROMs behind the picture.
    backdrop: [Vec<u8>; 2],
    speed: u64,
}

type Picture = [[Rgba; 256]; 256];

impl Cosmic {
    /// The colour of the block with the dot `x`, `y`.
    fn block(&self, x: usize, y: usize) -> Rgba {
        let m = &self.main;
        let [bank, half, second] = m.colour.map(usize::from);
        let (at, mask) = match m.game {
            Game::Panic => (bank << 9 | second << 10 | x >> 4 << 5 | y >> 3, 15),
            Game::Alien => (bank << 9 | x >> 4 << 5 | y >> 3, 7),
            Game::NoMans => (bank << 9 | x >> 3 << 4 | y >> 4, 7),
            _ => (bank << 9 | x >> 3 << 4 | y >> 4, 15),
        };
        self.colours[usize::from(self.map[at] >> (half * 4) & mask)]
    }

    fn stars(&self, out: &mut Picture, frame: u64) {
        let prom = &self.backdrop[0];
        // The latch keeps its byte from one line to the next.
        let mut map = 0;
        for (y, line) in out.iter_mut().enumerate() {
            for (x, to) in line.iter_mut().enumerate() {
                let moved = if self.main.flip {
                    (x as u8).wrapping_sub(frame as u8)
                } else {
                    (x as u8).wrapping_add(frame as u8)
                };
                if moved & 31 == 0 {
                    map = prom[usize::from(moved >> 5) | y >> 1 << 3];
                }
                let (hc, hb) = (moved >> 2 & 1, x as u8 >> 5 & 1);
                let (va, vb) = (y as u8 & 1, y as u8 >> 1 & 1);
                if hc & va == 0 && vb != hb && (moved ^ map) & (hc | 0x1E) == 0x1E {
                    *to = RGB3[usize::from(map >> 7 | map >> 5 & 2 | map >> 3 & 4)];
                }
            }
        }
    }

    fn grid(&self, out: &mut Picture) {
        let [across, down] = &self.backdrop;
        let (mut at, mut count, mut data) = (0, 0u8, 0);
        let mut next = || {
            at += 1;
            across.get(at - 1).copied().unwrap_or(0)
        };
        for y in 32..224 {
            for (x, down) in down.iter().enumerate() {
                if count == 0 {
                    count = next();
                }
                count = count.wrapping_add(1);
                if count == 0 {
                    data = next();
                }
                let dots = down & data;
                for n in (0..8).filter(|n| dots >> (7 - n) & 1 == 0) {
                    put(out, self.main.flip, x * 8 + n, y, RGB3[4]);
                }
                data = 0xFF;
            }
        }
    }

    fn trees(&self, out: &mut Picture, frame: u64) {
        let prom = &self.backdrop[0];
        let flip = self.main.flip;
        let dot = |at: usize, x: usize| prom[at] >> (7 - (x & 7)) & 1 != 0;
        for y in 0..256usize {
            let water = usize::from((frame as u8).wrapping_add(y as u8));
            let wood = matches!(y >> 5, 2 | 5);
            let (from, to) = if wood { (0x40, 0x60) } else { (0xA0, 0xB0) };
            for x in from..to {
                let colour = if wood {
                    let at = x >> 3 & 3 | (y & 31) << 2 | if flip { 0x80 } else { 0 };
                    let (a, b) = (dot(at, x), dot(at | 0x400, x));
                    usize::from(a && b) | usize::from(b) << 1 | usize::from(a && !b) << 2
                } else {
                    let hd = x >> 3 & 1;
                    let at = hd | water << 1 | 0x200;
                    let (a, b) = (dot(at, x), dot(at | 0x400, x));
                    usize::from(a && b) | usize::from(a || b) << 1 | usize::from(!a) << 2 & hd << 2
                };
                if colour != 0 {
                    put(out, flip, x, y, RGB3[colour]);
                }
            }
        }
    }

    fn sprites(&self, out: &mut Picture) {
        let m = &self.main;
        let colours = if m.game == Game::Alien { 15 } else { 7 };
        for s in m.sprites.as_chunks::<4>().0.iter().rev().filter(|s| s[0] != 0) {
            let mut code = usize::from(!s[0] & 0x3F);
            if m.game == Game::Panic {
                code |= usize::from(s[3] & 8) << 3;
            }
            let pens = &self.pens[usize::from(!s[3] & colours) * 4..][..4];
            let (dots, size): (&[u8], usize) = if s[0] & 0x80 != 0 {
                (&self.small[code % self.small.len()], 16)
            } else {
                (&self.large[(code >> 2) % self.large.len()], 32)
            };
            let (left, top) = (256 - usize::from(s[2]), usize::from(s[1]));
            let turned = s[0] & 0x40 == 0;
            for (y, row) in dots.chunks_exact(size).enumerate() {
                let y = top + if turned { size - 1 - y } else { y };
                let Some(line) = out.get_mut(y) else { continue };
                for (to, &p) in line.iter_mut().skip(left).zip(row) {
                    if p != 0 {
                        *to = pens[usize::from(p)];
                    }
                }
            }
        }
    }

    fn draw(&self, mut screen: Screen<'_>, frame: u64) {
        let m = &self.main;
        let mut out: Box<Picture> = Box::new([[BLACK; 256]; 256]);
        match m.game {
            Game::Alien => self.stars(&mut out, frame),
            Game::Zone if m.behind => self.grid(&mut out),
            _ => {}
        }
        for (at, &dots) in m.ram.iter().enumerate().filter(|(_, d)| **d != 0) {
            let (x, y) = (at % 32 * 8, at / 32);
            let pen = self.block(x, y);
            for n in (0..8).filter(|n| dots >> (7 - n) & 1 != 0) {
                put(&mut out, m.flip, x + n, y, pen);
            }
        }
        self.sprites(&mut out);
        if m.game == Game::NoMans && m.behind {
            self.trees(&mut out, frame);
        }
        for y in 0..192 {
            screen.row(y).copy_from_slice(&out[y + 32]);
        }
    }

    fn run(&mut self, lines: u64) {
        let until = line_end(lines, self.main.clock, DOTS, LINE);
        run_z80("maincpu", &mut self.cpu, &mut self.main, until, self.speed);
    }

    /// The coin switches are wired to the Z80's interrupt pins, or to the sound board.
    fn coins(&mut self) {
        let m = &mut self.main;
        let now = match m.game {
            Game::Panic => !m.ports[3] >> 6 & 3,
            Game::Alien => m.ports[4] & 1,
            Game::NoMans => m.ports[6] & 1,
            _ => m.ports[5] & 3,
        };
        let pressed = now & !m.coins;
        m.coins = now;
        match m.game {
            Game::Panic if pressed != 0 && m.enabled => m.cues.start(0, 10, false),
            Game::Panic => {}
            Game::Alien | Game::NoMans if pressed != 0 => self.cpu.nmi(),
            Game::Alien | Game::NoMans => {}
            _ => {
                m.irq = (pressed & 1 != 0).then_some(0xFF);
                if pressed & 2 != 0 {
                    self.cpu.nmi();
                }
            }
        }
    }
}

fn put(out: &mut Picture, flip: bool, x: usize, y: usize, pen: Rgba) {
    if flip {
        out[255 - y][255 - x] = pen;
    } else {
        out[y][x] = pen;
    }
}

impl Board for Cosmic {
    fn summary(&self) -> String {
        match self.main.game {
            Game::Panic => "Universal Space Panic (Z80 at 1.8 MHz, analog effects)".to_owned(),
            Game::Alien => "Universal Cosmic Alien (Z80 at 1.8 MHz, analog effects)".to_owned(),
            _ => "Universal Cosmic (Z80 at 2.7 MHz, one-bit sound)".to_owned(),
        }
    }

    fn rate(&self) -> (u64, u64) {
        (DOTS, LINE * LINES)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        let start = n * LINES;
        self.main.ports[..ports.len()].copy_from_slice(ports);
        self.main.frame = n;
        self.coins();
        if self.main.game == Game::Panic {
            if n > 0 {
                self.main.irq = Some(0xD7);
            }
            self.run(start + LINES - FIRST);
            self.main.irq = Some(0xCF);
        }
        self.run(start + LINES);
        let end = self.cpu.cycles();
        self.main.cues.run_to(end, self.main.clock);
        self.main.dac.run_to(end);
        if let Some(s) = screen {
            self.draw(s, n);
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.cues.mix(mixer, 128);
        self.main.dac.mix(mixer, 128);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.main.irq = None;
        self.main.colour = [0; 3];
        self.main.behind = false;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"COSM", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, m.ram, m.sprites, m.colour, m.flip, m.behind, m.ports);
            state_all!(io, m.coins, m.irq, m.frame, m.enabled, m.dive, m.cues, m.dac);
            m.colour = m.colour.map(|c| c & 1);
            m.dive &= 7;
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        match self.main.game {
            Game::Panic => vec![
                ("Left stick, D-pad", "walk and climb"),
                ("A", "dig a hole"),
                ("B", "fill it, or hit what is in it"),
            ],
            Game::NoMans => vec![("Left stick, D-pad", "drive"), ("A", "fire")],
            _ => vec![("Left stick, D-pad", "move"), ("A", "fire")],
        }
    }
}
