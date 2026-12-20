//! Unico's board for Dragon Master and Master's Fury: a 68000, maps of 8x8, 16x16 and 32x32 tiles, sprites of up to
//! 16x16 tiles, and for sound a PIC16C55 with two MSM6295, or a YM2151 and an MSM6295.
//!
//! A port of MAME 0.289's `src/mame/unico/drgnmst.cpp` and `drgnmst_v.cpp` (BSD-3-Clause, David
//! Haywood).

use cab_board::m68k::{self, Irqs};
use cab_gaelco::gaelco::common::{BankedOki, Dips, FrameClock, OKI_GAIN, merge, rom_words};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::Cpu;
use forge_pic16c5x::{self as pic, Variant};
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;

use super::canvas::{Canvas, Cell, Layout, Map, Tiles};
use super::kit::{Clocked, low_bits, rams};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "drgnmst";

/// The 68000's clock, and the PIC's instruction cycles a second.
const CLOCK: u64 = 12_000_000;
const PIC_CLOCK: u64 = 1_000_000;
const SIZE: (usize, usize) = (384, 224);

/// Dragon Master's sound: the PIC takes a command and plays it on two MSM6295, whose banks it chooses.
struct PicParts {
    program: Box<[u16; 0x200]>,
    /// The first one's upper half is banked, and all of the second one.
    oki: [BankedOki; 2],
    command: u8,
    waiting: bool,
    port_a: u8,
    to_oki: u8,
    control: u8,
    /// The cycle of the instruction that runs.
    now: u64,
}

impl PicParts {
    fn chip(&mut self, n: usize) -> &mut BankedOki {
        self.oki[n].run_to(self.now, PIC_CLOCK);
        &mut self.oki[n]
    }
}

impl pic::Bus for PicParts {
    fn read_rom(&mut self, addr: u16) -> u16 {
        self.program[usize::from(addr & 0x1FF)]
    }

    fn read_port_a(&mut self) -> u8 {
        self.port_a
    }

    fn write_port_a(&mut self, value: u8) {
        self.port_a = value;
    }

    fn read_port_b(&mut self) -> u8 {
        match self.control & 0x1F {
            0x12 => self.chip(1).read() & 15,
            0x16 => self.chip(0).read() & 15,
            0x0B | 0x0F => self.command,
            _ => 0,
        }
    }

    fn write_port_b(&mut self, value: u8) {
        self.to_oki = value;
    }

    fn read_port_c(&mut self) -> u8 {
        u8::from(std::mem::take(&mut self.waiting)) << 6
    }

    fn write_port_c(&mut self, value: u8) {
        self.control = value;
        let first = self.port_a >> 2 & 3 | value >> 5 & 4;
        self.chip(0).set_bank(first.max(1));
        let second = self.port_a & 3 | value >> 3 & 4;
        self.chip(1).set_bank(second);
        let byte = self.to_oki;
        match value & 0x1F {
            0x11 => self.chip(1).write(byte),
            0x15 => self.chip(0).write(byte),
            _ => {}
        }
    }
}

enum Sound {
    Pic(pic::Cpu, Box<PicParts>),
    Fm(Box<Clocked<Ym2151>>, BankedOki),
}

impl Sound {
    /// Runs up to `at` of the 68000's cycles at its stock clock.
    fn run_to(&mut self, at: u64) {
        match self {
            Self::Pic(cpu, parts) => {
                let until = at * PIC_CLOCK / CLOCK;
                while cpu.cycles() < until {
                    parts.now = cpu.cycles();
                    cpu.step(&mut **parts);
                }
                parts.now = cpu.cycles();
            }
            Self::Fm(_, oki) => oki.run_to(at, CLOCK),
        }
    }

    fn reset(&mut self, at: u64) {
        match self {
            Self::Pic(cpu, p) => {
                cpu.power_on_reset();
                (p.command, p.waiting, p.port_a, p.to_oki, p.control) = (0, false, 0, 0, 0);
                for oki in &mut p.oki {
                    oki.reset(cpu.cycles(), PIC_CLOCK);
                }
                p.oki[0].set_bank(1);
            }
            Self::Fm(opm, oki) => {
                opm.reset(at);
                oki.reset(at, CLOCK);
            }
        }
    }

    fn mix(&mut self, mixer: &mut AudioMixer, at: u64) {
        self.run_to(at);
        match self {
            Self::Pic(_, p) => {
                for n in 0..2 {
                    p.chip(n).mix(mixer, OKI_GAIN);
                }
            }
            Self::Fm(opm, oki) => {
                opm.mix(mixer, at);
                // 0.9 of full scale.
                oki.mix(mixer, 922);
            }
        }
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        match self {
            Self::Pic(cpu, p) => {
                cpu.state(io);
                for oki in &mut p.oki {
                    oki.state(io);
                }
                p.command.state(io);
                p.waiting.state(io);
                p.port_a.state(io);
                p.to_oki.state(io);
                p.control.state(io);
                if io.loading() {
                    p.now = cpu.cycles();
                }
            }
            Self::Fm(opm, oki) => {
                opm.state(io);
                oki.state(io);
            }
        }
    }
}

/// The board behind the 68000's bus.
struct Board {
    rom: Vec<u16>,
    ram: Vec<u16>,
    palette: Vec<u16>,
    colours: Vec<[u8; 4]>,
    /// The maps of 16x16, 32x32 and 8x8 tiles.
    maps: Vec<u16>,
    /// Scrolls for the lines of the 16x16 map, in four banks.
    lines: Vec<u16>,
    sprites: Vec<u16>,
    /// From 800100 on, and the order of the maps at 800154.
    regs: [u16; 17],
    order: u16,
    sound: Sound,
    clock: u64,
    irqs: Irqs,
    inputs: [u16; 3],
    switches: [u8; 2],
}

impl Board {
    /// The cycle at the stock clock, which the sound runs on.
    fn stock(&self, at: u64) -> u64 {
        if self.clock == CLOCK {
            at
        } else {
            (u128::from(at) * u128::from(CLOCK) / u128::from(self.clock)) as u64
        }
    }

    #[inline(never)]
    fn read_parts(&mut self, addr: u32, at: u64) -> u16 {
        let word = addr as usize >> 1;
        match addr {
            0x80_0000 => self.inputs[0],
            0x80_0018 => self.inputs[1],
            0x80_001A => u16::from(self.switches[0]) << 8 | 0xFF,
            0x80_001C => u16::from(self.switches[1]) << 8 | 0xFF,
            0x80_0176 => self.inputs[2],
            0x80_0180 | 0x80_0182 | 0x80_0188 => {
                let at = self.stock(at);
                self.sound.run_to(at);
                match &mut self.sound {
                    Sound::Fm(opm, _) if addr < 0x80_0188 => {
                        0xFF00 | u16::from(opm.read((addr >> 1) as u8 & 1, at))
                    }
                    Sound::Fm(_, oki) => 0xFF00 | u16::from(oki.read()),
                    Sound::Pic(..) => 0xFFFF,
                }
            }
            0x90_0000..=0x90_3FFF => self.palette[word & 0x1FFF],
            0x90_4000..=0x90_FFFF => self.maps[word - (0x90_4000 >> 1)],
            0x92_0000..=0x92_3FFF => self.lines[word & 0x1FFF],
            0x93_0000..=0x93_07FF => self.sprites[word & 0x3FF],
            _ => 0xFFFF,
        }
    }

    #[inline(never)]
    fn write_parts(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let word = addr as usize >> 1;
        match addr {
            0x80_0100..=0x80_0121 => merge(&mut self.regs[word - (0x80_0100 >> 1)], val, mask),
            0x80_0154 => merge(&mut self.order, val, mask),
            0x80_0180 | 0x80_0182 | 0x80_0188 if mask & 0xFF != 0 => {
                let at = self.stock(at);
                self.sound.run_to(at);
                let val = val as u8;
                match &mut self.sound {
                    Sound::Pic(_, p) if addr == 0x80_0180 => p.command = val,
                    Sound::Pic(_, p) => p.waiting |= addr == 0x80_0188,
                    Sound::Fm(opm, _) if addr < 0x80_0188 => {
                        opm.write((addr >> 1) as u8 & 1, val, at);
                    }
                    Sound::Fm(_, oki) => oki.write(val),
                }
            }
            0x90_0000..=0x90_3FFF => {
                let place = word & 0x1FFF;
                merge(&mut self.palette[place], val, mask);
                self.colours[place] = colour(self.palette[place]);
            }
            0x90_4000..=0x90_FFFF => merge(&mut self.maps[word - (0x90_4000 >> 1)], val, mask),
            0x92_0000..=0x92_3FFF => merge(&mut self.lines[word & 0x1FFF], val, mask),
            0x93_0000..=0x93_07FF => merge(&mut self.sprites[word & 0x3FF], val, mask),
            _ => {}
        }
    }
}

/// Four bits each of brightness, red, green and blue.
fn colour(w: u16) -> [u8; 4] {
    let bright = u32::from(w >> 12) + 5;
    let part = |v: u16| (u32::from(v & 15) * 17 * bright / 20).min(255) as u8;
    [part(w >> 8), part(w >> 4), part(w), 255]
}

super::kit::bus_68000!(self, Board, 0xFF_0000, 0);

/// The board.
struct DragonDriver {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    board: Board,
    /// Tiles of the sprites, and of the maps of 8x8, 16x16 and 32x32.
    sprites: Tiles,
    tiles: [Tiles; 3],
    /// The sprites as the last vertical blank left them.
    shown: Vec<u16>,
    clock: FrameClock,
    canvas: Canvas,
    fb: Framebuffer,
    mixer: AudioMixer,
}

/// The four lowest attributes of a tile: its colour, and mirrored across and down.
const fn look(attr: u16, pens: u16) -> (u16, (bool, bool)) {
    (pens + ((attr & 0x1F) << 4), (attr & 0x20 != 0, attr & 0x40 != 0))
}

impl DragonDriver {
    /// Draws a map: 0 for 8x8 tiles, 1 for 16x16, 2 for 32x32.
    fn map(&mut self, n: usize, opaque: bool) {
        let b = &self.board;
        let r = |n: usize| i32::from(b.regs[n]);
        let fury = matches!(b.sound, Sound::Fm(..));
        let clear = if opaque { None } else { Some(15) };
        let map = Map { tiles: &self.tiles[n], size: (64, 64), clear, mark: 0 };
        // The tiles go down a page of 256 lines, then to the next column, then to the next page.
        let cell = |ram: usize, shift: usize, column: usize, row: usize| {
            let low = row & ((32 >> shift) - 1);
            let place = column << (5 - shift) | low | (row >> (5 - shift)) << (11 - shift);
            let words = &b.maps[ram + place * 2..][..2];
            (words[0], words[1])
        };
        match n {
            0 => {
                let left = r(6) - if fury { 14 } else { 18 };
                let top = r(7);
                self.canvas.map(
                    &map,
                    |line| (left, top + line),
                    |column, row| {
                        let (code, attr) = cell(0x4000, 0, column, row);
                        let bank =
                            usize::from(code >> 14 & 1) << 16 | usize::from(code >> 15) << 15;
                        let (pens, flip) = look(attr, 0x200);
                        Cell { code: (usize::from(code & 0xFFF) | bank) ^ 0x1_8000, pens, flip }
                    },
                );
            }
            1 => {
                let (left, top) = if fury { (r(9) - 14, r(8)) } else { (r(8) - 16, r(9)) };
                let lines = &b.lines[usize::from(b.regs[4] >> 4 & 3) * 0x800..][..0x400];
                self.canvas.map(
                    &map,
                    |line| {
                        let line = top + line;
                        (left + i32::from(lines[line as usize & 0x3FF]), line)
                    },
                    |column, row| {
                        let (code, attr) = cell(0, 1, column, row);
                        let low = u32::from(code & 0x3FFF).wrapping_sub(0x2000);
                        let code = (low | u32::from(code & 0x4000)) ^ 0x4000;
                        let (pens, flip) = look(attr, 0x400);
                        Cell { code: code as usize, pens, flip }
                    },
                );
            }
            _ => {
                let (left, top) = (r(10) - 18, if fury { r(16) } else { r(11) });
                self.canvas.map(
                    &map,
                    |line| (left, top + line),
                    |column, row| {
                        let (code, attr) = cell(0x2000, 2, column, row);
                        let low = usize::from(code & 0x3FF) + 0xC00;
                        let (pens, flip) = look(attr, 0x600);
                        Cell { code: (low | usize::from(code & 0x1000)) ^ 0x1000, pens, flip }
                    },
                );
            }
        }
    }

    fn render(&mut self) {
        // What the register's bits mean is not known, only these values.
        let order = match self.board.order {
            0x2CC0 | 0x38C0 => [2, 1, 0],
            0x2780 | 0x279A => [1, 0, 2],
            0x2D80 | 0x2CDA => [1, 2, 0],
            0x38DA | 0x215A | 0x2140 => [0, 2, 1],
            0x2451 | 0x2D9A | 0x2440 | 0x245A => [0, 1, 2],
            _ => [2, 0, 1],
        };
        for (n, map) in order.into_iter().enumerate() {
            self.map(map, n == 0);
        }
        for &[x, y, code, attr] in self.shown.as_chunks::<4>().0 {
            if attr & 0xFF00 == 0xFF00 {
                break;
            }
            let (wide, high) = (i32::from(attr >> 8 & 15), i32::from(attr >> 12));
            let (pens, flip) = look(attr, 0);
            for row in 0..=high {
                for column in 0..=wide {
                    let code = usize::from(code) + (column + row * 16) as usize;
                    let x = i32::from(x) + if flip.0 { wide - column } else { column } * 16;
                    let y = i32::from(y) + if flip.1 { high - row } else { row } * 16;
                    let tile = Cell { code, pens, flip };
                    self.canvas.sprite(&self.sprites, tile, (x, y), 15, None);
                }
            }
        }
        self.canvas.show(&self.board.colours, &mut self.fb);
    }
}

/// Demo sounds and continues, one coin for a credit, normal difficulty and English.
const DIPS: Dips =
    Dips { idle: [0xE7, 0xFC], free: [0x40, 0], difficulty: (1, 0x07, [5, 4, 2, 0]) };

impl ArcadeDriver for DragonDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.board.sound {
            Sound::Pic(..) => "Unico Dragon Master (MC68000 @ 12 MHz + PIC16C55 + 2x MSM6295)",
            Sound::Fm(..) => "Unico Master's Fury (MC68000 @ 12 MHz + YM2151 + MSM6295)",
        }
        .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        const KEYS: [(u16, u16); 8] = [
            (ArcadePad::RIGHT, 0x01),
            (ArcadePad::LEFT, 0x02),
            (ArcadePad::DOWN, 0x04),
            (ArcadePad::UP, 0x08),
            (ArcadePad::BTN1, 0x10),
            (ArcadePad::BTN2, 0x20),
            (ArcadePad::BTN3, 0x40),
            (ArcadePad::BTN4, 0x80),
        ];
        const MORE: [(u16, u16); 2] = [(ArcadePad::BTN5, 1), (ArcadePad::BTN6, 2)];
        let b = &mut self.board;
        let [p1, p2] = [input.pads[0], input.pads[1]];
        b.inputs = [
            low_bits(p1, &KEYS) & 0xFF | low_bits(p2, &KEYS) << 8,
            low_bits(p1, &[(ArcadePad::COIN, 1), (ArcadePad::START, 0x10)])
                & low_bits(p2, &[(ArcadePad::COIN, 2), (ArcadePad::START, 0x20)]),
            low_bits(p1, &MORE) << 8 & 0xF00 | low_bits(p2, &MORE) << 12 | 0xFF,
        ];
        let switches = b.switches;
        if input.service_active || p1.has(ArcadePad::TEST) {
            b.switches[1] &= !0x80;
        }

        // A frame starts at vertical blank.
        let (start, end) = self.clock.bounds(self.cpu.cycles());
        if let Some(start) = start {
            b.irqs.raise_on(&mut self.cpu, 2, FrameClock::irq_at(start));
            self.shown.copy_from_slice(&b.sprites);
        }
        crate::trace::run_m68k(&mut self.cpu, &mut self.board, end, |_| true);

        let b = &mut self.board;
        b.switches = switches;
        let now = b.stock(end);
        self.mixer.begin_frame(self.clock.out_samples());
        b.sound.mix(&mut self.mixer, now);
        let _ = self.mixer.finish_frame(false);
        if render_video {
            self.render();
        }
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        for ram in
            [&mut b.ram, &mut b.palette, &mut b.maps, &mut b.lines, &mut b.sprites, &mut self.shown]
        {
            ram.fill(0);
        }
        b.colours.fill([0, 0, 0, 255]);
        (b.regs, b.order) = ([0; 17], 0);
        b.irqs = Irqs::default();
        m68k::reset(&mut self.cpu, b);
        let now = b.stock(self.cpu.cycles());
        b.sound.reset(now);
        self.clock.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SIZE.0 as u32, height: SIZE.1 as u32, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.clock.set_speed(config.cpu_speed_percent);
        self.board.clock = self.clock.now();
        self.board.switches = DIPS.apply(config);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DRGN", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            let words = &mut [
                &mut b.ram,
                &mut b.palette,
                &mut b.maps,
                &mut b.lines,
                &mut b.sprites,
                &mut self.shown,
            ];
            if !rams(io, words) {
                return;
            }
            b.regs.state(io);
            b.order.state(io);
            b.sound.state(io);
            b.irqs.held.state(io);
            b.irqs.at.state(io);
            self.clock.state(io);
            if io.loading() {
                for (to, &word) in b.colours.iter_mut().zip(&b.palette) {
                    *to = colour(word);
                }
            }
        });
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.ram)
    }
}

/// The PIC's program and its configuration word from the Intel HEX text that the dump is: records with
/// 16 bytes of words, the low byte first, and one of 2 bytes at 1ffe.
fn pic_program(text: &[u8]) -> (Box<[u16; 0x200]>, u16) {
    let mut program = Box::new([0xFFF; 0x200]);
    let mut fuses = 0;
    let mut at = 0;
    for record in text.split(|&c| c == b':').skip(1) {
        let digits = record.iter().map_while(|&c| (c as char).to_digit(16));
        let digits: Vec<u16> = digits.map(|d| d as u16).collect();
        let words = digits.get(8..).unwrap_or_default().as_chunks::<4>().0.iter();
        let words = words.map(|&[a, b, c, d]| c << 12 | d << 8 | a << 4 | b);
        match digits[..] {
            [1, 0, ..] => {
                for word in words.take(8) {
                    if let Some(to) = program.get_mut(at) {
                        *to = word;
                    }
                    at += 1;
                }
            }
            [0, 2, 1, ..] => fuses = words.take(1).next().unwrap_or(0),
            _ => {}
        }
    }
    (program, fuses)
}

/// The sprites' ROM as the board has it: a ROM's parts are far from each other, and the set has them
/// one behind the other.
fn sprite_rom(rom: &[u8], small: usize) -> Vec<u8> {
    let mut out = vec![0; 0x80_0000];
    let parts = [0, 0x40_0000, 0x10_0000, 0x50_0000].map(|to| (to, 0x10_0000));
    let parts = parts.into_iter().chain([(0x20_0000, small), (0x60_0000, small)]);
    let mut from = 0;
    for (to, size) in parts {
        out[to..to + size].copy_from_slice(&rom[from..from + size]);
        from += size;
    }
    out
}

/// Creates the board of `rom_set`.
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let region = |name: &str| rom_set.require_region(name);
    let fury = rom_set.desc.canonical_parent() == "mastfury";
    let sound = if fury {
        // Both sides go to one speaker at 0.05 of full scale; the chip is at a quarter of it here.
        let opm = Clocked::new(Ym2151::new(), 14_318_181 / 4, 64, CLOCK, 51).mono();
        Sound::Fm(Box::new(opm), BankedOki::new(region("oki")?, 0))
    } else {
        let (program, fuses) = pic_program(region("user1")?);
        let mut cpu = pic::Cpu::new(Variant::Pic16c55);
        cpu.set_wdt_enabled(fuses & 4 != 0);
        let parts = PicParts {
            program,
            oki: [
                BankedOki::new(region("oki1")?, 0x2_0000),
                BankedOki::new(region("oki2")?, 0x4_0000),
            ],
            command: 0,
            waiting: false,
            port_a: 0,
            to_oki: 0,
            control: 0,
            now: 0,
        };
        Sound::Pic(cpu, Box::new(parts))
    };
    let planes = [24, 8, 16, 0];
    let tiles = |rom: &[u8], size: usize| {
        // The left half of a row of 8 pixels pairs is in the second half of the ROM, and 32 bits on.
        let half = rom.len() / 2 * 8;
        let columns: Vec<usize> = (0..size)
            .map(|x| if size == 8 { x } else { (1 - x / 8 % 2) * half + x / 16 * 32 + x % 8 })
            .collect();
        let pitch = if size == 32 { 64 } else { 32 };
        let lines: Vec<usize> = (0..size).map(|y| y * pitch).collect();
        let step = size * pitch;
        let layout = Layout { planes: &planes, columns: &columns, lines: &lines, step };
        Tiles::new(rom, &layout, if size == 8 { half * 2 } else { half } / step)
    };
    let maps = region("gfx2")?;
    let sprites = sprite_rom(region("gfx1")?, if fury { 0x10_0000 } else { 0x8_0000 });
    let mut driver = DragonDriver {
        desc: rom_set.desc,
        cpu: Cpu::new(),
        sprites: tiles(&sprites, 16),
        tiles: [tiles(maps, 8), tiles(maps, 16), tiles(maps, 32)],
        board: Board {
            rom: rom_words(region("maincpu")?),
            ram: vec![0; 0x8000],
            palette: vec![0; 0x2000],
            colours: vec![[0, 0, 0, 255]; 0x2000],
            maps: vec![0; 0x6000],
            lines: vec![0; 0x2000],
            sprites: vec![0; 0x400],
            regs: [0; 17],
            order: 0,
            sound,
            clock: CLOCK,
            irqs: Irqs::default(),
            inputs: [0xFFFF; 3],
            switches: [0xFF; 2],
        },
        shown: vec![0; 0x400],
        clock: FrameClock::new(CLOCK, 6_000),
        canvas: Canvas::new(SIZE, (64, 16)),
        fb: Framebuffer::new(SIZE.0 as u32, SIZE.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
