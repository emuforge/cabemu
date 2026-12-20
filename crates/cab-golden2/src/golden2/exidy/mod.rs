//! Exidy's 6502 game board: Venture, Mouse Trap, Pepper II, Hard Hat, Targ, Spectar and Side Trak.
//!
//! Port of MAME 0.289's `src/mame/exidy/exidy.cpp` by Aaron Giles (BSD-3-Clause). A 6502 at 705.6
//! kHz with a 32x32 background of characters in RAM and two motion objects of 16x16. The board
//! finds where the first object meets the background or the second one, dot by dot, and interrupts
//! the CPU there.

mod roms;
pub mod sound;
pub mod tones;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_state::{StateIo, Stateful};
pub use roms::ROM_SETS;
use sound::SoundBoard;
use tones::Tones;

use crate::kit::gfx::RGB3;
use crate::kit::mos6502::{self, Side};
use crate::kit::{Board, Rgba, Screen, Shell, region, region_in};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ControlHint, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "exidy", family_name: "Exidy 6502", create };

/// The CPU's clock, 11.289 MHz over 16 in whole Hz as MAME has it, and the dots', over 2.
const CLOCK: u64 = 705_562;
const DOTS: u64 = 5_644_500;
/// Dots in a line.
const LINE: u64 = 336;
/// Lines in a frame, which starts with its 24 blank ones.
const LINES: u64 = 280;
const BLANK: u64 = 24;
const FRAME: u64 = LINE * LINES;
/// The most collisions that a frame notes.
const COLLISIONS: usize = 128;

/// How the sets differ.
#[derive(Clone, Copy, Debug)]
struct Model {
    /// The kinds of collision that interrupt, and those whose bit is inverted.
    mask: u8,
    invert: u8,
    /// Two bits a dot, with the character RAM at 0x6000.
    two_bits: bool,
    /// Fixed colours.
    colours: Option<[u8; 3]>,
    /// Frames of self-test.
    test: usize,
}

fn model(name: &str) -> Model {
    let m = Model { mask: 0, invert: 0, two_bits: false, colours: None, test: 0 };
    match name {
        "venture" => Model { mask: 0x04, invert: 0x04, test: 1_740, ..m },
        "mtrap" => Model { mask: 0x14, test: 1_980, ..m },
        "pepper2" => Model { mask: 0x14, invert: 0x04, two_bits: true, test: 2_290, ..m },
        "hardhat" => Model { mask: 0x14, invert: 0x04, two_bits: true, test: 2_070, ..m },
        // Switches on the board, jumpers on the two others.
        "sidetrac" => Model { colours: Some([0xB8, 0xDC, 0xF8]), ..m },
        "targ" => Model { colours: Some([0x6B, 0xEE, 0x54]), ..m },
        _ => Model { colours: Some([0x61, 0xEE, 0xDA]), ..m },
    }
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let name = set.desc.canonical_parent();
    let model = model(name);
    let sound = if set.region("soundbd:audiocpu").is_some() {
        Sound::Board(Box::new(SoundBoard::new(set)?))
    } else {
        Sound::Tones(Tones::new(name, set.region("targ")))
    };
    let rom: Box<[u8; 0x10000]> = region_in(set, "maincpu")?;
    let mut characters = Box::new([0; 0x1000]);
    if name == "sidetrac" {
        characters[..0x800].copy_from_slice(&rom[0x4800..0x5000]);
    }
    let graphics = region(set, "gfx1")?;
    let graphics = if name == "spectar" { &graphics[0x400..] } else { graphics };
    let game = Game {
        rom,
        low: model.colours.is_some(),
        fixed_characters: name == "sidetrac",
        model,
        ram: Box::new([0; 0x400]),
        video: Box::new([0; 0x400]),
        characters,
        objects: objects(graphics),
        place: [0; 4],
        numbers: 0,
        enabled: 0,
        colours: model.colours.unwrap_or([0; 3]),
        ports: [0; 4],
        condition: 0,
        irq: false,
        due: u64::MAX,
        next: None,
        now: mos6502::START,
        sound,
    };
    let board = Exidy {
        cpu: Cpu::new(Variant::Nmos),
        game,
        events: Vec::new(),
        background: Box::new([0; 0x10000]),
        speed: 100,
        mouse_trap: name == "mtrap",
    };
    let tags = ["DSW", "IN0", "INTSOURCE", "IN2"];
    Shell::boxed(set, config, include_str!("ports.tsv"), &tags, board)
}

/// The objects' pictures, a word a row with the leftmost dot on top.
fn objects(rom: &[u8]) -> Vec<[u16; 16]> {
    (0..64)
        .map(|n| {
            std::array::from_fn(|y| {
                let at = |x: usize| rom.get(n * 32 + x * 16 + y).copied().unwrap_or(0);
                u16::from_be_bytes([at(0), at(1)])
            })
        })
        .collect()
}

enum Sound {
    Board(Box<SoundBoard>),
    Tones(Tones),
}

/// Everything on the 6502's bus.
struct Game {
    rom: Box<[u8; 0x10000]>,
    /// The program is at 0x0800 to 0x3FFF.
    low: bool,
    fixed_characters: bool,
    model: Model,
    ram: Box<[u8; 0x400]>,
    video: Box<[u8; 0x400]>,
    characters: Box<[u8; 0x1000]>,
    objects: Vec<[u16; 16]>,
    /// The first object's X and Y, then the second's.
    place: [u8; 4],
    numbers: u8,
    enabled: u8,
    colours: [u8; 3],
    ports: [u8; 4],
    /// The interrupt's source, latched.
    condition: u8,
    irq: bool,
    /// The next interrupt, for an instruction that runs past it: its cycle, what met, and
    /// whether vertical blank starts.
    due: u64,
    next: Option<(u8, bool)>,
    now: u64,
    sound: Sound,
}

/// The sound board's cycle at the game board's cycle `at`.
fn sound_cycle(at: u64) -> u64 {
    (u128::from(at) * u128::from(sound::CLOCK) / u128::from(CLOCK)) as u64
}

/// The CPU's cycle in which the dot `dot` since power on is drawn.
fn cycle_of(dot: u64) -> u64 {
    crate::frame::line_end(dot, CLOCK, DOTS, 1)
}

impl Game {
    /// The next interrupt comes.
    fn latch(&mut self) {
        let Some((collision, blank)) = self.next.take() else { return };
        let [dsw, in0, source, _] = self.ports;
        // Both coins again, the second as its switch has it on the older boards.
        let second = if self.low && self.model.mask == 0 { !dsw & 1 } else { dsw & 1 };
        let coins = (!in0 >> 7 << 1 | second) << 5;
        let own = if self.fixed_characters { 0xFF } else { source & 0x1F | coins | 0x80 };
        let met = (collision ^ self.model.invert) & self.model.mask;
        self.condition = own & !0x1C | met;
        if blank {
            self.condition &= 0x7F;
        }
        self.irq = true;
    }

    /// Whether the first object is there. The oldest boards have no switch for it.
    fn first_on(&self) -> bool {
        self.enabled & 0x80 == 0 || self.enabled & 0x10 != 0 || self.model.mask == 0
    }

    /// The two objects' pictures and places.
    fn first(&self) -> ([u16; 16], i32, i32) {
        let set = usize::from(self.enabled >> 5 & 1) * 16;
        self.object(usize::from(self.numbers & 15) + set, 0)
    }

    fn second(&self) -> ([u16; 16], i32, i32) {
        let set = usize::from(self.enabled >> 6 & 1) * 16;
        self.object(usize::from(self.numbers >> 4) + 32 + set, 2)
    }

    fn object(&self, n: usize, at: usize) -> ([u16; 16], i32, i32) {
        // The older boards have fewer pictures, whose numbers wrap.
        let n = if self.model.colours.is_some() { n % self.pictures() } else { n };
        (self.objects[n], 232 - i32::from(self.place[at]), 240 - i32::from(self.place[at + 1]))
    }

    fn pictures(&self) -> usize {
        if self.fixed_characters { 16 } else { 32 }
    }

    fn sound_sync(&mut self) {
        let at = sound_cycle(self.now);
        match &mut self.sound {
            Sound::Board(b) => b.run_to(at),
            Sound::Tones(t) => t.run_to(self.now),
        }
    }
}

impl Bus for Game {
    #[inline(always)]
    fn read(&mut self, address: u16) -> u8 {
        self.now += 1;
        let a = usize::from(address);
        if a >= 0x8000 && !self.low {
            return self.rom[a];
        }
        match a >> 10 {
            0 => self.ram[a],
            2..=0xF if self.low => self.rom[a],
            0x10 | 0x11 => self.video[a & 0x3FF],
            0x12 | 0x13 if !self.model.two_bits => self.characters[a & 0x7FF],
            0x18..=0x1B if self.model.two_bits => self.characters[a & 0xFFF],
            0x14 => match a {
                0x5100..=0x51FF => match a & 3 {
                    0 => self.ports[0],
                    1 => self.ports[1],
                    3 => {
                        if self.now > self.due {
                            self.latch();
                        }
                        self.irq = false;
                        self.condition
                    }
                    _ => 0,
                },
                0x5200..=0x520F => {
                    self.sound_sync();
                    match &mut self.sound {
                        Sound::Board(b) => b.game_read(a as u16 & 3),
                        Sound::Tones(_) => 0,
                    }
                }
                0x5213 => self.ports[3],
                _ => 0,
            },
            0x3F if self.low && a >= 0xFF00 => self.rom[a - 0xC000],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8) {
        self.now += 1;
        let a = usize::from(address);
        match a >> 10 {
            0 => self.ram[a] = value,
            0x10 | 0x11 => self.video[a & 0x3FF] = value,
            0x12 | 0x13 if !self.model.two_bits && !self.fixed_characters => {
                self.characters[a & 0x7FF] = value;
            }
            0x18..=0x1B if self.model.two_bits => self.characters[a & 0xFFF] = value,
            0x14 => match a {
                0x5000..=0x50FF => self.place[a >> 6 & 3] = value,
                0x5100..=0x51FF if a & 3 == 0 => self.numbers = value,
                0x5100..=0x51FF if a & 3 == 1 => self.enabled = value,
                0x5200..=0x520F => {
                    self.sound_sync();
                    match &mut self.sound {
                        Sound::Board(b) => b.game_write(a as u16 & 3, value),
                        Sound::Tones(t) => t.write(a as u16 & 15, value),
                    }
                }
                0x5210..=0x5212 if self.model.colours.is_none() => {
                    self.colours[a & 3] = value;
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn irq(&mut self) -> bool {
        self.irq || self.now >= self.due && self.next.is_some()
    }
}

impl Side for Game {
    fn now(&self) -> u64 {
        self.now
    }

    fn quiet_until(&self, until: u64) -> u64 {
        until
    }

    fn peek(&self, address: u16) -> Option<u8> {
        let a = usize::from(address);
        match a >> 10 {
            0 => Some(self.ram[a]),
            2..=0xF if self.low => Some(self.rom[a]),
            0x20.. if !self.low => Some(self.rom[a]),
            _ => None,
        }
    }

    fn pass(&mut self, cycles: u64) {
        self.now += cycles;
    }

    fn set_now(&mut self, at: u64) {
        self.now = at;
    }
}

struct Exidy {
    cpu: Cpu,
    game: Game,
    /// The collisions to come in this frame: the dot since its start, and what met.
    events: Vec<(u32, u8)>,
    /// The background's colours, a byte a dot.
    background: Box<[u8; 0x10000]>,
    speed: u64,
    mouse_trap: bool,
}

impl Exidy {
    fn draw_background(&mut self) {
        let g = &self.game;
        for (n, &code) in g.video.iter().enumerate() {
            let first = usize::from(code) * 8;
            let (one, two) = if g.model.two_bits {
                let c = 4 + (code >> 6 & 2);
                (c, c + 1)
            } else {
                (4 + (code >> 6), 0)
            };
            let at = (n >> 5) << 11 | (n & 31) << 3;
            for y in 0..8 {
                let dots = g.characters[(first + y) & 0x7FF];
                let more = if g.model.two_bits { g.characters[0x800 | (first + y)] } else { 0 };
                let out = &mut self.background[at + y * 256..][..8];
                for (x, o) in out.iter_mut().enumerate() {
                    let on = dots << x & 0x80 != 0;
                    let up = more << x & 0x80 != 0;
                    *o = if !on {
                        0
                    } else if up {
                        two
                    } else {
                        one
                    };
                }
            }
        }
    }

    fn colour(&self, bit: u8) -> Rgba {
        let [b, g, r] = self.game.colours.map(|c| c >> bit & 1);
        RGB3[usize::from(r | g << 1 | b << 2)]
    }

    fn draw(&self, screen: &mut Screen<'_>) {
        let pens: [Rgba; 8] = [0, 7, 0, 6, 4, 3, 2, 1].map(|bit| self.colour(bit));
        let pixels = screen.pixels.iter_mut();
        for (to, &c) in pixels.zip(self.background.iter()) {
            *to = pens[usize::from(c)];
        }
        let mut object = |(rows, x0, y0): ([u16; 16], i32, i32), pen: Rgba| {
            for (y, dots) in rows.into_iter().enumerate() {
                let y = y0 + y as i32;
                if dots == 0 || !(0..256).contains(&y) {
                    continue;
                }
                for x in 0..16 {
                    let at = x0 + x;
                    if dots << x & 0x8000 != 0 && (0..256).contains(&at) {
                        screen.pixels[(y * 256 + at) as usize] = pen;
                    }
                }
            }
        };
        object(self.game.second(), pens[3]);
        if self.game.first_on() {
            let (rows, x, y) = self.game.first();
            object((rows, x, y.max(0)), pens[1]);
        }
    }

    /// Finds the next frame's collisions.
    fn collide(&mut self) {
        self.events.clear();
        let g = &self.game;
        if g.model.mask == 0 {
            return;
        }
        let on = g.first_on();
        let (first, x1, y1) = g.first();
        let (second, x2, y2) = g.second();
        let first = if on { first } else { [0; 16] };
        let behind = |x: i32, y: i32| {
            (0..256).contains(&x)
                && (0..256).contains(&y)
                && self.background[(y * 256 + x) as usize] != 0
        };
        for (y, dots) in (0..16).zip(first) {
            if dots == 0 {
                continue;
            }
            // The second object's row in the first one's columns.
            let row = y + y1 - y2;
            let other = if (0..16).contains(&row) { second[row as usize] } else { 0 };
            let shift = x2 - x1;
            let other = match shift {
                0..=15 => other >> shift,
                -15..=-1 => other << -shift,
                _ => 0,
            };
            for x in 0..16 {
                if dots << x & 0x8000 == 0 {
                    continue;
                }
                let mut met = 0;
                if behind(x1 + x, y1 + y) {
                    met |= 0x04;
                }
                if other << x & 0x8000 != 0 {
                    met |= 0x10;
                }
                if met & g.model.mask != 0 && self.events.len() < COLLISIONS {
                    self.events.push((dot(x1 + x, y1 + y), met));
                }
            }
        }
        self.events.sort_by_key(|e| e.0);
    }

    /// Runs the CPU to the dot `dot` since power on, where an interrupt comes.
    fn run(&mut self, dot: u64, next: (u8, bool)) {
        let until = cycle_of(dot);
        let g = &mut self.game;
        (g.due, g.next) = (mos6502::irq_at(until, self.speed), Some(next));
        mos6502::run_at("maincpu", &mut self.cpu, g, until, self.speed);
    }
}

/// The dot since the frame's start that the beam draws at `(x, y)`.
fn dot(x: i32, y: i32) -> u32 {
    let frame = FRAME as i32;
    let at = (y + BLANK as i32) * LINE as i32 + x;
    if at <= 0 { (at + frame) as u32 } else { at as u32 }
}

impl Board for Exidy {
    fn boot_frames(&self) -> usize {
        self.game.model.test
    }

    fn summary(&self) -> String {
        match &self.game.sound {
            Sound::Board(_) => {
                "Exidy 6502 (6502 at 706 kHz; sound: 6502, 8253, 6840 and noise)".to_owned()
            }
            Sound::Tones(_) => "Exidy 6502 (6502 at 706 kHz, tone generator)".to_owned(),
        }
    }

    fn rate(&self) -> (u64, u64) {
        (DOTS, FRAME)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        self.game.ports.copy_from_slice(ports);
        let start = n * FRAME;
        // Vertical blank's, with this frame's switches.
        self.game.latch();
        for (dot, met) in std::mem::take(&mut self.events) {
            let blank = u64::from(dot) < BLANK * LINE;
            self.run(start + u64::from(dot), (met, blank));
            self.game.latch();
        }
        self.run(start + FRAME, (0, true));
        let end = cycle_of(start + FRAME);
        match &mut self.game.sound {
            Sound::Board(b) => b.end_frame(sound_cycle(end)),
            Sound::Tones(t) => t.run_to(end),
        }
        if screen.is_some() || self.game.model.mask != 0 {
            self.draw_background();
        }
        if let Some(mut screen) = screen {
            self.draw(&mut screen);
        }
        self.collide();
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        match &mut self.game.sound {
            Sound::Board(b) => b.mix(mixer),
            Sound::Tones(t) => t.mix(mixer),
        }
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.game.irq = false;
        if let Sound::Board(b) = &mut self.game.sound {
            b.reset();
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"EXDY", 1, |io, _| {
            let g = &mut self.game;
            state_all!(io, self.cpu, g.ram, g.video, g.characters, g.place, g.numbers, g.enabled);
            state_all!(io, g.colours, g.ports, g.condition, g.irq, g.due, g.next, g.now);
            let mut n = self.events.len() as u32;
            n.state(io);
            self.events.resize(n.min(COLLISIONS as u32) as usize, (0, 0));
            self.events.iter_mut().for_each(|e| e.state(io));
            match &mut g.sound {
                Sound::Board(b) => b.state(io),
                Sound::Tones(t) => t.state(io),
            }
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.game.ram[..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        if !self.mouse_trap {
            return Vec::new();
        }
        vec![
            ("Left stick, D-pad", "move"),
            ("A", "turn into a dog"),
            ("B, X, Y", "yellow, red and blue doors"),
        ]
    }
}
