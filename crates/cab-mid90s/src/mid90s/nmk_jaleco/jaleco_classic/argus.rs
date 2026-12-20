//! NMK / Jaleco Argus hardware driver (`argus`, `valtric`, `butasan`, `butasanj`).
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! `src/mame/jaleco/argus.cpp`, `src/mame/jaleco/argus.h`,
//! `src/mame/jaleco/argus_v.cpp`, and `src/mame/jaleco/jalblend.cpp`
//! (BSD-3-Clause; Yochizo, David Haywood, Luca Elia):
//! - Main CPU: Z80 at 5 MHz (banked 16 KiB window at `$8000..=$BFFF`, IM0 `RST 08h` / `RST 10h`)
//! - Audio CPU: Z80 at 5 MHz
//! - Sound: 1x YM2203 at 1.5 MHz (`argus`) or 2x YM2203 at 1.5 MHz (`valtric`, `butasan`)
//! - Video:
//!   - `argus`: 256x224 (`ROT270`, 54 Hz), VROM-driven BG0, scrolling BG1, sprites with
//!     BG1 priority split and Jaleco blending, 8x8 text layer, BG0 intensity & greyscale.
//!   - `valtric`: 256x224 (`ROT270`, 54 Hz), scrolling BG with mosaic effect, sprites with
//!     Jaleco blending, 8x8 text layer, BG intensity & greyscale.
//!   - `butasan`: 256x240 (`ROT0`, 54 Hz), paged BG0/TX RAM, BG1 layer, multi-size sprites
//!     (16x16, 32x16, 32x32, 64x64) with Jaleco blending, 8x8 text layer.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::DOUBLE;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

use super::common::{
    DecodedGfx, GfxLayout, Ym2203Runner, blit_tile_blend, frame_audio_samples, jaleco_blend,
    pal4bit, read_pad_with_stick, scale_cycles,
};

/// Driver identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "argus";

const CPU_CLOCK_HZ: u64 = 5_000_000;
const YM2203_CLOCK_HZ: u64 = 6_000_000 / 4; // 1_500_000 Hz
const REFRESH_HZ: f64 = 54.0;
const TOTAL_SCANLINES: u32 = 512;
const SLICES_PER_FRAME: u32 = 64; // 8 scanlines per slice (hits 8, 16, 240, 248 exactly)
const BASE_FRAME_CYCLES: u64 = 92_593; // 5_000_000 / 54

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ArgusVariant {
    Argus,
    Valtric,
    Butasan,
}

impl ArgusVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "valtric" => Self::Valtric,
            "butasan" | "butasanj" => Self::Butasan,
            _ => Self::Argus,
        }
    }

    const fn has_ym2(self) -> bool {
        !matches!(self, Self::Argus)
    }

    const fn vis_y_offset(self) -> i32 {
        match self {
            Self::Butasan => 8,
            Self::Argus | Self::Valtric => 16,
        }
    }

    const fn vis_height(self) -> u32 {
        match self {
            Self::Butasan => 240,
            Self::Argus | Self::Valtric => 224,
        }
    }

    const fn vblank_in_line(self) -> u32 {
        match self {
            Self::Butasan => 8,
            Self::Argus | Self::Valtric => 16,
        }
    }

    const fn vblank_out_line(self) -> u32 {
        match self {
            Self::Butasan => 248,
            Self::Argus | Self::Valtric => 240,
        }
    }
}

/// Argus / Valtric / Butasan arcade board state.
pub struct ArgusDriver {
    desc: &'static RomSetDesc,
    variant: ArgusVariant,

    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    vrom1: Vec<u8>,
    vrom2: Vec<u8>,

    spr_gfx: DecodedGfx,
    bg0_gfx: DecodedGfx,
    bg1_gfx: Option<DecodedGfx>,
    tx_gfx: DecodedGfx,

    main_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,

    main_bank: u8,
    main_irq_pending: bool,
    main_irq_vector: u8,

    bg_scrollx: [[u8; 2]; 2],
    bg_scrolly: [[u8; 2]; 2],
    bg_status: u8,
    flipscreen: bool,
    palette_intensity: u16,

    // Valtric specific
    valtric_mosaic: u8,
    valtric_unknown: u8,
    mosaic: i32,
    mosaic_buf: Vec<u8>,

    // Butasan specific
    butasan_page_latch: u8,
    butasan_bg1_status: u8,
    butasan_unknown: u8,
    butasan_bg1ram: [u8; 0x400],
    butasan_pagedram: [[u8; 0x1000]; 2],

    // Shared / Argus / Valtric RAMs
    paletteram: [u8; 0xC00],
    txram: [u8; 0x800],
    bg1ram: [u8; 0x800],
    work_ram: [u8; 0x2000], // $E000..=$FFFF (includes spriteram)
    audio_ram: [u8; 0x800],

    // Derived palette caches (rebuilt from paletteram on state load)
    palette_rgb: [[u8; 4]; 896],
    palette_alpha: [u8; 896],

    soundlatch: u8,
    ym1: Ym2203Runner,
    ym2: Ym2203Runner,
    mixer: AudioMixer,
    fb: Framebuffer,

    config: DriverConfig,
    audio_frac: u64,
}

/// Constructs an [`ArgusDriver`] from a loaded ROM set and configuration.
///
/// # Errors
/// Returns an error if any required ROM region is missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let variant = ArgusVariant::from_shortname(rom_set.desc.shortname);
    let (fm, ssg) = if variant == ArgusVariant::Butasan { (1.0, 0.30) } else { (0.50, 0.15) };
    let main_rom = rom_set.require_region("maincpu")?.to_vec();
    let audio_rom = rom_set.require_region("audiocpu")?.to_vec();

    let (vrom1, vrom2) = if variant == ArgusVariant::Argus {
        (rom_set.require_region("vrom1")?.to_vec(), rom_set.require_region("vrom2")?.to_vec())
    } else {
        (Vec::new(), Vec::new())
    };

    let spr_gfx =
        DecodedGfx::decode(rom_set.require_region("gfx1")?, &GFX_16X16_4BPP_COL_2X2_PACKED_MSB);
    let bg0_gfx =
        DecodedGfx::decode(rom_set.require_region("gfx2")?, &GFX_16X16_4BPP_COL_2X2_PACKED_MSB);

    let (bg1_gfx, tx_gfx) = match variant {
        ArgusVariant::Argus | ArgusVariant::Butasan => (
            Some(DecodedGfx::decode(
                rom_set.require_region("gfx3")?,
                &GFX_16X16_4BPP_COL_2X2_PACKED_MSB,
            )),
            DecodedGfx::decode(rom_set.require_region("gfx4")?, &GFX_8X8_4BPP_PACKED_MSB),
        ),
        ArgusVariant::Valtric => {
            (None, DecodedGfx::decode(rom_set.require_region("gfx3")?, &GFX_8X8_4BPP_PACKED_MSB))
        }
    };

    let vis_h = variant.vis_height();
    let mut driver = ArgusDriver {
        desc: rom_set.desc,
        variant,
        main_rom,
        audio_rom,
        vrom1,
        vrom2,
        spr_gfx,
        bg0_gfx,
        bg1_gfx,
        tx_gfx,
        main_cpu: crate::z80::power_on(),
        audio_cpu: crate::z80::power_on(),
        main_bank: 0,
        main_irq_pending: false,
        main_irq_vector: 0xCF,
        bg_scrollx: [[0; 2]; 2],
        bg_scrolly: [[0; 2]; 2],
        bg_status: 0x01,
        flipscreen: false,
        palette_intensity: 0,
        valtric_mosaic: 0x0F,
        valtric_unknown: 0,
        mosaic: 0,
        mosaic_buf: vec![0; (256 * vis_h as usize) * 4],
        butasan_page_latch: 0,
        butasan_bg1_status: 0x01,
        butasan_unknown: 0,
        butasan_bg1ram: [0; 0x400],
        butasan_pagedram: [[0; 0x1000]; 2],
        paletteram: [0; 0xC00],
        txram: [0; 0x800],
        bg1ram: [0; 0x800],
        work_ram: [0; 0x2000],
        audio_ram: [0; 0x800],
        palette_rgb: [[0, 0, 0, 0xFF]; 896],
        palette_alpha: [0; 896],
        soundlatch: 0,
        ym1: Ym2203Runner::new(YM2203_CLOCK_HZ, fm, ssg),
        ym2: Ym2203Runner::new(YM2203_CLOCK_HZ, fm, ssg),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        fb: Framebuffer::new(256, vis_h),
        config: *config,
        audio_frac: 0,
    };
    driver.reset();
    Ok(Box::new(driver))
}

impl ArgusDriver {
    #[inline]
    fn change_palette(&mut self, color: usize, lo_offs: usize, hi_offs: usize) {
        if color >= self.palette_rgb.len() {
            return;
        }
        let lo = self.paletteram[lo_offs];
        let hi = self.paletteram[hi_offs];
        self.palette_rgb[color] = [pal4bit(lo >> 4), pal4bit(lo), pal4bit(hi >> 4), 0xFF];
        self.palette_alpha[color] = hi & 0x0F;
    }

    #[inline]
    fn change_bg_palette(&mut self, color: usize, lo_offs: usize, hi_offs: usize) {
        if color >= self.palette_rgb.len() {
            return;
        }
        let ir = pal4bit((self.palette_intensity >> 12) as u8);
        let ig = pal4bit((self.palette_intensity >> 8) as u8);
        let ib = pal4bit((self.palette_intensity >> 4) as u8);
        let ix = (self.palette_intensity & 0x0F) as u8;
        let irgb = [ir, ig, ib, 0xFF];

        let lo = self.paletteram[lo_offs];
        let hi = self.paletteram[hi_offs];
        let r = pal4bit(lo >> 4);
        let g = pal4bit(lo);
        let b = pal4bit(hi >> 4);

        let rgb = if (self.bg_status & 2) != 0 {
            let val = ((u16::from(r) + u16::from(g) + u16::from(b)) / 3) as u8;
            [val, val, val, 0xFF]
        } else {
            [r, g, b, 0xFF]
        };

        // 3-argument jaleco_blend_device::func always applies add/sub regardless of bit 3.
        self.palette_rgb[color] = jaleco_blend(rgb, irgb, ix | 0x08);
        self.palette_alpha[color] = 0;
    }

    fn refresh_bg_palettes(&mut self) {
        match self.variant {
            ArgusVariant::Argus => {
                for offs in 0x400..0x500 {
                    self.change_bg_palette((offs & 0xFF) + 0x080, offs, offs + 0x400);
                }
            }
            ArgusVariant::Valtric => {
                for offs in (0x400..0x600).step_by(2) {
                    self.change_bg_palette(((offs & 0x1FF) >> 1) + 0x100, offs, offs + 1);
                }
            }
            ArgusVariant::Butasan => {}
        }
    }

    fn rebuild_all_palettes(&mut self) {
        match self.variant {
            ArgusVariant::Argus => {
                self.palette_intensity =
                    u16::from(self.paletteram[0x0FF]) | (u16::from(self.paletteram[0x07F]) << 8);
                for offs in 0..0x80 {
                    self.change_palette(offs, offs, offs + 0x80);
                }
                for offs in 0x400..0x500 {
                    self.change_bg_palette((offs & 0xFF) + 0x080, offs, offs + 0x400);
                }
                for offs in 0x500..0x600 {
                    self.change_palette((offs & 0xFF) + 0x180, offs, offs + 0x400);
                }
                for offs in 0x700..0x800 {
                    self.change_palette((offs & 0xFF) + 0x280, offs, offs + 0x400);
                }
            }
            ArgusVariant::Valtric => {
                self.palette_intensity =
                    u16::from(self.paletteram[0x1FF]) | (u16::from(self.paletteram[0x1FE]) << 8);
                for offs in (0..0x200).step_by(2) {
                    self.change_palette(offs >> 1, offs, offs + 1);
                }
                for offs in (0x400..0x600).step_by(2) {
                    self.change_bg_palette(((offs & 0x1FF) >> 1) + 0x100, offs, offs + 1);
                }
                for offs in (0x600..0x800).step_by(2) {
                    self.change_palette(((offs & 0x1FF) >> 1) + 0x200, offs, offs + 1);
                }
            }
            ArgusVariant::Butasan => {
                for offs in (0..0x800).step_by(2) {
                    self.write_butasan_palette(offs);
                }
            }
        }
    }

    fn write_butasan_palette(&mut self, offset: usize) {
        let lo_offs = offset & !1;
        let hi_offs = offset | 1;
        if offset <= 0x1FF {
            self.change_palette((offset >> 1) + 0x100, lo_offs, hi_offs);
        } else if offset <= 0x23F {
            self.change_palette(((offset & 0x3F) >> 1) + 0x0C0, lo_offs, hi_offs);
        } else if (0x240..=0x25F).contains(&offset) {
            self.change_palette(((offset & 0x1F) >> 1) + 0x0E0, lo_offs, hi_offs);
        } else if (0x400..=0x47F).contains(&offset) {
            self.change_palette((offset & 0x7F) >> 1, lo_offs, hi_offs);
        } else if (0x480..=0x4FF).contains(&offset) {
            let offs = (offset & 0x70) | ((offset & 0x0F) >> 1);
            self.change_palette(offs + 0x040, lo_offs, hi_offs);
            self.change_palette(offs + 0x048, lo_offs, hi_offs);
        } else if (0x500..=0x51F).contains(&offset) {
            self.change_palette(((offset & 0x1F) >> 1) + 0x0F0, lo_offs, hi_offs);
        } else if (0x600..=0x7FF).contains(&offset) {
            self.change_palette(((offset & 0x1FF) >> 1) + 0x200, lo_offs, hi_offs);
        }
    }

    fn write_paletteram(&mut self, offset: usize, data: u8) {
        self.paletteram[offset] = data;
        match self.variant {
            ArgusVariant::Argus => {
                if offset <= 0x0FF {
                    let off = offset & 0x07F;
                    self.change_palette(off, off, off + 0x080);
                    if off == 0x07F {
                        self.palette_intensity = u16::from(self.paletteram[0x0FF])
                            | (u16::from(self.paletteram[0x07F]) << 8);
                        self.refresh_bg_palettes();
                    }
                } else if (0x400..=0x4FF).contains(&offset) || (0x800..=0x8FF).contains(&offset) {
                    let offs = offset & 0xFF;
                    self.change_bg_palette(offs + 0x080, offs | 0x400, offs | 0x800);
                } else if (0x500..=0x5FF).contains(&offset) || (0x900..=0x9FF).contains(&offset) {
                    let offs = offset & 0xFF;
                    self.change_palette(offs + 0x180, offs | 0x500, offs | 0x900);
                } else if (0x700..=0x7FF).contains(&offset) || (0xB00..=0xBFF).contains(&offset) {
                    let offs = offset & 0xFF;
                    self.change_palette(offs + 0x280, offs | 0x700, offs | 0xB00);
                }
            }
            ArgusVariant::Valtric => {
                if offset <= 0x1FF {
                    self.change_palette(offset >> 1, offset & !1, offset | 1);
                    if offset == 0x1FE || offset == 0x1FF {
                        self.palette_intensity = u16::from(self.paletteram[0x1FF])
                            | (u16::from(self.paletteram[0x1FE]) << 8);
                        self.refresh_bg_palettes();
                    }
                } else if (0x400..=0x5FF).contains(&offset) {
                    self.change_bg_palette(
                        ((offset & 0x1FF) >> 1) + 0x100,
                        offset & !1,
                        offset | 1,
                    );
                } else if (0x600..=0x7FF).contains(&offset) {
                    self.change_palette(((offset & 0x1FF) >> 1) + 0x200, offset & !1, offset | 1);
                }
            }
            ArgusVariant::Butasan => {
                self.write_butasan_palette(offset);
            }
        }
    }

    fn write_bg_status(&mut self, data: u8) {
        let prev = self.bg_status;
        self.bg_status = data;
        if matches!(self.variant, ArgusVariant::Argus | ArgusVariant::Valtric)
            && ((prev ^ data) & 2) != 0
        {
            self.refresh_bg_palettes();
        }
    }

    fn read_system(&self, input: &FrameInput) -> u8 {
        let p1 = read_pad_with_stick(input, 0);
        let p2 = read_pad_with_stick(input, 1);
        let mut v = 0xFFu8;
        if (p1 & ArcadePad::START) != 0 {
            v &= !0x01;
        }
        if (p2 & ArcadePad::START) != 0 {
            v &= !0x02;
        }
        match self.variant {
            ArgusVariant::Argus => {
                if (p2 & ArcadePad::COIN) != 0 {
                    v &= !0x40;
                }
                if (p1 & ArcadePad::COIN) != 0 {
                    v &= !0x80;
                }
            }
            ArgusVariant::Valtric | ArgusVariant::Butasan => {
                if input.service_active
                    || (p1 & (ArcadePad::SERVICE | ArcadePad::TEST)) != 0
                    || (p2 & (ArcadePad::SERVICE | ArcadePad::TEST)) != 0
                {
                    v &= !0x20;
                }
                if (p1 & ArcadePad::COIN) != 0 {
                    v &= !0x40;
                }
                if (p2 & ArcadePad::COIN) != 0 {
                    v &= !0x80;
                }
            }
        }
        v
    }

    fn read_player(&self, input: &FrameInput, player: usize) -> u8 {
        let pad = read_pad_with_stick(input, player);
        let mut v = 0xFFu8;
        if (pad & ArcadePad::RIGHT) != 0 {
            v &= !0x01;
        }
        if (pad & ArcadePad::LEFT) != 0 {
            v &= !0x02;
        }
        if (pad & ArcadePad::DOWN) != 0 {
            v &= !0x04;
        }
        if (pad & ArcadePad::UP) != 0 {
            v &= !0x08;
        }
        if (pad & ArcadePad::BTN1) != 0 {
            v &= !0x10;
        }
        if (pad & ArcadePad::BTN2) != 0 {
            v &= !0x20;
        }
        v
    }

    fn read_dsw1(&self, input: &FrameInput) -> u8 {
        if input.dip_a != 0 {
            return input.dip_a;
        }
        if self.config.dip_a != 0 {
            return self.config.dip_a;
        }
        match self.variant {
            ArgusVariant::Argus => {
                // Default: Flip Off (0x01), Normal (0x06), FreePlay Off (0x08),
                // Upright (0x00), Demo Sounds On (0x00), Lives 3 (0xC0) -> 0xCF
                let mut v = 0xCFu8;
                if self.config.free_play {
                    v &= !0x08;
                }
                let diff = match self.config.difficulty {
                    Difficulty::Easiest | Difficulty::Easy => 0x04,
                    Difficulty::Default | Difficulty::Normal => 0x06,
                    Difficulty::Hard => 0x02,
                    Difficulty::Hardest => 0x00,
                };
                v = (v & !0x06) | diff;
                v
            }
            ArgusVariant::Valtric => {
                let mut v = 0xCFu8;
                if self.config.free_play {
                    v &= !0x08;
                }
                let diff = match self.config.difficulty {
                    Difficulty::Default
                    | Difficulty::Easiest
                    | Difficulty::Easy
                    | Difficulty::Normal => 0x06,
                    Difficulty::Hard => 0x04,
                    Difficulty::Hardest => 0x00,
                };
                v = (v & !0x06) | diff;
                v
            }
            ArgusVariant::Butasan => {
                // Default: FreePlay Off (0x01), Cheat Off (0x02), Lives 3 (0x0C),
                // Difficulty Normal (0x30), Unused (0xC0) -> 0xFF
                let mut v = 0xFFu8;
                if self.config.free_play {
                    v &= !0x01;
                }
                let diff = match self.config.difficulty {
                    Difficulty::Default
                    | Difficulty::Easiest
                    | Difficulty::Easy
                    | Difficulty::Normal => 0x30,
                    Difficulty::Hard => 0x20,
                    Difficulty::Hardest => 0x00,
                };
                v = (v & !0x30) | diff;
                v
            }
        }
    }

    fn read_dsw2(&self, input: &FrameInput) -> u8 {
        if input.dip_b != 0 {
            return input.dip_b;
        }
        if self.config.dip_b != 0 {
            return self.config.dip_b;
        }
        0xFF
    }

    #[inline]
    fn bg_scroll_x(&self, layer: usize) -> i32 {
        i32::from(self.bg_scrollx[layer][0]) | (i32::from(self.bg_scrollx[layer][1]) << 8)
    }

    #[inline]
    fn bg_scroll_y(&self, layer: usize) -> i32 {
        i32::from(self.bg_scrolly[layer][0]) | (i32::from(self.bg_scrolly[layer][1]) << 8)
    }

    fn render_frame(&mut self) {
        match self.variant {
            ArgusVariant::Argus => self.render_argus(),
            ArgusVariant::Valtric => self.render_valtric(),
            ArgusVariant::Butasan => self.render_butasan(),
        }
    }

    fn render_argus(&mut self) {
        let vis_y = self.variant.vis_y_offset();
        let vis_h = self.variant.vis_height() as usize;
        let flip = self.flipscreen;

        // 1. BG0 (VROM-driven 4096x32 16x16 tiles, opaque, palette base 0x080)
        let scrollx0 = self.bg_scroll_x(0);
        let scrolly0 = self.bg_scroll_y(0);
        let rgba = self.fb.rgba_mut();
        for sy in 0..vis_h {
            let screen_y = sy as i32 + vis_y;
            let eff_y = if flip { 255 - screen_y } else { screen_y };
            let wy = (eff_y + scrolly0) & 0x1FF;
            let tile_row = (wy >> 4) as usize;
            let py_in_tile = (wy & 15) as usize;
            let row_off = sy * 256 * 4;
            for sx in 0..256usize {
                let eff_x = if flip { 255 - sx as i32 } else { sx as i32 };
                let wx = (eff_x + scrollx0) & 0xFFFF;
                let tile_col = (wx >> 4) as usize;
                let px_in_tile = (wx & 15) as usize;

                let tile_index = ((tile_col * 32) + tile_row) & 0x1FFFF;
                let ti2 = tile_index << 1;
                let vrom_off = ti2 >> 3;
                let v1_lo = usize::from(*self.vrom1.get(vrom_off & !1).unwrap_or(&0));
                let v1_hi = usize::from(*self.vrom1.get(vrom_off | 1).unwrap_or(&0));
                let v2_idx = (v1_lo << 4) | ((v1_hi & 0x07) << 12) | (ti2 & 0x0F);
                let lo = *self.vrom2.get(v2_idx & 0x7FFF).unwrap_or(&0);
                let hi = *self.vrom2.get((v2_idx | 1) & 0x7FFF).unwrap_or(&0);

                let code = ((usize::from(hi & 0xC0)) << 2) | usize::from(lo);
                let color = usize::from(hi & 0x0F);
                let tx = if (hi & 0x10) != 0 { 15 - px_in_tile } else { px_in_tile };
                let ty = if (hi & 0x20) != 0 { 15 - py_in_tile } else { py_in_tile };
                let pen = self.bg0_gfx.pixel(code, tx, ty);
                let col = self.palette_rgb[0x080 + color * 16 + usize::from(pen)];
                let dst = row_off + sx * 4;
                rgba[dst..dst + 4].copy_from_slice(&col);
            }
        }

        // 2. Sprites behind BG1 (priority == 0 draws sprites with pri == 1)
        self.draw_argus_sprites(0);

        // 3. BG1 (32x32 16x16 tiles, TILEMAP_SCAN_COLS, transparent pen 15, palette base 0x180)
        if (self.bg_status & 1) != 0
            && let Some(ref bg1_gfx) = self.bg1_gfx
        {
            let scrollx1 = self.bg_scroll_x(1) & 0x1FF;
            let scrolly1 = self.bg_scroll_y(1) & 0x1FF;
            let rgba = self.fb.rgba_mut();
            for sy in 0..vis_h {
                let screen_y = sy as i32 + vis_y;
                let eff_y = if flip { 255 - screen_y } else { screen_y };
                let wy = (eff_y + scrolly1) & 0x1FF;
                let tile_row = (wy >> 4) as usize;
                let py_in_tile = (wy & 15) as usize;
                let row_off = sy * 256 * 4;
                for sx in 0..256usize {
                    let eff_x = if flip { 255 - sx as i32 } else { sx as i32 };
                    let wx = (eff_x + scrollx1) & 0x1FF;
                    let tile_col = (wx >> 4) as usize;
                    let px_in_tile = (wx & 15) as usize;

                    let ti = (tile_col * 32 + tile_row) << 1;
                    let lo = self.bg1ram[ti];
                    let hi = self.bg1ram[ti + 1];
                    let code = usize::from(lo);
                    let color = usize::from(hi & 0x0F);
                    let tx = if (hi & 0x10) != 0 { 15 - px_in_tile } else { px_in_tile };
                    let ty = if (hi & 0x20) != 0 { 15 - py_in_tile } else { py_in_tile };
                    let pen = bg1_gfx.pixel(code, tx, ty);
                    if pen != 15 {
                        let col = self.palette_rgb[0x180 + color * 16 + usize::from(pen)];
                        let dst = row_off + sx * 4;
                        rgba[dst..dst + 4].copy_from_slice(&col);
                    }
                }
            }
        }

        // 4. Sprites in front of BG1 (priority == 1 draws sprites with pri == 0)
        self.draw_argus_sprites(1);

        // 5. Text layer (32x32 8x8 tiles, TILEMAP_SCAN_COLS, transparent pen 15, palette base 0x280)
        self.draw_common_tx(0x280);
    }

    fn draw_argus_sprites(&mut self, priority: u8) {
        let vis_y = self.variant.vis_y_offset();
        let flip = self.flipscreen;
        for offs in (0..0x600).step_by(16) {
            let base = 0x1200 + offs; // $F200..=$F7FF inside work_ram
            let b11 = self.work_ram[base + 11];
            let b15 = self.work_ram[base + 15];
            if b15 == 0 && b11 == 0xF0 {
                continue;
            }
            let b12 = self.work_ram[base + 12];
            let b13 = self.work_ram[base + 13];
            let b14 = self.work_ram[base + 14];

            let pri = (b15 & 0x08) >> 3;
            if priority == pri {
                continue;
            }

            let mut sx = i32::from(b12);
            if (b13 & 0x01) != 0 {
                sx -= 256;
            }
            let mut sy = i32::from(b11);
            if (b13 & 0x02) == 0 {
                sy -= 256;
            }
            let tile = usize::from(b14) | ((usize::from(b13 & 0xC0)) << 2);
            let mut flipx = (b13 & 0x10) != 0;
            let mut flipy = (b13 & 0x20) != 0;
            let color = usize::from(b15 & 0x07);

            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            let pal_base = color * 16;
            let pal_rgb = &self.palette_rgb;
            let pal_alpha = &self.palette_alpha;
            blit_tile_blend(
                &mut self.fb,
                &self.spr_gfx,
                tile,
                sx,
                sy - vis_y,
                flipx,
                flipy,
                Some(15),
                |px| {
                    let idx = pal_base + usize::from(px);
                    (pal_rgb[idx], pal_alpha[idx])
                },
            );
        }
    }

    fn render_valtric(&mut self) {
        let vis_y = self.variant.vis_y_offset();
        let vis_h = self.variant.vis_height() as usize;
        let flip = self.flipscreen;

        if (self.bg_status & 1) != 0 {
            if self.valtric_mosaic != 0x80 {
                let mut m = 0x0F - i32::from(self.valtric_mosaic & 0x0F);
                if m != 0 {
                    m += 1;
                }
                if (self.valtric_mosaic & 0x80) != 0 {
                    m = -m;
                }
                self.mosaic = m;
            }

            let scrollx = self.bg_scroll_x(1) & 0x1FF;
            let scrolly = self.bg_scroll_y(1) & 0x1FF;
            let use_mosaic = self.mosaic != 0;
            let dst_slice: &mut [u8] =
                if use_mosaic { &mut self.mosaic_buf } else { self.fb.rgba_mut() };

            for sy in 0..vis_h {
                let screen_y = sy as i32 + vis_y;
                let eff_y = if flip { 255 - screen_y } else { screen_y };
                let wy = (eff_y + scrolly) & 0x1FF;
                let tile_row = (wy >> 4) as usize;
                let py_in_tile = (wy & 15) as usize;
                let row_off = sy * 256 * 4;
                for sx in 0..256usize {
                    let eff_x = if flip { 255 - sx as i32 } else { sx as i32 };
                    let wx = (eff_x + scrollx) & 0x1FF;
                    let tile_col = (wx >> 4) as usize;
                    let px_in_tile = (wx & 15) as usize;

                    let ti = (tile_col * 32 + tile_row) << 1;
                    let lo = self.bg1ram[ti];
                    let hi = self.bg1ram[ti + 1];
                    let code = ((usize::from(hi & 0xC0)) << 2)
                        | ((usize::from(hi & 0x20)) << 5)
                        | usize::from(lo);
                    let color = usize::from(hi & 0x0F);
                    let pen = self.bg0_gfx.pixel(code, px_in_tile, py_in_tile);
                    let col = self.palette_rgb[0x100 + color * 16 + usize::from(pen)];
                    let dst = row_off + sx * 4;
                    dst_slice[dst..dst + 4].copy_from_slice(&col);
                }
            }

            if use_mosaic {
                let step = self.mosaic.unsigned_abs() as i32;
                let neg = self.mosaic < 0;
                let fb_rgba = self.fb.rgba_mut();
                let mut by = 0i32;
                while by < 256 {
                    let mut bx = 0i32;
                    while bx < 256 {
                        let sample_y = if neg { by + step - 1 } else { by };
                        let sample_x = if neg { bx + step - 1 } else { bx };
                        let sy_clamped = (sample_y - vis_y).clamp(0, vis_h as i32 - 1) as usize;
                        let sx_clamped = sample_x.clamp(0, 255) as usize;
                        let src_off = (sy_clamped * 256 + sx_clamped) * 4;
                        let c = [
                            self.mosaic_buf[src_off],
                            self.mosaic_buf[src_off + 1],
                            self.mosaic_buf[src_off + 2],
                            0xFF,
                        ];
                        for yy in 0..step {
                            let py = by + yy - vis_y;
                            if py < 0 || py >= vis_h as i32 {
                                continue;
                            }
                            let row_off = (py as usize) * 256 * 4;
                            for xx in 0..step {
                                let px = bx + xx;
                                if px < 256 {
                                    let dst = row_off + (px as usize) * 4;
                                    fb_rgba[dst..dst + 4].copy_from_slice(&c);
                                }
                            }
                        }
                        bx += step;
                    }
                    by += step;
                }
            }
        } else {
            self.fb.clear([0, 0, 0, 0xFF]);
        }

        // Sprites
        for offs in (0..0x600).step_by(16) {
            let base = 0x1200 + offs;
            let b11 = self.work_ram[base + 11];
            let b15 = self.work_ram[base + 15];
            if b15 == 0 && b11 == 0xF0 {
                continue;
            }
            let b12 = self.work_ram[base + 12];
            let b13 = self.work_ram[base + 13];
            let b14 = self.work_ram[base + 14];

            let mut sx = i32::from(b12);
            if (b13 & 0x01) != 0 {
                sx -= 256;
            }
            let mut sy = i32::from(b11);
            if (b13 & 0x02) == 0 {
                sy -= 256;
            }
            let tile = usize::from(b14) | ((usize::from(b13 & 0xC0)) << 2);
            let mut flipx = (b13 & 0x10) != 0;
            let mut flipy = (b13 & 0x20) != 0;
            let color = usize::from(b15 & 0x0F);

            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            let pal_base = color * 16;
            let pal_rgb = &self.palette_rgb;
            let pal_alpha = &self.palette_alpha;
            blit_tile_blend(
                &mut self.fb,
                &self.spr_gfx,
                tile,
                sx,
                sy - vis_y,
                flipx,
                flipy,
                Some(15),
                |px| {
                    let idx = pal_base + usize::from(px);
                    (pal_rgb[idx], pal_alpha[idx])
                },
            );
        }

        // Text layer (palette base 0x200)
        self.draw_common_tx(0x200);
    }

    fn draw_common_tx(&mut self, pal_base_offset: usize) {
        let vis_y = self.variant.vis_y_offset();
        let vis_h = self.variant.vis_height() as usize;
        let flip = self.flipscreen;
        let rgba = self.fb.rgba_mut();

        for sy in 0..vis_h {
            let screen_y = sy as i32 + vis_y;
            let eff_y = if flip { 255 - screen_y } else { screen_y };
            let tile_row = ((eff_y >> 3) & 31) as usize;
            let py_in_tile = (eff_y & 7) as usize;
            let row_off = sy * 256 * 4;
            for sx in 0..256usize {
                let eff_x = if flip { 255 - sx as i32 } else { sx as i32 };
                let tile_col = ((eff_x >> 3) & 31) as usize;
                let px_in_tile = (eff_x & 7) as usize;

                let ti = (tile_col * 32 + tile_row) << 1;
                let lo = self.txram[ti];
                let hi = self.txram[ti + 1];
                let code = ((usize::from(hi & 0xC0)) << 2) | usize::from(lo);
                let color = usize::from(hi & 0x0F);
                let tx = if (hi & 0x10) != 0 { 7 - px_in_tile } else { px_in_tile };
                let ty = if (hi & 0x20) != 0 { 7 - py_in_tile } else { py_in_tile };
                let pen = self.tx_gfx.pixel(code, tx, ty);
                if pen != 15 {
                    let col = self.palette_rgb[pal_base_offset + color * 16 + usize::from(pen)];
                    let dst = row_off + sx * 4;
                    rgba[dst..dst + 4].copy_from_slice(&col);
                }
            }
        }
    }

    #[inline]
    const fn butasan_bg_scan(col: usize, row: usize) -> usize {
        (col & 0x0F) | ((row ^ 0x0F) << 4) | ((col & 0x10) << 5)
    }

    #[inline]
    const fn butasan_tx_scan(col: usize, row: usize) -> usize {
        (col & 0x1F) | ((row ^ 0x1F) << 5)
    }

    fn render_butasan(&mut self) {
        let vis_y = self.variant.vis_y_offset();
        let vis_h = self.variant.vis_height() as usize;
        let flip = self.flipscreen;

        // 1. BG0 (pagedram[0][0..0x800], bg_scan, palette base 0x100)
        if (self.bg_status & 1) != 0 {
            let scrollx0 = self.bg_scroll_x(0);
            let scrolly0 = self.bg_scroll_y(0);
            let rgba = self.fb.rgba_mut();
            for sy in 0..vis_h {
                let screen_y = sy as i32 + vis_y;
                let eff_y = if flip { 255 - screen_y } else { screen_y };
                let wy = (eff_y + scrolly0) & 0x1FF;
                let tile_row = (wy >> 4) as usize;
                let py_in_tile = (wy & 15) as usize;
                let row_off = sy * 256 * 4;
                for sx in 0..256usize {
                    let eff_x = if flip { 255 - sx as i32 } else { sx as i32 };
                    let wx = (eff_x + scrollx0) & 0x1FF;
                    let tile_col = (wx >> 4) as usize;
                    let px_in_tile = (wx & 15) as usize;

                    let ti = Self::butasan_bg_scan(tile_col, tile_row) << 1;
                    let lo = self.butasan_pagedram[0][ti];
                    let hi = self.butasan_pagedram[0][ti + 1];
                    let code = ((usize::from(hi & 0xC0)) << 2) | usize::from(lo);
                    let color = usize::from(hi & 0x0F);
                    let tx = if (hi & 0x10) != 0 { 15 - px_in_tile } else { px_in_tile };
                    let ty = if (hi & 0x20) != 0 { 15 - py_in_tile } else { py_in_tile };
                    let pen = self.bg0_gfx.pixel(code, tx, ty);
                    let col = self.palette_rgb[0x100 + color * 16 + usize::from(pen)];
                    let dst = row_off + sx * 4;
                    rgba[dst..dst + 4].copy_from_slice(&col);
                }
            }
        } else {
            self.fb.clear([0, 0, 0, 0xFF]);
        }

        // 2. BG1 (butasan_bg1ram[0..0x400], bg_scan, transparent pen 15, palette base 0x0C0)
        if (self.butasan_bg1_status & 1) != 0
            && let Some(ref bg1_gfx) = self.bg1_gfx
        {
            let scrollx1 = self.bg_scroll_x(1) & 0x1FF;
            let scrolly1 = self.bg_scroll_y(1) & 0x1FF;
            let bank_bit = usize::from(self.butasan_bg1_status & 2) << 7;
            let rgba = self.fb.rgba_mut();
            for sy in 0..vis_h {
                let screen_y = sy as i32 + vis_y;
                let eff_y = if flip { 255 - screen_y } else { screen_y };
                let wy = (eff_y + scrolly1) & 0x1FF;
                let tile_row = (wy >> 4) as usize;
                let py_in_tile = (wy & 15) as usize;
                let row_off = sy * 256 * 4;
                for sx in 0..256usize {
                    let eff_x = if flip { 255 - sx as i32 } else { sx as i32 };
                    let wx = (eff_x + scrollx1) & 0x1FF;
                    let tile_col = (wx >> 4) as usize;
                    let px_in_tile = (wx & 15) as usize;

                    let ti = Self::butasan_bg_scan(tile_col, tile_row);
                    let tile = usize::from(self.butasan_bg1ram[ti]) | bank_bit;
                    let color = (tile & 0x80) >> 7;
                    let pen = bg1_gfx.pixel(tile, px_in_tile, py_in_tile);
                    if pen != 15 {
                        let col = self.palette_rgb[0x0C0 + color * 16 + usize::from(pen)];
                        let dst = row_off + sx * 4;
                        rgba[dst..dst + 4].copy_from_slice(&col);
                    }
                }
            }
        }

        // 3. Sprites ($F000..=$F67F inside work_ram at 0x1000..0x1680, transparent pen 7)
        for offs in (0..0x680).step_by(16) {
            let base = 0x1000 + offs;
            let b8 = self.work_ram[base + 8];
            let b9 = self.work_ram[base + 9];
            let b10 = self.work_ram[base + 10];
            let b11 = self.work_ram[base + 11];
            let b12 = self.work_ram[base + 12];
            let b13 = self.work_ram[base + 13];
            let b14 = self.work_ram[base + 14];
            let b15 = self.work_ram[base + 15];

            let tile = usize::from(b14) | ((usize::from(b15 & 0x0F)) << 8);
            let mut flipx = (b8 & 0x01) != 0;
            let mut flipy = (b8 & 0x04) != 0;
            let color = usize::from(b9 & 0x0F);

            let mut sx = i32::from(b10);
            let mut sy = i32::from(b12);
            if (b11 & 0x01) != 0 {
                sx -= 256;
            }
            if (b13 & 0x01) != 0 {
                sy -= 256;
            }
            sy = 240 - sy;

            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            let pal_base = color * 16;
            let pal_rgb = &self.palette_rgb;
            let pal_alpha = &self.palette_alpha;

            if (0x100..=0x2FF).contains(&offs) || (0x400..=0x57F).contains(&offs) {
                blit_tile_blend(
                    &mut self.fb,
                    &self.spr_gfx,
                    tile,
                    sx,
                    sy - vis_y,
                    flipx,
                    flipy,
                    Some(7),
                    |px| {
                        let idx = pal_base + usize::from(px);
                        (pal_rgb[idx], pal_alpha[idx])
                    },
                );
            } else if (0x000..=0x0FF).contains(&offs) || (0x300..=0x3FF).contains(&offs) {
                for i in 0..2 {
                    let td = if flipx { 1 - i } else { i };
                    blit_tile_blend(
                        &mut self.fb,
                        &self.spr_gfx,
                        tile + td,
                        sx + (i as i32) * 16,
                        sy - vis_y,
                        flipx,
                        flipy,
                        Some(7),
                        |px| {
                            let idx = pal_base + usize::from(px);
                            (pal_rgb[idx], pal_alpha[idx])
                        },
                    );
                }
            } else if (0x580..=0x61F).contains(&offs) {
                for i in 0..2 {
                    for j in 0..2 {
                        let row_idx = if flipy { 1 - i } else { i };
                        let col_idx = if flipx { 1 - j } else { j };
                        let td = row_idx * 2 + col_idx;
                        blit_tile_blend(
                            &mut self.fb,
                            &self.spr_gfx,
                            tile + td,
                            sx + (j as i32) * 16,
                            sy - (i as i32) * 16 - vis_y,
                            flipx,
                            flipy,
                            Some(7),
                            |px| {
                                let idx = pal_base + usize::from(px);
                                (pal_rgb[idx], pal_alpha[idx])
                            },
                        );
                    }
                }
            } else if (0x620..=0x67F).contains(&offs) {
                for i in 0..4 {
                    for j in 0..4 {
                        let row_idx = if flipy { 3 - i } else { i };
                        let col_idx = if flipx { 3 - j } else { j };
                        let td = row_idx * 4 + col_idx;
                        blit_tile_blend(
                            &mut self.fb,
                            &self.spr_gfx,
                            tile + td,
                            sx + (j as i32) * 16,
                            sy - (i as i32) * 16 - vis_y,
                            flipx,
                            flipy,
                            Some(7),
                            |px| {
                                let idx = pal_base + usize::from(px);
                                (pal_rgb[idx], pal_alpha[idx])
                            },
                        );
                    }
                }
            }
        }

        // 4. Text layer (pagedram[1][0..0x800], tx_scan, transparent pen 15, palette base 0x200)
        let rgba = self.fb.rgba_mut();
        for sy in 0..vis_h {
            let screen_y = sy as i32 + vis_y;
            let eff_y = if flip { 255 - screen_y } else { screen_y };
            let tile_row = ((eff_y >> 3) & 31) as usize;
            let py_in_tile = (eff_y & 7) as usize;
            let row_off = sy * 256 * 4;
            for sx in 0..256usize {
                let eff_x = if flip { 255 - sx as i32 } else { sx as i32 };
                let tile_col = ((eff_x >> 3) & 31) as usize;
                let px_in_tile = (eff_x & 7) as usize;

                let ti = Self::butasan_tx_scan(tile_col, tile_row) << 1;
                let lo = self.butasan_pagedram[1][ti];
                let hi = self.butasan_pagedram[1][ti + 1];
                let code = ((usize::from(hi & 0xC0)) << 2) | usize::from(lo);
                let color = usize::from(hi & 0x0F);
                let tx = if (hi & 0x10) != 0 { 7 - px_in_tile } else { px_in_tile };
                let ty = if (hi & 0x20) != 0 { 7 - py_in_tile } else { py_in_tile };
                let pen = self.tx_gfx.pixel(code, tx, ty);
                if pen != 15 {
                    let col = self.palette_rgb[0x200 + color * 16 + usize::from(pen)];
                    let dst = row_off + sx * 4;
                    rgba[dst..dst + 4].copy_from_slice(&col);
                }
            }
        }
    }
}

struct MainBus<'a> {
    drv: &'a mut ArgusDriver,
    input: &'a FrameInput,
}

impl Z80Bus for MainBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => *self.drv.main_rom.get(usize::from(address)).unwrap_or(&0xFF),
            0x8000..=0xBFFF => {
                let bank = usize::from(self.drv.main_bank & 7);
                let off = 0x10000 + bank * 0x4000 + usize::from(address - 0x8000);
                *self.drv.main_rom.get(off).unwrap_or(&0xFF)
            }
            0xC000 => self.drv.read_system(self.input),
            0xC001 => self.drv.read_player(self.input, 0),
            0xC002 => self.drv.read_player(self.input, 1),
            0xC003 => self.drv.read_dsw1(self.input),
            0xC004 => self.drv.read_dsw2(self.input),
            0xC300..=0xC301 if self.drv.variant != ArgusVariant::Valtric => {
                self.drv.bg_scrollx[0][usize::from(address - 0xC300)]
            }
            0xC302..=0xC303 if self.drv.variant != ArgusVariant::Valtric => {
                self.drv.bg_scrolly[0][usize::from(address - 0xC302)]
            }
            0xC308..=0xC309 => self.drv.bg_scrollx[1][usize::from(address - 0xC308)],
            0xC30A..=0xC30B => self.drv.bg_scrolly[1][usize::from(address - 0xC30A)],
            0xC400..=0xC7FF if self.drv.variant == ArgusVariant::Butasan => {
                self.drv.butasan_bg1ram[usize::from(address - 0xC400)]
            }
            0xC800..=0xCFFF if self.drv.variant == ArgusVariant::Butasan => {
                self.drv.paletteram[usize::from(address - 0xC800)]
            }
            0xC400..=0xCFFF if self.drv.variant != ArgusVariant::Butasan => {
                self.drv.paletteram[usize::from(address - 0xC400)]
            }
            0xD000..=0xDFFF if self.drv.variant == ArgusVariant::Butasan => {
                let off = usize::from(address - 0xD000);
                if off <= 0x07FF {
                    self.drv.butasan_pagedram[usize::from(self.drv.butasan_page_latch & 1)][off]
                } else {
                    self.drv.butasan_pagedram[0][off]
                }
            }
            0xD000..=0xD7FF => self.drv.txram[usize::from(address - 0xD000)],
            0xD800..=0xDFFF => self.drv.bg1ram[usize::from(address - 0xD800)],
            0xE000..=0xFFFF => self.drv.work_ram[usize::from(address - 0xE000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xC100 if self.drv.variant == ArgusVariant::Butasan => {
                self.drv.butasan_unknown = value;
            }
            0xC200 => self.drv.soundlatch = value,
            0xC201 => self.drv.flipscreen = (value & 0x80) != 0,
            0xC202 => self.drv.main_bank = value & 7,
            0xC203 if self.drv.variant == ArgusVariant::Butasan => {
                self.drv.butasan_page_latch = value & 1;
            }
            0xC300 if self.drv.variant == ArgusVariant::Valtric => {
                self.drv.valtric_unknown = value;
            }
            0xC300..=0xC301 if self.drv.variant != ArgusVariant::Valtric => {
                self.drv.bg_scrollx[0][usize::from(address - 0xC300)] = value;
            }
            0xC302..=0xC303 if self.drv.variant != ArgusVariant::Valtric => {
                self.drv.bg_scrolly[0][usize::from(address - 0xC302)] = value;
            }
            0xC304 if self.drv.variant == ArgusVariant::Butasan => {
                self.drv.bg_status = value;
            }
            0xC308..=0xC309 => self.drv.bg_scrollx[1][usize::from(address - 0xC308)] = value,
            0xC30A..=0xC30B => self.drv.bg_scrolly[1][usize::from(address - 0xC30A)] = value,
            0xC30C => {
                if self.drv.variant == ArgusVariant::Butasan {
                    self.drv.butasan_bg1_status = value;
                } else {
                    self.drv.write_bg_status(value);
                }
            }
            0xC30D if self.drv.variant == ArgusVariant::Valtric => {
                self.drv.valtric_mosaic = value;
            }
            0xC400..=0xC7FF if self.drv.variant == ArgusVariant::Butasan => {
                self.drv.butasan_bg1ram[usize::from(address - 0xC400)] = value;
            }
            0xC800..=0xCFFF if self.drv.variant == ArgusVariant::Butasan => {
                self.drv.write_paletteram(usize::from(address - 0xC800), value);
            }
            0xC400..=0xCFFF if self.drv.variant != ArgusVariant::Butasan => {
                self.drv.write_paletteram(usize::from(address - 0xC400), value);
            }
            0xD000..=0xDFFF if self.drv.variant == ArgusVariant::Butasan => {
                let page = usize::from(self.drv.butasan_page_latch & 1);
                self.drv.butasan_pagedram[page][usize::from(address - 0xD000)] = value;
            }
            0xD000..=0xD7FF => self.drv.txram[usize::from(address - 0xD000)] = value,
            0xD800..=0xDFFF => self.drv.bg1ram[usize::from(address - 0xD800)] = value,
            0xE000..=0xFFFF => self.drv.work_ram[usize::from(address - 0xE000)] = value,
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
        self.drv.main_irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.drv.main_irq_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.drv.main_irq_pending = false;
        self.drv.main_irq_vector
    }
}

struct AudioBus<'a> {
    variant: ArgusVariant,
    audio_rom: &'a [u8],
    audio_ram: &'a mut [u8; 0x800],
    soundlatch: u8,
    ym1: &'a mut Ym2203Runner,
    ym2: &'a mut Ym2203Runner,
    last_sync_cycle: u64,
    render_audio: bool,
}

impl AudioBus<'_> {
    #[inline]
    fn sync_audio(&mut self, at: u64) {
        if at > self.last_sync_cycle {
            let delta = at - self.last_sync_cycle;
            self.last_sync_cycle = at;
            self.ym1.step_cpu_cycles(delta, CPU_CLOCK_HZ, self.render_audio);
            if self.variant.has_ym2() {
                self.ym2.step_cpu_cycles(delta, CPU_CLOCK_HZ, self.render_audio);
            }
        }
    }
}

impl Z80Bus for AudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match self.variant {
            ArgusVariant::Argus | ArgusVariant::Valtric => match address {
                0x0000..=0x7FFF => *self.audio_rom.get(usize::from(address)).unwrap_or(&0xFF),
                0x8000..=0x87FF => self.audio_ram[usize::from(address - 0x8000)],
                0xC000 => self.soundlatch,
                _ => 0xFF,
            },
            ArgusVariant::Butasan => match address {
                0x0000..=0xBFFF => *self.audio_rom.get(usize::from(address)).unwrap_or(&0xFF),
                0xC000..=0xC7FF => self.audio_ram[usize::from(address - 0xC000)],
                0xE000 => self.soundlatch,
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match self.variant {
            ArgusVariant::Argus | ArgusVariant::Valtric => {
                if (0x8000..=0x87FF).contains(&address) {
                    self.audio_ram[usize::from(address - 0x8000)] = value;
                }
            }
            ArgusVariant::Butasan => {
                if (0xC000..=0xC7FF).contains(&address) {
                    self.audio_ram[usize::from(address - 0xC000)] = value;
                }
            }
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        self.sync_audio(at);
        match (port & 0xFF) as u8 {
            0x00..=0x01 => self.ym1.chip.read_port((port & 1) as u8),
            0x80..=0x81 if self.variant.has_ym2() => self.ym2.chip.read_port((port & 1) as u8),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        self.sync_audio(at);
        match (port & 0xFF) as u8 {
            0x00..=0x01 => self.ym1.chip.write_port((port & 1) as u8, value),
            0x80..=0x81 if self.variant.has_ym2() => {
                self.ym2.chip.write_port((port & 1) as u8, value);
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.sync_audio(at);
        self.ym1.chip.irq()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        // Re-check periodically so YM2203 timer IRQs wake a halted sound Z80 promptly.
        at.saturating_add(128)
    }
}

impl ArcadeDriver for ArgusDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.variant {
            ArgusVariant::Argus => "2x Z80 @ 5 MHz, YM2203 @ 1.5 MHz, 256x224 (ROT270)".to_string(),
            ArgusVariant::Valtric => {
                "2x Z80 @ 5 MHz, 2x YM2203 @ 1.5 MHz, 256x224 (ROT270)".to_string()
            }
            ArgusVariant::Butasan => "2x Z80 @ 5 MHz, 2x YM2203 @ 1.5 MHz, 256x240".to_string(),
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.ym1.begin_frame();
        if self.variant.has_ym2() {
            self.ym2.begin_frame();
        }

        let main_total = scale_cycles(BASE_FRAME_CYCLES, self.config.cpu_speed_percent);
        let audio_total = BASE_FRAME_CYCLES;
        let main_start = self.main_cpu.cycles();
        let audio_start = self.audio_cpu.cycles();

        let vblank_in = self.variant.vblank_in_line();
        let vblank_out = self.variant.vblank_out_line();
        let lines_per_slice = TOTAL_SCANLINES / SLICES_PER_FRAME;

        for slice in 0..SLICES_PER_FRAME {
            let line = slice * lines_per_slice;
            if line == vblank_in {
                self.main_irq_pending = true;
                self.main_irq_vector = 0xCF; // Z80 RST 08h
            } else if line == vblank_out {
                self.main_irq_pending = true;
                self.main_irq_vector = 0xD7; // Z80 RST 10h
            }

            let main_target =
                main_start + (main_total * u64::from(slice + 1)) / u64::from(SLICES_PER_FRAME);
            let mut main_cpu = self.main_cpu;
            {
                let mut bus = MainBus { drv: self, input };
                main_cpu.run(&mut bus, main_target);
            }
            self.main_cpu = main_cpu;

            let audio_target =
                audio_start + (audio_total * u64::from(slice + 1)) / u64::from(SLICES_PER_FRAME);
            let sync_start = self.audio_cpu.cycles();
            let mut audio_cpu = self.audio_cpu;
            let mut bus = AudioBus {
                variant: self.variant,
                audio_rom: &self.audio_rom,
                audio_ram: &mut self.audio_ram,
                soundlatch: self.soundlatch,
                ym1: &mut self.ym1,
                ym2: &mut self.ym2,
                last_sync_cycle: sync_start,
                render_audio,
            };
            audio_cpu.run(&mut bus, audio_target);
            bus.sync_audio(audio_cpu.cycles());
            self.audio_cpu = audio_cpu;
        }

        if render_video {
            self.render_frame();
        }

        let out_frames = frame_audio_samples(DEFAULT_SAMPLE_RATE, REFRESH_HZ, &mut self.audio_frac);
        self.mixer.begin_frame(out_frames);
        if render_audio {
            if self.variant.has_ym2() {
                self.mixer.mix_resampled_mono(&self.ym1.buf, DOUBLE);
                self.mixer.mix_resampled_mono(&self.ym2.buf, DOUBLE);
            } else {
                self.mixer.mix_resampled_mono(&self.ym1.buf, DOUBLE);
            }
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.audio_cpu.reset();
        self.main_bank = 0;
        self.main_irq_pending = false;
        self.main_irq_vector = 0xCF;
        self.bg_scrollx = [[0; 2]; 2];
        self.bg_scrolly = [[0; 2]; 2];
        self.bg_status = 0x01;
        self.flipscreen = false;
        self.palette_intensity = 0;
        self.valtric_mosaic = 0x0F;
        self.valtric_unknown = 0;
        self.mosaic = 0;
        self.butasan_page_latch = 0;
        self.butasan_bg1_status = 0x01;
        self.butasan_unknown = 0;
        self.butasan_bg1ram.fill(0);
        self.butasan_pagedram[0].fill(0);
        self.butasan_pagedram[1].fill(0);
        self.paletteram.fill(0);
        self.txram.fill(0);
        self.bg1ram.fill(0);
        self.work_ram.fill(0);
        self.audio_ram.fill(0);
        self.palette_rgb.fill([0, 0, 0, 0xFF]);
        self.palette_alpha.fill(0);
        self.soundlatch = 0;
        self.ym1.reset();
        self.ym2.reset();
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.audio_frac = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ARGU", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.main_bank.state(io);
            self.main_irq_pending.state(io);
            self.main_irq_vector.state(io);
            self.bg_scrollx.state(io);
            self.bg_scrolly.state(io);
            self.bg_status.state(io);
            self.flipscreen.state(io);
            self.palette_intensity.state(io);
            self.valtric_mosaic.state(io);
            self.valtric_unknown.state(io);
            self.mosaic.state(io);
            self.butasan_page_latch.state(io);
            self.butasan_bg1_status.state(io);
            self.butasan_unknown.state(io);
            self.butasan_bg1ram.state(io);
            self.butasan_pagedram.state(io);
            self.paletteram.state(io);
            self.txram.state(io);
            self.bg1ram.state(io);
            self.work_ram.state(io);
            self.audio_ram.state(io);
            self.soundlatch.state(io);
            self.ym1.state(io);
            self.ym2.state(io);
            self.mixer.state(io);
            self.audio_frac.state(io);
        });
        if io.loading() {
            self.rebuild_all_palettes();
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}
