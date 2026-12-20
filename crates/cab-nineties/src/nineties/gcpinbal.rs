//! Excellent System's ES-9209B board, of Grand Cross and Power Flipper: a 68000 at 16 MHz, two maps of 16x16 tiles
//! and one of 8x8, the Excellent sprite chip, an MSM6295, and an ES8712 that plays music from its ROM through an
//! MSM6585. A 93C46 keeps the settings.
//!
//! A port of MAME 0.289's `src/mame/excellent/gcpinbal.cpp` (BSD-3-Clause, David Graves, R. Belmont, David
//! Haywood) and `src/devices/sound/es8712.cpp` (BSD-3-Clause, Quench, David Graves, R. Belmont).

use cab_board::m68k::{self, Irqs};
use cab_gaelco::gaelco::common::{BankedOki, FrameClock, merge, pal5, rom_words};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM5205, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_eeprom::microwire16::Eeprom93c46;
use forge_m68000::Cpu;
use forge_msm5205::{ChipVariant, Msm5205};
use forge_state::{StateIo, Stateful};

use super::canvas::{Canvas, Cell, Layout, Map, Tiles};
use super::excellent_spr::Sprites;
use super::kit::{low_bits, rams};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "gcpinbal";

const CLOCK: u64 = 16_000_000;
const LINES: u64 = 256;
/// Where a frame starts: vertical blank.
const BLANK: u64 = 240;
const SIZE: (usize, usize) = (320, 224);
const TOP: usize = 16;

/// The ES8712: a counter that gives the MSM6585 the nibbles of a sample, and raises interrupt 3 when it ends.
struct Es8712 {
    msm: Msm5205,
    rom: Vec<u8>,
    start: u32,
    end: u32,
    at: u32,
    low_nibble: bool,
    playing: bool,
    /// The second MiB of the ROM.
    bank: bool,
    ended: bool,
    /// Samples made since power on, at 16 kHz.
    made: u64,
    out: Vec<i16>,
}

/// The bytes that the ES8712 can count.
const ES_BYTES: u32 = 0x10_0000;

impl Es8712 {
    fn new(rom: &[u8]) -> Self {
        let mut msm = Msm5205::with_variant(ChipVariant::Msm6585);
        msm.set_s1_s2(true, false);
        msm.set_reset(true);
        Self {
            msm,
            rom: rom.to_vec(),
            start: 0,
            end: 0,
            at: 0,
            low_nibble: false,
            playing: false,
            bank: false,
            ended: false,
            made: 0,
            out: Vec::new(),
        }
    }

    /// Makes the samples up to the 68000's cycle `at` on a clock of `clock`: one each 40 cycles of 640 kHz.
    fn run_to(&mut self, at: u64, clock: u64) {
        let to = (u128::from(at) * 16_000 / u128::from(clock)) as u64;
        while self.made < to {
            self.made += 1;
            if self.playing && (self.at >= ES_BYTES || self.at > self.end) {
                self.playing = false;
                self.low_nibble = false;
                self.msm.set_reset(true);
                self.ended = true;
            }
            if !self.playing {
                self.out.push(0);
                continue;
            }
            let place = self.at as usize + if self.bank { ES_BYTES as usize } else { 0 };
            let b = self.rom.get(place).copied().unwrap_or(0);
            self.msm.write_data(if self.low_nibble { b & 15 } else { b >> 4 });
            self.at += u32::from(self.low_nibble);
            self.low_nibble = !self.low_nibble;
            self.out.push(self.msm.step_vck());
        }
    }

    fn write(&mut self, reg: u32, val: u8) {
        match reg {
            0..=5 => {
                let shift = reg % 3 * 8;
                let w = if reg < 3 { &mut self.start } else { &mut self.end };
                *w = (*w & !(0xFF << shift) | u32::from(val) << shift) & (ES_BYTES - 1);
            }
            6 if self.start < self.end => {
                if !self.playing {
                    self.playing = true;
                    self.msm.set_reset(false);
                    self.ended = false;
                    self.at = self.start;
                }
            }
            6 if self.playing => {
                self.playing = false;
                self.ended = true;
            }
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.playing = false;
        self.msm.set_reset(true);
        self.ended = false;
    }
}

impl Stateful for Es8712 {
    fn state(&mut self, io: &mut StateIo) {
        self.msm.state(io);
        for v in [&mut self.start, &mut self.end, &mut self.at] {
            v.state(io);
        }
        for v in [&mut self.low_nibble, &mut self.playing, &mut self.bank, &mut self.ended] {
            v.state(io);
        }
        self.made.state(io);
    }
}

/// The board behind the 68000's bus.
struct Board {
    rom: Vec<u16>,
    ram: Vec<u16>,
    maps: Vec<u16>,
    palette: Vec<u16>,
    colours: Vec<[u8; 4]>,
    sprites: Sprites,
    /// The registers at d80010 and d80060.
    io: [u16; 16],
    pri: [u16; 12],
    /// Banks of the two maps' tiles.
    sets: [usize; 2],
    oki: BankedOki,
    es: Es8712,
    eeprom: Eeprom93c46,
    clock: u64,
    irqs: Irqs,
    ports: [u16; 3],
}

impl Board {
    #[inline(never)]
    fn read_parts(&mut self, addr: u32, at: u64) -> u16 {
        match addr {
            0xC0_0000..=0xC0_3FFF => self.maps[(addr as usize >> 1) & 0x1FFF],
            0xC8_0000..=0xC8_1FFF => {
                0xFF00 | u16::from(self.sprites.ram[(addr as usize >> 1) & 0xFFF])
            }
            0xD0_0000..=0xD0_0FFF => self.palette[(addr as usize >> 1) & 0x7FF],
            0xD8_0010..=0xD8_002F => self.io[(addr as usize - 0xD8_0010) >> 1],
            0xD8_0060..=0xD8_0077 => self.pri[(addr as usize - 0xD8_0060) >> 1],
            0xD8_0080 => self.ports[0],
            0xD8_0084 => self.ports[1],
            0xD8_0086 => self.ports[2] & !0x20 | u16::from(self.eeprom.output()) << 5,
            0xD8_00A0 | 0xD8_00A2 => {
                self.oki.run_to(at, self.clock);
                u16::from(self.oki.read()) << 8 | 0xFF
            }
            _ => 0xFFFF,
        }
    }

    #[inline(never)]
    fn write_parts(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let high = (val >> 8) as u8;
        let has_high = mask & 0xFF00 != 0;
        match addr {
            0xC0_0000..=0xC0_3FFF => {
                merge(&mut self.maps[(addr as usize >> 1) & 0x1FFF], val, mask)
            }
            0xC8_0000..=0xC8_1FFF if mask & 0xFF != 0 => {
                self.sprites.ram[(addr as usize >> 1) & 0xFFF] = val as u8;
            }
            0xD0_0000..=0xD0_0FFF => {
                let n = (addr as usize >> 1) & 0x7FF;
                merge(&mut self.palette[n], val, mask);
                self.colours[n] = colour(self.palette[n]);
            }
            0xD8_0010..=0xD8_002F => {
                merge(&mut self.io[(addr as usize - 0xD8_0010) >> 1], val, mask)
            }
            0xD8_0060..=0xD8_0077 => {
                merge(&mut self.pri[(addr as usize - 0xD8_0060) >> 1], val, mask)
            }
            0xD8_0088 if has_high => {
                self.es.run_to(at, self.clock);
                self.oki.run_to(at, self.clock);
                self.es.bank = high & 0x10 != 0;
                self.oki.set_bank(high >> 5 & 1);
                self.sets =
                    [usize::from(high >> 2 & 1) * 0x1000, usize::from(high >> 3 & 1) * 0x1000];
            }
            0xD8_008A if has_high => self.eeprom.wire(high & 1 != 0, high & 2 != 0, high & 4 != 0),
            0xD8_008E if has_high => {
                self.es.run_to(at, self.clock);
                self.es.reset();
                self.irqs.clear(3);
            }
            0xD8_00A0 | 0xD8_00A2 if has_high => {
                self.oki.run_to(at, self.clock);
                self.oki.write(high);
            }
            0xD8_00C0..=0xD8_00CD if has_high => {
                self.es.run_to(at, self.clock);
                self.es.write((addr - 0xD8_00C0) >> 1, high);
            }
            _ => {}
        }
    }
}

/// Four bits each of red, green and blue from the top down, and their lowest bits at 3, 2 and 1.
fn colour(w: u16) -> [u8; 4] {
    let c = |top: u16, low: u16| pal5((w >> top & 15) << 1 | (w >> low & 1));
    [c(12, 3), c(8, 2), c(4, 1), 255]
}

super::kit::bus_68000!(self, Board, 0xFF_0000, 1 << 3);

/// The board.
struct PinballDriver {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    board: Board,
    tiles: Tiles,
    text: Tiles,
    /// Each line's scroll of the three maps, as the line was drawn.
    scrolls: Vec<[u16; 6]>,
    clock: FrameClock,
    canvas: Canvas,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl PinballDriver {
    fn render(&mut self) {
        let b = &self.board;
        self.canvas.clear(0);
        let scrolls = &self.scrolls;
        let scroll = |layer: usize| {
            move |line: i32| {
                let s = scrolls[(line as usize).saturating_sub(TOP).min(SIZE.1 - 1)];
                (i32::from(s[layer * 2]), i32::from(s[layer * 2 + 1]) + line)
            }
        };
        for (layer, mark) in [(0usize, 1u8), (1, 2)] {
            let map =
                Map { tiles: &self.tiles, size: (32, 32), clear: (layer == 1).then_some(0), mark };
            let base = layer * 0x800;
            let set = b.sets[layer] + layer * 0x2000;
            self.canvas.map(&map, scroll(layer), |column, row| {
                let place = base + (row * 32 + column) * 2;
                let (tile, attr) = (b.maps[place], b.maps[place + 1]);
                Cell {
                    code: usize::from(tile & 0xFFF) + set,
                    pens: ((attr & 0x1F) + if layer == 1 { 0x30 } else { 0 }) * 16,
                    flip: (attr & 0x100 != 0, attr & 0x200 != 0),
                }
            });
        }
        let map = Map { tiles: &self.text, size: (64, 64), clear: Some(0), mark: 4 };
        self.canvas.map(&map, scroll(2), |column, row| {
            let tile = b.maps[0x1000 + row * 64 + column];
            Cell {
                code: usize::from(tile & 0xFFF),
                pens: 0x700 + (tile >> 12) * 16,
                flip: (false, false),
            }
        });
        let behind = if b.pri[4] & 0x8800 != 0 { 0xF0 } else { 0xFC };
        b.sprites.draw(&mut self.canvas, 0x600, |_| behind, false, false);
        self.canvas.show(&b.colours, &mut self.fb);
    }
}

impl ArcadeDriver for PinballDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Excellent System ES-9209B (MC68000 @ 16 MHz + MSM6295 + ES8712 + MSM6585)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        let p1 = input.pads[0];
        let b = &mut self.board;
        b.ports[1] = low_bits(
            p1,
            &[
                (ArcadePad::BTN1, 0x3000),
                (ArcadePad::BTN2, 0x0030),
                (ArcadePad::BTN3, 0x0800),
                (ArcadePad::BTN4, 0x0008),
                (ArcadePad::BTN5, 0x4000),
                (ArcadePad::BTN6, 0x0040),
                (ArcadePad::START, 0x8000),
            ],
        ) & low_bits(input.pads[1], &[(ArcadePad::START, 0x0080)]);
        b.ports[2] = low_bits(p1, &[(ArcadePad::COIN, 0x100), (ArcadePad::SERVICE, 0x800)])
            & low_bits(input.pads[1], &[(ArcadePad::COIN, 0x200)]);

        // A frame starts at vertical blank, line 240; line 16 to 239 each raise interrupt 4.
        let (start, end) = self.clock.bounds(self.cpu.cycles());
        let first = start.unwrap_or(0);
        let line_at = |n: u64| first + (end - first) * n / LINES;
        if let Some(start) = start {
            self.board.sprites.latch();
            self.board.irqs.raise_on(&mut self.cpu, 1, FrameClock::irq_at(start));
        }
        for n in 0..LINES {
            let line = (n + BLANK) % LINES;
            let at = line_at(n);
            if (16..BLANK).contains(&line) {
                self.board.irqs.raise_on(&mut self.cpu, 4, FrameClock::irq_at(at));
            }
            crate::trace::run_m68k(&mut self.cpu, &mut self.board, line_at(n + 1), |_| true);
            let b = &mut self.board;
            b.es.run_to(line_at(n + 1), b.clock);
            if b.es.ended && b.irqs.held & 8 == 0 {
                b.irqs.raise_on(&mut self.cpu, 3, line_at(n + 1));
            }
            // A line is drawn with the scroll that its end sees.
            if (16..BLANK).contains(&line) {
                let s = &b.io[2..8];
                self.scrolls[line as usize - 16] = [s[0], s[1], s[2], s[3], s[4], s[5]];
            }
        }
        let b = &mut self.board;
        self.mixer.begin_frame(self.clock.out_samples());
        b.es.run_to(end, b.clock);
        b.oki.run_to(end, b.clock);
        // The MSM6295 at 0.3 of full scale, the MSM6585 at 1.
        b.oki.mix(&mut self.mixer, 307);
        self.mixer.mix_resampled_mono(&b.es.out, route(1.0, MSM5205));
        b.es.out.clear();
        let _ = self.mixer.finish_frame(false);
        if render_video {
            self.render();
        }
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        for ram in [&mut b.ram, &mut b.maps, &mut b.palette] {
            ram.fill(0);
        }
        b.colours.fill([0, 0, 0, 255]);
        b.sprites.reset();
        (b.io, b.pri, b.sets) = ([0; 16], [0; 12], [0; 2]);
        b.irqs = Irqs::default();
        b.eeprom.power_on();
        m68k::reset(&mut self.cpu, b);
        let now = self.cpu.cycles();
        let b = &mut self.board;
        b.oki.reset(now, b.clock);
        b.es.reset();
        b.es.made = (u128::from(now) * 16_000 / u128::from(b.clock)) as u64;
        b.es.bank = false;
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
        // Normal difficulty, a bonus ball at 1,000,000, demo sounds, three balls.
        self.board.ports[0] = 0xFFFF;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GCPB", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            if !rams(io, &mut [&mut b.ram, &mut b.maps, &mut b.palette]) {
                return;
            }
            b.sprites.state(io);
            b.io.state(io);
            b.pri.state(io);
            for set in &mut b.sets {
                let mut v = *set as u16;
                v.state(io);
                *set = usize::from(v) & 0x1000;
            }
            b.oki.state(io);
            b.es.state(io);
            b.eeprom.state(io);
            b.irqs.held.state(io);
            b.irqs.at.state(io);
            self.clock.state(io);
            if io.loading() {
                for (n, &w) in b.palette.iter().enumerate() {
                    b.colours[n] = colour(w);
                }
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.board.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.board.eeprom.load(data);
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
    let columns: [usize; 16] = std::array::from_fn(|x| x * 4);
    let lines: [usize; 16] = std::array::from_fn(|y| y * 64);
    let big = Layout { planes: &[0, 1, 2, 3], columns: &columns, lines: &lines, step: 1024 };
    let small_lines: [usize; 8] = std::array::from_fn(|y| y * 32);
    let small =
        Layout { planes: &[0, 1, 2, 3], columns: &columns[..8], lines: &small_lines, step: 256 };
    let bg = region("bg0")?;
    let fg = region("fg0")?;
    let mut driver = PinballDriver {
        desc: rom_set.desc,
        cpu: Cpu::new(),
        tiles: Tiles::new(bg, &big, bg.len() / 128),
        text: Tiles::new(fg, &small, fg.len() / 32),
        board: Board {
            rom: rom_words(region("maincpu")?),
            ram: vec![0; 0x8000],
            maps: vec![0; 0x2000],
            palette: vec![0; 0x800],
            colours: vec![[0, 0, 0, 255]; 0x800],
            sprites: Sprites::new(region("spritegen")?),
            io: [0; 16],
            pri: [0; 12],
            sets: [0; 2],
            oki: BankedOki::new(region("oki")?, 0x4_0000).at(1_056_000),
            es: Es8712::new(region("essnd")?),
            eeprom: Eeprom93c46::new(),
            clock: CLOCK,
            irqs: Irqs::default(),
            ports: [0xFFFF; 3],
        },
        scrolls: vec![[0; 6]; SIZE.1],
        clock: FrameClock::new(CLOCK, 6_000),
        canvas: Canvas::new(SIZE, (0, TOP as i32)),
        fb: Framebuffer::new(SIZE.0 as u32, SIZE.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
