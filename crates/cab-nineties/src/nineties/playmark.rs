//! Playmark's boards of Hard Times and World Beach Volley: a 68000 at 12 MHz, three maps, sprites of 16x16 tiles,
//! and a PIC16C57 that takes the 68000's commands and plays them on an MSM6295 whose upper half it banks.
//!
//! A port of MAME 0.289's `src/mame/playmark/playmark.cpp` and `playmark_v.cpp` (BSD-3-Clause, Nicola Salmoria,
//! Pierpaolo Prazzoli, Quench).

use cab_board::m68k::{self, Irqs};
use cab_gaelco::gaelco::common::{BankedOki, FrameClock, OKI_GAIN, merge, pal5, rom_words};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_eeprom::microwire16::Eeprom93c46;
use forge_m68000::Cpu;
use forge_pic16c5x::{self as pic, Variant};
use forge_state::{StateIo, Stateful};

use super::canvas::{Canvas, Cell, Layout, Map, Tiles};
use super::kit::{low_bits, rams};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "playmark";

const CLOCK: u64 = 12_000_000;
/// The PIC's instruction cycles a second: its 12 MHz over four.
const PIC_CLOCK: u64 = 3_000_000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    HardTimes,
    BeachVolley,
}

/// The PIC's side: the command latch and the MSM6295.
struct PicParts {
    program: Box<[u16; 0x800]>,
    oki: BankedOki,
    command: u8,
    waiting: bool,
    to_oki: u8,
    control: u8,
    /// Whether port C's two low bits choose the bank too.
    bank_c: bool,
    /// The banks of 128 KiB in the samples' ROM.
    banks: u8,
    now: u64,
}

impl PicParts {
    fn chip(&mut self) -> &mut BankedOki {
        self.oki.run_to(self.now, PIC_CLOCK);
        &mut self.oki
    }

    /// Banks of 128 KiB over the samples, the first fixed below.
    fn bank(&mut self, value: u8) {
        let banks = self.banks;
        self.chip().set_bank(value & (banks - 1));
    }
}

impl pic::Bus for PicParts {
    fn read_rom(&mut self, addr: u16) -> u16 {
        self.program[usize::from(addr & 0x7FF)]
    }

    fn write_port_a(&mut self, value: u8) {
        self.bank(value & 7);
    }

    fn read_port_b(&mut self) -> u8 {
        match self.control & 0x38 {
            0x30 => self.command,
            0x28 => self.chip().read() & 15,
            _ => 0,
        }
    }

    fn write_port_b(&mut self, value: u8) {
        self.to_oki = value;
    }

    fn read_port_c(&mut self) -> u8 {
        if std::mem::take(&mut self.waiting) { 0 } else { 0x40 }
    }

    fn write_port_c(&mut self, value: u8) {
        if self.bank_c {
            self.bank(value & 3);
        }
        self.control = value;
        if value & 0x38 == 0x18 {
            let byte = self.to_oki;
            self.chip().write(byte);
        }
    }
}

/// The board behind the 68000's bus.
struct Board {
    kind: Kind,
    rom: Vec<u16>,
    /// Hard Times' work RAM at 080000; World Beach Volley's at ff0000 is `high_ram`.
    ram: Vec<u16>,
    high_rom: Vec<u16>,
    high_ram: Vec<u16>,
    /// The maps from 100000 (Hard Times) or 500000.
    vram: Vec<u16>,
    sprites: Vec<u16>,
    palette: Vec<u16>,
    colours: Vec<[u8; 4]>,
    scroll: [u16; 7],
    pic: pic::Cpu,
    sound: Box<PicParts>,
    eeprom: Eeprom93c46,
    clock: u64,
    irqs: Irqs,
    ports: [u8; 7],
}

impl Board {
    fn colour(&self, w: u16) -> [u8; 4] {
        match self.kind {
            Kind::HardTimes => {
                let c = |top: u16, low: u16| pal5((w >> top & 15) << 1 | (w >> low & 1));
                [c(12, 3), c(8, 2), c(4, 1), 255]
            }
            Kind::BeachVolley => [pal5(w >> 11), pal5(w >> 6), pal5(w >> 1), 255],
        }
    }

    fn run_pic(&mut self, at: u64) {
        let until = (u128::from(at) * u128::from(PIC_CLOCK) / u128::from(self.clock)) as u64;
        while self.pic.cycles() < until {
            self.sound.now = self.pic.cycles();
            self.pic.step(&mut *self.sound);
        }
        self.sound.now = self.pic.cycles();
    }

    fn bases(&self) -> (u32, u32, u32, u32, u32) {
        // VRAM, scroll, sprites, palette, ports.
        match self.kind {
            Kind::HardTimes => (0x10_0000, 0x11_0000, 0x20_0000, 0x28_0000, 0x30_0000),
            Kind::BeachVolley => (0x50_0000, 0x51_0000, 0x44_0000, 0x78_0000, 0x71_0000),
        }
    }

    #[inline(never)]
    fn read_parts(&mut self, addr: u32, at: u64) -> u16 {
        let (vram, _, sprites, palette, ports) = self.bases();
        let word = |base: u32, len: usize| (addr.wrapping_sub(base) as usize >> 1).min(len);
        if (0xC_0000..0x10_0000).contains(&addr) && self.kind == Kind::HardTimes {
            return self.high_rom[(addr as usize - 0xC_0000) >> 1];
        }
        if addr >= 0xFF_0000 && self.kind == Kind::BeachVolley {
            return self.high_ram[(addr as usize >> 1) & 0x7FFF];
        }
        if addr.wrapping_sub(vram) < 0x1_0000 {
            let n = word(vram, 0x7FFF);
            // World Beach Volley has RAM for its three maps and the line scroll only.
            let mapped =
                self.kind == Kind::HardTimes || matches!(n >> 11, 0..=1 | 4..=5 | 8..=9 | 15);
            return if mapped { self.vram[n] } else { 0 };
        }
        if addr.wrapping_sub(sprites) < 0x1000 {
            return self.sprites[word(sprites, 0x7FF)];
        }
        // World Beach Volley's palette cannot be read.
        if addr.wrapping_sub(palette) < 0x1000 && self.kind == Kind::HardTimes {
            return self.palette[word(palette, 0x7FF)];
        }
        match addr.wrapping_sub(ports) {
            0x10 => {
                let mut v = self.ports[0];
                if self.kind == Kind::BeachVolley && self.eeprom.output_at(at) {
                    v |= 0x80;
                }
                u16::from(v)
            }
            0x12 => u16::from(self.ports[1]),
            0x14 => u16::from(self.ports[2]),
            0x18 => u16::from(self.ports[3]),
            0x1A => u16::from(self.ports[4]),
            0x1C => u16::from(self.ports[5]),
            _ => 0,
        }
    }

    #[inline(never)]
    fn write_parts(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let (vram, scroll, sprites, palette, ports) = self.bases();
        let low = val as u8;
        if addr >= 0xFF_0000 && self.kind == Kind::BeachVolley {
            merge(&mut self.high_ram[(addr as usize >> 1) & 0x7FFF], val, mask);
            return;
        }
        if addr.wrapping_sub(vram) < 0x1_0000 {
            let n = (addr.wrapping_sub(vram) as usize >> 1) & 0x7FFF;
            if self.kind == Kind::HardTimes || matches!(n >> 11, 0..=1 | 4..=5 | 8..=9 | 15) {
                merge(&mut self.vram[n], val, mask);
            }
            return;
        }
        if addr.wrapping_sub(scroll) < 0xE {
            merge(&mut self.scroll[addr.wrapping_sub(scroll) as usize >> 1], val, mask);
            return;
        }
        if addr.wrapping_sub(sprites) < 0x1000 {
            merge(&mut self.sprites[(addr.wrapping_sub(sprites) as usize >> 1) & 0x7FF], val, mask);
            return;
        }
        if addr.wrapping_sub(palette) < 0x1000 {
            let n = (addr.wrapping_sub(palette) as usize >> 1) & 0x7FF;
            if n < self.palette.len() {
                merge(&mut self.palette[n], val, mask);
                self.colours[n] = self.colour(self.palette[n]);
            }
            return;
        }
        match addr.wrapping_sub(ports) {
            0x16 if mask & 0xFF != 0 && self.kind == Kind::BeachVolley => {
                self.eeprom.wire_at(low & 0x20 != 0, low & 0x40 == 0, low & 0x80 != 0, at);
            }
            0x1E if mask & 0xFF != 0 => {
                self.run_pic(at);
                self.sound.command = low;
                self.sound.waiting = true;
            }
            _ => {}
        }
    }
}

super::kit::bus_68000!(self, Board, 0x08_0000, 0);

/// The board.
struct PlaymarkDriver {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    board: Board,
    /// Sprites, the two maps of 16x16 tiles, and the text.
    tiles: [Tiles; 4],
    size: (usize, usize),
    clock: FrameClock,
    canvas: Canvas,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl PlaymarkDriver {
    fn render(&mut self) {
        let b = &self.board;
        let s = b.scroll.map(i32::from);
        let wide = b.kind == Kind::BeachVolley;
        if !wide && b.scroll[6] & 1 == 0 {
            self.canvas.clear(0);
            self.canvas.show(&[[0, 0, 0, 255]], &mut self.fb);
            return;
        }
        // The back map is opaque, the front one is clear at pen 0 and marks 2, the back one 1.
        let colour_bits = if wide { 6 } else { 4 };
        if wide {
            let bg = Map { tiles: &self.tiles[1], size: (64, 32), clear: None, mark: 1 };
            self.canvas.map(
                &bg,
                |line| (s[4] + 6, s[5] + line),
                |column, row| {
                    let at = (row * 64 + column) * 2;
                    let (code, colour) = (b.vram[at], b.vram[at + 1]);
                    Cell {
                        code: usize::from(code & 0x7FFF),
                        pens: (colour >> 2) << colour_bits,
                        flip: (code & 0x8000 != 0, false),
                    }
                },
            );
            let fg = Map { tiles: &self.tiles[2], size: (64, 32), clear: Some(0), mark: 2 };
            let rows = b.scroll[3] & 0x800 != 0;
            let rowscroll = &b.vram[0x7800..];
            self.canvas.map(
                &fg,
                |line| {
                    let y = (s[3] & 0x3FF) + line;
                    let row = (y & 511) as usize;
                    let x = if !rows {
                        s[2] + 4
                    } else if (1..=256).contains(&row) {
                        i32::from(rowscroll[8 * (row - 1)])
                    } else {
                        0
                    };
                    (x, y)
                },
                |column, row| {
                    let at = 0x2000 + (row * 64 + column) * 2;
                    let (code, colour) = (b.vram[at], b.vram[at + 1]);
                    Cell {
                        code: usize::from(code & 0x7FFF),
                        pens: ((colour >> 2) + 8) << colour_bits,
                        flip: (code & 0x8000 != 0, false),
                    }
                },
            );
        } else {
            let bg = Map { tiles: &self.tiles[1], size: (32, 32), clear: None, mark: 1 };
            self.canvas.map(
                &bg,
                |line| (s[4] + 12, s[5] + line),
                |column, row| {
                    let tile = b.vram[row * 32 + column];
                    Cell {
                        code: usize::from(tile & 0x1FFF),
                        pens: (tile >> 13) << colour_bits,
                        flip: (false, false),
                    }
                },
            );
            let fg = Map { tiles: &self.tiles[2], size: (128, 32), clear: Some(0), mark: 2 };
            self.canvas.map(
                &fg,
                |line| (s[2] + 10, s[3] + line),
                |column, row| {
                    let tile = b.vram[0x2000 + (column / 32) * 1024 + row * 32 + column % 32];
                    Cell {
                        code: usize::from(tile & 0x1FFF),
                        pens: ((tile >> 13) + 8) << colour_bits,
                        flip: (false, false),
                    }
                },
            );
        }
        self.sprites();
        let b = &self.board;
        if wide {
            let tx = Map { tiles: &self.tiles[3], size: (64, 32), clear: Some(0), mark: 0 };
            self.canvas.map(
                &tx,
                |line| (s[0] + 2, s[1] + line),
                |column, row| {
                    let at = 0x4000 + (row * 64 + column) * 2;
                    Cell {
                        code: usize::from(b.vram[at]),
                        pens: 0x400 + (b.vram[at + 1] >> 2) * 64,
                        flip: (false, false),
                    }
                },
            );
        } else {
            let tx = Map { tiles: &self.tiles[3], size: (64, 64), clear: Some(0), mark: 0 };
            self.canvas.map(
                &tx,
                |line| (s[0] + 14, s[1] + line),
                |column, row| {
                    let tile = b.vram[0x4000 + row * 64 + column];
                    Cell {
                        code: usize::from(tile & 0xFFF),
                        pens: 0x100 + (tile >> 13) * 16,
                        flip: (false, false),
                    }
                },
            );
        }
        self.canvas.show(&b.colours, &mut self.fb);
    }

    /// The sprites from the end of their list to its start, each in front of the maps, or behind the front one.
    fn sprites(&mut self) {
        let b = &self.board;
        let s = &b.sprites;
        let wide = b.kind == Kind::BeachVolley;
        let (shift, base, step, offset) = if wide { (0, 0x600, 32, 0) } else { (2, 0x200, 16, -8) };
        let mut start = s.len() - 4;
        for offs in (4..s.len()).step_by(4) {
            if s[offs - 1] == 0x2000 {
                start = offs - 4;
                break;
            }
        }
        for offs in (4..=start).rev().step_by(4) {
            let word = s[offs - 1];
            let flip = word & 0x4000 != 0;
            let x = i32::from(s[offs + 1] & 0x1FF) - 23 + offset;
            let y = ((256 - 8 - 16 - i32::from(word)) & 0xFF) + offset;
            let code = usize::from(s[offs + 2] >> shift);
            let colour = (s[offs + 1] & 0x3E00) >> 9;
            let colour = if wide { colour / 2 } else { colour };
            let mut pri = s[offs + 1] >> 15;
            if pri == 0 && colour & 0xC == 0xC {
                pri = 2;
            }
            let hidden = [0xFFF0, 0xFFFC, 0][usize::from(pri)];
            let tile = Cell { code, pens: base + colour * step, flip: (flip, false) };
            self.canvas.sprite(&self.tiles[0], tile, (x, y), 0, Some(hidden));
        }
    }
}

impl ArcadeDriver for PlaymarkDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Playmark (MC68000 @ 12 MHz + PIC16C57 + MSM6295)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        const KEYS: [(u16, u16); 8] = [
            (ArcadePad::UP, 0x01),
            (ArcadePad::DOWN, 0x02),
            (ArcadePad::LEFT, 0x04),
            (ArcadePad::RIGHT, 0x08),
            (ArcadePad::BTN1, 0x10),
            (ArcadePad::BTN2, 0x20),
            (ArcadePad::BTN3, 0x40),
            (ArcadePad::START, 0x80),
        ];
        let b = &mut self.board;
        for (n, pad) in input.pads.iter().take(4).enumerate() {
            let port = [1, 2, 3, 4][n];
            if n < 2 || b.kind == Kind::BeachVolley {
                b.ports[port] = low_bits(*pad, &KEYS) as u8;
            }
        }
        let [p1, p2] = [input.pads[0], input.pads[1]];
        let test = input.service_active || p1.has(ArcadePad::TEST);
        match b.kind {
            Kind::HardTimes => {
                b.ports[0] = (low_bits(p1, &[(ArcadePad::COIN, 0x10)])
                    & low_bits(p2, &[(ArcadePad::COIN, 0x20)])) as u8;
                b.ports[5] = if test { b.ports[6] & 0x7F } else { b.ports[6] };
            }
            Kind::BeachVolley => {
                // Coins and the service coin are high when pressed; bit 5 is the test switch.
                let mut v = 0x20;
                for (pad, bit) in input.pads.iter().zip([1u8, 2, 4, 8]) {
                    if pad.has(ArcadePad::COIN) {
                        v |= bit;
                    }
                }
                if p1.has(ArcadePad::SERVICE) {
                    v |= 0x10;
                }
                if test {
                    v &= !0x20;
                }
                b.ports[0] = v;
            }
        }

        let (start, end) = self.clock.bounds(self.cpu.cycles());
        if let Some(start) = start {
            let level = if b.kind == Kind::HardTimes { 6 } else { 2 };
            b.irqs.raise_on(&mut self.cpu, level, FrameClock::irq_at(start));
        }
        crate::trace::run_m68k(&mut self.cpu, &mut self.board, end, |_| true);
        let b = &mut self.board;
        b.run_pic(end);
        self.mixer.begin_frame(self.clock.out_samples());
        let now = b.pic.cycles();
        b.sound.oki.run_to(now, PIC_CLOCK);
        b.sound.oki.mix(&mut self.mixer, OKI_GAIN);
        let _ = self.mixer.finish_frame(false);
        if render_video {
            self.render();
        }
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        for ram in [&mut b.ram, &mut b.high_ram, &mut b.vram, &mut b.sprites, &mut b.palette] {
            ram.fill(0);
        }
        b.colours.fill([0, 0, 0, 255]);
        b.scroll = [0; 7];
        b.irqs = Irqs::default();
        m68k::reset(&mut self.cpu, b);
        b.pic.power_on_reset();
        let p = &mut b.sound;
        (p.command, p.waiting, p.to_oki, p.control) = (0, false, 0, 0);
        p.oki.reset(b.pic.cycles(), PIC_CLOCK);
        p.oki.set_bank(1);
        self.clock.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.size.0 as u32, height: self.size.1 as u32, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.clock.set_speed(config.cpu_speed_percent);
        let b = &mut self.board;
        b.clock = self.clock.now();
        // Common coin slots at one coin a credit (free play with coinage 0); three lives, demo sounds off.
        b.ports[5] = if config.free_play { 0xE1 } else { 0xFF };
        b.ports[6] = b.ports[5];
        b.ports[4] = if b.kind == Kind::HardTimes { 0x7F } else { b.ports[4] };
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PLMK", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            if !rams(
                io,
                &mut [&mut b.ram, &mut b.high_ram, &mut b.vram, &mut b.sprites, &mut b.palette],
            ) {
                return;
            }
            b.scroll.state(io);
            b.pic.state(io);
            let p = &mut b.sound;
            p.oki.state(io);
            p.command.state(io);
            p.waiting.state(io);
            p.to_oki.state(io);
            p.control.state(io);
            b.eeprom.state(io);
            b.irqs.held.state(io);
            b.irqs.at.state(io);
            self.clock.state(io);
            if io.loading() {
                for n in 0..b.palette.len() {
                    b.colours[n] = b.colour(b.palette[n]);
                }
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        (self.board.kind == Kind::BeachVolley).then(|| &self.board.eeprom.data()[..])
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if self.board.kind == Kind::BeachVolley {
            self.board.eeprom.load(data);
        }
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(if self.board.kind == Kind::HardTimes {
            &self.board.ram
        } else {
            &self.board.high_ram
        })
    }
}

/// The program of the PIC: words of 12 bits, low byte first.
fn pic_program(rom: &[u8]) -> Box<[u16; 0x800]> {
    let mut program = Box::new([0u16; 0x800]);
    for (word, b) in program.iter_mut().zip(rom.as_chunks::<2>().0) {
        *word = u16::from_le_bytes(*b) & 0xFFF;
    }
    program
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
    let kind = if rom_set.desc.canonical_parent() == "wbeachvl" {
        Kind::BeachVolley
    } else {
        Kind::HardTimes
    };
    let gfx = region("tiles")?;
    let bits = gfx.len() * 8;
    let tiles = match kind {
        Kind::HardTimes => {
            let sprites = region("sprites")?;
            let planes = |len: usize| [len * 8 / 2 + 8, len * 8 / 2, 8, 0];
            let columns: [usize; 16] = std::array::from_fn(|x| x % 8 + x / 8 * 256);
            let lines: [usize; 16] = std::array::from_fn(|y| y * 16);
            let sprite_planes = planes(sprites.len());
            let full =
                Layout { planes: &sprite_planes, columns: &columns, lines: &lines, step: 512 };
            let tile_planes = planes(gfx.len());
            let tile = Layout { planes: &tile_planes, columns: &columns, lines: &lines, step: 512 };
            let text = Layout {
                planes: &tile_planes,
                columns: &columns[..8],
                lines: &lines[..8],
                step: 128,
            };
            let quarter = gfx.len() / 4 / 64;
            [
                Tiles::new(sprites, &full, sprites.len() / 2 / 64),
                Tiles::new(gfx, &tile, quarter),
                Tiles::new(&gfx[0x8_0000..], &tile, quarter),
                Tiles::new(&gfx[0xF_C000..], &text, 0x400),
            ]
        }
        Kind::BeachVolley => {
            let sixth = bits / 6;
            let six: [usize; 6] = std::array::from_fn(|n| (5 - n) * sixth);
            let columns: [usize; 16] = std::array::from_fn(|x| x % 8 + x / 8 * 128);
            let lines: [usize; 16] = std::array::from_fn(|y| y * 8);
            let sprite = Layout { planes: &six[1..], columns: &columns, lines: &lines, step: 256 };
            let tile = Layout { planes: &six, columns: &columns, lines: &lines, step: 256 };
            let text =
                Layout { planes: &six, columns: &columns[..8], lines: &lines[..8], step: 64 };
            let count = gfx.len() / 6 / 32;
            [
                Tiles::new(gfx, &sprite, count),
                Tiles::new(gfx, &tile, count),
                Tiles::new(gfx, &tile, count),
                Tiles::new(gfx, &text, gfx.len() / 6 / 8),
            ]
        }
    };
    let main = rom_words(region("maincpu")?);
    let (rom, high_rom) = match kind {
        Kind::HardTimes => (main[..0x4_0000].to_vec(), main[0x6_0000..0x8_0000].to_vec()),
        Kind::BeachVolley => (main, Vec::new()),
    };
    let mut pic = pic::Cpu::new(Variant::Pic16c57);
    pic.set_wdt_enabled(false);
    let size = if kind == Kind::HardTimes { (320, 224) } else { (320, 240) };
    let samples = region("oki")?;
    let mut driver = PlaymarkDriver {
        desc: rom_set.desc,
        cpu: Cpu::new(),
        tiles,
        size,
        board: Board {
            kind,
            rom,
            ram: vec![0; if kind == Kind::HardTimes { 0x2_0000 } else { 0 }],
            high_rom,
            high_ram: vec![0; if kind == Kind::BeachVolley { 0x8000 } else { 0 }],
            vram: vec![0; 0x8000],
            sprites: vec![0; 0x800],
            palette: vec![0; if kind == Kind::HardTimes { 0x400 } else { 0x800 }],
            colours: vec![[0, 0, 0, 255]; 0x800],
            scroll: [0; 7],
            pic,
            sound: Box::new(PicParts {
                program: pic_program(region("audiopic")?),
                oki: BankedOki::new(samples, 0x2_0000),
                command: 0,
                waiting: false,
                to_oki: 0,
                control: 0,
                bank_c: kind == Kind::HardTimes,
                banks: (samples.len() / 0x2_0000).max(1) as u8,
                now: 0,
            }),
            eeprom: Eeprom93c46::new(),
            clock: CLOCK,
            irqs: Irqs::default(),
            ports: [0xFF; 7],
        },
        clock: FrameClock::new(CLOCK, 5_800),
        canvas: Canvas::new(size, (0, 16)),
        fb: Framebuffer::new(size.0 as u32, size.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    // World Beach Volley's EEPROM comes zeroed, and the program waits for it to be busy after a write: a
    // millisecond of the 68000's cycles a word.
    driver.board.eeprom.load(&[0; 128]);
    driver.board.eeprom.set_write_time(CLOCK / 1000);
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
