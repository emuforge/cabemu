//! Data East's and Mitchell's small boards (DE-0409, DE-0491, MT5601, and Heavy Smash's): an ARM
//! behind Data East's 156 that does everything, the sound too, with a 141 tilemap chip, a 52 for
//! sprites, an EEPROM, and two MSM6295s or a YMZ280B.
//!
//! The processor runs at 28 MHz, as in MAME: the crystal's rate, where a pin measured 7 MHz. MAME
//! notes that the games crash at random and run slowly at 7.
//!
//! From MAME 0.289's `simpl156.cpp`, `hvysmsh.cpp`, `deco156.cpp`, `deco16ic.cpp` and `decospr.cpp`
//! (BSD-3-Clause, David Haywood, Bryan McPhail, Charles MacDonald).

use cab_board::{
    ArcadeDriver, ControlHint, CpuMode, DriverConfig, FrameInput, VideoFrame, standard_hints,
};
use cab_dataeast::dataeast::shared::{
    Deco16Ic, Deco16Size, DecoLineStyle, DecoSpr, DecodedGfx, deco56_decrypt_gfx,
};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_arm26::{Arm26, Bus};
use forge_eeprom::microwire16::Eeprom93c46;
use forge_state::{StateIo, Stateful};

use super::arm::{self, Divider, Ram, merge, merge16, set_word, word};
use super::beam::{Beam, Blank};
use super::fghthist::decrypt_156;
use super::inputs;
use super::sound::{Adpcm, FULL, Pcm, level, linear};
use super::video::{HEIGHT, Line, Picture, TOP, WIDTH, decode_pairs};

/// Driver ID of the boards of `simpl156.cpp`.
pub const SIMPLE_ID: &str = "deco32_simpl156";
/// Driver ID of Heavy Smash's board.
pub const HVYSMSH_ID: &str = "deco32_hvysmsh";

/// The processor's clock, and the sound chips' before their dividers.
const CLOCK: u64 = 28_000_000;
/// The raster line where vertical blank starts.
const VBLANK: u32 = 248;
/// The palette index of plain black, after the 1,024 colours.
const BLACK: u16 = 0x400;

/// An address that the processor does not have.
const NOWHERE: u32 = !3;

/// Where a board has its parts.
#[derive(Clone, Copy, Debug)]
pub struct Map {
    /// Heavy Smash's arrangement of everything, rather than `simpl156.cpp`'s.
    heavy: bool,
    /// Heavy Smash's, with the sound and the palette of World Cup Volleyball '95.
    volley: bool,
    /// The 512 KiB with the video chips, the second input word and the EEPROM.
    common: u32,
    /// The MSM6295s for effects and for music.
    effects: u32,
    music: u32,
    /// The music chip's clock divider.
    music_divider: u64,
}

impl Map {
    const fn simple(common: u32, effects: u32, music: u32, music_divider: u64) -> Self {
        Self { heavy: false, volley: false, common, effects, music, music_divider }
    }

    /// The map of the board that set `name` runs on.
    fn of(name: &str) -> Self {
        match name {
            "joemacr" | "joemacra" | "joemacrj" => {
                Self::simple(0x10_0000, 0x18_0000, 0x1C_0000, 14)
            }
            "chainrec" => Self::simple(0x40_0000, 0x48_0000, 0x3C_0000, 14),
            "magdrop" => Self::simple(0x38_0000, 0x40_0000, 0x34_0000, 14),
            "magdropp" => Self::simple(0x68_0000, 0x78_0000, 0x4C_0000, 14),
            "hvysmsh" | "hvysmsha" | "hvysmshj" => Self {
                heavy: true,
                volley: false,
                common: 0x18_0000,
                effects: 0x14_0000,
                music: 0x16_0000,
                music_divider: 14,
            },
            "wcvol95" | "wcvol95j" | "wcvol95x" => Self {
                heavy: true,
                volley: true,
                common: 0x10_0000,
                effects: NOWHERE,
                music: NOWHERE,
                music_divider: 14,
            },
            // Mitchell's.
            _ => Self::simple(0x18_0000, 0x10_0000, 0x14_0000, 28),
        }
    }

    /// Where the 32-bit work RAM starts, and its size.
    const fn ram(&self) -> (u32, u32) {
        if self.volley {
            (0x13_0000, 0x8000)
        } else if self.heavy {
            (0x10_0000, 0x8000)
        } else {
            (0x20_1000, 0x1000)
        }
    }
}

/// Everything on the processor's bus.
struct Hw {
    map: Map,
    rom: Box<[u32; 0x4_0000]>,
    rom_mask: usize,
    /// 32-bit work RAM.
    ram: Ram<0x8000>,
    ram_base: u32,
    ram_len: u32,
    /// 16-bit main RAM.
    main: Box<[u16; 0x2000]>,
    sprites: Box<[u16; 0x800]>,
    palette: Box<[u32; 0x400]>,
    tiles: Deco16Ic,
    scroll: [Box<[u16; 0x800]>; 2],
    divider: Divider,
    eeprom: Eeprom93c46,
    vblank_irq: bool,
    effects: Adpcm,
    music: Adpcm,
    /// World Cup Volleyball '95 has a YMZ280B, and no MSM6295.
    pcm: Option<Pcm>,
    volume: u8,
    beam: Beam,
    /// The input words, high bits first on Heavy Smash.
    ports: [u32; 2],
    video: Video,
    render: bool,
    render_audio: bool,
}

/// What the picture is made with.
struct Video {
    chars: DecodedGfx,
    tiles: DecodedGfx,
    sprite_gfx: DecodedGfx,
    chip: DecoSpr,
    layer: Vec<u16>,
    layer_valid: bool,
    pens: Vec<[u16; WIDTH]>,
    picture: Picture,
}

impl Hw {
    fn catch_up_picture(&mut self, now: u64) {
        if self.render && !self.beam.in_vblank(now) {
            // This screen has no blank part in its lines: MAME's is 512 wide with 320 shown.
            let (line, along) = self.beam.position(now);
            let lines = self.video.picture.due(line, if along > 625 { 1000 } else { 0 });
            self.draw(lines);
        }
    }

    fn draw(&mut self, lines: std::ops::Range<usize>) {
        if lines.is_empty() {
            return;
        }
        let v = &mut self.video;
        if !v.layer_valid {
            // The program leaves what follows 1,280 words as it was.
            let list = if self.map.heavy { &self.sprites[..] } else { &self.sprites[..0x500] };
            v.chip.draw_list(&mut v.layer, WIDTH, TOP, &v.sprite_gfx, list, self.beam.odd());
            v.layer_valid = true;
        }
        let style = |pf: usize, priority, opaque| DecoLineStyle {
            gfx_8x8: &v.chars,
            gfx_16x16: &v.tiles,
            scroll: &self.scroll[pf][..],
            bank: u32::from(self.tiles.layers[pf].bankval & 0x70) << 8,
            depth: 4,
            base: (0, 0),
            priority,
            opaque,
        };
        // Colour bits 5 and 6: over all, under the front playfield, or under both. Heavy Smash draws
        // its front playfield after the sprites whatever they say.
        let under: [u8; 4] = if self.map.heavy { [4; 4] } else { [0, 4, 6, 6] };
        for y in lines {
            let raster = y as i32 + TOP;
            let mut line = Line::new(if self.map.heavy { BLACK } else { 0x100 });
            self.tiles.draw_line(1, raster, &style(1, 2, self.map.heavy), line.out(), |_, _| {});
            self.tiles.draw_line(0, raster, &style(0, 4, false), line.out(), |_, _| {});
            let sprites = &v.layer[y * WIDTH..][..WIDTH];
            for ((pen, pri), &s) in line.pens.iter_mut().zip(&line.pri).zip(sprites) {
                if s & 0xF != 0 && pri & under[usize::from(s >> 13 & 3)] == 0 {
                    *pen = 0x200 + (s >> 4 & 0x1F0) + (s & 0xF);
                }
            }
            v.pens[y] = line.pens;
        }
    }

    fn finish_picture(&mut self) {
        let rest = self.video.picture.rest();
        self.draw(rest);
        let mut colours = [0; 0x401];
        colours[..0x400].copy_from_slice(&*self.palette);
        for (y, pens) in self.video.pens.iter().enumerate() {
            for (out, &pen) in self.video.picture.line(y).iter_mut().zip(pens) {
                *out = (colours[usize::from(pen.min(BLACK))] | 0xFF00_0000).to_le_bytes();
            }
        }
    }

    fn run_sound(&mut self, now: u64) {
        let to = self.beam.ticks(now, CLOCK);
        if let Some(pcm) = &mut self.pcm {
            pcm.run_to(to, FULL, false, self.render_audio);
            return;
        }
        self.effects.run_to(to, linear(self.volume), self.render_audio);
        self.music.run_to(to, linear(self.volume), self.render_audio);
    }

    /// A read of the tilemap chip's window, the same on both kinds of board but for where its parts
    /// are.
    fn read_tiles(&self, at: usize) -> Option<u16> {
        let (control, map, scroll) = if self.map.heavy { (0, 1, 2) } else { (4, 5, 6) };
        Some(match (at >> 14, at >> 12 & 3) {
            (p, 0) if p == control => self.tiles.control_r(at & 7),
            (p, 0) if p == map => self.tiles.vram_r(0, at & 0x7FF),
            (p, 1) if p == map => self.tiles.vram_r(1, at & 0x7FF),
            (p, 0) if p == scroll => self.scroll[0][at & 0x7FF],
            (p, 1) if p == scroll => self.scroll[1][at & 0x7FF],
            _ => return None,
        })
    }

    fn write_tiles(&mut self, at: usize, data: u32, mask: u32, now: u64) {
        let (control, map, scroll) = if self.map.heavy { (0, 1, 2) } else { (4, 5, 6) };
        let (half, half_mask) = (data as u16, mask as u16);
        match (at >> 14, at >> 12 & 3) {
            (p, 0) if p == control => {
                self.catch_up_picture(now);
                self.tiles.control_w(at & 7, half, half_mask);
            }
            (p, 0) if p == map => self.tiles.vram_w(0, at & 0x7FF, half, half_mask),
            (p, 1) if p == map => self.tiles.vram_w(1, at & 0x7FF, half, half_mask),
            (p, 0) if p == scroll => merge16(&mut self.scroll[0][at & 0x7FF], data, mask),
            (p, 1) if p == scroll => merge16(&mut self.scroll[1][at & 0x7FF], data, mask),
            _ => {}
        }
    }

    fn eeprom_bits(&self, now: u64) -> (u32, u32) {
        (self.beam.in_vblank(now).into(), self.eeprom.output_at(now).into())
    }

    /// World Cup Volleyball '95's reads outside the tilemap chip's window.
    fn read_volley(&mut self, addr: u32, now: u64) -> u32 {
        let at = addr as usize >> 2;
        match addr {
            0x14_0000..=0x14_0003 => {
                let (vblank, data) = self.eeprom_bits(now);
                self.ports[0] | (vblank ^ 1) << 20 | data << 24
            }
            0x16_0000..=0x16_1FFF => 0xFFFF_0000 | u32::from(self.sprites[at & 0x7FF]),
            0x18_0000..=0x18_0FFF => u32::from(to_555(self.palette[at & 0x3FF])),
            0x1A_0000..=0x1A_0007 => {
                self.run_sound(now);
                self.pcm.as_mut().map_or(0, |pcm| pcm.read(at as u8 & 1).into())
            }
            _ => 0,
        }
    }

    /// World Cup Volleyball '95's writes outside the tilemap chip's window.
    fn write_volley(&mut self, addr: u32, data: u32, mask: u32, now: u64) {
        let at = addr as usize >> 2;
        match addr {
            0x15_0000..=0x15_0003 if mask & 0xFF != 0 => {
                self.eeprom.wire_at(data & 4 != 0, data & 2 != 0, data & 1 != 0, now);
            }
            0x16_0000..=0x16_1FFF => self.sprite_w(at, data, mask),
            0x18_0000..=0x18_0FFF => self.palette_w(at, data, mask),
            0x1A_0000..=0x1A_0007 if mask & 0xFF != 0 => {
                self.run_sound(now);
                if let Some(pcm) = &mut self.pcm {
                    pcm.write(at as u8 & 1, data as u8);
                }
            }
            _ => {}
        }
    }

    /// A write to a palette of 15-bit colours. The top bit, which no colour uses, is kept.
    fn palette_w(&mut self, at: usize, data: u32, mask: u32) {
        let cell = &mut self.palette[at & 0x3FF];
        let mut raw = to_555(*cell);
        merge16(&mut raw, data, mask);
        *cell = from_555(raw);
    }

    #[cold]
    fn read_io(&mut self, addr: u32, now: u64) -> u32 {
        const HIGH: u32 = 0xFFFF_0000;
        let map = self.map;
        if addr & !3 == map.effects || addr & !3 == map.music {
            self.run_sound(now);
            let chip = if addr & !3 == map.effects { &self.effects } else { &self.music };
            return u32::from(chip.read()) | if map.heavy { 0 } else { 0xFFFF_FF00 };
        }
        let in_window = addr.wrapping_sub(map.common);
        if map.volley && in_window >= 0x3_0000 {
            return self.read_volley(addr, now);
        }
        if map.heavy {
            let (vblank, data) = self.eeprom_bits(now);
            return match addr {
                _ if map.volley => {
                    self.read_tiles(in_window as usize >> 2).map_or(0, |v| HIGH | u32::from(v))
                }
                0x12_0000..=0x12_0003 => self.ports[0] | vblank << 20 | data << 24,
                0x1C_0000..=0x1C_0FFF => self.palette[addr as usize >> 2 & 0x3FF],
                0x1E_0000..=0x1E_1FFF => HIGH | u32::from(self.sprites[addr as usize >> 2 & 0x7FF]),
                _ if in_window < 0x3_0000 => {
                    self.read_tiles(in_window as usize >> 2).map_or(0, |v| HIGH | u32::from(v))
                }
                _ => 0,
            };
        }
        if addr & !3 == 0x20_0000 {
            let (vblank, data) = self.eeprom_bits(now);
            return self.ports[0] | vblank << 7 | data << 8;
        }
        if addr & !0x2FFF == 0x20_0000 && addr & 0x1000 != 0 {
            return word(&self.ram, addr & 0xFFF);
        }
        let at = in_window as usize >> 2;
        match in_window {
            0x0_0000..=0x0_7FFF => HIGH | u32::from(self.main[at & 0x1FFF]),
            0x1_0000..=0x1_1FFF => HIGH | u32::from(self.sprites[at & 0x7FF]),
            0x2_0000..=0x2_0FFF => HIGH | u32::from(to_555(self.palette[at & 0x3FF])),
            0x3_0000..=0x3_0003 => self.ports[1],
            0x4_0000..=0x6_FFFF => self.read_tiles(at).map_or(0xFFFF_FFFF, |v| HIGH | u32::from(v)),
            _ => 0xFFFF_FFFF,
        }
    }

    #[inline(never)]
    fn write_io(&mut self, addr: u32, data: u32, mask: u32, now: u64) {
        let map = self.map;
        if addr & !3 == map.effects || addr & !3 == map.music {
            if mask & 0xFF != 0 {
                self.run_sound(now);
                let effects = addr & !3 == map.effects;
                let chip = if effects { &mut self.effects } else { &mut self.music };
                chip.write(data as u8);
            }
            return;
        }
        let in_window = addr.wrapping_sub(map.common);
        let at = addr as usize >> 2;
        if map.volley {
            if in_window < 0x3_0000 {
                self.write_tiles(in_window as usize >> 2, data, mask, now);
            } else {
                self.write_volley(addr, data, mask, now);
            }
            return;
        }
        if map.heavy {
            match addr {
                0x12_0000..=0x12_0003 if mask & 0xFF != 0 => {
                    self.run_sound(now);
                    self.volume = !(data as u8);
                }
                0x12_0004..=0x12_0007 if mask & 0xFF != 0 => self.eeprom_w(data, now),
                0x12_000C..=0x12_000F => {
                    self.run_sound(now);
                    self.effects.set_bank(data as u8 & 1);
                }
                0x1C_0000..=0x1C_0FFF => {
                    let cell = &mut self.palette[at & 0x3FF];
                    *cell = merge(*cell, data, mask);
                }
                0x1E_0000..=0x1E_1FFF => self.sprite_w(at, data, mask),
                _ if in_window < 0x3_0000 => {
                    self.write_tiles(in_window as usize >> 2, data, mask, now);
                }
                _ => {}
            }
            return;
        }
        if addr & !0x2FFF == 0x20_0000 && addr & 0x1000 != 0 {
            let old = word(&self.ram, addr & 0xFFF);
            set_word(&mut self.ram, addr & 0xFFF, merge(old, data, mask));
            return;
        }
        let at = in_window as usize >> 2;
        match in_window {
            0x0_0000..=0x0_7FFF => merge16(&mut self.main[at & 0x1FFF], data, mask),
            0x1_0000..=0x1_1FFF => self.sprite_w(at, data, mask),
            0x2_0000..=0x2_0FFF => self.palette_w(at, data, mask),
            0x3_0000..=0x3_0003 => self.eeprom_w(data, now),
            0x4_0000..=0x6_FFFF => self.write_tiles(at, data, mask, now),
            _ => {}
        }
    }

    fn sprite_w(&mut self, at: usize, data: u32, mask: u32) {
        merge16(&mut self.sprites[at & 0x7FF], data, mask);
        self.video.layer_valid = false;
    }

    /// The EEPROM's lines and the music chip's bank.
    fn eeprom_w(&mut self, data: u32, now: u64) {
        self.run_sound(now);
        self.music.set_bank(data as u8 & 7);
        self.eeprom.wire_at(data & 0x40 != 0, data & 0x20 != 0, data & 0x10 != 0, now);
    }
}

/// A 15-bit colour, red lowest, as 24 bits: each 5 bits fill 8 with their top ones again. Bit 15 is
/// kept in bit 31.
#[must_use]
pub const fn from_555(raw: u16) -> u32 {
    let raw = raw as u32;
    let top = raw & 31 | (raw >> 5 & 31) << 8 | (raw >> 10 & 31) << 16;
    top << 3 | (top >> 2 & 0x07_0707) | raw >> 15 << 31
}

/// The 16 bits that [`from_555`] was given.
#[must_use]
pub const fn to_555(colour: u32) -> u16 {
    (colour >> 3 & 31 | colour >> 6 & 31 << 5 | colour >> 9 & 31 << 10 | colour >> 31 << 15) as u16
}

impl Bus for Hw {
    fn coprocessor(&mut self, op: u32, val: u32) -> Option<(u32, u8)> {
        self.divider.run(op, val)
    }

    #[inline(always)]
    fn read32(&mut self, addr: u32, now: u64) -> u32 {
        if addr < 0x10_0000 {
            return self.rom[addr as usize >> 2 & self.rom_mask];
        }
        let at = addr.wrapping_sub(self.ram_base);
        if at < self.ram_len {
            return word(&self.ram, at);
        }
        let at = addr.wrapping_sub(self.map.common);
        if at < 0x8000 && !self.map.heavy {
            return 0xFFFF_0000 | u32::from(self.main[at as usize >> 2 & 0x1FFF]);
        }
        self.read_io(addr, now)
    }

    #[inline(always)]
    fn read8(&mut self, addr: u32, now: u64) -> u8 {
        (self.read32(addr & !3, now) >> ((addr & 3) * 8)) as u8
    }

    #[inline(always)]
    fn write32(&mut self, addr: u32, val: u32, now: u64) {
        let at = addr.wrapping_sub(self.ram_base);
        if at < self.ram_len {
            set_word(&mut self.ram, at, val);
            return;
        }
        let at = addr.wrapping_sub(self.map.common);
        if at < 0x8000 && !self.map.heavy {
            self.main[at as usize >> 2 & 0x1FFF] = val as u16;
            return;
        }
        self.write_io(addr, val, u32::MAX, now);
    }

    #[inline(always)]
    fn write8(&mut self, addr: u32, val: u8, now: u64) {
        let at = addr.wrapping_sub(self.ram_base);
        if at < self.ram_len {
            self.ram[at as usize & 0x7FFF] = val;
        } else {
            let all = u32::from(val) * 0x0101_0101;
            self.write_io(addr & !3, all, 0xFF << ((addr & 3) * 8), now);
        }
    }

    #[inline(always)]
    fn fetch(&mut self, addr: u32) -> u32 {
        if addr < 0x10_0000 {
            self.rom[addr as usize >> 2 & self.rom_mask]
        } else {
            self.read32(addr, 0)
        }
    }

    #[inline(always)]
    fn irq(&self) -> bool {
        self.vblank_irq
    }

    /// The vertical blank holds the line only until it is answered.
    #[inline(always)]
    fn irq_taken(&mut self) {
        self.vblank_irq = false;
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        addr < 0x10_0000
            || addr.wrapping_sub(self.ram_base) < self.ram_len
            || (addr.wrapping_sub(self.map.common) < 0x8000 && !self.map.heavy)
    }
}

/// The board.
pub struct Deco156 {
    desc: &'static RomSetDesc,
    cpu: Arm26,
    hw: Hw,
    mixer: AudioMixer,
    levels: [i32; 2],
    config: DriverConfig,
}

/// Puts a music ROM's bytes in order: address line 0 of the chip is line 20 of the ROM.
#[must_use]
pub fn descramble_sound(rom: &[u8]) -> Vec<u8> {
    let mut out = vec![0; rom.len()];
    for (x, &b) in rom.iter().enumerate() {
        let to = (x & !0x1F_FFFF) | (x >> 1 & 0xF_FFFF) | (x & 1) << 20;
        if let Some(cell) = out.get_mut(to) {
            *cell = b;
        }
    }
    out
}

impl Deco156 {
    /// Puts the board together from `set`'s ROMs.
    ///
    /// # Errors
    /// When a region is missing.
    pub fn new(set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let map = Map::of(set.desc.shortname);
        let main = set.require_region("maincpu")?;
        let mut rom = arm::program::<0x4_0000>(main);
        let words = main.len() / 4;
        let plain = decrypt_156(&rom[..words]);
        rom[..words].copy_from_slice(&plain);
        let mut tiles = set.require_region("tiles")?.to_vec();
        if tiles.len() == 0x20_0000 {
            // One ROM whose middle quarters are the other way round.
            super::fghthist::swap_middle(&mut tiles);
        }
        deco56_decrypt_gfx(&mut tiles);
        let names = match (map.heavy, map.volley) {
            (_, true) => ["ymz", "ymz"],
            (true, _) => ["oki1", "oki2"],
            _ => ["okisfx", "okimusic"],
        };
        let music = descramble_sound(set.require_region(names[1])?);
        let mut chip = DecoSpr::new();
        (chip.raw_shift, chip.flip_screen) = (8, true);
        let mut eeprom = arm::eeprom(CLOCK);
        if let Some(kept) = set.region("eeprom") {
            eeprom.load(kept);
        }
        let (ram_base, ram_len) = map.ram();
        let blank = Blank::Micros(if map.heavy { 529 } else { 800 });
        let mut board = Self {
            desc: set.desc,
            cpu: arm::cpu(),
            hw: Hw {
                map,
                rom,
                rom_mask: words - 1,
                ram: arm::ram(),
                ram_base,
                ram_len,
                main: Box::new([0; 0x2000]),
                sprites: Box::new([0xFFFF; 0x800]),
                palette: Box::new([0; 0x400]),
                tiles: Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, 0x00, 0x10),
                scroll: [Box::new([0; 0x800]), Box::new([0; 0x800])],
                divider: Divider::default(),
                eeprom,
                vblank_irq: false,
                effects: Adpcm::new(set.require_region(names[0])?, 28),
                music: Adpcm::new(&music, map.music_divider),
                pcm: map.volley.then(|| Pcm::new(music, 2)),
                volume: 255,
                beam: Beam::new(CLOCK, (58, 1), 256, VBLANK, blank),
                ports: [u32::MAX; 2],
                video: Video {
                    chars: decode_pairs(&tiles, 2, 8),
                    tiles: decode_pairs(&tiles, 2, 16),
                    sprite_gfx: decode_pairs(set.require_region("sprites")?, 2, 16),
                    chip,
                    layer: vec![0; WIDTH * HEIGHT],
                    layer_valid: false,
                    pens: vec![[0; WIDTH]; HEIGHT],
                    picture: Picture::default(),
                },
                render: true,
                render_audio: true,
            },
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            levels: if map.heavy { [1.0, 0.35] } else { [0.6, 0.2] }.map(level),
            config: *config,
        };
        board.apply_config(config);
        board.reset();
        Ok(board)
    }

    fn set_inputs(&mut self, input: &FrameInput) {
        let mut system = inputs::coins(input, 2);
        system = inputs::low(system, 2, inputs::service(input));
        system = inputs::low(system, 3, inputs::test(input));
        let sticks = u32::from(inputs::sticks(input, 0, 3, true));
        self.hw.ports = if self.hw.map.heavy {
            [u32::from(system & 0xFEEF) << 16 | sticks, 0]
        } else {
            [0xFFFF_0000 | u32::from(system & 0xF), 0xFFFF_0000 | sticks]
        };
    }
}

impl ArcadeDriver for Deco156 {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let sound = if self.hw.map.volley { "YMZ280B" } else { "2x MSM6295" };
        format!("Data East 156 (ARM, 28 MHz), {sound}, 141, 52")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.set_inputs(input);
        let hw = &mut self.hw;
        (hw.render, hw.render_audio) = (render_video, render_audio);
        hw.video.layer_valid = false;
        if hw.beam.begin() {
            hw.vblank_irq = true;
        }
        arm::run(&mut self.cpu, hw, hw.beam.vblank_end());
        hw.vblank_irq = false;
        arm::run(&mut self.cpu, hw, hw.beam.end());
        if render_video {
            hw.finish_picture();
        }
        hw.run_sound(hw.beam.end());
        self.mixer.begin_frame(hw.beam.samples(DEFAULT_SAMPLE_RATE));
        if let Some(pcm) = &mut hw.pcm {
            pcm.mix(&mut self.mixer, 256);
        } else {
            hw.effects.mix(&mut self.mixer, self.levels[0]);
            hw.music.mix(&mut self.mixer, self.levels[1]);
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        let hw = &mut self.hw;
        hw.ram.fill(0);
        hw.main.fill(0);
        // As MAME leaves it: a list of sprites that are not seen.
        hw.sprites.fill(if hw.map.heavy { 0 } else { 0xFFFF });
        hw.palette.fill(0);
        hw.tiles.reset();
        hw.scroll.iter_mut().for_each(|s| s.fill(0));
        hw.eeprom.power_on();
        hw.divider = Divider::default();
        (hw.vblank_irq, hw.volume) = (false, 255);
        hw.effects.reset();
        hw.music.reset();
        if let Some(pcm) = &mut hw.pcm {
            pcm.reset();
        }
        hw.beam.reset();
        self.cpu = arm::cpu();
        self.cpu.set_idle_skip(self.config.cpu != CpuMode::Plain);
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.hw.video.picture.frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.hw.beam.percent = config.cpu_speed_percent.clamp(25, 400);
        self.cpu.set_idle_skip(config.cpu != CpuMode::Plain);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"D156", 1, |io, _| {
            self.cpu.state(io);
            let hw = &mut self.hw;
            io.bytes(&mut hw.ram[..hw.ram_len as usize]);
            u16::states(&mut hw.main[..], io);
            u16::states(&mut hw.sprites[..], io);
            u32::states(&mut hw.palette[..], io);
            hw.tiles.state(io);
            hw.scroll.iter_mut().for_each(|s| u16::states(&mut s[..], io));
            hw.divider.state(io);
            hw.eeprom.state(io);
            hw.vblank_irq.state(io);
            if let Some(pcm) = &mut hw.pcm {
                pcm.state(io);
            } else {
                hw.effects.state(io);
                hw.music.state(io);
            }
            hw.volume.state(io);
            hw.beam.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.hw.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.hw.eeprom.load(data);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        let len = self.hw.ram_len as usize;
        Some(&mut self.hw.ram[..len])
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        match self.desc.canonical_parent() {
            "osman" => vec![
                ("Left stick, D-pad", "move"),
                ("A", "attack"),
                ("B", "jump"),
                ("X", "special attack"),
            ],
            "chainrec" => {
                vec![("Left stick, D-pad", "move"), ("A", "pull drops"), ("B", "throw drops")]
            }
            _ => standard_hints(self.desc.buttons),
        }
    }
}

/// Creates a board of either kind.
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Deco156::new(set, config)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_15_bit_colour_reads_back_as_written() {
        assert_eq!(from_555(0x7FFF), 0x00FF_FFFF);
        assert_eq!(from_555(1), 0x08);
        assert!((0..=u16::MAX).all(|c| to_555(from_555(c)) == c));
    }

    #[test]
    fn music_bytes_alternate_between_the_rom_s_halves() {
        let rom: Vec<u8> = (0..0x20_0000u32).map(|i| (i ^ i >> 8) as u8).collect();
        let out = descramble_sound(&rom);
        assert_eq!((out[0], out[1], out[0x10_0000]), (rom[0], rom[2], rom[1]));
    }
}
