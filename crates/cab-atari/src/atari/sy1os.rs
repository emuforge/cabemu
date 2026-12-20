//! Our own program for System 1's motherboard, which stands in for the set `atarisy1`.
//!
//! A cartridge calls the motherboard through a table of jumps from `$100` on, with its arguments as
//! longwords on the stack, and takes the answer from D0. Here each entry is a short piece of 68010
//! code that hands the stack pointer to a routine in Rust ([`Os::call`]) and waits for as long as the
//! routine says. The interrupts and the start go through the table at the cartridge's own start,
//! `$10000`.
//!
//! What a routine does follows from the five cartridges' calls: what they pass, what they do with the
//! answer, and what their own code does beside it. `docs/hw/wave5-atari-system1.md` has it for
//! each one, with what is a guess. The times are estimates.

use std::collections::VecDeque;

use forge_state::{StateIo, Stateful, state_enum};

use super::{sy1font, sy1service};

/// Where the code hands over: a longword write of the stack pointer to `PORT + 4 * n` calls routine
/// `n`. The motherboard has nothing at this address.
pub const PAGE: u32 = 0x2F;
pub(super) const PORT: u32 = PAGE << 16;
/// A word that is not 0 while the routine goes on, and then its answer.
pub const BUSY: u32 = 0x400;
/// The answer.
pub const ANSWER: u32 = 0x402;
/// A word that is not 0 while the tests have the board.
pub const TESTING: u32 = 0x406;
/// A word that is not 0 when the self-test switch is on.
pub const SWITCH: u32 = 0x408;
/// A word that is not 0 when the cartridge can say how its controls stand, which the code then writes
/// back here.
pub const CONTROLS: u32 = 0x40A;

/// The calls of the table: 36 from `$100`, and after the data more from `$200`.
pub(super) const CALLS: u32 = 51;
/// Where call `n` is.
pub(super) const fn address(n: u32) -> u32 {
    if n < 36 { 0x100 + n * 6 } else { 0x200 + (n - 36) * 6 }
}
/// The sound computer's interrupt, which the cartridges leave to us.
pub(super) const ANSWERED: u32 = (0x17E - 0x100) / 6;
/// The calls that no cartridge can make: the start, the vertical blank in the tests, a page of the
/// tests.
pub(super) const START: u32 = 64;
pub(super) const BLANK: u32 = 65;
pub(super) const PAGES: u32 = 66;

/// The top of the stack, and of what a cartridge may use.
pub(super) const STACK: u32 = 0x40_1F00;
/// Words that a cartridge shares with the motherboard: whether a text goes on past a mark, the joystick
/// or trackball as switches (its address is at `$1E0`), one that each vertical blank sets in the tests
/// (its address is at `$1E4`), and a longword that counts them.
const GO_ON: u32 = 0x40_1F00;
pub(super) const WAYS: u32 = 0x40_1F20;
pub(super) const TICK: u32 = 0x40_1F22;
const FRAMES: u32 = 0x40_1FF8;
/// Where a cartridge reads the high scores.
const SCORE_PLACES: u32 = 0x40_1F30;

/// The cartridge's jumps and data.
pub(super) const CARTRIDGE: u32 = 0x1_0000;
const NUMBER: u32 = CARTRIDGE + 0x6E;
const OPTIONS: u32 = CARTRIDGE + 0x70;
/// The jump to its routine that gives its controls as a word.
const CONTROLS_SLOT: u32 = CARTRIDGE + 0x42;

/// The board as the routines see it.
pub trait Host {
    /// A byte of the program or the RAM.
    fn byte(&self, a: u32) -> u8;
    /// Changes a byte of the RAM.
    fn set_byte(&mut self, a: u32, v: u8);
    /// A word of the characters, by its number.
    fn cell(&mut self, i: usize) -> &mut u16;
    /// A byte of the EEPROM.
    fn saved(&self, i: usize) -> u8;
    /// Changes a byte of the EEPROM.
    fn save(&mut self, i: usize, v: u8);
    /// Gives the sound computer a command, unless the last one still waits.
    fn send(&mut self, v: u8) -> bool;
    /// Takes the sound computer's answer.
    fn answer(&mut self) -> u8;
    /// Writes the control register.
    fn control(&mut self, v: u8);
    /// The switches, as the 68010 reads them.
    fn switches(&mut self) -> u16;
    /// Sets a colour.
    fn color(&mut self, i: usize, v: u16);
    /// Clears the memories, as the tests at power on leave them.
    fn wipe(&mut self);
    /// Clears the playfield, the objects and the scroll registers.
    fn clear_picture(&mut self);
    /// Ends the vertical blank's interrupt and keeps the board running.
    fn acknowledge(&mut self);
}

pub(super) fn word(h: &dyn Host, a: u32) -> u16 {
    u16::from_be_bytes([h.byte(a), h.byte(a + 1)])
}

fn long(h: &dyn Host, a: u32) -> u32 {
    u32::from(word(h, a)) << 16 | u32::from(word(h, a + 2))
}

pub(super) fn set_word(h: &mut dyn Host, a: u32, v: u16) {
    for (i, b) in v.to_be_bytes().into_iter().enumerate() {
        h.set_byte(a + i as u32, b);
    }
}

fn set_long(h: &mut dyn Host, a: u32, v: u32) {
    set_word(h, a, (v >> 16) as u16);
    set_word(h, a + 2, v as u16);
}

/// What a text does by itself after it was asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Way {
    /// It comes and goes.
    #[default]
    Blink,
    /// It goes after a while.
    Expire,
    /// Its letters come one by one.
    Type,
    /// It moves up.
    Climb,
}

state_enum!(Way { Blink, Expire, Type, Climb });

/// A text that does something by itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Timed {
    /// The structure that the cartridge named.
    text: u32,
    attr: u16,
    way: Way,
    /// Frames between two steps, and to the next one.
    every: u32,
    left: u32,
    /// Steps so far: letters, rows, or whether it is gone.
    step: u32,
}

impl Stateful for Timed {
    fn state(&mut self, io: &mut StateIo) {
        self.text.state(io);
        self.attr.state(io);
        self.way.state(io);
        self.every.state(io);
        self.left.state(io);
        self.step.state(io);
    }
}

/// What the sound computer was asked last, whose answer comes next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Asked {
    #[default]
    Nothing,
    Coins,
    /// For a cartridge.
    Game,
}

state_enum!(Asked { Nothing, Coins, Game });

/// A call until the 68010 has its answer: its number, its stack pointer, the cycle that it ends at,
/// and the answer.
type Running = (u8, u32, (u64, u32));

/// The most texts that do something at once.
const TEXTS: usize = 40;
/// The most commands and answers that wait.
const QUEUE: usize = 16;
/// Frames that the sound computer has for an answer.
const PATIENCE: u8 = 12;
/// Its command that asks for the coins: two bits for each slot, which count.
const COINS: u8 = 3;
/// A credit, in the parts that coins add.
const CREDIT: i32 = 12;
/// What Road Runner takes for an error beyond.
const MOST_CREDIT: i32 = 25 * CREDIT;

/// Where the EEPROM keeps things. All of it starts again when the mark or the cartridge's number is
/// another one.
const MARK: [u8; 4] = *b"EFS1";
const SAVED_GAME: usize = 4;
const SAVED_NUMBERS: usize = 8;
const SAVED_SCORES: usize = SAVED_NUMBERS + 4 * NUMBERS;
const SAVED_RECORDS: usize = SAVED_SCORES + 8 * SCORES;
/// Numbers that stay. The cartridges use `$C` as their option word and `$B` as the coins' options.
const NUMBERS: usize = 24;
pub(super) const COIN_OPTION: u32 = 0xB;
pub(super) const GAME_OPTION: u32 = 0xC;
/// Games started by one player (and, after it, by more), and games ended since the number was cleared.
pub(super) const STARTED: u32 = 2;
const ENDED: u32 = 9;
pub(super) const COINS_COUNTED: u32 = 16;
/// High scores: a longword, three letters and a 0.
const SCORES: usize = 10;
/// A cartridge's own records.
const RECORD: usize = 10;
const RECORDS: usize = 8;

/// What our motherboard's program remembers outside the board's own memories.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Os {
    running: Vec<Running>,
    result: u32,
    pub(super) texts: Vec<Timed>,
    /// Structures whose text was last drawn large.
    large: Vec<u32>,
    commands: VecDeque<u8>,
    answers: VecDeque<u8>,
    asked: Asked,
    patience: u8,
    given: Option<u8>,
    /// The coin counters as they were, and the parts of a credit.
    coins: Option<u8>,
    credit: i32,
    /// The tests have the board; the page, its line, and the switches as they were.
    testing: bool,
    pub(super) page: u8,
    pub(super) line: u8,
    /// The start switches and ways that were on at the last look, and the ways now.
    pub(super) held: u16,
    pub(super) ways: u16,
    /// The cartridge has a routine for its controls, and it runs.
    controls: bool,
    asking: bool,
    /// The cartridge's options.
    pub(super) options: u32,
}

impl Stateful for Os {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"S1OS", 1, |io, _| {
            self.running.state(io);
            self.result.state(io);
            self.texts.state(io);
            self.large.state(io);
            self.commands.state(io);
            self.answers.state(io);
            self.asked.state(io);
            self.patience.state(io);
            self.given.state(io);
            self.coins.state(io);
            self.credit.state(io);
            self.testing.state(io);
            self.page.state(io);
            self.line.state(io);
            self.held.state(io);
            self.ways.state(io);
            self.controls.state(io);
            self.asking.state(io);
            self.options.state(io);
        });
    }
}

/// A text with its place, as a cartridge's structure has it.
pub(super) struct Text {
    pub column: usize,
    pub row: usize,
    pub letters: Vec<u8>,
}

impl Os {
    /// Forgets everything, as at power on.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// What the 68010 reads of the page at `a`.
    pub fn read(&mut self, a: u32, switch: bool, at: u64) -> u16 {
        match a & 0xFFE {
            BUSY => u16::from(self.running.last().is_some_and(|r| at < r.2.0)),
            ANSWER => self.running.last().map_or(0, |r| (r.2.1 >> 16) as u16),
            0x404 => self.running.pop().map_or(0, |r| r.2.1 as u16),
            TESTING => u16::from(self.testing),
            SWITCH => u16::from(switch),
            CONTROLS => u16::from(self.controls && !std::mem::replace(&mut self.asking, true)),
            _ => 0,
        }
    }

    /// The code writes how the cartridge's controls stand: a bit is clear for each way and switch that
    /// is on, as the cartridges give it.
    pub fn set_controls(&mut self, v: u16, h: &mut dyn Host) {
        self.asking = false;
        self.ways = !v & 0xF000;
        set_word(h, WAYS, self.ways);
    }

    /// The 68010 calls routine `n` with the stack at `sp`, at cycle `at`. It asks again until the
    /// routine's time is over; an interrupt may call another one meanwhile.
    pub fn call(&mut self, n: u32, sp: u32, at: u64, h: &mut dyn Host) {
        if self.running.last().is_some_and(|r| (r.0, r.1) == (n as u8, sp)) {
            return;
        }
        // Calls below this one on the stack were left by a start.
        self.running.retain(|r| r.1 > sp);
        self.result = 0;
        let time = self.run(n, sp, h);
        if n != START && n != BLANK && n != ANSWERED {
            self.running.push((n as u8, sp, (at + time, self.result)));
        }
    }

    /// Runs a routine and returns its time in cycles.
    fn run(&mut self, n: u32, sp: u32, h: &mut dyn Host) -> u64 {
        // Above the return address.
        let arg = |h: &dyn Host, i: u32| long(h, sp + 4 + i * 4);
        let a = [0, 1, 2, 3, 4].map(|i| arg(h, i));
        match n {
            START => {
                self.start(h);
                return 0;
            }
            BLANK => {
                self.blank(h);
                return 0;
            }
            PAGES => {
                self.result = self.tests(h);
                return 2_000;
            }
            _ => {}
        }
        match address(n) {
            0x100 => self.time(h, a[0], a[1], Way::Blink, a[2]),
            0x106 => digits(h, &(a[0] & 0xFF).to_string(), a[1], a[2], b' ', false),
            0x10C => digits(h, &format!("{:X}", a[0]), a[1], a[2], b' ', false),
            0x112 => {
                let zero = if a[3] == 1 { b'0' } else { b' ' };
                {
                    let text = if a[3] == 1 { a[0].to_string() } else { grouped(a[0]) };
                    digits(h, &text, a[1], a[4].min(a[2]), zero, a[3] == 2)
                }
            }
            0x118 => self.erase(h, a[0]),
            0x12A => self.time(h, a[0], a[1], Way::Expire, a[2]),
            0x130 => self.time(h, a[0], a[1], Way::Type, a[2]),
            0x136 => self.time(h, a[0], a[1], Way::Climb, a[2]),
            0x13C => {
                h.set_byte(a[0], a[1] as u8);
                h.set_byte(a[0] + 1, a[2] as u8);
                60
            }
            0x142 => self.write(h, a[0], Some(a[1] as u16), false),
            0x148 => self.animate(h),
            0x14E => {
                self.texts.clear();
                self.large.clear();
                for i in 0..0x800 {
                    *h.cell(i) = 0;
                }
                0x800 * 18
            }
            0x15A => {
                self.every_frame(h);
                500
            }
            0x160 => {
                self.result = if self.free(h) { u32::MAX } else { self.credit as u32 };
                100
            }
            0x166 | 0x1CC => self.take(h, a[0] as i32 * CREDIT),
            0x230 => {
                let parts = a[0] as i32 * CREDIT / self.price(h) as i32;
                self.take(h, parts)
            }
            0x236 => {
                self.result = if self.free(h) { 0 } else { self.price(h) };
                100
            }
            0x172 => self.ask(h, a[0] as u8, a[1]),
            0x178 => {
                self.result = self.answers.pop_front().map_or(u32::MAX, u32::from);
                120
            }
            0x17E => {
                let v = h.answer();
                self.take_answer(h, v);
                0
            }
            0x19C => {
                if (0..7).any(|i| arg(h, i) != 0) {
                    add(h, ENDED, 1);
                }
                3_000
            }
            0x1A8 => {
                self.result = kept(h, a[0]);
                400
            }
            0x1C0 => {
                keep(h, a[0], a[1]);
                800
            }
            0x1AE => {
                // Each has a place of its own, as a cartridge may hold two.
                let n = a[0] as usize % SCORES * 8;
                let to = SCORE_PLACES + n as u32;
                for i in 0..8 {
                    let b = h.saved(SAVED_SCORES + n + i);
                    h.set_byte(to + i as u32, b);
                }
                self.result = to;
                400
            }
            0x1B4 => {
                insert(h, a[0] as usize, a[1]);
                3_000
            }
            0x1BA => {
                add(h, STARTED + a[0].min(4), 1);
                500
            }
            0x1C6 => {
                let place = (0..SCORES).find(|&i| a[0] > saved_long(h, SAVED_SCORES + i * 8));
                self.result = place.unwrap_or(SCORES) as u32;
                2_000
            }
            0x200 => self.write(h, a[0], Some(a[1] as u16), true),
            0x218 => {
                let i = cell(a[0] as usize, a[1] as usize);
                *h.cell(i) = a[3] as u16 | a[2] as u16 & 0x3FF;
                80
            }
            0x21E => {
                *h.cell(a[0] as usize & 0x7FF) = a[1] as u16;
                60
            }
            0x224 => {
                self.result = 0xA0_3000 + cell(a[0] as usize, a[1] as usize) as u32 * 2;
                60
            }
            0x23C => {
                self.result = u32::from(self.commands.len() < QUEUE);
                if self.result != 0 {
                    self.commands.push_back(a[0] as u8);
                }
                self.flush(h);
                150
            }
            0x242 => {
                self.flush(h);
                let free = self.commands.is_empty() && self.asked == Asked::Nothing;
                self.result = u32::from(free && h.send(a[0] as u8));
                150
            }
            0x248 => {
                self.options = a[0];
                100
            }
            0x24E => {
                let from = SAVED_RECORDS + a[1] as usize % RECORDS * RECORD;
                for i in 0..RECORD {
                    let b = a[0] + i as u32;
                    if a[2] != 0 {
                        let v = h.byte(b);
                        h.save(from + i, v);
                    } else {
                        let v = h.saved(from + i);
                        h.set_byte(b, v);
                    }
                }
                1_500
            }
            0x254 => {
                h.control(a[0] as u8 & 0x7F);
                h.control(a[0] as u8);
                self.commands.clear();
                self.answers.clear();
                self.asked = Asked::Nothing;
                self.coins = None;
                200
            }
            _ => 60,
        }
    }

    /// The board as a cartridge finds it.
    fn start(&mut self, h: &mut dyn Host) {
        let credit = self.credit;
        let testing = h.switches() & 0x40 == 0;
        let controls = sy1service::jump(h, CONTROLS_SLOT);
        *self = Self { credit, testing, controls, held: 0xFFFF, ..Self::default() };
        h.wipe();
        check(h);
        sy1service::colors(h);
    }

    // Texts.

    /// The texts of the structure at `s`: column, row, address, then 2 when the structure whose
    /// address follows belongs to it, or 1 when it does only while [`GO_ON`] is set.
    fn texts_at(h: &dyn Host, mut s: u32) -> Vec<Text> {
        let mut out = Vec::new();
        for _ in 0..TEXTS {
            let mut a = long(h, s + 2);
            let mut letters = Vec::new();
            while h.byte(a) != 0 && letters.len() < 64 {
                letters.push(h.byte(a));
                a += 1;
            }
            out.push(Text {
                column: usize::from(h.byte(s)),
                row: usize::from(h.byte(s + 1)),
                letters,
            });
            match h.byte(s + 6) {
                2.. => {}
                1 if word(h, GO_ON) != 0 => {}
                _ => break,
            }
            s = long(h, s + 8);
        }
        out
    }

    /// Writes the texts of `s`, or erases them when there is no `attr`, and returns the time.
    fn write(&mut self, h: &mut dyn Host, s: u32, attr: Option<u16>, large: bool) -> u64 {
        self.texts.retain(|t| t.text != s);
        self.large.retain(|&l| l != s);
        if large && attr.is_some() {
            self.large.push(s);
            self.large.drain(..self.large.len().saturating_sub(TEXTS));
        }
        Self::texts_at(h, s).iter().map(|t| draw(h, t, attr, large, usize::MAX)).sum()
    }

    fn erase(&mut self, h: &mut dyn Host, s: u32) -> u64 {
        let climbed = self.texts.iter().find(|t| t.text == s && t.way == Way::Climb).copied();
        if let Some(t) = climbed {
            climb(h, t, None);
        }
        let large = self.large.contains(&s);
        self.write(h, s, None, large)
    }

    /// Starts a text that does something by itself.
    fn time(&mut self, h: &mut dyn Host, s: u32, attr: u32, way: Way, every: u32) -> u64 {
        let attr = attr as u16;
        let time = match way {
            Way::Blink | Way::Expire => self.write(h, s, Some(attr), false),
            Way::Type | Way::Climb => {
                self.texts.retain(|t| t.text != s);
                300
            }
        };
        let every = every.max(1);
        let t = Timed { text: s, attr, way, every, left: every, step: 0 };
        if way == Way::Climb {
            climb(h, t, Some(attr));
        }
        if self.texts.len() < TEXTS {
            self.texts.push(t);
        }
        time
    }

    /// A frame for every text that does something by itself.
    pub(super) fn animate(&mut self, h: &mut dyn Host) -> u64 {
        let mut time = 200;
        let mut texts = std::mem::take(&mut self.texts);
        texts.retain_mut(|t| {
            t.left -= 1;
            if t.left > 0 {
                return true;
            }
            t.left = t.every;
            t.step += 1;
            match t.way {
                Way::Blink => {
                    let attr = (t.step & 1 == 0).then_some(t.attr);
                    for text in &Self::texts_at(h, t.text) {
                        time += draw(h, text, attr, false, usize::MAX);
                    }
                    true
                }
                Way::Expire => {
                    for text in &Self::texts_at(h, t.text) {
                        time += draw(h, text, None, false, usize::MAX);
                    }
                    false
                }
                Way::Type => {
                    let mut left = t.step as usize;
                    for text in &Self::texts_at(h, t.text) {
                        if left <= text.letters.len() {
                            time += draw(h, text, Some(t.attr), false, left);
                            return true;
                        }
                        left -= text.letters.len();
                    }
                    false
                }
                Way::Climb => {
                    climb(h, Timed { step: t.step - 1, ..*t }, None);
                    time += 2_000;
                    climb(h, *t, Some(t.attr))
                }
            }
        });
        self.texts = texts;
        time
    }

    // Coins and the sound computer.

    /// Coins for a credit: 1 to 4.
    fn price(&self, h: &dyn Host) -> u32 {
        (kept(h, COIN_OPTION) & 3) + 1
    }

    fn free(&self, h: &dyn Host) -> bool {
        kept(h, COIN_OPTION) & 0xFF >= 0xE0
    }

    /// Takes `parts` of a credit, if they are there.
    fn take(&mut self, h: &dyn Host, parts: i32) -> u64 {
        let free = self.free(h);
        if free || self.credit >= parts {
            self.credit -= if free { 0 } else { parts };
            self.result = 1;
        }
        200
    }

    /// Once for each vertical blank: the frames' count, the commands that wait, and the coins.
    pub(super) fn every_frame(&mut self, h: &mut dyn Host) {
        let frames = long(h, FRAMES);
        set_long(h, FRAMES, frames.wrapping_add(1));
        if self.asked != Asked::Nothing {
            self.patience = self.patience.saturating_sub(1);
            if self.patience == 0 {
                self.asked = Asked::Nothing;
            }
        }
        self.flush(h);
        if self.commands.is_empty() && self.asked == Asked::Nothing && h.send(COINS) {
            self.asked = Asked::Coins;
            self.patience = PATIENCE;
        }
    }

    fn flush(&mut self, h: &mut dyn Host) {
        while let Some(&v) = self.commands.front()
            && h.send(v)
        {
            self.commands.pop_front();
        }
    }

    /// The sound computer answered `v`.
    fn take_answer(&mut self, h: &mut dyn Host, v: u8) {
        match self.asked {
            Asked::Coins if v & 0xC0 == 0 => {
                self.asked = Asked::Nothing;
                let before = self.coins.replace(v).unwrap_or(0);
                for slot in 0..3 {
                    let new = u32::from((v >> (slot * 2)).wrapping_sub(before >> (slot * 2)) & 3);
                    if new > 0 {
                        add(h, COINS_COUNTED + slot, new);
                        let price = self.price(h) as i32;
                        self.credit = (self.credit + new as i32 * CREDIT / price).min(MOST_CREDIT);
                    }
                }
            }
            Asked::Game => {
                self.asked = Asked::Nothing;
                self.given = Some(v);
            }
            _ => {
                if self.answers.len() < QUEUE {
                    self.answers.push_back(v);
                }
            }
        }
    }

    /// A command whose answer goes to `to`. The sound computer answers after the routine's end, so
    /// what the cartridge gets is the answer to the same command of the call before.
    fn ask(&mut self, h: &mut dyn Host, command: u8, to: u32) -> u64 {
        if let Some(v) = self.given.take() {
            h.set_byte(to, v);
            self.result = 1;
        }
        if self.asked == Asked::Nothing && self.commands.is_empty() && h.send(command) {
            self.asked = Asked::Game;
            self.patience = PATIENCE;
        }
        600
    }
}

/// The word of a place on the screen.
const fn cell(column: usize, row: usize) -> usize {
    (row & 31) << 6 | column & 63
}

/// Writes or erases up to `most` letters of a text, and returns the time.
pub(super) fn draw(h: &mut dyn Host, t: &Text, attr: Option<u16>, large: bool, most: usize) -> u64 {
    let mut column = t.column;
    let mut put = |column: usize, row: usize, tile: u16| {
        *h.cell(cell(column, row)) = attr.map_or(0, |a| a & 0xFC00 | tile);
    };
    let letters = &t.letters[..t.letters.len().min(most)];
    for &c in letters {
        if large {
            let (tile, wide) = sy1font::large(c);
            let width = 1 + usize::from(wide);
            for i in 0..2 * width {
                put(column + i % width, t.row + i / width, tile + i as u16);
            }
            column += width;
        } else {
            put(column, t.row, u16::from(c));
            column += 1;
        }
    }
    150 + letters.len() as u64 * if large { 160 } else { 70 }
}

/// Writes or erases a text that has climbed `t.step` rows; whether any of it is still to be seen.
fn climb(h: &mut dyn Host, t: Timed, attr: Option<u16>) -> bool {
    let mut seen = false;
    for mut text in Os::texts_at(h, t.text) {
        if let Some(row) = text.row.checked_sub(t.step as usize) {
            seen = true;
            if row < 30 {
                text.row = row;
                draw(h, &text, attr, false, usize::MAX);
            }
        }
    }
    seen
}

/// A number with a comma before every three digits.
fn grouped(v: u32) -> String {
    let digits = v.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Writes `digits` as `width` characters, or more when it has more, and a 0 to `to`: at the right with `fill` before it, or at the
/// left with blanks after it.
fn digits(h: &mut dyn Host, digits: &str, to: u32, width: u32, fill: u8, left: bool) -> u64 {
    let digits = digits.as_bytes();
    let width = (width.min(32) as usize).max(1);
    let width = width.max(digits.len());
    let before = if left { 0 } else { width - digits.len() };
    for i in 0..width {
        let b = match i.checked_sub(before) {
            None => fill,
            Some(d) => digits.get(d).copied().unwrap_or(b' '),
        };
        h.set_byte(to + i as u32, b);
    }
    h.set_byte(to + width as u32, 0);
    300 + digits.len() as u64 * 250
}

// What stays in the EEPROM.

fn saved_long(h: &dyn Host, i: usize) -> u32 {
    u32::from_be_bytes([0, 1, 2, 3].map(|n| h.saved(i + n)))
}

fn save_long(h: &mut dyn Host, i: usize, v: u32) {
    for (n, b) in v.to_be_bytes().into_iter().enumerate() {
        h.save(i + n, b);
    }
}

/// Number `n` of those that stay.
pub(super) fn kept(h: &dyn Host, n: u32) -> u32 {
    if n < NUMBERS as u32 { saved_long(h, SAVED_NUMBERS + n as usize * 4) } else { 0 }
}

pub(super) fn keep(h: &mut dyn Host, n: u32, v: u32) {
    if n < NUMBERS as u32 {
        save_long(h, SAVED_NUMBERS + n as usize * 4, v);
    }
}

fn add(h: &mut dyn Host, n: u32, more: u32) {
    let v = kept(h, n).wrapping_add(more);
    keep(h, n, v);
}

/// Starts the EEPROM afresh when it is not ours, or another cartridge's.
fn check(h: &mut dyn Host) {
    let number = h.byte(NUMBER);
    if (0..4).all(|i| h.saved(i) == MARK[i]) && h.saved(SAVED_GAME) == number {
        return;
    }
    for i in SAVED_NUMBERS..SAVED_RECORDS + RECORDS * RECORD {
        h.save(i, 0);
    }
    let options = u32::from(word(h, OPTIONS));
    keep(h, GAME_OPTION, options);
    h.save(SAVED_GAME, number);
    for (i, b) in MARK.into_iter().enumerate() {
        h.save(i, b);
    }
}

/// Puts the high score at `from` into place `n`; those from there on move down.
fn insert(h: &mut dyn Host, n: usize, from: u32) {
    if n >= SCORES {
        return;
    }
    for i in (SAVED_SCORES + n * 8..SAVED_SCORES + (SCORES - 1) * 8).rev() {
        let b = h.saved(i);
        h.save(i + 8, b);
    }
    for i in 0..8 {
        let b = h.byte(from + i as u32);
        h.save(SAVED_SCORES + n * 8 + i, b);
    }
}

#[cfg(test)]
#[path = "sy1os_tests.rs"]
mod tests;
