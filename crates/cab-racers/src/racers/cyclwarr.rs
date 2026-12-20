//! Tatsumi's ABA-011 board of 1991 and 1992: Cycle Warriors and Big Fight. Two 68000s, four tilemaps
//! whose eight colours a tile picks from a table, the TZB315's zoomed sprites with shadows, and a Z80
//! with a YM2151 and an MSM6295. From MAME 0.289's `tatsumi/cyclwarr.cpp`, `tatsumi.cpp` and
//! `tzbx15_sprites.cpp` (BSD-3-Clause, Bryan McPhail and Angelo Salese).

use cab_board::ControlHint;
use cab_rom::LoadedRomSet;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;

pub use super::cyclwarr_roms::ROM_SETS as SETS;
use super::machine::{Board, Frame, Machine};
use super::roms::{name_in, take};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput};

/// The board's name.
pub const DRIVER_ID: &str = "tatsumi_aba011";
const CLOCK: u64 = 12_500_000;
const Z80: u64 = 4_000_000;
/// 400 by 272 pixels of 6.25 MHz.
const RATE: (u64, u64) = (6_250_000, 400 * 272);
/// Turns of the processors in a picture: MAME lets them run 20 microseconds at most.
const TURNS: u64 = 1024;
/// Z80 cycles of a YM2151 sample.
const SAMPLE: u64 = 64;

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Tatsumi ABA-011", create };

/// The sound board without its Z80.
struct Sound {
    rom: Vec<u8>,
    ram: Box<[u8; 0x2000]>,
    music: Box<Ym2151>,
    voice: Oki6295,
    voices: Vec<u8>,
    /// Z80 cycles of a sample of the MSM6295.
    pace: u64,
    latch: u8,
    nmi: bool,
    /// The Z80 cycle at which the YM2151 is no longer busy.
    busy: u64,
    /// Where the two chips are, in Z80 cycles.
    made: [u64; 2],
    speed: u64,
    /// The YM2151's two sides, and the MSM6295.
    sides: [Stream; 2],
    voice_stream: Stream,
    out: [Vec<i16>; 3],
}

impl Sound {
    fn hear(&mut self, until: u64) {
        let until = until * 100 / self.speed;
        while self.made[0] + SAMPLE <= until {
            self.made[0] += SAMPLE;
            let (l, r) = self.music.step_sample();
            // MAME's level, measured: its 0.45 of the chip's.
            for (out, v) in self.out.iter_mut().zip([l, r]) {
                out.push((i32::from(v) * 27 / 10).clamp(-32_768, 32_767) as i16);
            }
        }
        while self.made[1] + self.pace <= until {
            self.made[1] += self.pace;
            let v = self.voice.step_sample(&self.voices);
            // MAME's 0.75 of the chip's level, whose core gives a quarter.
            self.out[2].push((i32::from(v) * 3).clamp(-32_768, 32_767) as i16);
        }
    }
}

impl forge_z80::Bus for Sound {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0x0000..=0xDFFF => self.rom[usize::from(address)],
            0xE000..=0xFFEF => self.ram[usize::from(address & 0x1FFF)],
            0xFFF0 | 0xFFF1 => {
                self.hear(at);
                // The chip is busy for 64 of its clocks after a write of data; the games test it.
                let busy = if at < self.busy { 0x80 } else { 0 };
                self.music.read_port(address as u8 & 1) | busy
            }
            // The games read the chip's busy bits the other way round.
            0xFFF4 => {
                self.hear(at);
                !self.voice.read_status()
            }
            0xFFFC => self.latch,
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0xE000..=0xFFEF => self.ram[usize::from(address & 0x1FFF)] = value,
            0xFFF0 | 0xFFF1 => {
                self.hear(at);
                self.music.write_port(address as u8 & 1, value);
                if address & 1 != 0 {
                    self.busy = at + 64 * self.speed / 100;
                }
            }
            0xFFF4 => {
                self.hear(at);
                self.voice.write(value, &self.voices);
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.hear(at);
        self.music.irq()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.hear(at);
        if self.music.irq() {
            return at;
        }
        match self.music.samples_to_irq() {
            u32::MAX => u64::MAX,
            n => ((self.made[0] + u64::from(n) * SAMPLE) * self.speed).div_ceil(100).max(at),
        }
    }

    fn nmi(&mut self, _at: u64) -> bool {
        std::mem::take(&mut self.nmi)
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.nmi { at } else { u64::MAX }
    }
}

/// What the two 68000s reach.
struct Shared {
    big_fight: bool,
    roms: [Vec<u8>; 2],
    rams: [Box<[u16; 0x8000]>; 2],
    /// The first 68000's second RAM.
    extra: Box<[u16; 0x800]>,
    /// Tiles and scroll tables: the first two layers' and the last two's.
    video: [Box<[u16; 0x8000]>; 2],
    sprites: Box<[u16; 0x2000]>,
    sprite_control: Box<[u16; 0x100]>,
    palette: Box<[u16; 0x2000]>,
    /// The tiles' banks, four bits for each of four.
    banks: u16,
    /// Bit 0 turns the shadows round.
    mixing: u16,
    /// The I/O chips' ports.
    ports: [[u8; 5]; 2],
    /// Bit 2 holds the second 68000.
    control: u8,
    /// The fifth port's bits that are inputs, and what was written to it.
    inputs: u8,
    latch: u8,
    sound: Sound,
    irq: [bool; 2],
}

impl Shared {
    fn word(&mut self, n: usize, address: u32) -> u16 {
        let a = address & 0xFF_FFFE;
        let i = (a >> 1) as usize;
        let rom =
            |m: &[u8], at: usize| m.get(at..at + 2).map_or(0, |b| u16::from_be_bytes([b[0], b[1]]));
        match a >> 16 {
            0x00 => self.rams[n][i & 0x7FFF],
            0x03 if n == 0 && a & 0xF000 == 0xE000 => self.extra[i & 0x7FF],
            0x04 if n == 0 => self.rams[1][i & 0x7FFF],
            0x08 => self.video[1][i & 0x7FFF],
            0x09 => self.video[0][i & 0x7FFF],
            0x0B if a & 0xF000 == 0x9000 => u16::from(self.port(0, i)),
            0x0B if a & 0xF000 == 0xA000 => u16::from(self.port(1, i)),
            0x0C if a < 0xC_4000 => self.sprites[i & 0x1FFF],
            0x0C if a & 0xF000 == 0xA000 && a < 0xC_A200 => self.sprite_control[i & 0xFF],
            0x0D if a < 0xD_4000 => self.palette[i & 0x1FFF],
            0x10..=0x1F => {
                let at = a as usize & 0xF_FFFF;
                rom(&self.roms[1], if self.big_fight { at & 0x7_FFFF } else { at & 0xB_FFFF })
            }
            0x20..=0x3F => {
                let at = a as usize & 0x1F_FFFF;
                rom(&self.roms[0], if self.big_fight { at } else { at & 0x13_FFFF })
            }
            _ => 0xFFFF,
        }
    }

    fn port(&self, chip: usize, i: usize) -> u8 {
        self.ports[chip].get(i & 7).copied().unwrap_or(0xFF)
    }

    fn set_word(&mut self, n: usize, address: u32, value: u16, mask: u16) {
        let a = address & 0xFF_FFFE;
        let i = (a >> 1) as usize;
        let put = |m: &mut u16| *m = *m & !mask | value & mask;
        match a >> 16 {
            0x00 => put(&mut self.rams[n][i & 0x7FFF]),
            0x03 if n == 0 && a & 0xF000 == 0xE000 => put(&mut self.extra[i & 0x7FF]),
            0x04 if n == 0 => put(&mut self.rams[1][i & 0x7FFF]),
            0x08 => put(&mut self.video[1][i & 0x7FFF]),
            0x09 => put(&mut self.video[0][i & 0x7FFF]),
            0x0A if a == 0xA_4000 => put(&mut self.banks),
            0x0A if a == 0xA_6000 => put(&mut self.mixing),
            0x0B if a == 0xB_8000 && mask & 0xFF00 != 0 => {
                self.sound.latch = (value >> 8) as u8;
                self.sound.nmi = true;
            }
            // The second I/O chip's fifth port drives the control lines, on its bits set to output.
            0x0B if a == 0xB_A008 && mask & 0xFF != 0 => {
                self.latch = value as u8 & 15;
                self.control = self.latch & !self.inputs;
            }
            0x0B if a == 0xB_A00E && mask & 0xFF != 0 => {
                self.inputs = value as u8 & 15 | 0xF0;
                self.control = self.latch & !self.inputs;
            }
            0x0C if a < 0xC_4000 => put(&mut self.sprites[i & 0x1FFF]),
            0x0C if a & 0xF000 == 0xA000 && a < 0xC_A200 => put(&mut self.sprite_control[i & 0xFF]),
            0x0D if a < 0xD_4000 => put(&mut self.palette[i & 0x1FFF]),
            _ => {}
        }
    }
}

/// The bus of the first or the second 68000.
struct Wires<'a>(usize, &'a mut Shared);

impl forge_m68000::Bus for Wires<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        self.1.word(self.0, addr).to_be_bytes()[(addr & 1) as usize]
    }

    #[inline]
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.1.word(self.0, addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let mask = if addr & 1 == 0 { 0xFF00 } else { 0xFF };
        self.1.set_word(self.0, addr, u16::from_be_bytes([val; 2]), mask);
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.1.set_word(self.0, addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.1.irq[self.0] { 5 } else { 0 }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.1.irq[self.0] = false;
        None
    }

    /// The interrupts come only at the start of a frame.
    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }

    /// Each 68000 runs alone in its turn and the switches hold for a frame, so nothing that it
    /// reads changes in a run unless it writes it.
    fn read_is_pure(&self, _addr: u32) -> bool {
        true
    }
}

/// The video's ROMs, decoded.
struct Gfx {
    /// Each tile's pixels through its own table of eight colours.
    tiles: Vec<u8>,
    /// Which of each tile's rows' pixels are seen.
    masks: Vec<u8>,
    /// The sprites' two halves, a nibble a pixel.
    sprites: [Vec<u8>; 2],
    /// The sprites' palettes: each of 512 has 16 entries of the board's palette from 4096 on, and 255
    /// is a shadow.
    cluts: Vec<u8>,
    /// The layout of each sprite: its lines and where their tiles start.
    layout: [Vec<u8>; 2],
}

struct Aba011 {
    cpus: [forge_m68000::Cpu; 2],
    z80: forge_z80::Cpu,
    shared: Shared,
    gfx: Gfx,
    /// The picture's colours and the shadows' places.
    pens: Vec<u32>,
    shade: Vec<u8>,
    held: bool,
}

/// A 5-bit level as 8 bits.
const fn level(v: u16) -> u8 {
    let v = (v & 31) as u8;
    v << 3 | v >> 2
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    fn zeroed<const N: usize>() -> Box<[u16; N]> {
        vec![0; N].into_boxed_slice().try_into().expect("its size")
    }
    let big_fight = name_in(set, SETS) == "bigfight";
    let raw = take(set, "tilerom")?;
    let table = take(set, "cw_tileclut")?;
    let third = raw.len() / 3;
    let count = third / 8;
    let mut tiles = vec![0; count * 64];
    let mut masks = vec![0; count * 8];
    for t in 0..count {
        for y in 0..8 {
            let at = t * 8 + y;
            let planes = [raw[2 * third + at], raw[third + at], raw[at]];
            for x in 0..8 {
                let pen = (0..3).fold(0, |v, p| v | (planes[p] >> (7 - x) & 1) << (2 - p));
                let color = table.get(t << 3 | usize::from(pen)).copied().unwrap_or(0);
                tiles[t * 64 + y * 8 + x] = color;
                if pen != 0 || color & 7 != 0 {
                    masks[at] |= 0x80 >> x;
                }
            }
        }
    }
    let [low, high] = [take(set, "sprites:sprites_l")?, take(set, "sprites:sprites_h")?];
    let clut_at = low.len() - 0x1000;
    let mut cluts = Vec::with_capacity(0x2000);
    for i in (0..0x1000).step_by(4) {
        let [a, b] = [&low[clut_at + i..], &high[clut_at + i..]];
        cluts.extend([a[1], a[0], a[3], a[2], b[1], b[0], b[3], b[2]]);
    }
    let decode = |rom: &[u8]| {
        let mut out = vec![0; rom.len() * 2];
        for (tile, bytes) in rom.as_chunks::<4>().0.iter().enumerate() {
            let px = &mut out[tile * 8..tile * 8 + 8];
            for (n, &b) in [1, 0, 3, 2].iter().enumerate() {
                px[n * 2] = bytes[b] >> 4;
                px[n * 2 + 1] = bytes[b] & 15;
            }
        }
        out
    };
    let stream = Stream::new(Z80 / SAMPLE, DEFAULT_SAMPLE_RATE);
    let oki_clock = if big_fight { 1_000_000 } else { 2_000_000 };
    let pace = Z80 * 132 / oki_clock;
    let mut b = Aba011 {
        cpus: [forge_m68000::Cpu::new(), forge_m68000::Cpu::new()],
        z80: crate::z80::power_on(),
        shared: Shared {
            big_fight,
            roms: [take(set, "master_rom")?, take(set, "slave_rom")?],
            rams: [zeroed(), zeroed()],
            extra: zeroed(),
            video: [zeroed(), zeroed()],
            sprites: zeroed(),
            sprite_control: zeroed(),
            palette: zeroed(),
            banks: 0,
            mixing: 0,
            ports: [[0xFF; 5]; 2],
            control: 0,
            inputs: 0xFF,
            latch: 0,
            sound: Sound {
                rom: take(set, "audiocpu")?,
                ram: Box::new([0; 0x2000]),
                music: Box::new(Ym2151::new()),
                voice: Oki6295::new(true),
                voices: take(set, "oki")?,
                pace,
                latch: 0,
                nmi: false,
                busy: 0,
                made: [0; 2],
                speed: 100,
                sides: [stream.clone(), stream],
                voice_stream: Stream::new(oki_clock / 132, DEFAULT_SAMPLE_RATE),
                out: [Vec::with_capacity(1200), Vec::with_capacity(1200), Vec::with_capacity(400)],
            },
            irq: [false; 2],
        },
        gfx: Gfx {
            tiles,
            masks,
            sprites: [decode(&low), decode(&high)],
            cluts,
            layout: [low, high],
        },
        pens: vec![0; 320 * 240],
        shade: vec![0; 320 * 240],
        held: false,
    };
    b.reset();
    Ok(Box::new(Machine::new(set.desc, b, config, RATE, *b"ABA1")))
}

impl Aba011 {
    fn inputs(&mut self, input: &FrameInput, config: &DriverConfig) {
        let low = |p: usize, bits: &[(u16, u8)]| {
            !bits.iter().filter(|b| input.pads[p].has(b.0)).fold(0u8, |v, b| v | b.1)
        };
        let player = |p: usize| {
            low(
                p,
                &[
                    (ArcadePad::START, 1),
                    (ArcadePad::BTN3, 2),
                    (ArcadePad::BTN2, 4),
                    (ArcadePad::BTN1, 8),
                    (ArcadePad::RIGHT, 0x10),
                    (ArcadePad::LEFT, 0x20),
                    (ArcadePad::DOWN, 0x40),
                    (ArcadePad::UP, 0x80),
                ],
            )
        };
        let mut system = 0xFF;
        for p in 0..4 {
            system &= low(p, &[(ArcadePad::COIN, 1 << p), (ArcadePad::SERVICE, 0x10 << p)]);
        }
        let s = &mut self.shared;
        let service = input.service_active || input.pads[0].has(ArcadePad::TEST);
        // Unknown, select by buttons, service mode, hardware test.
        let third = 0x0D & if service { !4 } else { 0xFF };
        let mut dips = if s.big_fight { [0xFF, 0x7F] } else { [0xFF, 0x6E] };
        if config.difficulty != Difficulty::Default {
            let hard = [0x40, 0x40, 0x60, 0x20, 0][config.difficulty.to_index().min(5) - 1];
            dips[1] = dips[1] & !0x60 | hard;
        }
        for (dip, set) in dips.iter_mut().zip([config.dip_a, config.dip_b]) {
            if set != 0 {
                *dip = set;
            }
        }
        s.ports = [
            [0xFF, system, player(0), player(1), third],
            [dips[0], dips[1], player(2), player(3), 0xFF],
        ];
    }

    /// One of the four tilemaps, the tiles in front of the sprites or those behind them.
    fn layer(&mut self, layer: usize, front: bool) {
        let s = &self.shared;
        let ram = &s.video[usize::from(layer >= 2)][..];
        let tables = if layer % 2 == 1 { 0 } else { 0x200 };
        let (scroll_x, scroll_y) =
            (&ram[tables..tables + 0x100], &ram[tables + 0x100..tables + 0x200]);
        // Big Fight's maps are 128 by 256 tiles; Cycle Warriors' are 64 by 512 but for its road.
        let (wide, page) = match (s.big_fight, layer) {
            (true, _) | (false, 1) => (128, 0x200),
            (false, 0) => (64, 0x100),
            _ => (64, 0x200),
        };
        let road = !s.big_fight && layer == 1;
        let tall = 0x8000 / wide;
        let shift = if layer == 0 { 16 } else { 8 };
        let rows = scroll_x[0] & 0x1000 == 0;
        let columns = scroll_x[0] & 0x2000 == 0;
        let select = i32::from(scroll_y[0xFF]);
        for y in 0..240 {
            let row_entry = scroll_y[if rows { y } else { 0 }];
            let mut from_y = i32::from(row_entry & 0x7FF);
            let from_x = i32::from(scroll_x[if columns { y } else { 0 }] & 0x7FF);
            let mut no_page = row_entry & 0x800 != 0;
            let mut road_bank = 0;
            if road && row_entry & 0x8000 != 0 {
                road_bank = (row_entry >> 13 & 3) as u8;
                no_page = true;
            }
            if from_y + y as i32 - select >= page && !no_page {
                from_y -= page;
            }
            let map_y = (y as i32 + from_y).rem_euclid(tall as i32 * 8) as usize;
            for x in 0..320 {
                let map_x = (x as i32 + from_x + shift).rem_euclid(wide as i32 * 8) as usize;
                let cell = ram[(map_y / 8 * wide + map_x / 8) & 0x7FFF];
                if (cell & 0x8000 != 0) != front {
                    continue;
                }
                let bank = s.banks >> (((cell & 0xC00) >> 10) * 4) & 15;
                let tile = usize::from(cell & 0x3FF | bank << 10);
                let (px, py) = (map_x & 7, map_y & 7);
                let seen =
                    self.gfx.masks.get(tile * 8 + py).is_some_and(|m| m >> (7 - px) & 1 != 0);
                if !seen && cell & 0x4000 == 0 {
                    continue;
                }
                let mut color = (cell >> 12 & 3) as u8;
                if layer != 0 || road {
                    color |= 4;
                }
                color |= road_bank;
                let pixel = self.gfx.tiles.get(tile * 64 + py * 8 + px).copied().unwrap_or(0);
                let pen = u16::from(color) << 8 | u16::from(pixel);
                self.pens[y * 320 + x] = rgb(s.palette[usize::from(pen)]);
            }
        }
    }

    fn layers(&mut self, front: bool) {
        for layer in [3, 2, 1, 0] {
            self.layer(layer, front);
        }
    }

    /// The sprites, or with `shadows` only where their shadows fall.
    fn sprites(&mut self, shadows: bool) {
        let s = &self.shared;
        let bank = if s.sprite_control[0xE0] & 0x1000 != 0 { 0x1000 } else { 0 };
        let palette: Vec<u32> = if shadows {
            Vec::new()
        } else {
            self.gfx.cluts.iter().map(|&c| rgb(s.palette[4096 + usize::from(c)])).collect()
        };
        for entry in s.sprites[bank..bank + 0x800].as_chunks::<6>().0 {
            let index = usize::from(entry[0]);
            if index == 0xFFFF || entry[4] == 0xFFFF {
                return;
            }
            if index >= 0x4000 {
                continue;
            }
            let flip = (entry[1] & 0x8000 != 0, entry[1] & 0x4000 != 0);
            let color = usize::from(entry[1] >> 3 & 0x1FF);
            let scale = i32::from(entry[4] & 0x1FF) << 9;
            let [low, high] = [&self.gfx.layout[0][index * 4..], &self.gfx.layout[1][index * 4..]];
            let skip = i32::from(low[0] & 0xF8);
            let mut lines = i32::from(low[2]) - skip;
            let render_x = i32::from(entry[2] as i16) << 16;
            let mut render_y = (i32::from(entry[3] as i16) << 16)
                + if flip.1 { -skip * scale } else { skip * scale };
            let (mut at_low, mut at_high) = (4, 0);
            let mut h = 0;
            while lines > 0 {
                let line =
                    if h & 1 != 0 { &low[at_low..at_low + 4] } else { &high[at_high..at_high + 4] };
                let width = usize::from(line[0]) + 1;
                let offset = i32::from(line[1]) * scale * 8;
                let first = (usize::from(line[2]) | (usize::from(line[3]) << 8)) * 2;
                let mut x = if flip.0 { render_x - offset - scale * 8 } else { render_x + offset };
                for base in (first..).take(width) {
                    let half = base & 1;
                    let tiles = &self.gfx.sprites[half];
                    let tile = (base >> 1) % (tiles.len() / 64).max(1);
                    let out = Out {
                        pens: &mut self.pens,
                        shade: &mut self.shade,
                        cluts: &self.gfx.cluts,
                        palette: &palette,
                    };
                    zoomed(out, tiles, tile, color, flip, (x, render_y), scale, shadows);
                    x += if flip.0 { -scale * 8 } else { scale * 8 };
                }
                if h & 1 != 0 {
                    at_low += 4;
                } else {
                    at_high += 4;
                }
                render_y += if flip.1 { -8 * scale } else { 8 * scale };
                h += 1;
                lines -= 8;
            }
        }
    }
}

/// Where the sprites draw.
struct Out<'a> {
    pens: &'a mut [u32],
    shade: &'a mut [u8],
    cluts: &'a [u8],
    palette: &'a [u32],
}

/// A zoomed tile of 8 by 8 at 16.16 fixed point `x`, `y`.
#[allow(clippy::too_many_arguments)]
fn zoomed(
    out: Out<'_>,
    tiles: &[u8],
    tile: usize,
    color: usize,
    flip: (bool, bool),
    (x, y): (i32, i32),
    scale: i32,
    shadows: bool,
) {
    if scale == 0 {
        return;
    }
    let size = 8 * scale;
    let (wide, tall) = (((x & 0xFFFF) + size) >> 16, ((y & 0xFFFF) + size) >> 16);
    if wide <= 0 || tall <= 0 {
        return;
    }
    let (mut dx, mut dy) = ((8 << 16) / wide, (8 << 16) / tall);
    let (mut sx, mut sy) = (x >> 16, y >> 16);
    let (mut ex, mut ey) = (sx + wide, sy + tall);
    let mut x_base = 0;
    let mut y_index = 0;
    if flip.0 {
        x_base = (wide - 1) * dx;
        dx = -dx;
    }
    if flip.1 {
        y_index = (tall - 1) * dy;
        dy = -dy;
    }
    if sx < 0 {
        x_base -= sx * dx;
        sx = 0;
    }
    if sy < 0 {
        y_index -= sy * dy;
        sy = 0;
    }
    ex = ex.min(320);
    ey = ey.min(240);
    let colors = (color % 512) * 16;
    let pixels = &tiles[tile * 64..tile * 64 + 64];
    for row in sy..ey {
        let source = &pixels[((y_index >> 16) as usize & 7) * 8..][..8];
        let line = row as usize * 320;
        let mut x_index = x_base;
        for column in sx..ex {
            let c = usize::from(source[(x_index >> 16) as usize & 7]);
            if c != 0 {
                let entry = out.cluts[colors + c];
                let at = line + column as usize;
                if shadows {
                    out.shade[at] = u8::from(entry == 0xFF);
                } else if entry != 0xFF {
                    out.pens[at] = out.palette[colors + c];
                }
            }
            x_index += dx;
        }
        y_index += dy;
    }
}

/// A colour of the palette, 5 bits each of red, green and blue.
#[inline]
fn rgb(v: u16) -> u32 {
    u32::from_le_bytes([level(v >> 10), level(v >> 5), level(v), 0xFF])
}

impl Board for Aba011 {
    fn summary(&self) -> String {
        "Tatsumi ABA-011: 2x 68000 at 12.5 MHz, TZB315 sprites, Z80, YM2151, MSM6295".to_string()
    }

    fn run(&mut self, frame: Frame, input: &FrameInput, config: &DriverConfig) {
        self.inputs(input, config);
        if frame.index > 0 {
            self.shared.irq = [true; 2];
        }
        for turn in 1..=TURNS {
            let end = frame.part(CLOCK, turn, TURNS);
            for n in 0..2 {
                let cpu = &mut self.cpus[n];
                if n == 1 {
                    let halt = self.shared.control & 4 != 0;
                    if halt {
                        cpu.set_cycles(end);
                        continue;
                    }
                }
                cpu.invalidate_irq_cache();
                let tag = [crate::trace::MAIN, "sub"][n];
                crate::trace::run_m68k_as(tag, cpu, &mut Wires(n, &mut self.shared), end, |_| true);
            }
            let end = frame.part(Z80, turn, TURNS);
            crate::trace::run_z80_as("audiocpu", &mut self.z80, &mut self.shared.sound, end);
        }
    }

    fn mix(&mut self, frame: Frame, mixer: &mut AudioMixer) {
        let s = &mut self.shared.sound;
        s.hear(frame.part(Z80, 1, 1));
        let [left, right, voice] = &mut s.out;
        s.sides[0].push(left.drain(..));
        s.sides[1].push(right.drain(..));
        s.voice_stream.push(voice.drain(..));
        mixer.mix_stereo_streams(&mut s.sides, 1 << 16);
        mixer.mix_stream(&mut s.voice_stream, 1 << 16);
    }

    fn draw(&mut self, rgba: &mut [[u8; 4]]) {
        self.pens.fill(rgb(self.shared.palette[0]));
        self.shade.fill(0);
        self.sprites(true);
        self.layers(false);
        let invert = (self.shared.mixing & 1) as u8;
        for (pen, &shade) in self.pens.iter_mut().zip(&self.shade) {
            if shade ^ invert != 0 {
                *pen = *pen >> 1 & 0xFF7F_7F7F | 0xFF00_0000;
            }
        }
        self.sprites(false);
        self.layers(true);
        for (px, &pen) in rgba.iter_mut().zip(&self.pens) {
            *px = pen.to_le_bytes();
        }
    }

    fn reset(&mut self) {
        let s = &mut self.shared;
        for (n, ram) in s.rams.iter_mut().enumerate() {
            ram.fill(0);
            // The boards copy the vectors from the ROMs.
            for (i, w) in ram.iter_mut().take(0x80).enumerate() {
                *w = u16::from_be_bytes([s.roms[n][i * 2], s.roms[n][i * 2 + 1]]);
            }
        }
        s.extra.fill(0);
        s.video.iter_mut().for_each(|v| v.fill(0));
        s.sprites.fill(0);
        s.sprite_control.fill(0);
        s.palette.fill(0);
        (s.banks, s.mixing, s.control, s.irq) = (0, 0, 0, [false; 2]);
        (s.inputs, s.latch) = (0xFF, 0);
        let o = &mut s.sound;
        o.ram.fill(0);
        o.music.reset();
        o.voice.reset();
        (o.latch, o.nmi, o.made, o.busy) = (0, false, [0; 2], 0);
        for (n, cpu) in self.cpus.iter_mut().enumerate() {
            *cpu = forge_m68000::Cpu::new();
            cpu.reset(&mut Wires(n, s));
        }
        self.z80 = crate::z80::power_on();
        self.held = false;
    }

    fn set_speed(&mut self, frame: Frame) {
        for cpu in &mut self.cpus {
            cpu.set_cycles(frame.part(CLOCK, 0, 1));
        }
        self.z80.set_cycles(frame.part(Z80, 0, 1));
        self.shared.sound.speed = frame.speed;
    }

    fn state(&mut self, io: &mut StateIo) {
        for cpu in &mut self.cpus {
            cpu.state(io);
        }
        self.z80.state(io);
        let s = &mut self.shared;
        for ram in &mut s.rams {
            ram.state(io);
        }
        s.extra.state(io);
        for v in &mut s.video {
            v.state(io);
        }
        s.sprites.state(io);
        s.sprite_control.state(io);
        s.palette.state(io);
        s.banks.state(io);
        s.mixing.state(io);
        s.ports.state(io);
        s.control.state(io);
        s.inputs.state(io);
        s.latch.state(io);
        s.irq.state(io);
        let o = &mut s.sound;
        o.ram.state(io);
        o.music.state(io);
        o.voice.state(io);
        o.latch.state(io);
        o.nmi.state(io);
        o.busy.state(io);
        o.made.state(io);
        o.sides.state(io);
        o.voice_stream.state(io);
        o.out.state(io);
    }

    fn ram_words(&self) -> Option<&[u16]> {
        Some(&self.shared.rams[0][..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        if self.shared.big_fight {
            vec![("Left stick, D-pad", "move"), ("A", "attack"), ("B", "jump"), ("X", "special")]
        } else {
            vec![("Left stick, D-pad", "ride"), ("A", "attack"), ("B", "jump"), ("X", "special")]
        }
    }

    fn left_stick_is_pad(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_bits_of_a_colour_spread_over_the_whole_byte() {
        assert_eq!(level(0), 0);
        assert_eq!(level(31), 255);
        assert_eq!(rgb(0x7C00).to_le_bytes(), [255, 0, 0, 255]);
    }
}
