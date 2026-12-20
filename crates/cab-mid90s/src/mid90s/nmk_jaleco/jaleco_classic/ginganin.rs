//! Jaleco Ginga Ninkyouden hardware driver (`ginganin`, `ginganina`).
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! `src/mame/jaleco/ginganin.cpp` (BSD-3-Clause; Luca Elia):
//! - Main CPU: Motorola 68000 at 6 MHz (VBlank level-1 autovectored IRQ at 60 Hz)
//! - Audio CPU: Motorola 6809 at 3.579545 MHz crystal (894.886 kHz E-clock;
//!   NMI pulsed on soundlatch write, IRQ driven by MC6840 PTM O1 output)
//! - Timer: MC6840 PTM clocked at `3.579545 MHz / 4` (E-clock)
//! - Sound: YM2149 PSG at `3.579545 MHz / 2` + Y8950 (OPL + ADPCM) at 3.579545 MHz
//! - Video: 256x224 (`ROT0`, 60 Hz, visible Y `16..240`), ROM-based 8192x512 16x16 BG,
//!   RAM-based 4096x512 16x16 FG, 256 16x16 sprites, 32x32 8x8 text layer, 1024-entry
//!   `RGBx_444` palette RAM.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{OPL, route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

use super::common::{
    AyRunner, DecodedGfx, GfxLayout, OplRunner, blit_tile, frame_audio_samples, pal4bit,
    read_pad_with_stick, scale_cycles,
};

/// Driver identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "ginganin";

const MAIN_CLOCK_HZ: u64 = 6_000_000;
const SOUND_XTAL_HZ: u64 = 3_579_545;
const SOUND_E_CLOCK_HZ: u64 = SOUND_XTAL_HZ / 4; // 894_886 Hz (6809 E-clock & PTM6840 clock)
const PSG_CLOCK_HZ: u64 = SOUND_XTAL_HZ / 2; // 1_789_772 Hz
const REFRESH_HZ: f64 = 60.0;
const BASE_MAIN_FRAME_CYCLES: u64 = MAIN_CLOCK_HZ / 60; // 100_000
const SLICES_PER_FRAME: u32 = 120;
const VIS_W: u32 = 256;
const VIS_H: u32 = 224;
const VIS_Y_OFFSET: i32 = 16;

const GFX_8X8_4BPP_PACKED_MSB: GfxLayout<'static> = GfxLayout {
    width: 8,
    height: 8,
    plane_offsets: &[0, 1, 2, 3],
    x_offsets: &[0, 4, 8, 12, 16, 20, 24, 28],
    y_offsets: &[0, 32, 64, 96, 128, 160, 192, 224],
    char_increment: 32 * 8,
};

const GFX_16X16_4BPP_COL_2X2_PACKED_MSB: GfxLayout<'static> = GfxLayout {
    width: 16,
    height: 16,
    plane_offsets: &[0, 1, 2, 3],
    x_offsets: &[0, 4, 8, 12, 16, 20, 24, 28, 512, 516, 520, 524, 528, 532, 536, 540],
    y_offsets: &[0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480],
    char_increment: 128 * 8,
};

/// Motorola MC6840 3-channel Programmable Timer Module clocked at the MC6809 E-clock.
#[derive(Clone, Debug)]
struct Ptm6840 {
    cr: [u8; 3],
    latch: [u16; 3],
    counter: [u16; 3],
    msb_buf: u8,
    lsb_buf: u8,
    status: u8,
    status_read_mask: u8,
    output: [bool; 3],
    single_fired: [bool; 3],
    t3_prescale: u8,
}

impl Ptm6840 {
    const fn new() -> Self {
        Self {
            cr: [1, 0, 0],
            latch: [0xFFFF; 3],
            counter: [0xFFFF; 3],
            msb_buf: 0,
            lsb_buf: 0,
            status: 0,
            status_read_mask: 0,
            output: [false; 3],
            single_fired: [false; 3],
            t3_prescale: 0,
        }
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    /// Returns the Timer 1 output pin `O1` state (gated by CR1 bit 7 output enable).
    #[inline]
    const fn output_o1(&self) -> bool {
        (self.cr[0] & 0x80) != 0 && self.output[0]
    }

    fn update_irq(&mut self) {
        let active = ((self.status & 0x01) != 0 && (self.cr[0] & 0x40) != 0)
            || ((self.status & 0x02) != 0 && (self.cr[1] & 0x40) != 0)
            || ((self.status & 0x04) != 0 && (self.cr[2] & 0x40) != 0);
        if active {
            self.status |= 0x80;
        } else {
            self.status &= !0x80;
        }
    }

    fn reload(&mut self, idx: usize) {
        self.counter[idx] = self.latch[idx];
        self.single_fired[idx] = false;
        let mode = (self.cr[idx] >> 3) & 7;
        let one_shot = mode == 4 || mode == 6;
        // Per MC6840 datasheet: initialization sets output high in single-shot, low in continuous.
        self.output[idx] = one_shot && (self.cr[0] & 0x01) == 0;
        if idx == 2 {
            self.t3_prescale = 0;
        }
    }

    fn read(&mut self, offset: u8) -> u8 {
        match offset & 7 {
            0 => 0,
            1 => {
                self.status_read_mask |= self.status & 0x07;
                self.status
            }
            2 | 4 | 6 => {
                let idx = usize::from((offset & 7) - 2) / 2;
                if (self.status_read_mask & (1 << idx)) != 0 {
                    self.status &= !(1 << idx);
                    self.status_read_mask &= !(1 << idx);
                    self.update_irq();
                }
                let val = self.counter[idx];
                self.lsb_buf = val as u8;
                (val >> 8) as u8
            }
            3 | 5 | 7 => self.lsb_buf,
            _ => 0,
        }
    }

    fn write(&mut self, offset: u8, data: u8) {
        match offset & 7 {
            0 | 1 => {
                let idx = if (offset & 7) == 1 {
                    1
                } else if (self.cr[1] & 0x01) != 0 {
                    0
                } else {
                    2
                };
                let prev = self.cr[idx];
                self.cr[idx] = data;
                if idx == 0 && ((prev ^ data) & 0x01) != 0 {
                    self.status = 0;
                    self.status_read_mask = 0;
                    for i in 0..3 {
                        self.reload(i);
                        if (data & 0x01) != 0 {
                            self.output[i] = false;
                        }
                    }
                }
                self.update_irq();
            }
            2 | 4 | 6 => {
                self.msb_buf = data;
            }
            3 | 5 | 7 => {
                let idx = usize::from((offset & 7) - 3) / 2;
                self.latch[idx] = (u16::from(self.msb_buf) << 8) | u16::from(data);
                self.status &= !(1 << idx);
                self.status_read_mask &= !(1 << idx);
                self.update_irq();
                if (self.cr[idx] & 0x10) == 0 || (self.cr[0] & 0x01) != 0 {
                    self.reload(idx);
                }
            }
            _ => {}
        }
    }

    fn step_e_cycles(&mut self, e_ticks: u32) {
        if e_ticks == 0 || (self.cr[0] & 0x01) != 0 {
            return;
        }
        for idx in 0..3 {
            // Only internal E-clock timers run (external clock inputs are tied low).
            if (self.cr[idx] & 0x02) == 0 {
                continue;
            }
            let ticks = if idx == 2 && (self.cr[2] & 0x01) != 0 {
                let t = u32::from(self.t3_prescale) + e_ticks;
                self.t3_prescale = (t & 7) as u8;
                t >> 3
            } else {
                e_ticks
            };
            if ticks == 0 {
                continue;
            }
            if (self.cr[idx] & 0x04) == 0 {
                let mut rem = ticks;
                while rem > 0 {
                    let cur = u32::from(self.counter[idx]);
                    if rem <= cur {
                        self.counter[idx] = (cur - rem) as u16;
                        break;
                    }
                    rem -= cur + 1;
                    self.counter[idx] = 0xFFFF;
                    self.timeout(idx);
                }
            } else {
                for _ in 0..ticks {
                    self.tick_dual8(idx);
                }
            }
        }
    }

    fn tick_dual8(&mut self, idx: usize) {
        let mut msb = self.counter[idx] >> 8;
        let mut lsb = self.counter[idx] & 0xFF;
        if lsb == 0 {
            lsb = self.latch[idx] & 0xFF;
            if msb == 0 {
                self.timeout(idx);
                return;
            }
            msb -= 1;
        } else {
            lsb -= 1;
        }
        self.counter[idx] = (msb << 8) | lsb;
    }

    fn timeout(&mut self, idx: usize) {
        let mode = (self.cr[idx] >> 3) & 7;
        let one_shot = mode == 4 || mode == 6;
        if !one_shot || !self.single_fired[idx] {
            self.status |= 1 << idx;
            self.status_read_mask &= !(1 << idx);
            self.update_irq();
            if one_shot {
                self.output[idx] = false;
                self.single_fired[idx] = true;
            } else {
                self.output[idx] = !self.output[idx];
            }
        }
        self.counter[idx] = self.latch[idx];
    }
}

impl Stateful for Ptm6840 {
    fn state(&mut self, io: &mut StateIo) {
        self.cr.state(io);
        self.latch.state(io);
        self.counter.state(io);
        self.msb_buf.state(io);
        self.lsb_buf.state(io);
        self.status.state(io);
        self.status_read_mask.state(io);
        self.output.state(io);
        self.single_fired.state(io);
        self.t3_prescale.state(io);
    }
}

struct GinganinBoard {
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    bgrom: Vec<u8>,
    ymsnd_rom: Vec<u8>,

    bg_gfx: DecodedGfx,
    fg_gfx: DecodedGfx,
    txt_gfx: DecodedGfx,
    spr_gfx: DecodedGfx,

    main_ram: [u8; 0x4000],
    txtram: [u16; 0x400],
    spriteram: [u16; 0x400],
    paletteram: [u16; 0x400],
    vregs: [u16; 8],
    fgram: [u16; 0x2000],
    audio_ram: [u8; 0x800],

    palette_rgb: [[u8; 4]; 1024],

    layers_ctrl: u16,
    flipscreen: bool,
    vblank_irq: bool,
    soundlatch: u8,
    ptm: Ptm6840,

    psg: AyRunner,
    y8950: OplRunner,
    config: DriverConfig,
}

impl GinganinBoard {
    #[inline]
    fn decode_pal_entry(&mut self, idx: usize) {
        let w = self.paletteram[idx];
        let r = pal4bit((w >> 12) as u8);
        let g = pal4bit((w >> 8) as u8);
        let b = pal4bit((w >> 4) as u8);
        self.palette_rgb[idx] = [r, g, b, 0xFF];
    }

    fn rebuild_palette(&mut self) {
        for i in 0..1024 {
            self.decode_pal_entry(i);
        }
    }

    fn read_p1_p2(&self, input: &FrameInput) -> u16 {
        let p1 = read_pad_with_stick(input, 0);
        let p2 = read_pad_with_stick(input, 1);
        let mut v = 0xFFFFu16;
        if (p1 & ArcadePad::UP) != 0 {
            v &= !0x0001;
        }
        if (p1 & ArcadePad::DOWN) != 0 {
            v &= !0x0002;
        }
        if (p1 & ArcadePad::LEFT) != 0 {
            v &= !0x0004;
        }
        if (p1 & ArcadePad::RIGHT) != 0 {
            v &= !0x0008;
        }
        if (p1 & ArcadePad::BTN1) != 0 {
            v &= !0x0010;
        }
        if (p1 & ArcadePad::BTN2) != 0 {
            v &= !0x0020;
        }
        if (p2 & ArcadePad::UP) != 0 {
            v &= !0x0040;
        }
        if (p2 & ArcadePad::DOWN) != 0 {
            v &= !0x0080;
        }
        if (p2 & ArcadePad::LEFT) != 0 {
            v &= !0x0100;
        }
        if (p2 & ArcadePad::RIGHT) != 0 {
            v &= !0x0200;
        }
        if (p2 & ArcadePad::BTN1) != 0 {
            v &= !0x0400;
        }
        if (p2 & ArcadePad::BTN2) != 0 {
            v &= !0x0800;
        }
        if (p1 & ArcadePad::COIN) != 0 {
            v &= !0x1000;
        }
        if (p2 & ArcadePad::COIN) != 0 {
            v &= !0x2000;
        }
        if (p1 & ArcadePad::START) != 0 {
            v &= !0x4000;
        }
        if (p2 & ArcadePad::START) != 0 {
            v &= !0x8000;
        }
        v
    }

    fn read_dsw(&self, input: &FrameInput) -> u16 {
        // Factory default from MAME:
        // Low byte: Coin A 1C/1C (0x07), Coin B 1C/1C (0x38), Infinite Lives Off (0x40),
        //           Free Play & Invuln Off (0x80) -> 0xFF
        // High byte: Lives 3 (0x03), Demo Sounds On (0x04), Cabinet Upright (0x00),
        //            Unknown (0x30), Flip Off (0x40), Freeze Off (0x80) -> 0xF7
        let lo = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            let mut v = 0xFFu8;
            if self.config.free_play {
                v &= !0x80;
            }
            v
        };
        let hi = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            0xF7u8
        };
        (u16::from(hi) << 8) | u16::from(lo)
    }

    fn apply_vreg(&mut self, reg: usize, audio_cpu: &mut M6809Cpu) {
        let data = self.vregs[reg];
        match reg {
            4 => self.layers_ctrl = data,
            6 => self.flipscreen = (data & 1) == 0,
            7 => {
                self.soundlatch = (data & 0xFF) as u8;
                audio_cpu.set_nmi(true);
                audio_cpu.set_nmi(false);
            }
            _ => {}
        }
    }

    fn render_frame(&self, fb: &mut Framebuffer) {
        let flip = self.flipscreen;

        // 1. BG layer (ROM-based 512x32 16x16 tiles = 8192x512, TILEMAP_SCAN_COLS, pal base 0x300)
        if (self.layers_ctrl & 1) != 0 {
            let bg_scrolly = i32::from(self.vregs[2]);
            let bg_scrollx = i32::from(self.vregs[3]);
            let rgba = fb.rgba_mut();
            for sy in 0..(VIS_H as usize) {
                let screen_y = sy as i32 + VIS_Y_OFFSET;
                let eff_y = if flip { 255 - screen_y } else { screen_y };
                let wy = (eff_y + bg_scrolly) & 0x1FF;
                let tile_row = (wy >> 4) as usize;
                let py_in_tile = (wy & 15) as usize;
                let row_off = sy * 256 * 4;
                for sx in 0..256usize {
                    let eff_x = if flip { 255 - sx as i32 } else { sx as i32 };
                    let wx = (eff_x + bg_scrollx) & 0x1FFF;
                    let tile_col = (wx >> 4) as usize;
                    let px_in_tile = (wx & 15) as usize;

                    let ti = (tile_col * 32 + tile_row) & 0x3FFF;
                    let hi = *self.bgrom.get(ti * 2).unwrap_or(&0);
                    let lo = *self.bgrom.get(ti * 2 + 1).unwrap_or(&0);
                    let word = u16::from_be_bytes([hi, lo]);
                    let code = usize::from(word & 0x0FFF);
                    let color = usize::from(word >> 12);
                    let pen = self.bg_gfx.pixel(code, px_in_tile, py_in_tile);
                    let col = self.palette_rgb[0x300 + color * 16 + usize::from(pen)];
                    let dst = row_off + sx * 4;
                    rgba[dst..dst + 4].copy_from_slice(&col);
                }
            }
        } else {
            fb.clear(self.palette_rgb[0]);
        }

        // 2. FG layer (RAM-based 256x32 16x16 tiles = 4096x512, TILEMAP_SCAN_COLS, pal base 0x200)
        if (self.layers_ctrl & 2) != 0 {
            let fg_scrolly = i32::from(self.vregs[0]);
            let fg_scrollx = i32::from(self.vregs[1]);
            let rgba = fb.rgba_mut();
            for sy in 0..(VIS_H as usize) {
                let screen_y = sy as i32 + VIS_Y_OFFSET;
                let eff_y = if flip { 255 - screen_y } else { screen_y };
                let wy = (eff_y + fg_scrolly) & 0x1FF;
                let tile_row = (wy >> 4) as usize;
                let py_in_tile = (wy & 15) as usize;
                let row_off = sy * 256 * 4;
                for sx in 0..256usize {
                    let eff_x = if flip { 255 - sx as i32 } else { sx as i32 };
                    let wx = (eff_x + fg_scrollx) & 0xFFF;
                    let tile_col = (wx >> 4) as usize;
                    let px_in_tile = (wx & 15) as usize;

                    let ti = (tile_col * 32 + tile_row) & 0x1FFF;
                    let word = self.fgram[ti];
                    let code = usize::from(word & 0x0FFF);
                    let color = usize::from(word >> 12);
                    let pen = self.fg_gfx.pixel(code, px_in_tile, py_in_tile);
                    if pen != 15 {
                        let col = self.palette_rgb[0x200 + color * 16 + usize::from(pen)];
                        let dst = row_off + sx * 4;
                        rgba[dst..dst + 4].copy_from_slice(&col);
                    }
                }
            }
        }

        // 3. Sprites (256 entries, 16x16, transparent pen 15, palette base 0x100)
        if (self.layers_ctrl & 8) != 0 {
            for offs in (0..self.spriteram.len()).step_by(4) {
                let wy = self.spriteram[offs];
                let wx = self.spriteram[offs + 1];
                let code_word = self.spriteram[offs + 2];
                let attr = self.spriteram[offs + 3];

                let mut x = i32::from(wx & 0xFF) - i32::from(wx & 0x100);
                let mut y = i32::from(wy & 0xFF) - i32::from(wy & 0x100);
                let mut flipx = (code_word & 0x4000) != 0;
                let mut flipy = (code_word & 0x8000) != 0;
                let code = usize::from(code_word & 0x3FFF);
                let color = usize::from(attr >> 12);

                if flip {
                    x = 240 - x;
                    y = 240 - y;
                    flipx = !flipx;
                    flipy = !flipy;
                }

                let pal_base = 0x100 + color * 16;
                let pal = &self.palette_rgb;
                blit_tile(
                    fb,
                    &self.spr_gfx,
                    code,
                    x,
                    y - VIS_Y_OFFSET,
                    flipx,
                    flipy,
                    Some(15),
                    |px| pal[pal_base + usize::from(px)],
                );
            }
        }

        // 4. Text layer (32x32 8x8 tiles, TILEMAP_SCAN_ROWS, transparent pen 15, palette base 0x000)
        if (self.layers_ctrl & 4) != 0 {
            let rgba = fb.rgba_mut();
            for sy in 0..(VIS_H as usize) {
                let screen_y = sy as i32 + VIS_Y_OFFSET;
                let eff_y = if flip { 255 - screen_y } else { screen_y };
                let tile_row = ((eff_y >> 3) & 31) as usize;
                let py_in_tile = (eff_y & 7) as usize;
                let row_off = sy * 256 * 4;
                for sx in 0..256usize {
                    let eff_x = if flip { 255 - sx as i32 } else { sx as i32 };
                    let tile_col = ((eff_x >> 3) & 31) as usize;
                    let px_in_tile = (eff_x & 7) as usize;

                    let ti = tile_row * 32 + tile_col;
                    let word = self.txtram[ti];
                    let code = usize::from(word & 0x0FFF);
                    let color = usize::from(word >> 12);
                    let pen = self.txt_gfx.pixel(code, px_in_tile, py_in_tile);
                    if pen != 15 {
                        let col = self.palette_rgb[color * 16 + usize::from(pen)];
                        let dst = row_off + sx * 4;
                        rgba[dst..dst + 4].copy_from_slice(&col);
                    }
                }
            }
        }
    }
}

/// Ginga Ninkyouden arcade board driver.
pub struct GinganinDriver {
    desc: &'static RomSetDesc,
    main_cpu: M68kCpu,
    audio_cpu: M6809Cpu,
    board: GinganinBoard,
    mixer: AudioMixer,
    fb: Framebuffer,
    audio_cycle_rem: u64,
    audio_frac: u64,
}

/// Constructs a [`GinganinDriver`] from a loaded ROM set and configuration.
///
/// # Errors
/// Returns an error if any required ROM region is missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = rom_set.require_region("maincpu")?.to_vec();
    let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
    let bgrom = rom_set.require_region("bgrom")?.to_vec();
    let ymsnd_rom = rom_set.require_region("ymsnd")?.to_vec();

    let bg_gfx =
        DecodedGfx::decode(rom_set.require_region("bgtiles")?, &GFX_16X16_4BPP_COL_2X2_PACKED_MSB);
    let fg_gfx =
        DecodedGfx::decode(rom_set.require_region("fgtiles")?, &GFX_16X16_4BPP_COL_2X2_PACKED_MSB);
    let txt_gfx = DecodedGfx::decode(rom_set.require_region("txttiles")?, &GFX_8X8_4BPP_PACKED_MSB);

    // Reconstruct the full 0x50000 sprites buffer from `sprites_06` (gn_06.bin, split across
    // [0..0x10000] and [0x40000..0x50000]) and `sprites` (gn_07..gn_09 at [0x10000..0x40000]).
    let spr_base = rom_set.require_region("sprites")?;
    let spr_06 = rom_set.require_region("sprites_06")?;
    let mut full_sprites = vec![0xFFu8; 0x50000];
    let n0 = spr_06.len().min(0x10000);
    full_sprites[..n0].copy_from_slice(&spr_06[..n0]);
    if spr_base.len() > 0x10000 {
        let mid_end = spr_base.len().min(0x40000);
        full_sprites[0x10000..mid_end].copy_from_slice(&spr_base[0x10000..mid_end]);
    }
    if spr_06.len() > 0x10000 {
        let n1 = (spr_06.len() - 0x10000).min(0x10000);
        full_sprites[0x40000..0x40000 + n1].copy_from_slice(&spr_06[0x10000..0x10000 + n1]);
    }
    let spr_gfx = DecodedGfx::decode(&full_sprites, &GFX_16X16_4BPP_COL_2X2_PACKED_MSB);

    let board = GinganinBoard {
        main_rom,
        audio_rom,
        bgrom,
        ymsnd_rom,
        bg_gfx,
        fg_gfx,
        txt_gfx,
        spr_gfx,
        main_ram: [0; 0x4000],
        txtram: [0; 0x400],
        spriteram: [0; 0x400],
        paletteram: [0; 0x400],
        vregs: [0; 8],
        fgram: [0; 0x2000],
        audio_ram: [0; 0x800],
        palette_rgb: [[0, 0, 0, 0xFF]; 1024],
        layers_ctrl: 0,
        flipscreen: false,
        vblank_irq: false,
        soundlatch: 0,
        ptm: Ptm6840::new(),
        psg: AyRunner::ym2149(PSG_CLOCK_HZ),
        y8950: OplRunner::y8950(SOUND_XTAL_HZ),
        config: *config,
    };

    let mut driver = GinganinDriver {
        desc: rom_set.desc,
        main_cpu: M68kCpu::new(),
        audio_cpu: M6809Cpu::new(),
        board,
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        fb: Framebuffer::new(VIS_W, VIS_H),
        audio_cycle_rem: 0,
        audio_frac: 0,
    };
    driver.reset();
    Ok(Box::new(driver))
}

struct MainBus<'a> {
    board: &'a mut GinganinBoard,
    audio_cpu: &'a mut M6809Cpu,
    input: &'a FrameInput,
}

impl MainBus<'_> {
    #[inline]
    fn read_word_raw(&self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x000000..=0x01FFFE => {
                let i = a as usize;
                let hi = *self.board.main_rom.get(i).unwrap_or(&0xFF);
                let lo = *self.board.main_rom.get(i + 1).unwrap_or(&0xFF);
                u16::from_be_bytes([hi, lo])
            }
            0x020000..=0x023FFE => {
                let i = (a - 0x020000) as usize;
                u16::from_be_bytes([self.board.main_ram[i], self.board.main_ram[i + 1]])
            }
            0x030000..=0x0307FE => self.board.txtram[((a - 0x030000) >> 1) as usize],
            0x040000..=0x0407FE => self.board.spriteram[((a - 0x040000) >> 1) as usize],
            0x050000..=0x0507FE => self.board.paletteram[((a - 0x050000) >> 1) as usize],
            0x060000..=0x06000E => self.board.vregs[((a - 0x060000) >> 1) as usize],
            0x068000..=0x06BFFE => self.board.fgram[((a - 0x068000) >> 1) as usize],
            0x070000 => self.board.read_p1_p2(self.input),
            0x070002 => self.board.read_dsw(self.input),
            _ => 0xFFFF,
        }
    }

    #[inline]
    fn write_word_masked(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            // POST writes to 0x10000..0x13FFF; ROM area ignores writes.
            0x000000..=0x01FFFE => {}
            0x020000..=0x023FFE => {
                let i = (a - 0x020000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.board.main_ram[i] = (val >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.board.main_ram[i + 1] = val as u8;
                }
            }
            0x030000..=0x0307FE => {
                let idx = ((a - 0x030000) >> 1) as usize;
                self.board.txtram[idx] = (self.board.txtram[idx] & !mask) | (val & mask);
            }
            0x040000..=0x0407FE => {
                let idx = ((a - 0x040000) >> 1) as usize;
                self.board.spriteram[idx] = (self.board.spriteram[idx] & !mask) | (val & mask);
            }
            0x050000..=0x0507FE => {
                let idx = ((a - 0x050000) >> 1) as usize;
                self.board.paletteram[idx] = (self.board.paletteram[idx] & !mask) | (val & mask);
                self.board.decode_pal_entry(idx);
            }
            0x060000..=0x06000E => {
                let idx = ((a - 0x060000) >> 1) as usize;
                self.board.vregs[idx] = (self.board.vregs[idx] & !mask) | (val & mask);
                self.board.apply_vreg(idx, self.audio_cpu);
            }
            0x068000..=0x06BFFE => {
                let idx = ((a - 0x068000) >> 1) as usize;
                self.board.fgram[idx] = (self.board.fgram[idx] & !mask) | (val & mask);
            }
            _ => {}
        }
    }
}

impl M68kBus for MainBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.read_word_raw(addr);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_word_raw(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.write_word_masked(addr, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_word_masked(addr, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_word_masked(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.board.vblank_irq { 1 } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.vblank_irq { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.board.vblank_irq = false;
        None
    }

    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        (addr & 0x00FF_FFFF) <= 0x023FFF
    }
}

struct SoundBus<'a> {
    board: &'a mut GinganinBoard,
    render_audio: bool,
}

impl SoundBus<'_> {
    #[inline]
    fn tick_e(&mut self, cycles: u32) {
        self.board.ptm.step_e_cycles(cycles);
        self.board.psg.step_cpu_cycles(
            u64::from(cycles),
            SOUND_E_CLOCK_HZ,
            u64::from(DEFAULT_SAMPLE_RATE),
            self.render_audio,
        );
        self.board.y8950.step_cpu_cycles(
            u64::from(cycles),
            SOUND_E_CLOCK_HZ,
            &self.board.ymsnd_rom,
            self.render_audio,
        );
    }
}

impl M6809Bus for SoundBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.tick_e(1);
        match addr {
            0x0000..=0x07FF => self.board.audio_ram[usize::from(addr)],
            0x0800..=0x0807 => self.board.ptm.read((addr & 7) as u8),
            0x1800 => self.board.soundlatch,
            0x2000..=0x2001 => self.board.y8950.chip.read_port((addr & 1) as u8),
            0x4000..=0xFFFF => *self.board.audio_rom.get(usize::from(addr)).unwrap_or(&0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.tick_e(1);
        match addr {
            0x0000..=0x07FF => self.board.audio_ram[usize::from(addr)] = val,
            0x0800..=0x0807 => self.board.ptm.write((addr & 7) as u8, val),
            0x2000..=0x2001 => self.board.y8950.chip.write_port((addr & 1) as u8, val),
            0x2800 => self.board.psg.write_addr(val),
            0x2801 => self.board.psg.write_data(val),
            _ => {}
        }
    }

    fn idle(&mut self, cycles: u32) {
        self.tick_e(cycles);
    }
}

impl ArcadeDriver for GinganinDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "M68000 @ 6 MHz + MC6809 @ 895 kHz E, MC6840 PTM, YM2149 + Y8950, 256x224".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.psg.begin_frame();
        self.board.y8950.begin_frame();

        let main_total = scale_cycles(BASE_MAIN_FRAME_CYCLES, self.board.config.cpu_speed_percent);
        let main_start = self.main_cpu.cycles();

        // Exact 6809 E-cycles for one 60 Hz frame with fractional carry.
        let total_num = SOUND_E_CLOCK_HZ + self.audio_cycle_rem;
        let audio_total = total_num / 60;
        self.audio_cycle_rem = total_num % 60;
        let mut audio_done = 0u64;

        for slice in 0..SLICES_PER_FRAME {
            let main_target =
                main_start + (main_total * u64::from(slice + 1)) / u64::from(SLICES_PER_FRAME);
            {
                let mut bus =
                    MainBus { board: &mut self.board, audio_cpu: &mut self.audio_cpu, input };
                self.main_cpu.run(&mut bus, main_target);
            }

            let audio_target = (audio_total * u64::from(slice + 1)) / u64::from(SLICES_PER_FRAME);
            {
                let mut bus = SoundBus { board: &mut self.board, render_audio };
                while audio_done < audio_target {
                    self.audio_cpu.set_irq(bus.board.ptm.output_o1());
                    let c = self.audio_cpu.step(&mut bus);
                    audio_done += u64::from(c);
                }
                self.audio_cpu.set_irq(bus.board.ptm.output_o1());
            }
        }

        // Assert VBlank level-1 IRQ for next frame start.
        self.board.vblank_irq = true;
        self.main_cpu.invalidate_irq_cache();

        if render_video {
            self.board.render_frame(&mut self.fb);
        }

        let out_frames = frame_audio_samples(DEFAULT_SAMPLE_RATE, REFRESH_HZ, &mut self.audio_frac);
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.board.psg.buf, route(0.10, ssg(10_000.0)));
            self.mixer.mix_resampled_mono(&self.board.y8950.buf, route(1.0, OPL));
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.board.main_ram.fill(0);
        self.board.txtram.fill(0);
        self.board.spriteram.fill(0);
        self.board.paletteram.fill(0);
        self.board.vregs.fill(0);
        self.board.fgram.fill(0);
        self.board.audio_ram.fill(0);
        self.board.palette_rgb.fill([0, 0, 0, 0xFF]);
        self.board.layers_ctrl = 0;
        self.board.flipscreen = false;
        self.board.vblank_irq = false;
        self.board.soundlatch = 0;
        self.board.ptm.reset();
        self.board.psg.reset();
        self.board.y8950.reset();
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.audio_cycle_rem = 0;
        self.audio_frac = 0;

        let empty_input = FrameInput::default();
        {
            let mut bus = MainBus {
                board: &mut self.board,
                audio_cpu: &mut self.audio_cpu,
                input: &empty_input,
            };
            self.main_cpu.reset(&mut bus);
        }
        {
            let mut bus = SoundBus { board: &mut self.board, render_audio: false };
            self.audio_cpu.reset(&mut bus);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.board.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GNGN", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.board.main_ram.state(io);
            self.board.txtram.state(io);
            self.board.spriteram.state(io);
            self.board.paletteram.state(io);
            self.board.vregs.state(io);
            self.board.fgram.state(io);
            self.board.audio_ram.state(io);
            self.board.layers_ctrl.state(io);
            self.board.flipscreen.state(io);
            self.board.vblank_irq.state(io);
            self.board.soundlatch.state(io);
            self.board.ptm.state(io);
            self.board.psg.state(io);
            self.board.y8950.state(io);
            self.mixer.state(io);
            self.audio_cycle_rem.state(io);
            self.audio_frac.state(io);
        });
        if io.loading() {
            self.board.rebuild_palette();
            self.main_cpu.invalidate_irq_cache();
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.main_ram)
    }
}
