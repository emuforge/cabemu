//! Atari's Crystal Castles.
//!
//! Port of MAME 0.289's `src/mame/atari/ccastles.cpp` by Aaron Giles (BSD-3-Clause). A 6502 at 1.25 MHz
//! with a bitmap of 256x232 dots of four bits, which an address pair that counts by itself walks
//! through, and forty sprites of 8x16. Two POKEYs make the sound, and two X2212s keep the scores.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_pokey::Load;
use forge_state::{StateIo, Stateful};
pub use roms::ROM_SETS;

use crate::frame::line_end;
use crate::kit::chips::PokeyChip;
use crate::kit::gfx::decode;
use crate::kit::mos6502::{self, START, Side};
use crate::kit::{BLACK, Board, Rgba, Screen, Shell, region, region_in};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "ccastles", family_name: "Atari Crystal Castles", create };

const CLOCK: u64 = 1_250_000;
/// The processor's cycles in a line, and the lines in a frame, which starts with line 0.
const LINE: u64 = 80;
const LINES: u64 = 256;
const FRAME: u64 = LINE * LINES;
/// The lines that are not shown, at the top.
const BLANK: usize = 24;
const HEIGHT: usize = 256 - BLANK;

/// The ball, one way. The bear runs no faster than for eight counts a frame.
#[derive(Clone, Copy, Debug, Default)]
struct Roll {
    /// The place, in 256ths of a count.
    at: i32,
    /// What the mouse or a finger rolled and the ball has not turned yet.
    owed: i32,
    /// Frames that the D-pad was held.
    held: i32,
}

impl Roll {
    /// The most in a frame, and the most that waits.
    const FULL: i32 = 8 * 256;
    const WAITS: i32 = 48 * 256;
    /// For a finger's move across the whole picture: the bear keeps up with the finger.
    const PICTURE: f32 = 600.0 * 256.0;

    /// Turns by a stick, by the D-pad, which gets faster, and by a share of the picture.
    fn turn(&mut self, axis: i16, way: i32, moved: f32) {
        let x = i32::from(axis);
        // Full speed at 90% of the way, finer near the middle.
        let t = ((x.abs() - 3_000).max(0) / 103).min(256);
        let stick = Self::FULL * t / 256 * (t + 256) / 512 * x.signum();
        self.held = if way == 0 { 0 } else { (self.held + 1).min(8) };
        let pad = way * Self::FULL * (self.held + 4) / 12;
        self.owed += (moved.clamp(-1.0, 1.0) * Self::PICTURE) as i32;
        let drag = self.owed.clamp(-Self::FULL, Self::FULL);
        self.owed = (self.owed - drag).clamp(-Self::WAITS, Self::WAITS);
        self.at = self.at.wrapping_add((stick + pad + drag).clamp(-Self::FULL, Self::FULL));
    }

    fn value(self) -> u8 {
        (self.at >> 8) as u8
    }
}

impl Stateful for Roll {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.at, self.owed, self.held);
        self.owed = self.owed.clamp(-Self::WAITS, Self::WAITS);
        self.held = self.held.clamp(0, 8);
    }
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    // Each POKEY's output goes into an amplifier with 1.2k across it.
    let load = Load::OpAmp { ohms: 1_200, picofarads: 10_000, full: 32_768 };
    let gfx = region(set, "gfx")?;
    let half = gfx.len() * 4;
    let prom: Box<[u8; 0x100]> = region_in(set, "priprom")?;
    let columns = [0, 1, 2, 3, 8, 9, 10, 11];
    let rows: Vec<usize> = (0..16).map(|y| y * 16).collect();
    let board = Castles {
        cpu: Cpu::new(Variant::Nmos),
        main: Main {
            rom: region_in(set, "maincpu")?,
            ram: Box::new([0; 0x9000]),
            masks: region_in(set, "wpprom")?,
            kept: Box::new([0xFF; 0x100]),
            scores: Box::new([0xFF; 0x100]),
            latches: [0; 2],
            walker: [0; 2],
            scroll: [0; 2],
            pens: [BLACK; 32],
            ports: [0; 2],
            ball: [0; 4],
            irq: false,
            due: u64::MAX,
            now: START,
            start: 0,
            pokeys: std::array::from_fn(|_| PokeyChip::new(CLOCK as u32, load)),
            sprites: decode(gfx, gfx.len() / 64, &[4, half, half + 4], &columns, &rows, 256),
            mixes: std::array::from_fn(|i| {
                let (object, dot) = (i >> 4, i & 15);
                let p = prom[0x40 | (object & 7) << 2 | (object & 8) >> 2 | dot >> 3];
                let pen = if p & 2 != 0 { object } else { dot };
                (pen | usize::from(p & 1) << 4) as u8
            }),
            picture: vec![[BLACK; 256]; HEIGHT],
            drawn: 0,
            shown: false,
        },
        rolls: [Roll::default(); 2],
        joystick: set.desc.shortname == "ccastlesj",
        speed: 100,
    };
    Shell::boxed(set, config, include_str!("ports.tsv"), &["IN0", "IN1"], board)
}

struct Main {
    rom: Box<[u8; 0x14000]>,
    ram: Box<[u8; 0x9000]>,
    /// Which halves of two bytes a write leaves.
    masks: Box<[u8; 0x100]>,
    /// The X2212s' EEPROM and RAM, half a byte of each.
    kept: Box<[u8; 0x100]>,
    scores: Box<[u8; 0x100]>,
    /// Two latches of eight bits: the scores' lines and the ROM bank; and the video's ways.
    latches: [u8; 2],
    /// The place in the bitmap that 0x0002 reads and writes.
    walker: [u8; 2],
    /// Across and down.
    scroll: [u8; 2],
    pens: [Rgba; 32],
    ports: [u8; 2],
    /// The balls' counters: up and across for each player.
    ball: [u8; 4],
    irq: bool,
    /// The cycle from which the processor sees the interrupt of the stretch's end.
    due: u64,
    now: u64,
    /// The frame's first cycle.
    start: u64,
    pokeys: [PokeyChip; 2],
    sprites: Vec<[u8; 128]>,
    /// The pen for a sprite's and the bitmap's dot.
    mixes: [u8; 256],
    picture: Vec<[Rgba; 256]>,
    /// The first line that is not drawn yet, and whether anybody wants the picture.
    drawn: usize,
    shown: bool,
}

impl Main {
    fn bitmap_write(&mut self, at: usize, value: u8, walks: bool, dot: u8) {
        let which = usize::from(at & 0xF000 == 0) << 7
            | (at & 0xC00) >> 5
            | usize::from(!walks) << 4
            | (at & 1) << 2
            | usize::from(dot & 3);
        let keep = self.masks[which];
        for n in 0..2 {
            let to = &mut self.ram[at & 0x7FFE | n];
            let half = |bit: usize, mask: u8| if keep >> (n * 2 + bit) & 1 == 0 { mask } else { 0 };
            let mask = half(0, 0x0F) | half(1, 0xF0);
            *to = *to & !mask | value & mask;
        }
    }

    /// The place of the walker in the RAM; it then goes on as the latch says.
    fn walk(&mut self) -> (usize, u8) {
        let [x, y] = self.walker;
        let way = |off: u8, down: u8| match self.latches[1] {
            l if l >> off & 1 != 0 => 0,
            l if l >> down & 1 != 0 => 0xFF,
            _ => 1,
        };
        self.walker = [x.wrapping_add(way(0, 2)), y.wrapping_add(way(1, 3))];
        (usize::from(y) << 7 | usize::from(x) >> 1, x)
    }

    /// Draws up to line `to` of the frame, not included.
    fn draw_to(&mut self, to: usize) {
        let from = self.drawn;
        self.drawn = from.max(to);
        if !self.shown {
            return;
        }
        let flip = if self.latches[1] & 0x10 != 0 { 0xFF } else { 0 };
        let objects = 0x8E00 | usize::from(self.latches[1] & 0x80) << 1;
        for y in from.max(BLANK)..to {
            let mut front = [0x0F_u8; 256 + 8];
            for s in self.ram[objects..objects + 160].as_chunks::<4>().0 {
                let row = (y + usize::from(s[1])).wrapping_sub(240);
                if row >= 16 {
                    continue;
                }
                let dots = &self.sprites[usize::from(s[0])][(row ^ flip & 15) * 8..][..8];
                for (n, to) in front[usize::from(s[3])..][..8].iter_mut().enumerate() {
                    let dot = dots[n ^ flip & 7];
                    if dot != 7 {
                        *to = s[2] >> 7 << 3 | dot;
                    }
                }
            }
            let down = if flip == 0 { usize::from(self.scroll[1]) } else { 0 };
            let line = (((y - BLANK + down) ^ flip) & 0xFF).max(BLANK);
            let back = &self.ram[line * 128..][..128];
            let across = usize::from(self.scroll[0]);
            for (x, to) in self.picture[y - BLANK].iter_mut().enumerate() {
                let x_at = (across + (x ^ flip)) & 0xFF;
                let dot = back[x_at / 2] >> ((x_at & 1) * 4) & 15;
                *to = self.pens[usize::from(self.mixes[usize::from(front[x] << 4 | dot)])];
            }
        }
    }

    fn line(&self, at: u64) -> usize {
        (at.saturating_sub(self.start) / LINE) as usize
    }

    fn pen(&mut self, n: u16, value: u8) {
        // 22k, 10k and 4.7k into 1k; the levels are inverted.
        const LEVELS: [u8; 8] = [0, 32, 71, 104, 151, 184, 223, 255];
        let red = value >> 6 | (n >> 3) as u8 & 4;
        let level = |v: u8| LEVELS[usize::from(!v & 7)];
        self.pens[usize::from(n & 31)] = [level(red), level(value), level(value >> 3), 255];
    }

    fn register(&mut self, address: u16, value: u8, at: u64) {
        match address >> 7 & 0x3F {
            // 0x9C00 and up, in steps of 0x80.
            0x38 => self.scores.copy_from_slice(&self.kept[..]),
            0x39 => {
                let line = self.line(at) + 1;
                self.draw_to(line);
                self.scroll[0] = value;
            }
            0x3A => self.scroll[1] = value,
            0x3B => self.irq = false,
            0x3D => {
                let store = |l: u8| l & 0x0C == 8;
                let bit = 1 << (address & 7);
                let was = self.latches[0];
                self.latches[0] = was & !bit | if value & 1 != 0 { bit } else { 0 };
                if store(self.latches[0]) && !store(was) {
                    self.kept.copy_from_slice(&self.scores[..]);
                }
            }
            0x3E => {
                let bit = 1 << (address & 7);
                let on = value & 8 != 0;
                self.latches[1] = self.latches[1] & !bit | if on { bit } else { 0 };
            }
            0x3F => self.pen(address, value),
            _ => {}
        }
    }
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16) -> u8 {
        let at = self.now;
        self.now += 1;
        let a = usize::from(address);
        match a {
            2 => {
                let (place, x) = self.walk();
                self.ram[place] << ((!x & 1) * 4) | 0x0F
            }
            0..0x9000 => self.ram[a],
            0xA000..0xE000 if self.latches[0] & 0x80 != 0 => self.rom[a + 0x6000],
            0xA000.. => self.rom[a],
            0x9000..0x9400 => self.scores[a & 0xFF],
            0x9400..0x9600 => self.ball[a & 3],
            0x9600..0x9800 => {
                let blank = self.line(at) & 0xFF < BLANK;
                self.ports[0] & !0x20 | u8::from(blank) << 5
            }
            0x9800..0x9C00 => self.pokeys[a >> 9 & 1].read(address, at),
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8) {
        let at = self.now;
        self.now += 1;
        let a = usize::from(address);
        match a {
            2 => {
                let (place, x) = self.walk();
                self.bitmap_write(place, value & 0xF0 | value >> 4, true, x);
            }
            0..0x8000 => {
                self.bitmap_write(a, value, false, 0);
                if a < 2 {
                    self.walker[a] = value;
                }
            }
            0x8000..0x9000 => self.ram[a] = value,
            0x9000..0x9400 => self.scores[a & 0xFF] = value,
            0x9800..0x9C00 => self.pokeys[a >> 9 & 1].write(address, value, at),
            0x9C00..0xA000 => self.register(address, value, at),
            _ => {}
        }
    }

    fn irq(&mut self) -> bool {
        self.irq || self.now >= self.due
    }
}

impl Side for Main {
    fn now(&self) -> u64 {
        self.now
    }

    fn quiet_until(&self, until: u64) -> u64 {
        until
    }

    fn peek(&self, address: u16) -> Option<u8> {
        let a = usize::from(address);
        match a {
            2 | 0x9000..0xA000 => None,
            0..0x9000 => Some(self.ram[a]),
            0xA000..0xE000 if self.latches[0] & 0x80 != 0 => Some(self.rom[a + 0x6000]),
            _ => Some(self.rom[a]),
        }
    }

    fn pass(&mut self, cycles: u64) {
        self.now += cycles;
    }

    fn set_now(&mut self, at: u64) {
        self.now = at;
    }
}

struct Castles {
    cpu: Cpu,
    main: Main,
    /// The ball, up and across.
    rolls: [Roll; 2],
    /// The version with a joystick in the place of the ball.
    joystick: bool,
    speed: u64,
}

impl Castles {
    fn controls(&mut self, i: &FrameInput) {
        let m = &mut self.main;
        let pad = i.pads[0];
        let starts = [pad, i.pads[1]].map(|p| p.has(ArcadePad::START));
        // The buttons beside the ball start a game, too.
        if starts[0] || pad.has(ArcadePad::BTN1) || i.pointer.right {
            m.ports[0] &= !0x40;
        }
        if starts[1] || pad.has(ArcadePad::BTN2) {
            m.ports[0] &= !0x80;
        }
        let [x, y, ..] = i.axes[0];
        if self.joystick {
            let (across, up) = crate::kit::inputs::eight_ways(x, y);
            let has = |b: u16| pad.has(b);
            let held = u8::from(across < 0 || has(ArcadePad::LEFT))
                | u8::from(up < 0 || has(ArcadePad::DOWN)) << 1
                | u8::from(up > 0 || has(ArcadePad::UP)) << 2
                | u8::from(across > 0 || has(ArcadePad::RIGHT)) << 3;
            m.ball = [!held, 0xFF, 0xFF, 0xFF];
            return;
        }
        let way = |less: u16, more: u16| i32::from(pad.has(more)) - i32::from(pad.has(less));
        let [down, across] = &mut self.rolls;
        down.turn(y, way(ArcadePad::DOWN, ArcadePad::UP), -i.pointer.dy);
        across.turn(x, way(ArcadePad::LEFT, ArcadePad::RIGHT), i.pointer.dx);
        let place = [down.value(), across.value()];
        m.ball = [place[0], place[1], place[0], place[1]];
    }

    fn run(&mut self, line: u64, irq: bool) {
        let until = line_end(line, CLOCK, CLOCK, LINE);
        self.main.due = if irq { mos6502::irq_at(until, self.speed) } else { u64::MAX };
        mos6502::run_at("maincpu", &mut self.cpu, &mut self.main, until, self.speed);
        self.main.due = u64::MAX;
        self.main.irq |= irq;
    }
}

impl Board for Castles {
    fn summary(&self) -> String {
        "Atari Crystal Castles (6502 at 1.25 MHz, two POKEYs)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (CLOCK, FRAME)
    }

    fn frame(&mut self, n: u64, i: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        self.main.ports.copy_from_slice(ports);
        self.main.pokeys[1].pins = ports[1];
        self.controls(i);
        self.main.start = n * FRAME;
        self.main.shown = screen.is_some();
        self.main.drawn = 0;
        // The sync PROM asks for an interrupt every 64 lines.
        for part in 1..=4 {
            self.run(n * LINES + part * 64, true);
            self.main.draw_to((part as usize * 64 + 1).min(LINES as usize));
        }
        for p in &mut self.main.pokeys {
            p.run_to((n + 1) * FRAME);
        }
        if let Some(mut s) = screen {
            for (y, line) in self.main.picture.iter().enumerate() {
                s.row(y).copy_from_slice(line);
            }
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        for p in &mut self.main.pokeys {
            p.mix(mixer, 256);
        }
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.main.irq = false;
        self.main.latches = [0; 2];
        self.main.pokeys.iter_mut().for_each(PokeyChip::reset);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CCAS", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, m.ram, m.kept, m.scores, m.latches, m.walker, m.scroll);
            state_all!(io, m.pens, m.ports, m.ball, m.irq, m.now, m.start, self.rolls);
            m.pokeys.iter_mut().for_each(|p| p.state(io));
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[0x8000..])
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.main.scores[..])
    }

    fn load_nvram(&mut self, data: &[u8]) {
        for (n, &v) in data.iter().take(0x100).enumerate() {
            (self.main.kept[n], self.main.scores[n]) = (v, v);
        }
    }

    fn hints(&self) -> Vec<ControlHint> {
        let ball = if self.joystick { "walk" } else { "roll the ball: walk" };
        let mut hints = vec![("Left stick, D-pad", ball), ("A, B", "jump")];
        if !self.joystick {
            hints.push(("Mouse, finger", "roll the ball; second click: jump"));
        }
        hints
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ball_rolls_with_the_stick_as_with_the_d_pad_and_stops_without_them() {
        let after = |axis, way| {
            let mut r = Roll::default();
            (0..20).for_each(|_| r.turn(axis, way, 0.0));
            let there = r.value();
            r.turn(0, 0, 0.0);
            (there, r.value())
        };
        let (stick, stopped) = after(32_767, 0);
        assert!(stick != 0 && stick == stopped);
        assert_eq!(after(0, 0), (0, 0));
        assert_ne!(after(0, 1).0, after(0, -1).0);
        assert_ne!(after(32_767, 0).0, after(-32_767, 0).0);
    }
}
