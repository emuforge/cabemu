//! Atari's Missile Command.
//!
//! Port of MAME 0.289's `src/mame/atari/missile.cpp` by Aaron Giles (BSD-3-Clause). A 6502 at 1.25 MHz,
//! half of it while the lowest 32 lines are shown, and a bitmap of 256x231 dots of two bits, with a
//! third one in those lines. An instruction of the kind `LDA ($nn,X)` reaches the bitmap a dot at a
//! time through the whole address range: logic counts five cycles from its opcode.

mod aim;
mod roms;

use aim::Aim;
use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_pokey::Load;
use forge_state::{StateIo, Stateful};
pub use roms::ROM_SETS;

use crate::kit::chips::PokeyChip;
use crate::kit::mos6502::{self, START, Side};
use crate::kit::{BLACK, Board, Rgba, Screen, Shell, region_in};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ControlHint, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "missile", family_name: "Atari Missile Command", create };

/// The POKEY's clock, its cycles in a line, and the lines in a frame, which starts with line 0.
const CLOCK: u64 = 1_250_000;
const LINE: u64 = 80;
const LINES: u64 = 256;
const FRAME: u64 = LINE * LINES;
/// The line from which the processor runs at half the speed, and its cycles in a frame.
const SLOW: u64 = 224;
const CYCLES: u64 = SLOW * LINE + (LINES - SLOW) * LINE / 2;
/// The first line that is shown, and the last line of vertical blank as the program sees it.
const TOP: u64 = 25;
const BLANK: u64 = 24;

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    // The output has 10k to the supply and 0.1 uF.
    let load = Load::PullUp { ohms: 10_000, picofarads: 100_000, full: 32_768 };
    let board = Missile {
        cpu: Cpu::new(Variant::Nmos),
        main: Main {
            rom: region_in(set, "maincpu")?,
            masks: region_in(set, "proms")?,
            ram: Box::new([0; 0x4000]),
            pens: [BLACK; 8],
            ports: [0; 4],
            ball: [0, 15],
            ball_seen: true,
            ball_read: false,
            due: false,
            pin: false,
            held: false,
            now: START,
            fetch: 0,
            dots: 0,
            frame: (0, 0),
            pokey: PokeyChip::new(CLOCK as u32, load),
        },
        aim: Aim::default(),
        speed: 100,
    };
    let tags = ["IN0", "IN1", "R10", "R8"];
    Shell::boxed(set, config, include_str!("ports.tsv"), &tags, board)
}

struct Main {
    rom: Box<[u8; 0x8000]>,
    /// Which bits a dot's write keeps.
    masks: Box<[u8; 0x20]>,
    ram: Box<[u8; 0x4000]>,
    pens: [Rgba; 8],
    ports: [u8; 4],
    /// The ball's two counters of four bits, across and up.
    ball: [u8; 2],
    /// The program read the ball since it turned.
    ball_seen: bool,
    /// Port 0 reads the ball, not the switches.
    ball_read: bool,
    /// The interrupt that the next opcode's fetch brings to the pin, and the pin.
    due: bool,
    pin: bool,
    /// The pin before this instruction. The program is interrupted after the instruction whose fetch
    /// lowers the pin, and that one still reaches the bitmap by dots.
    held: bool,
    now: u64,
    /// The cycle of the instruction's first fetch.
    fetch: u64,
    /// The cycle that reaches the bitmap by dots.
    dots: u64,
    /// The frame's number and its first cycle.
    frame: (u64, u64),
    pokey: PokeyChip,
}

/// Where the third bit of a dot in the lowest lines is.
const fn third(dot: usize) -> usize {
    (dot & 0x800) >> 1 | (!dot & 0x800) >> 2 | (dot & 0x7F8) >> 2 | (dot & 0x1000) >> 12
}

/// The cycle that line `line` of a frame starts with. The first frame has no slow lines.
const fn line_at((n, start): (u64, u64), line: u64) -> u64 {
    start
        + if n == 0 || line <= SLOW { line * LINE } else { SLOW * LINE + (line - SLOW) * LINE / 2 }
}

impl Main {
    /// The POKEY's cycle at the processor's.
    fn time(&self, at: u64) -> u64 {
        let (n, start) = self.frame;
        let x = at.saturating_sub(start);
        n * FRAME + if n == 0 { x } else { x + x.saturating_sub(SLOW * LINE) }
    }

    fn dot_read(&mut self, dot: usize) -> u8 {
        let both = self.ram[dot >> 2] & 0x11 << (dot & 3);
        let mut value = 0xFF;
        value &= if both & 0xF0 == 0 { !0x80 } else { 0xFF };
        value &= if both & 0x0F == 0 { !0x40 } else { 0xFF };
        if dot >= 0xE000 {
            if self.ram[third(dot)] & 1 << (dot & 7) == 0 {
                value &= !0x20;
            }
            self.now += 1;
        }
        value
    }

    fn dot_write(&mut self, dot: usize, value: u8) {
        let mut put = |at: usize, data: u8, keep: u8| {
            let to = &mut self.ram[at & 0x3FFF];
            *to = *to & keep | data & !keep;
        };
        put(dot >> 2, [0, 0x0F, 0xF0, 0xFF][usize::from(value >> 6)], self.masks[dot & 7 | 0x10]);
        if dot >= 0xE000 {
            let data = if value & 0x20 != 0 { 0xFF } else { 0 };
            put(third(dot), data, self.masks[dot & 7 | 0x18]);
            self.now += 1;
        }
    }

    fn port(&mut self, address: u16, at: u64) -> u8 {
        match address >> 8 & 7 {
            0 if self.ball_read => {
                self.ball_seen = true;
                self.ball[1] << 4 | self.ball[0] & 15
            }
            0 => self.ports[0],
            1 => {
                let blank = at < line_at(self.frame, BLANK);
                self.ports[1] & 0x7F | u8::from(blank) << 7
            }
            2 => self.ports[2],
            _ => 0xFF,
        }
    }
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16) -> u8 {
        let at = self.now;
        self.now += 1;
        if at == self.dots {
            return self.dot_read(usize::from(address));
        }
        let a = usize::from(address & 0x7FFF);
        let value = match a >> 12 {
            0..=3 => self.ram[a],
            5..=7 => self.rom[a],
            _ if a < 0x4800 => {
                let t = self.time(at);
                let random = address & 0x7FFF == 0x400A && !self.pokey.held();
                let same = if random { crate::trace::number(t, FRAME) } else { None };
                same.unwrap_or_else(|| self.pokey.read(address, t))
            }
            _ => self.port(address, at),
        };
        if at == self.fetch && value & 0x1F == 1 && !self.held {
            self.dots = at + 5;
        }
        value
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8) {
        let at = self.now;
        self.now += 1;
        if at == self.dots {
            self.dot_write(usize::from(address), value);
            return;
        }
        let a = usize::from(address & 0x7FFF);
        match a >> 8 {
            0..0x40 => self.ram[a] = value,
            0x40..0x48 => {
                let t = self.time(at);
                self.pokey.write(address, value, t);
            }
            0x48 => self.ball_read = value & 1 != 0,
            0x4B => {
                let on = |bit: u8| if value >> bit & 1 == 0 { 255 } else { 0 };
                self.pens[a & 7] = [on(3), on(2), on(1), 255];
            }
            0x4D => self.due = false,
            _ => {}
        }
    }

    fn irq(&mut self) -> bool {
        self.pin
    }
}

impl Side for Main {
    fn now(&self) -> u64 {
        self.now
    }

    fn quiet_until(&self, until: u64) -> u64 {
        if self.due == self.pin { until } else { self.now }
    }

    fn peek(&self, address: u16) -> Option<u8> {
        let a = usize::from(address & 0x7FFF);
        match a >> 12 {
            0..=3 => Some(self.ram[a]),
            5..=7 => Some(self.rom[a]),
            _ => None,
        }
    }

    fn pass(&mut self, cycles: u64) {
        self.now += cycles;
    }

    #[inline(always)]
    fn sync(&mut self) {
        self.held = std::mem::replace(&mut self.pin, self.due);
        self.fetch = self.now;
    }

    fn set_now(&mut self, at: u64) {
        self.now = at;
    }
}

struct Missile {
    cpu: Cpu,
    main: Main,
    aim: Aim,
    speed: u64,
}

impl Missile {
    /// Draws the lines `from` to `to`, not included.
    fn draw(&self, screen: &mut Screen<'_>, from: u64, to: u64) {
        let m = &self.main;
        for y in from.max(TOP)..to {
            let row = screen.row((y - TOP) as usize);
            let y = y as usize;
            let pairs = &m.ram[y * 64..][..64];
            let low = (y as u64 >= SLOW).then(|| &m.ram[third(y << 8)..]);
            for (n, dots) in row.as_chunks_mut::<8>().0.iter_mut().enumerate() {
                let third = low.map_or(0, |l| l[n * 2]);
                for (x, to) in dots.iter_mut().enumerate() {
                    let pair = pairs[n * 2 + x / 4] >> (x & 3);
                    let pen = pair >> 2 & 4 | pair << 1 & 2 | third >> x & 1;
                    *to = m.pens[usize::from(pen)];
                }
            }
        }
    }
}

impl Board for Missile {
    fn summary(&self) -> String {
        "Atari Missile Command (6502 at 1.25 MHz, POKEY)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (CLOCK, FRAME)
    }

    fn aims(&self) -> usize {
        2
    }

    fn frame(&mut self, n: u64, i: &FrameInput, ports: &[u8], mut screen: Option<Screen<'_>>) {
        self.main.ports.copy_from_slice(ports);
        // The cocktail cabinet's picture turns for the second player: the switch stays upright.
        self.main.pokey.pins = ports[3] & 0x7F;
        // Each button is the board's own.
        self.main.ports[1] |= 7;
        self.aim.frame(i, &mut self.main);
        let start = if n == 0 { 0 } else { FRAME + (n - 1) * CYCLES };
        self.main.frame = (n, start);
        for part in 0..LINES / 32 {
            let line = part * 32;
            if n > 0 {
                // 32V clocks the interrupt's flip-flop.
                self.main.due = part & 1 == 0;
            }
            self.aim.part(&mut self.main);
            let until = line_at(self.main.frame, line + 32);
            mos6502::run_at("maincpu", &mut self.cpu, &mut self.main, until, self.speed);
            if let Some(s) = &mut screen {
                self.draw(s, line, line + 32);
            }
        }
        self.main.pokey.run_to((n + 1) * FRAME);
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.pokey.mix(mixer, 256);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.main.pokey.reset();
        (self.main.due, self.main.pin, self.main.dots) = (false, false, 0);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MISL", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, m.ram, m.pens, m.ports, m.ball, m.ball_seen);
            state_all!(io, m.ball_read, m.due, m.pin, m.held);
            state_all!(io, m.now, m.fetch, m.dots, m.frame.0, m.frame.1, m.pokey, self.aim);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![
            ("Either stick, mouse, finger", "aim"),
            ("X, A, B", "left, middle, right base"),
            ("L2, R1, R2", "the same"),
            ("Click, tap", "aim, then fire from the nearest base"),
        ]
    }
}
