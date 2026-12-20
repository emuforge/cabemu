//! Atari System 2 (1984 to 1987): a DEC T-11, two scrolling playfields of one picture, motion
//! objects and characters that share an 8 KiB window, and a sound computer that also reads the
//! wheels.
//!
//! Ported from MAME 0.289's `atari/atarisy2.cpp` and `atari/atarisy2_v.cpp` (BSD-3-Clause, Aaron
//! Giles).

use cab_board::drive::{self, Drive, Shifter};
use cab_board::{frame, trace};
use cab_rom::{LoadedRomSet, Orientation, RomSetDesc};
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_t11::{Bus, Cpu};

use super::atarisy2_roms::{self as roms, APB, CSPRINT, DEGREES, PAPERBOY, SSPRINT};
use super::common::{Colors, Raster, Timing, merge};
use super::dial::{Dial, Feel};
use super::motion::{Config, EMPTY, Field, MotionObjects, PRIORITY_SHIFT};
use super::roms::{Title, repeat, scatter};
use super::skate::Skate;
use super::sy2sound::SoundBoard;
use super::tiles::{Cell, Layout, Tiles, alpha_row, playfield_row};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame};
use cab_board::slapstic::Slapstic;

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_system2";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari System 2 (T-11, 6502, YM2151, two POKEYs)";

/// The T-11 at half the 20 MHz crystal. The pixels' clock is 16 MHz, 640 to a line.
const TIMING: Timing =
    Timing { clock8: 80_000_000, line: 400, lines: 416, width: 512, height: 384 };
/// The mode register as the board's resistors set it: the program starts at `$8000`.
const MODE: u16 = 0x36FF;
/// T-11 clocks that the watchdog waits for.
const WATCHDOG: u64 = 1 << 20;
/// T-11 clocks in a conversion of the ADC0809: 64 of its own, at 625 kHz.
const CONVERSION: u64 = 64 * 16;
/// The interrupt lines: the 6502 took a command, it gave an answer, 32V, and the vertical blank.
const TAKEN: u8 = 1;
const ANSWERED: u8 = 2;
const SCANLINE: u8 = 4;
const VBLANK: u8 = 8;

const OBJECTS: Config = Config {
    count: 256,
    slip_height: 0,
    palette: 0,
    transparent: 15,
    space: (1024, 512),
    link: Field::new(3, 0x07F8),
    code: Field::new(1, 0x07FF),
    code_high: Field::new(0, 0x0007),
    color: Field::new(3, 0x3000),
    x: Field::new(2, 0xFFC0),
    y: Field::new(0, 0x7FC0),
    height: Field::new(1, 0x3800),
    hflip: Field::new(1, 0x4000),
    priority: Field::new(3, 0xC000),
    hold: Field::new(1, 0x8000),
    ..Config::BASE
};

/// The controls of a cabinet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Panel {
    /// Paperboy's handlebar and its two buttons.
    Handlebar,
    /// 720 Degrees' turning stick and its two buttons.
    Skate,
    /// The Sprints' wheels and pedals, for this many players.
    Wheels(usize),
    /// APB's wheel, pedal and two buttons.
    Patrol,
}

/// What a game has that others have not.
struct Game {
    name: &'static str,
    slapstic: u8,
    speech: bool,
    /// The two banks of DIP switches as the game was shipped.
    dips: [u8; 2],
    panel: Panel,
    /// The places of the tiles' and the sprites' pieces, when they are not in order.
    tiles: Option<&'static [u8]>,
    sprites: Option<&'static [u8]>,
}

static GAMES: [Game; 5] = [
    Game {
        name: "paperboy",
        slapstic: 105,
        speech: true,
        dips: [0, 0xC0],
        panel: Panel::Handlebar,
        tiles: None,
        sprites: None,
    },
    Game {
        name: "720",
        slapstic: 107,
        speech: true,
        dips: [0, 0x55],
        panel: Panel::Skate,
        tiles: None,
        sprites: Some(&roms::DEGREES_SPRITES),
    },
    Game {
        name: "ssprint",
        slapstic: 108,
        speech: false,
        dips: [0, 0xC0],
        panel: Panel::Wheels(3),
        tiles: Some(&roms::SSPRINT_TILES),
        sprites: None,
    },
    Game {
        name: "csprint",
        slapstic: 109,
        speech: false,
        dips: [0, 0x40],
        panel: Panel::Wheels(2),
        tiles: Some(&roms::CSPRINT_TILES),
        sprites: None,
    },
    Game {
        name: "apb",
        slapstic: 110,
        speech: true,
        dips: [0, 0],
        panel: Panel::Patrol,
        tiles: Some(&roms::APB_TILES),
        sprites: Some(&roms::APB_SPRITES),
    },
];

const fn title(
    shortname: &'static str,
    description: &'static str,
    year: &'static str,
    players: u8,
    buttons: u8,
) -> Title {
    Title { shortname, description, year, players, buttons, analog: true }
}

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[
    title("paperboy", "Paperboy (rev 3)", "1984", 1, 2).on(
        DRIVER_ID,
        TIMING.screen(Orientation::Horizontal),
        PAPERBOY,
    ),
    title("720", "720 Degrees (rev 4)", "1986", 1, 2).on(
        DRIVER_ID,
        TIMING.screen(Orientation::Horizontal),
        DEGREES,
    ),
    title("ssprint", "Super Sprint (rev 4)", "1986", 3, 1).on(
        DRIVER_ID,
        TIMING.screen(Orientation::Horizontal),
        SSPRINT,
    ),
    title("csprint", "Championship Sprint (rev 3)", "1986", 2, 1).on(
        DRIVER_ID,
        TIMING.screen(Orientation::Horizontal),
        CSPRINT,
    ),
    title("apb", "APB - All Points Bulletin (rev 7)", "1987", 1, 3).on(
        DRIVER_ID,
        TIMING.screen(Orientation::Rotate270),
        APB,
    ),
];

/// How far a wheel turns: 64 counts are a quarter of a turn.
const WHEEL: Feel = Feel { full: 1280, least: 64, tap: 256, mouse: 256 };

struct Board {
    /// `$8000` to `$FFFF`, and the 64 banks of 8 KiB.
    program: Vec<u16>,
    banks: Vec<u16>,
    /// Where the two windows' banks start.
    window: [usize; 2],
    ram: Box<[u8; 0x1000]>,
    /// The characters and motion objects, and the playfield's two halves, 4 KiB words each.
    front: Box<[u16; 0x1000]>,
    field: Box<[u16; 0x2000]>,
    colors: Colors,
    slapstic: Slapstic,
    sound: SoundBoard,
    raster: Raster,
    objects: MotionObjects,
    tiles: Tiles,
    sprites: Tiles,
    characters: Tiles,
    /// The scroll registers as written.
    scroll: [u16; 2],
    /// The playfield's line at the picture's top, and the one that comes in the next picture.
    top: i32,
    next_top: Option<i32>,
    enabled: u8,
    /// The active interrupt lines.
    lines: u8,
    /// The converter's inputs, what it gave last, what it will give and when.
    levels: [u8; 4],
    converted: u8,
    converting: u8,
    ready_at: u64,
    switches: u16,
    /// The cycle the watchdog was kicked, and the one the frame started at.
    kicked: u64,
    frame: i64,
}

impl Board {
    fn line_at(&self, at: u64) -> i32 {
        let into = (at as i64 - self.frame).max(0) as u64;
        ((into / TIMING.line + TIMING.height as u64) % TIMING.lines) as i32
    }

    /// Runs the sound computer to cycle `at`, and takes the interrupts it asks for.
    fn catch_up(&mut self, at: u64) {
        self.sound.run(TIMING.sound(at));
        let (took, gave) = self.sound.events();
        if took {
            self.lines = self.lines & !TAKEN | self.enabled & TAKEN;
        }
        if gave {
            self.lines = self.lines & !ANSWERED | self.enabled & ANSWERED;
        }
    }

    /// The slapstic sees every address.
    #[inline(always)]
    fn guard(&mut self, a: u16) {
        let inside = a & 0xFE00 == 0x8000;
        if inside || self.slapstic.listens() {
            self.slapstic.access(u32::from(a >> 1), inside);
        }
    }

    /// The word of video memory that `a` shows now.
    #[inline(always)]
    fn shown(&mut self, a: u16) -> Option<&mut u16> {
        let i = usize::from(a >> 1 & 0xFFF);
        match self.slapstic.bank() {
            0 => Some(&mut self.front[i]),
            2 => Some(&mut self.field[i]),
            3 => Some(&mut self.field[0x1000 | i]),
            _ => None,
        }
    }

    #[inline(always)]
    fn read(&mut self, a: u16, at: u64) -> u16 {
        let v = if a >= 0x8000 {
            self.program[usize::from(a >> 1 & 0x3FFF)]
        } else if a >= 0x4000 {
            self.banks[self.window[usize::from(a >> 13 & 1)] + usize::from(a >> 1 & 0xFFF)]
        } else if a < 0x1000 {
            let at = usize::from(a & 0xFFE);
            u16::from_le_bytes([self.ram[at], self.ram[at + 1]])
        } else if a >= 0x2000 {
            self.shown(a).map_or(0xFFFF, |w| *w)
        } else {
            self.io_read(a, at)
        };
        self.guard(a);
        v
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u16, at: u64) -> u16 {
        match a >> 10 & 3 {
            0 => self.colors.ram[usize::from(a >> 1 & 0xFF)],
            1 if a & 0x380 == 0 => {
                if at >= self.ready_at {
                    self.converted = self.converting;
                }
                0xFF00 | u16::from(self.converted)
            }
            2 => {
                self.catch_up(at);
                let (command, answer) = self.sound.waiting();
                self.switches | u16::from(answer) << 4 | u16::from(command) << 5
            }
            3 => {
                self.catch_up(at);
                self.lines &= !ANSWERED;
                0xFF00 | u16::from(self.sound.take_answer())
            }
            _ => 0xFFFF,
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u16, v: u16, mask: u16, at: u64) {
        if a < 0x1000 {
            let at = usize::from(a & 0xFFE);
            let [low, high] = v.to_le_bytes();
            if mask & 0xFF != 0 {
                self.ram[at] = low;
            }
            if mask >> 8 != 0 {
                self.ram[at + 1] = high;
            }
        } else if a < 0x2000 {
            self.io_write(a, v & mask, mask, at);
        } else if a < 0x4000 {
            if a == 0x3806 && self.slapstic.bank() == 0 {
                // The objects' list starts elsewhere from here on.
                self.draw_to(self.line_at(at));
            }
            if let Some(w) = self.shown(a) {
                *w = merge(*w, v, mask);
            }
        }
        self.guard(a);
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u16, v: u16, mask: u16, at: u64) {
        let low = mask & 0xFF != 0;
        match a >> 7 & 31 {
            0x00..=0x07 => {
                let i = usize::from(a >> 1 & 0xFF);
                self.colors.set(i, merge(self.colors.ram[i], v, mask));
            }
            0x08 => {
                // The bank's number is the top six bits, mixed.
                let n = v >> 10 ^ 3;
                let n = n & 0x30 | n >> 2 & 3 | n << 2 & 0x0C;
                self.window[usize::from(a >> 1 & 1)] = usize::from(n) << 12;
            }
            0x09 if low => {
                self.converting = self.levels.get(usize::from(a >> 1 & 7)).map_or(0xFF, |&v| v);
                self.ready_at = at + CONVERSION;
            }
            0x0B if low => match a >> 5 & 3 {
                0 => self.lines &= !TAKEN,
                1 => {
                    self.catch_up(at);
                    self.sound.hold(v & 1 != 0);
                }
                2 => self.lines &= !SCANLINE,
                _ => self.lines &= !VBLANK,
            },
            0x0C if low => {
                self.catch_up(at);
                self.enabled = v as u8;
            }
            0x0D if low => {
                self.catch_up(at);
                self.sound.command(v as u8);
            }
            0x0E => {
                let new = merge(self.scroll[0], v, mask);
                if new != self.scroll[0] {
                    self.draw_to(self.line_at(at));
                    self.scroll[0] = new;
                }
            }
            0x0F => {
                let line = self.line_at(at);
                let new = merge(self.scroll[1], v, mask);
                if new != self.scroll[1] {
                    self.draw_to(line);
                    self.scroll[1] = new;
                }
                let place = i32::from(new >> 6);
                if new & 0x10 == 0 {
                    // The counter takes it at once.
                    self.top = place - line;
                } else {
                    self.next_top = Some(place);
                }
            }
            0x10..=0x17 if low => self.kicked = at,
            _ => {}
        }
    }

    /// Draws the picture's lines up to `last` as everything stands now.
    fn draw_to(&mut self, last: i32) {
        let Some((first, last)) = self.raster.take(last) else { return };
        let (alpha, objects) = self.front.split_at(0xC00);
        self.objects.draw(objects, &[], &self.sprites, (first, last));
        let scroll = usize::from(self.scroll[0] >> 6);
        let banks = self.scroll.map(|s| u32::from(s & 15) << 10);
        let mut line = [0u16; TIMING.width];
        for y in first..=last {
            let at = (y + self.top) as usize & 0x1FF;
            let row = &self.field[at >> 3 << 7..][..0x80];
            playfield_row(&mut line, &self.tiles, scroll, at & 7, |n| {
                let v = row[n & 0x7F];
                let tile = banks[usize::from(v >> 10 & 1)] | u32::from(v & 0x3FF);
                let priority = !v >> 14 & 3;
                let color = priority << PRIORITY_SHIFT | 0x80 | (v >> 11 & 7) << 4;
                Cell { tile, color, flip: false }
            });
            if let Some(objects) = self.objects.row(y as usize) {
                for (p, &o) in line.iter_mut().zip(objects) {
                    if o != EMPTY {
                        // Where the two priorities say so, the playfield's upper pens stay.
                        let behind = ((o >> PRIORITY_SHIFT) + (*p >> PRIORITY_SHIFT)) & 2 != 0;
                        if !(behind && *p & 8 != 0) {
                            *p = o;
                        }
                    }
                }
            }
            let row = &alpha[(y as usize >> 3) * 64..][..64];
            alpha_row(&mut line, &self.characters, y as usize & 7, |n| {
                (u32::from(row[n] & 0x3FF), 0x40 | (row[n] >> 13) << 2, false)
            });
            self.raster.put(y, &line, &self.colors.rgba);
        }
    }

    fn restart(&mut self, at: u64) {
        self.slapstic.reset();
        self.enabled = 0;
        self.sound.hold(true);
        self.kicked = at;
    }
}

impl Bus for Board {
    #[inline(always)]
    fn read_word(&mut self, a: u16, at: u64) -> u16 {
        self.read(a, at)
    }

    #[inline(always)]
    fn write_word(&mut self, a: u16, v: u16, at: u64) {
        self.write(a, v, 0xFFFF, at);
    }

    #[inline(always)]
    fn write_byte(&mut self, a: u16, v: u8, at: u64) {
        let mask = if a & 1 == 0 { 0x00FF } else { 0xFF00 };
        self.write(a & !1, u16::from(v) * 0x101, mask, at);
    }

    #[inline(always)]
    fn interrupts(&mut self, _at: u64) -> u8 {
        self.lines
    }
}

/// A colour word: four bits each of red, green, blue and intensity. The colours' and the
/// intensity's steps are those that the board's resistors give.
fn rgbi(v: u16) -> [u8; 4] {
    const COLOR: [u32; 16] = [0, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 14, 15, 15];
    let i = u32::from(v & 15);
    let bit = |n: u32, w: u32| (i >> n & 1) * w;
    let intensity = if i == 0 { 0 } else { 115 + bit(3, 78) + bit(2, 37) + bit(1, 17) + bit(0, 9) };
    let c = |s: u32| ((COLOR[usize::from(v >> s & 15)] * intensity) >> 4) as u8;
    [c(12), c(8), c(4), 0xFF]
}

/// A System 2 cabinet.
pub struct System2 {
    desc: &'static RomSetDesc,
    panel: Panel,
    cpu: Cpu,
    board: Board,
    wheels: [Dial; 3],
    places: [u8; 4],
    skate: Skate,
    mixer: AudioMixer,
    audio: Vec<i16>,
    rest: u64,
}

impl System2 {
    fn input(&mut self, input: &FrameInput) {
        let held = |p: usize, b: u16| input.pads[p].has(b);
        // Nothing is pressed: every switch's bit is set.
        let mut main = 0xFFCFu16;
        let mut coins = 0xF0u8;
        let mut levels = [0xFF; 4];
        let coin = |p| held(p, ArcadePad::COIN);
        {
            let mut press = |bit: u16, on: bool| main &= if on { !bit } else { !0 };
            press(0x8000, input.service_active);
            match self.panel {
                Panel::Handlebar => {
                    let [x, y, ..] = input.axes[0];
                    let way = |less, more, axis: i16| match (held(0, less), held(0, more)) {
                        (true, false) => 0x10,
                        (false, true) => 0xF0,
                        // A stick that rests a little off its centre is at rest.
                        _ if axis.unsigned_abs() < 2_500 => 0x80,
                        _ => (0x80 + i32::from(axis) * 0x70 / 32767) as u8,
                    };
                    levels[0] = way(ArcadePad::LEFT, ArcadePad::RIGHT, x);
                    levels[1] = way(ArcadePad::UP, ArcadePad::DOWN, y);
                    let right = [ArcadePad::BTN1, ArcadePad::BTN4, ArcadePad::START];
                    press(0x80, right.iter().any(|&b| held(0, b)));
                    press(0x40, held(0, ArcadePad::BTN2) || held(0, ArcadePad::BTN3));
                }
                Panel::Skate => {
                    let full = |less, more| match (held(0, less), held(0, more)) {
                        (true, false) => Some(-32767),
                        (false, true) => Some(32767),
                        _ => None,
                    };
                    let x = full(ArcadePad::LEFT, ArcadePad::RIGHT);
                    let y = full(ArcadePad::UP, ArcadePad::DOWN);
                    let [sx, sy, ..] = input.axes[0];
                    let (x, y) = if x.is_some() || y.is_some() {
                        (x.unwrap_or(0), y.unwrap_or(0))
                    } else {
                        (sx, sy)
                    };
                    self.skate.follow(x, y, input.pointer.dx);
                    self.places[..2].copy_from_slice(&self.skate.counters);
                    press(0x80, held(0, ArcadePad::BTN1) || held(0, ArcadePad::START));
                    press(0x40, held(0, ArcadePad::BTN2) || held(0, ArcadePad::BTN3));
                }
                Panel::Wheels(players) => {
                    for (p, bit) in [0x80, 0x40, 0x08].into_iter().enumerate().take(players) {
                        self.places[p] =
                            self.places[p].wrapping_add(self.wheels[p].turn(input, p, WHEEL) as u8);
                        levels[p] = Drive::read(input, p).gas_in(0xFF, 0xC0);
                        press(bit, held(p, ArcadePad::START));
                    }
                }
                Panel::Patrol => {
                    self.places[0] =
                        self.places[0].wrapping_add(self.wheels[0].turn(input, 0, WHEEL) as u8);
                    let drive = Drive::read(input, 0);
                    // The game learns the pedal's travel, and takes a rest above $3F for gas
                    // until it has.
                    levels[1] = drive.gas_in(0x3F, 0x00);
                    press(0x08, drive.extra[0] || held(0, ArcadePad::START));
                    press(0x02, drive.extra[1] || drive.extra[2]);
                }
            }
        }
        for (p, bit) in [(0, 0x40), (1, 0x80)] {
            if coin(p) {
                coins &= !bit;
            }
        }
        if self.panel == Panel::Wheels(3) {
            coins = 0xF0;
            for p in 0..3 {
                if coin(p) {
                    coins &= !(0x20 << p);
                }
            }
        }
        if input.service_active {
            coins &= !0x10;
        }
        self.board.switches = main;
        self.board.levels = levels;
        self.board.sound.set_switches(coins);
        self.board.sound.set_wheels(self.places);
    }

    /// Runs the T-11 to cycle `until`.
    fn run(&mut self, until: u64) {
        if trace::active() {
            while self.cpu.cycles() < until {
                let c = &self.cpu;
                let mut line = format!("{:04X} {:02X}", c.r[7], c.psw);
                for r in &c.r[..7] {
                    line.push_str(&format!(" {r:04X}"));
                }
                let before = c.cycles();
                self.cpu.step(&mut self.board);
                // The line of an instruction that an interrupt holds back is marked.
                let held = self.cpu.cycles() - before == forge_t11::times::INTERRUPT;
                trace::write_lines(&format!("{line} {before}{}\n", if held { " int" } else { "" }));
            }
            return;
        }
        self.cpu.run(&mut self.board, until);
    }

    fn mix(&mut self, render: bool) {
        self.rest += u64::from(cab_sched::DEFAULT_SAMPLE_RATE) * 8 * TIMING.frame();
        let count = (self.rest / TIMING.clock8) as usize;
        self.rest %= TIMING.clock8;
        self.mixer.begin_frame(count);
        let now = TIMING.sound(self.cpu.cycles());
        self.board.sound.end_frame(now, &mut self.mixer, render);
        self.audio.clear();
        self.audio.extend_from_slice(self.mixer.finish_frame(false));
    }
}

impl ArcadeDriver for System2 {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        FAMILY_NAME.into()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.input(input);
        // Both crystals' lines are whole clocks, so a line starts exactly on its clock.
        let (start, end) = frame::bounds(self.cpu.cycles(), TIMING.frame());
        let (start, end) = (start + 1, end + 1);
        self.board.frame = start;
        self.board.raster.begin(render_video);
        for n in 0..TIMING.lines {
            let at = frame::at(start, n * TIMING.line);
            let y = ((n + TIMING.height as u64) % TIMING.lines) as i32;
            let b = &mut self.board;
            b.raster.blank = y >= TIMING.height as i32;
            b.catch_up(at);
            if n > 0 || start > 0 {
                if y == TIMING.height as i32 {
                    b.lines = b.lines & !VBLANK | b.enabled & VBLANK;
                }
                if y & 63 == 0 {
                    b.lines = b.lines & !SCANLINE | b.enabled & SCANLINE;
                }
            }
            if y == 0
                && let Some(top) = b.next_top.take()
            {
                b.top = top;
            }
            if at > b.kicked + WATCHDOG {
                b.restart(at);
                self.cpu.reset();
            }
            self.run(frame::at(start, (n + 1) * TIMING.line).min(end));
        }
        self.board.catch_up(self.cpu.cycles());
        self.board.draw_to(TIMING.height as i32 - 1);
        self.mix(render_audio);
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        b.ram.fill(0);
        b.sound.clear();
        b.lines = 0;
        b.restart(self.cpu.cycles());
        self.cpu.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.board.raster.frame()
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ASY2", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            b.window.state(io);
            b.ram.state(io);
            for v in b.front.iter_mut().chain(b.field.iter_mut()) {
                v.state(io);
            }
            b.colors.state(io);
            b.slapstic.state(io);
            b.sound.state(io);
            b.scroll.state(io);
            b.top.state(io);
            b.next_top.state(io);
            b.enabled.state(io);
            b.lines.state(io);
            b.levels.state(io);
            b.converted.state(io);
            b.converting.state(io);
            b.ready_at.state(io);
            b.switches.state(io);
            b.kicked.state(io);
            for w in &mut self.wheels {
                w.state(io);
            }
            self.places.state(io);
            self.skate.state(io);
            self.mixer.state(io);
            self.rest.state(io);
            if io.loading() {
                b.window = b.window.map(|w| w & 0x3_F000);
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.board.sound.eeprom())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.board.sound.load_eeprom(data);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.ram[..])
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        match self.panel {
            Panel::Handlebar => vec![
                ("Left stick", "handlebar: steer, faster, brake"),
                ("A or B", "throw a paper"),
                ("A", "start"),
            ],
            Panel::Skate => {
                vec![("Left stick", "point the skater"), ("A", "kick, start"), ("B", "jump")]
            }
            Panel::Wheels(_) => drive::hints(Shifter::None, false, &[]),
            Panel::Patrol => drive::hints(Shifter::None, false, &["siren", "gun"]),
        }
    }
}

/// The program's words, low byte first.
fn words(rom: &[u8]) -> Vec<u16> {
    rom.as_chunks::<2>().0.iter().map(|b| u16::from_le_bytes(*b)).collect()
}

/// Creates the board for a loaded ROM set.
///
/// # Errors
/// When the set is no game of the board, or a region is missing.
pub fn create_driver(
    set: &LoadedRomSet,
    _config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let name = set.desc.parent.unwrap_or(set.desc.shortname);
    let game = GAMES.iter().find(|g| g.name == name).ok_or("not a System 2 game")?;
    let mut rom = set.require_region("maincpu")?.to_vec();
    for at in (0x1_0000..0x9_0000).step_by(0x2_0000) {
        match game.panel {
            // 32 KiB or 64 KiB in each place for 128.
            Panel::Handlebar => {
                repeat(&mut rom, &[(at, at + 0x8000, 0x8000), (at, at + 0x1_0000, 0x1_0000)])
            }
            Panel::Wheels(_) => repeat(&mut rom, &[(at, at + 0x1_0000, 0x1_0000)]),
            _ => {}
        }
    }
    // Two planes in each half, four pixels a byte of each.
    let decode = |rom: &[u8], size: usize| {
        let half = rom.len() / 2 * 8;
        let x: Vec<usize> = (0..size).map(|i| i / 4 * 8 + i % 4).collect();
        let y: Vec<usize> = (0..size).map(|i| i * size * 2).collect();
        let layout =
            Layout { planes: &[0, 4, half, half + 4], x: &x, y: &y, step: size * size * 2 };
        Tiles::decode(rom, half / layout.step, &layout)
    };
    let placed = |region: &str, order: Option<&[u8]>| -> Result<Vec<u8>, String> {
        let rom = set.require_region(region)?;
        Ok(order.map_or_else(|| rom.to_vec(), |o| scatter(rom, o)))
    };
    let sprites: Vec<u8> = placed("sprites", game.sprites)?.iter().map(|b| !b).collect();
    let eeprom = set.region("eeprom").map_or_else(Vec::new, <[u8]>::to_vec);
    let mut sound = SoundBoard::new(set.require_region("audiocpu")?.to_vec(), eeprom, game.speech);
    sound.set_dips(game.dips);
    let board = Board {
        program: words(&rom[0x8000..0x1_0000]),
        banks: words(&rom[0x1_0000..]),
        window: [0; 2],
        ram: Box::new([0; 0x1000]),
        front: Box::new([0; 0x1000]),
        field: Box::new([0; 0x2000]),
        colors: Colors::new(256, rgbi),
        slapstic: Slapstic::new(game.slapstic),
        sound,
        raster: Raster::new(&TIMING),
        objects: MotionObjects::new(OBJECTS, TIMING.width, TIMING.height),
        tiles: decode(&placed("tiles", game.tiles)?, 8),
        sprites: decode(&sprites, 16).with_transparent(15),
        characters: Tiles::alpha(set.require_region("chars")?),
        scroll: [0; 2],
        top: 0,
        next_top: None,
        enabled: 0,
        lines: 0,
        levels: [0xFF; 4],
        converted: 0,
        converting: 0,
        ready_at: 0,
        switches: 0xFFCF,
        kicked: 0,
        frame: -1,
    };
    Ok(Box::new(System2 {
        desc: set.desc,
        panel: game.panel,
        cpu: Cpu::new(MODE),
        board,
        wheels: Default::default(),
        places: match game.panel {
            Panel::Handlebar => [0xFF; 4],
            Panel::Skate => [0, 0, 0xFF, 0xFF],
            Panel::Wheels(3) => [0, 0, 0, 0xFF],
            Panel::Wheels(_) => [0, 0, 0xFF, 0xFF],
            Panel::Patrol => [0, 0xFF, 0xFF, 0xFF],
        },
        skate: Skate::default(),
        mixer: AudioMixer::default(),
        audio: Vec::with_capacity(2048),
        rest: 0,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pedals_give_the_converter_their_range() {
        let mut input = FrameInput::default();
        assert_eq!(Drive::read(&input, 0).gas_in(0xFF, 0xC0), 0xFF);
        input.triggers[0][1] = 255;
        assert_eq!(Drive::read(&input, 0).gas_in(0xFF, 0xC0), 0xC0);
        assert_eq!(Drive::read(&input, 0).gas_in(0x3F, 0x00), 0x00);
    }

    #[test]
    fn a_colour_word_has_its_intensity_last() {
        assert_eq!(rgbi(0xFFF0), [0, 0, 0, 255]);
        assert_eq!(rgbi(0xF00F), [240, 0, 0, 255]);
        assert_eq!(rgbi(0x0101), [0, 23, 0, 255]);
    }
}
