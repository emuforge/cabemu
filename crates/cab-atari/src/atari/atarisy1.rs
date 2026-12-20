//! Atari System 1 (1984): Marble Madness, Peter Pack Rat, Indiana Jones and the Temple of Doom,
//! Road Runner and RoadBlasters.
//!
//! A motherboard with a 68010 at 7.16 MHz, the video and the sound computer, and a cartridge with
//! the game's ROMs and what its controls need. The video has a playfield of 64 by 64 tiles, eight
//! banks of 64 linked motion objects, and characters.
//!
//! Ported from MAME 0.289's `atari/atarisy1.cpp` (BSD-3-Clause, Aaron Giles).

use cab_board::drive::{self, Drive, Shifter};
use cab_board::slapstic::Slapstic;
use cab_rom::{LoadedRomSet, Orientation, RomRegionDesc, RomSetDesc};
use cab_sched::AudioMixer;
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};

use super::atarisy1_roms::{INDYTEMP, MARBLE, PETERPAK, ROADBLST, ROADBLST_TILES, ROADRUNN};
use super::common::{Cabinet, Colors, Common, Machine, Raster, Timing, bus, merge, press};
use super::dial::{Dial, Feel};
use super::roms::{self, Title};
use super::sticks;
use super::sy1os::{self, Host, Os};
use super::sy1sound::SoundBoard;
use super::sy1video::{self, Graphics, Objects, WIDTH, next_timer};
use super::tiles::{Tiles, alpha_row, irgb4444};
use super::{sy1code, sy1font};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput};

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_system1";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari System 1 (68010 + 6502, YM2151, POKEY, TMS5220C)";

const TIMING: Timing = Timing::NTSC;

const fn set(
    shortname: &'static str,
    description: &'static str,
    year: &'static str,
    players: u8,
    buttons: u8,
    analog: bool,
    regions: &'static [RomRegionDesc],
) -> RomSetDesc {
    let title = Title { shortname, description, year, players, buttons, analog };
    RomSetDesc {
        bios: Some("atarisy1"),
        ..title.on(DRIVER_ID, TIMING.screen(Orientation::Horizontal), regions)
    }
}

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[
    RomSetDesc {
        uses_pointer: true,
        ..set("marble", "Marble Madness (set 1)", "1984", 2, 0, true, MARBLE)
    },
    set("peterpak", "Peter Pack Rat", "1984", 2, 2, false, PETERPAK),
    set("indytemp", "Indiana Jones and the Temple of Doom (set 1)", "1985", 2, 1, false, INDYTEMP),
    set("roadrunn", "Road Runner (rev 2)", "1985", 2, 1, true, ROADRUNN),
    set("roadblst", "Road Blasters (upright, rev 4)", "1987", 1, 4, true, ROADBLST),
];

/// What the player holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Panel {
    /// Marble Madness: a trackball for each of two players.
    Balls,
    /// Peter Pack Rat: a joystick, throw and jump.
    Rat,
    /// Indiana Jones: a joystick and the whip.
    Whip,
    /// Road Runner: an analog joystick and hop.
    Runner,
    /// RoadBlasters: a wheel, a pedal, lasers and the special weapon.
    Blaster,
}

struct Game {
    name: &'static str,
    slapstic: u8,
    panel: Panel,
    speech: bool,
    /// The cartridge interrupts at the line of a timer object.
    timers: bool,
}

const fn game(name: &'static str, slapstic: u8, panel: Panel, speech: bool, timers: bool) -> Game {
    Game { name, slapstic, panel, speech, timers }
}

static GAMES: &[Game] = &[
    game("marble", 103, Panel::Balls, false, false),
    game("peterpak", 107, Panel::Rat, false, false),
    game("indytemp", 105, Panel::Whip, true, false),
    game("roadrunn", 108, Panel::Runner, true, true),
    game("roadblst", 110, Panel::Blaster, true, true),
];

/// Where things are in the video RAM, in words.
const OBJECT_RAM: usize = 0x1000;
const ALPHA_RAM: usize = 0x1800;
/// The 68010's own RAM is kept behind it.
const WORK_RAM: usize = 0x2000;
const RAM_WORDS: usize = 0x3000;

/// How the trackballs answer: counts a frame. The marble hardly gains from more than 24. A finger's
/// way across the picture's height counts as much as the same way across its width.
const BALL: [Feel; 2] = {
    let across = Feel { full: 24 * 256, least: 64, tap: 3 * 256, mouse: 900 };
    [across, Feel { mouse: 675, ..across }]
};

/// Cycles of the 68010 from a conversion's start to its end: the ADC0809 takes 64 of its clocks,
/// an eighth of the 68010's, and two to start.
const CONVERSION: u64 = 66 * 8;

/// The ADC0809 on a cartridge, whose end of a conversion interrupts. An input that nothing is
/// connected to reads `$FF`.
#[derive(Clone, Debug)]
struct Converter {
    inputs: [u8; 8],
    /// The input that is converted.
    chosen: u8,
    /// The last result, and whether the next one is still to come, and when.
    result: u8,
    busy: bool,
    ready_at: u64,
}

impl Converter {
    /// The last result at cycle `at`: what was on its input when the conversion ended.
    fn result(&mut self, at: u64) -> u8 {
        if self.busy && at >= self.ready_at {
            self.busy = false;
            self.result = self.inputs[usize::from(self.chosen & 7)];
        }
        self.result
    }

    /// Starts the conversion of input `n`.
    fn start(&mut self, n: u8, at: u64) {
        self.result(at);
        self.chosen = n;
        self.busy = true;
        self.ready_at = at + CONVERSION;
    }

    /// The controls move at cycle `at`.
    fn set(&mut self, inputs: [u8; 8], at: u64) {
        self.result(at);
        self.inputs = inputs;
    }
}

impl Stateful for Converter {
    fn state(&mut self, io: &mut StateIo) {
        self.inputs.state(io);
        self.chosen.state(io);
        self.result.state(io);
        self.busy.state(io);
        self.ready_at.state(io);
    }
}

/// A System 1 motherboard with a cartridge.
struct Board {
    common: Common,
    game: &'static Game,
    /// Our own motherboard program, when the player has no `atarisy1` set.
    os: Option<Os>,
    rom: Vec<u16>,
    slapstic: Slapstic,
    /// The word that the 68010 has fetched ahead.
    ahead: u32,
    ram: Box<[u16; RAM_WORDS]>,
    colors: Colors,
    sound: SoundBoard,
    graphics: Graphics,
    characters: Tiles,
    objects: Objects,
    raster: Raster,
    converter: Converter,
    /// What the controls put on the converter's inputs in this frame.
    levels: [u8; 8],
    x_scroll: u16,
    /// The vertical scroll register, and what the line counter adds to it in this picture.
    y_scroll: u16,
    top: i32,
    /// The playfield's pens that hide motion objects.
    pens: u16,
    /// The control register: sound reset, object bank, tile bank.
    control: u8,
    /// The line of the next timer object, and whether its interrupt is on.
    timer: Option<i32>,
    timed: bool,
    /// The start and fire switches, as the port has them.
    switches: u16,
    balls: [[Dial; 2]; 2],
    /// The trackballs' positions, across and down, and the counters as the last read left them;
    /// or the wheel.
    turned: [[u8; 2]; 2],
    counters: [[u8; 2]; 2],
}

/// What the ROMs hold.
struct Parts<'a> {
    program: Vec<u16>,
    sound: &'a [u8],
    tiles: &'a [u8],
    proms: &'a [u8],
    characters: &'a [u8],
}

/// What an address is.
enum Place {
    Rom(usize),
    Protected(usize),
    /// The video RAM or the 68010's own, as [`Board::ram`] has them.
    Ram(usize),
    Color(usize),
    /// Everything else, by its upper half.
    Io(u32),
}

impl Board {
    fn new(game: &'static Game, parts: Parts<'_>) -> Self {
        let graphics = if game.panel == Panel::Blaster {
            Graphics::new(&spread(parts.tiles), parts.proms)
        } else {
            Graphics::new(parts.tiles, parts.proms)
        };
        let mut rom = parts.program;
        let ours = rom[..0x4000].iter().all(|&w| w == 0);
        if ours {
            rom[..0x4000].copy_from_slice(&sy1code::program());
        }
        let font = parts.characters.iter().all(|&b| b == 0).then(sy1font::rom);
        Self {
            common: Common::new(TIMING, None, 6, 0x200, 8).idle_low(),
            game,
            os: ours.then(Os::default),
            rom,
            slapstic: Slapstic::new(game.slapstic),
            ahead: 0,
            ram: Box::new([0; RAM_WORDS]),
            colors: Colors::new(0x400, irgb4444),
            sound: SoundBoard::new(parts.sound.to_vec(), game.speech),
            graphics,
            characters: Tiles::alpha(font.as_deref().unwrap_or(parts.characters)),
            objects: Objects::default(),
            raster: Raster::new(&TIMING),
            converter: Converter {
                inputs: [0xFF; 8],
                chosen: 0,
                result: 0,
                busy: false,
                ready_at: 0,
            },
            levels: [0xFF; 8],
            x_scroll: 0,
            y_scroll: 0,
            top: 0,
            pens: 0,
            control: 0,
            timer: None,
            timed: false,
            switches: 0xFF2F,
            balls: Default::default(),
            turned: [[0; 2]; 2],
            counters: [[0; 2]; 2],
        }
    }

    #[inline(always)]
    fn place(a: u32) -> Place {
        let word = |m: u32| ((a & m) >> 1) as usize;
        match a >> 16 & 0xFF {
            0x00..=0x07 => Place::Rom(word(0x7_FFFF)),
            0x08 if a & 0x8000 == 0 => Place::Protected(word(0x1FFF)),
            0x40 if a & 0xE000 == 0 => Place::Ram(WORK_RAM | word(0x1FFF)),
            0xA0 if a & 0xC000 == 0 => Place::Ram(word(0x3FFF)),
            0xB0 if a & 0xF800 == 0 => Place::Color(word(0x7FF)),
            page => Place::Io(page),
        }
    }

    /// The chip that guards the protected ROM sees every address. The access that changes the bank
    /// still reads the old one.
    #[inline(always)]
    fn guard(&mut self, a: u32) {
        let inside = a & 0xFF_8000 == 0x08_0000;
        if inside || self.slapstic.listens() {
            self.slapstic.access(a >> 1, inside);
        }
    }

    /// The bank of the objects' RAM that is shown.
    fn bank(&self) -> usize {
        OBJECT_RAM | usize::from(self.control >> 3 & 7) << 8
    }

    fn catch_up(&mut self, at: u64) {
        self.sound.run(TIMING.sound(at));
        if self.sound.waiting().1 {
            self.common.irqs.raise(6, at);
        }
    }

    /// An access to the converter starts another conversion; A4 turns its interrupt off.
    fn convert(&mut self, a: u32, at: u64) {
        self.converter.start((a >> 1 & 7) as u8, at);
        self.common.irqs.clear(2);
        if a & 0x10 == 0 {
            self.common.irqs.raise(2, self.converter.ready_at);
        }
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, page: u32, a: u32, at: u64) -> u16 {
        match page {
            sy1os::PAGE => {
                let switch = self.common.service;
                self.os.as_mut().map_or(0, |os| os.read(a, switch, at))
            }
            0x2E => u16::from(self.timed) << 7,
            0xF0 => u16::from(self.common.eeprom.read((a >> 1 & 0x1FF) as usize)),
            0xF2 => {
                let (player, axis) = ((a >> 2 & 1) as usize, (a >> 1 & 1) as usize);
                match self.game.panel {
                    Panel::Balls => {
                        // The balls stand at 45 degrees, so each counter sees both ways.
                        if axis == 0 {
                            let [x, y] = self.turned[player];
                            self.counters[player] =
                                [y.wrapping_sub(x), 0u8.wrapping_sub(x).wrapping_sub(y)];
                        }
                        u16::from(self.counters[player][axis])
                    }
                    Panel::Blaster => u16::from(self.turned[0][0]),
                    _ => 0xFF,
                }
            }
            0xF4 if self.game.panel == Panel::Balls => 0xFF,
            0xF4 => {
                let v = self.converter.result(at);
                self.convert(a, at);
                u16::from(v)
            }
            0xF6 => {
                self.catch_up(at);
                self.switches
                    | u16::from(!self.common.vblank(at)) << 4
                    | u16::from(!self.common.service) << 6
                    | u16::from(self.sound.waiting().0) << 7
            }
            0xFC => {
                self.catch_up(at);
                self.common.irqs.clear(6);
                u16::from(self.sound.take_answer())
            }
            _ => 0,
        }
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, page: u32, a: u32, v: u16, mask: u16, at: u64) {
        let low = mask & 0xFF != 0;
        match page {
            sy1os::PAGE => self.ask_os(a, v, at),
            0x80 => {
                let new = merge(self.x_scroll, v, mask);
                if new != self.x_scroll {
                    self.draw_before(at, 0);
                    self.x_scroll = new;
                }
            }
            0x82 => {
                // The counter takes the value, and goes on from it with the next line.
                self.draw_before(at, 0);
                self.y_scroll = merge(self.y_scroll, v, mask);
                let line = self.common.line(at);
                let drawn = if line < TIMING.height as i32 { line + 1 } else { 0 };
                self.top = i32::from(self.y_scroll) - drawn;
            }
            0x84 => {
                let new = merge(self.pens, v, mask);
                if new != self.pens {
                    self.draw_before(at, 0);
                    self.pens = new;
                }
            }
            0x86 if low => self.set_control(v as u8, at),
            0x88 if low => self.common.kick(),
            0x8A if low => self.common.irqs.clear(4),
            0x8C if low => self.common.eeprom.unlock(),
            0xF0 if low => self.common.eeprom.write((a >> 1 & 0x1FF) as usize, v as u8),
            0xF4 if low && self.game.panel != Panel::Balls => self.convert(a, at),
            0xF8 | 0xFE if low => {
                self.catch_up(at);
                self.sound.command(v as u8);
            }
            _ => {}
        }
    }

    /// Our motherboard program's code calls a routine, with the upper and the lower half of its stack
    /// pointer, or says how the controls stand.
    fn ask_os(&mut self, a: u32, v: u16, at: u64) {
        let Some(mut os) = self.os.take() else { return };
        let offset = a & 0xFFE;
        let mut side = Side { board: self, at };
        if offset == sy1os::CONTROLS {
            os.set_controls(v, &mut side);
        } else if offset < sy1os::BUSY && offset & 2 != 0 {
            os.call(offset >> 2, 0x40_0000 | u32::from(v & 0x1FFF), at, &mut side);
        }
        self.os = Some(os);
    }

    fn set_control(&mut self, v: u8, at: u64) {
        let changed = self.control ^ v;
        if changed & 0x80 != 0 {
            self.catch_up(at);
            self.sound.hold(v & 0x80 == 0);
            if v & 0x80 == 0 {
                self.common.irqs.clear(6);
            }
        }
        if changed & 0x3C != 0 {
            self.draw_before(at, 0);
        }
        self.control = v;
        self.find_timer(self.common.line(at));
    }

    fn find_timer(&mut self, line: i32) {
        if self.game.timers {
            let bank = self.bank();
            self.timer = next_timer(&self.ram[bank..bank + 0x100], line);
        }
    }

    #[inline(always)]
    fn read(&mut self, a: u32, at: u64) -> u16 {
        let v = self.peek(a, at);
        self.guard(a);
        v
    }

    /// A word of the program. The 68010 is always one word ahead of what it runs, so the next word
    /// is on the bus before what this instruction reads, and the slapstic's sequences count on it.
    #[inline(always)]
    fn fetch(&mut self, a: u32, at: u64) -> u16 {
        let v = self.peek(a, at);
        if a != self.ahead {
            self.guard(a);
        }
        self.ahead = a.wrapping_add(2);
        self.guard(self.ahead);
        v
    }

    #[inline(always)]
    fn peek(&mut self, a: u32, at: u64) -> u16 {
        match Self::place(a) {
            Place::Rom(i) => self.rom[i],
            Place::Protected(i) => self.rom[0x4_0000 | self.slapstic.bank() << 12 | i],
            Place::Ram(i) => self.ram[i],
            Place::Color(i) => self.colors.ram[i],
            Place::Io(page) => self.io_read(page, a, at),
        }
    }

    /// Writes the bits of `v` that `mask` covers.
    #[inline(always)]
    fn write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        self.guard(a);
        match Self::place(a) {
            Place::Ram(i) => {
                let new = merge(self.ram[i], v, mask);
                if i & !0xFF == self.bank() && new != self.ram[i] {
                    self.change_object(i, new, at);
                }
                self.ram[i] = new;
            }
            Place::Color(i) => {
                let new = merge(self.colors.ram[i], v, mask);
                if new != self.colors.ram[i] {
                    self.draw_before(at, 1);
                    self.colors.set(i, new);
                }
            }
            Place::Io(page) => self.io_write(page, a, v, mask, at),
            _ => {}
        }
    }

    /// Word `i` of the objects that are shown becomes `new`. The video draws a line's objects into
    /// its buffer while it shows the line before.
    fn change_object(&mut self, i: usize, new: u16, at: u64) {
        let (word, old) = (i >> 6 & 3, self.ram[i]);
        let timer = match word {
            0 => self.ram[i | 0x40] == sy1video::TIMER,
            1 => new == sy1video::TIMER || old == sy1video::TIMER,
            _ => false,
        };
        if timer {
            self.ram[i] = new;
            self.find_timer(self.common.line(at));
        } else {
            self.draw_before(at, -2);
        }
    }

    const fn quiet(&self, a: u32) -> bool {
        a >> 23 & 1 == 0 && a >> 16 & 0xFF != sy1os::PAGE || a >> 21 & 3 == 1
    }

    #[inline(always)]
    fn pure(&self, a: u32) -> bool {
        !self.slapstic.listens() && matches!(Self::place(a), Place::Rom(_) | Place::Ram(_))
    }
}

bus!(Board; fetch);

/// The board at a cycle, as our motherboard program has it.
struct Side<'a> {
    board: &'a mut Board,
    at: u64,
}

impl Host for Side<'_> {
    fn byte(&self, a: u32) -> u8 {
        let b = &*self.board;
        let w = match Board::place(a & 0xFF_FFFE) {
            Place::Rom(i) => b.rom[i],
            Place::Protected(i) => b.rom[0x4_0000 | b.slapstic.bank() << 12 | i],
            Place::Ram(i) => b.ram[i],
            _ => 0,
        };
        w.to_be_bytes()[a as usize & 1]
    }

    fn set_byte(&mut self, a: u32, v: u8) {
        if let Place::Ram(i) = Board::place(a & 0xFF_FFFE) {
            let mask = if a & 1 == 0 { 0xFF00 } else { 0x00FF };
            self.board.ram[i] = merge(self.board.ram[i], u16::from(v) * 0x101, mask);
        }
    }

    fn cell(&mut self, i: usize) -> &mut u16 {
        &mut self.board.ram[ALPHA_RAM | i & 0x7FF]
    }

    fn saved(&self, i: usize) -> u8 {
        self.board.common.eeprom.data().get(i).copied().unwrap_or(0)
    }

    fn save(&mut self, i: usize, v: u8) {
        self.board.common.eeprom.unlock();
        self.board.common.eeprom.write(i, v);
    }

    fn send(&mut self, v: u8) -> bool {
        self.board.catch_up(self.at);
        let free = !self.board.sound.waiting().0;
        if free {
            self.board.sound.command(v);
        }
        free
    }

    fn answer(&mut self) -> u8 {
        self.board.catch_up(self.at);
        self.board.common.irqs.clear(6);
        self.board.sound.take_answer()
    }

    fn control(&mut self, v: u8) {
        self.board.set_control(v, self.at);
    }

    fn switches(&mut self) -> u16 {
        self.board.io_read(0xF6, 0, self.at)
    }

    fn color(&mut self, i: usize, v: u16) {
        self.board.colors.set(i, v);
    }

    fn wipe(&mut self) {
        self.board.ram.fill(0);
        for i in 0..0x400 {
            self.board.colors.set(i, 0);
        }
        self.board.set_control(0, self.at);
        // A conversion that the tests began does not interrupt a cartridge that starts.
        self.board.common.irqs.clear(2);
        self.board.common.irqs.clear(4);
        self.board.common.kick();
    }

    fn clear_picture(&mut self) {
        let b = &mut *self.board;
        b.ram[..ALPHA_RAM].fill(0);
        for i in 0x100..0x400 {
            b.colors.set(i, 0);
        }
        (b.x_scroll, b.y_scroll, b.top) = (0, 0, 0);
    }

    fn acknowledge(&mut self) {
        self.board.common.irqs.clear(4);
        self.board.common.kick();
    }
}

impl Machine for Board {
    const STATE: ([u8; 4], u32) = (*b"ASY1", 1);
    /// The sound computer keeps within half a line of the 68010.
    const SLICES: u64 = 2;

    fn run_second(&mut self, until: u64) {
        self.catch_up(until);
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
        let coin = |p: usize| u8::from(input.pads[p].has(ArcadePad::COIN));
        let test = u8::from(input.service_active) << 7;
        self.sound.set_switches(0x87 ^ (coin(0) | coin(1) << 1 | test));
        let one = press(input, 0, 0xFF2F, &[(1, ArcadePad::START)]);
        let both = press(input, 1, one, &[(2, ArcadePad::START)]);
        match self.game.panel {
            Panel::Balls => {
                for (p, (ball, at)) in self.balls.iter_mut().zip(&mut self.turned).enumerate() {
                    let way = |more, less| {
                        i32::from(input.pads[p].has(more)) - i32::from(input.pads[p].has(less))
                    };
                    let (dx, dy) =
                        if p == 0 { (input.pointer.dx, input.pointer.dy) } else { (0.0, 0.0) };
                    let [x, y, ..] = input.axes[p].map(i32::from);
                    let across = way(ArcadePad::RIGHT, ArcadePad::LEFT);
                    let down = way(ArcadePad::DOWN, ArcadePad::UP);
                    at[0] = at[0].wrapping_add(ball[0].roll(x, across, dx, BALL[0]) as u8);
                    at[1] = at[1].wrapping_add(ball[1].roll(-y, down, dy, BALL[1]) as u8);
                }
                let one = press(input, 0, both, &[(1, ArcadePad::BTN1)]);
                self.switches = press(input, 1, one, &[(2, ArcadePad::BTN1)]);
            }
            Panel::Rat => {
                self.joystick(input);
                let one = press(
                    input,
                    0,
                    both,
                    &[(4, ArcadePad::BTN1), (1, ArcadePad::BTN2), (1, ArcadePad::BTN3)],
                );
                self.switches = press(
                    input,
                    1,
                    one,
                    &[(4, ArcadePad::BTN1), (2, ArcadePad::BTN2), (2, ArcadePad::BTN3)],
                );
            }
            Panel::Whip => {
                self.joystick(input);
                // The right button whips, and chooses three lives for one coin; the left one
                // whips, and chooses seven for two.
                let buttons = [(2, ArcadePad::BTN1), (1, ArcadePad::BTN2), (1, ArcadePad::BTN3)];
                let one = press(input, 0, both, &buttons);
                self.switches = press(input, 1, one, &buttons);
            }
            Panel::Runner => {
                // The players take turns at one joystick, and either gamepad is it.
                let (x, y) = match sticks::volts(input, 0) {
                    (0x80, 0x80) => sticks::volts(input, 1),
                    pushed => pushed,
                };
                self.levels[6] = y;
                self.levels[7] = 0u8.wrapping_sub(x);
                let one = press(input, 0, both, &[(1, ArcadePad::BTN1)]);
                self.switches = press(input, 1, one, &[(2, ArcadePad::BTN1)]);
            }
            Panel::Blaster => {
                let drive = Drive::read(input, 0);
                self.turned[0][0] = drive.steer_in(0x7F, 0x01);
                // The pedal starts the game.
                let start = input.pads[0].has(ArcadePad::START);
                self.levels[2] = if start { 0xFF } else { drive.gas };
                let [x, y, b, l2] = drive.extra;
                let mut v = 0xFF2F;
                if y || l2 {
                    v &= !1;
                }
                if x || b {
                    v &= !2;
                }
                self.switches = v;
            }
        }
    }

    fn line(&mut self, y: i32, at: u64) {
        if y == TIMING.height as i32 {
            self.converter.set(self.levels, at);
            self.common.irqs.raise(4, at);
        }
        if std::mem::take(&mut self.timed) {
            self.common.irqs.clear(3);
        }
        if self.timer == Some(y) {
            self.timed = true;
            self.common.irqs.raise(3, at);
            self.find_timer(y);
        }
        if y == 0 {
            self.top = i32::from(self.y_scroll);
        }
        // The motion objects are read as the beam comes to them.
        if y & 63 == 0 {
            self.draw_to(y - 1);
        }
    }

    /// Draws the lines up to `last` as the registers and the RAM stand.
    fn draw_to(&mut self, last: i32) {
        let Some((first, last)) = self.raster.take(last) else { return };
        let bank = self.bank();
        self.objects.draw(&self.ram[bank..bank + 0x100], &self.graphics, (first, last));
        let scroll = usize::from(self.x_scroll & 0x1FF);
        let tile_bank = usize::from(self.control >> 2 & 1);
        let mut line = [0u16; WIDTH];
        let ram = &self.ram;
        for y in first..=last {
            let row = (y + self.top) as usize & 0x1FF;
            self.graphics.playfield(&mut line, &ram[..0x1000], scroll, row, tile_bank);
            if let Some(objects) = self.objects.row(y as usize) {
                sy1video::merge(&mut line, objects, self.pens);
            }
            let characters = &ram[ALPHA_RAM + (y as usize >> 3 << 6)..][..64];
            alpha_row(&mut line, &self.characters, y as usize & 7, |n| {
                let v = characters[n];
                (u32::from(v & 0x3FF), (v >> 10 & 7) << 2, v & 0x2000 != 0)
            });
            self.raster.put(y, &line, &self.colors.rgba);
        }
    }

    fn end_sound(&mut self, at: u64, mixer: &mut AudioMixer, render: bool) {
        self.sound.end_frame(TIMING.sound(at), mixer, render);
    }

    fn restart(&mut self) {
        self.slapstic.reset();
        if let Some(os) = &mut self.os {
            os.reset();
        }
        self.sound.hold(true);
        self.control = 0;
        self.timer = None;
        self.timed = false;
    }

    fn clear(&mut self) {
        self.ram.fill(0);
        self.sound.clear();
    }

    fn state(&mut self, io: &mut StateIo) {
        self.slapstic.state(io);
        self.ahead.state(io);
        self.ram.state(io);
        self.colors.state(io);
        self.sound.state(io);
        self.converter.state(io);
        self.x_scroll.state(io);
        self.y_scroll.state(io);
        self.top.state(io);
        self.pens.state(io);
        self.control.state(io);
        self.timer.state(io);
        self.timed.state(io);
        self.switches.state(io);
        for b in self.balls.iter_mut().flatten() {
            b.state(io);
        }
        self.turned.state(io);
        self.counters.state(io);
        let ours = self.os.is_some();
        let mut saved = ours;
        saved.state(io);
        if saved != ours {
            io.fail("the state is of the board with another motherboard program");
        } else if let Some(os) = &mut self.os {
            os.state(io);
        }
    }

    fn ram(&self) -> &[u16] {
        &self.ram[..]
    }

    fn hints(&self) -> Vec<ControlHint> {
        match self.game.panel {
            Panel::Balls => vec![
                ("Left stick, D-pad, mouse", "roll the marble: the further, the faster"),
                ("A", "start"),
            ],
            Panel::Rat => {
                vec![("Left stick, D-pad", "run, climb"), ("A", "jump"), ("B or X", "throw, start")]
            }
            Panel::Whip => vec![
                ("Left stick, D-pad", "walk, aim the whip"),
                ("A", "whip; 3 lives for 1 coin"),
                ("B or X", "whip; 7 lives for 2 coins"),
            ],
            Panel::Runner => {
                vec![("Left stick", "run: the further, the faster"), ("A", "hop, start")]
            }
            Panel::Blaster => drive::hints(
                Shifter::None,
                false,
                &["lasers", "special weapon", "lasers", "special weapon"],
            ),
        }
    }
}

impl Board {
    /// Puts the joystick's switches on the converter's first inputs. The two players take turns at
    /// one joystick, and either gamepad is it.
    fn joystick(&mut self, input: &FrameInput) {
        let ways = [ArcadePad::RIGHT, ArcadePad::LEFT, ArcadePad::DOWN, ArcadePad::UP];
        for (v, way) in self.levels.iter_mut().zip(ways) {
            *v = if input.pads[0].has(way) || input.pads[1].has(way) { 0xF0 } else { 0 };
        }
    }
}

/// Puts RoadBlasters' 32 KiB pieces of graphics in their places, as the board's chips select them.
fn spread(rom: &[u8]) -> Vec<u8> {
    let mut out = vec![0xFF; rom.len()];
    for (piece, &to) in rom.as_chunks::<0x8000>().0.iter().zip(&ROADBLST_TILES) {
        out[usize::from(to) * 0x8000..][..0x8000].copy_from_slice(piece);
    }
    out
}

/// Makes the board for a loaded set.
///
/// # Errors
/// When the set is no game of the board, or a region is missing.
pub fn create_driver(
    set: &LoadedRomSet,
    _config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let name = set.desc.parent.unwrap_or(set.desc.shortname);
    let game = GAMES.iter().find(|g| g.name == name).ok_or("not a System 1 game")?;
    let parts = Parts {
        program: roms::program(set, &[])?,
        sound: set.require_region("audiocpu")?,
        tiles: set.require_region("tiles")?,
        proms: set.require_region("proms")?,
        characters: set.require_region("alpha")?,
    };
    let board = Board::new(game, parts);
    Ok(Box::new(Cabinet::new(set.desc, FAMILY_NAME, Cpu::new_68010(), board)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board(name: &str) -> Board {
        let game = GAMES.iter().find(|g| g.name == name).unwrap();
        let parts = Parts {
            program: vec![0; 0x4_4000],
            sound: &[],
            tiles: &[],
            proms: &[0; 0x400],
            characters: &[0; 0x2000],
        };
        Board::new(game, parts)
    }

    /// What the converter gives for its input `n`, with the controls `input`.
    fn converted(b: &mut Board, input: &FrameInput, n: u32) -> u16 {
        b.input(input);
        b.line(240, 1_000);
        b.read(0xF4_0000 + n * 2, 1_000);
        b.read(0xF4_0000, 1_000 + CONVERSION)
    }

    #[test]
    fn a_trackball_turns_both_of_its_counters() {
        let mut b = board("marble");
        let mut input = FrameInput::default();
        b.input(&input);
        assert_eq!((b.read(0xF2_0000, 0), b.read(0xF2_0002, 0)), (0, 0));
        input.axes[0] = [32767, 0, 0, 0];
        b.input(&input);
        assert_eq!((b.read(0xF2_0000, 0), b.read(0xF2_0002, 0)), (0xE8, 0xE8), "right");
        input.axes[0] = [0, -32767, 0, 0];
        b.input(&input);
        assert_eq!(b.read(0xF2_0002, 0), 0xE8, "the read of the first counter takes both");
        assert_eq!((b.read(0xF2_0000, 0), b.read(0xF2_0002, 0)), (0, 0xD0), "down");
        assert_eq!(b.read(0xF2_0004, 0), 0, "the other ball lies still");
    }

    #[test]
    fn the_stick_by_itself_runs_steers_and_drives() {
        let mut input = FrameInput::default();
        let mut b = board("roadrunn");
        assert_eq!((converted(&mut b, &input, 6), converted(&mut b, &input, 7)), (0x80, 0x80));
        input.axes[0] = [32767, 32767, 0, 0];
        assert_eq!((converted(&mut b, &input, 6), converted(&mut b, &input, 7)), (0x10, 0x10));
        let mut b = board("roadblst");
        b.input(&FrameInput::default());
        assert_eq!(b.read(0xF2_0000, 0), 0x40);
        b.input(&input);
        assert_eq!(b.read(0xF2_0000, 0), 1);
        input.triggers[0][1] = 255;
        assert_eq!(converted(&mut b, &input, 2), 0xFF);
        assert_eq!(converted(&mut b, &FrameInput::default(), 2), 0);
    }

    #[test]
    fn the_end_of_a_conversion_interrupts_when_a4_is_low() {
        let mut b = board("peterpak");
        b.write(0xF4_0000, 0, 0xFF, 100);
        assert_eq!(b.common.ipl(100 + CONVERSION), 0);
        assert_eq!(b.common.ipl(101 + CONVERSION), 2);
        b.write(0xF4_0010, 0, 0xFF, 1_000);
        assert_eq!(b.common.ipl(1_000 + 2 * CONVERSION), 0);
    }

    #[test]
    fn a_timer_object_interrupts_for_a_line_where_the_cartridge_can() {
        for (name, level) in [("roadrunn", 3), ("marble", 0)] {
            let mut b = board(name);
            b.write(0xA0_2000, ((256 - 101 - 8) as u16) << 5, 0xFFFF, 0);
            b.write(0xA0_2080, sy1video::TIMER, 0xFFFF, 0);
            b.line(99, 900);
            assert_eq!(b.common.ipl(901), 0);
            b.line(100, 1_000);
            assert_eq!(
                (b.common.ipl(1_001), b.read(0x2E_0000, 0)),
                (level, (u16::from(level) / 3) << 7)
            );
            b.line(101, 1_500);
            assert_eq!((b.common.ipl(1_501), b.read(0x2E_0000, 0)), (0, 0));
        }
    }

    #[test]
    fn the_vertical_counter_goes_on_from_what_is_written_in_the_picture() {
        let mut b = board("marble");
        // Cycle 0 is the start of line 240, so this is in line 10.
        let at = 32 * TIMING.line + 5;
        b.write(0x82_0000, 100, 0xFFFF, at);
        assert_eq!(11 + b.top, 100);
        b.line(0, 0);
        assert_eq!(b.top, 100);
    }

    #[test]
    fn the_slapstic_hears_the_word_that_the_68010_fetches_ahead() {
        let mut b = board("indytemp");
        // The alternate sequence of chip 105 for bank 1, with the program in the protected ROM: the
        // word ahead is the first step, two reads are the next ones, and another word is the last.
        b.read(0x08_0000, 0);
        b.fetch(0x08_0078, 0);
        b.read(0x08_0124, 0);
        b.read(0x08_014A, 0);
        b.fetch(0x08_007A, 0);
        b.fetch(0x08_0036, 0);
        assert_eq!(b.slapstic.bank(), 1);
    }

    #[test]
    fn the_saved_layout_is_the_first_one() {
        let mut probe = StateIo::probe();
        board("indytemp").state(&mut probe);
        assert_eq!(probe.shape_hash(), 0xC645_DACB_FB74_4EC3);
    }
}
