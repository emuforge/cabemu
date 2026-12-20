//! Alpha Denshi's 68000 boards: Equites, Bull Fighter, Splendor Blast and High Voltage.
//!
//! Port of MAME 0.289's `src/mame/alpha/equites.cpp` and `splendor.cpp` by Acho A. Tang and Nicola
//! Salmoria (BSD-3-Clause). A 68000 at 3 or 6 MHz with an 8303 or 8304, characters over 16x16 tiles
//! that scroll, and sprites of 16x14 dots. The later games have sprites of 32x32 that a PROM makes
//! smaller, and a background that PROMs bend into the distance.

mod i8155;
mod roms;
mod sound;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_m68000::{Bus, Cpu};
use forge_state::{StateIo, Stateful};
pub use roms::ROM_SETS;
use sound::Sound;

use crate::frame::line_end;
use crate::kit::alpha8201::Alpha8201;
use crate::kit::gfx::decode;
use crate::kit::{Board, Rgba, Screen, Shell, region, region_in};
use crate::m68k::{self, Irqs};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ControlHint, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "equites", family_name: "Alpha Denshi 68000", create };

/// The lines of a frame.
const LINES: u64 = 256;

struct Main {
    rom: Box<[u8; 0x10000]>,
    ram: Box<[u8; 0x1000]>,
    text: Box<[u8; 0x800]>,
    map: Box<[u16; 0x800]>,
    sprites: Box<[u16; 0x100]>,
    ports: [u8; 4],
    latches: [bool; 8],
    colour: u8,
    scroll: [u16; 2],
    irqs: Irqs,
    splendor: bool,
    /// The processor's clock.
    clock: u64,
    mcu: Alpha8201,
    sound: Sound,
}

impl Main {
    fn mcu_to(&mut self, at: u64) {
        self.mcu.run_to(at * 125_000 / self.clock);
    }

    fn sound_at(&self, at: u64) -> u64 {
        at * sound::CLOCK / self.clock
    }

    /// The address picks a latch and its level.
    fn latch(&mut self, n: usize, at: u64) {
        self.mcu_to(at);
        let on = n & 8 != 0;
        self.latches[n & 7] = on;
        match (n & 7) + usize::from(self.splendor) {
            2 => self.mcu.start(on),
            3 => self.mcu.inside(!on),
            _ => {}
        }
    }

    fn port(&self, n: usize) -> u16 {
        u16::from_le_bytes([self.ports[n * 2], self.ports[n * 2 + 1]])
    }

    fn get(&mut self, address: u32, at: u64) -> u16 {
        let a = address as usize & 0xFF_FFFE;
        let shared = if self.splendor { 0x18_0000 } else { 0x14_0000 };
        match (a, self.splendor) {
            (0..0x1_0000, _) => u16::from_be_bytes([self.rom[a], self.rom[a + 1]]),
            (0x4_0000..0x4_1000, _) => {
                u16::from_be_bytes([self.ram[a & 0xFFF], self.ram[a & 0xFFF | 1]])
            }
            (0x8_0000..0x8_1000, false) | (0x20_0000..0x20_2000, true) => {
                0xFF00 | u16::from(self.text[a >> 1 & 0x7FF])
            }
            (0xC_0000..0xC_1000, false) | (0x40_0000..0x40_1000, true) => self.map[a >> 1 & 0x7FF],
            // A test of this word's RAM has to fail.
            (0x10_0000, false) if self.sprites[0] == 0x5555 => 0,
            (0x10_0000..0x10_0200, false) | (0x60_0000..0x60_0200, true) => {
                self.sprites[a >> 1 & 0xFF]
            }
            (0x18_0000, false) | (0xC_0000, true) => self.port(1),
            (0x1C_0000, false) | (0x8_0000, true) => self.port(0),
            _ if a & !0x7FF == shared => {
                self.mcu_to(at);
                0xFF00 | u16::from(self.mcu.read(address >> 1))
            }
            _ => 0xFFFF,
        }
    }

    /// Writes the bytes of `value` that `mask` names.
    fn put(&mut self, address: u32, value: u16, mask: u16, at: u64) {
        let a = address as usize & 0xFF_FFFE;
        let put = |to: &mut u16| *to = *to & !mask | value & mask;
        let (high, low) = (mask & 0xFF00 != 0, mask & 0xFF != 0);
        let shared = if self.splendor { 0x18_0000 } else { 0x14_0000 };
        match (a, self.splendor) {
            (0x4_0000..0x4_1000, _) => {
                let [one, two] = value.to_be_bytes();
                if high {
                    self.ram[a & 0xFFF] = one;
                }
                if low {
                    self.ram[a & 0xFFF | 1] = two;
                }
            }
            (0x8_0000..0x8_1000, false) | (0x20_0000..0x20_2000, true) if low => {
                self.text[a >> 1 & 0x7FF] = value as u8;
            }
            (0xC_0000..0xC_1000, false) | (0x40_0000..0x40_1000, true) => {
                put(&mut self.map[a >> 1 & 0x7FF]);
            }
            (0x10_0000..0x10_0200, false) | (0x60_0000..0x60_0200, true) => {
                put(&mut self.sprites[a >> 1 & 0xFF]);
            }
            (0x1C_0000, false) => put(&mut self.scroll[0]),
            (0x10_0000, true) => put(&mut self.scroll[0]),
            (0x1C_0000, true) => put(&mut self.scroll[1]),
            (0x38_0000, false) | (0xC_0000 | 0xE_0000, true) if high => {
                self.colour = value.to_be_bytes()[0];
                if self.splendor && low {
                    self.latch(a >> 14 & 15, at);
                }
            }
            (0x18_0000..0x1C_0000, false) if a & 0x3FFE == 0 => {
                if high {
                    self.latch(a >> 14 & 15, at);
                }
                if low && a == 0x18_0000 {
                    let at = self.sound_at(at);
                    self.sound.command(value as u8, at);
                }
            }
            (0xC_0000..0x10_0000, true) if a & 0x3FFE == 0 && low => self.latch(a >> 14 & 15, at),
            (0x14_0000, true) if low => {
                let at = self.sound_at(at);
                self.sound.command(value as u8, at);
            }
            _ if a & !0x7FF == shared && low => {
                self.mcu_to(at);
                self.mcu.write(address >> 1, value as u8);
            }
            _ => {}
        }
    }
}

impl Bus for Main {
    fn read_byte(&mut self, address: u32, at: u64) -> u8 {
        self.get(address, at).to_be_bytes()[address as usize & 1]
    }

    fn read_word(&mut self, address: u32, at: u64) -> u16 {
        self.get(address, at)
    }

    #[inline(always)]
    fn fetch_word(&mut self, address: u32, at: u64) -> u16 {
        let a = address as usize;
        match self.rom.get(a..a + 2) {
            Some(&[high, low]) => u16::from_be_bytes([high, low]),
            _ => self.get(address, at),
        }
    }

    fn write_byte(&mut self, address: u32, value: u8, at: u64) {
        let mask = if address & 1 == 0 { 0xFF00 } else { 0x00FF };
        self.put(address, u16::from(value) * 0x101, mask, at);
    }

    fn write_word(&mut self, address: u32, value: u16, at: u64) {
        self.put(address, value, 0xFFFF, at);
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.irqs.ipl(at)
    }

    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        self.irqs.ipl(sample)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.irqs.next(at)
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.irqs.clear(level);
        None
    }
}

struct Equites {
    cpu: Cpu,
    main: Main,
    characters: Vec<[u8; 64]>,
    tiles: Vec<[u8; 256]>,
    /// Sprites of 16x14 dots, or of 32x32.
    small: Vec<[u8; 224]>,
    large: Vec<[u8; 1024]>,
    /// The colours, and the number of one that each pen of the tiles and the sprites has.
    colours: Box<[Rgba; 256]>,
    tile_pens: Box<[u8; 0x80]>,
    sprite_pens: Box<[u8; 0x100]>,
    /// How the background and the sprites get smaller.
    far: Box<[u8; 0x2100]>,
    sizes: Box<[u8; 0x200]>,
    speed: u64,
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let name = set.desc.canonical_parent();
    let splendor = !matches!(name, "equites" | "bullfgtr");
    let clock: u64 = if splendor { 6_000_000 } else { 3_000_000 };
    // The potentiometer behind the music's pitch, as MAME has it for each game.
    let turned = match name {
        "equites" => 25,
        "bullfgtr" => 33,
        "hvoltage" => 27,
        _ => 28,
    };
    let backwards = |bytes: &[usize]| -> Vec<usize> {
        bytes.iter().flat_map(|b| [3, 2, 1, 0].map(|x| b * 8 + x)).collect()
    };
    // Two dots' worth of a plane share a byte, half of it for the next 8 KiB.
    let unpack = |name: &str| -> Result<Vec<u8>, String> {
        let mut rom = region(set, name)?.to_vec();
        if splendor {
            rom.copy_within(0x2000..0x4000, 0x4000);
        }
        for block in [0, 0x4000] {
            for i in block..block + 0x2000 {
                (rom[i], rom[i + 0x2000]) = (rom[i] & 15, rom[i] >> 4);
            }
        }
        Ok(rom)
    };
    let rows = |n: usize| (0..n).map(|y| y * 8).collect::<Vec<_>>();
    let three = [4, 0x4_0000, 0x4_0004];
    let text = region(set, "gfx1")?;
    let wide16 = backwards(&[16, 32, 48, 0]);
    let (tiles, small, large);
    if splendor {
        tiles = decode(region(set, "gfx2")?, 512, &[0, 4], &wide16, &rows(16), 512);
        small = Vec::new();
        let down: Vec<usize> =
            (0..16).map(|y| y * 64).chain((0..16).map(|y| (31 - y) * 64)).collect();
        let across = backwards(&[0, 1, 2, 3, 4, 5, 6, 7]);
        large = decode(&unpack("gfx3")?, 128, &three, &across, &down, 2048);
    } else {
        tiles = decode(&unpack("gfx2")?, 512, &three, &wide16, &rows(16), 512);
        let down: Vec<usize> = (1..15).map(|y| y * 8).collect();
        small = decode(&unpack("gfx3")?, 512, &three, &backwards(&[0, 16, 32, 48]), &down, 512);
        large = Vec::new();
    }
    let proms = region(set, "proms")?;
    let pens = if splendor { 0x400 } else { 0x380 };
    let mut board = Equites {
        cpu: Cpu::new(),
        main: Main {
            rom: region_in(set, "maincpu")?,
            ram: Box::new([0; 0x1000]),
            text: Box::new([0; 0x800]),
            map: Box::new([0; 0x800]),
            sprites: Box::new([0; 0x100]),
            ports: [0; 4],
            latches: [false; 8],
            colour: 0,
            scroll: [0; 2],
            irqs: Irqs::default(),
            splendor,
            clock,
            mcu: Alpha8201::new(set, "alpha_8201:mcu")?,
            sound: Sound::new(region_in(set, "sound_board:audiocpu")?, 214_000 + turned * 59_300),
        },
        characters: decode(text, text.len() / 16, &[0, 4], &backwards(&[8, 0]), &rows(8), 128),
        tiles,
        small,
        large,
        colours: Box::new(std::array::from_fn(|i| {
            let [r, g, b] = [0, 0x100, 0x200].map(|p| (proms[p + i] & 15) * 17);
            [r, g, b, 255]
        })),
        tile_pens: Box::new(std::array::from_fn(|i| {
            if splendor { proms[0x300 + i].wrapping_add(0x10) } else { 0x80 + i as u8 }
        })),
        sprite_pens: Box::new(std::array::from_fn(|i| proms.get(pens + i).copied().unwrap_or(0))),
        far: if splendor { region_in(set, "scale1")? } else { Box::new([0; 0x2100]) },
        sizes: if splendor { region_in(set, "scale2")? } else { Box::new([0; 0x200]) },
        speed: 100,
    };
    m68k::reset(&mut board.cpu, &mut board.main);
    let tags = ["IN0", "IN0.h", "IN1", "IN1.h"];
    Shell::boxed(set, config, include_str!("ports.tsv"), &tags, board)
}

type Picture = [[u8; 256]; 256];

impl Equites {
    fn text(&self, out: &mut Picture) {
        let m = &self.main;
        let (bank, right) = if m.splendor { (usize::from(m.latches[3]) << 8, 8) } else { (0, 0) };
        for x in 0..32 {
            for y in 0..32 {
                let at = (x * 32 + y) * 2;
                let code = (usize::from(m.text[at]) | bank) % self.characters.len();
                let colour = m.text[at + 1] & if m.splendor { 0x3F } else { 0x1F };
                for (i, &dot) in self.characters[code].iter().enumerate() {
                    if dot != 0 || colour & 0x10 != 0 {
                        let to = (x * 8 + i % 8 + right) & 0xFF;
                        out[y * 8 + i / 8][to] = colour << 2 | dot;
                    }
                }
            }
        }
    }

    /// A dot of the map: the pen's colour, and whether it is drawn.
    fn tile(&self, x: usize, y: usize) -> (u8, bool) {
        let m = &self.main;
        let (row, shift, bits) = if m.splendor { (32, 11, 2) } else { (16, 12, 3) };
        let word = usize::from(m.map[y / 16 % row * row + x / 16 % row]);
        let dots = &self.tiles[word & 0x1FF];
        let x = if word & 0x400 != 0 { !x & 15 } else { x & 15 };
        let y = if word & 0x200 != 0 { !y & 15 } else { y & 15 };
        let dot = dots[y * 16 + x];
        let pen = self.tile_pens[(word >> shift) << bits | usize::from(dot)];
        (pen, if m.splendor { pen != 0x10 } else { dot != 0 })
    }

    fn small_sprites(&self, out: &mut Picture) {
        let list = &self.main.sprites;
        for block in [0x000..0x030, 0x070..0x080, 0x0D2..0x100_usize] {
            for at in block.step_by(2).rev() {
                let a = usize::from(list[at + 1]);
                if a & 0x800 != 0 {
                    continue;
                }
                let [x, y] = list[at].to_be_bytes().map(i32::from);
                let pens = &self.sprite_pens[(!a >> 12 & 15) << 3..][..8];
                for (i, &dot) in self.small[a & 0x1FF].iter().enumerate() {
                    let pen = pens[usize::from(dot)];
                    let (dx, dy) = (i as i32 % 16, i as i32 / 16);
                    let dx = if a & 0x400 == 0 { 15 - dx } else { dx };
                    let dy = if a & 0x200 == 0 { 13 - dy } else { dy };
                    let (to_x, to_y) = (x - 4 + dx, y + 1 + dy);
                    if pen != 0 && (0..256).contains(&to_x) && (0..256).contains(&to_y) {
                        out[to_y as usize][to_x as usize] = pen;
                    }
                }
            }
        }
    }

    /// The background of the later games: a line is skipped or a dot left out where the PROMs say.
    fn distance(&self, out: &mut Picture) {
        let [across, down] = self.main.scroll.map(usize::from);
        let mut from = 0;
        for y in 32..224 {
            let line = &self.far[y << 5..][..32];
            let mut to = 0;
            for x in 0..256 {
                if to == 128 {
                    break;
                }
                if line[31 - (x >> 3)] >> (x & 7) & 1 == 0 {
                    continue;
                }
                let places = [(384 + across + x, 128 + to), (383 + 512 + across - x, 127 - to)];
                for (map, place) in places {
                    let (pen, drawn) = self.tile(map & 0x1FF, (from + down) & 0x1FF);
                    if drawn {
                        out[y][place] = pen;
                    }
                }
                to += 1;
            }
            from += 1 + usize::from(self.far[0x2000 + y]);
        }
    }

    fn large_sprites(&self, out: &mut Picture) {
        let (one, two) = self.main.sprites.split_at(0x80);
        for at in (0x3F..0x6F).step_by(2) {
            let (a, b) = (usize::from(one[at]), usize::from(one[at + 1]));
            let (tall, wide) = (a >> 8 & 15, usize::from(two[at + 1] & 15));
            let dots = &self.large[a & 0x7F];
            let pens = &self.sprite_pens[(b >> 8 & 31) << 3..][..8];
            let rows = &self.sizes[0x100 + (tall << 4) + 15 - tall..];
            let middle = 240 - i32::from(two[at] & 0xFF);
            for (n, &row) in rows.iter().enumerate().take(tall + 1) {
                let row = usize::from(row) & 15;
                for lower in [false, true] {
                    let y = if lower { middle + 1 + n as i32 } else { middle - n as i32 };
                    if !(0..256).contains(&y) {
                        continue;
                    }
                    let row = if (a & 0x1000 != 0) != lower { 16 + row } else { 15 - row };
                    for x in 0..=wide * 2 {
                        let from = if wide == 0 { 16 } else { (x * 29 + wide) / (wide * 2) + 1 };
                        let from = if a & 0x2000 != 0 { 31 - from } else { from };
                        let pen = pens[usize::from(dots[row * 32 + from])];
                        if pen != 0 {
                            out[y as usize][(b + x) & 0xFF] = pen;
                        }
                    }
                }
            }
        }
    }

    fn draw(&self, mut screen: Screen<'_>) {
        let m = &self.main;
        let mut out: Box<Picture> = Box::new([[m.colour; 256]; 256]);
        let (top, height) = if m.splendor { (32, 192) } else { (24, 208) };
        if m.splendor {
            self.distance(&mut out);
            if m.latches[3] {
                self.text(&mut out);
            }
            self.large_sprites(&mut out);
            if !m.latches[3] {
                self.text(&mut out);
            }
        } else {
            let [across, down] = m.scroll[0].to_be_bytes().map(usize::from);
            for (y, row) in out.iter_mut().enumerate().skip(top).take(height) {
                for (x, to) in row.iter_mut().enumerate() {
                    let (pen, drawn) = self.tile((x + across) & 0xFF, (y + down) & 0xFF);
                    if drawn {
                        *to = pen;
                    }
                }
            }
            self.small_sprites(&mut out);
            self.text(&mut out);
        }
        let turned = m.latches[usize::from(!m.splendor)];
        for y in 0..height {
            let from = if turned { 255 - top - y } else { top + y };
            for (x, dot) in screen.row(y).iter_mut().enumerate() {
                *dot = self.colours[usize::from(out[from][if turned { 255 - x } else { x }])];
            }
        }
    }

    fn run(&mut self, until: u64) {
        let m = &mut self.main;
        let now = self.cpu.cycles();
        if self.speed == 100 {
            crate::trace::run_m68k_as("maincpu", &mut self.cpu, m, until, |_| true);
        } else {
            self.cpu.run(m, now + until.saturating_sub(now) * self.speed / 100);
            self.cpu.set_cycles(until);
        }
    }
}

impl Board for Equites {
    fn summary(&self) -> String {
        let name = if self.main.splendor { "Splendor Blast" } else { "Equites" };
        let mhz = self.main.clock / 1_000_000;
        format!("Alpha Denshi {name} (68000 at {mhz} MHz, Alpha 8303, 8085A, MSM5232, AY-3-8910)")
    }

    fn rate(&self) -> (u64, u64) {
        (60, 1)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        self.main.ports.copy_from_slice(ports);
        // Each frame starts with the vertical blank, and its line interrupts are counted from there.
        let end_of = |line| line_end(line, self.main.clock, 60 * LINES, 1);
        let (start, end) = (n * LINES, end_of((n + 1) * LINES));
        let first = end_of(start + if self.main.splendor { 64 } else { 48 });
        if n > 0 {
            self.main.irqs.raise_on(&mut self.cpu, 2, end_of(start));
        }
        self.run(first);
        self.main.irqs.raise_on(&mut self.cpu, 1, first);
        self.run(end);
        self.main.mcu_to(end);
        let at = self.main.sound_at(end);
        self.main.sound.run_to(at);
        if let Some(s) = screen {
            self.draw(s);
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.sound.mix(mixer);
    }

    fn reset(&mut self) {
        let m = &mut self.main;
        (m.latches, m.irqs) = ([false; 8], Irqs::default());
        m.mcu.reset();
        m.sound.reset();
        m68k::reset(&mut self.cpu, m);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"EQUI", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, m.ram, m.text, m.map, m.sprites, m.ports, m.latches);
            state_all!(io, m.colour, m.scroll, m.irqs.held, m.irqs.at, m.mcu, m.sound);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![("Left stick, D-pad", "move")]
    }
}
