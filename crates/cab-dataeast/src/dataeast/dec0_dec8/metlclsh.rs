//! Data East Metal Clash (`metlclsh`) arcade board driver.
//!
//! Covers the `metlclsh` set from audited MAME `mame0289` (`src/mame/dataeast/metlclsh.cpp`,
//! `BSD-3-Clause`):
//! - Master CPU: Motorola M6809 @ 1.500 MHz (IRQ from YM3526, NMI from Sub CPU).
//! - Sub CPU: Motorola M6809 @ 1.500 MHz (IRQ from Master CPU, NMI on coin/service insertion).
//! - Sound: Yamaha YM2203 OPN @ 1.500 MHz + Yamaha YM3526 OPL @ 3.000 MHz.
//! - Video: 256x240 visible (`384x272` raster, `57.445 Hz`, horizontal), 48-color `xBGR444`
//!   RAM palette, 512x256 scrolling 16x16 3bpp background tilemap, 256x256 8x8 2bpp dual-priority
//!   foreground tilemap, and 16x16 / 16x32 3bpp sprites.

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::levels::{DOUBLE, OPL, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;

use crate::dataeast::shared::{DecoScreen, DecodedGfx};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Data East Metal Clash hardware.
pub const DRIVER_ID: &str = "deco_metlclsh";

/// Driver factory registered in the static arcade board registry.
pub const FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Data East Metal Clash",
    create: create_driver,
};

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 240;
const VISIBLE_Y_MIN: i32 = 8;
const VISIBLE_Y_MAX: i32 = 248;
const TOTAL_SCANLINES: u32 = 272;

const CPU_HZ: u64 = 1_500_000;
const YM2203_HZ: u64 = 1_500_000;
const YM3526_HZ: u64 = 3_000_000;
const REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 272.0); // 57.444853 Hz
const REFRESH_HZ_MILLI: u64 = 57_445;

const METLCLSH_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

// ---------------------------------------------------------------------------
// ROM set descriptor (1 set: metlclsh)
// ---------------------------------------------------------------------------

static METLCLSH_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "cs04.bin",
        size: 0x8000,
        crc32: 0xc2cc_79a6,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cs00.bin",
        size: 0x2000,
        crc32: 0xaf0f_2998,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static METLCLSH_SUB: &[RomEntry] = &[RomEntry {
    name: "cs03.bin",
    size: 0x8000,
    crc32: 0x51c4_720c,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static METLCLSH_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "cs06.bin",
        size: 0x8000,
        crc32: 0x9f61_403f,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cs07.bin",
        size: 0x8000,
        crc32: 0xd061_0ea5,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cs08.bin",
        size: 0x8000,
        crc32: 0xa8b0_2125,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

// Both cs01.bin and cs02.bin are 32 KiB ROMs whose 4 KiB chunks are de-scattered in create_driver
// to match MAME's ROM_LOAD / ROM_CONTINUE layout.
static METLCLSH_BGTILES: &[RomEntry] = &[
    RomEntry {
        name: "cs01.bin",
        size: 0x8000,
        crc32: 0x9c72_343d,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cs02.bin",
        size: 0x8000,
        crc32: 0x3674_673e,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

// cs05.bin is 32 KiB; the first 16 KiB is empty and the second 16 KiB holds the foreground tiles.
static METLCLSH_FGTILES: &[RomEntry] = &[RomEntry {
    name: "cs05.bin",
    size: 0x8000,
    crc32: 0xf90c_9c6b,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static METLCLSH_PROMS: &[RomEntry] = &[RomEntry {
    name: "82s123.prm",
    size: 0x0020,
    crc32: 0x6844_cc88,
    offset: 0x0000,
    flags: RomFlags::OPTIONAL,
}];

static METLCLSH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: METLCLSH_MAIN },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: METLCLSH_SUB },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: METLCLSH_SPRITES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: METLCLSH_BGTILES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: METLCLSH_FGTILES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00020, fill_byte: 0x00, entries: METLCLSH_PROMS },
];

static METLCLSH_DESC: RomSetDesc = RomSetDesc {
    shortname: "metlclsh",
    parent: None,
    bios: None,
    description: "Metal Clash (Japan)",
    year: "1985",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: METLCLSH_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: METLCLSH_REGIONS,
};

/// All static ROM set descriptors for the `metlclsh` board family (1 set).
pub static ROM_SETS: &[&RomSetDesc] = &[&METLCLSH_DESC];

// ---------------------------------------------------------------------------
// Graphics decoding & palette helpers
// ---------------------------------------------------------------------------

#[inline]
const fn pal4bit(v: u8) -> u8 {
    let c = v & 0x0F;
    (c << 4) | c
}

/// Rearranges `cs01.bin` (`0x0000..0x8000`) and `cs02.bin` (`0x8000..0x10000`) into the exact
/// `0x10000` byte layout defined by MAME's `ROM_CONTINUE` sequence.
fn descatter_bgtiles(raw: &[u8]) -> Vec<u8> {
    let mut dst = vec![0u8; 0x10000];
    let cs01_dsts = [0x0000usize, 0x4000, 0x8000, 0xC000, 0x1000, 0x5000, 0x9000, 0xD000];
    let cs02_dsts = [0x2000usize, 0x6000, 0xA000, 0xE000, 0x3000, 0x7000, 0xB000, 0xF000];
    for (i, &d) in cs01_dsts.iter().enumerate() {
        let s = i * 0x1000;
        if s + 0x1000 <= raw.len() {
            dst[d..d + 0x1000].copy_from_slice(&raw[s..s + 0x1000]);
        }
    }
    for (i, &d) in cs02_dsts.iter().enumerate() {
        let s = 0x8000 + i * 0x1000;
        if s + 0x1000 <= raw.len() {
            dst[d..d + 0x1000].copy_from_slice(&raw[s..s + 0x1000]);
        }
    }
    dst
}

/// Decodes 1024 16x16 3bpp sprites (`RGN_FRAC(1,3)`).
fn decode_sprites(rom: &[u8]) -> DecodedGfx {
    let plane_len = rom.len() / 3;
    let p_bits = plane_len * 8;
    let planes = [2 * p_bits, p_bits, 0];
    let xoff = [128, 129, 130, 131, 132, 133, 134, 135, 0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    DecodedGfx::decode_layout(rom, 16, 16, &planes, &xoff, &yoff, 256)
}

/// Decodes 512 16x16 3bpp background tiles (`RGN_FRAC(1,4)` quarters, planes 2/1/0, reversed X).
fn decode_bgtiles(rom: &[u8]) -> DecodedGfx {
    let q = rom.len() / 4;
    let count = q / 32;
    let mut pixels = vec![0u8; count * 256];
    let xoff = [7usize, 6, 5, 4, 3, 2, 1, 0, 135, 134, 133, 132, 131, 130, 129, 128];
    let yoff = [0usize, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    let plane_bytes = [2 * q, q, 0];

    for t in 0..count {
        let base_bit = t * 256;
        let dst = t * 256;
        for (y, &yo) in yoff.iter().enumerate() {
            let row = dst + y * 16;
            for (x, &xo) in xoff.iter().enumerate() {
                let mut pix = 0u8;
                for (p, &pb) in plane_bytes.iter().enumerate() {
                    let bit_pos = pb * 8 + base_bit + yo + xo;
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

/// Decodes 1024 8x8 2bpp foreground tiles from the upper 16 KiB of `cs05.bin`.
fn decode_fgtiles(rom: &[u8]) -> DecodedGfx {
    let half = rom.len() / 2;
    let count = half / 8;
    let mut pixels = vec![0u8; count * 64];
    for t in 0..count {
        let dst = t * 64;
        for y in 0..8 {
            let b_left = rom[half + t * 8 + y];
            let b_right = rom[t * 8 + y];
            let row = dst + y * 8;
            for x in 0..4 {
                let s0 = 7 - x;
                let s1 = 3 - x;
                pixels[row + x] = (((b_left >> s0) & 1) << 1) | ((b_left >> s1) & 1);
                pixels[row + 4 + x] = (((b_right >> s0) & 1) << 1) | ((b_right >> s1) & 1);
            }
        }
    }
    DecodedGfx { width: 8, height: 8, count, pixels }
}

#[inline]
const fn bgtilemap_scan(col: usize, row: usize) -> usize {
    (row & 7) + ((row & !7) << 4) + ((col & 0x0F) << 3) + ((col & !0x0F) << 4)
}

// ---------------------------------------------------------------------------
// Hardware state & M6809 bus adapters
// ---------------------------------------------------------------------------

struct MetlclshHw {
    desc: &'static RomSetDesc,
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    sprites: DecodedGfx,
    bgtiles: DecodedGfx,
    fgtiles: DecodedGfx,

    shared_ram: Vec<u8>,  // 0x8000..=0x9FFF (8 KiB)
    fgram: Vec<u8>,       // 0xD800..=0xDFFF (2 KiB)
    spriteram: Vec<u8>,   // 0xE800..=0xE9FF (512 B)
    bgram: Vec<u8>,       // 0xD000..=0xD7FF bank 1 (2 KiB)
    otherram: Vec<u8>,    // 0xD000..=0xD7FF bank 0 (2 KiB)
    palette_lo: [u8; 48], // 0xC800..=0xC82F
    palette_hi: [u8; 48], // 0xCC00..=0xCC2F
    palette_rgba: [[u8; 4]; 48],

    rambank: u8,
    write_mask: u8,
    gfxbank: u8,
    scrollx: [u8; 2],
    flip_screen: bool,
    vblank: bool,

    // Inter-CPU interrupt lines
    main_nmi_line: bool,
    sub_irq_line: bool,
    sub_nmi_line: bool,
    prev_coin_mask: u8,

    // Sound chips
    ym1: Ym2203,
    ym2: Opl,

    // Input latches & config
    in0_dsw: u8,
    in1_p1: u8,
    in2_p2: u8,
    dsw2_base: u8,
    service_held: bool,
    cpu_speed_percent: u32,
}

impl MetlclshHw {
    fn reset(&mut self) {
        self.shared_ram.fill(0);
        self.fgram.fill(0);
        self.spriteram.fill(0);
        self.bgram.fill(0);
        self.otherram.fill(0);
        self.palette_lo.fill(0);
        self.palette_hi.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);

        self.rambank = 0;
        self.write_mask = 0;
        self.gfxbank = 0;
        self.scrollx = [0; 2];
        self.flip_screen = false;
        self.vblank = false;

        self.main_nmi_line = false;
        self.sub_irq_line = false;
        self.sub_nmi_line = false;
        self.prev_coin_mask = 0;

        self.ym1.reset();
        self.ym2.reset();
    }

    fn update_palette_entry(&mut self, idx: usize) {
        let lo = self.palette_lo[idx];
        let hi = self.palette_hi[idx];
        let r = pal4bit(lo & 0x0F);
        let g = pal4bit(lo >> 4);
        let b = pal4bit(hi & 0x0F);
        self.palette_rgba[idx] = [r, g, b, 0xFF];
    }

    fn rebuild_palette(&mut self) {
        for i in 0..48 {
            self.update_palette_entry(i);
        }
    }

    fn dsw2_port(&self) -> u8 {
        let mut v = self.dsw2_base & 0x1F;
        // bit 5 (0x20): active-high unknown, must stay 0 or sub CPU loops on startup
        // bit 6 (0x40): active-low SERVICE1
        if !self.service_held {
            v |= 0x40;
        }
        // bit 7 (0x80): active-high VBLANK
        if self.vblank {
            v |= 0x80;
        }
        v
    }

    fn draw_fg_layer(&self, screen: &mut DecoScreen, want_high_prio: bool) {
        let flip = self.flip_screen;
        for ty in 0..32usize {
            let sy_base = if flip { (31 - ty) * 8 } else { ty * 8 };
            if sy_base + 8 <= VISIBLE_Y_MIN as usize || sy_base >= VISIBLE_Y_MAX as usize {
                continue;
            }
            for tx in 0..32usize {
                let idx = ty * 32 + tx;
                let attr = self.fgram[idx + 0x400];
                let is_high = (attr & 0x80) == 0;
                if is_high != want_high_prio {
                    continue;
                }
                let code = usize::from(self.fgram[idx]) | (usize::from(attr & 0x03) << 8);
                let color = usize::from((attr >> 5) & 0x03);
                let pal_base = 0x20 + color * 4;
                let tile = self.fgtiles.tile(code);
                if tile.len() < 64 {
                    continue;
                }
                let sx_base = if flip { (31 - tx) * 8 } else { tx * 8 };
                for py in 0..8usize {
                    let sy = sy_base + if flip { 7 - py } else { py };
                    if sy < VISIBLE_Y_MIN as usize || sy >= VISIBLE_Y_MAX as usize {
                        continue;
                    }
                    let fb_y = (sy - VISIBLE_Y_MIN as usize) as u32;
                    let row = py * 8;
                    for px in 0..8usize {
                        let pix = usize::from(tile[row + px]);
                        if pix == 0 {
                            continue;
                        }
                        let sx = sx_base + if flip { 7 - px } else { px };
                        screen.set_pixel(sx as u32, fb_y, self.palette_rgba[(pal_base + pix) % 48]);
                    }
                }
            }
        }
    }

    fn draw_bg_layer(&self, screen: &mut DecoScreen) {
        if (self.scrollx[0] & 0x08) == 0 {
            return;
        }
        let scroll_x = usize::from(self.scrollx[1]) | (usize::from(self.scrollx[0] & 0x02) << 7);
        let flip = self.flip_screen;
        // Background is always flipped along X relative to flip_screen().
        let bg_flip_x = !flip;
        let bg_flip_y = flip;
        let bank_off = usize::from(self.gfxbank) << 7;

        for sy in VISIBLE_Y_MIN as usize..VISIBLE_Y_MAX as usize {
            let fb_y = (sy - VISIBLE_Y_MIN as usize) as u32;
            let world_y = if bg_flip_y { 255 - sy } else { sy };
            let row = (world_y >> 4) & 0x0F;
            let tile_py = world_y & 0x0F;
            let row_off = tile_py * 16;

            for sx in 0..SCREEN_W as usize {
                let world_x = if bg_flip_x {
                    (255usize.wrapping_sub(sx).wrapping_add(scroll_x)) & 0x1FF
                } else {
                    (sx + scroll_x) & 0x1FF
                };
                let col = (world_x >> 4) & 0x1F;
                let tile_px = world_x & 0x0F;
                let map_idx = bgtilemap_scan(col, row) & 0x1FF;
                let code = usize::from(self.bgram[map_idx]) + bank_off;
                let tile = self.bgtiles.tile(code);
                if tile.len() < 256 {
                    continue;
                }
                let pix = usize::from(tile[row_off + tile_px]);
                if pix == 0 {
                    continue;
                }
                screen.set_pixel(sx as u32, fb_y, self.palette_rgba[(0x10 + pix) % 48]);
            }
        }
    }

    fn draw_sprites(&self, screen: &mut DecoScreen) {
        let flip = self.flip_screen;
        for offs in (0..self.spriteram.len()).step_by(4) {
            let attr = self.spriteram[offs];
            if (attr & 0x01) == 0 {
                continue;
            }
            let mut flipy = (attr & 0x02) != 0;
            let mut flipx = (attr & 0x04) != 0;
            let color = usize::from((attr & 0x08) >> 3);
            let sizey = (attr & 0x10) != 0;
            let code = (usize::from(attr & 0x60) << 3) | usize::from(self.spriteram[offs + 1]);

            let mut sx = 240 - i32::from(self.spriteram[offs + 3]);
            if sx < -7 {
                sx += 256;
            }
            let mut sy = 240 - i32::from(self.spriteram[offs + 2]);

            if flip {
                sx = 240 - sx;
                flipx = !flipx;
                sy = 240 - sy;
                flipy = !flipy;
                if sizey {
                    sy += 16;
                }
                if sy > 240 {
                    sy -= 256;
                }
            }

            let pal_base = color * 8;
            for wrapy in [0i32, 256i32] {
                if sizey {
                    let y_top = sy + if flipy { 0 } else { -16 } + wrapy;
                    let y_bot = sy + if flipy { -16 } else { 0 } + wrapy;
                    self.blit_sprite_tile(screen, code & !1, pal_base, flipx, flipy, sx, y_top);
                    self.blit_sprite_tile(screen, code | 1, pal_base, flipx, flipy, sx, y_bot);
                } else {
                    self.blit_sprite_tile(screen, code, pal_base, flipx, flipy, sx, sy + wrapy);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn blit_sprite_tile(
        &self,
        screen: &mut DecoScreen,
        code: usize,
        pal_base: usize,
        flipx: bool,
        flipy: bool,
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
            let src_y = if flipy { 15 - py } else { py } as usize;
            let row = src_y * 16;
            let fb_y = (dst_y - VISIBLE_Y_MIN) as u32;
            for px in 0..16i32 {
                let dst_x = sx + px;
                if !(0..SCREEN_W as i32).contains(&dst_x) {
                    continue;
                }
                let src_x = if flipx { 15 - px } else { px } as usize;
                let pix = usize::from(tile[row + src_x]);
                if pix == 0 {
                    continue;
                }
                screen.set_pixel(dst_x as u32, fb_y, self.palette_rgba[(pal_base + pix) % 48]);
            }
        }
    }

    fn render_screen(&self, screen: &mut DecoScreen) {
        screen.clear(self.palette_rgba[0x10]);
        self.draw_fg_layer(screen, false); // low priority foreground
        self.draw_bg_layer(screen);
        self.draw_sprites(screen);
        self.draw_fg_layer(screen, true); // high priority foreground
    }
}

struct MasterBus<'a>(&'a mut MetlclshHw);

impl M6809Bus for MasterBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x7FFF => self.0.main_rom[a],
            0x8000..=0x9FFF => self.0.shared_ram[a - 0x8000],
            0xA000..=0xBFFF => self.0.main_rom[a],
            0xC000 => self.0.in0_dsw,
            0xC001 => self.0.in1_p1,
            0xC002 => self.0.in2_p2,
            0xC003 => self.0.dsw2_port(),
            0xC800..=0xC82F => self.0.palette_lo[a - 0xC800],
            0xCC00..=0xCC2F => self.0.palette_hi[a - 0xCC00],
            0xD000..=0xD001 => self.0.ym1.read_port((addr & 1) as u8),
            0xD800..=0xDFFF => self.0.fgram[a - 0xD800],
            0xE000..=0xE001 => self.0.ym2.read_port((addr & 1) as u8),
            0xE800..=0xE9FF => self.0.spriteram[a - 0xE800],
            0xFFF0..=0xFFFF => self.0.main_rom[a],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x8000..=0x9FFF => self.0.shared_ram[a - 0x8000] = val,
            0xC0C2 => self.0.sub_irq_line = true,
            0xC0C3 => self.0.main_nmi_line = false,
            0xC800..=0xC82F => {
                let idx = a - 0xC800;
                self.0.palette_lo[idx] = val;
                self.0.update_palette_entry(idx);
            }
            0xCC00..=0xCC2F => {
                let idx = a - 0xCC00;
                self.0.palette_hi[idx] = val;
                self.0.update_palette_entry(idx);
            }
            0xD000..=0xD001 => self.0.ym1.write_port((addr & 1) as u8, val),
            0xD800..=0xDFFF => self.0.fgram[a - 0xD800] = val,
            0xE000..=0xE001 => self.0.ym2.write_port((addr & 1) as u8, val),
            0xE800..=0xE9FF => self.0.spriteram[a - 0xE800] = val,
            _ => {}
        }
    }
}

struct SlaveBus<'a>(&'a mut MetlclshHw);

impl M6809Bus for SlaveBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x7FFF => self.0.sub_rom[a],
            0x8000..=0x9FFF => self.0.shared_ram[a - 0x8000],
            0xC000 => self.0.in0_dsw,
            0xC001 => self.0.in1_p1,
            0xC002 => self.0.in2_p2,
            0xC003 => self.0.dsw2_port(),
            0xD000..=0xD7FF => {
                let off = a - 0xD000;
                if (self.0.rambank & 1) != 0 { self.0.bgram[off] } else { self.0.otherram[off] }
            }
            0xFFF0..=0xFFFF => self.0.sub_rom[a],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x8000..=0x9FFF => self.0.shared_ram[a - 0x8000] = val,
            0xC000 => {
                if (val & 0x04) == 0 {
                    self.0.gfxbank = val & 0x03;
                }
            }
            0xC0C0 => self.0.main_nmi_line = true,
            0xC0C1 => self.0.sub_irq_line = false,
            0xD000..=0xD7FF => {
                let off = a - 0xD000;
                if self.0.write_mask != 0 {
                    let mask = self.0.write_mask;
                    self.0.otherram[off] = (self.0.otherram[off] & !mask) | (val & mask);
                } else {
                    self.0.bgram[off] = val;
                }
            }
            0xE301 => self.0.flip_screen = (val & 1) != 0,
            0xE401 => {
                self.0.rambank = val & 1;
                if (val & 1) != 0 {
                    self.0.write_mask = 0;
                } else {
                    let shift = (val >> 1) & 7;
                    self.0.write_mask = 1u8 << shift;
                }
            }
            0xE402 => self.0.scrollx[0] = val,
            0xE403 => self.0.scrollx[1] = val,
            0xE417 => self.0.sub_nmi_line = false,
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------
// Input & DIP helpers
// ---------------------------------------------------------------------------

fn build_dsw_in0(config: &DriverConfig) -> u8 {
    // Default: Coinage 1C/1C (0x03), Unknowns off (0x1C), Demo Sounds On (0x00), Cheats off (0xC0) => 0xDF.
    if config.dip_a != 0 { config.dip_a } else { 0xDF }
}

fn build_dsw2_base(config: &DriverConfig) -> u8 {
    // Default: Lives 3 (0x01), Enemies Speed Low (0x02), Enemies Energy Low (0x04),
    // Time 90 (0x08), Flip Screen Off (0x10) => 0x1F.
    let mut v = if config.dip_b != 0 { config.dip_b & 0x1F } else { 0x1F };
    match config.difficulty {
        Difficulty::Default => {}
        Difficulty::Easiest | Difficulty::Easy => v |= 0x0E,
        Difficulty::Normal => v = (v & !0x06) | 0x06,
        Difficulty::Hard => v = (v & !0x06) | 0x02,
        Difficulty::Hardest => v &= !0x0E,
    }
    v
}

// ---------------------------------------------------------------------------
// Top-level ArcadeDriver implementation
// ---------------------------------------------------------------------------

struct MetlclshDriver {
    main_cpu: M6809Cpu,
    sub_cpu: M6809Cpu,
    hw: MetlclshHw,
    screen: DecoScreen,
    mixer: AudioMixer,

    main_cyc_rem: u64,
    sub_cyc_rem: u64,
    ym1_clk_rem: u64,
    ym2_clk_rem: u64,
    frame_sample_rem: u64,

    ym1_buf: Vec<i16>,
    ym2_buf: Vec<i16>,
}

impl MetlclshDriver {
    fn sync_irqs(&mut self) {
        self.main_cpu.set_irq(self.hw.ym2.irq());
        self.main_cpu.set_nmi(self.hw.main_nmi_line);
        self.sub_cpu.set_irq(self.hw.sub_irq_line);
        self.sub_cpu.set_nmi(self.hw.sub_nmi_line);
    }

    /// Steps whichever CPU is behind in time, so neither sees the other's writes early.
    /// The command handshake needs it: the sub CPU clears its command byte, then acks its
    /// IRQ; the main CPU's next command must not land between the two.
    fn run_cpus_interleaved(&mut self, main_budget: i32, sub_budget: i32) {
        let (main_total, sub_total) = (i64::from(main_budget.max(0)), i64::from(sub_budget.max(0)));
        let (mut main_done, mut sub_done) = (0i64, 0i64);
        while main_done < main_total || sub_done < sub_total {
            self.sync_irqs();
            let main_next = sub_done >= sub_total
                || (main_done < main_total && main_done * sub_total <= sub_done * main_total);
            if main_next {
                let mut bus = MasterBus(&mut self.hw);
                main_done += i64::from(self.main_cpu.step(&mut bus));
            } else {
                let mut bus = SlaveBus(&mut self.hw);
                sub_done += i64::from(self.sub_cpu.step(&mut bus));
            }
        }
        self.sync_irqs();
    }
}

impl ArcadeDriver for MetlclshDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.hw.desc
    }

    fn hardware_summary(&self) -> String {
        "2x M6809 @ 1.50 MHz, YM2203 @ 1.50 MHz + YM3526 @ 3.00 MHz, 256x240".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        if input.dip_a != 0 {
            self.hw.in0_dsw = input.dip_a;
        }
        if input.dip_b != 0 {
            self.hw.dsw2_base = input.dip_b & 0x1F;
        }

        // P1 (IN1): R, L, U, D, B1, B2, START1, START2 (active-low).
        let p0 = input.pads[0];
        let p1 = input.pads[1];
        let mut in1 = 0xFFu8;
        if p0.has(ArcadePad::RIGHT) {
            in1 &= !0x01;
        }
        if p0.has(ArcadePad::LEFT) {
            in1 &= !0x02;
        }
        if p0.has(ArcadePad::UP) {
            in1 &= !0x04;
        }
        if p0.has(ArcadePad::DOWN) {
            in1 &= !0x08;
        }
        if p0.has(ArcadePad::BTN1) {
            in1 &= !0x10;
        }
        if p0.has(ArcadePad::BTN2) {
            in1 &= !0x20;
        }
        if p0.has(ArcadePad::START) {
            in1 &= !0x40;
        }
        if p1.has(ArcadePad::START) {
            in1 &= !0x80;
        }
        self.hw.in1_p1 = in1;

        // P2 / Coins (IN2): P2 R, L, U, D, B1, B2, COIN1, COIN2 (active-low).
        let mut in2 = 0xFFu8;
        if p1.has(ArcadePad::RIGHT) {
            in2 &= !0x01;
        }
        if p1.has(ArcadePad::LEFT) {
            in2 &= !0x02;
        }
        if p1.has(ArcadePad::UP) {
            in2 &= !0x04;
        }
        if p1.has(ArcadePad::DOWN) {
            in2 &= !0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            in2 &= !0x10;
        }
        if p1.has(ArcadePad::BTN2) {
            in2 &= !0x20;
        }
        let coin1 = p0.has(ArcadePad::COIN);
        let coin2 = p1.has(ArcadePad::COIN);
        let service = p0.has(ArcadePad::SERVICE) || input.service_active;
        if coin1 {
            in2 &= !0x40;
        }
        if coin2 {
            in2 &= !0x80;
        }
        self.hw.in2_p2 = in2;
        self.hw.service_held = service;

        // Coin/service press asserts Sub CPU NMI (cleared by Sub CPU write to 0xE417).
        let coin_mask = (u8::from(coin1)) | (u8::from(coin2) << 1) | (u8::from(service) << 2);
        let rising = coin_mask & !self.hw.prev_coin_mask;
        self.hw.prev_coin_mask = coin_mask;
        if rising != 0 {
            self.hw.sub_nmi_line = true;
        }

        self.ym1_buf.clear();
        self.ym2_buf.clear();

        let denom = REFRESH_HZ_MILLI * u64::from(TOTAL_SCANLINES);
        let main_hz = CPU_HZ * u64::from(self.hw.cpu_speed_percent.clamp(25, 400)) / 100;

        for line in 0..TOTAL_SCANLINES {
            self.hw.vblank = line < VISIBLE_Y_MIN as u32 || line >= VISIBLE_Y_MAX as u32;

            let mnum = main_hz * 1_000 + self.main_cyc_rem;
            let main_cycles = (mnum / denom) as i32;
            self.main_cyc_rem = mnum % denom;

            let snum = CPU_HZ * 1_000 + self.sub_cyc_rem;
            let sub_cycles = (snum / denom) as i32;
            self.sub_cyc_rem = snum % denom;

            self.run_cpus_interleaved(main_cycles, sub_cycles);

            // Step YM2203 at its exact native sample rate.
            let y1_cps = u64::from(self.hw.ym1.clocks_per_sample().max(1));
            let y1_num = YM2203_HZ * 1_000 + self.ym1_clk_rem;
            let y1_samples = (y1_num / (denom * y1_cps)) as u32;
            self.ym1_clk_rem = y1_num % (denom * y1_cps);
            if render_audio {
                for _ in 0..y1_samples {
                    self.ym1_buf.push(half(
                        self.hw
                            .ym1
                            .step_sample_mixed(route(0.50, YM2203_FM), route(0.10, YM2203_SSG)),
                    ));
                }
            } else if y1_samples > 0 {
                self.hw.ym1.step_timers_only(y1_samples);
            }

            // Step YM3526 (OPL1) at its exact native sample rate (drives Master CPU IRQ).
            let y2_cps = u64::from(self.hw.ym2.clocks_per_sample().max(1));
            let y2_num = YM3526_HZ * 1_000 + self.ym2_clk_rem;
            let y2_samples = (y2_num / (denom * y2_cps)) as u32;
            self.ym2_clk_rem = y2_num % (denom * y2_cps);
            if render_audio {
                for _ in 0..y2_samples {
                    self.ym2_buf.push(self.hw.ym2.step_sample());
                }
            } else if y2_samples > 0 {
                self.hw.ym2.step_timers_only(y2_samples);
            }
            self.sync_irqs();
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
            self.mixer.mix_resampled_mono(&self.ym1_buf, DOUBLE);
            self.mixer.mix_resampled_mono(&self.ym2_buf, route(0.50, OPL));
            let _ = self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.hw.reset();
        {
            let mut bus = MasterBus(&mut self.hw);
            self.main_cpu.reset(&mut bus);
        }
        {
            let mut bus = SlaveBus(&mut self.hw);
            self.sub_cpu.reset(&mut bus);
        }
        self.mixer.reset();
        self.main_cyc_rem = 0;
        self.sub_cyc_rem = 0;
        self.ym1_clk_rem = 0;
        self.ym2_clk_rem = 0;
        self.frame_sample_rem = 0;
        self.ym1_buf.clear();
        self.ym2_buf.clear();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.in0_dsw = build_dsw_in0(config);
        self.hw.dsw2_base = build_dsw2_base(config);
        self.hw.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
    }

    fn fast_boot_frames(&self) -> usize {
        60
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MCLS", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.hw.shared_ram.state(io);
            self.hw.fgram.state(io);
            self.hw.spriteram.state(io);
            self.hw.bgram.state(io);
            self.hw.otherram.state(io);
            self.hw.palette_lo.state(io);
            self.hw.palette_hi.state(io);
            self.hw.rambank.state(io);
            self.hw.write_mask.state(io);
            self.hw.gfxbank.state(io);
            self.hw.scrollx.state(io);
            self.hw.flip_screen.state(io);
            self.hw.vblank.state(io);
            self.hw.main_nmi_line.state(io);
            self.hw.sub_irq_line.state(io);
            self.hw.sub_nmi_line.state(io);
            self.hw.prev_coin_mask.state(io);
            self.hw.ym1.state(io);
            self.hw.ym2.state(io);
            self.main_cyc_rem.state(io);
            self.sub_cyc_rem.state(io);
            self.ym1_clk_rem.state(io);
            self.ym2_clk_rem.state(io);
            self.frame_sample_rem.state(io);
            self.mixer.state(io);
        });
        if io.loading() {
            self.hw.rebuild_palette();
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.shared_ram)
    }
}

/// Creates a Metal Clash (`metlclsh`) arcade board driver instance.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    if rom_set.desc.shortname != "metlclsh" {
        return Err(format!("unsupported metlclsh set '{}'", rom_set.desc.shortname));
    }

    let mut main_rom =
        rom_set.region("maincpu").ok_or_else(|| "missing maincpu ROM region".to_owned())?.to_vec();
    main_rom.resize(0x10000, 0xFF);
    let main_vecs = main_rom[0x7FF0..0x8000].to_vec();
    main_rom[0xFFF0..0x10000].copy_from_slice(&main_vecs);

    let mut sub_rom =
        rom_set.region("sub").ok_or_else(|| "missing sub ROM region".to_owned())?.to_vec();
    sub_rom.resize(0x10000, 0xFF);
    let sub_vecs = sub_rom[0x7FF0..0x8000].to_vec();
    sub_rom[0xFFF0..0x10000].copy_from_slice(&sub_vecs);

    let sprites_raw =
        rom_set.region("sprites").ok_or_else(|| "missing sprites ROM region".to_owned())?;
    let bgtiles_raw =
        rom_set.region("bgtiles").ok_or_else(|| "missing bgtiles ROM region".to_owned())?;
    let fgtiles_raw =
        rom_set.region("fgtiles").ok_or_else(|| "missing fgtiles ROM region".to_owned())?;

    let bgtiles_descattered = descatter_bgtiles(bgtiles_raw);
    let fg_slice =
        if fgtiles_raw.len() >= 0x8000 { &fgtiles_raw[0x4000..0x8000] } else { fgtiles_raw };

    let hw = MetlclshHw {
        desc: rom_set.desc,
        main_rom,
        sub_rom,
        sprites: decode_sprites(sprites_raw),
        bgtiles: decode_bgtiles(&bgtiles_descattered),
        fgtiles: decode_fgtiles(fg_slice),
        shared_ram: vec![0; 0x2000],
        fgram: vec![0; 0x0800],
        spriteram: vec![0; 0x0200],
        bgram: vec![0; 0x0800],
        otherram: vec![0; 0x0800],
        palette_lo: [0; 48],
        palette_hi: [0; 48],
        palette_rgba: [[0, 0, 0, 0xFF]; 48],
        rambank: 0,
        write_mask: 0,
        gfxbank: 0,
        scrollx: [0; 2],
        flip_screen: false,
        vblank: false,
        main_nmi_line: false,
        sub_irq_line: false,
        sub_nmi_line: false,
        prev_coin_mask: 0,
        ym1: Ym2203::new(),
        ym2: Opl::ym3526(),
        in0_dsw: build_dsw_in0(config),
        in1_p1: 0xFF,
        in2_p2: 0xFF,
        dsw2_base: build_dsw2_base(config),
        service_held: false,
        cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
    };

    let mut drv = MetlclshDriver {
        main_cpu: M6809Cpu::new(),
        sub_cpu: M6809Cpu::new(),
        hw,
        screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        main_cyc_rem: 0,
        sub_cyc_rem: 0,
        ym1_clk_rem: 0,
        ym2_clk_rem: 0,
        frame_sample_rem: 0,
        ym1_buf: Vec::with_capacity(1024),
        ym2_buf: Vec::with_capacity(1024),
    };
    drv.reset();
    Ok(Box::new(drv))
}
