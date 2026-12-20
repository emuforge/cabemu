//! Capcom Vulgus (`vulgus`, `vulgusa`, `vulgusj`, `mach9`, 1984) arcade board driver.
//!
//! Hardware overview (derived from audited MAME `mame0289` `src/mame/capcom/vulgus.cpp`,
//! BSD-3-Clause, copyright Mirko Buffoni):
//! - Main CPU: Zilog Z80 @ 3.000 MHz (`12 MHz / 4`), IM 0 scanline interrupts from `irqprom`
//!   (`RST 08h` at scanline 109, `RST 10h` at scanline 240).
//! - Sound CPU: Zilog Z80 @ 3.000 MHz (`12 MHz / 4`), 8 periodic IRQs per frame from `irqprom`,
//!   dual sound latches (`0xC800`/`0xC801` -> `0x6000`/`0x6001`) + 2x AY-3-8910 @ 1.500 MHz.
//! - Video: 256x224 visible (`0..256, 16..240` of 384x262 raster @ 59.637 Hz), 32x32 16x16
//!   column-major scrolling BG tilemap (4 palette banks), 32x32 8x8 FG char layer, 32 multi-height
//!   16x16..16x256 sprites, 256-entry resistor-weighted RGB444 PROM palette + 3 CLUT PROMs.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{SSG_8000, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{DecodedGfx, GfxLayout, LineGrid, scale_cycles};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "vulgus";

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VIS_Y0: i32 = 16;
const TOTAL_SCANLINES: usize = 262;
const VBLANK_LINE: u32 = 240;
const CYCLES_PER_LINE: u64 = 192; // 3 MHz / 6 MHz * 384 pixels
const AY_CLOCK_HZ: u64 = 1_500_000;
const REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 262.0);
const REFRESH_HZ_MILLI: u64 = 59_637;

/// Registry constructor for the Vulgus arcade board driver.
///
/// # Errors
/// Returns an error if required ROM regions are missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(VulgusBoard::new(rom_set, config)?))
}

#[inline]
const fn resistor4(v: u8) -> u8 {
    let b0 = v & 1;
    let b1 = (v >> 1) & 1;
    let b2 = (v >> 2) & 1;
    let b3 = (v >> 3) & 1;
    0x0E * b0 + 0x1F * b1 + 0x43 * b2 + 0x8F * b3
}

fn build_palette(proms: &[u8]) -> Palette {
    let mut pal = Palette::new(256);
    for i in 0..256 {
        let r = resistor4(proms.get(i).copied().unwrap_or(0));
        let g = resistor4(proms.get(256 + i).copied().unwrap_or(0));
        let b = resistor4(proms.get(512 + i).copied().unwrap_or(0));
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
    work_ram: &'a mut [u8; 0x1000],
    fg_ram: &'a mut [u8; 0x800],
    bg_ram: &'a mut [u8; 0x800],
    spr_ram: &'a mut [u8; 0x80],
    scroll_low: &'a mut [u8; 2],
    scroll_high: &'a mut [u8; 2],
    palette_bank: &'a mut u8,
    flip_screen: &'a mut bool,
    soundlatch: &'a mut [u8; 2],
    irq_pending: &'a mut bool,
    irq_vector: u8,
    in_system: u8,
    in_p1: u8,
    in_p2: u8,
    dsw1: u8,
    dsw2: u8,
}

impl Z80Bus for MainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x9FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0xC000 => self.in_system,
            0xC001 => self.in_p1,
            0xC002 => self.in_p2,
            0xC003 => self.dsw1,
            0xC004 => self.dsw2,
            0xC802..=0xC803 => self.scroll_low[usize::from(addr - 0xC802)],
            0xC902..=0xC903 => self.scroll_high[usize::from(addr - 0xC902)],
            0xD000..=0xD7FF => self.fg_ram[usize::from(addr - 0xD000)],
            0xD800..=0xDFFF => self.bg_ram[usize::from(addr - 0xD800)],
            0xE000..=0xEFFF => self.work_ram[usize::from(addr - 0xE000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC800 => self.soundlatch[0] = val,
            0xC801 => self.soundlatch[1] = val,
            0xC802..=0xC803 => self.scroll_low[usize::from(addr - 0xC802)] = val,
            0xC804 => {
                *self.flip_screen = (val & 0x80) != 0;
            }
            0xC805 => {
                *self.palette_bank = val & 0x03;
            }
            0xC902..=0xC903 => self.scroll_high[usize::from(addr - 0xC902)] = val,
            0xCC00..=0xCC7F => self.spr_ram[usize::from(addr - 0xCC00)] = val,
            0xD000..=0xD7FF => self.fg_ram[usize::from(addr - 0xD000)] = val,
            0xD800..=0xDFFF => self.bg_ram[usize::from(addr - 0xD800)] = val,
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

/// Emulated Capcom Vulgus arcade board.
pub struct VulgusBoard {
    desc: &'static RomSetDesc,
    config: DriverConfig,

    // Immutable ROM and decoded graphics data.
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    irqprom: [u8; 0x100],
    palette: Palette,
    char_clut: [u8; 0x100],
    spr_clut: [u8; 0x100],
    bg_clut: [u8; 0x100],
    chars: DecodedGfx,
    tiles: DecodedGfx,
    sprites: DecodedGfx,

    // Main CPU state and memory.
    main_cpu: Z80Cpu,
    work_ram: [u8; 0x1000],
    fg_ram: [u8; 0x800],
    bg_ram: [u8; 0x800],
    spr_ram: [u8; 0x80],
    scroll_low: [u8; 2],
    scroll_high: [u8; 2],
    palette_bank: u8,
    flip_screen: bool,
    main_irq_pending: bool,
    main_irq_vector: u8,

    // Audio CPU state and AY-3-8910 pair.
    audio_cpu: Z80Cpu,
    audio_ram: [u8; 0x800],
    soundlatch: [u8; 2],
    ay1: Ym2149,
    ay2: Ym2149,
    ay1_addr: u8,
    ay2_addr: u8,
    audio_irq_pending: bool,
    ay_clock_accum: u64,
    sample_frac: u64,
    audio_buf: Vec<i16>,
    mixer: AudioMixer,

    // Output framebuffer.
    fb: Framebuffer,
}

impl VulgusBoard {
    /// Creates a new Vulgus board from the loaded ROM set and driver configuration.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let chars_rom = rom_set.require_region("chars")?;
        let tiles_rom = rom_set.require_region("tiles")?;
        let sprites_rom = rom_set.require_region("sprites")?;
        let irqprom_slice = rom_set.require_region("irqprom")?;
        let proms = rom_set.require_region("proms")?;

        let mut irqprom = [0u8; 0x100];
        let copy_irq = irqprom_slice.len().min(0x100);
        irqprom[..copy_irq].copy_from_slice(&irqprom_slice[..copy_irq]);

        let palette = build_palette(proms);
        let mut char_clut = [0u8; 0x100];
        let mut spr_clut = [0u8; 0x100];
        let mut bg_clut = [0u8; 0x100];
        if proms.len() >= 0x400 {
            char_clut.copy_from_slice(&proms[0x300..0x400]);
        }
        if proms.len() >= 0x500 {
            spr_clut.copy_from_slice(&proms[0x400..0x500]);
        }
        if proms.len() >= 0x600 {
            bg_clut.copy_from_slice(&proms[0x500..0x600]);
        }

        let mut board = Self {
            desc: rom_set.desc,
            config: *config,
            main_rom,
            audio_rom,
            irqprom,
            palette,
            char_clut,
            spr_clut,
            bg_clut,
            chars: decode_chars(chars_rom),
            tiles: decode_tiles(tiles_rom),
            sprites: decode_sprites(sprites_rom),
            main_cpu: crate::z80::power_on(),
            work_ram: [0; 0x1000],
            fg_ram: [0; 0x800],
            bg_ram: [0; 0x800],
            spr_ram: [0; 0x80],
            scroll_low: [0; 2],
            scroll_high: [0; 2],
            palette_bank: 0,
            flip_screen: false,
            main_irq_pending: false,
            main_irq_vector: 0xD7,
            audio_cpu: crate::z80::power_on(),
            audio_ram: [0; 0x800],
            soundlatch: [0; 2],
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
        if p2.has(ArcadePad::COIN) {
            sys &= !0x40;
        }
        if p1.has(ArcadePad::COIN) || p1.has(ArcadePad::SERVICE) {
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

        // DSW1 default: 3 lives (0x03), Coin B 1C/1C (0x1C), Coin A 1C/1C (0xE0) => 0xFF.
        let mut dsw1 = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            0xFF
        };
        if self.config.free_play {
            dsw1 &= !0xE0;
        }

        // DSW2 default: demo music on (0x04), demo sounds on (0x08), bonus 20k/60k (0x70),
        // upright cabinet (0x00 in bit 7) => 0x7F.
        let dsw2 = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            0x7F
        };

        (sys, encode_pad(p1), encode_pad(p2), dsw1, dsw2)
    }

    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);
        self.render_bg();
        self.render_sprites();
        self.render_fg();
    }

    fn render_bg(&mut self) {
        let scroll_x = usize::from(self.scroll_low[1]) | (usize::from(self.scroll_high[1]) << 8);
        let scroll_y = usize::from(self.scroll_low[0]) | (usize::from(self.scroll_high[0]) << 8);
        let pal_bank_offset = usize::from(self.palette_bank & 0x03) * 64;
        let flip = self.flip_screen;

        for fb_y in 0..SCREEN_H as usize {
            let sy = fb_y + VIS_Y0 as usize;
            let eff_y = if flip { 255 - sy } else { sy };
            let map_y = (eff_y + scroll_y) & 0x1FF;
            let tile_row = map_y >> 4;
            let py_in_tile = map_y & 0x0F;

            for fb_x in 0..SCREEN_W as usize {
                let eff_x = if flip { 255 - fb_x } else { fb_x };
                let map_x = (eff_x + scroll_x) & 0x1FF;
                let tile_col = map_x >> 4;
                let px_in_tile = map_x & 0x0F;

                // TILEMAP_SCAN_COLS for 32x32 tiles: idx = col * 32 + row.
                let idx = (tile_col << 5) | tile_row;
                let attr = self.bg_ram[idx + 0x400];
                let code = usize::from(self.bg_ram[idx]) | (usize::from(attr & 0x80) << 1);
                let color = usize::from(attr & 0x1F);
                let flip_x = (attr & 0x20) != 0;
                let flip_y = (attr & 0x40) != 0;

                let tx = if flip_x { 15 - px_in_tile } else { px_in_tile };
                let ty = if flip_y { 15 - py_in_tile } else { py_in_tile };
                let pen = self.tiles.tile(code)[ty * 16 + tx];
                let entry = self.bg_clut[color * 8 + usize::from(pen)] & 0x0F;
                let rgba = self.palette.get(pal_bank_offset + usize::from(entry));
                self.fb.put_pixel_prio(fb_x as i32, fb_y as i32, rgba, 1);
            }
        }
    }

    fn render_sprites(&mut self) {
        let flip = self.flip_screen;
        for offs in (0..self.spr_ram.len()).step_by(4).rev() {
            let b0 = self.spr_ram[offs];
            let b1 = self.spr_ram[offs + 1];
            let b2 = self.spr_ram[offs + 2];
            let b3 = self.spr_ram[offs + 3];

            let mut code = usize::from(b0 & 0x7F)
                | (usize::from((b1 >> 5) & 1) << 7)
                | (usize::from((b0 >> 7) & 1) << 8);
            let color = usize::from(b1 & 0x0F);
            let mut sy = i32::from(b2);
            let mut sx = i32::from(b3) - if (b1 & 0x10) != 0 { 256 } else { 0 };
            let dir = if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                -1
            } else {
                1
            };

            let size = (b1 >> 6) & 0x03;
            let rows: usize = if size == 3 { 16 } else { 1 << size };
            code &= !(rows - 1);

            for i in 0..rows {
                let dst_y = sy + 16 * (i as i32) * dir - VIS_Y0;
                let pixels = self.sprites.tile(code + i);
                for ty in 0..16usize {
                    let py = dst_y + ty as i32;
                    if !(0..SCREEN_H as i32).contains(&py) {
                        continue;
                    }
                    let src_y = if flip { 15 - ty } else { ty };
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
                        let entry = self.spr_clut[color * 16 + usize::from(pen)] & 0x0F;
                        let rgba = self.palette.get(16 + usize::from(entry));
                        self.fb.put_pixel_prio(px, py, rgba, 2);
                    }
                }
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
                let entry = self.char_clut[color * 4 + usize::from(pen)] & 0x0F;
                // FG tilemap transparent indirect color is 47 (32 + 15).
                if entry == 15 {
                    continue;
                }
                let rgba = self.palette.get(32 + usize::from(entry));
                self.fb.put_pixel_prio(fb_x as i32, fb_y as i32, rgba, 3);
            }
        }
    }
}

impl ArcadeDriver for VulgusBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Capcom Vulgus ({}): 2x Z80 @ 3 MHz, 2x AY-3-8910 @ 1.5 MHz, 256x224 @ {:.2} Hz",
            self.desc.shortname, REFRESH_HZ
        )
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.work_ram.fill(0);
        self.fg_ram.fill(0);
        self.bg_ram.fill(0);
        self.spr_ram.fill(0);
        self.scroll_low = [0; 2];
        self.scroll_high = [0; 2];
        self.palette_bank = 0;
        self.flip_screen = false;
        self.main_irq_pending = false;
        self.main_irq_vector = 0xD7;

        self.audio_cpu.reset();
        self.audio_ram.fill(0);
        self.soundlatch = [0; 2];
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
        let (in_system, in_p1, in_p2, dsw1, dsw2) = self.read_ports(input);

        self.sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * 1000;
        let out_frames = ((self.sample_frac / REFRESH_HZ_MILLI) as usize).max(1);
        self.sample_frac %= REFRESH_HZ_MILLI;

        self.mixer.begin_frame(out_frames);
        self.audio_buf.clear();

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
                    fg_ram: &mut self.fg_ram,
                    bg_ram: &mut self.bg_ram,
                    spr_ram: &mut self.spr_ram,
                    scroll_low: &mut self.scroll_low,
                    scroll_high: &mut self.scroll_high,
                    palette_bank: &mut self.palette_bank,
                    flip_screen: &mut self.flip_screen,
                    soundlatch: &mut self.soundlatch,
                    irq_pending: &mut self.main_irq_pending,
                    irq_vector: self.main_irq_vector,
                    in_system,
                    in_p1,
                    in_p2,
                    dsw1,
                    dsw2,
                };
                self.main_cpu.run(&mut bus, main_target);
            }

            let audio_target = self.audio_cpu.cycles().saturating_add(CYCLES_PER_LINE);
            {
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
            self.mixer.mix_resampled_mono(&self.audio_buf, route(0.25, SSG_8000));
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
        io.section(*b"VULG", 1, |io, _| {
            self.main_cpu.state(io);
            self.work_ram.state(io);
            self.fg_ram.state(io);
            self.bg_ram.state(io);
            self.spr_ram.state(io);
            self.scroll_low.state(io);
            self.scroll_high.state(io);
            self.palette_bank.state(io);
            self.flip_screen.state(io);
            self.main_irq_pending.state(io);
            self.main_irq_vector.state(io);

            self.audio_cpu.state(io);
            self.audio_ram.state(io);
            self.soundlatch.state(io);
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
