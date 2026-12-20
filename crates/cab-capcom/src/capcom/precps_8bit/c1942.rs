//! Capcom 1942 (`1942`, `1942a`, `1942abl`, `1942h`, `1942b`, `1942w`, 1984) arcade board driver.
//!
//! Hardware overview (derived from audited MAME `mame0289` `src/mame/capcom/1942.cpp`,
//! `1942.h`, and `1942_v.cpp`, BSD-3-Clause, copyright Paul Leaman and Couriersud):
//! - Main CPU: Zilog Z80 @ 3.000 MHz (`12 MHz / 4`), fixed ROM `0x0000..=0x7FFF`, 16 KiB banked
//!   ROM `0x8000..=0xBFFF` (`0xC806` bits 0..1 select bank `0..=3` from `0x10000..0x20000`),
//!   IM 0 scanline interrupts from `irqprom` (`RST 08h` at scanline 109, `RST 10h` at scanline 240).
//! - Sound CPU: Zilog Z80 @ 3.000 MHz (`12 MHz / 4`), 4 IRQs/frame from `irqprom`, reset control
//!   via `0xC804` bit 4, dual sound latches (`0xC800`/`0xC801` -> `0x6000`/`0x6001`),
//!   2x AY-3-8910 @ 1.500 MHz (`12 MHz / 8`).
//! - Video: 256x224 visible (`0..256, 16..240` of 384x262 raster @ 59.637 Hz), 32x16 16x16
//!   scrolling BG tilemap with 4 palette banks, scanline-accurate 32-sprite renderer with
//!   midpoint masking and 16x16..16x256 vertical chains, 32x32 8x8 FG char overlay,
//!   256-entry resistor-weighted RGB444 PROM palette + separate char/tile/sprite CLUT PROMs.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{DecodedGfx, GfxLayout, LineGrid, scale_cycles};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "1942";

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VIS_Y0: i32 = 16;
const TOTAL_SCANLINES: usize = 262;
const VBLANK_LINE: u32 = 240;
const CYCLES_PER_LINE: u64 = 192; // 3 MHz / 6 MHz * 384 pixels
const AY_CLOCK_HZ: u64 = 1_500_000;
const REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 262.0);
const REFRESH_HZ_MILLI: u64 = 59_637;

/// Registry constructor for the 1942 arcade board driver.
///
/// # Errors
/// Returns an error if required ROM regions are missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(C1942Board::new(rom_set, config)?))
}

#[inline]
const fn resistor4(v: u8) -> u8 {
    let b0 = v & 1;
    let b1 = (v >> 1) & 1;
    let b2 = (v >> 2) & 1;
    let b3 = (v >> 3) & 1;
    0x0E * b0 + 0x1F * b1 + 0x43 * b2 + 0x8F * b3
}

fn build_palette(palproms: &[u8]) -> Palette {
    let mut pal = Palette::new(256);
    for i in 0..256 {
        let r = resistor4(palproms.get(i).copied().unwrap_or(0));
        let g = resistor4(palproms.get(256 + i).copied().unwrap_or(0));
        let b = resistor4(palproms.get(512 + i).copied().unwrap_or(0));
        pal.set_rgb(i, r, g, b);
    }
    pal
}

fn decode_chars(rom: &[u8]) -> DecodedGfx {
    const X_OFF: [usize; 8] = [0, 1, 2, 3, 8, 9, 10, 11];
    const Y_OFF: [usize; 8] = [0, 16, 32, 48, 64, 80, 96, 112];
    const PLANES: [usize; 2] = [4, 0];
    let layout = GfxLayout {
        width: 8,
        height: 8,
        plane_offsets: &PLANES,
        x_offsets: &X_OFF,
        y_offsets: &Y_OFF,
        char_increment: 16 * 8,
    };
    let total = rom.len() / 16;
    DecodedGfx::decode_count(rom, &layout, total)
}

fn decode_tiles(rom: &[u8]) -> DecodedGfx {
    let third = (rom.len() / 3) * 8;
    let planes = [0, third, third * 2];
    const X_OFF: [usize; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 128, 129, 130, 131, 132, 133, 134, 135];
    const Y_OFF: [usize; 16] = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    let layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &planes,
        x_offsets: &X_OFF,
        y_offsets: &Y_OFF,
        char_increment: 32 * 8,
    };
    let total = (rom.len() / 3) / 32;
    DecodedGfx::decode_count(rom, &layout, total)
}

fn decode_sprites(rom: &[u8]) -> DecodedGfx {
    let half = (rom.len() / 2) * 8;
    let planes = [half + 4, half, 4, 0];
    const X_OFF: [usize; 16] = [0, 1, 2, 3, 8, 9, 10, 11, 256, 257, 258, 259, 264, 265, 266, 267];
    const Y_OFF: [usize; 16] =
        [0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240];
    let layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &planes,
        x_offsets: &X_OFF,
        y_offsets: &Y_OFF,
        char_increment: 64 * 8,
    };
    let total = (rom.len() / 2) / 64;
    DecodedGfx::decode_count(rom, &layout, total)
}

struct MainBus<'a> {
    rom: &'a [u8],
    rom_bank: &'a mut u8,
    work_ram: &'a mut [u8; 0x1000],
    fg_ram: &'a mut [u8; 0x800],
    bg_ram: &'a mut [u8; 0x400],
    spr_ram: &'a mut [u8; 0x80],
    scroll: &'a mut [u8; 2],
    palette_bank: &'a mut u8,
    flip_screen: &'a mut bool,
    soundlatch: &'a mut [u8; 2],
    audio_reset_held: &'a mut bool,
    audio_reset_pulse: &'a mut bool,
    irq_pending: &'a mut bool,
    irq_vector: u8,
    in_system: u8,
    in_p1: u8,
    in_p2: u8,
    dswa: u8,
    dswb: u8,
}

impl Z80Bus for MainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let bank_off = 0x10000 + usize::from(*self.rom_bank & 0x03) * 0x4000;
                let idx = bank_off + usize::from(addr - 0x8000);
                self.rom.get(idx).copied().unwrap_or(0xFF)
            }
            0xC000 => self.in_system,
            0xC001 => self.in_p1,
            0xC002 => self.in_p2,
            0xC003 => self.dswa,
            0xC004 => self.dswb,
            0xD000..=0xD7FF => self.fg_ram[usize::from(addr - 0xD000)],
            0xD800..=0xDBFF => self.bg_ram[usize::from(addr - 0xD800)],
            0xE000..=0xEFFF => self.work_ram[usize::from(addr - 0xE000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC800 => self.soundlatch[0] = val,
            0xC801 => self.soundlatch[1] = val,
            0xC802..=0xC803 => self.scroll[usize::from(addr - 0xC802)] = val,
            0xC804 => {
                let reset_now = (val & 0x10) != 0;
                if reset_now && !*self.audio_reset_held {
                    *self.audio_reset_pulse = true;
                }
                *self.audio_reset_held = reset_now;
                *self.flip_screen = (val & 0x80) != 0;
            }
            0xC805 => *self.palette_bank = val & 0x03,
            0xC806 => *self.rom_bank = val & 0x03,
            0xCC00..=0xCC7F => self.spr_ram[usize::from(addr - 0xCC00)] = val,
            0xD000..=0xD7FF => self.fg_ram[usize::from(addr - 0xD000)] = val,
            0xD800..=0xDBFF => self.bg_ram[usize::from(addr - 0xD800)] = val,
            0xE000..=0xEFFF => self.work_ram[usize::from(addr - 0xE000)] = val,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        self.irq_vector
    }
}

struct SoundBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x800],
    soundlatch: &'a [u8; 2],
    ay1: &'a mut Ym2149,
    ay2: &'a mut Ym2149,
    ay1_addr: &'a mut u8,
    ay2_addr: &'a mut u8,
    irq_pending: &'a mut bool,
}

impl Z80Bus for SoundBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x3FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x4000..=0x47FF => self.ram[usize::from(addr - 0x4000)],
            0x6000 => self.soundlatch[0],
            0x6001 => self.soundlatch[1],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x4000..=0x47FF => self.ram[usize::from(addr - 0x4000)] = val,
            0x8000 => *self.ay1_addr = val & 0x0F,
            0x8001 => self.ay1.write(*self.ay1_addr, val),
            0xC000 => *self.ay2_addr = val & 0x0F,
            0xC001 => self.ay2.write(*self.ay2_addr, val),
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

/// Emulated Capcom 1942 arcade board.
pub struct C1942Board {
    desc: &'static RomSetDesc,
    config: DriverConfig,

    // Immutable ROM and decoded graphics data.
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    irqprom: [u8; 0x100],
    palette: Palette,
    char_clut: [u8; 0x100],
    tile_clut: [u8; 0x100],
    spr_clut: [u8; 0x100],
    chars: DecodedGfx,
    tiles: DecodedGfx,
    sprites: DecodedGfx,

    // Main CPU state and memory.
    main_cpu: Z80Cpu,
    rom_bank: u8,
    work_ram: [u8; 0x1000],
    fg_ram: [u8; 0x800],
    bg_ram: [u8; 0x400],
    spr_ram: [u8; 0x80],
    scroll: [u8; 2],
    palette_bank: u8,
    flip_screen: bool,
    main_irq_pending: bool,
    main_irq_vector: u8,

    // Audio CPU state and AY-3-8910 pair.
    audio_cpu: Z80Cpu,
    audio_ram: [u8; 0x800],
    soundlatch: [u8; 2],
    audio_reset_held: bool,
    ay1: Ym2149,
    ay2: Ym2149,
    ay1_addr: u8,
    ay2_addr: u8,
    audio_irq_pending: bool,
    ay_clock_accum: u64,
    sample_frac: u64,
    audio_buf: Vec<i16>,
    mixer: AudioMixer,

    fb: Framebuffer,
}

impl C1942Board {
    /// Creates a new 1942 board from the loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let gfx1_rom = rom_set.require_region("gfx1")?;
        let gfx2_rom = rom_set.require_region("gfx2")?;
        let mut gfx3_rom = rom_set.require_region("gfx3")?.to_vec();
        let palproms = rom_set.require_region("palproms")?;
        let charprom = rom_set.require_region("charprom")?;
        let tileprom = rom_set.require_region("tileprom")?;
        let sprprom = rom_set.require_region("sprprom")?;
        let irqprom_slice = rom_set.require_region("irqprom")?;

        // Match MAME ROM_CONTINUE layout for 1942abl bootleg sprite ROMs (`14.bin` / `16.bin`).
        if rom_set.desc.shortname == "1942abl" && gfx3_rom.len() >= 0x10000 {
            let (lo, hi) = gfx3_rom.split_at_mut(0x8000);
            let (a, b) = lo.split_at_mut(0x4000);
            a.swap_with_slice(b);
            let (c, d) = hi.split_at_mut(0x4000);
            c.swap_with_slice(d);
        }

        let mut irqprom = [0u8; 0x100];
        let copy_irq = irqprom_slice.len().min(0x100);
        irqprom[..copy_irq].copy_from_slice(&irqprom_slice[..copy_irq]);

        let mut char_clut = [0u8; 0x100];
        let mut tile_clut = [0u8; 0x100];
        let mut spr_clut = [0u8; 0x100];
        char_clut[..charprom.len().min(0x100)]
            .copy_from_slice(&charprom[..charprom.len().min(0x100)]);
        tile_clut[..tileprom.len().min(0x100)]
            .copy_from_slice(&tileprom[..tileprom.len().min(0x100)]);
        spr_clut[..sprprom.len().min(0x100)].copy_from_slice(&sprprom[..sprprom.len().min(0x100)]);

        let mut board = Self {
            desc: rom_set.desc,
            config: *config,
            main_rom,
            audio_rom,
            irqprom,
            palette: build_palette(palproms),
            char_clut,
            tile_clut,
            spr_clut,
            chars: decode_chars(gfx1_rom),
            tiles: decode_tiles(gfx2_rom),
            sprites: decode_sprites(&gfx3_rom),
            main_cpu: crate::z80::power_on(),
            rom_bank: 0,
            work_ram: [0; 0x1000],
            fg_ram: [0; 0x800],
            bg_ram: [0; 0x400],
            spr_ram: [0; 0x80],
            scroll: [0; 2],
            palette_bank: 0,
            flip_screen: false,
            main_irq_pending: false,
            main_irq_vector: 0xD7,
            audio_cpu: crate::z80::power_on(),
            audio_ram: [0; 0x800],
            soundlatch: [0; 2],
            audio_reset_held: false,
            ay1: Ym2149::ay38910(),
            ay2: Ym2149::ay38910(),
            ay1_addr: 0,
            ay2_addr: 0,
            audio_irq_pending: false,
            ay_clock_accum: 0,
            sample_frac: 0,
            audio_buf: Vec::with_capacity(1024),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        };
        board.reset();
        Ok(board)
    }

    fn read_ports(&self, input: &FrameInput) -> (u8, u8, u8, u8, u8) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut sys = 0xFFu8;
        if p1.has(ArcadePad::START) {
            sys &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            sys &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            sys &= !0x10;
        }
        if p2.has(ArcadePad::COIN) {
            sys &= !0x40;
        }
        if p1.has(ArcadePad::COIN) {
            sys &= !0x80;
        }

        let encode_pad = |pad: ArcadePad| -> u8 {
            let mut v = 0xFFu8;
            if pad.has(ArcadePad::RIGHT) {
                v &= !0x01;
            }
            if pad.has(ArcadePad::LEFT) {
                v &= !0x02;
            }
            if pad.has(ArcadePad::DOWN) {
                v &= !0x04;
            }
            if pad.has(ArcadePad::UP) {
                v &= !0x08;
            }
            if pad.has(ArcadePad::BTN1) {
                v &= !0x10;
            }
            if pad.has(ArcadePad::BTN2) {
                v &= !0x20;
            }
            v
        };

        // DSWA default: Coin A 1C/1C (0x07), Upright (0x00), Bonus 20K/80K/80K+ (0x30),
        // 3 lives (0xC0) => 0xF7.
        let mut dswa = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            0xF7
        };
        if self.config.free_play {
            dswa &= !0x07;
        }

        // DSWB default: Coin B 1C/1C (0x07), Service Off (0x08), Flip Off (0x10),
        // Normal difficulty (0x60), Screen Stop Off (0x80) => 0xFF.
        let mut dswb = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            0xFF
        };
        if self.config.free_play {
            dswb &= !0x07;
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            dswb &= !0x08;
        }
        match self.config.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => dswb = (dswb & !0x60) | 0x40,
            Difficulty::Normal => dswb = (dswb & !0x60) | 0x60,
            Difficulty::Hard => dswb = (dswb & !0x60) | 0x20,
            Difficulty::Hardest => dswb &= !0x60,
        }

        (sys, encode_pad(p1), encode_pad(p2), dswa, dswb)
    }

    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);
        self.render_bg();
        self.render_sprites();
        self.render_fg();
    }

    fn render_bg(&mut self) {
        let scroll_x = usize::from(self.scroll[0]) | (usize::from(self.scroll[1]) << 8);
        let pal_bank_base = usize::from(self.palette_bank & 0x03) << 4;
        let flip = self.flip_screen;

        for fb_y in 0..SCREEN_H as usize {
            let sy = fb_y + VIS_Y0 as usize;
            let eff_y = if flip { 255 - sy } else { sy };
            let tile_row = (eff_y >> 4) & 0x0F;
            let py_in_tile = eff_y & 0x0F;

            for fb_x in 0..SCREEN_W as usize {
                let eff_x = if flip { 255 - fb_x } else { fb_x };
                let map_x = (eff_x + scroll_x) & 0x1FF;
                let tile_col = map_x >> 4;
                let px_in_tile = map_x & 0x0F;

                // TILEMAP_SCAN_COLS (32 cols x 16 rows): tile_index = (col << 4) | row;
                // mem_idx = (tile_index & 0x0F) | ((tile_index & 0x1F0) << 1) = (col << 5) | row.
                let mem_idx = (tile_col << 5) | tile_row;
                let attr = self.bg_ram[mem_idx + 0x10];
                let code = usize::from(self.bg_ram[mem_idx]) | (usize::from(attr & 0x80) << 1);
                let color = usize::from(attr & 0x1F);
                let flip_x = (attr & 0x20) != 0;
                let flip_y = (attr & 0x40) != 0;

                let tx = if flip_x { 15 - px_in_tile } else { px_in_tile };
                let ty = if flip_y { 15 - py_in_tile } else { py_in_tile };
                let pen = self.tiles.tile(code)[ty * 16 + tx];
                let entry = self.tile_clut[color * 8 + usize::from(pen)] & 0x0F;
                let rgba = self.palette.get(pal_bank_base | usize::from(entry));
                self.fb.put_pixel_prio(fb_x as i32, fb_y as i32, rgba, 1);
            }
        }
    }

    fn render_sprites(&mut self) {
        let flip = self.flip_screen;

        // Hardware-accurate scanline sprite scanner with midpoint masking (sprites 0..15 all
        // scanlines, 16..23 scanlines 16..127, 24..31 scanlines 128..239).
        for fb_y in 0..SCREEN_H as i32 {
            let y = fb_y + VIS_Y0;
            let v: u8 = if flip { !((y - 1) as u8) } else { (y - 1) as u8 };

            let mut h = 496i32;
            while h >= 128 {
                let h_bit8 = ((h >> 8) & 1) != 0;
                let not_h_bit7 = (((!h) >> 7) & 1) != 0;
                let objcnt4 = h_bit8 != not_h_bit7;
                let objcnt3 = (((v & 0x80) != 0) && objcnt4) != not_h_bit7;

                let mut obj_idx = ((h >> 4) & 7) as usize;
                if objcnt3 {
                    obj_idx |= 0x08;
                }
                if objcnt4 {
                    obj_idx |= 0x10;
                }
                obj_idx <<= 2;

                let d0 = self.spr_ram[obj_idx];
                let d1 = self.spr_ram[obj_idx + 1];
                let d2 = self.spr_ram[obj_idx + 2];
                let d3 = self.spr_ram[obj_idx + 3];

                let mut code = usize::from(d0 & 0x7F)
                    | (usize::from((d1 >> 5) & 1) << 7)
                    | (usize::from((d0 >> 7) & 1) << 8);
                let col = usize::from(d1 & 0x0F);
                let mut sx = i32::from(d3) - if (d1 & 0x10) != 0 { 256 } else { 0 };
                let mut sy = i32::from(d2);

                let valpha = d2;
                let v2c = (!v).wrapping_add(if flip { 0x01 } else { 0xFF });
                let lvbeta = v2c.wrapping_add(valpha);
                let vbeta = !lvbeta;
                let vleq = vbeta <= !valpha;
                let vlen = (d1 >> 6) & 3;
                let vinlen = match vlen {
                    0 => (lvbeta & 0xF0) == 0xF0,
                    1 => (lvbeta & 0xE0) == 0xE0,
                    2 => (lvbeta & 0xC0) == 0xC0,
                    _ => true,
                };
                let vinzone = !(vleq && vinlen);

                let dir = if flip {
                    sx = 240 - sx;
                    sy = 240 - sy;
                    -1
                } else {
                    1
                };

                let rows: usize = if vlen == 3 { 16 } else { 1 << vlen };
                code &= !(rows - 1);

                if !vinzone {
                    for i in 0..rows {
                        let row_y0 = sy + 16 * (i as i32) * dir;
                        let ty = y - row_y0;
                        if !(0..16).contains(&ty) {
                            continue;
                        }
                        let src_y = if flip { 15 - ty as usize } else { ty as usize };
                        let pixels = self.sprites.tile(code + i);
                        let src_row = src_y * 16;
                        for tx in 0..16usize {
                            let px = sx + tx as i32;
                            if !(0..SCREEN_W as i32).contains(&px) {
                                continue;
                            }
                            let src_x = if flip { 15 - tx } else { tx };
                            let pen = pixels[src_row + src_x];
                            if pen == 15 {
                                continue;
                            }
                            let entry = self.spr_clut[col * 16 + usize::from(pen)] & 0x0F;
                            let rgba = self.palette.get(0x40 | usize::from(entry));
                            self.fb.put_pixel_prio(px, fb_y, rgba, 2);
                        }
                    }
                }

                h -= 16;
            }
        }
    }

    fn render_fg(&mut self) {
        let flip = self.flip_screen;
        for fb_y in 0..SCREEN_H as usize {
            let sy = fb_y + VIS_Y0 as usize;
            let eff_y = if flip { 255 - sy } else { sy };
            let tile_row = eff_y >> 3;
            let py_in_tile = eff_y & 7;

            for fb_x in 0..SCREEN_W as usize {
                let eff_x = if flip { 255 - fb_x } else { fb_x };
                let tile_col = eff_x >> 3;
                let px_in_tile = eff_x & 7;

                let idx = (tile_row << 5) | tile_col;
                let attr = self.fg_ram[idx + 0x400];
                let code = usize::from(self.fg_ram[idx]) | (usize::from(attr & 0x80) << 1);
                let color = usize::from(attr & 0x3F);

                let pen = self.chars.tile(code)[py_in_tile * 8 + px_in_tile];
                if pen == 0 {
                    continue;
                }
                let entry = self.char_clut[color * 4 + usize::from(pen)] & 0x0F;
                let rgba = self.palette.get(0x80 | usize::from(entry));
                self.fb.put_pixel_prio(fb_x as i32, fb_y as i32, rgba, 3);
            }
        }
    }
}

impl ArcadeDriver for C1942Board {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Capcom 1942 ({}): 2x Z80 @ 3 MHz, 2x AY-3-8910 @ 1.5 MHz, 256x224 @ {:.2} Hz",
            self.desc.shortname, REFRESH_HZ
        )
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.rom_bank = 0;
        self.work_ram.fill(0);
        self.fg_ram.fill(0);
        self.bg_ram.fill(0);
        self.spr_ram.fill(0);
        self.scroll = [0; 2];
        self.palette_bank = 0;
        self.flip_screen = false;
        self.main_irq_pending = false;
        self.main_irq_vector = 0xD7;

        self.audio_cpu.reset();
        self.audio_ram.fill(0);
        self.soundlatch = [0; 2];
        self.audio_reset_held = false;
        self.ay1 = Ym2149::ay38910();
        self.ay2 = Ym2149::ay38910();
        self.ay1_addr = 0;
        self.ay2_addr = 0;
        self.audio_irq_pending = false;
        self.ay_clock_accum = 0;
        self.sample_frac = 0;
        self.audio_buf.clear();
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (in_system, in_p1, in_p2, dswa, dswb) = self.read_ports(input);

        self.sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * 1000;
        let out_frames = ((self.sample_frac / REFRESH_HZ_MILLI) as usize).max(1);
        self.sample_frac %= REFRESH_HZ_MILLI;

        self.mixer.begin_frame(out_frames);
        self.audio_buf.clear();

        let main_frame_cycles =
            scale_cycles(CYCLES_PER_LINE * TOTAL_SCANLINES as u64, self.config.cpu_speed_percent);
        let grid = LineGrid::new(
            self.main_cpu.cycles(),
            main_frame_cycles,
            TOTAL_SCANLINES as u32,
            VBLANK_LINE,
        );

        for sl in 0..TOTAL_SCANLINES {
            let i = sl as u32;
            let irq = self.irqprom[grid.scanline(i) as usize & 0xFF];
            let live = grid.live(i);
            if live && (irq & 0x08) != 0 {
                self.main_irq_vector = 0xC7 | ((irq << 3) & 0x18);
                self.main_irq_pending = true;
            }
            if live && (irq & 0x04) != 0 {
                self.audio_irq_pending = true;
            }

            let mut audio_reset_pulse = false;
            let main_target = grid.line_end(i);
            {
                let mut bus = MainBus {
                    rom: &self.main_rom,
                    rom_bank: &mut self.rom_bank,
                    work_ram: &mut self.work_ram,
                    fg_ram: &mut self.fg_ram,
                    bg_ram: &mut self.bg_ram,
                    spr_ram: &mut self.spr_ram,
                    scroll: &mut self.scroll,
                    palette_bank: &mut self.palette_bank,
                    flip_screen: &mut self.flip_screen,
                    soundlatch: &mut self.soundlatch,
                    audio_reset_held: &mut self.audio_reset_held,
                    audio_reset_pulse: &mut audio_reset_pulse,
                    irq_pending: &mut self.main_irq_pending,
                    irq_vector: self.main_irq_vector,
                    in_system,
                    in_p1,
                    in_p2,
                    dswa,
                    dswb,
                };
                self.main_cpu.run(&mut bus, main_target);
            }

            if audio_reset_pulse {
                self.audio_cpu.reset();
                self.ay1 = Ym2149::ay38910();
                self.ay2 = Ym2149::ay38910();
                self.audio_irq_pending = false;
            }

            if !self.audio_reset_held {
                let audio_target = self.audio_cpu.cycles().saturating_add(CYCLES_PER_LINE);
                let mut bus = SoundBus {
                    rom: &self.audio_rom,
                    ram: &mut self.audio_ram,
                    soundlatch: &self.soundlatch,
                    ay1: &mut self.ay1,
                    ay2: &mut self.ay2,
                    ay1_addr: &mut self.ay1_addr,
                    ay2_addr: &mut self.ay2_addr,
                    irq_pending: &mut self.audio_irq_pending,
                };
                self.audio_cpu.run(&mut bus, audio_target);
            }

            let line_samples =
                ((out_frames * (sl + 1)) / TOTAL_SCANLINES) - ((out_frames * sl) / TOTAL_SCANLINES);
            for _ in 0..line_samples {
                self.ay_clock_accum += AY_CLOCK_HZ;
                let clocks = (self.ay_clock_accum / u64::from(DEFAULT_SAMPLE_RATE)) as u32;
                self.ay_clock_accum %= u64::from(DEFAULT_SAMPLE_RATE);
                self.ay1.clock_many(clocks);
                self.ay2.clock_many(clocks);
                if render_audio {
                    let sum = ((self.ay1.output() + self.ay2.output()) * 8_000.0)
                        .clamp(-32_768.0, 32_767.0) as i16;
                    self.audio_buf.push(sum);
                }
            }
        }

        if render_audio && !self.audio_buf.is_empty() {
            // MAME plays the two chips through a netlist of the board's amplifier; this is its level.
            self.mixer.mix_resampled_mono(&self.audio_buf, 161);
        }
        let _ = self.mixer.finish_frame(false);

        if render_video {
            self.render_frame();
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: SCREEN_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"1942", 1, |io, _| {
            self.main_cpu.state(io);
            self.rom_bank.state(io);
            self.work_ram.state(io);
            self.fg_ram.state(io);
            self.bg_ram.state(io);
            self.spr_ram.state(io);
            self.scroll.state(io);
            self.palette_bank.state(io);
            self.flip_screen.state(io);
            self.main_irq_pending.state(io);
            self.main_irq_vector.state(io);

            self.audio_cpu.state(io);
            self.audio_ram.state(io);
            self.soundlatch.state(io);
            self.audio_reset_held.state(io);
            self.ay1.state(io);
            self.ay2.state(io);
            self.ay1_addr.state(io);
            self.ay2_addr.state(io);
            self.audio_irq_pending.state(io);
            self.ay_clock_accum.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
        });
    }
}
