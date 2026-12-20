//! Data East Competition Golf Final Round (`compgolf`) arcade board family driver.
//!
//! Covers both sets from audited MAME `mame0289` (`src/mame/dataeast/compgolf.cpp`,
//! `BSD-3-Clause`):
//! - `compgolf` (parent): Competition Golf Final Round (World?, revision 3).
//! - `compgolfo` (clone): Competition Golf Final Round (Japan, old version).
//!
//! Hardware overview:
//! - CPU: Motorola MC6809E (HD68B09EP) @ 2.000 MHz (NMI on VBlank, IRQ from YM2203).
//! - Sound: Yamaha YM2203 OPN @ 1.500 MHz (SSG Ports A and B drive BG scroll X/Y low bytes).
//! - Video: 248x240 visible (`x: 8..256, y: 8..248`, 60 Hz, horizontal), 256-entry RGB332
//!   color PROM, 512x512 scrolling 16x16 3bpp background tilemap, 256x256 8x8 3bpp text
//!   tilemap, and 24 16x16 / 16x32 3bpp sprites.

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::levels::{DOUBLE, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu};
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;

use crate::dataeast::shared::{DecoScreen, DecodedGfx};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Data East Competition Golf Final Round hardware.
pub const DRIVER_ID: &str = "deco_compgolf";

/// Driver factory registered in the static arcade board registry.
pub const FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Data East Competition Golf",
    create: create_driver,
};

const SCREEN_W: u32 = 248;
const SCREEN_H: u32 = 240;
const VISIBLE_X_MIN: i32 = 8;
const VISIBLE_X_MAX: i32 = 256;
const VISIBLE_Y_MIN: i32 = 8;
const VISIBLE_Y_MAX: i32 = 248;
const TOTAL_SCANLINES: u32 = 256;

const CPU_HZ: u64 = 2_000_000;
const YM2203_HZ: u64 = 1_500_000;
const REFRESH_HZ: f64 = 60.0;
const REFRESH_HZ_MILLI: u64 = 60_000;

const COMPGOLF_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

// ---------------------------------------------------------------------------
// ROM set descriptors (2 sets: compgolf + compgolfo)
// ---------------------------------------------------------------------------

static COMPGOLF_MAIN: &[RomEntry] = &[RomEntry {
    name: "cv05-3.bin",
    size: 0x8000,
    crc32: 0xaf98_05bf,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static COMPGOLFO_MAIN: &[RomEntry] = &[RomEntry {
    name: "cv05.bin",
    size: 0x8000,
    crc32: 0x3cef_62c9,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static COMPGOLF_BGDATA: &[RomEntry] = &[RomEntry {
    name: "cv06.bin",
    size: 0x8000,
    crc32: 0x8f76_979d,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static COMPGOLF_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "cv00.bin",
        size: 0x8000,
        crc32: 0xaa3d_3b99,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cv01.bin",
        size: 0x8000,
        crc32: 0xf68c_2ff6,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cv02.bin",
        size: 0x8000,
        crc32: 0x979c_db5a,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static COMPGOLF_BGTILES: &[RomEntry] = &[RomEntry {
    name: "cv03.bin",
    size: 0x8000,
    crc32: 0xcc7e_d6d8,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static COMPGOLF_CHARS: &[RomEntry] = &[RomEntry {
    name: "cv07.bin",
    size: 0x8000,
    crc32: 0xed54_41ba,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static COMPGOLF_BGTILES2: &[RomEntry] = &[RomEntry {
    name: "cv04.bin",
    size: 0x4000,
    crc32: 0xdf69_3a04,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static COMPGOLF_PROMS: &[RomEntry] = &[RomEntry {
    name: "cv08-1.bpr",
    size: 0x0100,
    crc32: 0xb7c4_3db9,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static COMPGOLF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: COMPGOLF_MAIN },
    RomRegionDesc {
        name: "bgdata",
        total_size: 0x08000,
        fill_byte: 0xFF,
        entries: COMPGOLF_BGDATA,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: COMPGOLF_SPRITES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: COMPGOLF_BGTILES,
    },
    RomRegionDesc { name: "chars", total_size: 0x08000, fill_byte: 0x00, entries: COMPGOLF_CHARS },
    RomRegionDesc {
        name: "bgtiles2",
        total_size: 0x04000,
        fill_byte: 0x00,
        entries: COMPGOLF_BGTILES2,
    },
    RomRegionDesc { name: "proms", total_size: 0x00100, fill_byte: 0x00, entries: COMPGOLF_PROMS },
];

static COMPGOLF_DESC: RomSetDesc = RomSetDesc {
    shortname: "compgolf",
    parent: None,
    bios: None,
    description: "Competition Golf Final Round (World?, revision 3)",
    year: "1986",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: COMPGOLF_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: COMPGOLF_REGIONS,
};

static COMPGOLFO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: COMPGOLFO_MAIN,
    },
    RomRegionDesc {
        name: "bgdata",
        total_size: 0x08000,
        fill_byte: 0xFF,
        entries: COMPGOLF_BGDATA,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: COMPGOLF_SPRITES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: COMPGOLF_BGTILES,
    },
    RomRegionDesc { name: "chars", total_size: 0x08000, fill_byte: 0x00, entries: COMPGOLF_CHARS },
    RomRegionDesc {
        name: "bgtiles2",
        total_size: 0x04000,
        fill_byte: 0x00,
        entries: COMPGOLF_BGTILES2,
    },
    RomRegionDesc { name: "proms", total_size: 0x00100, fill_byte: 0x00, entries: COMPGOLF_PROMS },
];

static COMPGOLFO_DESC: RomSetDesc = RomSetDesc {
    shortname: "compgolfo",
    parent: Some("compgolf"),
    bios: None,
    description: "Competition Golf Final Round (Japan, old version)",
    year: "1985",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: COMPGOLF_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: COMPGOLFO_REGIONS,
};

/// All static ROM set descriptors for the `compgolf` board family (2 sets).
pub static ROM_SETS: &[&RomSetDesc] = &[&COMPGOLF_DESC, &COMPGOLFO_DESC];

// ---------------------------------------------------------------------------
// Palette & graphics decoding helpers
// ---------------------------------------------------------------------------

fn decode_palette(proms: &[u8]) -> [[u8; 4]; 256] {
    let mut pal = [[0, 0, 0, 0xFF]; 256];
    for (i, entry) in pal.iter_mut().enumerate() {
        let byte = proms.get(i).copied().unwrap_or(0);
        let r = 0x21 * (byte & 1) + 0x47 * ((byte >> 1) & 1) + 0x97 * ((byte >> 2) & 1);
        let g = 0x21 * ((byte >> 3) & 1) + 0x47 * ((byte >> 4) & 1) + 0x97 * ((byte >> 5) & 1);
        let b = 0x47 * ((byte >> 6) & 1) + 0x97 * ((byte >> 7) & 1);
        *entry = [r, g, b, 0xFF];
    }
    pal
}

/// Decodes 1024 16x16 3bpp sprites (`planes = [0, 1/3, 2/3]`).
fn decode_sprites(rom: &[u8]) -> DecodedGfx {
    let plane_len = rom.len() / 3;
    let p_bits = plane_len * 8;
    let planes = [0, p_bits, 2 * p_bits];
    let xoff = [128, 129, 130, 131, 132, 133, 134, 135, 0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    DecodedGfx::decode_layout(rom, 16, 16, &planes, &xoff, &yoff, 256)
}

/// Decodes 512 16x16 3bpp background tiles after expanding `cv04.bin` into `0x8000..0x10000`.
fn decode_bgtiles(rom: &[u8]) -> DecodedGfx {
    let half_bits = (rom.len() / 2) * 8;
    let count = (rom.len() / 2) / 64;
    let mut pixels = vec![0u8; count * 256];
    let planes = [half_bits, 0usize, 4usize];
    let xoff = [0usize, 1, 2, 3, 128, 129, 130, 131, 256, 257, 258, 259, 384, 385, 386, 387];
    let yoff = [0usize, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];

    for t in 0..count {
        let tile_bit = t * 512;
        let dst = t * 256;
        for (y, &yo) in yoff.iter().enumerate() {
            let row = dst + y * 16;
            for (x, &xo) in xoff.iter().enumerate() {
                let mut pix = 0u8;
                for (p, &po) in planes.iter().enumerate() {
                    let bit_pos = tile_bit + po + yo + xo;
                    let byte_idx = bit_pos >> 3;
                    if byte_idx < rom.len() {
                        let bit = (rom[byte_idx] >> (7 - (bit_pos & 7))) & 1;
                        pix |= bit << (2 - p);
                    }
                }
                pixels[row + x] = pix;
            }
        }
    }
    DecodedGfx { width: 16, height: 16, count, pixels }
}

/// Decodes 1024 8x8 3bpp foreground text tiles (`planes = [half + 4, 0, 4]`).
fn decode_chars(rom: &[u8]) -> DecodedGfx {
    let half_bits = (rom.len() / 2) * 8;
    let count = (rom.len() / 2) / 16;
    let mut pixels = vec![0u8; count * 64];
    let planes = [half_bits + 4, 0usize, 4usize];
    let xoff = [0usize, 1, 2, 3, 64, 65, 66, 67];
    let yoff = [0usize, 8, 16, 24, 32, 40, 48, 56];

    for t in 0..count {
        let tile_bit = t * 128;
        let dst = t * 64;
        for (y, &yo) in yoff.iter().enumerate() {
            let row = dst + y * 8;
            for (x, &xo) in xoff.iter().enumerate() {
                let mut pix = 0u8;
                for (p, &po) in planes.iter().enumerate() {
                    let bit_pos = tile_bit + po + yo + xo;
                    let byte_idx = bit_pos >> 3;
                    if byte_idx < rom.len() {
                        let bit = (rom[byte_idx] >> (7 - (bit_pos & 7))) & 1;
                        pix |= bit << (2 - p);
                    }
                }
                pixels[row + x] = pix;
            }
        }
    }
    DecodedGfx { width: 8, height: 8, count, pixels }
}

#[inline]
const fn back_scan(col: usize, row: usize) -> usize {
    (col & 0x0F) + ((row & 0x0F) << 4) + ((col & 0x10) << 4) + ((row & 0x10) << 5)
}

fn build_dsw1(config: &DriverConfig) -> u8 {
    // Default: Coin A 1C/1C (0x03), Coin B 1C/1C (0x0C), Wind Normal (0x10),
    // Turf Normal (0x20), Range Normal (0x40), Unused Off (0x80) => 0xFF.
    let mut v = if config.dip_a != 0 { config.dip_a } else { 0xFF };
    match config.difficulty {
        Difficulty::Default | Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => {}
        Difficulty::Hard => v &= !0x10,
        Difficulty::Hardest => v &= !0x70,
    }
    v
}

fn build_dsw2_base(config: &DriverConfig) -> u8 {
    // Default: Unused Off (0x01), Freeze Off (0x02), Cabinet Upright (0x00),
    // Unused Off (0x08 | 0x10) => 0x1B.
    if config.dip_b != 0 { config.dip_b & 0x1F } else { 0x1B }
}

// ---------------------------------------------------------------------------
// Hardware state & M6809 bus adapter
// ---------------------------------------------------------------------------

struct CompgolfHw {
    desc: &'static RomSetDesc,
    main_rom: Vec<u8>,
    bgdata_rom: Vec<u8>,
    sprites: DecodedGfx,
    bgtiles: DecodedGfx,
    chars: DecodedGfx,
    palette: [[u8; 4]; 256],

    ram: Vec<u8>,       // 0x0000..=0x07FF (2 KiB)
    videoram: Vec<u8>,  // 0x1000..=0x17FF (2 KiB)
    bg_ram: Vec<u8>,    // 0x1800..=0x1FFF (2 KiB)
    spriteram: Vec<u8>, // 0x2000..=0x2060 (97 B)

    bank: u8,
    scrollx_lo: u8,
    scrollx_hi: u16,
    scrolly_lo: u8,
    scrolly_hi: u16,
    vblank: bool,

    ym: Ym2203,

    p1_port: u8,
    p2_port_base: u8,
    dsw1_port: u8,
    dsw2_base: u8,
    coin_bits: u8,
    cpu_speed_percent: u32,
}

impl CompgolfHw {
    fn reset(&mut self) {
        self.ram.fill(0);
        self.videoram.fill(0);
        self.bg_ram.fill(0);
        self.spriteram.fill(0);
        self.bank = 0;
        self.scrollx_lo = 0;
        self.scrollx_hi = 0;
        self.scrolly_lo = 0;
        self.scrolly_hi = 0;
        self.vblank = false;
        self.ym.reset();
    }

    fn p2_port(&self) -> u8 {
        let mut v = self.p2_port_base & 0x7F;
        if self.vblank {
            v |= 0x80;
        }
        v
    }

    fn dsw2_port(&self) -> u8 {
        (self.dsw2_base & 0x1F) | (self.coin_bits & 0xE0)
    }

    fn render_screen(&self, screen: &mut DecoScreen) {
        let scrollx = usize::from(self.scrollx_hi + u16::from(self.scrollx_lo));
        let scrolly = usize::from(self.scrolly_hi + u16::from(self.scrolly_lo));

        // 1. Background 32x32 16x16 3bpp scrolling tilemap (512x512).
        for sy in VISIBLE_Y_MIN as usize..VISIBLE_Y_MAX as usize {
            let fb_y = (sy - VISIBLE_Y_MIN as usize) as u32;
            let wy = (sy + scrolly) & 0x1FF;
            let row = (wy >> 4) & 0x1F;
            let tile_py = wy & 0x0F;
            let row_off = tile_py * 16;

            for sx in VISIBLE_X_MIN as usize..VISIBLE_X_MAX as usize {
                let fb_x = (sx - VISIBLE_X_MIN as usize) as u32;
                let wx = (sx + scrollx) & 0x1FF;
                let col = (wx >> 4) & 0x1F;
                let tile_px = wx & 0x0F;
                let map_idx = back_scan(col, row) & 0x3FF;
                let attr = self.bg_ram[map_idx * 2];
                let code = usize::from(self.bg_ram[map_idx * 2 + 1]) | (usize::from(attr & 1) << 8);
                let color = usize::from((attr & 0x3E) >> 1);
                let tile = self.bgtiles.tile(code);
                let pix = if tile.len() >= 256 { usize::from(tile[row_off + tile_px]) } else { 0 };
                let rgba = self.palette[(color * 8 + pix) & 0xFF];
                screen.set_pixel(fb_x, fb_y, rgba);
            }
        }

        // 2. Text 32x32 8x8 3bpp overlay (transparent pen 0).
        for ty in 0..32usize {
            let sy_base = ty * 8;
            if sy_base + 8 <= VISIBLE_Y_MIN as usize || sy_base >= VISIBLE_Y_MAX as usize {
                continue;
            }
            for tx in 0..32usize {
                let sx_base = tx * 8;
                if sx_base + 8 <= VISIBLE_X_MIN as usize || sx_base >= VISIBLE_X_MAX as usize {
                    continue;
                }
                let off = (ty * 32 + tx) * 2;
                let hi = self.videoram[off];
                let lo = self.videoram[off + 1];
                let code = usize::from(lo) | (usize::from(hi) << 8);
                let color = usize::from((hi >> 2) & 0x0F);
                let tile = self.chars.tile(code);
                if tile.len() < 64 {
                    continue;
                }
                for py in 0..8usize {
                    let sy = sy_base + py;
                    if sy < VISIBLE_Y_MIN as usize || sy >= VISIBLE_Y_MAX as usize {
                        continue;
                    }
                    let fb_y = (sy - VISIBLE_Y_MIN as usize) as u32;
                    let row = py * 8;
                    for px in 0..8usize {
                        let sx = sx_base + px;
                        if sx < VISIBLE_X_MIN as usize || sx >= VISIBLE_X_MAX as usize {
                            continue;
                        }
                        let pix = usize::from(tile[row + px]);
                        if pix == 0 {
                            continue;
                        }
                        let fb_x = (sx - VISIBLE_X_MIN as usize) as u32;
                        screen.set_pixel(fb_x, fb_y, self.palette[(color * 8 + pix) & 0xFF]);
                    }
                }
            }
        }

        // 3. 24 16x16 / 16x32 3bpp sprites (transparent pen 0).
        for offs in (0..0x60usize).step_by(4) {
            let attr = self.spriteram[offs];
            let sprite =
                usize::from(self.spriteram[offs + 1]) | (usize::from((attr & 0xC0) >> 6) << 8);
            let x = 240 - i32::from(self.spriteram[offs + 3]);
            let y = i32::from(self.spriteram[offs + 2]);
            let color = usize::from((attr & 0x08) >> 3);
            let fx = (attr & 0x04) != 0;

            self.blit_sprite(screen, sprite, color, fx, x, y);
            if (attr & 0x10) != 0 {
                self.blit_sprite(screen, sprite + 1, color, fx, x, y + 16);
            }
        }
    }

    fn blit_sprite(
        &self,
        screen: &mut DecoScreen,
        code: usize,
        color: usize,
        fx: bool,
        sx: i32,
        sy: i32,
    ) {
        let tile = self.sprites.tile(code);
        if tile.len() < 256 {
            return;
        }
        for py in 0..16i32 {
            let dst_y = sy + py;
            if !(VISIBLE_Y_MIN..VISIBLE_Y_MAX).contains(&dst_y) {
                continue;
            }
            let row = (py as usize) * 16;
            let fb_y = (dst_y - VISIBLE_Y_MIN) as u32;
            for px in 0..16i32 {
                let dst_x = sx + px;
                if !(VISIBLE_X_MIN..VISIBLE_X_MAX).contains(&dst_x) {
                    continue;
                }
                let src_x = if fx { 15 - px } else { px } as usize;
                let pix = usize::from(tile[row + src_x]);
                if pix == 0 {
                    continue;
                }
                let fb_x = (dst_x - VISIBLE_X_MIN) as u32;
                screen.set_pixel(fb_x, fb_y, self.palette[(color * 8 + pix) & 0xFF]);
            }
        }
    }
}

struct CompgolfBus<'a>(&'a mut CompgolfHw);

impl M6809Bus for CompgolfBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x07FF => self.0.ram[a],
            0x1000..=0x17FF => self.0.videoram[a - 0x1000],
            0x1800..=0x1FFF => self.0.bg_ram[a - 0x1800],
            0x2000..=0x2060 => self.0.spriteram[a - 0x2000],
            0x3000 => self.0.p1_port,
            0x3001 => self.0.p2_port(),
            0x3002 => self.0.dsw1_port,
            0x3003 => self.0.dsw2_port(),
            0x3800..=0x3801 => self.0.ym.read_port((addr & 1) as u8),
            0x4000..=0x7FFF => {
                let off = usize::from(self.0.bank & 1) * 0x4000 + (a - 0x4000);
                self.0.bgdata_rom[off]
            }
            0x8000..=0xFFFF => self.0.main_rom[a],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x07FF => self.0.ram[a] = val,
            0x1000..=0x17FF => self.0.videoram[a - 0x1000] = val,
            0x1800..=0x1FFF => self.0.bg_ram[a - 0x1800] = val,
            0x2000..=0x2060 => self.0.spriteram[a - 0x2000] = val,
            0x3001 => {
                self.0.bank = (val & 0x04) >> 2;
                self.0.scrollx_hi = u16::from(val & 0x01) << 8;
                self.0.scrolly_hi = u16::from(val & 0x02) << 7;
            }
            0x3800..=0x3801 => {
                self.0.ym.write_port((addr & 1) as u8, val);
                if (addr & 1) == 1 {
                    self.0.scrollx_lo = self.0.ym.port_a_out();
                    self.0.scrolly_lo = self.0.ym.port_b_out();
                }
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------
// Top-level ArcadeDriver implementation
// ---------------------------------------------------------------------------

struct CompgolfDriver {
    cpu: M6809Cpu,
    hw: CompgolfHw,
    screen: DecoScreen,
    mixer: AudioMixer,

    cpu_cyc_rem: u64,
    ym_clk_rem: u64,
    frame_sample_rem: u64,
    ym_buf: Vec<i16>,
}

impl ArcadeDriver for CompgolfDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.hw.desc
    }

    fn hardware_summary(&self) -> String {
        "MC6809E @ 2.00 MHz, YM2203 @ 1.50 MHz, 248x240".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        if input.dip_a != 0 {
            self.hw.dsw1_port = input.dip_a;
        }
        if input.dip_b != 0 {
            self.hw.dsw2_base = input.dip_b & 0x1F;
        }

        let p0 = input.pads[0];
        let p1 = input.pads[1];
        let mut p1_byte = 0xFFu8;
        if p0.has(ArcadePad::BTN1) {
            p1_byte &= !0x01;
        }
        if p0.has(ArcadePad::BTN2) {
            p1_byte &= !0x02;
        }
        if p0.has(ArcadePad::UP) {
            p1_byte &= !0x04;
        }
        if p0.has(ArcadePad::DOWN) {
            p1_byte &= !0x08;
        }
        if p0.has(ArcadePad::LEFT) {
            p1_byte &= !0x10;
        }
        if p0.has(ArcadePad::RIGHT) {
            p1_byte &= !0x20;
        }
        if p0.has(ArcadePad::START) {
            p1_byte &= !0x40;
        }
        if p1.has(ArcadePad::START) {
            p1_byte &= !0x80;
        }
        self.hw.p1_port = p1_byte;

        let mut p2_byte = 0x7Fu8;
        if p1.has(ArcadePad::BTN1) {
            p2_byte &= !0x01;
        }
        if p1.has(ArcadePad::BTN2) {
            p2_byte &= !0x02;
        }
        if p1.has(ArcadePad::UP) {
            p2_byte &= !0x04;
        }
        if p1.has(ArcadePad::DOWN) {
            p2_byte &= !0x08;
        }
        if p1.has(ArcadePad::LEFT) {
            p2_byte &= !0x10;
        }
        if p1.has(ArcadePad::RIGHT) {
            p2_byte &= !0x20;
        }
        self.hw.p2_port_base = p2_byte;

        let mut coins = 0xE0u8;
        if p0.has(ArcadePad::COIN) {
            coins &= !0x20;
        }
        if p0.has(ArcadePad::SERVICE) || input.service_active {
            coins &= !0x40;
        }
        if p1.has(ArcadePad::COIN) {
            coins &= !0x80;
        }
        self.hw.coin_bits = coins;

        self.ym_buf.clear();
        let denom = REFRESH_HZ_MILLI * u64::from(TOTAL_SCANLINES);
        let cpu_hz = CPU_HZ * u64::from(self.hw.cpu_speed_percent.clamp(25, 400)) / 100;

        // 60 Hz frames start at VBLANK, which drives `/NMI` for 2500 us (`compgolf.cpp`); at power on
        // the line is not yet driven. The 6809 runs on the frame grid.
        let (start, end) = crate::frame::bounds_rate(self.cpu.cycles(), cpu_hz, 60, 1);
        let lines = i64::from(TOTAL_SCANLINES);
        let vblank_lines = lines * 2500 * 60 / 1_000_000;
        for line in 0..TOTAL_SCANLINES {
            let l = i64::from(line);
            self.hw.vblank = l < vblank_lines;
            self.cpu.set_nmi(start >= 0 && l < vblank_lines);

            let target = (start + (end as i64 - start) * (l + 1) / lines) as u64;
            while self.cpu.cycles() < target {
                self.cpu.set_irq(self.hw.ym.irq());
                let mut bus = CompgolfBus(&mut self.hw);
                self.cpu.step(&mut bus);
            }

            let y_cps = u64::from(self.hw.ym.clocks_per_sample().max(1));
            let ynum = YM2203_HZ * 1_000 + self.ym_clk_rem;
            let y_samples = (ynum / (denom * y_cps)) as u32;
            self.ym_clk_rem = ynum % (denom * y_cps);
            if render_audio {
                for _ in 0..y_samples {
                    self.ym_buf.push(half(
                        self.hw.ym.step_sample_mixed(route(1.0, YM2203_FM), route(1.0, YM2203_SSG)),
                    ));
                }
            } else if y_samples > 0 {
                self.hw.ym.step_timers_only(y_samples);
            }
            self.cpu.set_irq(self.hw.ym.irq());
        }

        if render_video {
            self.hw.render_screen(&mut self.screen);
        }

        let rate_milli = u64::from(DEFAULT_SAMPLE_RATE) * 1_000;
        let fnum = rate_milli + self.frame_sample_rem;
        let stereo_frames = (fnum / REFRESH_HZ_MILLI) as usize;
        self.frame_sample_rem = fnum % REFRESH_HZ_MILLI;

        if render_audio {
            self.mixer.begin_frame(stereo_frames);
            self.mixer.mix_resampled_mono(&self.ym_buf, DOUBLE);
            let _ = self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.hw.reset();
        {
            let mut bus = CompgolfBus(&mut self.hw);
            self.cpu.reset(&mut bus);
        }
        self.mixer.reset();
        self.cpu_cyc_rem = 0;
        self.ym_clk_rem = 0;
        self.frame_sample_rem = 0;
        self.ym_buf.clear();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.dsw1_port = build_dsw1(config);
        self.hw.dsw2_base = build_dsw2_base(config);
        self.hw.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
    }

    fn fast_boot_frames(&self) -> usize {
        60
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CGOL", 1, |io, _| {
            self.cpu.state(io);
            self.hw.ram.state(io);
            self.hw.videoram.state(io);
            self.hw.bg_ram.state(io);
            self.hw.spriteram.state(io);
            self.hw.bank.state(io);
            self.hw.scrollx_lo.state(io);
            self.hw.scrollx_hi.state(io);
            self.hw.scrolly_lo.state(io);
            self.hw.scrolly_hi.state(io);
            self.hw.vblank.state(io);
            self.hw.ym.state(io);
            self.cpu_cyc_rem.state(io);
            self.ym_clk_rem.state(io);
            self.frame_sample_rem.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.ram)
    }
}

/// Creates a Competition Golf Final Round (`compgolf`) arcade board driver instance.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    match rom_set.desc.shortname {
        "compgolf" | "compgolfo" => {}
        other => return Err(format!("unsupported compgolf set '{other}'")),
    }

    let mut main_rom =
        rom_set.region("maincpu").ok_or_else(|| "missing maincpu ROM region".to_owned())?.to_vec();
    main_rom.resize(0x10000, 0xFF);

    let mut bgdata_rom =
        rom_set.region("bgdata").ok_or_else(|| "missing bgdata ROM region".to_owned())?.to_vec();
    bgdata_rom.resize(0x8000, 0xFF);

    let sprites_raw =
        rom_set.region("sprites").ok_or_else(|| "missing sprites ROM region".to_owned())?;
    let mut bgtiles_raw =
        rom_set.region("bgtiles").ok_or_else(|| "missing bgtiles ROM region".to_owned())?.to_vec();
    bgtiles_raw.resize(0x10000, 0x00);
    let bgtiles2 =
        rom_set.region("bgtiles2").ok_or_else(|| "missing bgtiles2 ROM region".to_owned())?;
    let chars_raw = rom_set.region("chars").ok_or_else(|| "missing chars ROM region".to_owned())?;
    let proms = rom_set.region("proms").ok_or_else(|| "missing proms ROM region".to_owned())?;

    // Expand cv04.bin nibbles into upper 32 KiB of bgtiles (matches MAME expand_bg).
    for (x, &byte) in bgtiles2.iter().take(0x4000).enumerate() {
        bgtiles_raw[0x8000 + x] = (byte & 0x0F) << 4;
        bgtiles_raw[0xC000 + x] = byte & 0xF0;
    }

    let hw = CompgolfHw {
        desc: rom_set.desc,
        main_rom,
        bgdata_rom,
        sprites: decode_sprites(sprites_raw),
        bgtiles: decode_bgtiles(&bgtiles_raw),
        chars: decode_chars(chars_raw),
        palette: decode_palette(proms),
        ram: vec![0; 0x0800],
        videoram: vec![0; 0x0800],
        bg_ram: vec![0; 0x0800],
        spriteram: vec![0; 0x0061],
        bank: 0,
        scrollx_lo: 0,
        scrollx_hi: 0,
        scrolly_lo: 0,
        scrolly_hi: 0,
        vblank: false,
        ym: Ym2203::new(),
        p1_port: 0xFF,
        p2_port_base: 0x7F,
        dsw1_port: build_dsw1(config),
        dsw2_base: build_dsw2_base(config),
        coin_bits: 0xE0,
        cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
    };

    let mut drv = CompgolfDriver {
        cpu: M6809Cpu::new(),
        hw,
        screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        cpu_cyc_rem: 0,
        ym_clk_rem: 0,
        frame_sample_rem: 0,
        ym_buf: Vec::with_capacity(1024),
    };
    drv.reset();
    Ok(Box::new(drv))
}
