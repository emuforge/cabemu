//! Sun Electronics' board for Shanghai III, Hebereke no Popoon and Blocken: a 68000 and a GA9201 blitter that
//! draws 16x16 tiles, zoomed or from a map in RAM, into a picture that it never clears.
//!
//! A port of MAME 0.289's `src/mame/sunelectronics/shangha3.cpp` (BSD-3-Clause, Nicola Salmoria).

use cab_board::m68k::{self, Irqs};
use cab_gaelco::gaelco::common::{BankedOki, Dips, merge, pal5, rom_words};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_ym2612::Ym2612;

use super::canvas::{Layout, Tiles};
use super::kit::{Clocked, Frames, low_bits, rams};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "shangha3";

/// The 68000's clock, and its cycles a frame of 512 by 263 pixels at 8 MHz.
const CLOCK: u64 = 16_000_000;
const FRAME: u64 = 512 * 263 * 2;
/// The blitter's picture, and the part of it that the screen shows.
const WIDE: usize = 512;
const HIGH: usize = 263;
const SIZE: (usize, usize) = (384, 224);
const TOP: usize = 16;
/// The lines of vertical blank at the start of a frame: from line 240 to line 16.
const BLANK: u64 = 263 - 240 + 16;
/// The OKI's clock in Hz.
const OKI: u64 = 1_056_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Shanghai,
    Popoon,
    Blocken,
}

/// The Z80's side of the YM3438 games.
struct SoundParts {
    rom: Vec<u8>,
    ram: Box<[u8; 0x800]>,
    opn: Clocked<Ym2612>,
    oki: BankedOki,
    command: u8,
    waiting: bool,
    /// The level of the YM3438's line to the NMI.
    nmi: bool,
}

impl forge_z80::Bus for SoundParts {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if address >= 0xF800 {
            self.ram[usize::from(address & 0x7FF)]
        } else {
            self.rom[usize::from(address)]
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if address >= 0xF800 {
            self.ram[usize::from(address & 0x7FF)] = value;
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match port & 0xFF {
            p @ 0..=3 => self.opn.read(p as u8, at),
            0x80 => {
                self.oki.run_to(at, SOUND_CLOCK);
                self.oki.read()
            }
            0xC0 => {
                self.waiting = false;
                self.command
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port & 0xFF {
            p @ 0..=3 => self.opn.write(p as u8, value, at),
            0x80 => {
                self.oki.run_to(at, SOUND_CLOCK);
                self.oki.write(value);
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.waiting
    }

    fn nmi(&mut self, at: u64) -> bool {
        let level = self.opn.irq(at);
        let rose = level && !self.nmi;
        self.nmi = level;
        rose
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.nmi { at } else { self.opn.next_irq(at) }
    }
}

/// The Z80's clock in Hz.
const SOUND_CLOCK: u64 = 6_000_000;

/// What makes the sound.
enum Sound {
    /// Shanghai III's YM2149, whose register is addressed, and an MSM6295, both on the 68000's bus.
    Main {
        psg: Box<Ym2149>,
        register: u8,
        made: u64,
        out: Vec<i16>,
        oki: Box<BankedOki>,
    },
    Z80(Box<forge_z80::Cpu>, Box<SoundParts>),
}

/// Clocks at 1.5 MHz of a sample of the YM2149.
const PSG_BIN: u64 = 32;

impl Sound {
    /// Runs up to the 68000's cycle `at` at the stock clock.
    fn run_to(&mut self, at: u64) {
        match self {
            Self::Main { psg, made, out, .. } => {
                let until = at * 3 / 32;
                while *made + PSG_BIN <= until {
                    out.push((psg.output() * 2_500.0) as i16);
                    psg.clock_many(PSG_BIN as u32);
                    *made += PSG_BIN;
                }
            }
            Self::Z80(cpu, parts) => {
                let until = at * SOUND_CLOCK / CLOCK;
                if cpu.cycles() < until {
                    crate::trace::run_z80_as("audiocpu", cpu, &mut **parts, until);
                }
            }
        }
    }
}

/// The board behind the 68000's bus.
struct Board {
    kind: Kind,
    rom: Vec<u16>,
    /// The blitter's lists and maps, and the program's work RAM.
    ram: Vec<u16>,
    palette: Vec<u16>,
    /// The colours, then the same in shadow.
    colours: Vec<[u8; 4]>,
    /// Where the list begins, in 16-word steps.
    list: u16,
    flip: bool,
    /// Pens of the blitter's picture.
    picture: Vec<u16>,
    tiles: Tiles,
    /// The blitter's ROM as words, which the program of the later games reads.
    graphics: Vec<u16>,
    sound: Sound,
    clock: u64,
    irqs: Irqs,
    /// Shanghai III's protection: how many times it was read.
    asked: u32,
    /// The cycle at which the frame began, and its end.
    frame: (u64, u64),
    ports: [u16; 3],
    switches: [u8; 2],
}

impl Board {
    fn stock(&self, at: u64) -> u64 {
        if self.clock == CLOCK {
            at
        } else {
            (u128::from(at) * u128::from(CLOCK) / u128::from(self.clock)) as u64
        }
    }

    /// Whether the screen is in vertical blank at `at`.
    fn blank(&self, at: u64) -> bool {
        let (start, end) = self.frame;
        at < start + (end - start) * BLANK / HIGH as u64
    }

    fn palette_base(&self) -> u32 {
        if self.kind == Kind::Blocken { 0x20_0000 } else { 0x10_0000 }
    }

    fn ports_base(&self) -> u32 {
        if self.kind == Kind::Blocken { 0x10_0000 } else { 0x20_0000 }
    }

    #[inline(never)]
    fn read_parts(&mut self, addr: u32, at: u64) -> u16 {
        let word = addr as usize >> 1;
        if addr.wrapping_sub(self.palette_base()) < 0x1000 {
            return self.palette[word & 0x7FF];
        }
        if (0x80_0000..0xB8_0000).contains(&addr) && self.kind != Kind::Shanghai {
            return self.tiles_word(addr - 0x80_0000);
        }
        let port = addr.wrapping_sub(self.ports_base());
        match port {
            // A bit or two that are low in vertical blank.
            0 if self.kind != Kind::Shanghai && self.blank(at) => self.ports[0] & !0x8080,
            0 => self.ports[0],
            2 if self.kind == Kind::Shanghai && self.blank(at) => self.ports[1] & !0x80,
            2 => self.ports[1],
            4 => self.ports[2],
            0x1E if self.kind == Kind::Shanghai => {
                let at = self.stock(at);
                self.sound.run_to(at);
                match &self.sound {
                    Sound::Main { psg, register, .. } => match register {
                        14 => u16::from(self.switches[0]),
                        15 => u16::from(self.switches[1]),
                        &r => u16::from(psg.read(r)),
                    },
                    Sound::Z80(..) => 0xFF,
                }
            }
            0x4E if self.kind == Kind::Shanghai => {
                const ANSWERS: [u16; 9] = [0, 1, 3, 7, 15, 14, 12, 8, 0];
                self.asked = self.asked.wrapping_add(1);
                ANSWERS[(self.asked - 1) as usize % 9]
            }
            0x6E if self.kind == Kind::Shanghai => {
                let at = self.stock(at);
                match &mut self.sound {
                    Sound::Main { oki, .. } => {
                        oki.run_to(at, CLOCK);
                        0xFF00 | u16::from(oki.read())
                    }
                    Sound::Z80(..) => 0xFFFF,
                }
            }
            _ => 0xFFFF,
        }
    }

    /// The program reads the blitter's ROM too.
    fn tiles_word(&self, at: u32) -> u16 {
        self.graphics.get(at as usize >> 1).copied().unwrap_or(0xFFFF)
    }

    #[inline(never)]
    fn write_parts(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let word = addr as usize >> 1;
        let low = val as u8;
        if addr.wrapping_sub(self.palette_base()) < 0x1000 {
            let place = word & 0x7FF;
            merge(&mut self.palette[place], val, mask);
            let c = colour(self.palette[place]);
            self.colours[place] = c;
            self.colours[place + 0x800] = c.map(|v| (u16::from(v) * 3 / 5) as u8);
            return;
        }
        match addr {
            0x34_0000 if mask & 0xFF != 0 => self.flip = low & 0x80 != 0,
            0x36_0000 => merge(&mut self.list, val, mask),
            _ => {}
        }
        let port = addr.wrapping_sub(self.ports_base());
        let at_stock = self.stock(at);
        match (port, self.kind) {
            (8, _) => self.blit(),
            (0xA, _) => self.irqs.clear(4),
            (0xC, Kind::Popoon | Kind::Blocken) if mask & 0xFF != 0 => {
                // Bits 3 (Popoon) and 5 to 4 (Blocken) choose the samples' bank.
                self.sound.run_to(at_stock);
                if let Sound::Z80(_, parts) = &mut self.sound {
                    let bank = match self.kind {
                        Kind::Popoon => low >> 3 & 1,
                        _ => low >> 4 & 3,
                    };
                    parts.oki.set_bank(bank);
                }
            }
            (0xE, Kind::Popoon | Kind::Blocken) if mask & 0xFF != 0 => {
                self.sound.run_to(at_stock);
                if let Sound::Z80(_, parts) = &mut self.sound {
                    parts.command = low;
                    parts.waiting = true;
                }
            }
            (0x2E | 0x3E, Kind::Shanghai) if mask & 0xFF != 0 => {
                self.sound.run_to(at_stock);
                if let Sound::Main { psg, register, .. } = &mut self.sound {
                    if port == 0x3E {
                        *register = low;
                    } else if *register < 14 {
                        psg.write(*register, low);
                    }
                }
            }
            (0x6E, Kind::Shanghai) if mask & 0xFF != 0 => {
                if let Sound::Main { oki, .. } = &mut self.sound {
                    oki.run_to(at_stock, CLOCK);
                    oki.write(low);
                }
            }
            _ => {}
        }
    }

    /// Draws the list, from where it begins to the end of the RAM.
    fn blit(&mut self) {
        let shadows = self.kind == Kind::Shanghai;
        let mut place = usize::from(self.list) << 3;
        while place + 16 <= self.ram.len() {
            let e: [u16; 16] = self.ram[place..place + 16].try_into().unwrap_or([0; 16]);
            place += 16;
            let mut code = usize::from(e[1]);
            let colour = e[5] & 0x7F;
            let mut flip = (e[4] & 1 != 0, e[4] & 2 != 0);
            let wrap = |v: u16, at: i32| {
                let v = i32::from(v >> 4 & 0x1FF);
                if v >= at { v - 0x200 } else { v }
            };
            let (mut x, mut y) = (wrap(e[2], 0x180), wrap(e[3], 0x100));
            let (wide, high) = (i32::from(e[6]), i32::from(e[7]));
            let (zoom_x, zoom_y) = (i32::from(e[10]), i32::from(e[13]));
            if self.flip {
                (x, y) = (383 - x - wide, 255 - y - high);
                flip = (!flip.0, !flip.1);
            }
            if wide | high == 0 || wide >= 512 || high >= 256 || zoom_x >= 0x1F0 || zoom_y >= 0x1F0
            {
                continue;
            }
            let clip = (
                x.max(0),
                (x + wide).min(WIDE as i32 - 1),
                y.max(0),
                (y + high).min(HIGH as i32 - 1),
            );
            if e[4] & 8 != 0 {
                // A map of tiles at 0, which the entry looks at from a corner.
                let small = e[4] & 4 != 0;
                let (mut from_x, mut from_y) = (i32::from(e[8] / 16), i32::from(e[9] / 16));
                let (fine_x, fine_y) = (from_x & 15, from_y & 15);
                let (mut across, mut down) = ((wide + 15) / 16 + 1, (high + 15) / 16 + 1);
                let step = if small { 8 } else { 16 };
                if small {
                    (across, down, from_x, from_y) = (across * 2, down * 2, from_x / 8, from_y / 8);
                } else {
                    (from_x, from_y) = (from_x / 16, from_y / 16);
                }
                for row in 0..down {
                    for column in 0..across {
                        let (c, r) = ((column + from_x) as usize, (row + from_y) as usize);
                        let cell = if small {
                            (r & 0x1F) | (c & 0xFF) << 5
                        } else {
                            (r & 0x0F) | (c & 0xFF) << 4 | (r & 0x10) << 8
                        };
                        let tile = usize::from(self.ram[cell]);
                        let mut dx = step * column * (0x200 - zoom_x) / 0x100 - fine_x;
                        let mut dy = step * row * (0x200 - zoom_y) / 0x100 - fine_y;
                        dx = if flip.0 { x + wide - 15 - dx } else { x + dx };
                        dy = if flip.1 { y + high - 15 - dy } else { y + dy };
                        let pens = ((tile >> 12) as u16 | colour & 0x70) << 4;
                        let code = tile & 0xFFF | code & 0xF000;
                        self.tile(code, pens, flip, (dx, dy), 0x1_0000, clip, false);
                    }
                }
            } else if zoom_x <= 1 && zoom_y <= 1 {
                // Each pixel of the tile 256 times as large: one of its corners fills the rectangle.
                self.tile(code, colour << 4, flip, (x, y), 0x100_0000, clip, shadows);
            } else {
                let scale = ((0x200 - zoom_x) * 0x100, (0x200 - zoom_y) * 0x100);
                for n in 0..(wide + 15) / 16 {
                    let at = (x + 16 * n, y);
                    self.tile_zoomed(code, colour << 4, flip, at, scale, clip, shadows);
                    code = if code & 15 == 15 { (code + 0x100) & 0xFFF0 } else { code + 1 };
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn tile(
        &mut self,
        code: usize,
        pens: u16,
        flip: (bool, bool),
        at: (i32, i32),
        scale: i32,
        clip: (i32, i32, i32, i32),
        shadows: bool,
    ) {
        self.tile_zoomed(code, pens, flip, at, (scale, scale), clip, shadows);
    }

    /// Draws tile `code` at `at`, `scale` 16.16 times as large, within `clip`: pen 15 is clear and pen 14 a
    /// shadow when `shadows`. A tile steps through its pixels as MAME's `drawgfxzoom` does.
    #[allow(clippy::too_many_arguments)]
    fn tile_zoomed(
        &mut self,
        code: usize,
        pens: u16,
        flip: (bool, bool),
        at: (i32, i32),
        scale: (i32, i32),
        clip: (i32, i32, i32, i32),
        shadows: bool,
    ) {
        let width = ((i64::from(scale.0) * 16 + 0x8000) >> 16) as i32;
        let height = ((i64::from(scale.1) * 16 + 0x8000) >> 16) as i32;
        if width <= 0 || height <= 0 {
            return;
        }
        let (step_x, step_y) = ((16 << 16) / width, (16 << 16) / height);
        let (left, right) = (at.0.max(clip.0), (at.0 + width - 1).min(clip.1));
        let (top, bottom) = (at.1.max(clip.2), (at.1 + height - 1).min(clip.3));
        for y in top..=bottom {
            let v = y - at.1;
            let v = if flip.1 { height - 1 - v } else { v };
            let row =
                self.tiles.line(code, ((i64::from(v) * i64::from(step_y)) >> 16) as usize & 15);
            let line = y as usize * WIDE;
            for x in left..=right {
                let u = x - at.0;
                let u = if flip.0 { width - 1 - u } else { u };
                let pen = row[((i64::from(u) * i64::from(step_x)) >> 16) as usize & 15];
                let to = &mut self.picture[line + x as usize];
                match pen {
                    15 => {}
                    14 if shadows => *to = if *to < 0x80 { *to + 0x80 } else { *to | 0x800 },
                    _ => *to = pens + u16::from(pen),
                }
            }
        }
    }
}

/// Five bits each of red, green and blue from the top down.
const fn colour(w: u16) -> [u8; 4] {
    [pal5(w >> 11), pal5(w >> 6), pal5(w >> 1), 255]
}

super::kit::bus_68000!(self, Board, 0x30_0000, 1 << 4);

/// The board.
struct SunDriver {
    desc: &'static RomSetDesc,
    dips: Dips,
    cpu: Cpu,
    board: Board,
    clock: Frames,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl ArcadeDriver for SunDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.board.kind {
            Kind::Shanghai => "Sun Electronics (MC68000 @ 16 MHz + GA9201 + YM2149 + MSM6295)",
            _ => "Sun Electronics (MC68000 @ 16 MHz + GA9201 + Z80 + YM3438 + MSM6295)",
        }
        .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        const KEYS: [(u16, u16); 7] = [
            (ArcadePad::RIGHT, 0x01),
            (ArcadePad::LEFT, 0x02),
            (ArcadePad::DOWN, 0x04),
            (ArcadePad::UP, 0x08),
            (ArcadePad::BTN1, 0x10),
            (ArcadePad::BTN2, 0x20),
            (ArcadePad::BTN3, 0x40),
        ];
        let b = &mut self.board;
        let [p1, p2] = [input.pads[0], input.pads[1]];
        b.ports[0] = low_bits(p1, &KEYS) & 0xFF | low_bits(p2, &KEYS) << 8;
        b.ports[1] =
            low_bits(p1, &[(ArcadePad::COIN, 1), (ArcadePad::SERVICE, 4), (ArcadePad::START, 8)])
                & low_bits(p2, &[(ArcadePad::COIN, 2), (ArcadePad::START, 0x10)]);
        let test = input.service_active || p1.has(ArcadePad::TEST);
        let switches = b.ports[2];
        if test {
            match b.kind {
                Kind::Blocken => b.ports[2] &= !1,
                _ => b.ports[1] &= !0x20,
            }
        }

        // A frame starts at vertical blank.
        let (start, end) = self.clock.bounds(self.cpu.cycles());
        b.frame = (start.unwrap_or(0), end);
        if let Some(start) = start {
            b.irqs.raise_on(&mut self.cpu, 4, start.saturating_sub(1));
        }
        crate::trace::run_m68k(&mut self.cpu, &mut self.board, end, |_| true);

        let b = &mut self.board;
        b.ports[2] = switches;
        let now = b.stock(end);
        b.sound.run_to(now);
        self.mixer.begin_frame(self.clock.out_samples());
        match &mut b.sound {
            Sound::Main { out, oki, .. } => {
                // The YM2149 at 0.3 of full scale.
                self.mixer.mix_resampled_mono(out, 77);
                out.clear();
                oki.run_to(now, CLOCK);
                oki.mix(&mut self.mixer, 1024);
            }
            Sound::Z80(cpu, parts) => {
                let at = cpu.cycles();
                parts.opn.mix(&mut self.mixer, at);
                parts.oki.run_to(at, SOUND_CLOCK);
                parts.oki.mix(&mut self.mixer, 1024);
            }
        }
        let _ = self.mixer.finish_frame(false);
        if render_video {
            let lines = b.picture.as_chunks::<WIDE>().0.iter().skip(TOP).take(SIZE.1);
            let rows = self.fb.rgba_mut().as_chunks_mut::<4>().0.as_chunks_mut::<{ SIZE.0 }>().0;
            for (to, line) in rows.iter_mut().zip(lines) {
                for (to, &pen) in to.iter_mut().zip(line) {
                    *to = b.colours[usize::from(pen) & 0xFFF];
                }
            }
        }
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        for ram in [&mut b.ram, &mut b.palette, &mut b.picture] {
            ram.fill(0);
        }
        b.colours.fill([0, 0, 0, 255]);
        (b.list, b.flip, b.asked) = (0, false, 0);
        b.irqs = Irqs::default();
        m68k::reset(&mut self.cpu, b);
        let now = b.stock(self.cpu.cycles());
        match &mut b.sound {
            Sound::Main { psg, register, made, out, oki } => {
                **psg = Ym2149::new();
                *register = 0;
                *made = now * 3 / 32;
                out.clear();
                oki.reset(now, CLOCK);
            }
            Sound::Z80(cpu, p) => {
                let at = cpu.cycles();
                **cpu = cab_board::z80::power_on();
                cpu.reset();
                cpu.set_cycles(at);
                p.ram.fill(0);
                (p.command, p.waiting, p.nmi) = (0, false, false);
                p.opn.reset(at);
                p.oki.reset(at, SOUND_CLOCK);
            }
        }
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
        let b = &mut self.board;
        b.clock = self.clock.clock();
        b.switches = self.dips.apply(config);
        b.ports[2] = u16::from_be_bytes([b.switches[1], b.switches[0]]);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SUN3", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            if !rams(io, &mut [&mut b.ram, &mut b.palette, &mut b.picture]) {
                return;
            }
            b.list.state(io);
            b.flip.state(io);
            b.asked.state(io);
            match &mut b.sound {
                Sound::Main { psg, register, made, oki, .. } => {
                    psg.state(io);
                    register.state(io);
                    made.state(io);
                    oki.state(io);
                }
                Sound::Z80(cpu, p) => {
                    cpu.state(io);
                    io.bytes(&mut p.ram[..]);
                    p.opn.state(io);
                    p.oki.state(io);
                    p.command.state(io);
                    p.waiting.state(io);
                    p.nmi.state(io);
                }
            }
            b.irqs.held.state(io);
            b.irqs.at.state(io);
            self.clock.state(io);
            if io.loading() {
                for (n, &word) in b.palette.iter().enumerate() {
                    let c = colour(word);
                    b.colours[n] = c;
                    b.colours[n + 0x800] = c.map(|v| (u16::from(v) * 3 / 5) as u8);
                }
            }
        });
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.ram)
    }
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
    let kind = match rom_set.desc.canonical_parent() {
        "heberpop" => Kind::Popoon,
        "blocken" => Kind::Blocken,
        _ => Kind::Shanghai,
    };
    let graphics = region("blitter")?;
    let columns: [usize; 16] = std::array::from_fn(|x| (x ^ 1) * 4);
    let lines: [usize; 16] = std::array::from_fn(|y| y * 64);
    let layout = Layout { planes: &[0, 1, 2, 3], columns: &columns, lines: &lines, step: 1024 };
    let tiles = Tiles::new(graphics, &layout, graphics.len() / 128);
    let samples = region("oki")?;
    let sound = if kind == Kind::Shanghai {
        let oki = Box::new(BankedOki::new(samples, 0).at(OKI));
        Sound::Main { psg: Box::new(Ym2149::new()), register: 0, made: 0, out: Vec::new(), oki }
    } else {
        let mut rom = region("audiocpu")?.to_vec();
        rom.resize(0x1_0000, 0xFF);
        let window = if kind == Kind::Popoon { 0x4_0000 } else { 0x2_0000 };
        let parts = SoundParts {
            rom,
            ram: Box::new([0; 0x800]),
            // Both sides to one speaker at 0.4 of full scale.
            opn: Clocked::new(Ym2612::new_ym3438(), 8_000_000, 144, SOUND_CLOCK, 102).mono(),
            oki: BankedOki::new(samples, window).at(OKI),
            command: 0,
            waiting: false,
            nmi: false,
        };
        Sound::Z80(Box::new(cab_board::z80::power_on()), Box::new(parts))
    };
    let dips = match kind {
        // Demo sounds; normal difficulty.
        Kind::Shanghai => {
            Dips { idle: [0xFF, 0xBF], free: [0, 0], difficulty: (1, 3, [2, 3, 1, 0]) }
        }
        Kind::Popoon => Dips { idle: [0xFF, 0xFF], free: [0, 0], difficulty: (0, 3, [2, 3, 1, 0]) },
        Kind::Blocken => {
            Dips { idle: [0xBF, 0xFF], free: [0, 0], difficulty: (0, 6, [4, 6, 2, 0]) }
        }
    };
    let mut driver = SunDriver {
        desc: rom_set.desc,
        dips,
        cpu: Cpu::new(),
        board: Board {
            kind,
            rom: rom_words(region("maincpu")?),
            ram: vec![0; 0x8000],
            palette: vec![0; 0x800],
            colours: vec![[0, 0, 0, 255]; 0x1000],
            list: 0,
            flip: false,
            picture: vec![0; WIDE * HIGH],
            tiles,
            graphics: rom_words(graphics),
            sound,
            clock: CLOCK,
            irqs: Irqs::default(),
            asked: 0,
            frame: (0, FRAME),
            ports: [0xFFFF; 3],
            switches: [0xFF; 2],
        },
        clock: Frames::new(CLOCK, FRAME),
        fb: Framebuffer::new(SIZE.0 as u32, SIZE.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
