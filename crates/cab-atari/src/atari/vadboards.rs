//! The three boards with a VAD: Batman (1991), with two playfields; ThunderJaws (1990), the same
//! with two 68000s; and Off the Wall (1991), with one playfield and a chip that guards it.
//!
//! Ported from MAME 0.289's `atari/batman.cpp`, `atari/thunderj.cpp` and `atari/offtwall.cpp`
//! (BSD-3-Clause, Aaron Giles).

use cab_board::{m68k, trace};
use cab_rom::{LoadedRomSet, Orientation, RomSetDesc};
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};

use super::common::{
    Cabinet, Colors, Common, Machine, Raster, Timing, bus, merge, press, second_bus,
};
use super::dial::{Dial, Feel};
use super::motion::{Config, EMPTY, Field, MotionObjects, PRIORITY_SHIFT, stain};
use super::roms::{self, Title};
use super::sound::{Kind, Parts, SoundBoard};
use super::tiles::{Cell, Layout, Tiles, alpha_row, irgb1555, overlay_row, playfield_row};
use super::vad::Vad;
use super::vadboards_roms::{BATMAN, OFFTWALL, THUNDERJ};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput};

/// Unique driver identifier of the boards.
pub const DRIVER_ID: &str = "atari_vad";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari VAD boards (68000 + 6502, YM2151, MSM6295)";

const TIMING: Timing = Timing::NTSC;
/// Batman's 68000 is twice as fast.
const FAST: Timing = Timing { clock8: 14_318_181 * 8, line: 912, ..TIMING };

const fn title(
    shortname: &'static str,
    description: &'static str,
    year: &'static str,
    players: u8,
    buttons: u8,
) -> Title {
    // Off the Wall reads a dial.
    let analog = players == 3;
    Title { shortname, description, year, players, buttons, analog }
}

/// The boards' ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[
    title("batman", "Batman", "1991", 1, 2).on(
        DRIVER_ID,
        TIMING.screen(Orientation::Horizontal),
        BATMAN,
    ),
    title("offtwall", "Off the Wall (2/3-player upright)", "1991", 3, 4).on(
        DRIVER_ID,
        TIMING.screen(Orientation::Horizontal),
        OFFTWALL,
    ),
    title("thunderj", "ThunderJaws (rev 3)", "1990", 2, 2).on(
        DRIVER_ID,
        TIMING.screen(Orientation::Horizontal),
        THUNDERJ,
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Game {
    Batman,
    OffTheWall,
    ThunderJaws,
}

const MOTION: Config = Config {
    reverse: true,
    link: Field::new(0, 0x03FF),
    code: Field::new(1, 0x7FFF),
    color: Field::new(2, 0x000F),
    x: Field::new(2, 0xFF80),
    y: Field::new(3, 0xFF80),
    width: Field::new(3, 0x0070),
    height: Field::new(3, 0x0007),
    hflip: Field::new(1, 0x8000),
    priority: Field::new(2, 0x0070),
    ..Config::BASE
};
const OFF_THE_WALL_MOTION: Config = Config {
    reverse: false,
    count: 256,
    max: 256,
    link: Field::new(0, 0x00FF),
    priority: Field::NONE,
    ..MOTION
};

/// Where things are in the 64 KiB at `$3F0000`, in words.
struct Places {
    second_field: Option<usize>,
    field: usize,
    colors: usize,
    objects: (usize, usize),
    characters: Option<usize>,
    /// The copy of the VAD's registers.
    kept: usize,
    slip: usize,
}

static TWO_FIELDS: Places = Places {
    second_field: Some(0),
    field: 0x1000,
    colors: 0x2000,
    objects: (0x3000, 0x1000),
    characters: Some(0x4000),
    kept: 0x4780,
    slip: 0x47C0,
};
static ONE_FIELD: Places = Places {
    second_field: None,
    field: 0x2000,
    colors: 0x3000,
    objects: (0x6800, 0x400),
    characters: None,
    kept: 0x2F80,
    slip: 0x2FC0,
};

/// A playfield's pixel: the second one's, and the place of its tile's priority.
const SECOND: u16 = 0x4000;

/// How Off the Wall's dials answer: 256 steps are a turn.
const FEEL: Feel = Feel { full: 1456, least: 64, tap: 256, mouse: 256 };

struct Board {
    common: Common,
    game: Game,
    places: &'static Places,
    rom: Vec<u16>,
    /// Batman's work RAM, or what ThunderJaws' 68000s share.
    ram: Box<[u16; 0x8000]>,
    video: Box<[u16; 0x8000]>,
    colors: Colors,
    vad: Vad,
    /// The bank of characters.
    bank: u16,
    latch: u16,
    second: Option<Cpu>,
    second_rom: Vec<u16>,
    second_runs: bool,
    second_starts: bool,
    /// Off the Wall: the guarded bank, and the last word of the program that was fetched.
    guarded: u32,
    fetched: u32,
    dials: [Dial; 3],
    turned: [u8; 3],
    ports: [u16; 2],
    tiles: Tiles,
    /// The motion objects' own tiles, where they have them.
    sprites: Option<Tiles>,
    characters: Option<Tiles>,
    objects: MotionObjects,
    raster: Raster,
}

impl Board {
    #[inline(always)]
    fn read(&mut self, a: u32, at: u64) -> u16 {
        let a = a & 0x3F_FFFF;
        let i = (a >> 1) as usize & 0x7FFF;
        match a >> 16 {
            0x00..=0x0B if self.game == Game::OffTheWall => self.guarded_read(a),
            0x00..=0x0B => self.rom[(a >> 1) as usize],
            0x10 | 0x11 | 0x16 => self.ram[i],
            0x3F if self.game == Game::OffTheWall => self.watched_read(i),
            0x3F => self.video[i],
            0x2F if self.game == Game::Batman => self.video[i],
            _ => self.io_read(a, at),
        }
    }

    /// Remembers where the program is.
    #[inline(always)]
    fn fetch(&mut self, a: u32, at: u64) -> u16 {
        self.fetched = a;
        self.read(a, at)
    }

    /// Off the Wall's program. The last 32 KiB are guarded: a chip chooses their bank when the
    /// program looks up where a playfield is, by the entry of the table.
    fn guarded_read(&mut self, a: u32) -> u16 {
        const TABLE: std::ops::RangeInclusive<u32> = 0x3_7EC2..=0x3_7F39;
        let word = self.rom[(a >> 1) as usize & 0x1_FFFF];
        if a < 0x3_7EC2 {
            return word;
        }
        if TABLE.contains(&a) {
            self.guarded = ((a - TABLE.start()) >> 1 & 3) << 12;
            return word;
        }
        if a < 0x3_8000 {
            return word;
        }
        let i = a >> 1 & 0x3FFF;
        // The program's own sum of the last bank has to come out as $AAAA5555.
        if matches!(i, 0x3000 | 0x3001) && self.fetched > 0x3_7000 {
            let sum = u32::from(self.video[0x6908]) << 16 | u32::from(self.video[0x6909]);
            let rest = 0xAAAA_5555u32.wrapping_sub(sum);
            return if i == 0x3000 { (rest >> 16) as u16 } else { rest as u16 };
        }
        self.rom[0x1_C000 | (self.guarded.wrapping_add(i) & 0x3FFF) as usize]
    }

    /// Off the Wall's RAM, where the guarding chip would have left two marks.
    #[inline(always)]
    fn watched_read(&mut self, i: usize) -> u16 {
        const COUNT: usize = 0x6F21;
        const MARK: usize = 0x6F8F;
        match i {
            // The loops that copy the objects read how many there are. Fewer than 39 tiles in
            // all show "HARDWARE ERROR": objects beyond the picture fill them up.
            COUNT if matches!(self.fetched, 0x9992..=0x999E | 0x99F8..=0x9A04) => {
                let objects = COUNT - 0x100;
                let old = self.video[COUNT];
                let mut count = usize::from(old >> 8);
                let mut width: u16 =
                    (0..count).map(|n| 1 + (self.video[objects + n * 4 + 1] >> 4 & 7)).sum();
                while width <= 38 && count < 0x40 {
                    let o = objects + count * 4;
                    self.video[o] = (42 * 8) << 7;
                    self.video[o + 1] = (30 * 8) << 7 | 7 << 4;
                    self.video[o + 2] = 0;
                    width += 8;
                    count += 1;
                }
                self.video[COUNT] = (count as u16) << 8 | old & 0xFF;
                self.video[COUNT]
            }
            MARK if (0x5C5E..=0xC432).contains(&self.fetched) => self.video[MARK] | 0x100,
            _ => self.video[i],
        }
    }

    /// The bits of the status port that all boards have, from bit `shift` on in their order:
    /// vertical blank, service, answer and command, all low when they are there.
    fn status(&mut self, at: u64) -> [u16; 4] {
        let (command, answer) = self.common.waiting(at);
        [!self.common.vblank(at), !self.common.service, !answer, !command].map(u16::from)
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u32, at: u64) -> u16 {
        // What nothing drives.
        let idle = if self.game == Game::Batman { 0xFFFF } else { 0 };
        match a >> 16 {
            0x12 | 0x0E => {
                idle & 0xFF00 | u16::from(self.common.eeprom.read((a >> 1) as usize & 0x7FF))
            }
            0x26 | 0x27 | 0x36 | 0x37 if self.game != Game::ThunderJaws || a >> 16 == 0x26 => {
                let port = a >> 4 & 7;
                if port == 3 {
                    return idle & 0xFF00 | u16::from(self.common.answer(at));
                }
                let [blank, service, answer, command] = self.status(at);
                match (self.game, port, a >> 1 & 7) {
                    (Game::Batman, 0, n) if n & 1 == 0 => self.ports[0],
                    (Game::Batman, 1, _) => {
                        0x0F | answer << 4 | command << 5 | service << 6 | blank << 7
                    }
                    (Game::OffTheWall, 0, n @ (0 | 1)) => self.ports[n as usize],
                    (Game::OffTheWall, 1, 0) => 0xFF1D | command << 5 | service << 6 | blank << 7,
                    (Game::OffTheWall, 2, n @ 0..=2) => 0xFF00 | u16::from(self.turned[n as usize]),
                    (Game::ThunderJaws, 1, 0) => self.ports[0],
                    (Game::ThunderJaws, 1, 1) => {
                        self.ports[1] & 0xFF00
                            | 0xF0
                            | blank
                            | service << 1
                            | answer << 2
                            | command << 3
                    }
                    _ => 0xFFFF,
                }
            }
            0x2E | 0x3E => {
                if a & 0xFFC0 == 0xFFC0 {
                    let line = self.common.line(at);
                    return self.vad.read((a >> 1) as usize & 31, line);
                }
                if a & 0xFFFF < 0x1000 { self.colors.ram[(a >> 1) as usize & 0x7FF] } else { idle }
            }
            _ => idle,
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        let a = a & 0x3F_FFFF;
        let i = (a >> 1) as usize & 0x7FFF;
        match a >> 16 {
            0x10 | 0x11 | 0x16 => self.ram[i] = merge(self.ram[i], v, mask),
            0x3F => self.video_write(i, v, mask),
            0x2F if self.game == Game::Batman => self.video_write(i, v, mask),
            _ => self.io_write(a, v, mask, at),
        }
    }

    #[inline(always)]
    fn video_write(&mut self, i: usize, v: u16, mask: u16) {
        self.video[i] = merge(self.video[i], v, mask);
        // The playfields' words take the latched colours along: the second one, and the only one
        // of Off the Wall, the upper byte.
        if i >= 0x3000 {
            return;
        }
        let Some((low, high)) = self.vad.latched() else { return };
        let two = self.places.second_field.is_some();
        let (n, byte) = match i >> 12 {
            0 if two => (i, 0xFF00),
            1 if two => (i - 0x1000, 0x00FF),
            2 if !two && i < 0x2F80 => (i - 0x2000, 0xFF00),
            _ => return,
        };
        let c = &mut self.video[self.places.colors + n];
        *c = merge(*c, low | high, byte);
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        let low = mask & 0xFF != 0;
        let thunder = self.game == Game::ThunderJaws;
        match a >> 16 {
            0x12 | 0x0E if low => {
                self.common.eeprom.write((a >> 1) as usize & 0x7FF, v as u8);
            }
            0x1F if thunder => self.common.eeprom.unlock(),
            0x2E if thunder => self.common.kick(),
            0x2A | 0x3A | 0x2B | 0x3B if !thunder => self.common.kick(),
            0x36 if thunder => self.control(a, v, mask, at),
            0x26 | 0x27 | 0x36 | 0x37 if !thunder => match a >> 4 & 7 {
                4 if low => self.common.command(v as u8, at),
                5 => {
                    self.latch = merge(self.latch, v, mask);
                    self.common.catch_up(at);
                    let held = self.latch & 0x10 == 0;
                    if held {
                        self.common.irqs.clear(6);
                    }
                    if let Some(s) = &mut self.common.sound {
                        s.hold(held);
                    }
                    self.set_bank(self.latch >> 12 & 7, at);
                }
                6 => self.common.eeprom.unlock(),
                _ => {}
            },
            0x2E | 0x3E => {
                if a & 0xFFC0 == 0xFFC0 {
                    let i = (a >> 1) as usize & 31;
                    self.draw_before(at, 1);
                    let v = merge(self.vad.register(i), v, mask);
                    self.vad.write(i, v);
                    if !self.vad.interrupt {
                        self.common.irqs.clear(4);
                    }
                } else if a & 0xFFFF < 0x1000 {
                    let i = (a >> 1) as usize & 0x7FF;
                    let new = merge(self.colors.ram[i], v, mask);
                    if new != self.colors.ram[i] {
                        self.draw_before(at, 1);
                        self.colors.set(i, new);
                    }
                }
            }
            _ => {}
        }
    }

    fn set_bank(&mut self, bank: u16, at: u64) {
        if bank != self.bank {
            self.draw_before(at, 0);
            self.bank = bank;
        }
    }

    fn start_second(&mut self, at: u64) {
        if let Some(mut cpu) = self.second.take() {
            cpu.set_cycles(at);
            m68k::reset(&mut cpu, &mut Second(self));
            self.second = Some(cpu);
        }
    }

    /// ThunderJaws' registers that both 68000s write.
    fn control(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        if mask & 0xFF == 0 && a >> 4 & 3 != 2 {
            return;
        }
        match a >> 4 & 0xFFF {
            1 => {
                let runs = v & 1 != 0;
                if runs && !self.second_runs {
                    self.start_second(at);
                }
                self.second_runs = runs;
                self.set_bank(v >> 2 & 7, at);
            }
            2 => self.common.reset_sound(at),
            3 => self.common.command(v as u8, at),
            _ => {}
        }
    }

    #[inline(always)]
    fn second_read(&mut self, a: u32, at: u64) -> u16 {
        match a >> 16 {
            0x00..=0x07 => self.second_rom[(a >> 1) as usize],
            0x16 => self.ram[(a >> 1) as usize & 0x7FFF],
            0x26 => self.io_read(a, at),
            _ => 0,
        }
    }

    #[inline(always)]
    fn second_write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        match a >> 16 {
            0x16 => {
                let w = &mut self.ram[(a >> 1) as usize & 0x7FFF];
                *w = merge(*w, v, mask);
            }
            0x36 => self.control(a, v, mask, at),
            _ => {}
        }
    }

    #[inline(always)]
    fn second_level(&self, sample: u64) -> u8 {
        self.common.only(4, sample)
    }

    const fn quiet(&self, a: u32) -> bool {
        matches!(a >> 16 & 0x3F, 0x10 | 0x11 | 0x16 | 0x3F)
    }

    #[inline(always)]
    fn pure(&self, a: u32) -> bool {
        let a = a & 0x3F_FFFF;
        self.game != Game::OffTheWall && (a < 0xC_0000 || self.quiet(a))
    }

    /// What is seen of playfield pixel `p` under pen `o` of a motion object.
    #[inline(always)]
    fn over(game: Game, p: u16, o: u16) -> u16 {
        let object = o >> PRIORITY_SHIFT & 3;
        let field = p >> PRIORITY_SHIFT & 3;
        let behind = match game {
            Game::OffTheWall => false,
            Game::Batman => field == 3 || p & SECOND != 0 && p & 8 == 0 && object < field,
            Game::ThunderJaws => {
                o & 0xFF == 1
                    || p & 8 != 0
                        && (field == 3 && object & 1 == 0
                            || field & 1 != 0 && object == 0
                            || field & 2 != 0 && object & 2 == 0)
            }
        };
        if behind { p } else { o & 0xFFF }
    }
}

bus!(Board; fetch);
second_bus!(Board);

impl Machine for Board {
    const STATE: ([u8; 4], u32) = (*b"AVAD", 1);
    const SLICES: u64 = 8;

    fn run_second(&mut self, until: u64) {
        if !self.second_runs {
            return;
        }
        if std::mem::take(&mut self.second_starts) {
            self.start_second(until.saturating_sub(TIMING.line / Self::SLICES));
        }
        let Some(mut cpu) = self.second.take() else { return };
        cpu.invalidate_irq_cache();
        trace::run_m68k_as("extra", &mut cpu, &mut Second(self), until, |_| true);
        self.second = Some(cpu);
    }

    fn common(&mut self) -> &mut Common {
        &mut self.common
    }

    fn eeprom(&self) -> &[u8] {
        self.common.eeprom.data()
    }

    fn raster(&self) -> &Raster {
        &self.raster
    }

    fn raster_mut(&mut self) -> &mut Raster {
        &mut self.raster
    }

    fn input(&mut self, input: &FrameInput) {
        let stick = [
            (0x1000, ArcadePad::RIGHT),
            (0x2000, ArcadePad::LEFT),
            (0x4000, ArcadePad::DOWN),
            (0x8000, ArcadePad::UP),
        ];
        let all =
            |p, buttons: &[(u16, u16)]| press(input, p, press(input, p, 0xFFFF, &stick), buttons);
        match self.game {
            Game::Batman => {
                let buttons =
                    [(0x200, ArcadePad::BTN1), (0x400, ArcadePad::BTN2), (0x200, ArcadePad::START)];
                self.ports[0] = all(0, &buttons);
            }
            Game::ThunderJaws => {
                let buttons =
                    [(0x100, ArcadePad::BTN1), (0x200, ArcadePad::BTN2), (0x100, ArcadePad::START)];
                self.ports = [all(0, &buttons), all(1, &buttons)];
            }
            Game::OffTheWall => {
                let buttons = [
                    (0x100, ArcadePad::BTN4),
                    (0x200, ArcadePad::BTN1),
                    (0x400, ArcadePad::BTN2),
                    (0x800, ArcadePad::BTN3),
                    (0x200, ArcadePad::START),
                ];
                let [a, b, c] = [0, 1, 2].map(|p| all(p, &buttons));
                // The middle seat, the third player's, is there when the operator says so.
                self.ports = [a & 0xFF00 | c >> 8, b | 0xFF];
                for p in 0..3 {
                    let turn = paddle(&mut self.dials[p], input, p);
                    self.turned[p] = self.turned[p].wrapping_add(turn as u8);
                }
            }
        }
        // A JSA III has its two slots the other way round.
        if self.game == Game::ThunderJaws {
            self.common.coins(input, [0, 1]);
        } else {
            self.common.coins(input, [1, 0, 1]);
        }
    }

    fn line(&mut self, y: i32, at: u64) {
        if y == 0 {
            let kept = self.places.kept;
            let registers: [u16; 0x1C] = std::array::from_fn(|i| self.video[kept + i]);
            self.vad.begin(&registers);
        }
        if y & 63 == 0 {
            self.draw_to(y - 1);
        }
        if y < TIMING.height as i32
            && let Some(characters) = self.places.characters
        {
            let scroll = self.vad.steered(y, &self.video[characters..]);
            if scroll != self.vad.scroll {
                self.draw_to(y - 1);
                self.vad.scroll = scroll;
            }
        }
        if self.vad.line(y) {
            self.common.irqs.raise(4, at);
        }
    }

    fn draw_to(&mut self, last: i32) {
        let Some((first, last)) = self.raster.take(last) else { return };
        let game = self.game;
        let scroll = self.vad.scroll;
        let places = self.places;
        let video = &self.video;
        self.objects.scroll = (i32::from(scroll.objects.0), i32::from(scroll.objects.1));
        self.objects.draw(
            &video[places.objects.0..][..places.objects.1],
            &video[places.slip..places.slip + 0x40],
            self.sprites.as_ref().unwrap_or(&self.tiles),
            (first, last),
        );
        let more = if game == Game::Batman { (2, 6) } else { (0, 4) };
        let (x, second_x) = scroll.columns(more);
        // Off the Wall's playfield is 62 tiles wide.
        let columns = if game == Game::OffTheWall { 62 } else { 64 };
        let width = columns * 8;
        let mut line = [0u16; TIMING.width];
        for y in first..=last {
            let row = (y as usize + usize::from(scroll.first_y)) & 0x1FF;
            playfield_row(&mut line, &self.tiles, usize::from(x) % width, row & 7, |column| {
                let i = (column % columns) << 6 | row >> 3;
                let v = video[places.field + i];
                let c = video[places.colors + i];
                let c = if columns == 62 { c >> 8 } else { c };
                let priority = if columns == 62 { 0 } else { c >> 4 & 3 };
                Cell {
                    tile: u32::from(v & 0x7FFF),
                    color: priority << PRIORITY_SHIFT
                        | if columns == 62 { 0x200 } else { 0x300 }
                        | (c & 15) << 4,
                    flip: v & 0x8000 != 0,
                }
            });
            if let Some(field) = places.second_field {
                let row = (y as usize + usize::from(scroll.second_y)) & 0x1FF;
                let x = usize::from(second_x);
                overlay_row(&mut line, &self.tiles, x, row & 7, |column| {
                    let i = (column & 63) << 6 | row >> 3;
                    let v = video[field + i];
                    let c = video[places.colors + i] >> 8;
                    Cell {
                        tile: u32::from(v & 0x7FFF),
                        color: SECOND | (c >> 4 & 3) << PRIORITY_SHIFT | 0x200 | (c & 15) << 4,
                        flip: v & 0x8000 != 0,
                    }
                });
            }
            let objects = self.objects.row(y as usize);
            let mut stains = false;
            if let Some(objects) = objects {
                for (p, &o) in line.iter_mut().zip(objects) {
                    if o == EMPTY {
                        continue;
                    }
                    if o >> PRIORITY_SHIFT & 4 != 0 {
                        stains |= o & 2 != 0;
                    } else {
                        *p = Self::over(game, *p, o);
                    }
                }
            }
            if let (Some(from), Some(tiles)) = (places.characters, &self.characters) {
                let row = &video[from + (y as usize >> 3 << 6)..][..64];
                let bank = self.bank;
                alpha_row(&mut line, tiles, y as usize & 7, |n| {
                    let v = row[n];
                    let (code, color) = if game == Game::Batman {
                        (v & 0x3FF | if v & 0x400 != 0 { bank << 10 } else { 0 }, v >> 11 & 15)
                    } else {
                        let bank = if v & 0x200 != 0 { bank << 9 } else { 0 };
                        ((v & 0x1FF) + bank, v >> 10 & 15 | v >> 9 & 0x20)
                    };
                    (u32::from(code), color << 2, v & 0x8000 != 0)
                });
            }
            if stains && let Some(objects) = objects {
                const START: u16 = 4 << PRIORITY_SHIFT | 2;
                for x in 0..line.len() {
                    if objects[x] != EMPTY && objects[x] & START == START {
                        stain(&mut line[x..], &objects[x..]);
                    }
                }
            }
            self.raster.put(y, &line, &self.colors.rgba);
        }
    }

    fn restart(&mut self) {
        // The second 68000 starts with the first, and only the latch holds it.
        self.second_runs = true;
        self.second_starts = true;
        self.vad = Vad::default();
    }

    fn clear(&mut self) {
        self.ram.fill(0);
        self.video.fill(0);
    }

    fn state(&mut self, io: &mut StateIo) {
        for v in self.ram.iter_mut().chain(self.video.iter_mut()) {
            v.state(io);
        }
        self.colors.state(io);
        self.vad.state(io);
        self.bank.state(io);
        self.latch.state(io);
        if let Some(cpu) = &mut self.second {
            cpu.state(io);
        }
        self.second_runs.state(io);
        self.second_starts.state(io);
        self.guarded.state(io);
        self.fetched.state(io);
        for d in &mut self.dials {
            d.state(io);
        }
        self.turned.state(io);
    }

    fn ram(&self) -> &[u16] {
        if self.game == Game::OffTheWall { &self.video[..] } else { &self.ram[..] }
    }

    fn hints(&self) -> Vec<ControlHint> {
        match self.game {
            Game::Batman => vec![
                ("D-pad", "move"),
                ("A, Start", "punch, start"),
                ("B", "jump"),
                ("Select", "coin"),
            ],
            Game::ThunderJaws => vec![
                ("D-pad", "swim, walk"),
                ("A, Start", "fire, start"),
                ("B", "jump"),
                ("Select", "coin"),
            ],
            Game::OffTheWall => vec![
                ("Left stick, D-pad, mouse", "turn the whirly-gig"),
                ("A, Start", "spin, start"),
                ("B, X, Y", "the other buttons"),
                ("Select", "coin"),
            ],
        }
    }
}

/// How far player `p` turns an Off the Wall dial. The first two players' paddles run up and down,
/// and the stick's push that way moves them too.
fn paddle(dial: &mut Dial, input: &FrameInput, p: usize) -> i32 {
    let pad = input.pads[p];
    let way = |less, more| i32::from(pad.has(more)) - i32::from(pad.has(less));
    let [x, y, ..] = input.axes[p].map(i32::from);
    let across = (x, way(ArcadePad::LEFT, ArcadePad::RIGHT));
    // Turned to the right, the first paddle goes down, and the other two the other way.
    let down = if p == 0 { 1 } else { -1 };
    let up_down = (-y * down, way(ArcadePad::UP, ArcadePad::DOWN) * down);
    let (push, held) =
        if up_down.1 != 0 || across.1 == 0 && y.abs() > x.abs() { up_down } else { across };
    let mouse = if p == 0 { input.pointer.dx } else { 0.0 };
    // The third dial counts the other way.
    dial.roll(push, held, mouse, FEEL) * if p == 2 { -1 } else { 1 }
}

/// Makes the board for a loaded set.
///
/// # Errors
/// When a region is missing.
pub fn create_driver(
    set: &LoadedRomSet,
    _config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let game = match set.desc.parent.unwrap_or(set.desc.shortname) {
        "batman" => Game::Batman,
        "offtwall" => Game::OffTheWall,
        "thunderj" => Game::ThunderJaws,
        other => return Err(format!("{other} is no game of these boards")),
    };
    let timing = if game == Game::Batman { FAST } else { TIMING };
    let mut rom = roms::program(set, &[])?;
    rom.resize(0x6_0000, 0);
    let mut second_rom = Vec::new();
    if let Some(extra) = set.region("extra") {
        second_rom.extend(extra.as_chunks::<2>().0.iter().map(|b| u16::from_be_bytes(*b)));
        // The last chips are on both processors' buses.
        second_rom[0x3_0000..].copy_from_slice(&rom[0x3_0000..0x4_0000]);
    }
    let sound = SoundBoard::new(Parts {
        kind: if game == Game::ThunderJaws { Kind::Jsa2 } else { Kind::Jsa3 },
        program: set.require_region("jsa:cpu")?.to_vec(),
        pokey: false,
        speech: false,
        samples: set.region("jsa:oki1").map_or_else(Vec::new, <[u8]>::to_vec),
        swapped: false,
        mono: true,
        level: if game == Game::ThunderJaws { 205 } else { 256 },
    });
    let mut common = Common::new(timing, Some(sound), 6, 0x800, 180);
    if game != Game::Batman {
        common = common.idle_low();
    }
    if let Some(kept) = set.region("eeprom") {
        common.eeprom.load(kept);
    }
    let one = game == Game::OffTheWall;
    // ThunderJaws has its planes the other way round.
    let planes = |rom: &[u8]| match game {
        Game::ThunderJaws => Tiles::planar4(&rom.iter().map(|b| !b).collect::<Vec<u8>>()),
        _ => Tiles::inverted4(rom),
    };
    let mut objects = MotionObjects::new(
        if one { OFF_THE_WALL_MOTION } else { MOTION },
        timing.width,
        timing.height,
    );
    objects.offset = if game == Game::Batman { -1 } else { 0 };
    let board = Board {
        common,
        game,
        places: if one { &ONE_FIELD } else { &TWO_FIELDS },
        rom,
        ram: Box::new([0; 0x8000]),
        video: Box::new([0; 0x8000]),
        colors: Colors::new(0x800, irgb1555),
        vad: Vad::default(),
        bank: 0,
        latch: 0,
        second: (game == Game::ThunderJaws).then(Cpu::new),
        second_rom,
        second_runs: true,
        second_starts: true,
        guarded: 0,
        fetched: 0,
        dials: Default::default(),
        turned: [0, 0, 0xFF],
        ports: [0xFFFF; 2],
        tiles: if one {
            packed_halves(set.require_region("sprites")?)
        } else {
            planes(set.require_region("tiles")?)
        },
        sprites: if one { None } else { Some(planes(set.require_region("sprites")?)) },
        characters: set.region("chars").map(Tiles::alpha),
        objects,
        raster: Raster::new(&timing),
    };
    Ok(Box::new(Cabinet::new(set.desc, FAMILY_NAME, Cpu::new(), board)))
}

/// Off the Wall's tiles: two planes in each half, four pixels a byte of each.
fn packed_halves(rom: &[u8]) -> Tiles {
    let rom: Vec<u8> = rom.iter().map(|b| !b).collect();
    let half = rom.len() / 2 * 8;
    let layout = Layout {
        planes: &[half, half + 4, 0, 4],
        x: &[0, 1, 2, 3, 8, 9, 10, 11],
        y: &[0, 16, 32, 48, 64, 80, 96, 112],
        step: 128,
    };
    Tiles::decode(&rom, rom.len() / 32, &layout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batmans_objects_go_behind_what_has_a_higher_priority() {
        let object = |priority: u16| priority << PRIORITY_SHIFT | 0x152;
        let over = |p, o| Board::over(Game::Batman, p, o);
        assert_eq!(over(0x300, object(0)), 0x152);
        assert_eq!(over(0x3300, object(2)), 0x3300, "playfield priority 3 wins");
        assert_eq!(over(SECOND | 0x2200, object(1)), SECOND | 0x2200);
        assert_eq!(over(SECOND | 0x2208, object(1)), 0x152, "not its upper pens");
        assert_eq!(over(SECOND | 0x2200, object(2)), 0x152);
    }

    #[test]
    fn thunderjaws_objects_go_behind_upper_pens() {
        let over = |p, o| Board::over(Game::ThunderJaws, p, o);
        assert_eq!(over(0x1300, 0x152), 0x152);
        assert_eq!(over(0x1308, 0x152), 0x1308);
        assert_eq!(over(0x1308, 0x1152), 0x152);
        assert_eq!(over(0x300, 0x101), 0x300, "pen 1 of colour 0 is not drawn");
    }
}
