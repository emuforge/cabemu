//! Alpha Denshi's Z80 boards: Talbot, Champion Base Ball and Exciting Soccer.
//!
//! Port of MAME 0.289's `src/mame/alpha/champbas.cpp` by Ernesto Corvi, Jarek Parchanski and Nicola
//! Salmoria (BSD-3-Clause). A Z80 at 3 MHz, 32x28 characters of four or eight colours, and eight
//! sprites, or sixteen in the soccer games. All but the first base ball game have the 8201.

mod roms;
mod sound;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};
pub use roms::ROM_SETS;
use sound::Sound;

use crate::kit::alpha8201::Alpha8201;
use crate::kit::chips::Ay;
use crate::kit::gfx::decode;
use crate::kit::{Board, Rgba, Screen, Shell, region, region_in, run_z80};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ControlHint, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "champbas", family_name: "Alpha Denshi Z80", create };

/// The Z80's clock, 18.432 MHz over 6, and its cycles in one of the 8201's.
const CLOCK: u64 = 3_072_000;
const MCU: u64 = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Talbot,
    BaseBall,
    Soccer,
}

/// The game.
struct Champion {
    cpu: Cpu,
    main: Main,
    kind: Kind,
    /// Characters, sprites, and the soccer games' sprites of four bits.
    characters: Vec<[u8; 64]>,
    sprites: Vec<[u8; 256]>,
    players: Vec<[u8; 256]>,
    /// Each pen's colour of 32.
    pens: [u8; 0x200],
    colours: [Rgba; 32],
    speed: u64,
}

struct Main {
    rom: Box<[u8; 0x10000]>,
    /// From 0x7C00, the characters at 0x8000, and the work RAM at 0x8800.
    extra: Box<[u8; 0x400]>,
    video: Box<[u8; 0x800]>,
    ram: Box<[u8; 0x800]>,
    /// The places of the sprites, and of the soccer games' second ones.
    places: [[u8; 16]; 2],
    ports: [u8; 4],
    latches: [bool; 8],
    irq: bool,
    /// Frames since the program fed the watchdog; it reads bit 2.
    unfed: u8,
    soccer: bool,
    mcu: Option<Alpha8201>,
    /// The music chip, where the main processor has it.
    ay: Option<Ay>,
    sound: Option<Sound>,
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match a {
            0..0x6000 | 0x7800..0x7C00 => self.rom[a],
            0x6000..0x6400 => self.mcu.as_mut().map_or(0, |m| {
                m.run_to(at / MCU);
                m.read(u32::from(address))
            }),
            0x7C00..0x8000 if self.soccer => self.extra[a & 0x3FF],
            0x7C00..0x8000 => self.rom[a],
            0x8000..0x8800 => self.video[a & 0x7FF],
            0x8800..0x9000 => self.ram[a & 0x7FF],
            0xA000 => self.ports[0],
            0xA040 => self.ports[1],
            0xA080 | 0xA0A0 => self.ports[3] & 0x7F | self.unfed << 5 & 0x80,
            0xA0C0 => self.ports[2],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match a {
            0x6000..0x6400 => {
                if let Some(m) = &mut self.mcu {
                    m.run_to(at / MCU);
                    m.write(u32::from(address), value);
                }
            }
            0x7000..0x8000 if !self.soccer => {
                if let Some(ay) = &mut self.ay {
                    if a & 1 != 0 { ay.address(value) } else { ay.write(value, at / 2) }
                }
            }
            0x7C00..0x8000 => self.extra[a & 0x3FF] = value,
            0x8000..0x8800 => self.video[a & 0x7FF] = value,
            0x8800..0x9000 => self.ram[a & 0x7FF] = value,
            0xA000..0xA008 => {
                let on = value & 1 != 0;
                self.latches[a & 7] = on;
                match (a & 7, &mut self.mcu) {
                    (0, _) => self.irq &= on,
                    (n @ 6..=7, Some(m)) => {
                        m.run_to(at / MCU);
                        if n == 6 { m.start(on) } else { m.inside(on) }
                    }
                    _ => {}
                }
            }
            0xA040..0xA050 => self.places[1][a & 15] = value,
            0xA060..0xA070 => self.places[0][a & 15] = value,
            0xA080 => {
                if let Some(s) = &mut self.sound {
                    s.command(value, at, CLOCK);
                }
            }
            0xA0C0 => self.unfed = 0,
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
}

/// `n` times four columns from bit `from` of each byte.
fn fours(bytes: &[usize]) -> Vec<usize> {
    bytes.iter().flat_map(|b| (0..4).map(move |x| b * 8 + x)).collect()
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let name = set.desc.canonical_parent();
    let kind = match name {
        "talbot" => Kind::Talbot,
        "champbas" | "champbb2" => Kind::BaseBall,
        _ => Kind::Soccer,
    };
    let (mut one, mut two) = (region(set, "gfx1")?.to_vec(), region(set, "gfx2")?.to_vec());
    let proms = region(set, "proms")?;
    match kind {
        Kind::Talbot => {}
        Kind::BaseBall => {
            let half = one.len() / 2;
            one[half..].swap_with_slice(&mut two[..half]);
        }
        Kind::Soccer => {
            one[0x1000..0x2000].swap_with_slice(&mut two[..0x1000]);
            // The third bit of two dots' worth of characters and sprites shares a byte.
            for i in 0..0x1000 {
                (two[i + 0x2000], two[i + 0x3000]) = (one[i + 0x3000] & 15, one[i + 0x3000] >> 4);
            }
            for i in 0..0x1000 {
                (one[i + 0x2000], one[i + 0x3000]) = (one[i + 0x2000] & 15, one[i + 0x2000] >> 4);
            }
        }
    }
    let (wide, tall) = (fours(&[8, 0]), (0..8).map(|y| y * 8).collect::<Vec<_>>());
    let wide16 = fours(&[8, 16, 24, 0]);
    let tall16: Vec<usize> = (0..8).map(|y| y * 8).chain((32..40).map(|y| y * 8)).collect();
    let planes =
        |rom: &[u8]| if kind == Kind::Soccer { vec![rom.len() * 4 + 4, 0, 4] } else { vec![0, 4] };
    let size = |rom: &[u8]| if kind == Kind::Soccer { rom.len() / 2 } else { rom.len() };
    let characters = decode(&one, size(&one) / 16, &planes(&one), &wide, &tall, 128);
    let sprites = decode(&two, size(&two) / 64, &planes(&two), &wide16, &tall16, 512);
    let players = if kind == Kind::Soccer {
        let three = region(set, "gfx3")?;
        let half = three.len() * 4;
        decode(three, three.len() / 128, &[half, half + 4, 0, 4], &wide16, &tall16, 512)
    } else {
        Vec::new()
    };
    let table = &proms[0x20..];
    let pens = std::array::from_fn(|i| match kind {
        Kind::Soccer if i >= 0x100 => table[i] & 15 | 0x10,
        Kind::Soccer => table[(i & 4) << 5 | i >> 1 & 0x7C | i & 3] & 15 | (i >> 3 & 0x10) as u8,
        _ => table[i & 0xFF] & 15 | (i >> 4 & 0x10) as u8,
    });
    let colours = std::array::from_fn(|i| {
        let v = proms[i];
        let mix = |bits: u8, levels: &[u16]| {
            levels
                .iter()
                .enumerate()
                .filter(|(n, _)| bits >> n & 1 != 0)
                .map(|(_, l)| l)
                .sum::<u16>() as u8
        };
        let three = [0x21, 0x47, 0x97];
        let blue: &[u16] = if kind == Kind::Soccer { &three[1..] } else { &[0x51, 0xAE] };
        [mix(v & 7, &three), mix(v >> 3 & 7, &three), mix(v >> 6, blue), 255]
    });
    let sound = match kind {
        Kind::Talbot => None,
        Kind::BaseBall => Some(Sound::base_ball(region_in(set, "audiocpu")?)),
        Kind::Soccer => Some(Sound::soccer(region_in(set, "audiocpu")?, name == "exctscc2")),
    };
    let board = Champion {
        cpu: crate::z80::power_on(),
        main: Main {
            rom: region_in(set, "maincpu")?,
            extra: Box::new([0; 0x400]),
            video: Box::new([0; 0x800]),
            ram: Box::new([0; 0x800]),
            places: [[0; 16]; 2],
            ports: [0; 4],
            latches: [false; 8],
            irq: false,
            unfed: 0,
            soccer: kind == Kind::Soccer,
            mcu: if name == "champbas" {
                None
            } else {
                Some(Alpha8201::new(set, "alpha_8201:mcu")?)
            },
            ay: (kind != Kind::Soccer).then(Ay::ay38910),
            sound,
        },
        kind,
        characters,
        sprites,
        players,
        pens,
        colours,
        speed: 100,
    };
    let tags = ["P1", "P2", "SYSTEM", "DSW"];
    Shell::boxed(set, config, include_str!("ports.tsv"), &tags, board)
}

/// A sprite: its picture, its first pen, how it is turned, and its place.
struct Sprite<'a> {
    dots: &'a [u8; 256],
    pens: &'a [u8],
    turned: (bool, bool),
    at: (i32, i32),
}

impl Champion {
    /// Draws a sprite's dots but those that `clear` names.
    fn sprite(&self, screen: &mut Screen<'_>, s: &Sprite<'_>, clear: impl Fn(u8, u8) -> bool) {
        for y in 0..16 {
            let line = s.at.1 + y - 16;
            if !(0..224).contains(&line) {
                continue;
            }
            let from = if s.turned.1 { 15 - y } else { y } as usize * 16;
            let row = screen.row(line as usize);
            for x in 0..16 {
                let dot = s.dots[from + if s.turned.0 { 15 - x } else { x } as usize];
                let pen = s.pens[usize::from(dot)];
                let to = s.at.0 + x;
                if !clear(dot, pen) && (0..256).contains(&to) {
                    row[to as usize] = self.colours[usize::from(pen)];
                }
            }
        }
    }

    fn draw(&self, mut screen: Screen<'_>) {
        let m = &self.main;
        let (soccer, bank) = (self.kind == Kind::Soccer, usize::from(m.latches[2]));
        let palette = if self.kind == Kind::BaseBall { usize::from(m.latches[4]) << 8 } else { 0 };
        // The latch turns the characters, and the program places the sprites itself.
        let turned = !m.latches[3];
        for y in 0..224 {
            let row = screen.row(if turned { 223 - y } else { y });
            for (x, cell) in row.as_chunks_mut::<8>().0.iter_mut().enumerate() {
                let at = (y / 8 + 2) * 32 + x;
                let code = (usize::from(m.video[at]) | bank << 8) % self.characters.len();
                let colour = usize::from(m.video[at + 0x400]);
                let pens = match self.kind {
                    Kind::Soccer => (colour & 15) << 3,
                    Kind::BaseBall => (colour & 0x1F | 0x20) << 2 | palette,
                    // Talbot's characters have the second half of the pens.
                    Kind::Talbot => (colour & 0x1F | 0x20) << 2 | 0x100,
                };
                let dots = &self.characters[code][y % 8 * 8..][..8];
                for (out, &dot) in cell.iter_mut().zip(dots) {
                    *out = self.colours[usize::from(self.pens[(pens + usize::from(dot)) & 0x1FF])];
                }
            }
            if turned {
                row.reverse();
            }
        }
        let place = |n: usize, i: usize| {
            let p = &m.places[n][i * 2..];
            (i32::from(p[1]) - 16, 255 - i32::from(p[0]))
        };
        for i in (0..8).rev() {
            let a = if soccer { &m.video[i * 2..] } else { &m.ram[0x7F0 + i * 2..] };
            let turned = (a[0] & 1 == 0, a[0] & 2 == 0);
            let code = usize::from(a[0] >> 2);
            let (code, pens) = if soccer {
                (code | usize::from(a[1]) << 2 & 0x40, 0x80 + (usize::from(a[1] & 15) << 3))
            } else {
                (code | bank << 6, usize::from(a[1] & 0x1F) << 2 | palette)
            };
            let mut s = Sprite {
                dots: &self.sprites[code % self.sprites.len()],
                pens: &self.pens[pens & 0x1FF..],
                turned,
                at: place(0, i),
            };
            if soccer {
                self.sprite(&mut screen, &s, |dot, _| dot == 0);
            } else {
                self.sprite(&mut screen, &s, |_, pen| pen == 0);
                s.at.0 += 256;
                self.sprite(&mut screen, &s, |_, pen| pen == 0);
            }
        }
        if !soccer {
            return;
        }
        for i in (0..8).rev() {
            let a = &m.ram[i * 2..];
            let s = Sprite {
                dots: &self.players[usize::from(a[0] >> 2) % self.players.len()],
                pens: &self.pens[0x100 + (usize::from(a[1] & 15) << 4)..],
                turned: (a[0] & 1 == 0, a[0] & 2 == 0),
                at: place(1, i),
            };
            self.sprite(&mut screen, &s, |_, pen| pen == 0x10);
        }
    }
}

impl Board for Champion {
    fn summary(&self) -> String {
        match self.kind {
            Kind::Talbot => "Alpha Denshi Talbot (Z80 at 3 MHz, Alpha 8201, AY-3-8910)",
            Kind::BaseBall => "Alpha Denshi Champion Base Ball (2x Z80 at 3 MHz, AY-3-8910, DAC)",
            Kind::Soccer => "Alpha Denshi Exciting Soccer (2x Z80, Alpha 8302, AY-3-8910s, 2 DACs)",
        }
        .to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        if self.kind == Kind::Soccer { (6_054, 100) } else { (60, 1) }
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        let (num, den) = self.rate();
        let m = &mut self.main;
        m.ports.copy_from_slice(ports);
        m.irq |= n > 0 && m.latches[0];
        m.unfed = (m.unfed + u8::from(n > 0)) & 15;
        let end = crate::frame::line_end(n + 1, CLOCK, num, den) + 1;
        run_z80("maincpu", &mut self.cpu, m, end, self.speed);
        if let Some(mcu) = &mut m.mcu {
            mcu.run_to(end / MCU);
        }
        if let Some(ay) = &mut m.ay {
            ay.run_to(end / 2);
        }
        if let Some(s) = &mut m.sound {
            s.run_to(end, CLOCK);
        }
        if let Some(s) = screen {
            self.draw(s);
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        if let Some(ay) = &mut self.main.ay {
            ay.mix(mixer, if self.kind == Kind::Talbot { 183 } else { 110 });
        }
        if let Some(s) = &mut self.main.sound {
            s.mix(mixer);
        }
    }

    fn reset(&mut self) {
        let m = &mut self.main;
        self.cpu.reset();
        (m.latches, m.irq, m.unfed) = ([false; 8], false, 0);
        if let Some(mcu) = &mut m.mcu {
            mcu.reset();
        }
        if let Some(ay) = &mut m.ay {
            ay.reset();
        }
        if let Some(s) = &mut m.sound {
            s.reset();
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ALCH", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, m.extra, m.video, m.ram, m.places, m.ports, m.latches, m.irq);
            m.unfed.state(io);
            m.unfed &= 15;
            if let Some(mcu) = &mut m.mcu {
                mcu.state(io);
            }
            if let Some(ay) = &mut m.ay {
                ay.state(io);
            }
            if let Some(s) = &mut m.sound {
                s.state(io);
            }
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }

    fn one_panel(&self) -> bool {
        self.kind == Kind::Talbot
    }

    fn hints(&self) -> Vec<ControlHint> {
        match self.kind {
            Kind::Talbot => vec![("Left stick, D-pad", "move")],
            Kind::BaseBall => {
                vec![("Left stick, D-pad", "aim, choose a base"), ("A, B, X", "bat, pitch")]
            }
            Kind::Soccer => vec![("Left stick, D-pad", "run"), ("A, B", "shoot, pass")],
        }
    }
}
