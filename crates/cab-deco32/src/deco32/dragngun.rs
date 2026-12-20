//! Dragon Gun and Locked 'n Loaded (boards DE-0359 and DE-0420): an ARM behind Data East's 101 at
//! 7 MHz, the 146 for inputs and commands, two 74 tilemap chips and Namco's C355 for zooming
//! sprites, with two light guns. Dragon Gun's board adds a third MSM6295 for a speaker at the guns and
//! an Intel i750 for films. The i750 and its films are not here, as they are not in MAME: it answers as
//! if it decoded each picture at once, and the game goes on behind a film that is not seen.
//!
//! From MAME 0.289's `dragngun.cpp`, `deco16ic.cpp`, `deco146.cpp`, `deco_irq.cpp`, `lc7535.cpp` and
//! `namco_c355spr.cpp` (BSD-3-Clause, Bryan McPhail, Charles MacDonald, David Haywood, Dirk Best,
//! Phil Stroffolino).

use cab_board::{ArcadeDriver, ControlHint, CpuMode, DriverConfig, FrameInput, VideoFrame, gun};
use cab_dataeast::dataeast::shared::{
    Deco16Ic, Deco16Size, DecoLineStyle, DecoProtChip, DecodedGfx, deco74_decrypt_gfx,
};
use cab_namco32::namco32::c116::ClipRect;
use cab_namco32::namco32::c355::NamcoC355;
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_arm26::{Arm26, Bus};
use forge_eeprom::microwire16::Eeprom93c46;
use forge_state::{StateIo, Stateful};

use super::arm::{self, Ram, merge, set_word, word};
use super::beam::{Beam, Blank};
use super::inputs;
use super::lc7535::Lc7535;
use super::raster::Raster;
use super::sound::{Adpcm, CRYSTAL, FULL, Sound, level, linear};
use super::video::{HEIGHT, Line, Picture, ScrollRam, TOP, WIDTH, decode_pairs};

/// Driver ID of Dragon Gun.
pub const DRAGNGUN_ID: &str = "deco32_dragngun";
/// Driver ID of Locked 'n Loaded.
pub const LOCKLOAD_ID: &str = "deco32_lockload";

/// The processor's clock, which is the pixel clock too.
const CLOCK: u64 = 7_000_000;
/// The raster line where vertical blank starts.
const VBLANK: u32 = 248;
/// The priority of the text, which is over the sprites.
const TEXT: u8 = 8;
/// The alpha that marks a pixel of the text until the sprites are in.
const TEXT_ALPHA: u8 = 0xFE;

/// What Locked 'n Loaded's boards count at the left and the right edge of the picture, and at its top
/// and bottom. These are the points that its program has the guns adjusted to out of the box.
const COLUMNS: (u16, u16) = (40, 342);
const LINES: (i32, i32) = (8, 247);

/// What Dragon Gun's i750 writes to the lowest byte of `$1000100` once its program runs.
const FILMS_UP: u32 = 8;

/// How a board is wired.
#[derive(Clone, Copy, Debug)]
struct Wiring {
    /// Dragon Gun's board: a HuC6280, the third MSM6295 and the volume chips, a converter for the
    /// guns, the i750.
    dragon: bool,
    /// Locked 'n Loaded's program: a narrow back playfield, and the guns on the processor's bus.
    locked: bool,
}

impl Wiring {
    fn of(name: &str) -> Self {
        Self { dragon: name != "lockload" && name != "gunhard", locked: !name.starts_with('d') }
    }
}

/// Everything on the processor's bus.
struct Hw {
    wiring: Wiring,
    rom: Box<[u32; 0x8_0000]>,
    ram: Ram<0x2_0000>,
    /// The sprite list, and the chip's copy of it.
    sprites: Box<[u32; 0x800]>,
    shown: Box<[u32; 0x800]>,
    /// The sprite chip's memory at `$200000` to `$22FFFF`, the list apart.
    sprite_ram: Box<[u32; 0xC000]>,
    sprite_bank: u32,
    /// The palette as written, and as copied to the screen.
    palette: Box<[u32; 0x800]>,
    pens: Box<[u32; 0x800]>,
    tiles: [Deco16Ic; 2],
    scroll: [ScrollRam; 4],
    irq: Raster,
    prot: DecoProtChip,
    eeprom: Eeprom93c46,
    sound: Sound,
    /// The speaker at the guns.
    gun_sound: GunSound,
    /// The i750's memory at `$1000000` and `$10B0000`, and its films.
    film_ram: Vec<u32>,
    films: Vec<u32>,
    beam: Beam,
    /// The input words at the 146's ports A, B and C, and the byte at `$440000`.
    ports: [u16; 3],
    switches: u32,
    /// Each gun's aim across and down, and the one that the converter was asked for.
    aim: [[u8; 2]; 2],
    channel: u8,
    /// The column counter where each gun last saw the beam, on Locked 'n Loaded's boards.
    columns: [u16; 2],
    video: Video,
    render: bool,
}

/// The third MSM6295 and the volume chips. The program plays its samples at the guns' own
/// speaker or through the cabinet's.
struct GunSound {
    chip: Adpcm,
    /// The cabinet's volume and the guns'.
    volumes: [Lc7535; 2],
    cabinet: bool,
    /// What the program sets the two volumes to out of the box, in decibels.
    stock: [i32; 2],
    render: bool,
}

impl GunSound {
    /// The volume that chip `n` is set to. It comes before an amplifier whose gain is not known: the
    /// stock settings are given the levels that MAME gives Dragon Gun's.
    fn volume(&self, n: usize) -> u32 {
        let Some(db) = self.volumes[n].decibels() else { return 0 };
        let gain = [0.745, 0.633][n] * 10f64.powf(f64::from(db - self.stock[n]) / 20.0);
        (f64::from(FULL) * gain).round() as u32
    }

    fn run_to(&mut self, at: u64) {
        let volume = self.volume(usize::from(!self.cabinet));
        self.chip.run_to(at, volume, self.render);
    }
}

/// What the picture is made with.
struct Video {
    chars: DecodedGfx,
    tiles: DecodedGfx,
    back: DecodedGfx,
    /// The sprites' pixels, 256 bytes a tile.
    sprites: Vec<u8>,
    chip: NamcoC355,
    picture: Picture,
}

impl Hw {
    /// Draws the lines that the beam has passed, before something they depend on changes.
    fn catch_up_picture(&mut self, now: u64) {
        if self.render && !self.beam.in_vblank(now) {
            let (line, along) = self.beam.position(now);
            let lines = self.video.picture.due(line, along);
            self.draw(lines);
        }
    }

    /// Draws the playfields of `lines`.
    fn draw(&mut self, lines: std::ops::Range<usize>) {
        let flip = self.tiles[0].flip_screen();
        let v = &mut self.video;
        let front = DecoLineStyle {
            gfx_8x8: &v.chars,
            gfx_16x16: &v.tiles,
            scroll: &[],
            bank: 0,
            depth: 4,
            base: (0, 0),
            priority: 0,
            opaque: false,
        };
        for y in lines {
            let raster = if flip { HEIGHT - 1 - y } else { y } as i32 + TOP;
            let mut line = Line::new(0x400);
            for k in [1, 0] {
                let layer = &self.tiles[1].layers[k];
                let style = DecoLineStyle {
                    gfx_16x16: &v.back,
                    scroll: self.scroll[2 + k].words(),
                    bank: if k == 0 { u32::from(layer.bankval & !0x1F) << 7 } else { 0 },
                    depth: if layer.is_8x8() { 4 } else { 8 },
                    priority: 2 - k as u8,
                    ..front
                };
                self.tiles[1].draw_line(k, raster, &style, line.out(), |_, _| {});
            }
            for k in [1, 0] {
                let style = DecoLineStyle {
                    scroll: self.scroll[k].words(),
                    bank: u32::from(self.tiles[0].layers[k].bankval & !0xF) << 8,
                    priority: if k == 0 { TEXT } else { 4 },
                    ..front
                };
                self.tiles[0].draw_line(k, raster, &style, line.out(), |_, _| {});
            }
            if flip {
                line.pens.reverse();
                line.pri.reverse();
            }
            let out = v.picture.line(y).iter_mut();
            for ((out, &pen), &pri) in out.zip(&line.pens).zip(&line.pri) {
                let [r, g, b, _] = self.pens[usize::from(pen & 0x7FF)].to_le_bytes();
                *out = [r, g, b, if pri & TEXT != 0 { TEXT_ALPHA } else { 0xFF }];
            }
        }
    }

    /// Finishes the frame's picture: the sprites are drawn into a whole frame.
    fn finish_picture(&mut self) {
        let rest = self.video.picture.rest();
        self.draw(rest);
        self.sprite_lists();
        let odd = self.beam.odd();
        let bank = self.sprite_bank;
        let v = &mut self.video;
        v.chip.prepare_frame(
            &v.sprites,
            ClipRect { min_x: 0, max_x: WIDTH as i32 - 1, min_y: TOP, max_y: 247 },
            // Bit 7 shows a sprite in every second frame.
            |palette| (palette & 0x80 == 0 || !odd).then_some(7),
            |tile| sprite_tile(tile, bank),
        );
        let pixels = v.chip.pixels().as_chunks::<WIDTH>().0[TOP as usize..].iter();
        for (y, sprites) in (0..HEIGHT).zip(pixels) {
            for (out, &s) in v.picture.line(y).iter_mut().zip(sprites) {
                if s != 0xFFFF && out[3] != TEXT_ALPHA {
                    *out = self.pens[usize::from(s & 0x1FF)].to_le_bytes();
                }
                out[3] = 0xFF;
            }
        }
    }

    /// Hands the sprite chip its memory as Namco's boards have it.
    fn sprite_lists(&mut self) {
        let to = &mut self.video.chip.spriteram[0];
        let mut copy = |at: usize, from: &[u32]| {
            for (to, &from) in to[at..].iter_mut().zip(from) {
                *to = from as u16;
            }
        };
        let from = &self.sprite_ram;
        copy(0, &self.shown[..]);
        copy(0x1000, &from[0xA000..0xA100]);
        copy(0x1200, &from[0x1200..0x1400]);
        // Two banks of 256 formats, then two of 8,192 tiles.
        for k in 0..4 {
            copy(0x2000 + k * 0x400, &from[0x2000..0x2400]);
            copy(0x3000 + k * 0x400, &from[0x3000..0x3400]);
        }
        copy(0x4000, &from[0x4000..0x8000]);
    }

    #[cold]
    fn read_io(&mut self, addr: u32, now: u64) -> u32 {
        let at = (addr as usize) >> 2;
        let half = |v: u16| u32::from(v) | 0xFFFF_0000;
        match addr {
            0x12_0000..=0x12_7FFF => {
                let [a, mut b, c] = self.ports;
                if self.beam.in_vblank(now) {
                    b |= 8;
                }
                u32::from(self.prot.read_data((at as u16 & 0x1FFF) << 1 & 0x7FF, a, b, c).0)
            }
            0x12_8000..=0x12_800F => u32::from(self.irq.read(at, &self.beam, now)),
            0x13_0000..=0x13_1FFF => self.palette[at & 0x7FF],
            0x17_0000..=0x17_0007 if self.wiring.locked => {
                let player = at & 1;
                let buttons = u32::from(self.ports[0]) >> (4 + 8 * player) & 3;
                let seen = u32::from(self.irq.gun_seen(player));
                // Bit 16 tells the program which board it is on.
                let board = if self.wiring.dragon { 0xFFE_F000 } else { 0xFFF_F000 };
                board | seen << 11 | buttons << 9 | u32::from(self.columns[player])
            }
            0x18_0000..=0x18_001F => half(self.tiles[0].control_r(at & 7)),
            0x19_0000..=0x19_1FFF => half(self.tiles[0].vram_r(0, at & 0x7FF)),
            0x19_4000..=0x19_5FFF => half(self.tiles[0].vram_r(1, at & 0x7FF)),
            0x1A_0000..=0x1A_3FFF => self.scroll[0].read(at),
            0x1A_4000..=0x1A_5FFF => self.scroll[1].read(at),
            0x1C_0000..=0x1C_001F => half(self.tiles[1].control_r(at & 7)),
            0x1D_0000..=0x1D_1FFF => half(self.tiles[1].vram_r(0, at & 0x7FF)),
            0x1D_4000..=0x1D_5FFF => half(self.tiles[1].vram_r(1, at & 0x7FF)),
            0x1E_0000..=0x1E_3FFF => self.scroll[2].read(at),
            0x1E_4000..=0x1E_5FFF => self.scroll[3].read(at),
            0x22_0000..=0x22_1FFF => self.sprites[at & 0x7FF],
            0x20_0000..=0x22_FFFF => self.sprite_ram[at & 0xFFFF],
            0x40_0000..=0x40_0003 if self.wiring.dragon => {
                self.gun_sound.run_to(self.beam.ticks(now, CRYSTAL));
                u32::from(self.gun_sound.chip.read())
            }
            0x42_0000..=0x42_0003 => 0xFE | u32::from(self.eeprom.output_at(now)),
            0x43_8000..=0x43_8003 if self.wiring.dragon => match self.channel {
                n @ 4..=7 => u32::from(self.aim[usize::from(n & 1)][usize::from(n >> 1 & 1)]),
                _ => 0,
            },
            0x44_0000..=0x44_0003 => self.switches & !u32::from(self.beam.in_vblank(now)),
            // The i750 counts the film pictures that it has decoded, and the program how many it has
            // taken: one is always ready.
            0x100_0000..=0x100_0003 if self.wiring.dragon => u32::MAX,
            0x100_0100..=0x100_7FFF => self.film_ram[at & 0x1FFF],
            0x10B_0000..=0x10B_01FF => self.film_ram[0x2000 | at & 0x7F],
            0x140_0000..=0x1FF_FFFF => self.films.get(at & 0x3F_FFFF).copied().unwrap_or(0),
            _ => 0,
        }
    }

    #[inline(never)]
    fn write_io(&mut self, addr: u32, data: u32, mask: u32, now: u64) {
        let at = (addr as usize) >> 2;
        let (half, half_mask) = (data as u16, mask as u16);
        match addr {
            0x12_0000..=0x12_7FFF if half_mask != 0 => {
                let at = (at as u16 & 0x1FFF) << 1 & 0x7FF;
                if let (_, Some(command)) = self.prot.write_data(at, half, half_mask) {
                    self.sound.command(command, self.beam.ticks(now, CRYSTAL));
                }
            }
            0x12_8000..=0x12_800F if mask & 0xFF != 0 => self.irq.write(at, data as u8),
            0x13_0000..=0x13_1FFF => {
                let cell = &mut self.palette[at & 0x7FF];
                *cell = merge(*cell, data, mask);
            }
            0x13_8008..=0x13_800B => {
                self.catch_up_picture(now);
                self.pens.copy_from_slice(&self.palette[..]);
            }
            0x17_8008..=0x17_800F if self.wiring.locked => self.irq.answer_gun(at & 1),
            // The program has loaded the i750 and lets it run: it reports that it is up.
            0x17_0100..=0x17_0103 if self.wiring.dragon && data & 1 == 0 => {
                self.film_ram[0x40] = merge(self.film_ram[0x40], FILMS_UP, 0xFF);
            }
            0x18_0000..=0x18_001F | 0x1C_0000..=0x1C_001F => {
                self.catch_up_picture(now);
                self.tiles[addr as usize >> 18 & 1].control_w(at & 7, half, half_mask);
            }
            0x19_0000..=0x19_1FFF => self.tiles[0].vram_w(0, at & 0x7FF, half, half_mask),
            0x19_4000..=0x19_5FFF => self.tiles[0].vram_w(1, at & 0x7FF, half, half_mask),
            0x1A_0000..=0x1A_3FFF => self.scroll[0].write(at, data, mask),
            0x1A_4000..=0x1A_5FFF => self.scroll[1].write(at, data, mask),
            0x1D_0000..=0x1D_1FFF => self.tiles[1].vram_w(0, at & 0x7FF, half, half_mask),
            0x1D_4000..=0x1D_5FFF => self.tiles[1].vram_w(1, at & 0x7FF, half, half_mask),
            0x1E_0000..=0x1E_3FFF => self.scroll[2].write(at, data, mask),
            0x1E_4000..=0x1E_5FFF => self.scroll[3].write(at, data, mask),
            0x22_0000..=0x22_1FFF => {
                let cell = &mut self.sprites[at & 0x7FF];
                *cell = merge(*cell, data, mask);
            }
            0x20_0000..=0x22_FFFF => {
                let cell = &mut self.sprite_ram[at & 0xFFFF];
                *cell = merge(*cell, data, mask);
            }
            0x23_0000..=0x23_0003 => {
                self.shown.copy_from_slice(&self.sprites[..]);
                self.sprites.fill(0);
            }
            0x40_0000..=0x40_0003 if self.wiring.dragon && mask & 0xFF != 0 => {
                self.gun_sound.run_to(self.beam.ticks(now, CRYSTAL));
                self.gun_sound.chip.write(data as u8);
            }
            0x41_0000..=0x41_0003 if mask & 0xFF != 0 => {
                let ticks = self.beam.ticks(now, CRYSTAL);
                if !self.wiring.dragon {
                    self.sound.set_volume(linear(!data as u8), ticks);
                    return;
                }
                let g = &mut self.gun_sound;
                g.run_to(ticks);
                let [main, guns] = &mut g.volumes;
                guns.wire(data & 4 != 0, data & 2 != 0, data & 1 != 0);
                if main.wire(data & 4 != 0, data & 2 != 0, data & 1 != 0) {
                    self.sound.set_volume(g.volume(0), ticks);
                }
            }
            0x41_8000..=0x41_8003 if self.wiring.dragon => {
                self.gun_sound.run_to(self.beam.ticks(now, CRYSTAL));
                self.gun_sound.cabinet = data & 1 != 0;
            }
            0x42_0000..=0x42_0003 if mask & 0xFF != 0 => {
                self.eeprom.wire_at(data & 4 != 0, data & 2 != 0, data & 1 != 0, now);
            }
            0x43_0000..=0x43_001F if self.wiring.dragon => self.channel = at as u8 & 7,
            0x50_0000..=0x50_0003 => self.sprite_bank = data,
            0x100_0100..=0x100_7FFF => {
                let cell = &mut self.film_ram[at & 0x1FFF];
                *cell = merge(*cell, data, mask);
            }
            0x10B_0000..=0x10B_01FF => {
                let cell = &mut self.film_ram[0x2000 | at & 0x7F];
                *cell = merge(*cell, data, mask);
            }
            _ => {}
        }
    }
}

/// The sprite ROMs' tile for `tile` of the list: bits 12 and 13 choose one of four banks in
/// `banks`. The boards have the ROMs' halves the other way round than the tiles count.
fn sprite_tile(tile: u16, banks: u32) -> usize {
    let bank = banks >> ((tile >> 12 & 3) * 4) & 15;
    let bank = if matches!(bank >> 2, 0 | 3) { bank ^ 12 } else { bank };
    usize::from(tile & 0xFFF) | (bank as usize) << 12
}

impl Bus for Hw {
    #[inline(always)]
    fn read32(&mut self, addr: u32, now: u64) -> u32 {
        match addr >> 17 {
            0..=7 => self.rom[addr as usize >> 2 & 0x3_FFFF],
            8 => word(&self.ram, addr),
            0x18..=0x1F => self.rom[0x4_0000 | addr as usize >> 2 & 0x3_FFFF],
            _ => self.read_io(addr, now),
        }
    }

    #[inline(always)]
    fn read8(&mut self, addr: u32, now: u64) -> u8 {
        (self.read32(addr & !3, now) >> ((addr & 3) * 8)) as u8
    }

    #[inline(always)]
    fn write32(&mut self, addr: u32, val: u32, now: u64) {
        match addr >> 17 {
            8 => set_word(&mut self.ram, addr, val),
            _ => self.write_io(addr, val, u32::MAX, now),
        }
    }

    #[inline(always)]
    fn write8(&mut self, addr: u32, val: u8, now: u64) {
        match addr >> 17 {
            8 => self.ram[addr as usize & 0x1_FFFF] = val,
            _ => {
                let all = u32::from(val) * 0x0101_0101;
                self.write_io(addr & !3, all, 0xFF << ((addr & 3) * 8), now);
            }
        }
    }

    #[inline(always)]
    fn fetch(&mut self, addr: u32) -> u32 {
        if addr < 0x10_0000 {
            self.rom[addr as usize >> 2 & 0x3_FFFF]
        } else {
            self.read32(addr, 0)
        }
    }

    #[inline(always)]
    fn irq(&self) -> bool {
        self.irq.line()
    }

    #[inline(always)]
    fn wants_stop(&self) -> bool {
        self.irq.replan
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        matches!(addr >> 17, 0..=8 | 0x18..=0x1F)
    }
}

/// The board.
pub struct Dragngun {
    desc: &'static RomSetDesc,
    cpu: Arm26,
    hw: Hw,
    mixer: AudioMixer,
    config: DriverConfig,
}

impl Dragngun {
    /// Puts the board together from `set`'s ROMs.
    ///
    /// # Errors
    /// When a region is missing.
    pub fn new(set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let name = set.desc.shortname;
        let wiring = Wiring::of(name);
        let decrypted = |name: &str| -> Result<Vec<u8>, String> {
            let mut rom = set.require_region(name)?.to_vec();
            deco74_decrypt_gfx(&mut rom);
            Ok(rom)
        };
        let tiles1 = decrypted("tiles1")?;
        // Each ROM holds quarters of 256 KiB, each a pair of planes of the same tiles.
        let packed = set.require_region("tiles3")?;
        let mut tiles3 = vec![0; packed.len()];
        let blocks = packed.len() >> 20;
        for (n, part) in packed.as_chunks::<0x4_0000>().0.iter().enumerate() {
            let to = (n & 3) * blocks + n / 4;
            tiles3[to << 18..][..0x4_0000].copy_from_slice(part);
        }
        deco74_decrypt_gfx(&mut tiles3);
        let mut tiles2 = decrypted("tiles2")?;
        if !wiring.locked {
            tiles2[0x8_0000..0x9_0000].copy_from_slice(&tiles1[..0x1_0000]);
            tiles2[0x11_0000..].copy_from_slice(&tiles1[0x1_0000..]);
        }
        let packed = set.require_region("c355spr")?;
        let packed = &packed[..packed.len() / 2];
        let mut sprites = Vec::with_capacity(packed.len() * 2);
        sprites.extend(packed.iter().map(|b| b >> 4));
        sprites.extend(packed.iter().map(|b| b & 15));
        let mut chip = NamcoC355::new(WIDTH, 248, 0, [0, 0], 0, true);
        (chip.colors, chip.color_shift, chip.transpen) = (32, 4, 15);
        let size = if wiring.locked { Deco16Size::Size32x32 } else { Deco16Size::Size64x32 };
        let mut back = Deco16Ic::new(size, size, 4, 4);
        (back.layers[0].colour_mask, back.layers[1].colour_mask) = (3, 3);
        let mut prot = DecoProtChip::new_deco146();
        prot.set_interface_scramble_reverse();
        let samples = [set.require_region("oki1")?, set.require_region("oki2")?];
        let films = set.region("dvi").unwrap_or(&[]).as_chunks::<4>().0;
        let mut board = Self {
            desc: set.desc,
            cpu: arm::cpu(),
            hw: Hw {
                wiring,
                rom: arm::program(set.require_region("maincpu")?),
                ram: arm::ram(),
                sprites: Box::new([0; 0x800]),
                shown: Box::new([0; 0x800]),
                sprite_ram: Box::new([0; 0xC000]),
                sprite_bank: 0,
                palette: Box::new([0; 0x800]),
                pens: Box::new([0; 0x800]),
                tiles: [
                    Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, 0x20, 0x30),
                    back,
                ],
                scroll: [0x1000, 0x800, 0x1000, 0x800].map(ScrollRam::new),
                irq: Raster::default(),
                prot,
                eeprom: arm::eeprom(CLOCK),
                sound: Sound::new(
                    wiring.dragon,
                    set.require_region("audiocpu")?,
                    samples,
                    [0.42, 1.0, 0.35],
                ),
                gun_sound: GunSound {
                    chip: Adpcm::new(set.region("oki3").unwrap_or(&[0; 4]), 32),
                    volumes: [Lc7535::new(8), Lc7535::new(9)],
                    cabinet: false,
                    stock: [if wiring.locked { -20 } else { -25 }, -36],
                    render: true,
                },
                film_ram: vec![0; 0x2080],
                films: films.iter().map(|b| u32::from_le_bytes(*b)).collect(),
                beam: Beam::new(CLOCK, (CLOCK, 442 * 274), 274, VBLANK, Blank::Lines(34)),
                ports: [0xFFFF; 3],
                switches: 0xFF,
                aim: [[0x80; 2]; 2],
                channel: 0,
                columns: [COLUMNS.0; 2],
                video: Video {
                    chars: decode_pairs(&tiles1, 2, 8),
                    tiles: decode_pairs(&tiles2, 2, 16),
                    back: decode_pairs(&tiles3, 4, 16),
                    sprites,
                    chip,
                    picture: Picture::default(),
                },
                render: true,
            },
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            config: *config,
        };
        board.apply_config(config);
        board.reset();
        Ok(board)
    }

    fn set_inputs(&mut self, input: &FrameInput) {
        let hw = &mut self.hw;
        let mut a = 0xFFFF;
        for p in 0..2 {
            let g = &input.guns[p];
            a = inputs::low(a, 4 + 8 * p as u32, g.trigger(false));
            a = inputs::low(a, 5 + 8 * p as u32, g.second);
            a = inputs::low(a, 7 + 8 * p as u32, input.pads[p].has(cab_board::ArcadePad::START));
            hw.aim[p] = [g.scale_x(0, 255) as u8, g.scale_y(0, 255) as u8];
            if hw.wiring.locked {
                let seen = !g.off_screen;
                hw.irq.aim_gun(p, seen.then(|| g.scale_y(LINES.0, LINES.1) as u32));
                hw.columns[p] = g.scale_x(COLUMNS.0.into(), COLUMNS.1.into()) as u16;
            }
        }
        let b = inputs::low(inputs::coins(input, 2), 2, inputs::service(input)) & !8;
        (hw.ports[0], hw.ports[1]) = (a, b);
        hw.switches = if inputs::test(input) { 0xFB } else { 0xFF };
    }
}

impl ArcadeDriver for Dragngun {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.hw.wiring.dragon {
            "Data East 101 (ARM, 7 MHz), HuC6280, YM2151, 3x MSM6295, DECO 146, 2x 74, C355".into()
        } else {
            "Data East 101 (ARM, 7 MHz), Z80, YM2151, 2x MSM6295, DECO 146, 2x 74, C355".into()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.set_inputs(input);
        let hw = &mut self.hw;
        hw.render = render_video;
        hw.sound.set_render(render_audio);
        hw.gun_sound.render = render_audio;
        if hw.beam.begin() {
            hw.irq.vblank();
        }
        loop {
            hw.irq.replan = false;
            let (at, line) = hw.irq.next_event(&hw.beam, self.cpu.cycles());
            arm::run(&mut self.cpu, hw, at);
            if self.cpu.cycles() < at {
                continue;
            }
            if !line {
                break;
            }
            hw.irq.event(&hw.beam, at);
        }
        if render_video {
            hw.finish_picture();
        }
        self.mixer.begin_frame(hw.beam.samples(DEFAULT_SAMPLE_RATE));
        let end = hw.beam.ticks(hw.beam.end(), CRYSTAL);
        hw.sound.end_frame(end, &mut self.mixer);
        if hw.wiring.dragon {
            hw.gun_sound.run_to(end);
            hw.gun_sound.chip.mix(&mut self.mixer, level(1.0));
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        let hw = &mut self.hw;
        hw.ram.fill(0);
        hw.sprites.fill(0);
        hw.shown.fill(0);
        hw.sprite_ram.fill(0);
        hw.palette.fill(0);
        hw.pens.fill(0);
        hw.film_ram.fill(0);
        hw.tiles.iter_mut().for_each(Deco16Ic::reset);
        hw.scroll.iter_mut().for_each(ScrollRam::reset);
        (hw.sprite_bank, hw.channel) = (0, 0);
        hw.irq = Raster::default();
        hw.prot.reset();
        hw.eeprom.power_on();
        hw.sound.reset();
        hw.gun_sound.chip.reset();
        // The Japanese program numbers the phrases of the ROM's first half, the US one the second's.
        hw.gun_sound.chip.set_bank(u8::from(self.desc.shortname == "dragngun"));
        hw.gun_sound.volumes = [Lc7535::new(8), Lc7535::new(9)];
        hw.gun_sound.cabinet = false;
        if hw.wiring.dragon {
            hw.sound.set_volume(0, 0);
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
        // The only DIP switch bank on the board. One switch of it holds the game in reset.
        let stock = match (self.hw.wiring.locked, config.free_play) {
            (false, _) => 0xFE,
            (true, false) => 0xBF,
            (true, true) => 0xBE,
        };
        let dip = if config.dip_a == 0 { stock } else { config.dip_a };
        self.hw.ports[2] = u16::from(dip) << 8 | 0xFF;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DRGN", 1, |io, _| {
            self.cpu.state(io);
            let hw = &mut self.hw;
            io.bytes(&mut hw.ram[..]);
            u32::states(&mut hw.sprites[..], io);
            u32::states(&mut hw.shown[..], io);
            u32::states(&mut hw.sprite_ram[..], io);
            u32::states(&mut hw.palette[..], io);
            u32::states(&mut hw.pens[..], io);
            hw.sprite_bank.state(io);
            hw.tiles.iter_mut().for_each(|t| t.state(io));
            hw.scroll.iter_mut().for_each(|s| s.state(io));
            hw.irq.state(io);
            hw.prot.state(io);
            hw.eeprom.state(io);
            hw.sound.state(io);
            if hw.wiring.dragon {
                hw.gun_sound.chip.state(io);
                hw.gun_sound.volumes.iter_mut().for_each(|v| v.state(io));
                hw.gun_sound.cabinet.state(io);
                u32::states(&mut hw.film_ram[..], io);
                hw.channel.state(io);
            }
            hw.beam.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.ram[..])
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.hw.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.hw.eeprom.load(data);
    }

    fn game_draws_sights(&self) -> bool {
        !self.hw.wiring.locked
    }

    fn light_guns(&self) -> usize {
        2
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        // Neither game does more than miss for a shot off the screen.
        let second = if self.hw.wiring.locked { "reload" } else { "bomb" };
        let mut hints = gun::hints(false, false);
        hints.truncate(2);
        hints.push(("L2 or B", second));
        hints
    }
}

/// Creates the board.
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Dragngun::new(set, config)?))
}
