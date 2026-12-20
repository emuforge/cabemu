//! Cloak & Dagger (1983): two 6502s that share 2 KiB, characters, 64 motion objects and a
//! picture that the second 6502 draws into one of two pages, with two POKEYs.
//!
//! Ported from MAME 0.289's `atari/cloak.cpp` (BSD-3-Clause, Dan Boris and Mirko Buffoni), whose
//! clocks of the two 6502s and interrupt rates are estimates.

use cab_board::drive::PEDAL_DOWN;
use cab_board::trace;
use cab_rom::{LoadedRomSet, Orientation, RomSetDesc, ScreenSpec};
use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_pokey::{Load, Pokey};
use forge_state::{StateIo, Stateful};

use super::cloak_roms::CLOAK;
use super::common::{Raster, Timing};
use super::jedi::write_trace;
use super::roms::Title;
use super::tiles::{Cell, Layout, Tiles, playfield_row};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame};

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_cloak";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari Cloak & Dagger (two 6502s, two POKEYs)";

/// Time is counted in fifteenths of a microsecond: the main 6502 runs at 1 MHz, the second one and
/// the POKEYs at 1.25 MHz.
const MAIN: u64 = 15;
const SECOND: u64 = 12;
const FRAME: u64 = 250_000;
/// The vertical blank takes 2.5 milliseconds.
const BLANK: u64 = 37_500;
/// The processors are interrupted 240 and 120 times a second.
const MAIN_TICK: u64 = FRAME / 4;
const SECOND_TICK: u64 = FRAME / 2;
/// How long one processor runs ahead of the other.
const SLICE: u64 = 600;
const WIDTH: usize = 256;
const HEIGHT: usize = 232;
/// Frames that the watchdog waits for.
const WATCHDOG: u8 = 180;

/// POKEY cycles in one sample, and their op-amps with a low pass, each half of the sound.
const SAMPLE: u32 = 28;
const LOADS: [Load; 2] = [
    Load::OpAmp { ohms: 1000, picofarads: 47_000, full: 16_384 },
    Load::OpAmp { ohms: 1000, picofarads: 22_000, full: 16_384 },
];

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[Title {
    shortname: "cloak",
    description: "Cloak & Dagger (rev 5)",
    year: "1983",
    players: 2,
    buttons: 1,
    analog: false,
}
.on(
    DRIVER_ID,
    ScreenSpec {
        width: WIDTH as u32,
        height: HEIGHT as u32,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    CLOAK,
)];

/// The picture that the second 6502 draws: two pages of a nibble for each pixel, one shown
/// while it draws into the other.
struct Canvas {
    pages: Box<[[u8; 0x1_0000]; 2]>,
    drawn: usize,
    x: u8,
    y: u8,
}

impl Canvas {
    const fn at(&self) -> usize {
        (self.y as usize) << 8 | self.x as usize
    }

    /// The place moves on by the register that was used.
    fn step(&mut self, n: u16) {
        let (x, y): (u8, u8) = match n {
            0 => (0xFF, 1),
            1 => (0, 0xFF),
            2 => (0xFF, 0),
            4 => (1, 1),
            5 => (0, 1),
            6 => (1, 0),
            _ => (0, 0),
        };
        self.x = self.x.wrapping_add(x);
        self.y = self.y.wrapping_add(y);
    }

    fn read(&mut self, n: u16) -> u8 {
        let v = self.pages[self.drawn ^ 1][self.at()];
        self.step(n);
        v
    }

    fn write(&mut self, n: u16, v: u8) {
        match n {
            3 => self.x = v,
            7 => self.y = v,
            _ => {
                let at = self.at();
                self.pages[self.drawn][at] = v & 15;
                self.step(n);
            }
        }
    }
}

/// What both processors are connected to.
struct Board {
    program: Vec<u8>,
    second_program: Vec<u8>,
    /// The main 6502's own KiB and the characters', and what the two share.
    ram: Box<[u8; 0x800]>,
    shared: Box<[u8; 0x800]>,
    second_ram: Box<[u8; 0x800]>,
    objects: [u8; 0x100],
    colors: [[u8; 4]; 0x40],
    words: [u16; 0x40],
    nvram: Vec<u8>,
    canvas: Canvas,
    pokeys: [Pokey; 2],
    heard: u64,
    irq: bool,
    second_irq: bool,
    watchdog: u8,
    ports: [u8; 3],
    tiles: Tiles,
    shapes: Tiles,
    raster: Raster,
    levels: [u8; 8],
    /// Where this frame started, and where each processor is.
    frame: u64,
    now: u64,
    second_now: u64,
}

impl Board {
    fn listen(&mut self) {
        let cycles = (self.now - self.heard) / SECOND;
        if cycles > 0 {
            self.heard += cycles * SECOND;
            for p in &mut self.pokeys {
                p.tick(cycles as u32);
            }
        }
    }

    /// The line that the beam is on at time `at`: the vertical blank comes before the picture's.
    fn beam(&self, at: u64) -> i32 {
        (at.saturating_sub(self.frame + BLANK) * HEIGHT as u64 / (FRAME - BLANK)) as i32
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u16) -> u8 {
        match a {
            0x1000..=0x100F | 0x1800..=0x180F => {
                let i = usize::from(a >> 11 & 1);
                if a & 15 == 8 {
                    // The start buttons and the DIP switches are on the pot pins.
                    return if i == 0 { self.ports[2] | 0x0F } else { DIPS };
                }
                self.listen();
                self.pokeys[i].read(a & 15)
            }
            0x2000 => self.ports[0],
            0x2200 => 0xFF,
            0x2400 => {
                let blank = self.now - self.frame < BLANK;
                self.ports[1] & !u8::from(blank)
            }
            0x2800..=0x29FF => self.nvram[usize::from(a & 0x1FF)],
            0x3000..=0x30FF => self.objects[usize::from(a & 0xFF)],
            _ => 0,
        }
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u16, v: u8) {
        match a {
            0x1000..=0x100F | 0x1800..=0x180F => {
                self.listen();
                self.pokeys[usize::from(a >> 11 & 1)].write(a & 15, v);
            }
            0x2800..=0x29FF => self.nvram[usize::from(a & 0x1FF)] = v,
            0x3000..=0x30FF => self.objects[usize::from(a & 0xFF)] = v,
            0x3200..=0x327F => {
                // The ninth bit is the address's.
                let word = (a & 0x40) << 2 | u16::from(v);
                let i = usize::from(a & 0x3F);
                if word != self.words[i] {
                    self.draw_to(self.beam(self.now) - 1);
                    self.words[i] = word;
                    self.colors[i] = color(word, &self.levels);
                }
            }
            0x3A00 => self.watchdog = 0,
            0x3C00 => self.irq = false,
            _ => {}
        }
    }

    fn draw_to(&mut self, last: i32) {
        let Some((first, last)) = self.raster.take(last) else { return };
        let mut line = [0u16; WIDTH];
        for row in first..=last {
            // The picture starts at line 24.
            let y = row as usize + 24;
            let names = &self.ram[0x400 + (y >> 3 << 5)..][..32];
            playfield_row(&mut line, &self.tiles, 0, y & 7, |n| Cell {
                tile: u32::from(names[n]),
                color: 0,
                flip: false,
            });
            let drawn = &self.canvas.pages[self.canvas.drawn ^ 1][y << 8..][..0x100];
            for (x, &v) in drawn.iter().enumerate() {
                if v & 7 != 0 {
                    // Each half of the picture has its own eight colours.
                    line[(x + 0xFA) & 0xFF] = 0x10 | (x as u16 & 0x80) >> 4 | u16::from(v & 7);
                }
            }
            for n in (0..64).rev() {
                let row = y as i32 - (240 - i32::from(self.objects[n]));
                if !(0..16).contains(&row) {
                    continue;
                }
                let (shape, left) = (self.objects[n + 64], usize::from(self.objects[n + 192]));
                let pens = self.shapes.row(u32::from(shape & 0x7F), row as usize);
                for (i, p) in line[left..].iter_mut().take(8).enumerate() {
                    let pen = pens[if shape & 0x80 != 0 { 7 - i } else { i }];
                    if pen != 0 {
                        *p = 0x20 | u16::from(pen);
                    }
                }
            }
            self.raster.put(row, &line, &self.colors);
        }
    }
}

/// The DIP switches as the game was shipped: one credit for a game.
const DIPS: u8 = 0x02;

/// A colour of three bits each of red, green and blue, upside down.
fn color(word: u16, levels: &[u8; 8]) -> [u8; 4] {
    let part = |shift: u16| levels[usize::from(!word >> shift & 7)];
    [part(6), part(3), part(0), 0xFF]
}

/// What three resistors of 10, 4.7 and 2.2 kilohms give beside a pull-up of 1 kilohm, for each of
/// their eight values.
fn levels() -> [u8; 8] {
    const OHMS: [f64; 3] = [10_000.0, 4_700.0, 2_200.0];
    // Each bit's voltage alone, with the others at ground.
    let alone: Vec<f64> = (0..3)
        .map(|n| {
            let ground: f64 = (0..3).filter(|&i| i != n).map(|i| 1.0 / OHMS[i]).sum();
            let up = 1.0 / 1_000.0 + 1.0 / OHMS[n];
            up / (up + ground)
        })
        .collect();
    let scale = 255.0 / alone.iter().sum::<f64>();
    std::array::from_fn(|v| {
        let sum: f64 = (0..3).filter(|n| v >> n & 1 != 0).map(|n| alone[n] * scale).sum();
        (sum + 0.5) as u8
    })
}

/// The main 6502's side.
impl Bus for Board {
    #[inline(always)]
    fn read(&mut self, a: u16) -> u8 {
        self.now += MAIN;
        match a >> 11 {
            8.. => {
                // Taking the interrupt ends it.
                if a == 0xFFFE {
                    self.irq = false;
                }
                self.program[usize::from(a)]
            }
            0 => self.ram[usize::from(a)],
            1 => self.shared[usize::from(a & 0x7FF)],
            _ => self.io_read(a),
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u16, v: u8) {
        self.now += MAIN;
        match a >> 11 {
            0 => self.ram[usize::from(a)] = v,
            1 => self.shared[usize::from(a & 0x7FF)] = v,
            2..8 => self.io_write(a, v),
            _ => {}
        }
    }

    #[inline(always)]
    fn irq(&mut self) -> bool {
        self.irq
    }
}

/// The board as the second 6502 sees it.
struct Second<'a>(&'a mut Board);

impl Bus for Second<'_> {
    #[inline(always)]
    fn read(&mut self, a: u16) -> u8 {
        let b = &mut *self.0;
        b.second_now += SECOND;
        match a {
            0x2000.. => {
                if a == 0xFFFE {
                    b.second_irq = false;
                }
                b.second_program[usize::from(a)]
            }
            0x0008..=0x000F => b.canvas.read(a & 7),
            0x0000..=0x07FF => b.second_ram[usize::from(a)],
            0x0800..=0x0FFF => b.shared[usize::from(a & 0x7FF)],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u16, v: u8) {
        let b = &mut *self.0;
        b.second_now += SECOND;
        match a {
            0x0008..=0x000F => b.canvas.write(a & 7, v),
            0x0000..=0x07FF => b.second_ram[usize::from(a)] = v,
            0x0800..=0x0FFF => b.shared[usize::from(a & 0x7FF)] = v,
            0x1000 => b.second_irq = false,
            0x1200 => {
                // Which page is drawn; bit 1 clears it.
                b.draw_to(b.beam(b.second_now) - 1);
                b.canvas.drawn = usize::from(v & 1);
                if v & 2 != 0 {
                    b.canvas.pages[usize::from(v & 1)].fill(0);
                }
            }
            _ => {}
        }
    }

    #[inline(always)]
    fn irq(&mut self) -> bool {
        self.0.second_irq
    }
}

/// The board with its processors.
pub struct Cloak {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    second: Cpu,
    board: Board,
    mixer: AudioMixer,
    audio: Vec<i16>,
    both: Vec<i16>,
}

impl Cloak {
    fn run(&mut self, until: u64) {
        let b = &mut self.board;
        let tracing = trace::active();
        while b.now < until {
            if tracing {
                write_trace(&self.cpu, b.now / MAIN);
            }
            let from = self.cpu.pc;
            self.cpu.step(b);
            if !tracing && self.cpu.branched_back(from) && b.now < until {
                let board = &*b;
                let skipped = self.cpu.pass_wait((until - board.now).div_ceil(MAIN), |a| match a {
                    0x4000.. => Some(board.program[usize::from(a)]),
                    0..0x800 => Some(board.ram[usize::from(a)]),
                    0x800..0x1000 => Some(board.shared[usize::from(a & 0x7FF)]),
                    _ => None,
                });
                b.now += skipped * MAIN;
            }
        }
        let tracing = trace::active_for("slave");
        while b.second_now < until {
            if tracing {
                write_trace(&self.second, b.second_now / SECOND);
            }
            let from = self.second.pc;
            self.second.step(&mut Second(b));
            if !tracing && self.second.branched_back(from) && b.second_now < until {
                let board = &*b;
                let left = (until - board.second_now).div_ceil(SECOND);
                let skipped = self.second.pass_wait(left, |a| match a {
                    0x2000.. => Some(board.second_program[usize::from(a)]),
                    8..16 => None,
                    0..0x800 => Some(board.second_ram[usize::from(a)]),
                    0x800..0x1000 => Some(board.shared[usize::from(a & 0x7FF)]),
                    _ => None,
                });
                b.second_now += skipped * SECOND;
            }
        }
    }

    fn restart(&mut self) {
        let b = &mut self.board;
        b.irq = false;
        b.second_irq = false;
        b.watchdog = 0;
        self.cpu.reset();
        self.second.reset();
    }

    fn inputs(&mut self, input: &FrameInput) {
        let pad = input.pads[0];
        let ways = |held: [bool; 4]| {
            held.iter().enumerate().fold(0u8, |v, (i, &on)| v | u8::from(on) << i)
        };
        let walk =
            [ArcadePad::DOWN, ArcadePad::UP, ArcadePad::RIGHT, ArcadePad::LEFT].map(|b| pad.has(b));
        // The right joystick is the right stick, and the face buttons where they are on a pad.
        let mut right = FrameInput::default();
        right.axes[0] = [input.axes[0][2], input.axes[0][3], 0, 0];
        let stick = right.left_stick_as_pad(0);
        let aim = [
            (ArcadePad::DOWN, ArcadePad::BTN1),
            (ArcadePad::UP, ArcadePad::BTN4),
            (ArcadePad::RIGHT, ArcadePad::BTN2),
            (ArcadePad::LEFT, ArcadePad::BTN3),
        ]
        .map(|(way, button)| stick.has(way) || pad.has(button));
        let held = |p: usize, b| input.pads[p].has(b);
        let pulled = input.triggers[0].iter().any(|&t| t >= PEDAL_DOWN)
            || held(0, ArcadePad::BTN5)
            || held(0, ArcadePad::BTN6);
        let low = |bits: &[(u8, bool)]| {
            bits.iter().fold(0xFF, |v, &(bit, on)| if on { v & !bit } else { v })
        };
        self.board.ports = [
            !(ways(aim) | ways(walk) << 4),
            low(&[
                (0x02, input.service_active),
                (0x04, held(1, ArcadePad::COIN)),
                (0x08, held(0, ArcadePad::COIN)),
                (0x80, pulled),
            ]),
            u8::from(held(1, ArcadePad::START)) << 6 | u8::from(held(0, ArcadePad::START)) << 7,
        ];
    }
}

impl ArcadeDriver for Cloak {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        FAMILY_NAME.into()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.inputs(input);
        let start = self.board.frame;
        self.board.raster.begin(render_video);
        self.board.watchdog += 1;
        if self.board.watchdog >= WATCHDOG {
            self.restart();
        }
        let mut at = start;
        while at < start + FRAME {
            // Nothing interrupts at power on.
            if at > 0 && at.is_multiple_of(MAIN_TICK) {
                self.board.irq = true;
            }
            if at > 0 && at.is_multiple_of(SECOND_TICK) {
                self.board.second_irq = true;
            }
            at = (at + SLICE).min(at / MAIN_TICK * MAIN_TICK + MAIN_TICK);
            self.run(at);
        }
        self.board.draw_to(HEIGHT as i32 - 1);
        self.board.frame += FRAME;

        self.board.listen();
        self.mixer.begin_frame((cab_sched::DEFAULT_SAMPLE_RATE / 60) as usize);
        let [a, b] = &mut self.board.pokeys;
        if render_audio {
            self.both.clear();
            self.both.extend(a.audio().iter().zip(b.audio()).map(|(&a, &b)| a.saturating_add(b)));
            self.mixer.mix_resampled_mono(&self.both, 256);
        }
        a.clear_audio();
        b.clear_audio();
        self.audio.clear();
        self.audio.extend_from_slice(self.mixer.finish_frame(false));
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        for m in [&mut b.ram, &mut b.shared, &mut b.second_ram] {
            m.fill(0);
        }
        for p in b.canvas.pages.iter_mut() {
            p.fill(0);
        }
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
        io.section(*b"CLOK", 1, |io, _| {
            self.cpu.state(io);
            self.second.state(io);
            let b = &mut self.board;
            b.ram.state(io);
            b.shared.state(io);
            b.second_ram.state(io);
            b.objects.state(io);
            b.words.state(io);
            io.bytes(&mut b.nvram);
            for p in b.canvas.pages.iter_mut() {
                io.bytes(p);
            }
            b.canvas.drawn.state(io);
            b.canvas.x.state(io);
            b.canvas.y.state(io);
            b.pokeys.state(io);
            b.heard.state(io);
            b.irq.state(io);
            b.second_irq.state(io);
            b.watchdog.state(io);
            b.frame.state(io);
            b.now.state(io);
            b.second_now.state(io);
            self.mixer.state(io);
            if io.loading() {
                b.canvas.drawn &= 1;
                b.heard = b.heard.min(b.now);
                b.colors = b.words.map(|w| color(w, &b.levels));
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.board.nvram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        for (k, &d) in self.board.nvram.iter_mut().zip(data) {
            *k = d;
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.ram[..])
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        vec![
            ("Left stick, D-pad", "walk"),
            ("Right stick, A/B/X/Y", "shoot that way"),
            ("R2, L2, R1, L1", "light the bomb"),
            ("Start", "start"),
            ("Select", "coin"),
        ]
    }
}

/// Makes the board for a loaded set.
///
/// # Errors
/// When a region is missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    _config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let levels = levels();
    let rows: [usize; 16] = std::array::from_fn(|i| i * 16);
    let tiles = |name: &str, height: usize| -> Result<Tiles, String> {
        let rom = roms.require_region(name)?;
        let half = 0x1000 * 8;
        let layout = Layout {
            planes: &[0, 1, 2, 3],
            x: &[half, half + 4, 0, 4, half + 8, half + 12, 8, 12],
            y: &rows[..height],
            step: height * 16,
        };
        Ok(Tiles::decode(rom, 0x1000 / (height * 2), &layout))
    };
    let pokeys = LOADS.map(|load| {
        let mut p = Pokey::new();
        p.set_output(1_250_000, SAMPLE, load);
        p
    });
    let timing = Timing { width: WIDTH, height: HEIGHT, ..Timing::NTSC };
    let board = Board {
        program: roms.require_region("maincpu")?.to_vec(),
        second_program: roms.require_region("slave")?.to_vec(),
        ram: Box::new([0; 0x800]),
        shared: Box::new([0; 0x800]),
        second_ram: Box::new([0; 0x800]),
        objects: [0; 0x100],
        // Black until the program sets them.
        colors: [color(0x1FF, &levels); 0x40],
        words: [0x1FF; 0x40],
        nvram: vec![0; 0x200],
        canvas: Canvas { pages: Box::new([[0; 0x1_0000]; 2]), drawn: 0, x: 0, y: 0 },
        pokeys,
        heard: 0,
        irq: false,
        second_irq: false,
        watchdog: 0,
        ports: [0xFF, 0xFF, 0],
        tiles: tiles("chars", 8)?,
        shapes: tiles("sprites", 16)?,
        raster: Raster::new(&timing),
        levels,
        frame: 0,
        // MAME's 6502 starts its first instruction in cycle 8, forge's in cycle 7.
        now: MAIN,
        second_now: SECOND,
    };
    Ok(Box::new(Cloak {
        desc: roms.desc,
        cpu: Cpu::new(Variant::Nmos),
        second: Cpu::new(Variant::Nmos),
        board,
        mixer: AudioMixer::default(),
        audio: Vec::with_capacity(2048),
        both: Vec::with_capacity(1024),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_drawing_registers_move_the_place_they_draw_at() {
        let mut c = Canvas { pages: Box::new([[0; 0x1_0000]; 2]), drawn: 1, x: 0, y: 0 };
        c.write(3, 10);
        c.write(7, 20);
        c.write(6, 0x15);
        c.write(0, 2);
        assert_eq!((c.x, c.y), (10, 21));
        assert_eq!((c.pages[1][20 << 8 | 10], c.pages[1][20 << 8 | 11]), (5, 2));
        // The other page is read.
        (c.x, c.y) = (10, 20);
        assert_eq!(c.read(2), 0);
        assert_eq!((c.x, c.y), (9, 20));
    }

    #[test]
    fn colours_are_upside_down_and_reach_the_top() {
        let l = levels();
        assert_eq!((l[0], l[7]), (0, 255));
        assert_eq!(color(0x1FF, &l), [0, 0, 0, 0xFF]);
        assert_eq!(color(0x03F, &l), [255, 0, 0, 0xFF]);
    }
}
