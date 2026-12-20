//! Capcom Exed Exes / Savage Bees (`exedexes`, `savgbees`, 1985) arcade board driver.
//!
//! Hardware overview (derived from audited MAME `mame0289` `src/mame/capcom/exedexes.cpp`,
//! BSD-3-Clause, copyright Richard Davies):
//! - Main CPU: Zilog Z80 @ 3.000 MHz (`12 MHz / 4`), IM 0 scanline interrupts from `irqprom`
//!   (`RST 08h` at scanline 109, `RST 10h` at scanline 240).
//! - Sound CPU: Zilog Z80 @ 3.000 MHz (`12 MHz / 4`), 4 IRQs/frame from `irqprom`,
//!   sound latch (`0xC800` -> `0x6000`), 1x AY-3-8910 @ 1.500 MHz (`0x8000..=0x8001`),
//!   and 2x SN76489A @ 3.000 MHz (`0x8002`, `0x8003`).
//! - Video: 256x224 visible (`0..256, 16..240` of 384x262 raster @ 59.637 Hz), 3 tilemap layers
//!   (ROM-backed 64x64 32x32 BG `sc2`, ROM-backed 128x128 16x16 FG `sc1`, RAM-backed 32x32 8x8
//!   TX chars `chon`) + buffered 128-entry 16x16 sprites (`0xF000..=0xFFFF`, latched on `0xC806`)
//!   with per-sprite priority behind/in front of FG, 256-entry RGB444 PROM palette + CLUT PROMs.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{SN76489, SSG_8000, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_sn76489::{Kind as SnKind, Psg as Sn76489};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{DecodedGfx, GfxLayout, LineGrid, load_rgb444_proms, scale_cycles};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, Region, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "exedexes";

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VIS_Y0: i32 = 16;
const TOTAL_SCANLINES: usize = 262;
const VBLANK_LINE: u32 = 240;
const CYCLES_PER_LINE: u64 = 192; // 3 MHz / 6 MHz * 384 pixels
const AY_CLOCK_HZ: u64 = 1_500_000;
const REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 262.0);
const REFRESH_HZ_MILLI: u64 = 59_637;

/// Registry constructor for the Exed Exes arcade board driver.
///
/// # Errors
/// Returns an error if required ROM regions are missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(ExedExesBoard::new(rom_set, config)?))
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

fn decode_32x32_tiles(rom: &[u8]) -> DecodedGfx {
    const PLANES: [usize; 2] = [4, 0];
    const X_OFF: [usize; 32] = [
        0, 1, 2, 3, 8, 9, 10, 11, 512, 513, 514, 515, 520, 521, 522, 523, 1024, 1025, 1026, 1027,
        1032, 1033, 1034, 1035, 1536, 1537, 1538, 1539, 1544, 1545, 1546, 1547,
    ];
    const Y_OFF: [usize; 32] = [
        0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240, 256, 272, 288, 304,
        320, 336, 352, 368, 384, 400, 416, 432, 448, 464, 480, 496,
    ];
    let layout = GfxLayout {
        width: 32,
        height: 32,
        plane_offsets: &PLANES,
        x_offsets: &X_OFF,
        y_offsets: &Y_OFF,
        char_increment: 256 * 8,
    };
    let total = rom.len() / 256;
    DecodedGfx::decode_count(rom, &layout, total)
}

fn decode_16x16_4bpp(rom: &[u8]) -> DecodedGfx {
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
    work_ram: &'a mut [u8; 0x1000],
    videoram: &'a mut [u8; 0x400],
    colorram: &'a mut [u8; 0x400],
    spriteram: &'a mut [u8; 0x1000],
    buffered_spriteram: &'a mut [u8; 0x1000],
    nbg_yscroll: &'a mut [u8; 2],
    nbg_xscroll: &'a mut [u8; 2],
    bg_scroll: &'a mut [u8; 2],
    chon: &'a mut bool,
    sc2on: &'a mut bool,
    sc1on: &'a mut bool,
    objon: &'a mut bool,
    soundlatch: &'a mut u8,
    irq_pending: &'a mut bool,
    irq_vector: u8,
    in_system: u8,
    in_p1: u8,
    in_p2: u8,
    dsw0: u8,
    dsw1: u8,
}

impl Z80Bus for MainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0xBFFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0xC000 => self.in_system,
            0xC001 => self.in_p1,
            0xC002 => self.in_p2,
            0xC003 => self.dsw0,
            0xC004 => self.dsw1,
            0xD000..=0xD3FF => self.videoram[usize::from(addr - 0xD000)],
            0xD400..=0xD7FF => self.colorram[usize::from(addr - 0xD400)],
            0xE000..=0xEFFF => self.work_ram[usize::from(addr - 0xE000)],
            0xF000..=0xFFFF => self.spriteram[usize::from(addr - 0xF000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC800 => *self.soundlatch = val,
            0xC804 => {
                *self.chon = (val & 0x80) != 0;
            }
            0xC806 => {
                self.buffered_spriteram.copy_from_slice(self.spriteram);
            }
            0xD000..=0xD3FF => self.videoram[usize::from(addr - 0xD000)] = val,
            0xD400..=0xD7FF => self.colorram[usize::from(addr - 0xD400)] = val,
            0xD800..=0xD801 => self.nbg_yscroll[usize::from(addr - 0xD800)] = val,
            0xD802..=0xD803 => self.nbg_xscroll[usize::from(addr - 0xD802)] = val,
            0xD804..=0xD805 => self.bg_scroll[usize::from(addr - 0xD804)] = val,
            0xD807 => {
                *self.sc2on = (val & 0x10) != 0;
                *self.sc1on = (val & 0x20) != 0;
                *self.objon = (val & 0x40) != 0;
            }
            0xE000..=0xEFFF => self.work_ram[usize::from(addr - 0xE000)] = val,
            0xF000..=0xFFFF => self.spriteram[usize::from(addr - 0xF000)] = val,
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
    soundlatch: u8,
    ay: &'a mut Ym2149,
    ay_addr: &'a mut u8,
    sn1: &'a mut Sn76489,
    sn2: &'a mut Sn76489,
    irq_pending: &'a mut bool,
}

impl Z80Bus for SoundBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x3FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x4000..=0x47FF => self.ram[usize::from(addr - 0x4000)],
            0x6000 => self.soundlatch,
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, at: u64) {
        match addr {
            0x4000..=0x47FF => self.ram[usize::from(addr - 0x4000)] = val,
            0x8000 => *self.ay_addr = val & 0x0F,
            0x8001 => self.ay.write(*self.ay_addr, val),
            0x8002 => {
                let _ = self.sn1.write(val, at);
            }
            0x8003 => {
                let _ = self.sn2.write(val, at);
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

    fn int(&mut self, _at: u64) -> bool {
        *self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

/// Emulated Capcom Exed Exes / Savage Bees arcade board.
pub struct ExedExesBoard {
    desc: &'static RomSetDesc,
    config: DriverConfig,

    // Immutable ROM and decoded graphics data.
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    tilerom: Vec<u8>,
    irqprom: [u8; 0x100],
    palette: Palette,
    char_clut: [u8; 0x100],
    bg32_clut: [u8; 0x100],
    fg16_clut: [u8; 0x100],
    spr_clut: [u8; 0x100],
    spr_bank: [u8; 0x100],
    chars: DecodedGfx,
    tiles_32: DecodedGfx,
    tiles_16: DecodedGfx,
    sprites: DecodedGfx,

    // Main CPU state and memory.
    main_cpu: Z80Cpu,
    work_ram: [u8; 0x1000],
    videoram: [u8; 0x400],
    colorram: [u8; 0x400],
    spriteram: [u8; 0x1000],
    buffered_spriteram: [u8; 0x1000],
    nbg_yscroll: [u8; 2],
    nbg_xscroll: [u8; 2],
    bg_scroll: [u8; 2],
    chon: bool,
    sc2on: bool,
    sc1on: bool,
    objon: bool,
    main_irq_pending: bool,
    main_irq_vector: u8,

    // Audio CPU state + AY-3-8910 + 2x SN76489A.
    audio_cpu: Z80Cpu,
    audio_ram: [u8; 0x800],
    soundlatch: u8,
    ay: Ym2149,
    ay_addr: u8,
    sn1: Sn76489,
    sn2: Sn76489,
    audio_irq_pending: bool,
    ay_clock_accum: u64,
    sample_frac: u64,
    ay_buf: Vec<i16>,
    mixer: AudioMixer,

    fb: Framebuffer,
}

impl ExedExesBoard {
    /// Creates a new Exed Exes board from the loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let chars_rom = rom_set.require_region("chars")?;
        let tiles32_rom = rom_set.require_region("32x32tiles")?;
        let tiles16_rom = rom_set.require_region("16x16tiles")?;
        let sprites_rom = rom_set.require_region("sprites")?;
        let tilerom = rom_set.require_region("tilerom")?.to_vec();
        let irqprom_slice = rom_set.require_region("irqprom")?;
        let proms = rom_set.require_region("proms")?;

        let mut irqprom = [0u8; 0x100];
        let copy_irq = irqprom_slice.len().min(0x100);
        irqprom[..copy_irq].copy_from_slice(&irqprom_slice[..copy_irq]);

        let mut palette = Palette::new(256);
        load_rgb444_proms(&mut palette, proms);

        let mut char_clut = [0u8; 0x100];
        let mut bg32_clut = [0u8; 0x100];
        let mut fg16_clut = [0u8; 0x100];
        let mut spr_clut = [0u8; 0x100];
        let mut spr_bank = [0u8; 0x100];
        if proms.len() >= 0x400 {
            char_clut.copy_from_slice(&proms[0x300..0x400]);
        }
        if proms.len() >= 0x500 {
            bg32_clut.copy_from_slice(&proms[0x400..0x500]);
        }
        if proms.len() >= 0x600 {
            fg16_clut.copy_from_slice(&proms[0x500..0x600]);
        }
        if proms.len() >= 0x700 {
            spr_clut.copy_from_slice(&proms[0x600..0x700]);
        }
        if proms.len() >= 0x800 {
            spr_bank.copy_from_slice(&proms[0x700..0x800]);
        }

        let mut board = Self {
            desc: rom_set.desc,
            config: *config,
            main_rom,
            audio_rom,
            tilerom,
            irqprom,
            palette,
            char_clut,
            bg32_clut,
            fg16_clut,
            spr_clut,
            spr_bank,
            chars: decode_chars(chars_rom),
            tiles_32: decode_32x32_tiles(tiles32_rom),
            tiles_16: decode_16x16_4bpp(tiles16_rom),
            sprites: decode_16x16_4bpp(sprites_rom),
            main_cpu: crate::z80::power_on(),
            work_ram: [0; 0x1000],
            videoram: [0; 0x400],
            colorram: [0; 0x400],
            spriteram: [0; 0x1000],
            buffered_spriteram: [0; 0x1000],
            nbg_yscroll: [0; 2],
            nbg_xscroll: [0; 2],
            bg_scroll: [0; 2],
            chon: false,
            sc2on: false,
            sc1on: false,
            objon: false,
            main_irq_pending: false,
            main_irq_vector: 0xD7,
            audio_cpu: crate::z80::power_on(),
            audio_ram: [0; 0x800],
            soundlatch: 0,
            ay: Ym2149::ay38910(),
            ay_addr: 0,
            sn1: Sn76489::new(SnKind::Ti),
            sn2: Sn76489::new(SnKind::Ti),
            audio_irq_pending: false,
            ay_clock_accum: 0,
            sample_frac: 0,
            ay_buf: Vec::with_capacity(1024),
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
            sys &= !0x20;
        }
        if p1.has(ArcadePad::COIN) {
            sys &= !0x40;
        }
        if p2.has(ArcadePad::COIN) {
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

        // DSW0 default: Bonus 50k/100k/250k (0x03), 3 lives (0x0C), 2P 2 credits (0x10),
        // English (0x00 in bit 5), Freeze Off (0x40), Service Off (0x80) => 0xDF.
        let mut dsw0 = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            0xDF
        };
        if self.config.region == Region::Japan {
            dsw0 |= 0x20;
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            dsw0 &= !0x80;
        }

        // DSW1 default: Coin A 1C/1C (0x07), Coin B 1C/1C (0x38), Allow Continue Yes (0x40),
        // Demo Sounds On (0x80) => 0xFF.
        let dsw1 = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            0xFF
        };

        (sys, encode_pad(p1), encode_pad(p2), dsw0, dsw1)
    }

    fn render_frame(&mut self) {
        self.fb.clear(self.palette.get(0));
        if self.sc2on {
            self.render_bg_32();
        }
        if self.sc1on {
            self.render_fg_16();
        }
        if self.objon {
            self.render_sprites();
        }
        if self.chon {
            self.render_tx();
        }
    }

    fn render_bg_32(&mut self) {
        let scroll_x = usize::from(self.bg_scroll[0]) | (usize::from(self.bg_scroll[1]) << 8);
        for fb_y in 0..SCREEN_H as usize {
            let sy = fb_y + VIS_Y0 as usize;
            let row = (sy >> 5) & 0x3F;
            let py_in_tile = sy & 0x1F;

            for fb_x in 0..SCREEN_W as usize {
                let map_x = (fb_x + scroll_x) & 0x7FF;
                let col = map_x >> 5;
                let px_in_tile = map_x & 0x1F;

                let tile_index = (((col * 32) & 0xE0) >> 5)
                    + (((row * 32) & 0xE0) >> 2)
                    + (((col * 32) & 0x3F00) >> 1)
                    + 0x4000;
                let attr = self.tilerom.get(tile_index).copied().unwrap_or(0);
                let code = usize::from(attr & 0x3F);
                let color =
                    usize::from(self.tilerom.get(tile_index + 64).copied().unwrap_or(0)) & 0x3F;
                let flip_x = (attr & 0x40) != 0;
                let flip_y = (attr & 0x80) != 0;

                let tx = if flip_x { 31 - px_in_tile } else { px_in_tile };
                let ty = if flip_y { 31 - py_in_tile } else { py_in_tile };
                let pen = self.tiles_32.tile(code)[ty * 32 + tx];
                let entry = self.bg32_clut[color * 4 + usize::from(pen)] & 0x0F;
                let rgba = self.palette.get(usize::from(entry));
                self.fb.put_pixel_prio(fb_x as i32, fb_y as i32, rgba, 1);
            }
        }
    }

    fn render_fg_16(&mut self) {
        let scroll_x = usize::from(self.nbg_yscroll[0]) | (usize::from(self.nbg_yscroll[1]) << 8);
        let scroll_y = usize::from(self.nbg_xscroll[0]) | (usize::from(self.nbg_xscroll[1]) << 8);

        for fb_y in 0..SCREEN_H as usize {
            let map_y = (fb_y + VIS_Y0 as usize + scroll_y) & 0x7FF;
            let row = map_y >> 4;
            let py_in_tile = map_y & 0x0F;

            for fb_x in 0..SCREEN_W as usize {
                let map_x = (fb_x + scroll_x) & 0x7FF;
                let col = map_x >> 4;
                let px_in_tile = map_x & 0x0F;

                let tile_index = (((col * 16) & 0xF0) >> 4)
                    + ((row * 16) & 0xF0)
                    + ((col * 16) & 0x700)
                    + (((row * 16) & 0x700) << 3);
                let code = usize::from(self.tilerom.get(tile_index).copied().unwrap_or(0));

                let pen = self.tiles_16.tile(code)[py_in_tile * 16 + px_in_tile];
                if pen == 0 {
                    continue;
                }
                let entry = self.fg16_clut[usize::from(pen)] & 0x0F;
                let rgba = self.palette.get(0x40 | usize::from(entry));
                self.fb.put_pixel_prio(fb_x as i32, fb_y as i32, rgba, 2);
            }
        }
    }

    fn render_sprites(&mut self) {
        for offs in (0..self.buffered_spriteram.len()).step_by(32) {
            let code = usize::from(self.buffered_spriteram[offs]);
            let attr = self.buffered_spriteram[offs + 1];
            let color = usize::from(attr & 0x0F);
            let flip_x = (attr & 0x10) != 0;
            let flip_y = (attr & 0x20) != 0;
            let behind_fg = (attr & 0x40) != 0;
            let sx = i32::from(self.buffered_spriteram[offs + 3]) - (i32::from(attr & 0x80) << 1);
            let sy = i32::from(self.buffered_spriteram[offs + 2]);
            let prio = if behind_fg { 1 } else { 3 };

            let dst_y = sy - VIS_Y0;
            let pixels = self.sprites.tile(code);
            for ty in 0..16usize {
                let py = dst_y + ty as i32;
                if !(0..SCREEN_H as i32).contains(&py) {
                    continue;
                }
                let src_y = if flip_y { 15 - ty } else { ty };
                let src_row = src_y * 16;
                for tx in 0..16usize {
                    let px = sx + tx as i32;
                    if !(0..SCREEN_W as i32).contains(&px) {
                        continue;
                    }
                    let src_x = if flip_x { 15 - tx } else { tx };
                    let pen = pixels[src_row + src_x];
                    if pen == 0 {
                        continue;
                    }
                    let clut_idx = color * 16 + usize::from(pen);
                    let entry = (self.spr_clut[clut_idx] & 0x0F)
                        | ((self.spr_bank[clut_idx] & 0x03) << 4)
                        | 0x80;
                    let rgba = self.palette.get(usize::from(entry));
                    self.fb.put_pixel_prio(px, py, rgba, prio);
                }
            }
        }
    }

    fn render_tx(&mut self) {
        for fb_y in 0..SCREEN_H as usize {
            let sy = fb_y + VIS_Y0 as usize;
            let tile_row = sy >> 3;
            let py_in_tile = sy & 7;

            for fb_x in 0..SCREEN_W as usize {
                let tile_col = fb_x >> 3;
                let px_in_tile = fb_x & 7;

                let idx = (tile_row << 5) | tile_col;
                let attr = self.colorram[idx];
                let code = usize::from(self.videoram[idx]) + 2 * usize::from(attr & 0x80);
                let color = usize::from(attr & 0x3F);

                let pen = self.chars.tile(code)[py_in_tile * 8 + px_in_tile];
                let entry = self.char_clut[color * 4 + usize::from(pen)] & 0x0F;
                // TX transparent indirect color is 0xCF (0xC0 | 0x0F).
                if entry == 0x0F {
                    continue;
                }
                let rgba = self.palette.get(0xC0 | usize::from(entry));
                self.fb.put_pixel_prio(fb_x as i32, fb_y as i32, rgba, 4);
            }
        }
    }
}

impl ArcadeDriver for ExedExesBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Capcom Exed Exes ({}): 2x Z80 @ 3 MHz, AY-3-8910 + 2x SN76489A, 256x224 @ {:.2} Hz",
            self.desc.shortname, REFRESH_HZ
        )
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.work_ram.fill(0);
        self.videoram.fill(0);
        self.colorram.fill(0);
        self.spriteram.fill(0);
        self.buffered_spriteram.fill(0);
        self.nbg_yscroll = [0; 2];
        self.nbg_xscroll = [0; 2];
        self.bg_scroll = [0; 2];
        self.chon = false;
        self.sc2on = false;
        self.sc1on = false;
        self.objon = false;
        self.main_irq_pending = false;
        self.main_irq_vector = 0xD7;

        self.audio_cpu.reset();
        self.audio_ram.fill(0);
        self.soundlatch = 0;
        self.ay = Ym2149::ay38910();
        self.ay_addr = 0;
        self.sn1 = Sn76489::new(SnKind::Ti);
        self.sn2 = Sn76489::new(SnKind::Ti);
        self.audio_irq_pending = false;
        self.ay_clock_accum = 0;
        self.sample_frac = 0;
        self.ay_buf.clear();
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (in_system, in_p1, in_p2, dsw0, dsw1) = self.read_ports(input);

        self.sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * 1000;
        let out_frames = ((self.sample_frac / REFRESH_HZ_MILLI) as usize).max(1);
        self.sample_frac %= REFRESH_HZ_MILLI;

        self.mixer.begin_frame(out_frames);
        self.ay_buf.clear();

        let frame_cycles =
            scale_cycles(CYCLES_PER_LINE * TOTAL_SCANLINES as u64, self.config.cpu_speed_percent);
        let grid = LineGrid::new(
            self.main_cpu.cycles(),
            frame_cycles,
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

            let main_target = grid.line_end(i);
            {
                let mut bus = MainBus {
                    rom: &self.main_rom,
                    work_ram: &mut self.work_ram,
                    videoram: &mut self.videoram,
                    colorram: &mut self.colorram,
                    spriteram: &mut self.spriteram,
                    buffered_spriteram: &mut self.buffered_spriteram,
                    nbg_yscroll: &mut self.nbg_yscroll,
                    nbg_xscroll: &mut self.nbg_xscroll,
                    bg_scroll: &mut self.bg_scroll,
                    chon: &mut self.chon,
                    sc2on: &mut self.sc2on,
                    sc1on: &mut self.sc1on,
                    objon: &mut self.objon,
                    soundlatch: &mut self.soundlatch,
                    irq_pending: &mut self.main_irq_pending,
                    irq_vector: self.main_irq_vector,
                    in_system,
                    in_p1,
                    in_p2,
                    dsw0,
                    dsw1,
                };
                self.main_cpu.run(&mut bus, main_target);
            }

            let audio_target = self.audio_cpu.cycles().saturating_add(CYCLES_PER_LINE);
            {
                let mut bus = SoundBus {
                    rom: &self.audio_rom,
                    ram: &mut self.audio_ram,
                    soundlatch: self.soundlatch,
                    ay: &mut self.ay,
                    ay_addr: &mut self.ay_addr,
                    sn1: &mut self.sn1,
                    sn2: &mut self.sn2,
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
                self.ay.clock_many(clocks);
                if render_audio {
                    let s = (self.ay.output() * 8_000.0).clamp(-32_768.0, 32_767.0) as i16;
                    self.ay_buf.push(s);
                }
            }
        }

        let now = self.audio_cpu.cycles();
        self.sn1.run_to(now);
        self.sn2.run_to(now);
        if render_audio {
            if !self.ay_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.ay_buf, route(0.10, SSG_8000));
            }
            self.mixer.mix_resampled_stereo(self.sn1.samples(), route(0.36, SN76489));
            self.mixer.mix_resampled_stereo(self.sn2.samples(), route(0.36, SN76489));
        }
        self.sn1.clear();
        self.sn2.clear();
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
        io.section(*b"EXED", 1, |io, _| {
            self.main_cpu.state(io);
            self.work_ram.state(io);
            self.videoram.state(io);
            self.colorram.state(io);
            self.spriteram.state(io);
            self.buffered_spriteram.state(io);
            self.nbg_yscroll.state(io);
            self.nbg_xscroll.state(io);
            self.bg_scroll.state(io);
            self.chon.state(io);
            self.sc2on.state(io);
            self.sc1on.state(io);
            self.objon.state(io);
            self.main_irq_pending.state(io);
            self.main_irq_vector.state(io);

            self.audio_cpu.state(io);
            self.audio_ram.state(io);
            self.soundlatch.state(io);
            self.ay.state(io);
            self.ay_addr.state(io);
            self.sn1.state(io);
            self.sn2.state(io);
            self.audio_irq_pending.state(io);
            self.ay_clock_accum.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
        });
    }
}
