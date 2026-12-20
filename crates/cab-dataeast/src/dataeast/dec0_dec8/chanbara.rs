//! Data East Chanbara (`DE-0207-0`) arcade board driver.
//!
//! Covers the `chanbara` set from audited MAME `mame0289` (`src/mame/dataeast/chanbara.cpp`,
//! `BSD-3-Clause`):
//! - Main CPU: Motorola MC6809E @ 1.500 MHz (`12 MHz / 8`), with 2-bank 16 KiB background data ROM
//!   switched via YM2203 SSG Port B bit 2.
//! - Sound & I/O: Yamaha YM2203 (OPN) @ 1.500 MHz (`12 MHz / 8`) driving M6809 IRQ, vertical
//!   scroll register via SSG Port A + Port B bit 0, screen flip via Port B bit 1, and ROM bank
//!   via Port B bit 2.
//! - Video: DECO CRTC (`256x240` visible within `384x272` @ `57.445 Hz`, `ROT270`), 32x32 8x8
//!   2bpp text layer, 16x32 16x16 3bpp vertically scrolling background layer, 16x16/16x32 3bpp
//!   sprites with per-sprite background/text priority masking, and 256-entry RGB color PROMs.

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::levels::{DOUBLE, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Palette};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu};
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;

use crate::dataeast::shared::DecoScreen;
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Data East Chanbara hardware.
pub const DRIVER_ID: &str = "deco_chanbara";

/// Static driver factory entry for Data East Chanbara hardware.
pub const FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Data East Chanbara (DE-0207-0)",
    create: create_driver,
};

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 240;
const VIS_Y_MIN: i32 = 8;
const VIS_Y_MAX: i32 = 248;
const TOTAL_LINES: u32 = 272;
const PIXEL_CLOCK_HZ: f64 = 6_000_000.0;
const REFRESH_HZ: f64 = PIXEL_CLOCK_HZ / (384.0 * 272.0);
const REFRESH_HZ_MILLI: u64 = 57_445;
const CYCLES_PER_LINE: u32 = 96; // 1.5 MHz CPU clock = 6 MHz pixel clock / 4; 384 / 4 = 96.

const CHANBARA_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

static CHANBARA_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "cp01.16c",
        size: 0x4000,
        crc32: 0xa0c3_c24c,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cp00-2.17c",
        size: 0x4000,
        crc32: 0xa045_e463,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
];

static CHANBARA_USER1: &[RomEntry] = &[RomEntry {
    name: "cp02.14c",
    size: 0x8000,
    crc32: 0xc2b6_6cea,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static CHANBARA_GFX1: &[RomEntry] = &[RomEntry {
    name: "cp12.17h",
    size: 0x2000,
    crc32: 0xb87b_96de,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static CHANBARA_GFX3: &[RomEntry] = &[RomEntry {
    name: "cp13.15h",
    size: 0x4000,
    crc32: 0x2dc3_8c3d,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static CHANBARA_GFX4: &[RomEntry] = &[RomEntry {
    name: "cp14.13h",
    size: 0x2000,
    crc32: 0xd31d_b368,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static CHANBARA_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "cp05.9c",
        size: 0x4000,
        crc32: 0xdf2d_c3cb,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cp04.10c",
        size: 0x4000,
        crc32: 0xf7dc_e87b,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cp03.12c",
        size: 0x4000,
        crc32: 0xdea2_47fb,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cp08.5c",
        size: 0x4000,
        crc32: 0x4cf3_5192,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cp07.6c",
        size: 0x4000,
        crc32: 0x0e37_27f2,
        offset: 0x14000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cp06.7c",
        size: 0x4000,
        crc32: 0x2f33_7c08,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cp11.1c",
        size: 0x4000,
        crc32: 0x33e6_160a,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cp10.2c",
        size: 0x4000,
        crc32: 0xbfa3_24c0,
        offset: 0x24000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cp09.4c",
        size: 0x4000,
        crc32: 0x3f58_b647,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];

static CHANBARA_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "cp17.4k",
        size: 0x0100,
        crc32: 0xcf03_706e,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cp16.5k",
        size: 0x0100,
        crc32: 0x5fed_c8ba,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cp15.6k",
        size: 0x0100,
        crc32: 0x6559_36eb,
        offset: 0x0200,
        flags: RomFlags::NONE,
    },
];

static CHANBARA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: CHANBARA_MAIN },
    RomRegionDesc { name: "user1", total_size: 0x8000, fill_byte: 0x00, entries: CHANBARA_USER1 },
    RomRegionDesc { name: "gfx1", total_size: 0x2000, fill_byte: 0x00, entries: CHANBARA_GFX1 },
    RomRegionDesc { name: "gfx3", total_size: 0x8000, fill_byte: 0x00, entries: CHANBARA_GFX3 },
    RomRegionDesc { name: "gfx4", total_size: 0x8000, fill_byte: 0x00, entries: CHANBARA_GFX4 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: CHANBARA_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x0300, fill_byte: 0x00, entries: CHANBARA_PROMS },
];

static CHANBARA_DESC: RomSetDesc = RomSetDesc {
    shortname: "chanbara",
    parent: None,
    bios: None,
    description: "Chanbara (Japan)",
    year: "1985",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: CHANBARA_SCREEN,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: CHANBARA_REGIONS,
};

/// All static ROM set descriptors for the `deco_chanbara` board family.
pub static ROM_SETS: &[&RomSetDesc] = &[&CHANBARA_DESC];

/// Reads a single bit from `rom` using MAME's MSB-first bit offset convention.
#[inline]
fn rom_bit(rom: &[u8], bit_pos: usize) -> u8 {
    let byte_idx = bit_pos >> 3;
    if byte_idx >= rom.len() {
        return 0;
    }
    let shift = 7 - (bit_pos & 7);
    (rom[byte_idx] >> shift) & 1
}

/// Decodes Chanbara's 8x8 2bpp text tiles (`tilelayout`, 512 tiles from `0x2000` bytes).
fn decode_text_tiles(rom: &[u8]) -> Vec<u8> {
    let half_bits = (rom.len() / 2) * 8;
    let count = (rom.len() / 2) / 8;
    let planes = [0usize, 4usize];
    let xoff = [half_bits, half_bits + 1, half_bits + 2, half_bits + 3, 0, 1, 2, 3];
    let mut out = vec![0u8; count * 64];
    for t in 0..count {
        let base = t * 64;
        let dst = t * 64;
        for y in 0..8 {
            let yoff = y * 8;
            for (x, &xo) in xoff.iter().enumerate() {
                let b1 = rom_bit(rom, base + planes[0] + yoff + xo);
                let b0 = rom_bit(rom, base + planes[1] + yoff + xo);
                out[dst + y * 8 + x] = (b1 << 1) | b0;
            }
        }
    }
    out
}

/// Expands `gfx4` (`cp14.13h`) into the upper half of `gfx3` per `init_chanbara()` and
/// decodes Chanbara's 16x16 3bpp background tiles (`tile16layout`, 256 tiles).
fn decode_bg_tiles(gfx3_raw: &[u8], gfx4_raw: &[u8]) -> Vec<u8> {
    let mut gfx3 = vec![0u8; 0x8000];
    let copy_len = gfx3_raw.len().min(0x4000);
    gfx3[..copy_len].copy_from_slice(&gfx3_raw[..copy_len]);

    if gfx4_raw.len() >= 0x2000 {
        for i in 0..0x1000 {
            gfx3[0x4000 + i + 0x1000] = gfx4_raw[i] & 0xF0;
            gfx3[0x4000 + i] = (gfx4_raw[i] & 0x0F) << 4;
            gfx3[0x4000 + i + 0x3000] = gfx4_raw[i + 0x1000] & 0xF0;
            gfx3[0x4000 + i + 0x2000] = (gfx4_raw[i + 0x1000] & 0x0F) << 4;
        }
    }

    let q_bits = 0x2000 * 8;
    let h_bits = 0x4000 * 8;
    let count = 0x2000 / 32; // 256 tiles
    let planes = [h_bits, 0usize, 4usize];
    let xoff = [
        16 * 8 + q_bits,
        16 * 8 + q_bits + 1,
        16 * 8 + q_bits + 2,
        16 * 8 + q_bits + 3,
        0,
        1,
        2,
        3,
        q_bits,
        q_bits + 1,
        q_bits + 2,
        q_bits + 3,
        16 * 8,
        16 * 8 + 1,
        16 * 8 + 2,
        16 * 8 + 3,
    ];

    let mut out = vec![0u8; count * 256];
    for t in 0..count {
        let base = t * 256;
        let dst = t * 256;
        for y in 0..16 {
            let yoff = y * 8;
            for (x, &xo) in xoff.iter().enumerate() {
                let b2 = rom_bit(&gfx3, base + planes[0] + yoff + xo);
                let b1 = rom_bit(&gfx3, base + planes[1] + yoff + xo);
                let b0 = rom_bit(&gfx3, base + planes[2] + yoff + xo);
                out[dst + y * 16 + x] = (b2 << 2) | (b1 << 1) | b0;
            }
        }
    }
    out
}

/// Decodes Chanbara's 16x16 3bpp sprites (`spritelayout`, 2048 tiles from `0x30000` bytes).
fn decode_sprites(rom: &[u8]) -> Vec<u8> {
    let third_bytes = rom.len() / 3;
    let third_bits = third_bytes * 8;
    let count = third_bytes / 32;
    let planes = [2 * third_bits, third_bits, 0usize];
    let xoff = [128, 129, 130, 131, 132, 133, 134, 135, 0, 1, 2, 3, 4, 5, 6, 7];
    let mut out = vec![0u8; count * 256];
    for t in 0..count {
        let base = t * 256;
        let dst = t * 256;
        for y in 0..16 {
            let yoff = y * 8;
            for (x, &xo) in xoff.iter().enumerate() {
                let b2 = rom_bit(rom, base + planes[0] + yoff + xo);
                let b1 = rom_bit(rom, base + planes[1] + yoff + xo);
                let b0 = rom_bit(rom, base + planes[2] + yoff + xo);
                out[dst + y * 16 + x] = (b2 << 2) | (b1 << 1) | b0;
            }
        }
    }
    out
}

/// Expands a 4-bit color nibble to 8-bit (`pal4bit`).
#[inline]
const fn pal4bit(v: u8) -> u8 {
    let n = v & 0x0F;
    (n << 4) | n
}

/// Initializes the 256-entry Chanbara palette from the 3x256-byte R/G/B color PROMs.
fn init_palette(proms: &[u8]) -> Palette {
    let mut pal = Palette::new(256);
    if proms.len() >= 0x300 {
        for i in 0..256 {
            let r = pal4bit(proms[i].wrapping_shl(1));
            let g = pal4bit(proms[256 + i].wrapping_shl(1));
            let b = pal4bit(proms[512 + i].wrapping_shl(1));
            pal.set_rgb(i, r, g, b);
        }
    }
    pal
}

/// Parameters for blitting one 16x16 sprite tile in Chanbara.
#[derive(Clone, Copy)]
struct ChanbaraSpriteDraw {
    code: usize,
    color: usize,
    flipx: bool,
    flipy: bool,
    sx: i32,
    sy: i32,
    pri_mask: u32,
}

/// Inner board state borrowed by the M6809 bus adapter.
struct ChanbaraHw {
    desc: &'static RomSetDesc,
    main_rom: Vec<u8>,
    user1_rom: Vec<u8>,
    text_tiles: Vec<u8>,
    text_count: usize,
    bg_tiles: Vec<u8>,
    bg_count: usize,
    sprite_tiles: Vec<u8>,
    sprite_count: usize,
    palette: Palette,

    work_ram: [u8; 0x0800],
    videoram0: [u8; 0x0400],
    colorram0: [u8; 0x0400],
    spriteram: [u8; 0x0100],
    videoram1: [u8; 0x0200],
    colorram1: [u8; 0x0200],

    scroll: u16,
    flip_screen: bool,
    rom_bank: u8,
    vblank: bool,

    ym: Ym2203,
    ym_clock_acc: u32,
    ym_mono_buf: Vec<i16>,
    frame_sample_rem: u64,
    mixer: AudioMixer,

    input: FrameInput,
    dsw1_base: u8,
    cpu_speed_percent: u32,
    screen: DecoScreen,
}

impl ChanbaraHw {
    fn ym_porta_w(&mut self, data: u8) {
        self.scroll = (self.scroll & !0x00FF) | u16::from(data);
    }

    fn ym_portb_w(&mut self, data: u8) {
        self.scroll = (self.scroll & 0x00FF) | ((u16::from(data) << 8) & 0x0100);
        self.flip_screen = (data & 0x02) != 0;
        self.rom_bank = (data & 0x04) >> 2;
    }

    fn read_dsw1(&self) -> u8 {
        if self.input.dip_a != 0 { self.input.dip_a } else { self.dsw1_base }
    }

    fn read_system(&self) -> u8 {
        let mut v = 0x7Fu8;
        if self.input.pads[0].has(ArcadePad::START) {
            v &= !0x01;
        }
        if self.input.pads[1].has(ArcadePad::START) {
            v &= !0x02;
        }
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x10;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x20;
        }
        if self.input.pads[0].has(ArcadePad::SERVICE) || self.input.service_active {
            v &= !0x40;
        }
        if self.vblank {
            v |= 0x80;
        }
        v
    }

    fn read_player(&self, player: usize) -> u8 {
        let pad = self.input.pads[player];
        let axes = self.input.axes[player];
        let mut v = 0xFFu8;

        // Left stick (bits 4..7): D-pad or left analog stick.
        let lx = i32::from(axes[0]);
        let ly = i32::from(axes[1]);
        let left_down = pad.has(ArcadePad::DOWN) || (ly < -12_000 && ly.abs() >= lx.abs());
        let left_up = pad.has(ArcadePad::UP) || (ly > 12_000 && ly.abs() >= lx.abs());
        let left_left = pad.has(ArcadePad::LEFT) || (lx < -12_000 && lx.abs() > ly.abs());
        let left_right = pad.has(ArcadePad::RIGHT) || (lx > 12_000 && lx.abs() > ly.abs());

        if left_down {
            v &= !0x10;
        }
        if left_up {
            v &= !0x20;
        }
        if left_left {
            v &= !0x40;
        }
        if left_right {
            v &= !0x80;
        }

        // Right stick (bits 0..3): right analog stick or action buttons BTN1..BTN4.
        let rx = i32::from(axes[2]);
        let ry = i32::from(axes[3]);
        let right_down = pad.has(ArcadePad::BTN4) || (ry < -12_000 && ry.abs() >= rx.abs());
        let right_up = pad.has(ArcadePad::BTN3) || (ry > 12_000 && ry.abs() >= rx.abs());
        let right_left = pad.has(ArcadePad::BTN1) || (rx < -12_000 && rx.abs() > ry.abs());
        let right_right = pad.has(ArcadePad::BTN2) || (rx > 12_000 && rx.abs() > ry.abs());

        if right_down {
            v &= !0x01;
        }
        if right_up {
            v &= !0x02;
        }
        if right_left {
            v &= !0x04;
        }
        if right_right {
            v &= !0x08;
        }

        v
    }

    fn cpu_read(&self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x07FF => self.work_ram[a],
            0x0800..=0x0BFF => self.videoram0[a - 0x0800],
            0x0C00..=0x0FFF => self.colorram0[a - 0x0C00],
            0x1000..=0x10FF => self.spriteram[a - 0x1000],
            0x1800..=0x19FF => self.videoram1[a - 0x1800],
            0x1A00..=0x1BFF => self.colorram1[a - 0x1A00],
            0x2000 => self.read_dsw1(),
            0x2001 => self.read_system(),
            0x2002 => self.read_player(1),
            0x2003 => self.read_player(0),
            0x3800..=0x3801 => self.ym.read_port((addr & 1) as u8),
            0x4000..=0x7FFF => {
                let bank_base = usize::from(self.rom_bank & 1) * 0x4000;
                self.user1_rom[bank_base + (a - 0x4000)]
            }
            0x8000..=0xFFFF => self.main_rom[a],
            _ => 0xFF,
        }
    }

    fn cpu_write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x07FF => self.work_ram[a] = val,
            0x0800..=0x0BFF => self.videoram0[a - 0x0800] = val,
            0x0C00..=0x0FFF => self.colorram0[a - 0x0C00] = val,
            0x1000..=0x10FF => self.spriteram[a - 0x1000] = val,
            0x1800..=0x19FF => self.videoram1[a - 0x1800] = val,
            0x1A00..=0x1BFF => self.colorram1[a - 0x1A00] = val,
            0x3800..=0x3801 => {
                let port = (addr & 1) as u8;
                self.ym.write_port(port, val);
                if port == 1 {
                    match self.ym.addr {
                        0x0E => self.ym_porta_w(val),
                        0x0F => self.ym_portb_w(val),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn advance_ym(&mut self, clocks: u32, render_audio: bool) {
        self.ym_clock_acc = self.ym_clock_acc.saturating_add(clocks);
        let step = self.ym.clocks_per_sample();
        if render_audio {
            while self.ym_clock_acc >= step {
                self.ym_clock_acc -= step;
                self.ym_mono_buf.push(half(
                    self.ym.step_sample_mixed(route(1.0, YM2203_FM), route(1.0, YM2203_SSG)),
                ));
            }
        } else {
            let ticks = self.ym_clock_acc / step;
            if ticks > 0 {
                self.ym_clock_acc -= ticks * step;
                self.ym.step_timers_only(ticks);
            }
        }
    }

    fn draw_sprite_tile(&mut self, spr: ChanbaraSpriteDraw) {
        if self.sprite_count == 0 {
            return;
        }
        let tile_idx = spr.code % self.sprite_count;
        let tile_base = tile_idx * 256;
        let pal_base = 0x80 + (spr.color & 0x0F) * 8;

        for py in 0..16i32 {
            let screen_y = spr.sy + py;
            if !(VIS_Y_MIN..VIS_Y_MAX).contains(&screen_y) {
                continue;
            }
            let fb_y = (screen_y - VIS_Y_MIN) as u32;
            let src_y = if spr.flipy { 15 - py } else { py } as usize;
            let row = tile_base + src_y * 16;

            for px in 0..16i32 {
                let screen_x = spr.sx + px;
                if !(0..256).contains(&screen_x) {
                    continue;
                }
                let src_x = if spr.flipx { 15 - px } else { px } as usize;
                let pen = self.sprite_tiles[row + src_x];
                if pen == 0 {
                    continue;
                }
                let fb_x = screen_x as u32;
                let cur_pri = self.screen.priority_at(fb_x, fb_y);
                if ((1u32 << cur_pri) & spr.pri_mask) == 0 {
                    let rgba = self.palette.get((pal_base + usize::from(pen)) & 0xFF);
                    self.screen.set_pixel(fb_x, fb_y, rgba);
                }
            }
        }
    }

    fn render_frame(&mut self) {
        self.screen.clear([0, 0, 0, 0xFF]);

        // 1. Background layer (bg_tilemap[1]): 16x32 of 16x16 tiles (256x512), scrolled vertically.
        // Drawn opaque (pen 0 leaves pri = 0) and non-zero pens set pri |= 1.
        if self.bg_count > 0 {
            let scroll = i32::from(self.scroll);
            for fb_y in 0..SCREEN_H {
                let screen_y = fb_y as i32 + VIS_Y_MIN;
                let map_y = if self.flip_screen {
                    (255 - screen_y + scroll) & 511
                } else {
                    (screen_y + scroll) & 511
                } as usize;
                let row = map_y >> 4;
                let py = map_y & 15;

                for fb_x in 0..SCREEN_W {
                    let map_x = if self.flip_screen { 255 - fb_x as usize } else { fb_x as usize };
                    let col = map_x >> 4;
                    let idx = (row << 4) | col;
                    let code = usize::from(self.videoram1[idx]) % self.bg_count;
                    let col_byte = self.colorram1[idx];
                    let color = usize::from((col_byte >> 1) & 0x1F);
                    // TILE_FLIPXY(col_byte & 1): bit 0 flips the tile in Y (`chanbara.cpp`).
                    let tile_fy = (col_byte & 0x01) != 0;
                    let px = map_x & 15;
                    let ty = if tile_fy { 15 - py } else { py };
                    let pen = self.bg_tiles[code * 256 + ty * 16 + px];
                    let rgba = self.palette.get((color * 8 + usize::from(pen)) & 0xFF);
                    let pri = u8::from(pen != 0);
                    self.screen.set_pixel_with_prio(fb_x, fb_y, rgba, pri, 0xFF);
                }
            }
        }

        // 2. Text layer (bg_tilemap[0]): 32x32 of 8x8 2bpp tiles (256x256), pen 0 transparent,
        // non-zero pens set pri |= 2.
        if self.text_count > 0 {
            for fb_y in 0..SCREEN_H {
                let screen_y = fb_y as i32 + VIS_Y_MIN;
                let map_y =
                    if self.flip_screen { (255 - screen_y) as usize } else { screen_y as usize };
                let row = map_y >> 3;
                let py = map_y & 7;

                for fb_x in 0..SCREEN_W {
                    let map_x = if self.flip_screen { 255 - fb_x as usize } else { fb_x as usize };
                    let col = map_x >> 3;
                    let idx = (row << 5) | col;
                    let col_byte = self.colorram0[idx];
                    let code = (usize::from(self.videoram0[idx])
                        | (usize::from(col_byte & 1) << 8))
                        % self.text_count;
                    let color = usize::from((col_byte >> 1) & 0x1F);
                    let px = map_x & 7;
                    let pen = self.text_tiles[code * 64 + py * 8 + px];
                    if pen != 0 {
                        let rgba = self.palette.get((0x40 + color * 4 + usize::from(pen)) & 0xFF);
                        self.screen.set_pixel_with_prio(fb_x, fb_y, rgba, 2, 0xFF);
                    }
                }
            }
        }

        // 3. Sprites (32 entries, back-to-front from offset 0x7C down to 0x00).
        let mut offs = 0x80usize;
        while offs >= 4 {
            offs -= 4;
            let attr = self.spriteram[offs];
            if (attr & 0x01) == 0 {
                continue;
            }
            let hi = self.spriteram[offs + 0x80];
            let pri_mask = if (hi & 0x80) != 0 { 0xFFFC } else { 0xFFFE };
            let mut code = usize::from(self.spriteram[offs + 1]);
            if (hi & 0x10) != 0 {
                code += 0x200;
            }
            if (hi & 0x20) != 0 {
                code += 0x400;
            }
            if (hi & 0x40) != 0 {
                code += 0x100;
            }
            let color = usize::from(hi & 0x0F);
            let mut flipx = (attr & 0x04) != 0;
            let mut flipy = (attr & 0x02) != 0;
            let mut sx = (240 - i32::from(self.spriteram[offs + 3])) & 0xFF;
            let mut sy = (240 - i32::from(self.spriteram[offs + 2])) & 0xFF;

            if self.flip_screen {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            if (attr & 0x10) != 0 {
                // 16x32 double-height sprite
                code &= !1;
                if self.flip_screen {
                    sy += 16;
                }
                let flip_bit = usize::from(flipy);
                self.draw_sprite_tile(ChanbaraSpriteDraw {
                    code: code | (flip_bit ^ 1),
                    color,
                    flipx,
                    flipy,
                    sx,
                    sy,
                    pri_mask,
                });
                self.draw_sprite_tile(ChanbaraSpriteDraw {
                    code: code | flip_bit,
                    color,
                    flipx,
                    flipy,
                    sx,
                    sy: sy - 16,
                    pri_mask,
                });
            } else {
                // 16x16 sprite
                self.draw_sprite_tile(ChanbaraSpriteDraw {
                    code,
                    color,
                    flipx,
                    flipy,
                    sx,
                    sy,
                    pri_mask,
                });
            }
        }
    }
}

struct ChanbaraBus<'a>(&'a mut ChanbaraHw);

impl M6809Bus for ChanbaraBus<'_> {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        self.0.cpu_read(addr)
    }

    #[inline]
    fn write(&mut self, addr: u16, val: u8) {
        self.0.cpu_write(addr, val);
    }
}

/// Complete Data East Chanbara (`DE-0207-0`) arcade board driver.
pub struct ChanbaraDriver {
    main_cpu: M6809Cpu,
    hw: ChanbaraHw,
}

impl ChanbaraDriver {
    /// Instantiates a new Chanbara driver from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        if main_rom.len() < 0x10000 {
            main_rom.resize(0x10000, 0xFF);
        }
        let mut user1_rom = rom_set.require_region("user1")?.to_vec();
        if user1_rom.len() < 0x8000 {
            user1_rom.resize(0x8000, 0x00);
        }

        let gfx1 = rom_set.require_region("gfx1")?;
        let gfx3 = rom_set.require_region("gfx3")?;
        let gfx4 = rom_set.require_region("gfx4")?;
        let sprites_raw = rom_set.require_region("sprites")?;
        let proms = rom_set.require_region("proms")?;

        let text_tiles = decode_text_tiles(gfx1);
        let text_count = text_tiles.len() / 64;
        let bg_tiles = decode_bg_tiles(gfx3, gfx4);
        let bg_count = bg_tiles.len() / 256;
        let sprite_tiles = decode_sprites(sprites_raw);
        let sprite_count = sprite_tiles.len() / 256;
        let palette = init_palette(proms);

        let mut drv = Self {
            main_cpu: M6809Cpu::new(),
            hw: ChanbaraHw {
                desc: rom_set.desc,
                main_rom,
                user1_rom,
                text_tiles,
                text_count,
                bg_tiles,
                bg_count,
                sprite_tiles,
                sprite_count,
                palette,
                work_ram: [0; 0x0800],
                videoram0: [0; 0x0400],
                colorram0: [0; 0x0400],
                spriteram: [0; 0x0100],
                videoram1: [0; 0x0200],
                colorram1: [0; 0x0200],
                scroll: 0,
                flip_screen: false,
                rom_bank: 0,
                vblank: false,
                ym: Ym2203::new(),
                ym_clock_acc: 0,
                ym_mono_buf: Vec::with_capacity(512),
                frame_sample_rem: 0,
                mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
                input: FrameInput::default(),
                dsw1_base: 0x7F, // 1C/1C Coin A & B, Easy, 3 Lives, Bonus 50k/70k, Upright.
                cpu_speed_percent: 100,
                screen: DecoScreen::new(SCREEN_W, SCREEN_H),
            },
        };
        drv.apply_config(config);
        drv.reset();
        Ok(drv)
    }
}

impl ArcadeDriver for ChanbaraDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.hw.desc
    }

    fn hardware_summary(&self) -> String {
        "MC6809E @ 1.50 MHz + YM2203 @ 1.50 MHz (DE-0207-0)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.input = *input;
        self.hw.ym_mono_buf.clear();

        let line_cycles = ((u64::from(CYCLES_PER_LINE) * u64::from(self.hw.cpu_speed_percent))
            / 100)
            .max(1) as u32;

        // Frames start at VBLANK (line 248 of 272, `chanbara.cpp` `set_raw`), on the 6809's clock.
        let (start, _) = crate::frame::bounds(
            self.main_cpu.cycles(),
            u64::from(line_cycles) * u64::from(TOTAL_LINES),
        );
        for l in 0..TOTAL_LINES {
            let line = (VIS_Y_MAX as u32 + l) % TOTAL_LINES;
            self.hw.vblank = line < VIS_Y_MIN as u32 || line >= VIS_Y_MAX as u32;
            let line_start = start + i64::from(line_cycles) * i64::from(l);
            let line_end = (line_start + i64::from(line_cycles)) as u64;
            let mut ym_done = 0u32;
            while self.main_cpu.cycles() < line_end {
                let mut bus = ChanbaraBus(&mut self.hw);
                self.main_cpu.step(&mut bus);
                let ran = (self.main_cpu.cycles() as i64 - line_start) as u32;
                let ym_target = if self.hw.cpu_speed_percent == 100 {
                    ran.min(CYCLES_PER_LINE)
                } else {
                    ((u64::from(ran.min(line_cycles)) * u64::from(CYCLES_PER_LINE))
                        / u64::from(line_cycles)) as u32
                };
                if ym_target > ym_done {
                    self.hw.advance_ym(ym_target - ym_done, render_audio);
                    ym_done = ym_target;
                }
                self.main_cpu.set_irq(self.hw.ym.irq());
            }
            if ym_done < CYCLES_PER_LINE {
                self.hw.advance_ym(CYCLES_PER_LINE - ym_done, render_audio);
                self.main_cpu.set_irq(self.hw.ym.irq());
            }
        }

        let rate_milli = u64::from(DEFAULT_SAMPLE_RATE) * 1_000;
        let num = rate_milli + self.hw.frame_sample_rem;
        let stereo_frames = (num / REFRESH_HZ_MILLI) as usize;
        self.hw.frame_sample_rem = num % REFRESH_HZ_MILLI;

        if render_audio {
            self.hw.mixer.begin_frame(stereo_frames);
            self.hw.mixer.mix_resampled_mono(&self.hw.ym_mono_buf, DOUBLE);
            let _ = self.hw.mixer.finish_frame(false);
        } else {
            self.hw.mixer.begin_frame(0);
            let _ = self.hw.mixer.finish_frame(false);
        }

        if render_video {
            self.hw.render_frame();
        }
    }

    fn reset(&mut self) {
        self.hw.work_ram.fill(0);
        self.hw.videoram0.fill(0);
        self.hw.colorram0.fill(0);
        self.hw.spriteram.fill(0);
        self.hw.videoram1.fill(0);
        self.hw.colorram1.fill(0);
        self.hw.scroll = 0;
        self.hw.flip_screen = false;
        self.hw.rom_bank = 0;
        self.hw.vblank = false;
        self.hw.ym.reset();
        self.hw.ym_clock_acc = 0;
        self.hw.ym_mono_buf.clear();
        self.hw.frame_sample_rem = 0;
        self.hw.mixer.reset();
        self.hw.screen.clear([0, 0, 0, 0xFF]);

        self.main_cpu.set_irq(false);
        self.main_cpu.set_firq(false);
        self.main_cpu.set_nmi(false);
        let mut bus = ChanbaraBus(&mut self.hw);
        self.main_cpu.reset(&mut bus);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.hw.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.hw.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
        let mut dsw1 = if config.dip_a != 0 { config.dip_a } else { 0x7F };
        match config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => dsw1 |= 0x10,
            Difficulty::Hard | Difficulty::Hardest => dsw1 &= !0x10,
            Difficulty::Default | Difficulty::Normal => {}
        }
        self.hw.dsw1_base = dsw1;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CHBR", 1, |io, _| {
            self.main_cpu.state(io);
            self.hw.work_ram.state(io);
            self.hw.videoram0.state(io);
            self.hw.colorram0.state(io);
            self.hw.spriteram.state(io);
            self.hw.videoram1.state(io);
            self.hw.colorram1.state(io);
            self.hw.scroll.state(io);
            self.hw.flip_screen.state(io);
            self.hw.rom_bank.state(io);
            self.hw.vblank.state(io);
            self.hw.ym.state(io);
            self.hw.ym_clock_acc.state(io);
            self.hw.frame_sample_rem.state(io);
            self.hw.mixer.state(io);
            self.hw.dsw1_base.state(io);
            self.hw.cpu_speed_percent.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.work_ram)
    }
}

/// Constructs a Data East Chanbara arcade board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(ChanbaraDriver::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cab_rom::{EmptyRomSource, build_stored_zip, load_rom_set};

    static SYNTH_MAIN: &[RomEntry] = &[RomEntry {
        name: "main.bin",
        size: 0x8000,
        crc32: 0,
        offset: 0x8000,
        flags: RomFlags::NONE,
    }];
    static SYNTH_USER1: &[RomEntry] = &[RomEntry {
        name: "user1.bin",
        size: 0x8000,
        crc32: 0,
        offset: 0x0000,
        flags: RomFlags::NONE,
    }];
    static SYNTH_GFX1: &[RomEntry] = &[RomEntry {
        name: "gfx1.bin",
        size: 0x2000,
        crc32: 0,
        offset: 0x0000,
        flags: RomFlags::NONE,
    }];
    static SYNTH_GFX3: &[RomEntry] = &[RomEntry {
        name: "gfx3.bin",
        size: 0x4000,
        crc32: 0,
        offset: 0x0000,
        flags: RomFlags::NONE,
    }];
    static SYNTH_GFX4: &[RomEntry] = &[RomEntry {
        name: "gfx4.bin",
        size: 0x2000,
        crc32: 0,
        offset: 0x0000,
        flags: RomFlags::NONE,
    }];
    static SYNTH_SPRITES: &[RomEntry] = &[RomEntry {
        name: "sprites.bin",
        size: 0x30000,
        crc32: 0,
        offset: 0x0000,
        flags: RomFlags::NONE,
    }];
    static SYNTH_PROMS: &[RomEntry] = &[RomEntry {
        name: "proms.bin",
        size: 0x0300,
        crc32: 0,
        offset: 0x0000,
        flags: RomFlags::NONE,
    }];
    static SYNTH_REGIONS: &[RomRegionDesc] = &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x10000,
            fill_byte: 0xFF,
            entries: SYNTH_MAIN,
        },
        RomRegionDesc { name: "user1", total_size: 0x8000, fill_byte: 0x00, entries: SYNTH_USER1 },
        RomRegionDesc { name: "gfx1", total_size: 0x2000, fill_byte: 0x00, entries: SYNTH_GFX1 },
        RomRegionDesc { name: "gfx3", total_size: 0x8000, fill_byte: 0x00, entries: SYNTH_GFX3 },
        RomRegionDesc { name: "gfx4", total_size: 0x8000, fill_byte: 0x00, entries: SYNTH_GFX4 },
        RomRegionDesc {
            name: "sprites",
            total_size: 0x30000,
            fill_byte: 0x00,
            entries: SYNTH_SPRITES,
        },
        RomRegionDesc { name: "proms", total_size: 0x0300, fill_byte: 0x00, entries: SYNTH_PROMS },
    ];
    static SYNTH_DESC: RomSetDesc = RomSetDesc {
        shortname: "chanbara",
        parent: None,
        bios: None,
        description: "Synthetic Chanbara Test",
        year: "1985",
        manufacturer: "Data East Corporation",
        driver_id: DRIVER_ID,
        screen: CHANBARA_SCREEN,
        players: 2,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: SYNTH_REGIONS,
    };

    fn make_synthetic_chanbara_rom() -> LoadedRomSet {
        let mut main = vec![0x12u8; 0x8000]; // M6809 NOP
        // Reset vector at 0xFFFE..=0xFFFF -> 0x8000
        main[0x7FFE] = 0x80;
        main[0x7FFF] = 0x00;

        let user1 = vec![0x5Au8; 0x8000];
        let gfx1 = vec![0u8; 0x2000];
        let gfx3 = vec![0u8; 0x4000];
        let gfx4 = vec![0u8; 0x2000];
        let sprites = vec![0u8; 0x30000];
        let proms = vec![0x07u8; 0x0300];

        let zip = build_stored_zip(&[
            ("main.bin", &main),
            ("user1.bin", &user1),
            ("gfx1.bin", &gfx1),
            ("gfx3.bin", &gfx3),
            ("gfx4.bin", &gfx4),
            ("sprites.bin", &sprites),
            ("proms.bin", &proms),
        ]);
        load_rom_set(&SYNTH_DESC, &zip, &EmptyRomSource)
            .expect("synthetic chanbara ROM should load")
    }

    #[test]
    fn chanbara_rom_manifest_and_palette_match_spec() {
        assert_eq!(ROM_SETS.len(), 1);
        assert_eq!(ROM_SETS[0].shortname, "chanbara");
        assert_eq!(ROM_SETS[0].driver_id, DRIVER_ID);
        assert_eq!(FACTORY.driver_id, DRIVER_ID);

        let mut proms = vec![0u8; 0x300];
        proms[1] = 0x07;
        proms[257] = 0x04;
        proms[513] = 0x02;
        let pal = init_palette(&proms);
        assert_eq!(pal.get(1), [0xEE, 0x88, 0x44, 0xFF]);
    }

    #[test]
    fn chanbara_steps_frames_and_roundtrips_savestate() {
        let loaded = make_synthetic_chanbara_rom();
        let mut drv = ChanbaraDriver::new(&loaded, &DriverConfig::default()).unwrap();

        // Write scroll and ROM bank via YM2203 SSG Ports A & B.
        drv.hw.cpu_write(0x3800, 0x0E);
        drv.hw.cpu_write(0x3801, 0x34);
        drv.hw.cpu_write(0x3800, 0x0F);
        drv.hw.cpu_write(0x3801, 0x07); // scroll bit 8, flip screen, bank 1
        assert_eq!(drv.hw.scroll, 0x134);
        assert!(drv.hw.flip_screen);
        assert_eq!(drv.hw.rom_bank, 1);

        let input = FrameInput::default();
        drv.step_frame(&input, true, true);
        assert_eq!(drv.video_frame().width, 256);
        assert_eq!(drv.video_frame().height, 240);
        assert!(!drv.audio_samples().is_empty());

        let mut saver = StateIo::save();
        drv.state(&mut saver);
        let bytes = saver.into_bytes();

        let mut restored = ChanbaraDriver::new(&loaded, &DriverConfig::default()).unwrap();
        let mut loader = StateIo::load(bytes);
        restored.state(&mut loader);
        assert!(loader.failed().is_none());
        assert_eq!(restored.hw.scroll, 0x134);
        assert!(restored.hw.flip_screen);
        assert_eq!(restored.hw.rom_bank, 1);
    }
}
