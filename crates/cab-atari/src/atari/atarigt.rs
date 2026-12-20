//! Atari GT (1994): a 68EC020, a playfield with a priority for each line, run-length coded
//! objects in two layers, colours that are mixed from two tables, and a CAGE.
//!
//! Ported from MAME 0.289's `atari/atarigt.cpp` and `atari/atarigt_v.cpp` (BSD-3-Clause, Aaron
//! Giles).

use cab_board::trace;
use cab_rom::{LoadedRomSet, Orientation, RomSetDesc};
use cab_sched::AudioMixer;
use forge_m68020::{Bus, Cpu, Model};
use forge_state::{StateIo, Stateful};

use super::atarig42::playfield_tiles;
use super::atarigt_roms::{PRIMRAGE, TMEK};
use super::cage::{self, Cage};
use super::common::{Raster, Timing, merge, press};
use super::eeprom::Eeprom;
use super::rle::{self, Field, RleObjects};
use super::roms::Title;
use super::sticks::Converter;
use super::tiles::{Cell, Tiles, playfield_row};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame};

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_gt";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari GT (68EC020 + TMS320C31)";

/// The 68020's clock in Hz.
const CLOCK: u64 = 25_000_000;
/// The picture's timing is that of the 68000 boards, with another processor's clock.
const TIMING: Timing = Timing::NTSC;
/// The 68020's cycles in a line, as a fraction: 456 pixels of 7.159 MHz.
const LINE: (i64, i64) = (456 * 2 * CLOCK as i64, 14_318_181);
/// Cycles between the timed interrupts: 250 a second.
const TICK: u64 = CLOCK / 250;
/// Cycles in a conversion of the ADC0809, 64 of its clocks.
const CONVERSION: u64 = 64 * CLOCK * 16 / 14_318_181;

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[
    Title {
        shortname: "primrage",
        description: "Primal Rage (version 2.3, Jan 1995)",
        year: "1994",
        players: 2,
        buttons: 4,
        analog: false,
    }
    .on(DRIVER_ID, TIMING.screen(Orientation::Horizontal), PRIMRAGE),
    Title {
        shortname: "tmek",
        description: "T-MEK (v5.1, The Warlords)",
        year: "1994",
        players: 1,
        buttons: 6,
        analog: true,
    }
    .on(DRIVER_ID, TIMING.screen(Orientation::Horizontal), TMEK),
];

const OBJECTS: rle::Config = rle::Config {
    columns: (0, TIMING.width as i32 - 1),
    palette: 0,
    code: Field::new(0, 0x7FFF),
    color: Field::new(1, 0x0FF0),
    x: Field::new(2, 0xFFC0),
    y: Field::new(3, 0xFFC0),
    scale: Field::new(4, 0xFFFF),
    hflip: Field::new(0, 0x8000),
    order: Field::new(6, 0x00FF),
    priority: Field::new(1, 0x0E00),
    layer: Field::new(1, 0x8000),
};

/// Where things are in the video RAM at `$D70000`, in words.
const FIELD_RAM: usize = 0x1000;
const ALPHA_RAM: usize = 0x3000;
const OBJECT_RAM: std::ops::Range<usize> = 0x4000..0x4800;
const COMMAND: usize = 0x5101;

/// Where things are in the colour RAM, in words: the objects' and the playfield's colours, those
/// of the second layer, red and green of the mixed colours, the latch, and their blue.
const FIRST: usize = 0;
const SECOND: usize = 0x1_0000;
const RED_GREEN: usize = 0x2_0000;
const LATCH: usize = 0x1_8000;
const BLUE: usize = 0x3_0000;

/// The state machines of Primal Rage's and T-Mek's protection, as far as the games look.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Guard {
    last: [u32; 4],
    mode: u8,
    result: u16,
    /// T-Mek: the colour RAM takes no writes.
    closed: bool,
}

impl Guard {
    fn see(&mut self, a: u32) {
        self.last.rotate_left(1);
        self.last[3] = a;
    }

    fn rage(&mut self, a: u32) {
        self.see(a);
        if self.mode == 0 {
            let [p, q, r, s] = self.last;
            self.mode = match (p, q, r, s) {
                (0xDC_C7CA, 0xDC_C7CA, 0xDC_C7C6, 0xDC_4022) => 2,
                (0xDC_C7C0, 0xDC_C7C0, 0xDC_80F2, 0xDC_7AF2) => 3,
                (_, 0xDC_C7C4, 0xDC_C7C4, 0xDC_4010) => 1,
                _ => 0,
            };
        }
    }

    fn rage_write(&mut self, a: u32) {
        self.rage(a);
        if self.mode == 2 {
            let n = (a.wrapping_sub(0xDC_7800) as i32 >> 1) as u32;
            self.result = n.wrapping_mul(0x6915).wrapping_add(0x6915) as u16;
        } else if self.mode == 3 && a == 0xDC_4700 {
            self.mode = 0;
        }
    }

    fn rage_read(&mut self, a: u32, v: u16) -> u16 {
        self.rage(a);
        match (a, self.mode) {
            // The games wait for this bit.
            (0xDC_4700, _) => 0x8000,
            (0xDC_C7C2, 2) => {
                self.mode = 0;
                self.result
            }
            (0xDC_C7C4, 1) => {
                self.mode = 0;
                v
            }
            _ => v,
        }
    }
}

impl Stateful for Guard {
    fn state(&mut self, io: &mut StateIo) {
        self.last.state(io);
        self.mode.state(io);
        self.result.state(io);
        self.closed.state(io);
    }
}

struct Board {
    rage: bool,
    rom: Vec<u8>,
    work: Vec<u8>,
    video: Box<[u16; 0x8000]>,
    colors: Vec<u16>,
    /// The mixed colours as red, green and blue.
    mixed: Vec<[u8; 4]>,
    /// Primal Rage: what each entry of the first table shows, when that is up to date.
    shown: Vec<[u8; 4]>,
    stale: bool,
    eeprom: Eeprom,
    cage: Cage,
    guard: Guard,
    /// The last word of the program that was fetched.
    fetched: u32,
    converter: Converter,
    objects: RleObjects,
    /// The playfield: its scrolling, its bank of tiles, and its colours with its priority.
    scroll: [u16; 2],
    bank: u16,
    shade: u16,
    /// Interrupts: the vertical blank's, the timed one and the sound board's.
    blank_waits: bool,
    tick_waits: bool,
    ports: [u16; 2],
    coins: u16,
    service: bool,
    tiles: Tiles,
    characters: Tiles,
    raster: Raster,
}

/// The cycle at which line `n` starts; line 0 is the first after power on.
const fn line_at(n: i64) -> i64 {
    (n as i128 * LINE.0 as i128 / LINE.1 as i128) as i64
}

/// The sound board's cycle at the 68020's cycle `at`.
const fn sound_at(at: u64) -> u64 {
    (at as u128 * cage::CLOCK as u128 / CLOCK as u128) as u64
}

impl Board {
    fn line(&self, at: u64) -> i32 {
        ((at as i128 * LINE.1 as i128 / LINE.0 as i128) % 262) as i32
    }

    fn draw_before(&mut self, at: u64, less: i32) {
        let line = self.line(at);
        if line < TIMING.height as i32 {
            self.draw_to(line - less);
        }
    }

    #[inline(always)]
    fn read(&mut self, a: u32, at: u64) -> u16 {
        match a >> 20 {
            0 | 1 => word(&self.rom, a as usize & 0x1F_FFFE),
            0xF => word(&self.work, a as usize & 0x7_FFFE),
            _ => self.io_read(a, at),
        }
    }

    #[inline(never)]
    fn io_read(&mut self, a: u32, at: u64) -> u16 {
        let i = (a >> 1) as usize;
        match a {
            0xC0_0000 => {
                self.cage.run(sound_at(at));
                self.cage.take_answer()
            }
            0xC0_0002 => {
                self.cage.run(sound_at(at));
                self.cage.control()
            }
            0xD0_0010..=0xD0_001F => {
                // The sticks are on inputs 2, 3, 6 and 7.
                let input = [4, 4, 0, 1, 4, 4, 2, 3][i & 7];
                let v = if self.rage { 0xFF } else { self.converter.read(input, at) };
                u16::from(v) << 8
            }
            0xD2_0000..=0xD2_0FFF => u16::from(self.eeprom.read(i & 0x7FF)) << 8,
            0xD7_0000..=0xD7_FFFF => self.video[i & 0x7FFF],
            0xD8_0000..=0xDF_FFFF => {
                let v = self.colors[i & 0x3_FFFF];
                if self.rage {
                    self.guard.rage_read(a, v)
                } else {
                    // T-Mek waits for these.
                    if matches!(a, 0xDB_8700 | 0xDB_87C0) { 0xFFFF } else { v }
                }
            }
            0xE8_0000 => self.ports[0],
            0xE8_0002 => self.ports[1],
            0xE8_2000 | 0xE8_2002 => {
                let converted = self.rage || self.converter.done(at);
                let blank = self.line(at) >= TIMING.height as i32;
                0xFF36
                    | u16::from(converted) << 3
                    | u16::from(!self.service) << 6
                    | u16::from(blank) << 7
            }
            0xE8_2004 | 0xE8_2006 => {
                self.coins & !(u16::from(self.blank_waits) | u16::from(self.tick_waits) << 1)
            }
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        if a >> 20 == 0xF {
            let i = a as usize & 0x7_FFFE;
            let new = merge(word(&self.work, i), v, mask);
            self.work[i..i + 2].copy_from_slice(&new.to_be_bytes());
        } else {
            self.io_write(a, v, mask, at);
        }
    }

    #[inline(never)]
    fn io_write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        let i = (a >> 1) as usize;
        match a {
            0xC0_0000 => {
                self.cage.run(sound_at(at));
                self.cage.command(v);
            }
            0xC0_0002 => {
                self.cage.run(sound_at(at));
                self.cage.set_control(v);
            }
            0xD2_0000..=0xD2_0FFF if mask >> 8 != 0 => {
                self.eeprom.write(i & 0x7FF, (v >> 8) as u8);
            }
            0xD4_0000..=0xD4_FFFF => self.eeprom.unlock(),
            // T-Mek's protection should have changed what these two instructions copy into the
            // playfield. Without it, they cover the ground and the radar.
            0xD7_2000..=0xD7_5FFF if !self.rage && matches!(self.fetched, 0x2_EB3A | 0x2_EB46) => {}
            0xD7_0000..=0xD7_FFFF => {
                let i = i & 0x7FFF;
                self.video[i] = merge(self.video[i], v, mask);
                if i == COMMAND {
                    self.objects.command(v == 2);
                }
            }
            0xD8_0000..=0xDF_FFFF => {
                if !self.guard.closed {
                    self.set_color(i & 0x3_FFFF, v, mask, at);
                }
                if self.rage {
                    self.guard.rage_write(a);
                } else if a == 0xDB_0000 {
                    self.guard.closed = v == 0x18;
                }
            }
            0xE0_8000 => self.set_latch(v, mask, at),
            0xE0_A000 => self.tick_waits = false,
            0xE0_C000 => self.blank_waits = false,
            _ => {}
        }
    }

    /// The latch: the objects' control and the sound board's reset.
    fn set_latch(&mut self, v: u16, mask: u16, at: u64) {
        let control = (v >> 11 & 7) as u8;
        if mask >> 8 != 0 && self.objects.changes(control) {
            self.draw_before(at, 0);
            let line = self.line(at).min(TIMING.height as i32);
            self.objects.control(control, &mut self.video[OBJECT_RAM], line);
        }
        if mask & 0xFF != 0 {
            self.cage.run(sound_at(at));
            self.cage.hold(v & 0x20 == 0);
        }
    }

    fn set_color(&mut self, i: usize, v: u16, mask: u16, at: u64) {
        let new = merge(self.colors[i], v, mask);
        if new == self.colors[i] {
            return;
        }
        self.draw_before(at, 1);
        self.colors[i] = new;
        self.stale = true;
        let n = i & 0x7FFF;
        match i & !0x7FFF {
            RED_GREEN => {
                self.mixed[n][0] = (new >> 8) as u8;
                self.mixed[n][1] = new as u8;
            }
            BLUE => self.mixed[n][2] = new as u8,
            _ => {}
        }
    }

    /// Takes the scrolling of the eight lines from `y` on, which the characters' hidden columns
    /// hold.
    fn steer(&mut self, y: i32) {
        let from = ALPHA_RAM + (y as usize / 8) * 64 + 48;
        for i in 0..8 {
            let line = y + i;
            let across = self.video[from + i as usize * 2];
            let down = self.video[from + i as usize * 2 + 1];
            let mut new = (self.scroll, self.bank, self.shade);
            if across & 0x8000 != 0 {
                new.0[0] = across >> 5 & 0x3FF;
                new.2 = across & 0x1F;
            }
            if down & 0x8000 != 0 {
                new.0[1] = (down >> 6).wrapping_sub(line as u16) & 0x1FF;
                new.1 = down & 15;
            }
            if new != (self.scroll, self.bank, self.shade) {
                self.draw_to(line - 1);
                (self.scroll, self.bank, self.shade) = new;
            }
        }
    }

    fn start_line(&mut self, y: i32) {
        if y == TIMING.height as i32 {
            self.objects.vblank();
            self.blank_waits = true;
        }
        if y & 7 == 0 && y < 256 {
            self.draw_to(y - 1);
            self.steer(y);
        }
    }

    /// Where the mixed colours in use start.
    fn mixed_from(&self) -> usize {
        usize::from(self.colors[LATCH] & 0xC0) << 7
    }

    /// Primal Rage shows one entry of the first table for each pixel.
    fn refresh(&mut self) {
        self.stale = false;
        let from = FIRST + (usize::from(self.colors[LATCH] & 8) << 10);
        let mixed = &self.mixed[self.mixed_from()..][..32];
        for (to, &c) in self.shown.iter_mut().zip(&self.colors[from..]) {
            let part = |shift: u16| mixed[usize::from(c >> shift & 31)];
            *to = [part(10)[0], part(5)[1], part(0)[2], 0xFF];
        }
    }

    fn draw_to(&mut self, last: i32) {
        let Some((first, last)) = self.raster.take(last) else { return };
        if self.rage && self.stale {
            self.refresh();
        }
        let mut field = [0u16; TIMING.width];
        let mut alpha = [0u16; TIMING.width];
        let white = self.colors[LATCH] & 7 != 0;
        let bank = u32::from(self.bank) << 12;
        let shade = self.shade << 8;
        let [x, down] = self.scroll.map(usize::from);
        for y in first..=last {
            let row = (y as usize + down) & 0x1FF;
            let video = &self.video;
            playfield_row(&mut field, &self.tiles, x, row & 7, |column| {
                // The left half of the map is the second half of its RAM.
                let half = !column << 6 & 0x1000;
                let v = video[FIELD_RAM + (half | row >> 3 << 6 | column & 63)];
                Cell {
                    tile: bank | u32::from(v & 0xFFF),
                    color: shade + (v >> 12 & 7) * 32,
                    flip: v & 0x8000 != 0,
                }
            });
            let characters = &video[ALPHA_RAM + (y as usize >> 3 << 6)..][..64];
            playfield_row(&mut alpha, &self.characters, 0, y as usize & 7, |n| {
                let v = characters[n & 63];
                Cell { tile: u32::from(v & 0xFFF), color: (v >> 12) * 16, flip: false }
            });
            let objects = self.objects.row(0, y as usize);
            let out = self.raster.line(y);
            if self.rage {
                for (((d, &p), &a), &o) in out.iter_mut().zip(&field).zip(&alpha).zip(objects) {
                    *d = self.shown[rage(p, a, o)];
                }
            } else {
                let second = self.objects.row(1, y as usize);
                let tables = Tables {
                    first: &self.colors[FIRST + (usize::from(self.colors[LATCH] & 8) << 10)..],
                    second: &self.colors[SECOND + (usize::from(self.colors[LATCH] & 0x30) << 8)..],
                    mixed: &self.mixed[usize::from(self.colors[LATCH] & 0xC0) << 7..],
                };
                let sources = field.iter().zip(&alpha).zip(objects).zip(second);
                for (d, (((&p, &a), &o), &t)) in out.iter_mut().zip(sources) {
                    *d = tables.pixel(p, a, o, t);
                }
            }
            if white {
                for (d, &p) in out.iter_mut().zip(&field) {
                    if p & 0x3F == 0 || p & 0x2000 == 0 {
                        *d = [0xFF; 4];
                    }
                }
            }
        }
    }
}

/// Whether an object's pixel `o` is in front of the playfield's `p`.
#[inline(always)]
const fn before(p: u16, o: u16) -> bool {
    let front = p >> 10 & 7;
    o >> rle::PRIORITY_SHIFT >= front && front & 4 == 0
}

/// Primal Rage: which colour of the first table is seen of a playfield's, a character's and an
/// object's pixel. An object's bit 11 puts it in front.
#[inline(always)]
const fn rage(p: u16, a: u16, o: u16) -> usize {
    (if a & 0x8F != 0 {
        a & 0xFF
    } else if o & 0x3F != 0 && (o & 0x800 != 0 || before(p, o) || p & 0x3F == 0) {
        0x1000 | o & 0x7FF
    } else {
        p & 0xFFF
    }) as usize
}

/// T-Mek's colour tables.
struct Tables<'a> {
    first: &'a [u16],
    second: &'a [u16],
    mixed: &'a [[u8; 4]],
}

impl Tables<'_> {
    /// The second layer's colour `t` shines through or dims what the first table gives.
    #[inline(always)]
    fn pixel(&self, p: u16, a: u16, o: u16, t: u16) -> [u8; 4] {
        let (first, second) = if a & 0x8F != 0 {
            (a & 0xFF, t & 0xFF)
        } else if o & 0x3F != 0 && (before(p, o) || p & 0x3F == 0) {
            (0x1000 | o & 0xFFF, 0x400 | t & 0x3FF)
        } else {
            (p & 0xFFF, t & 0x3FF)
        };
        let mut c = self.first[usize::from(first)];
        let mut s = self.second[usize::from(second)];
        let (hidden, dark) = (
            p & 0x1000 == 0 && s & 0x8000 != 0,
            c & 0x8000 != 0 || p & 0x1000 != 0 && p & 0x3F != 0,
        );
        if hidden {
            c = 0;
        }
        if dark {
            s = 0;
        }
        let at = (t & 0xE00) << 1;
        let part = |c: u16, s: u16| self.mixed[usize::from(at | c & 31 | (s & 31) << 5)];
        [part(c >> 10, s >> 10)[0], part(c >> 5, s >> 5)[1], part(c, s)[2], 0xFF]
    }
}

#[inline(always)]
fn word(m: &[u8], i: usize) -> u16 {
    u16::from_be_bytes([m[i], m[i + 1]])
}

impl Bus for Board {
    #[inline(always)]
    fn read_u8(&mut self, a: u32, at: u64) -> u8 {
        match a >> 20 {
            0 | 1 => self.rom[a as usize & 0x1F_FFFF],
            0xF => self.work[a as usize & 0x7_FFFF],
            _ => {
                let v = self.read(a & !1, at);
                if a & 1 == 0 { (v >> 8) as u8 } else { v as u8 }
            }
        }
    }

    #[inline(always)]
    fn read_u16(&mut self, a: u32, at: u64) -> u16 {
        if a & 1 != 0 {
            return u16::from(self.read_u8(a, at)) << 8
                | u16::from(self.read_u8(a.wrapping_add(1) & 0xFF_FFFF, at));
        }
        self.read(a, at)
    }

    #[inline(always)]
    fn fetch_u16(&mut self, a: u32, at: u64) -> u16 {
        self.fetched = a;
        self.read_u16(a, at)
    }

    #[inline(always)]
    fn read_u32(&mut self, a: u32, at: u64) -> u32 {
        let high = self.read_u16(a, at);
        u32::from(high) << 16 | u32::from(self.read_u16(a.wrapping_add(2) & 0xFF_FFFF, at))
    }

    #[inline(always)]
    fn write_u8(&mut self, a: u32, v: u8, at: u64) {
        let mask = if a & 1 == 0 { 0xFF00 } else { 0x00FF };
        self.write(a & !1, u16::from(v) * 0x101, mask, at);
    }

    #[inline(always)]
    fn write_u16(&mut self, a: u32, v: u16, at: u64) {
        if a & 1 != 0 {
            self.write_u8(a, (v >> 8) as u8, at);
            self.write_u8(a.wrapping_add(1) & 0xFF_FFFF, v as u8, at);
        } else {
            self.write(a, v, 0xFFFF, at);
        }
    }

    #[inline(always)]
    fn write_u32(&mut self, a: u32, v: u32, at: u64) {
        self.write_u16(a, (v >> 16) as u16, at);
        self.write_u16(a.wrapping_add(2) & 0xFF_FFFF, v as u16, at);
    }

    #[inline(always)]
    fn ipl(&mut self, _at: u64) -> u8 {
        if self.tick_waits {
            6
        } else if self.blank_waits {
            4
        } else if self.cage.interrupts() {
            3
        } else {
            0
        }
    }

    #[inline(always)]
    fn write_may_affect_ipl(&self, a: u32) -> bool {
        a >> 20 != 0xF
    }

    #[inline(always)]
    fn read_is_pure(&self, a: u32) -> bool {
        matches!(a >> 20, 0 | 1 | 0xF)
    }
}

/// The board with its processor.
pub struct Driver {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    board: Board,
    /// The cycle of the next timed interrupt.
    tick: u64,
    /// The line, counted from power on, that the next frame starts with.
    line: i64,
    mixer: AudioMixer,
    audio: Vec<i16>,
    rest: u64,
}

impl Driver {
    fn run(&mut self, until: u64) {
        while self.cpu.cycles() < until {
            if self.cpu.cycles() >= self.tick {
                self.tick += TICK;
                self.board.tick_waits = true;
            }
            self.cpu.invalidate_irq_cache();
            let stop = until.min(self.tick);
            if trace::active_for("maincpu") {
                self.run_traced(stop);
            } else {
                self.cpu.run(&mut self.board, stop);
            }
        }
        self.board.cage.run(sound_at(until));
    }

    /// Writes a line before each instruction: the address, the status, three words of the
    /// program, the registers and the cycle.
    #[cold]
    fn run_traced(&mut self, until: u64) {
        use std::fmt::Write as _;
        let mut lines = String::new();
        while self.cpu.cycles() < until {
            if !self.cpu.stopped {
                let (pc, at) = (self.cpu.pc & 0xFF_FFFF, self.cpu.cycles());
                let w = [0, 2, 4].map(|n| self.board.read((pc + n) & 0xFF_FFFE, at));
                let _ = write!(lines, "{pc:08X} {:04X}", self.cpu.sr);
                let _ = write!(lines, " [{:04X} {:04X} {:04X}]", w[0], w[1], w[2]);
                for r in self.cpu.d {
                    let _ = write!(lines, " {r:08X}");
                }
                for r in 0..8 {
                    let _ = write!(lines, " {:08X}", self.cpu.a(r));
                }
                let _ = writeln!(lines, " {at}");
            }
            self.cpu.step(&mut self.board);
        }
        trace::write_lines(&lines);
    }

    fn restart(&mut self) {
        let b = &mut self.board;
        b.eeprom.reset();
        b.cage.reset();
        b.guard = Guard::default();
        b.blank_waits = false;
        b.tick_waits = false;
        self.cpu.reset(&mut self.board);
    }
}

impl ArcadeDriver for Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        FAMILY_NAME.into()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.input(input);
        self.board.raster.begin(render_video);
        for _ in 0..TIMING.lines {
            let n = self.line;
            self.line += 1;
            // The lines of the vertical blank before power on.
            if n < 0 {
                continue;
            }
            let y = (n % TIMING.lines as i64) as i32;
            self.board.raster.blank = y >= TIMING.height as i32;
            self.board.start_line(y);
            self.run(line_at(n + 1) as u64);
        }
        self.board.draw_to(TIMING.height as i32 - 1);

        let frame = (LINE.0 * TIMING.lines as i64) as u64;
        self.rest += u64::from(cab_sched::DEFAULT_SAMPLE_RATE) * frame / CLOCK;
        let count = (self.rest / LINE.1 as u64) as usize;
        self.rest %= LINE.1 as u64;
        self.mixer.begin_frame(count);
        let now = sound_at(self.cpu.cycles());
        self.board.cage.end_frame(now, &mut self.mixer, render_audio);
        self.audio.clear();
        self.audio.extend_from_slice(self.mixer.finish_frame(false));
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        b.work.fill(0);
        b.video.fill(0);
        b.colors.fill(0);
        b.mixed.fill([0, 0, 0, 0xFF]);
        b.stale = true;
        self.restart();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.board.raster.frame()
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ATGT", 1, |io, _| {
            self.cpu.state(io);
            self.tick.state(io);
            self.line.state(io);
            self.mixer.state(io);
            self.rest.state(io);
            self.board.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.board.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.board.eeprom.load(data);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.work)
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        if self.board.rage {
            return vec![
                ("D-pad", "move"),
                ("X, Y", "high quick and fierce attacks"),
                ("A, B", "low quick and fierce attacks"),
                ("Start", "start"),
                ("Select", "coin"),
            ];
        }
        vec![
            ("Left stick", "drive forward, back and sideways"),
            ("Right stick", "turn"),
            ("D-pad", "drive and turn"),
            ("R2, L2, A", "the triggers"),
            ("X, Y, B", "the other buttons"),
            ("Start", "start"),
            ("Select", "coin"),
        ]
    }
}

impl Board {
    fn input(&mut self, input: &FrameInput) {
        self.service = input.service_active;
        let coin = |p: usize, bit: u16| if input.pads[p].has(ArcadePad::COIN) { bit } else { 0 };
        self.coins = !(coin(0, 0x80) | coin(1, 0x40));
        let ways = [
            (0x1000, ArcadePad::RIGHT),
            (0x2000, ArcadePad::LEFT),
            (0x4000, ArcadePad::DOWN),
            (0x8000, ArcadePad::UP),
            (0x0100, ArcadePad::START),
        ];
        if self.rage {
            let fight =
                [(0x0200, ArcadePad::BTN1), (0x0400, ArcadePad::BTN2), (0x0800, ArcadePad::BTN3)];
            let player = |p| press(input, p, press(input, p, 0xFFFF, &ways), &fight);
            self.ports = [player(0), player(1)];
            // The fourth buttons are on the second port's other half.
            self.ports[1] = press(input, 0, self.ports[1], &[(2, ArcadePad::BTN4)]);
            self.ports[1] = press(input, 1, self.ports[1], &[(8, ArcadePad::BTN4)]);
            return;
        }
        let [l2, r2] = input.triggers[0].map(|v| v >= cab_board::drive::PEDAL_DOWN);
        let pad = input.pads[0];
        let held = |port: u16, switches: [(u16, bool); 3]| {
            switches.iter().fold(port, |v, &(bit, on)| if on { v & !bit } else { v })
        };
        let left = [
            (0x0200, l2 || pad.has(ArcadePad::BTN5)),
            (0x0400, pad.has(ArcadePad::BTN3)),
            (0x0800, pad.has(ArcadePad::BTN4)),
        ];
        let right = [
            (0x0200, r2 || pad.has(ArcadePad::BTN1)),
            (0x0400, pad.has(ArcadePad::BTN2)),
            (0x0800, pad.has(ArcadePad::BTN6)),
        ];
        let left = held(press(input, 0, 0xFFFF, &ways[4..]), left);
        let right = held(0xFFFF, right);
        self.ports = [left, right];
        self.converter.inputs = treads(input);
    }
}

/// T-Mek's four potentiometers, `$80` at rest and low forward or to the left: the left tread stick's
/// forward and sideways ones, then the right one's. On the cabinet each stick drives its tread, and
/// both pushed sideways slide the tank. A gamepad plays it as a game seen from the cockpit: the left
/// stick drives forward, back and sideways, and the right stick turns, which sends the treads
/// opposite ways. The D-pad drives and turns.
fn treads(input: &FrameInput) -> [u8; 4] {
    let [lx, ly, rx, _] = input.axes[0].map(i32::from);
    let rest = |v: i32| if v.abs() < 2_500 { 0 } else { v };
    let pad = input.pads[0];
    let way = |less, more| (i32::from(pad.has(more)) - i32::from(pad.has(less))) * 32_767;
    // Back and to the right are above zero here, as the potentiometers count.
    let back = (rest(-ly) + way(ArcadePad::UP, ArcadePad::DOWN)).clamp(-32_767, 32_767);
    let turn = (rest(rx) + way(ArcadePad::LEFT, ArcadePad::RIGHT)).clamp(-32_767, 32_767);
    let slide = rest(lx);
    let volt = |v: i32| (0x80 + v.clamp(-32_767, 32_767) * 0x70 / 32_767) as u8;
    [volt(back - turn), volt(slide), volt(back + turn), volt(slide)]
}

impl Stateful for Board {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.work);
        for v in self.video.iter_mut().chain(&mut self.colors) {
            v.state(io);
        }
        self.eeprom.state(io);
        self.cage.state(io);
        self.guard.state(io);
        self.converter.state(io);
        self.objects.state(io);
        self.scroll.state(io);
        self.bank.state(io);
        self.shade.state(io);
        self.blank_waits.state(io);
        self.tick_waits.state(io);
        if io.loading() {
            self.stale = true;
            for (n, m) in self.mixed.iter_mut().enumerate() {
                let c = self.colors[RED_GREEN + n];
                *m = [(c >> 8) as u8, c as u8, self.colors[BLUE + n] as u8, 0xFF];
            }
        }
    }
}

/// Makes the board for a loaded set.
///
/// # Errors
/// When a region is missing.
pub fn create_driver(
    set: &LoadedRomSet,
    _config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let rage = set.desc.parent.unwrap_or(set.desc.shortname) == "primrage";
    let little = |region: &str| -> Result<Vec<u32>, String> {
        let bytes = set.require_region(region)?;
        Ok(bytes.as_chunks::<4>().0.iter().map(|b| u32::from_le_bytes(*b)).collect())
    };
    let objects = set.require_region("rle")?;
    let objects = objects.as_chunks::<2>().0.iter().map(|b| u16::from_be_bytes(*b)).collect();
    let mut eeprom = Eeprom::new(0x800, 0);
    if let Ok(kept) = set.require_region("eeprom") {
        eeprom.load(kept);
    }
    let board = Board {
        rage,
        rom: set.require_region("maincpu")?.to_vec(),
        work: vec![0; 0x8_0000],
        video: Box::new([0; 0x8000]),
        colors: vec![0; 0x4_0000],
        mixed: vec![[0, 0, 0, 0xFF]; 0x8000],
        shown: vec![[0, 0, 0, 0xFF]; 0x2000],
        stale: true,
        eeprom,
        cage: Cage::new(little("cage:boot")?, little("cage")?, if rage { 0x42F2 } else { 0x4FAD }),
        guard: Guard::default(),
        fetched: 0,
        converter: Converter::new(CONVERSION),
        objects: RleObjects::new(OBJECTS, objects, TIMING.width, TIMING.height, 2),
        scroll: [0; 2],
        bank: 0,
        shade: 0,
        blank_waits: false,
        tick_waits: false,
        ports: [0xFFFF; 2],
        coins: 0xFFFF,
        service: false,
        tiles: playfield_tiles(set.require_region("tiles")?),
        characters: Tiles::packed4(set.require_region("chars")?),
        raster: Raster::new(&TIMING),
    };
    let mut driver = Driver {
        desc: set.desc,
        cpu: Cpu::new(Model::Mc68ec020),
        board,
        tick: TICK,
        line: TIMING.height as i64 - TIMING.lines as i64,
        mixer: AudioMixer::default(),
        audio: Vec::with_capacity(2048),
        rest: 0,
    };
    driver.cpu.reset(&mut driver.board);
    Ok(Box::new(driver))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primal_rages_objects_are_behind_the_playfields_higher_lines() {
        let object = 0x1000 | 0x21;
        assert_eq!(rage(0x405, 0, object), 0x1021, "the same priority");
        assert_eq!(rage(0x805, 0, object), 0x805, "a lower one");
        assert_eq!(rage(0x800, 0, object), 0x1021, "the playfield is clear");
        assert_eq!(rage(0x805, 0, object | 0x800), 0x1021, "bit 11 wins");
        assert_eq!(rage(0x405, 0x13, object), 0x13, "a character");
    }

    #[test]
    fn the_protection_answers_the_number_it_was_given() {
        let mut g = Guard::default();
        for a in [0xDC_C7CA, 0xDC_C7CA, 0xDC_C7C6, 0xDC_4022] {
            g.rage_read(a, 0);
        }
        g.rage_write(0xDC_7804);
        assert_eq!(g.rage_read(0xDC_C7C2, 0), 0x6915u16.wrapping_mul(3));
        assert_eq!(g.rage_read(0xDC_C7C2, 7), 7);
    }

    #[test]
    fn the_left_stick_drives_and_the_right_one_turns() {
        let mut input = FrameInput::default();
        assert_eq!(treads(&input), [0x80; 4]);
        input.axes[0] = [0, 32_767, 0, 0];
        assert_eq!(treads(&input), [0x10, 0x80, 0x10, 0x80], "forward: both treads forward");
        input.axes[0] = [0, 0, 32_767, 0];
        assert_eq!(treads(&input), [0x10, 0x80, 0xF0, 0x80], "right: the treads apart");
        input.axes[0] = [-32_767, 0, 0, 0];
        assert_eq!(treads(&input), [0x80, 0x10, 0x80, 0x10], "left: both sticks to the left");
        input.axes[0] = [0; 4];
        input.pads[0] = ArcadePad(ArcadePad::RIGHT);
        assert_eq!(treads(&input), [0x10, 0x80, 0xF0, 0x80]);
        input.pads[0] = ArcadePad(ArcadePad::UP | ArcadePad::RIGHT);
        assert_eq!(treads(&input), [0x10, 0x80, 0x80, 0x80]);
    }

    #[test]
    fn a_frame_is_262_lines_of_456_pixels() {
        assert_eq!(line_at(262), 417_203);
        assert_eq!(sound_at(25_000_000), cage::CLOCK);
    }
}
