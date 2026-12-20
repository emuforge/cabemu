//! Konami "Pre-GX" (`mystwarr.cpp`) arcade hardware driver.
//!
//! Supports all 6 board configurations (6 parents, 23 clones = 29 sets):
//! - **Mystic Warriors** (`mystwarr` + clones): `288 x 224` @ 59.19 Hz, 5bpp `K056832` tiles,
//!   5bpp `K055673` sprites (`Gx5Bpp`), scattered sprite RAM, dual `K054539`.
//! - **Violent Storm** (`viostorm` + clones, including `viostormubbl`): `384 x 224` @ 59.19 Hz,
//!   4bpp `K056832` tiles, 4bpp `K055673` sprites (`Rng4Bpp`), `K055550` protection, dual `K054539`.
//! - **Metamorphic Force** (`metamrph` + clones): `288 x 224` @ 59.19 Hz, 4bpp `K056832` tiles,
//!   4bpp `K055673` sprites (`Rng4Bpp`), `K053250` LVC road/BG generator, dual `K054539`.
//! - **Monster Maulers / Dadandarn** (`mmaulers`, `dadandrn`): `288 x 224` @ 59.19 Hz, 5bpp
//!   `K056832` tiles, 5bpp `K055673` sprites (`Gx5Bpp`, `primode = 1`), `K053936` 8bpp ROZ,
//!   `K055550` protection, dual `K054539`.
//! - **Gaiapolis** (`gaiapols` + clones): `376 x 224` `Rotate90` @ 59.19 Hz, 4bpp `K056832` tiles,
//!   4bpp `K055673` sprites (`Rng4Bpp`), `K053936` 4bpp ROZ, `K054000` collision chip, dual `K054539`.
//! - **Martial Champion** (`mtlchamp` + clones): `384 x 224` @ 59.19 Hz, 5bpp `K056832` tiles,
//!   5bpp `K055673` sprites (`Gx5Bpp`), `K053990` protection, single `K054539`.
//!
//! Hardware details derived from audited MAME `mame0289` (`src/mame/konami/mystwarr.cpp`,
//! `mystwarr.h`, `mystwarr_v.cpp`, `konamigx_m.cpp`, `konamigx_v.cpp`, `k053250.cpp`,
//! `k054338.h`, `k055555.h`, `devices/sound/k054539.cpp`, all `BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{K054539, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::konami::chips::k056832::K056832Tile;
use crate::konami::chips::misc::k55;
use crate::konami::chips::{
    GfxBank, K053247, K053252, K053936, K053936DrawParams, K054000, K054321, K054338, K055555,
    K055673Layout, K056832, KonamiPalFormat, KonamiPalette, KonamiSurface, alpha_blend,
    state_u16_slice,
};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

use super::common::{
    Er5911, K054539Port, assemble_mystwarr_tiles_raw, combine_gx_5bpp_sprites,
    decode_mystwarr_5bpp_tiles, draw_k056832_layer_alpha, interleave_64_word, konami16_player_byte,
};
use super::roms::MYSTWARR_ROM_SETS;

/// Driver identifier registered in the global cabemu driver registry.
pub const DRIVER_ID: &str = "konami_mystwarr";

/// Factory entry for the Konami Pre-GX (`mystwarr.cpp`) driver family.
pub const FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Konami Pre-GX (Mystic Warriors / Violent Storm / Metamorphic Force / Gaiapolis / Martial Champion)",
    create: create_driver,
};

/// Returns all Konami `mystwarr.cpp` ROM set descriptors.
#[must_use]
pub fn rom_sets() -> &'static [&'static RomSetDesc] {
    MYSTWARR_ROM_SETS
}

/// Instantiates a Konami Pre-GX driver for the loaded ROM set.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(MystwarrDriver::new(rom_set, config)?))
}

// ---------------------------------------------------------------------------
// Timing & Hardware Constants
// ---------------------------------------------------------------------------

const MAIN_CPU_HZ: f64 = 16_000_000.0;
const SOUND_CPU_HZ: f64 = 8_000_000.0;
const REFRESH_HZ: f64 = 59.1879;
const TOTAL_SCANLINES: usize = 264;
const K054539_RATE: f64 = 48_000.0;
const OUT_SAMPLES_PER_FRAME: usize = ((DEFAULT_SAMPLE_RATE as f64) / REFRESH_HZ) as usize; // 745

const M68K_CYCLES_PER_FRAME: u64 = (MAIN_CPU_HZ / REFRESH_HZ) as u64; // ~270_325
const Z80_CYCLES_PER_FRAME: u64 = (SOUND_CPU_HZ / REFRESH_HZ) as u64; // ~135_162

const K055555_FULLSHADOW: u32 = 0x8000_0000;
const K055555_SKIPSHADOW: u32 = 0x4000_0000;
const K055555_MIXSHIFT: u32 = 24;
const K055555_COLORMASK: u32 = 0x00FF_FFFF;

const K338_REG_CONTROL: usize = 15;
const K338_CTL_KILL: u16 = 0x01;

// ---------------------------------------------------------------------------
// Board Variant Classification
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MystwarrVariant {
    Mystwarr,
    Viostorm,
    Metamrph,
    Dadandrn,
    Gaiapols,
    Martchmp,
}

impl MystwarrVariant {
    fn from_shortname(name: &str) -> Self {
        if name.starts_with("viostorm") {
            Self::Viostorm
        } else if name.starts_with("metamrph") {
            Self::Metamrph
        } else if name.starts_with("mmaulers") || name.starts_with("dadandrn") {
            Self::Dadandrn
        } else if name.starts_with("gaiapols") {
            Self::Gaiapols
        } else if name.starts_with("mtlchamp") {
            Self::Martchmp
        } else {
            Self::Mystwarr
        }
    }

    /// The gains of each chip's voices, 256 being none, as MAME's `mystwarr.cpp` sets them.
    const fn voice_gains(self) -> [[i32; 8]; 2] {
        const ONE: [i32; 8] = [256; 8];
        match self {
            Self::Mystwarr => [[205, 205, 205, 205, 512, 512, 512, 512], [128; 8]],
            Self::Viostorm | Self::Dadandrn => [[256, 256, 256, 256, 512, 512, 512, 512], ONE],
            Self::Metamrph => [[205, 205, 205, 205, 461, 461, 461, 461], [205; 8]],
            Self::Martchmp => [[256, 256, 256, 256, 358, 358, 358, 358], ONE],
            Self::Gaiapols => [[256, 256, 256, 256, 256, 512, 512, 512], ONE],
        }
    }

    const fn screen_origin(self) -> (i32, i32) {
        match self {
            Self::Mystwarr => (24, 16),
            Self::Viostorm => (40, 16),
            Self::Metamrph => (24, 15),
            Self::Dadandrn => (24, 17),
            Self::Gaiapols => (40, 16),
            Self::Martchmp => (32, 23),
        }
    }

    const fn sprite_layout(self) -> K055673Layout {
        match self {
            Self::Mystwarr | Self::Dadandrn | Self::Martchmp => K055673Layout::Gx5Bpp,
            Self::Viostorm | Self::Metamrph | Self::Gaiapols => K055673Layout::Rng4Bpp,
        }
    }

    const fn sprite_bpp(self) -> usize {
        match self.sprite_layout() {
            K055673Layout::Gx5Bpp => 5,
            _ => 4,
        }
    }

    const fn sprite_offsets(self) -> (i32, i32) {
        match self {
            Self::Mystwarr => (-48, -24),
            Self::Viostorm => (-62, -23),
            Self::Metamrph => (-51, -24),
            Self::Dadandrn => (-42, -22),
            Self::Gaiapols => (-61, -22),
            Self::Martchmp => (-58, -23),
        }
    }

    const fn tile_offsets(self) -> [(i32, i32); 4] {
        match self {
            Self::Mystwarr => [(-5, 0), (-3, 0), (-1, 0), (0, 0)],
            Self::Viostorm => [(-1, 0), (1, 0), (3, 0), (4, 0)],
            Self::Metamrph | Self::Dadandrn => [(2, 0), (4, 0), (6, 0), (7, 0)],
            Self::Gaiapols => [(-1, -1), (2, 0), (4, 0), (5, 0)],
            Self::Martchmp => [(-6, 0), (-4, 0), (-2, 0), (-1, 0)],
        }
    }

    const fn tile_region_size(self) -> usize {
        match self {
            Self::Mystwarr | Self::Metamrph | Self::Gaiapols => 0x50_0000,
            Self::Viostorm | Self::Dadandrn | Self::Martchmp => 0x60_0000,
        }
    }

    const fn has_dual_k054539(self) -> bool {
        !matches!(self, Self::Martchmp)
    }

    const fn alpha_invert(self) -> bool {
        !matches!(self, Self::Martchmp)
    }
}

// ---------------------------------------------------------------------------
// Exact K053250 LVC (Metamorphic Force road/background generator)
// ---------------------------------------------------------------------------

/// Konami `K053250` LVC scaled scanline generator matching MAME `k053250.cpp`.
#[derive(Clone)]
struct Lvc053250 {
    ram: Vec<u16>,
    regs: [u8; 8],
    page: usize,
    last_dma_frame: u64,
    offx: i32,
    offy: i32,
    raw_rom: Vec<u8>,
    unpacked_rom: Vec<u8>,
}

impl Lvc053250 {
    fn new(rom: &[u8], offx: i32, offy: i32) -> Self {
        let mut unpacked_rom = Vec::with_capacity(rom.len() * 2);
        for &b in rom {
            unpacked_rom.push(b >> 4);
            unpacked_rom.push(b & 0x0F);
        }
        Self {
            ram: vec![0; 0x3000],
            regs: [0; 8],
            page: 0,
            last_dma_frame: u64::MAX,
            offx,
            offy,
            raw_rom: rom.to_vec(),
            unpacked_rom,
        }
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        self.regs = [0; 8];
        self.page = 0;
        self.last_dma_frame = u64::MAX;
    }

    #[inline]
    fn ram_r(&self, word_offset: usize) -> u16 {
        self.ram.get(word_offset).copied().unwrap_or(0)
    }

    #[inline]
    fn ram_w(&mut self, word_offset: usize, data: u16, mem_mask: u16) {
        if let Some(slot) = self.ram.get_mut(word_offset) {
            *slot = (*slot & !mem_mask) | (data & mem_mask);
        }
    }

    #[inline]
    fn reg_r(&self, word_offset: usize) -> u16 {
        u16::from(self.regs[word_offset & 7])
    }

    #[inline]
    fn reg_w(&mut self, word_offset: usize, data: u16, mem_mask: u16, frame_num: u64) {
        if (mem_mask & 0x00FF) != 0 {
            let idx = word_offset & 7;
            let byte = data as u8;
            if idx == 4
                && (byte & 2) == 0
                && (self.regs[4] & 2) != 0
                && frame_num != self.last_dma_frame
            {
                self.last_dma_frame = frame_num;
                let dst_start = if self.page != 0 { 0x2800 } else { 0x2000 };
                self.ram.copy_within(0..0x800, dst_start);
                self.page ^= 1;
            }
            self.regs[idx] = byte;
        }
    }

    #[inline]
    fn rom_r(&self, word_offset: usize) -> u16 {
        if self.raw_rom.is_empty() {
            return 0;
        }
        let addr = 0x80000 * usize::from(self.regs[6])
            + 0x800 * usize::from(self.regs[7])
            + (word_offset >> 1);
        u16::from(self.raw_rom[addr % self.raw_rom.len()])
    }

    fn draw(&self, surface: &mut KonamiSurface, palette: &KonamiPalette, colorbase: usize) {
        if self.unpacked_rom.is_empty() {
            return;
        }
        let buf_base = if self.page != 0 { 0x2800 } else { 0x2000 };
        let line_ram = &self.ram[buf_base..buf_base + 0x800];

        let map_scrollx = i32::from(i16::from_be_bytes([self.regs[0], self.regs[1]])) - self.offx;
        let map_scrolly = i32::from(i16::from_be_bytes([self.regs[2], self.regs[3]])) - self.offy;
        let ctrl = self.regs[4];

        let swap_xy = (ctrl & 0x01) == 0;
        let flip_x = (ctrl & 0x08) != 0;
        let flip_y = (ctrl & 0x10) != 0;

        let mut dst_height = 512i32;
        let mut wrap500 = false;
        let (mut src_clipmask, src_wrapmask): (u32, u32) = match ctrl >> 5 {
            0 => {
                dst_height = 0x100;
                (0xFF, 0xFF)
            }
            1 => (0x1FF, 0x1FF),
            4 => {
                wrap500 = true;
                (0xFF, 0xFF)
            }
            _ => (0x3FF, 0x3FF),
        };
        if (ctrl & 0x04) != 0 {
            src_clipmask = 0;
        }

        let dst_minx = surface.origin_x;
        let dst_maxx = surface.origin_x + surface.width as i32 - 1;
        let dst_miny = surface.origin_y;
        let dst_maxy = surface.origin_y + surface.height as i32 - 1;

        let mut linedata_adv = 4i32;
        let (line_start, line_end, mut scroll_corr, mut linedata_offs, dst_wrapmask, passes) =
            if !swap_xy {
                let mut sc = map_scrollx;
                let mut lo = map_scrolly;
                if flip_x {
                    sc = -sc;
                }
                if flip_y {
                    linedata_adv = -linedata_adv;
                    lo += dst_maxy;
                }
                (dst_miny, dst_maxy, sc, lo, -1i32, 1i32)
            } else {
                let mut sc = map_scrolly;
                let mut lo = map_scrollx;
                if flip_y {
                    sc = 0x100 - sc - 2;
                    lo -= 5;
                }
                if flip_x {
                    linedata_adv = -linedata_adv;
                    lo += dst_maxx;
                }
                if src_clipmask != 0 {
                    (dst_minx, dst_maxx, sc, lo, dst_height - 1, 2i32)
                } else {
                    (dst_minx, dst_maxx, sc, lo, -1i32, 1i32)
                }
            };

        let _ = &mut scroll_corr;
        linedata_offs = ((linedata_offs * 4) & 0x7FF) + line_start * linedata_adv;

        let pal_base = (colorbase << 4) % palette.len().max(1);
        let rom_len = self.unpacked_rom.len();
        let w = surface.width as usize;
        let ox = surface.origin_x;
        let oy = surface.origin_y;

        for line_pos in line_start..=line_end {
            let idx = (linedata_offs & 0x7FF) as usize;
            linedata_offs += linedata_adv;

            let color = line_ram[idx];
            if color == 0xFFFF {
                continue;
            }
            let offset = usize::from(line_ram[idx + 1]);
            if (color & 0xFF) == 0 && offset == 0 {
                continue;
            }

            let pal_ptr = pal_base + (usize::from(color & 0x1F) << 4);
            let pix_base = if rom_len.is_power_of_two() {
                (offset << 8) & (rom_len - 1)
            } else {
                (offset << 8) % rom_len
            };
            let zoom = i32::from(line_ram[idx + 2]);
            let mut scroll = i32::from(line_ram[idx + 3] as i16);
            if wrap500 && scroll >= 0x500 {
                scroll -= 0x800;
            }
            scroll = scroll.wrapping_add(scroll_corr);
            if dst_wrapmask >= 0 {
                scroll &= dst_wrapmask;
            }

            for _ in 0..passes {
                self.draw_scanline(
                    surface,
                    palette,
                    pal_ptr,
                    pix_base,
                    line_pos,
                    scroll,
                    zoom,
                    src_clipmask,
                    src_wrapmask,
                    swap_xy,
                    flip_x,
                    flip_y,
                    dst_minx,
                    dst_maxx,
                    dst_miny,
                    dst_maxy,
                    ox,
                    oy,
                    w,
                );
                scroll -= dst_height;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_scanline(
        &self,
        surface: &mut KonamiSurface,
        palette: &KonamiPalette,
        pal_ptr: usize,
        pix_base: usize,
        line_pos: i32,
        scroll: i32,
        zoom: i32,
        src_clipmask: u32,
        src_wrapmask: u32,
        swap_xy: bool,
        flip_x: bool,
        flip_y: bool,
        dst_minx: i32,
        dst_maxx: i32,
        dst_miny: i32,
        dst_maxy: i32,
        ox: i32,
        oy: i32,
        surf_w: usize,
    ) {
        const FP: u32 = 16;
        const FP_HALF: i64 = 1 << (FP - 1);

        let (flip, dst_min, dst_max) =
            if !swap_xy { (flip_x, dst_minx, dst_maxx) } else { (flip_y, dst_miny, dst_maxy) };

        let (mut dst_start, mut dst_length, mut src_fx, mut src_fdx): (i32, i32, i64, i64);

        if src_clipmask != 0 {
            dst_start = -scroll;
            if dst_start > dst_max {
                return;
            }
            dst_length = (src_clipmask + 1) as i32;
            if zoom != 0 {
                dst_length = (dst_length << 6) / zoom;
            }
            let end_pixel = dst_start + dst_length - 1;
            if end_pixel < dst_min {
                return;
            }
            if end_pixel > dst_max {
                dst_length -= end_pixel - dst_max;
            }
            if dst_length <= 0 {
                return;
            }
            src_fdx = i64::from(zoom) << (FP - 6);
            if dst_min > dst_start {
                let skip = dst_min - dst_start;
                dst_length -= skip;
                dst_start = dst_min;
                src_fx = i64::from(skip) * src_fdx + FP_HALF;
            } else {
                src_fx = FP_HALF;
            }
            if flip {
                dst_start = dst_max + dst_min - dst_start - (dst_length - 1);
                src_fx += i64::from(dst_length - 1) * src_fdx - 1;
                src_fdx = -src_fdx;
            }
        } else {
            dst_start = dst_min;
            dst_length = dst_max - dst_min + 1;
            src_fdx = i64::from(zoom) << (FP - 6);
            if !flip {
                src_fx = i64::from(scroll + dst_min) * src_fdx + FP_HALF;
            } else {
                src_fx = i64::from(scroll + dst_max) * src_fdx + FP_HALF - 1;
                src_fdx = -src_fdx;
            }
        }

        let wrap = if src_clipmask != 0 { usize::MAX } else { src_wrapmask as usize };
        let rom = self.unpacked_rom.as_slice();
        let rom_len = rom.len();
        let rom_pow2 = rom_len.is_power_of_two();
        let rom_mask = rom_len - 1;
        let surf_wi = surf_w as i32;
        let surf_hi = surface.height as i32;
        let pal_rgba = palette.rgba.as_slice();
        let pal_len = pal_rgba.len();
        let pal_pow2 = pal_len > 0 && pal_len.is_power_of_two();
        let pal_mask = pal_len.wrapping_sub(1);
        let (fb_pixels, _) = surface.fb.rgba_mut().as_chunks_mut::<4>();

        if !swap_xy {
            let sy = line_pos - oy;
            if sy < 0 || sy >= surf_hi {
                return;
            }
            let step0 = (ox - dst_start).clamp(0, dst_length);
            let step1 = (ox + surf_wi - dst_start).clamp(0, dst_length);
            if step0 >= step1 {
                return;
            }
            src_fx += i64::from(step0) * src_fdx;
            let sx0 = (dst_start + step0 - ox) as usize;
            let count = (step1 - step0) as usize;
            let row_off = (sy as usize) * surf_w + sx0;
            let dst_rgba = &mut fb_pixels[row_off..row_off + count];

            if rom_pow2 && pal_pow2 {
                for dst in dst_rgba.iter_mut() {
                    let src_idx = ((src_fx >> FP) as usize) & wrap;
                    src_fx += src_fdx;
                    let pen = rom[(pix_base + src_idx) & rom_mask];
                    if pen != 0 {
                        *dst = pal_rgba[(pal_ptr + usize::from(pen)) & pal_mask];
                    }
                }
            } else {
                for dst in dst_rgba.iter_mut() {
                    let src_idx = ((src_fx >> FP) as usize) & wrap;
                    src_fx += src_fdx;
                    let r_idx = if rom_pow2 {
                        (pix_base + src_idx) & rom_mask
                    } else {
                        (pix_base + src_idx) % rom_len
                    };
                    let pen = rom[r_idx];
                    if pen != 0 {
                        *dst = palette.get(pal_ptr + usize::from(pen));
                    }
                }
            }
        } else {
            let sx = line_pos - ox;
            if sx < 0 || sx >= surf_wi {
                return;
            }
            let step0 = (oy - dst_start).clamp(0, dst_length);
            let step1 = (oy + surf_hi - dst_start).clamp(0, dst_length);
            if step0 >= step1 {
                return;
            }
            src_fx += i64::from(step0) * src_fdx;
            let sy0 = (dst_start + step0 - oy) as usize;
            let count = (step1 - step0) as usize;
            let mut idx = sy0 * surf_w + (sx as usize);

            if rom_pow2 && pal_pow2 {
                for _ in 0..count {
                    let src_idx = ((src_fx >> FP) as usize) & wrap;
                    src_fx += src_fdx;
                    let pen = rom[(pix_base + src_idx) & rom_mask];
                    if pen != 0 {
                        fb_pixels[idx] = pal_rgba[(pal_ptr + usize::from(pen)) & pal_mask];
                    }
                    idx += surf_w;
                }
            } else {
                for _ in 0..count {
                    let src_idx = ((src_fx >> FP) as usize) & wrap;
                    src_fx += src_fdx;
                    let r_idx = if rom_pow2 {
                        (pix_base + src_idx) & rom_mask
                    } else {
                        (pix_base + src_idx) % rom_len
                    };
                    let pen = rom[r_idx];
                    if pen != 0 {
                        fb_pixels[idx] = palette.get(pal_ptr + usize::from(pen));
                    }
                    idx += surf_w;
                }
            }
        }
    }
}

impl Stateful for Lvc053250 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"LVC0", 1, |io, _| {
            state_u16_slice(io, &mut self.ram);
            io.bytes(&mut self.regs);
            let mut p = self.page as u8;
            p.state(io);
            self.page = usize::from(p);
            self.last_dma_frame.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// Board State
// ---------------------------------------------------------------------------

struct MystwarrBoard {
    variant: MystwarrVariant,
    main_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    pcm_rom: Vec<u8>,
    tile_rom_raw: Vec<u8>,
    sprite_rom_raw: Vec<u8>,
    roz_tiles_rom: Vec<u8>,
    roz_map_rom: Vec<u8>,
    tile_gfx: GfxBank,
    sprite_gfx: GfxBank,
    roz_gfx: GfxBank,

    // Main RAM
    work_ram: Vec<u16>,      // 0x8000 words = 64 KiB
    extra_ram: Vec<u16>,     // 0x7800 words (viostorm/metamrph 0x211000..0x21FFFF)
    spriteram: Vec<u16>,     // 0x8000 words (scattered sprite RAM storage)
    dummy_lvc_ram: Vec<u16>, // 0x2000 words (viostorm unused K053250 RAM)
    dummy_lvc_reg: [u16; 8], // viostorm unused K053250 regs

    // Sound RAM
    sound_ram: Vec<u8>,      // 0x2000 bytes (0xC000..0xDFFF)
    sound_ext_ram1: Vec<u8>, // 0x1D0 bytes (0xE230..0xE3FF)
    sound_ext_ram2: Vec<u8>, // 0x1D0 bytes (0xE630..0xE7FF)

    // Video chips
    palette: KonamiPalette,
    k056832: K056832,
    k055673: K053247,
    k055555: K055555,
    k054338: K054338,
    k053252: K053252,
    k054000: K054000,
    k053936: K053936,
    lvc: Option<Lvc053250>,

    // K053936 ROZ state (dadandrn / gaiapols)
    roz_enable: bool,
    roz_rombank: usize,
    roz_clip_raw: u16,
    roz_clip_en: bool,
    roz_clip_minx: i32,
    roz_clip_maxx: i32,
    roz_clip_miny: i32,
    roz_clip_maxy: i32,

    // Protection registers (K055550 / K053990_martchmp)
    prot_data: [u16; 32],
    prot_rng: u32,

    // Interrupt / EEPROM / video state
    mw_irq_control: u8,
    m68k_ipl_mask: u8,
    last_alpha_tile_mix_code: u8,
    eeprom: Er5911,
    current_scanline: i32,
    frame_count: u64,

    // Audio chips & timer
    k054321: K054321,
    k054539_1: K054539Port,
    k054539_2: K054539Port,
    sound_ctrl: u8,
    sound_nmi_pending: bool,
    sound_irq_pending: bool,

    // Input snapshot
    input: FrameInput,
}

impl MystwarrBoard {
    fn new(rom_set: &LoadedRomSet) -> Result<Self, String> {
        let variant = MystwarrVariant::from_shortname(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let sound_rom = rom_set.require_region("soundcpu")?.to_vec();
        let pcm_rom = rom_set.require_region("k054539")?.to_vec();

        // Assemble K056832 5-byte-stride raw tile ROM while preserving raw bytes for mw_rom_word_r.
        let (tile_w0, tile_w1, reverse_words) = if let Some(w0_raw) = rom_set.region("tile_w0_raw")
        {
            let w1_raw = rom_set.region("tile_w1_raw").unwrap_or(&[]);
            (w0_raw, w1_raw, false)
        } else {
            let w0 = rom_set.require_region("tile_w0")?;
            let w1 = rom_set.region("tile_w1").unwrap_or(&[]);
            (w0, w1, true)
        };
        let tile_b2 = rom_set.region("tile_b2").unwrap_or(&[]);
        let tile_rom_raw = assemble_mystwarr_tiles_raw(
            tile_w0,
            tile_w1,
            tile_b2,
            variant.tile_region_size(),
            reverse_words,
        );
        let tile_gfx = decode_mystwarr_5bpp_tiles(&tile_rom_raw);

        // Assemble K055673 sprite ROM from 4 x 16-bit interleaved word lanes (+ 5th-bit hi lane on 5bpp).
        let sp0 = rom_set.require_region("k055673_0")?;
        let sp1 = rom_set.require_region("k055673_1")?;
        let sp2 = rom_set.require_region("k055673_2")?;
        let sp3 = rom_set.require_region("k055673_3")?;
        let mut sprite_rom_raw = interleave_64_word(sp0, sp1, sp2, sp3);
        let sprite_gfx = match variant.sprite_layout() {
            K055673Layout::Gx5Bpp => {
                let size4 = sprite_rom_raw.len();
                let hi_expected = size4 / 4;
                let hi = rom_set.region("k055673_hi").unwrap_or(&[]);
                let mut hi_buf = vec![0u8; hi_expected];
                let copy_len = hi.len().min(hi_expected);
                hi_buf[..copy_len].copy_from_slice(&hi[..copy_len]);
                sprite_rom_raw.extend_from_slice(&hi_buf);
                let combined = combine_gx_5bpp_sprites(&sprite_rom_raw);
                GfxBank::decode_k055673(&combined, K055673Layout::Gx5Bpp)
            }
            layout => GfxBank::decode_k055673(&sprite_rom_raw, layout),
        };

        // Optional K053250 LVC (Metamorphic Force).
        let lvc = if variant == MystwarrVariant::Metamrph {
            let lvc_rom = rom_set.region("k053250_1").unwrap_or(&[]);
            Some(Lvc053250::new(lvc_rom, -7, 0))
        } else {
            None
        };

        // Optional K053936 ROZ tiles/maps (Dadandarn / Gaiapolis).
        let roz_tiles_rom = rom_set.region("gfx3").unwrap_or(&[]).to_vec();
        let roz_map_rom = rom_set.region("gfx4").unwrap_or(&[]).to_vec();
        let roz_gfx = match variant {
            MystwarrVariant::Dadandrn => GfxBank::decode_k051316(&roz_tiles_rom, 8),
            MystwarrVariant::Gaiapols => GfxBank::decode_k051316(&roz_tiles_rom, 4),
            _ => GfxBank { width: 16, height: 16, count: 0, granularity: 16, pixels: Vec::new() },
        };

        // Configure K056832 offsets.
        let mut k056832 = K056832::new(tile_rom_raw.len());
        let tile_offs = variant.tile_offsets();
        for (layer, &(ox, oy)) in tile_offs.iter().enumerate() {
            k056832.set_layer_offs(layer, ox, oy);
        }

        // Configure K055673 offsets & GX coordinate wrapping.
        let (sp_dx, sp_dy) = variant.sprite_offsets();
        let mut k055673 = K053247::new(variant.sprite_bpp(), sp_dx, sp_dy);
        k055673.gx_offsets = true;

        // Configure K054338 alpha inversion.
        let mut k054338 = K054338::new();
        k054338.alpha_inv = variant.alpha_invert();

        // Configure K053936 ROZ offsets and wraparound.
        let mut k053936 = match variant {
            MystwarrVariant::Dadandrn => K053936::new(-8, 0),
            MystwarrVariant::Gaiapols => K053936::new(-10, 0),
            _ => K053936::new(0, 0),
        };
        k053936.wrap = true;

        // Load factory default EEPROM if present (prevents upside-down / error boot).
        let mut eeprom = Er5911::new();
        if let Some(nv) = rom_set.region("eeprom")
            && nv.iter().any(|&b| b != 0 && b != 0xFF)
        {
            eeprom.load(nv);
        }

        Ok(Self {
            variant,
            main_rom,
            sound_rom,
            pcm_rom,
            tile_rom_raw,
            sprite_rom_raw,
            roz_tiles_rom,
            roz_map_rom,
            tile_gfx,
            sprite_gfx,
            roz_gfx,
            work_ram: vec![0; 0x8000],
            extra_ram: vec![0; 0x7800],
            spriteram: vec![0; 0x8000],
            dummy_lvc_ram: vec![0; 0x2000],
            dummy_lvc_reg: [0; 8],
            sound_ram: vec![0; 0x2000],
            sound_ext_ram1: vec![0; 0x1D0],
            sound_ext_ram2: vec![0; 0x1D0],
            palette: KonamiPalette::new(2048, KonamiPalFormat::Rgb888WordPair),
            k056832,
            k055673,
            k055555: K055555::new(),
            k054338,
            k053252: K053252::new(),
            k054000: K054000::new(),
            k053936,
            lvc,
            roz_enable: false,
            roz_rombank: 0,
            roz_clip_raw: 0,
            roz_clip_en: false,
            roz_clip_minx: 0,
            roz_clip_maxx: 0,
            roz_clip_miny: 0,
            roz_clip_maxy: 0,
            prot_data: [0; 32],
            prot_rng: 0x5A3C_91E7,
            mw_irq_control: 0,
            m68k_ipl_mask: 0,
            last_alpha_tile_mix_code: 0,
            eeprom,
            current_scanline: 0,
            frame_count: 0,
            k054321: K054321::new(),
            k054539_1: {
                let mut port = K054539Port::new();
                let gains = variant.voice_gains();
                (0..8).for_each(|ch| port.chip.set_channel_gain(ch, gains[0][ch]));
                port
            },
            k054539_2: {
                let mut port = K054539Port::new();
                let gains = variant.voice_gains();
                (0..8).for_each(|ch| port.chip.set_channel_gain(ch, gains[1][ch]));
                port
            },
            sound_ctrl: 2,
            sound_nmi_pending: false,
            sound_irq_pending: false,
            input: FrameInput::default(),
        })
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.extra_ram.fill(0);
        self.spriteram.fill(0);
        self.dummy_lvc_ram.fill(0);
        self.dummy_lvc_reg = [0; 8];
        self.sound_ram.fill(0);
        self.sound_ext_ram1.fill(0);
        self.sound_ext_ram2.fill(0);
        self.palette.reset();
        self.k056832.reset();
        self.k055673.reset();
        self.k055555.reset();
        self.k054338.reset();
        self.k054338.alpha_inv = self.variant.alpha_invert();
        self.k053252.reset();
        self.k054000.reset();
        self.k053936.reset();
        self.k053936.wrap = true;
        if let Some(lvc) = &mut self.lvc {
            lvc.reset();
        }
        self.roz_enable = false;
        self.roz_rombank = 0;
        self.roz_clip_raw = 0;
        self.roz_clip_en = false;
        self.roz_clip_minx = 0;
        self.roz_clip_maxx = 0;
        self.roz_clip_miny = 0;
        self.roz_clip_maxy = 0;
        self.prot_data = [0; 32];
        self.prot_rng = 0x5A3C_91E7;
        self.mw_irq_control = 0;
        self.m68k_ipl_mask = 0;
        self.last_alpha_tile_mix_code = 0;
        self.eeprom.reset_bus();
        self.current_scanline = 0;
        self.frame_count = 0;
        self.k054321.reset();
        self.k054539_1.reset();
        self.k054539_2.reset();
        self.sound_ctrl = 2;
        self.sound_nmi_pending = false;
        self.sound_irq_pending = false;
    }

    // -----------------------------------------------------------------------
    // Input Port Helpers
    // -----------------------------------------------------------------------

    #[inline]
    fn test_pressed(&self) -> bool {
        self.input.service_active || self.input.pads[0].has(ArcadePad::TEST)
    }

    #[inline]
    fn read_in0(&self) -> u8 {
        let mut v = 0xFFu8;
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if self.input.pads[2].has(ArcadePad::COIN) {
            v &= !0x04;
        }
        if self.input.pads[3].has(ArcadePad::COIN) {
            v &= !0x08;
        }
        if self.input.pads[0].has(ArcadePad::SERVICE) {
            v &= !0x10;
        }
        if self.input.pads[1].has(ArcadePad::SERVICE) {
            v &= !0x20;
        }
        v
    }

    #[inline]
    fn read_in1(&self) -> u8 {
        let do_bit = u8::from(self.eeprom.do_read());
        let rdy_bit = u8::from(self.eeprom.ready_read()) << 1;
        let test = self.test_pressed();
        match self.variant {
            MystwarrVariant::Mystwarr => {
                // bit 2 = !test, bit 3 = 0 (critical), bit 4 = 0 (stereo),
                // bit 5 = 0x20 (common coin), bit 6 = 0x00 (4P), bit 7 = 0x80.
                let mut v = 0xA4u8 | do_bit | rdy_bit;
                if test {
                    v &= !0x04;
                }
                v
            }
            MystwarrVariant::Metamrph => {
                // bit 2 = 0, bit 3 = !test, bit 4 = 0 (stereo),
                // bit 5 = 0x20 (common coin), bit 6 = 0x00 (4P), bit 7 = 0x80.
                let mut v = 0xA8u8 | do_bit | rdy_bit;
                if test {
                    v &= !0x08;
                }
                v
            }
            MystwarrVariant::Viostorm => {
                // bit 2 = 0, bit 3 = !test, bit 4 = 0 (stereo), bit 5 = 0x20 (flip off),
                // bit 6 = 0x40 (common coin), bit 7 = 0x00 (3P).
                let mut v = 0x68u8 | do_bit | rdy_bit;
                if test {
                    v &= !0x08;
                }
                v
            }
            MystwarrVariant::Dadandrn | MystwarrVariant::Gaiapols => {
                // bit 2 = 0, bit 3 = !test, bit 4 = 0 (stereo), bit 5 = 0x20 (flip off),
                // bits 6..7 = 0xC0.
                let mut v = 0xE8u8 | do_bit | rdy_bit;
                if test {
                    v &= !0x08;
                }
                v
            }
            MystwarrVariant::Martchmp => {
                // bit 2 = !test, bit 3 = 0 (critical!), bit 4 = 0 (stereo),
                // bit 5 = 0x20 (flip off), bits 6..7 = 0xC0.
                let mut v = 0xE4u8 | do_bit | rdy_bit;
                if test {
                    v &= !0x04;
                }
                v
            }
        }
    }

    #[inline]
    fn read_player_pair(&self, lo_idx: usize, hi_idx: usize) -> u16 {
        let lo = konami16_player_byte(self.input.pads[lo_idx], true, true);
        let hi = konami16_player_byte(self.input.pads[hi_idx], true, true);
        (u16::from(hi) << 8) | u16::from(lo)
    }

    // -----------------------------------------------------------------------
    // Scattered Sprite RAM Access
    // -----------------------------------------------------------------------

    #[inline]
    fn scattered_sprite_r(&self, word_offset: usize) -> u16 {
        if (word_offset & 0x0078) != 0 {
            self.spriteram[word_offset & 0x7FFF]
        } else {
            let idx = (word_offset & 0x0007) | ((word_offset & 0x7F80) >> 4);
            self.k055673.ram_word_r(idx)
        }
    }

    #[inline]
    fn scattered_sprite_w(&mut self, word_offset: usize, data: u16, mem_mask: u16) {
        if (word_offset & 0x0078) != 0 {
            let slot = &mut self.spriteram[word_offset & 0x7FFF];
            *slot = (*slot & !mem_mask) | (data & mem_mask);
        } else {
            let idx = (word_offset & 0x0007) | ((word_offset & 0x7F80) >> 4);
            self.k055673.ram_word_w(idx, data, mem_mask);
        }
    }

    #[inline]
    fn martchmp_sprite_r(&self, word_offset: usize) -> u16 {
        if (word_offset & 0x0018) != 0 {
            self.spriteram[word_offset & 0x1FFF]
        } else {
            let idx = (word_offset & 0x0007) | ((word_offset & 0x1FE0) >> 2);
            self.k055673.ram_word_r(idx)
        }
    }

    #[inline]
    fn martchmp_sprite_w(&mut self, word_offset: usize, data: u16, mem_mask: u16) {
        if (word_offset & 0x0018) != 0 {
            let slot = &mut self.spriteram[word_offset & 0x1FFF];
            *slot = (*slot & !mem_mask) | (data & mem_mask);
        } else {
            let idx = (word_offset & 0x0007) | ((word_offset & 0x1FE0) >> 2);
            self.k055673.ram_word_w(idx, data, mem_mask);
        }
    }

    // -----------------------------------------------------------------------
    // K053936 ROZ Helpers (Dadandarn / Gaiapolis)
    // -----------------------------------------------------------------------

    fn ddd_053936_clip_w(&mut self, word_offset: usize, data: u16, mem_mask: u16) {
        if word_offset == 1 {
            if (mem_mask & 0xFF00) != 0 {
                self.roz_clip_en = (data & 0x0100) != 0;
            }
        } else {
            let old = self.roz_clip_raw;
            self.roz_clip_raw = (self.roz_clip_raw & !mem_mask) | (data & mem_mask);
            if self.roz_clip_raw != old {
                let clip_x = i32::from(self.roz_clip_raw & 0x003F);
                let clip_y = i32::from((self.roz_clip_raw & 0x0FC0) >> 6);
                let size_x = match (self.roz_clip_raw & 0x3000) >> 12 {
                    3 => 1,
                    2 => 2,
                    _ => 4,
                };
                let size_y = match (self.roz_clip_raw & 0xC000) >> 14 {
                    3 => 1,
                    2 => 2,
                    _ => 4,
                };
                self.roz_clip_minx = clip_x << 7;
                self.roz_clip_maxx = ((clip_x + size_x) << 7) - 1;
                self.roz_clip_miny = clip_y << 7;
                self.roz_clip_maxy = ((clip_y + size_y) << 7) - 1;
            }
        }
    }

    #[inline]
    fn roz_tilerom_0_r(&self, word_offset: usize) -> u16 {
        let len = self.roz_map_rom.len();
        if len == 0 {
            return 0;
        }
        let (base1, base2) = match self.variant {
            MystwarrVariant::Gaiapols => (0x20000usize, 0x60000usize),
            _ => (0x00000usize, 0x40000usize),
        };
        let b1 = self.roz_map_rom[(base1 + word_offset) % len];
        let b2 = self.roz_map_rom[(base2 + word_offset) % len];
        (u16::from(b1) << 8) | u16::from(b2)
    }

    #[inline]
    fn roz_tilerom_1_r(&self, word_offset: usize) -> u16 {
        let len = self.roz_map_rom.len();
        if len == 0 {
            return 0;
        }
        u16::from(self.roz_map_rom[(word_offset >> 1) % len])
    }

    #[inline]
    fn roz_tilerom_2_r(&self, word_offset: usize) -> u16 {
        let len = self.roz_tiles_rom.len();
        if len == 0 {
            return 0;
        }
        let off = word_offset + self.roz_rombank * 0x10_0000;
        let idx = match self.variant {
            MystwarrVariant::Gaiapols => (off >> 1) % len,
            _ => off % len,
        };
        u16::from(self.roz_tiles_rom[idx]) << 8
    }

    // -----------------------------------------------------------------------
    // K055550 & K053990 Protection Handlers (from MAME konamigx_m.cpp)
    // -----------------------------------------------------------------------

    #[inline]
    fn next_rand_u8(&mut self) -> u16 {
        self.prot_rng = self.prot_rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((self.prot_rng >> 24) & 0xFF) as u16
    }

    fn k055550_write(&mut self, word_offset: usize, data: u16, mem_mask: u16) {
        let idx = word_offset & 0x1F;
        self.prot_data[idx] = (self.prot_data[idx] & !mem_mask) | (data & mem_mask);

        if idx == 0 && (mem_mask & 0xFF00) != 0 {
            match (data >> 8) as u8 {
                0x97 | 0x9F => {
                    // memset()
                    let adr = (u32::from(self.prot_data[7]) << 16) | u32::from(self.prot_data[8]);
                    let bsize =
                        (u32::from(self.prot_data[10]) << 16) | u32::from(self.prot_data[11]);
                    let count = u32::from(self.prot_data[0] & 0xFF) + 1;
                    let fill_val = self.prot_data[13];
                    let total = bsize.saturating_mul(count).min(0x20_0000);
                    let mut i = 0u32;
                    while i < total {
                        self.main_write_word_raw(adr.wrapping_add(i), fill_val, 0xFFFF);
                        i += 2;
                    }
                }
                0x98 => {
                    // strided dword memcpy (8-byte src stride -> 4-byte dst stride)
                    let dst = (u32::from(self.prot_data[7]) << 16) | u32::from(self.prot_data[8]);
                    let src = (u32::from(self.prot_data[2]) << 16) | u32::from(self.prot_data[3]);
                    let count = (((u32::from(self.prot_data[10]) << 16)
                        | u32::from(self.prot_data[11]))
                        >> 2)
                        .min(0x10_0000);
                    for x in 0..count {
                        let s = src.wrapping_add(x * 8);
                        let d = dst.wrapping_add(x * 4);
                        let hi = self.main_read_word_raw(s);
                        let lo = self.main_read_word_raw(s.wrapping_add(2));
                        self.main_write_word_raw(d, hi, 0xFFFF);
                        self.main_write_word_raw(d.wrapping_add(2), lo, 0xFFFF);
                    }
                }
                0xA0 => {
                    // 3D AABB collision table update (Violent Storm)
                    let count = u32::from(self.prot_data[0] & 0xFF);
                    let skip = u32::from(self.prot_data[1] >> 7);
                    let adr = (u32::from(self.prot_data[2]) << 16) | u32::from(self.prot_data[3]);
                    let bsize = (u32::from(self.prot_data[5]) << 16) | u32::from(self.prot_data[6]);
                    if bsize == 0 || count == 0 {
                        return;
                    }
                    let srcend = adr.wrapping_add(bsize.saturating_mul(count));
                    let tgtend = srcend.wrapping_add(bsize);
                    let mut src = adr;
                    while src < srcend {
                        let cx1 = i32::from(self.main_read_word_raw(src) as i16);
                        let sx1 = i32::from(self.main_read_word_raw(src + 2) as i16);
                        let wx1 = i32::from(self.main_read_word_raw(src + 4) as i16);
                        let cy1 = i32::from(self.main_read_word_raw(src + 6) as i16);
                        let sy1 = i32::from(self.main_read_word_raw(src + 8) as i16);
                        let wy1 = i32::from(self.main_read_word_raw(src + 10) as i16);
                        let cz1 = i32::from(self.main_read_word_raw(src + 12) as i16);
                        let sz1 = i32::from(self.main_read_word_raw(src + 14) as i16);
                        let wz1 = i32::from(self.main_read_word_raw(src + 16) as i16);

                        let mut hit_ptr = src.wrapping_add(skip);
                        let mut tgt = src.wrapping_add(bsize);
                        let mut clr = hit_ptr;
                        while clr < tgt {
                            self.main_write_byte_raw(clr, 0);
                            clr = clr.wrapping_add(1);
                        }
                        while tgt < tgtend {
                            let c2x = i32::from(self.main_read_word_raw(tgt) as i16);
                            let s2x = i32::from(self.main_read_word_raw(tgt + 2) as i16);
                            let w2x = i32::from(self.main_read_word_raw(tgt + 4) as i16);
                            if ((cx1 + sx1) - (c2x + s2x)).abs() < wx1 + w2x {
                                let c2y = i32::from(self.main_read_word_raw(tgt + 6) as i16);
                                let s2y = i32::from(self.main_read_word_raw(tgt + 8) as i16);
                                let w2y = i32::from(self.main_read_word_raw(tgt + 10) as i16);
                                if ((cy1 + sy1) - (c2y + s2y)).abs() < wy1 + w2y {
                                    let c2z = i32::from(self.main_read_word_raw(tgt + 12) as i16);
                                    let s2z = i32::from(self.main_read_word_raw(tgt + 14) as i16);
                                    let w2z = i32::from(self.main_read_word_raw(tgt + 16) as i16);
                                    if ((cz1 + sz1) - (c2z + s2z)).abs() < wz1 + w2z {
                                        self.main_write_byte_raw(hit_ptr, 0x80);
                                    }
                                }
                            }
                            hit_ptr = hit_ptr.wrapping_add(1);
                            tgt = tgt.wrapping_add(bsize);
                        }
                        src = src.wrapping_add(bsize);
                    }
                }
                0xC0 => {
                    // Homing vector angle calculation (Violent Storm)
                    let dx = i32::from(self.prot_data[0x0C] as i16);
                    let dy = i32::from(self.prot_data[0x0D] as i16);
                    let res = if dx != 0 {
                        if dy != 0 {
                            let mut angle = ((f64::from(dy) / f64::from(dx)).atan() * 128.0
                                / std::f64::consts::PI)
                                as i32;
                            if dx < 0 {
                                angle += 128;
                            }
                            ((angle - 0x40) & 0xFF) as u16
                        } else if dx > 0 {
                            0xC0
                        } else {
                            0x40
                        }
                    } else if dy > 0 {
                        0x00
                    } else if dy < 0 {
                        0x80
                    } else {
                        self.next_rand_u8()
                    };
                    self.prot_data[0x10] = res;
                }
                _ => {}
            }
        }
    }

    fn k053990_martchmp_write(&mut self, word_offset: usize, data: u16, mem_mask: u16) {
        let idx = word_offset & 0x1F;
        self.prot_data[idx] = (self.prot_data[idx] & !mem_mask) | (data & mem_mask);

        if idx == 0x0C && (mem_mask & 0xFF00) != 0 {
            let mode = ((self.prot_data[0x0D] << 8) & 0xFF00) | (self.prot_data[0x0F] & 0x00FF);
            match mode {
                0xFFFF | 0xFF00 => {
                    let elem_size: u32 = if mode == 0xFFFF { 2 } else { 1 };
                    let mut src_addr = u32::from(self.prot_data[0x00])
                        | ((u32::from(self.prot_data[0x01]) << 16) & 0xFF_0000);
                    let mut dst_addr = u32::from(self.prot_data[0x02])
                        | ((u32::from(self.prot_data[0x03]) << 16) & 0xFF_0000);
                    let mut src_count = u32::from(self.prot_data[0x08] >> 8);
                    let mut src_skip = u32::from(self.prot_data[0x0A] & 0xFF);
                    let mut dst_skip = u32::from(self.prot_data[0x0B] & 0xFF);
                    if (self.prot_data[0x08] & 0xFF) == 2 {
                        src_count <<= 1;
                    }
                    src_skip += elem_size;
                    dst_skip += elem_size;
                    if elem_size == 1 {
                        for _ in 0..src_count {
                            let b = self.main_read_byte_raw(src_addr);
                            self.main_write_byte_raw(dst_addr, b);
                            src_addr = src_addr.wrapping_add(src_skip);
                            dst_addr = dst_addr.wrapping_add(dst_skip);
                        }
                    } else {
                        for _ in 0..src_count {
                            let w = self.main_read_word_raw(src_addr);
                            self.main_write_word_raw(dst_addr, w, 0xFFFF);
                            src_addr = src_addr.wrapping_add(src_skip);
                            dst_addr = dst_addr.wrapping_add(dst_skip);
                        }
                    }
                }
                0x00FF => {
                    let mut src_addr = u32::from(self.prot_data[0x00])
                        | ((u32::from(self.prot_data[0x01]) << 16) & 0xFF_0000);
                    let src_skip = u32::from(self.prot_data[0x01] >> 8);
                    let mut dst_addr = u32::from(self.prot_data[0x02])
                        | ((u32::from(self.prot_data[0x03]) << 16) & 0xFF_0000);
                    let dst_skip = u32::from(self.prot_data[0x03] >> 8);
                    let mut mod_addr = u32::from(self.prot_data[0x04])
                        | ((u32::from(self.prot_data[0x05]) << 16) & 0xFF_0000);
                    let mod_skip = u32::from(self.prot_data[0x05] >> 8);
                    let mod_offs = u32::from(self.prot_data[0x08] & 0xFF) << 1;

                    src_addr = src_addr.wrapping_add(mod_offs);
                    dst_addr = dst_addr.wrapping_add(mod_offs);
                    for _ in 0..0x100 {
                        let mod_val = self.main_read_word_raw(mod_addr);
                        mod_addr = mod_addr.wrapping_add(mod_skip);
                        let src_val = self.main_read_word_raw(src_addr);
                        src_addr = src_addr.wrapping_add(src_skip);
                        self.main_write_word_raw(dst_addr, src_val.wrapping_add(mod_val), 0xFFFF);
                        dst_addr = dst_addr.wrapping_add(dst_skip);
                    }
                }
                _ => {}
            }
        }
    }

    // -----------------------------------------------------------------------
    // Main 68000 Memory Bus Dispatch (per-variant address maps)
    // -----------------------------------------------------------------------

    #[inline]
    fn rom_word_r(&self, addr: u32) -> u16 {
        let a = (addr & !1) as usize;
        if a + 1 < self.main_rom.len() {
            u16::from_be_bytes([self.main_rom[a], self.main_rom[a + 1]])
        } else {
            0xFFFF
        }
    }

    fn main_read_word_raw(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match self.variant {
            MystwarrVariant::Mystwarr => match a {
                0x00_0000..=0x1F_FFFE => self.rom_word_r(a),
                0x20_0000..=0x20_FFFE => self.work_ram[((a - 0x20_0000) >> 1) as usize],
                0x40_0000..=0x40_FFFE => self.scattered_sprite_r(((a - 0x40_0000) >> 1) as usize),
                0x48_2000..=0x48_200E => self
                    .k055673
                    .k055673_rom_word_r(((a - 0x48_2000) >> 1) as usize, &self.sprite_rom_raw),
                0x49_2000 => 0,
                0x49_4000 => self.read_player_pair(0, 1),
                0x49_4002 => self.read_player_pair(2, 3),
                0x49_6000 => u16::from(self.read_in0()),
                0x49_6002 => u16::from(self.read_in1()),
                0x49_8000..=0x49_801E => {
                    u16::from(self.k054321.main_read(((a - 0x49_8000) >> 1) as usize))
                }
                0x49_C000..=0x49_C01E => u16::from(
                    self.k053252.read(((a - 0x49_C000) >> 1) as usize, self.current_scanline),
                ),
                0x60_0000..=0x60_3FFE => self.k056832.ram_word_r(((a - 0x60_0000) >> 1) as usize),
                0x68_0000..=0x68_3FFE => {
                    self.k056832.mw_rom_word_r(((a - 0x68_0000) >> 1) as usize, &self.tile_rom_raw)
                }
                0x70_0000..=0x70_1FFE => self.palette.read_u16(((a - 0x70_0000) >> 1) as usize),
                _ => 0,
            },
            MystwarrVariant::Viostorm | MystwarrVariant::Metamrph => match a {
                0x00_0000..=0x1F_FFFE => self.rom_word_r(a),
                0x20_0000..=0x20_FFFE => self.work_ram[((a - 0x20_0000) >> 1) as usize],
                0x21_0000..=0x21_0FFE => self.k055673.ram_word_r(((a - 0x21_0000) >> 1) as usize),
                0x21_1000..=0x21_FFFE => self.extra_ram[((a - 0x21_1000) >> 1) as usize],
                0x24_4000..=0x24_400E => self
                    .k055673
                    .k055673_rom_word_r(((a - 0x24_4000) >> 1) as usize, &self.sprite_rom_raw),
                0x24_C000..=0x24_FFFE => {
                    let off = ((a - 0x24_C000) >> 1) as usize;
                    if let Some(lvc) = &self.lvc { lvc.ram_r(off) } else { self.dummy_lvc_ram[off] }
                }
                0x25_0000..=0x25_000E => {
                    let off = ((a - 0x25_0000) >> 1) as usize;
                    if let Some(lvc) = &self.lvc {
                        lvc.reg_r(off)
                    } else {
                        self.dummy_lvc_reg[off & 7]
                    }
                }
                0x25_C000..=0x25_C03E if self.variant == MystwarrVariant::Viostorm => {
                    self.prot_data[(((a - 0x25_C000) >> 1) as usize) & 0x1F]
                }
                0x26_0000..=0x26_001E => u16::from(
                    self.k053252.read(((a - 0x26_0000) >> 1) as usize, self.current_scanline),
                ),
                0x26_8000..=0x26_801E => {
                    u16::from(self.k054321.main_read(((a - 0x26_8000) >> 1) as usize))
                }
                0x27_4000 => self.read_player_pair(0, 2), // P1_P3
                0x27_4002 => self.read_player_pair(1, 3), // P2_P4
                0x27_8000 => u16::from(self.read_in0()),
                0x27_8002 => u16::from(self.read_in1()),
                0x27_C000 => 0, // watchdog
                0x30_0000..=0x30_7FFE => self.k056832.ram_word_r(((a - 0x30_0000) >> 1) as usize),
                0x31_0000..=0x31_1FFE => {
                    self.k056832.mw_rom_word_r(((a - 0x31_0000) >> 1) as usize, &self.tile_rom_raw)
                }
                0x32_0000..=0x32_1FFE => {
                    if let Some(lvc) = &self.lvc {
                        lvc.rom_r(((a - 0x32_0000) >> 1) as usize)
                    } else {
                        0
                    }
                }
                0x33_0000..=0x33_1FFE => self.palette.read_u16(((a - 0x33_0000) >> 1) as usize),
                _ => 0,
            },
            MystwarrVariant::Dadandrn | MystwarrVariant::Gaiapols => match a {
                0x00_0000..=0x2F_FFFE => self.rom_word_r(a),
                0x40_0000..=0x40_FFFE => self.scattered_sprite_r(((a - 0x40_0000) >> 1) as usize),
                0x41_0000..=0x41_3FFE => self.k056832.ram_word_r(((a - 0x41_0000) >> 1) as usize),
                0x42_0000..=0x42_1FFE => self.palette.read_u16(((a - 0x42_0000) >> 1) as usize),
                0x44_0000..=0x44_3FFE => {
                    self.k056832.mw_rom_word_r(((a - 0x44_0000) >> 1) as usize, &self.tile_rom_raw)
                }
                0x45_0000..=0x45_000E => self
                    .k055673
                    .k055673_rom_word_r(((a - 0x45_0000) >> 1) as usize, &self.sprite_rom_raw),
                0x47_0000..=0x47_0FFE => self.k053936.linectrl_r(((a - 0x47_0000) >> 1) as usize),
                0x48_6000..=0x48_601E => u16::from(
                    self.k053252.read(((a - 0x48_6000) >> 1) as usize, self.current_scanline),
                ),
                0x48_A000..=0x48_A01E => {
                    // K054321 is on high byte (umask16(0xFF00))!
                    u16::from(self.k054321.main_read(((a - 0x48_A000) >> 1) as usize)) << 8
                }
                0x48_E000 => {
                    let mut hi = self.read_in0();
                    if self.test_pressed() {
                        hi &= !0x08;
                    }
                    let lo = konami16_player_byte(self.input.pads[0], true, true);
                    (u16::from(hi) << 8) | u16::from(lo)
                }
                0x48_E020 => {
                    let hi = self.read_in1();
                    let lo = konami16_player_byte(self.input.pads[1], true, true);
                    (u16::from(hi) << 8) | u16::from(lo)
                }
                0x60_0000..=0x60_FFFE => self.work_ram[((a - 0x60_0000) >> 1) as usize],
                0x66_0000..=0x66_003E if self.variant == MystwarrVariant::Gaiapols => {
                    u16::from(self.k054000.read(((a - 0x66_0000) >> 1) as usize))
                }
                0x68_0000..=0x68_003E if self.variant == MystwarrVariant::Dadandrn => {
                    self.prot_data[(((a - 0x68_0000) >> 1) as usize) & 0x1F]
                }
                0x80_0000..=0x87_FFFE => self.roz_tilerom_0_r(((a - 0x80_0000) >> 1) as usize),
                0xA0_0000..=0xA7_FFFE => self.roz_tilerom_1_r(((a - 0xA0_0000) >> 1) as usize),
                0xC0_0000..=0xDF_FFFE => self.roz_tilerom_2_r(((a - 0xC0_0000) >> 1) as usize),
                _ => 0,
            },
            MystwarrVariant::Martchmp => match a {
                0x00_0000..=0x0F_FFFE | 0x30_0000..=0x3F_FFFE => self.rom_word_r(a),
                0x10_0000..=0x10_FFFE => self.work_ram[((a - 0x10_0000) >> 1) as usize],
                0x40_2000..=0x40_200E => self
                    .k055673
                    .k055673_rom_word_r(((a - 0x40_2000) >> 1) as usize, &self.sprite_rom_raw),
                0x41_2000 => 0, // mccontrol_r
                0x41_4000 => self.read_player_pair(0, 1),
                0x41_4002 => self.read_player_pair(2, 3),
                0x41_6000 => u16::from(self.read_in0()),
                0x41_6002 => u16::from(self.read_in1()),
                0x41_8000..=0x41_801E => {
                    u16::from(self.k054321.main_read(((a - 0x41_8000) >> 1) as usize))
                }
                0x41_C000..=0x41_C01E => u16::from(
                    self.k053252.read(((a - 0x41_C000) >> 1) as usize, self.current_scanline),
                ),
                0x48_0000..=0x48_3FFE => self.martchmp_sprite_r(((a - 0x48_0000) >> 1) as usize),
                0x60_0000..=0x60_1FFE => self.palette.read_u16(((a - 0x60_0000) >> 1) as usize),
                0x68_0000..=0x68_3FFE => self.k056832.ram_word_r(((a - 0x68_0000) >> 1) as usize),
                0x70_0000..=0x70_3FFE => {
                    self.k056832.mw_rom_word_r(((a - 0x70_0000) >> 1) as usize, &self.tile_rom_raw)
                }
                _ => 0,
            },
        }
    }

    fn main_read_byte_raw(&mut self, addr: u32) -> u8 {
        let word = self.main_read_word_raw(addr & !1);
        if (addr & 1) == 0 { (word >> 8) as u8 } else { word as u8 }
    }

    fn main_write_byte_raw(&mut self, addr: u32, val: u8) {
        if (addr & 1) == 0 {
            self.main_write_word_raw(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.main_write_word_raw(addr & !1, u16::from(val), 0x00FF);
        }
    }

    fn main_write_word_raw(&mut self, addr: u32, data: u16, mem_mask: u16) {
        let a = addr & 0x00FF_FFFE;
        let write_k53246 = |k53246: &mut K053247, base: u32| {
            let byte_off = (a - base) as usize;
            if (mem_mask & 0xFF00) != 0 {
                k53246.k053246_w(byte_off, (data >> 8) as u8);
            }
            if (mem_mask & 0x00FF) != 0 {
                k53246.k053246_w(byte_off + 1, data as u8);
            }
        };

        match self.variant {
            MystwarrVariant::Mystwarr => match a {
                0x20_0000..=0x20_FFFE => {
                    let slot = &mut self.work_ram[((a - 0x20_0000) >> 1) as usize];
                    *slot = (*slot & !mem_mask) | (data & mem_mask);
                }
                0x40_0000..=0x40_FFFE => {
                    self.scattered_sprite_w(((a - 0x40_0000) >> 1) as usize, data, mem_mask);
                }
                0x48_0000..=0x48_00FE => {
                    self.k055555.write_word(((a - 0x48_0000) >> 1) as usize, data, mem_mask);
                }
                0x48_2010..=0x48_201E => {
                    self.k055673.k055673_reg_w(((a - 0x48_2010) >> 1) as usize, data, mem_mask);
                }
                0x48_4000..=0x48_4006 => write_k53246(&mut self.k055673, 0x48_4000),
                0x48_A000..=0x48_A01E => {
                    self.k054338.write_word(((a - 0x48_A000) >> 1) as usize, data, mem_mask);
                }
                0x48_C000..=0x48_C03E => {
                    self.k056832.word_w(((a - 0x48_C000) >> 1) as usize, data, mem_mask);
                }
                0x49_0000 => {
                    if (mem_mask & 0xFF00) != 0 {
                        self.eeprom.write_lines(
                            (data & 0x0200) != 0,
                            (data & 0x0400) != 0,
                            (data & 0x0100) != 0,
                        );
                    }
                }
                0x49_8000..=0x49_801E => {
                    if (mem_mask & 0x00FF) != 0 {
                        self.k054321.main_write(((a - 0x49_8000) >> 1) as usize, data as u8);
                    }
                }
                0x49_A000 => self.sound_irq_pending = true,
                0x49_C000..=0x49_C01E => {
                    if (mem_mask & 0x00FF) != 0 {
                        self.k053252.write(((a - 0x49_C000) >> 1) as usize, data as u8);
                    }
                }
                0x49_E000..=0x49_E006 => {
                    let off = ((a - 0x49_E000) >> 1) as usize;
                    self.k056832.b_word_w(off, data, mem_mask);
                    if off == 3 && (mem_mask & 0x00FF) != 0 {
                        self.mw_irq_control = data as u8;
                    }
                }
                0x60_0000..=0x60_3FFE => {
                    self.k056832.ram_word_w(((a - 0x60_0000) >> 1) as usize, data, mem_mask);
                }
                0x70_0000..=0x70_1FFE => {
                    self.palette.write_u16(((a - 0x70_0000) >> 1) as usize, data, mem_mask);
                }
                _ => {}
            },
            MystwarrVariant::Viostorm | MystwarrVariant::Metamrph => match a {
                0x20_0000..=0x20_FFFE => {
                    let slot = &mut self.work_ram[((a - 0x20_0000) >> 1) as usize];
                    *slot = (*slot & !mem_mask) | (data & mem_mask);
                }
                0x21_0000..=0x21_0FFE => {
                    self.k055673.ram_word_w(((a - 0x21_0000) >> 1) as usize, data, mem_mask);
                }
                0x21_1000..=0x21_FFFE => {
                    let slot = &mut self.extra_ram[((a - 0x21_1000) >> 1) as usize];
                    *slot = (*slot & !mem_mask) | (data & mem_mask);
                }
                0x24_0000..=0x24_0006 => write_k53246(&mut self.k055673, 0x24_0000),
                0x24_4010..=0x24_401E => {
                    self.k055673.k055673_reg_w(((a - 0x24_4010) >> 1) as usize, data, mem_mask);
                }
                0x24_C000..=0x24_FFFE => {
                    let off = ((a - 0x24_C000) >> 1) as usize;
                    if let Some(lvc) = &mut self.lvc {
                        lvc.ram_w(off, data, mem_mask);
                    } else {
                        let slot = &mut self.dummy_lvc_ram[off];
                        *slot = (*slot & !mem_mask) | (data & mem_mask);
                    }
                }
                0x25_0000..=0x25_000E => {
                    let off = ((a - 0x25_0000) >> 1) as usize;
                    let fc = self.frame_count;
                    if let Some(lvc) = &mut self.lvc {
                        lvc.reg_w(off, data, mem_mask, fc);
                    } else {
                        let slot = &mut self.dummy_lvc_reg[off & 7];
                        *slot = (*slot & !mem_mask) | (data & mem_mask);
                    }
                }
                0x25_4000..=0x25_401E => {
                    self.k054338.write_word(((a - 0x25_4000) >> 1) as usize, data, mem_mask);
                }
                0x25_8000..=0x25_80FE => {
                    self.k055555.write_word(((a - 0x25_8000) >> 1) as usize, data, mem_mask);
                }
                0x25_C000..=0x25_C03E if self.variant == MystwarrVariant::Viostorm => {
                    self.k055550_write(((a - 0x25_C000) >> 1) as usize, data, mem_mask);
                }
                0x26_0000..=0x26_001E => {
                    if (mem_mask & 0x00FF) != 0 {
                        self.k053252.write(((a - 0x26_0000) >> 1) as usize, data as u8);
                    }
                }
                0x26_4000 => self.sound_irq_pending = true,
                0x26_8000..=0x26_801E => {
                    if (mem_mask & 0x00FF) != 0 {
                        self.k054321.main_write(((a - 0x26_8000) >> 1) as usize, data as u8);
                    }
                }
                0x26_C000..=0x26_C006 => {
                    self.k056832.b_word_w(((a - 0x26_C000) >> 1) as usize, data, mem_mask);
                }
                0x27_0000..=0x27_003E => {
                    self.k056832.word_w(((a - 0x27_0000) >> 1) as usize, data, mem_mask);
                }
                0x27_C000 => {
                    if (mem_mask & 0x00FF) != 0 {
                        self.eeprom.write_lines(
                            (data & 0x02) != 0,
                            (data & 0x04) != 0,
                            (data & 0x01) != 0,
                        );
                    }
                }
                0x30_0000..=0x30_7FFE => {
                    self.k056832.ram_word_w(((a - 0x30_0000) >> 1) as usize, data, mem_mask);
                }
                0x33_0000..=0x33_1FFE => {
                    self.palette.write_u16(((a - 0x33_0000) >> 1) as usize, data, mem_mask);
                }
                _ => {}
            },
            MystwarrVariant::Dadandrn | MystwarrVariant::Gaiapols => match a {
                0x40_0000..=0x40_FFFE => {
                    self.scattered_sprite_w(((a - 0x40_0000) >> 1) as usize, data, mem_mask);
                }
                0x41_0000..=0x41_3FFE => {
                    self.k056832.ram_word_w(((a - 0x41_0000) >> 1) as usize, data, mem_mask);
                }
                0x42_0000..=0x42_1FFE => {
                    self.palette.write_u16(((a - 0x42_0000) >> 1) as usize, data, mem_mask);
                }
                0x43_0000..=0x43_0006 => write_k53246(&mut self.k055673, 0x43_0000),
                0x45_0010..=0x45_001E => {
                    self.k055673.k055673_reg_w(((a - 0x45_0010) >> 1) as usize, data, mem_mask);
                }
                0x46_0000..=0x46_001E => {
                    self.k053936.ctrl_w(((a - 0x46_0000) >> 1) as usize, data, mem_mask);
                }
                0x47_0000..=0x47_0FFE => {
                    self.k053936.linectrl_w(((a - 0x47_0000) >> 1) as usize, data, mem_mask);
                }
                0x48_0000..=0x48_003E => {
                    self.k056832.word_w(((a - 0x48_0000) >> 1) as usize, data, mem_mask);
                }
                0x48_2000..=0x48_2006 => {
                    self.k056832.b_word_w(((a - 0x48_2000) >> 1) as usize, data, mem_mask);
                }
                0x48_4000..=0x48_4002 => {
                    self.ddd_053936_clip_w(((a - 0x48_4000) >> 1) as usize, data, mem_mask);
                }
                0x48_6000..=0x48_601E => {
                    if (mem_mask & 0x00FF) != 0 {
                        self.k053252.write(((a - 0x48_6000) >> 1) as usize, data as u8);
                    }
                }
                0x48_8000..=0x48_80FE => {
                    self.k055555.write_word(((a - 0x48_8000) >> 1) as usize, data, mem_mask);
                }
                0x48_A000..=0x48_A01E => {
                    // K054321 on high byte (umask16(0xFF00))!
                    if (mem_mask & 0xFF00) != 0 {
                        self.k054321.main_write(((a - 0x48_A000) >> 1) as usize, (data >> 8) as u8);
                    }
                }
                0x48_C000..=0x48_C01E => {
                    self.k054338.write_word(((a - 0x48_C000) >> 1) as usize, data, mem_mask);
                }
                0x60_0000..=0x60_FFFE => {
                    let slot = &mut self.work_ram[((a - 0x60_0000) >> 1) as usize];
                    *slot = (*slot & !mem_mask) | (data & mem_mask);
                }
                0x66_0000..=0x66_003E if self.variant == MystwarrVariant::Gaiapols => {
                    if (mem_mask & 0x00FF) != 0 {
                        self.k054000.write(((a - 0x66_0000) >> 1) as usize, data as u8);
                    }
                }
                0x68_0000..=0x68_003E if self.variant == MystwarrVariant::Dadandrn => {
                    self.k055550_write(((a - 0x68_0000) >> 1) as usize, data, mem_mask);
                }
                0x6A_0000 => {
                    if (mem_mask & 0x00FF) != 0 {
                        self.eeprom.write_lines(
                            (data & 0x02) != 0,
                            (data & 0x04) != 0,
                            (data & 0x01) != 0,
                        );
                    }
                }
                0x6C_0000 => {
                    if (mem_mask & 0xFF00) != 0 {
                        self.roz_enable = (data & 0x0100) != 0;
                        self.roz_rombank = usize::from((data & 0xC000) >> 14);
                    }
                }
                0x6E_0000 => self.sound_irq_pending = true,
                _ => {}
            },
            MystwarrVariant::Martchmp => match a {
                0x10_0000..=0x10_FFFE => {
                    let slot = &mut self.work_ram[((a - 0x10_0000) >> 1) as usize];
                    *slot = (*slot & !mem_mask) | (data & mem_mask);
                }
                0x40_0000..=0x40_00FE => {
                    self.k055555.write_word(((a - 0x40_0000) >> 1) as usize, data, mem_mask);
                }
                0x40_2010..=0x40_201E => {
                    self.k055673.k055673_reg_w(((a - 0x40_2010) >> 1) as usize, data, mem_mask);
                }
                0x40_4000..=0x40_4006 => write_k53246(&mut self.k055673, 0x40_4000),
                0x40_A000..=0x40_A01E => {
                    self.k054338.write_word(((a - 0x40_A000) >> 1) as usize, data, mem_mask);
                }
                0x40_C000..=0x40_C03E => {
                    self.k056832.word_w(((a - 0x40_C000) >> 1) as usize, data, mem_mask);
                }
                0x40_E000..=0x40_E03E => {
                    self.k053990_martchmp_write(((a - 0x40_E000) >> 1) as usize, data, mem_mask);
                }
                0x41_0000 => {
                    if (mem_mask & 0xFF00) != 0 {
                        self.mw_irq_control = (data >> 8) as u8;
                        self.eeprom.write_lines(
                            (data & 0x0200) != 0,
                            (data & 0x0400) != 0,
                            (data & 0x0100) != 0,
                        );
                    }
                }
                0x41_2000 => {
                    if (mem_mask & 0xFF00) != 0 {
                        self.k055673.set_objcha((data & 0x04) != 0);
                    }
                }
                0x41_8000..=0x41_801E => {
                    if (mem_mask & 0x00FF) != 0 {
                        self.k054321.main_write(((a - 0x41_8000) >> 1) as usize, data as u8);
                    }
                }
                0x41_A000 => self.sound_irq_pending = true,
                0x41_C000..=0x41_C01E => {
                    if (mem_mask & 0x00FF) != 0 {
                        self.k053252.write(((a - 0x41_C000) >> 1) as usize, data as u8);
                    }
                }
                0x41_E000..=0x41_E006 => {
                    self.k056832.b_word_w(((a - 0x41_E000) >> 1) as usize, data, mem_mask);
                }
                0x48_0000..=0x48_3FFE => {
                    self.martchmp_sprite_w(((a - 0x48_0000) >> 1) as usize, data, mem_mask);
                }
                0x60_0000..=0x60_1FFE => {
                    self.palette.write_u16(((a - 0x60_0000) >> 1) as usize, data, mem_mask);
                }
                0x68_0000..=0x68_3FFE => {
                    self.k056832.ram_word_w(((a - 0x68_0000) >> 1) as usize, data, mem_mask);
                }
                _ => {}
            },
        }
    }

    // -----------------------------------------------------------------------
    // K054539 Register Wrappers (exact MAME timer + RAM/ROM readback)
    // -----------------------------------------------------------------------

    fn read_k539_1(&mut self, reg: u16) -> u8 {
        self.k054539_1.read(reg, &self.pcm_rom)
    }

    fn write_k539_1(&mut self, reg: u16, val: u8) {
        self.k054539_1.write(reg, val, &self.pcm_rom);
    }

    fn read_k539_2(&mut self, reg: u16) -> u8 {
        if !self.variant.has_dual_k054539() {
            return 0;
        }
        self.k054539_2.read(reg, &self.pcm_rom)
    }

    fn write_k539_2(&mut self, reg: u16, val: u8) {
        if !self.variant.has_dual_k054539() {
            return;
        }
        self.k054539_2.write(reg, val, &self.pcm_rom);
    }

    fn advance_sound_timer(&mut self, z80_cycles: i32) {
        if self.k054539_1.advance_timer(f64::from(z80_cycles) / SOUND_CPU_HZ)
            && (self.sound_ctrl & 0x10) != 0
        {
            self.sound_nmi_pending = true;
        }
    }

    // -----------------------------------------------------------------------
    // Konami Pre-GX Mixer Renderer (matching mystwarr_v.cpp + konamigx_v.cpp)
    // -----------------------------------------------------------------------

    fn render_frame(
        &mut self,
        surface: &mut KonamiSurface,
        obj_zbuf: &mut [u8],
        shd_zbuf: &mut [u8],
    ) {
        surface.clear(self.k054338.solid_bg_rgba());

        let disp = self.k055555.read_reg(k55::INPUT_ENABLES);
        if disp == 0 || (self.k054338.read_word(K338_REG_CONTROL) & K338_CTL_KILL) == 0 {
            return;
        }

        // Update 3 K054338 shadow presets (and check +/-7 RGB threshold).
        self.k054338.update_shadows(&mut self.palette);
        let mut shadow_on = [false; 3];
        for (i, on) in shadow_on.iter_mut().enumerate() {
            let rgb = self.palette.shadow_rgb[i];
            *on = rgb.iter().any(|&c| c.abs() > 7);
        }
        let shd_pri = [
            self.k055555.read_reg(k55::SHD_PRI1),
            self.k055555.read_reg(k55::SHD_PRI2),
            self.k055555.read_reg(k55::SHD_PRI3),
        ];

        // Layer color bases from K055555.
        let mut layer_colorbase = [0usize; 4];
        for (i, base) in layer_colorbase.iter_mut().enumerate() {
            *base = self.k055555.palette_index(i) << 4;
        }
        let sprite_colorbase = match self.variant {
            MystwarrVariant::Mystwarr | MystwarrVariant::Martchmp => {
                self.k055555.palette_index(4) << 5
            }
            MystwarrVariant::Viostorm | MystwarrVariant::Metamrph => {
                self.k055555.palette_index(4) << 4
            }
            MystwarrVariant::Gaiapols => (self.k055555.palette_index(4) << 4) & 0x7F,
            MystwarrVariant::Dadandrn => (self.k055555.palette_index(4) << 3) & 0x7F,
        };
        let sub1_colorbase = self.k055555.palette_index(5);
        let cbparam = self.k055555.read_reg(k55::PRI_OBJ);
        let oinprion = self.k055555.read_reg(k55::INPRI_OBJ);

        // Layer priorities from K055555.
        let mut layer_id: [u8; 5] = [0, 1, 2, 3, 4];
        let mut layer_pri: [u8; 5] = [
            self.k055555.read_reg(k55::PRI_A_0),
            self.k055555.read_reg(k55::PRI_B_0),
            self.k055555.read_reg(k55::PRI_C),
            self.k055555.read_reg(k55::PRI_D),
            self.k055555.read_reg(k55::PRI_SUB1),
        ];
        // Pre-sort layers descending (matches konamigx_v.cpp lines 438-449).
        for j in 0..4 {
            for i in (j + 1)..5 {
                if layer_pri[j] <= layer_pri[i] {
                    layer_pri.swap(j, i);
                    layer_id.swap(j, i);
                }
            }
        }

        // Build unified GX draw list (layers + sprites + sprite shadows).
        #[derive(Clone, Copy)]
        struct GxObj {
            order: u32,
            /// `>= 0`: sprite RAM word offset; `-1`: K056832 layer; `-2`: K053936 ROZ; `-4`: K053250 LVC.
            offs: i32,
            code: usize,
            color: u32,
        }

        let mut objpool: Vec<GxObj> = Vec::with_capacity(520);
        for i in (0..5).rev() {
            let code = layer_id[i];
            let offs = if code == 4 {
                match self.variant {
                    MystwarrVariant::Metamrph => -4,
                    MystwarrVariant::Dadandrn | MystwarrVariant::Gaiapols if self.roz_enable => -2,
                    _ => -128,
                }
            } else {
                -1
            };
            if offs != -128 {
                objpool.push(GxObj {
                    order: u32::from(layer_pri[i]) << 24,
                    offs,
                    code: usize::from(code),
                    color: 0,
                });
            }
        }

        let opset = self.k055673.kx47_regs[6];
        let objset1 = self.k055673.kx46_regs[5];
        let is_dadandrn = self.variant == MystwarrVariant::Dadandrn;

        for x in 0..256usize {
            let offs = x * 8;
            let w0 = self.k055673.ram[offs];
            if (w0 & 0x8000) == 0 {
                continue;
            }
            let mut zcode = (w0 & 0xFF) as u8;
            if (opset & 0x10) != 0 {
                zcode = 0xFF - zcode;
            }
            if is_dadandrn {
                zcode = 0;
            }

            let raw_code = usize::from(self.k055673.ram[offs + 1]);
            let k = self.k055673.ram[offs + 6];
            let (color, pri): (u32, u8) = match self.variant {
                MystwarrVariant::Mystwarr | MystwarrVariant::Dadandrn => {
                    let pri = (k & 0xE0) as u8;
                    let eff = u32::from((k >> 8) & 3) << K055555_MIXSHIFT;
                    let col = (sprite_colorbase as u32) | u32::from(k & 0x1F) | eff;
                    (col, pri)
                }
                MystwarrVariant::Viostorm | MystwarrVariant::Metamrph => {
                    let pri = ((k & 0xE0) >> 2) as u8;
                    let shd = (k >> 10) & 3;
                    let eff = u32::from((k >> 8) & 3) << K055555_MIXSHIFT;
                    let skip = if shd == 3 { K055555_SKIPSHADOW } else { 0 };
                    let col = (sprite_colorbase as u32) | u32::from(k & 0x1F) | eff | skip;
                    (col, pri)
                }
                MystwarrVariant::Gaiapols => {
                    let pri = (k & 0xE0) as u8;
                    let col = (sprite_colorbase as u32)
                        | u32::from((k >> 4) & 0x20)
                        | u32::from(k & 0x1F);
                    (col, pri)
                }
                MystwarrVariant::Martchmp => {
                    let col = if (k & 0x3FF) == 0x11F {
                        K055555_FULLSHADOW
                    } else {
                        (sprite_colorbase as u32) | u32::from(k & 0x1F)
                    };
                    let pri = if (oinprion & 0xF0) != 0 { cbparam } else { (k & 0xF0) as u8 };
                    (col, pri)
                }
            };

            let mut add_solid = false;
            let mut solid_mode = 0u8;
            let mut add_shadow = false;
            let mut shadow_mode = 0u8;
            let mut shadow_idx = 0u8;
            let mut spri = 0u8;

            if (color & K055555_FULLSHADOW) != 0 {
                shadow_idx = 3;
                spri = pri;
                add_shadow = true;
                shadow_mode = 5;
            } else {
                let shd = ((k >> 10) & 3) as u8;
                if shd != 0 {
                    if shd != 1 || (objset1 & 0x20) != 0 {
                        shadow_idx = shd - 1;
                        add_solid = true;
                        solid_mode = 1;
                        if shadow_on[usize::from(shadow_idx)] {
                            add_shadow = true;
                            shadow_mode = 4;
                        }
                    } else {
                        shadow_idx = 0;
                        if !shadow_on[0] {
                            continue;
                        }
                        add_shadow = true;
                        shadow_mode = 5;
                    }
                } else {
                    add_solid = true;
                    solid_mode = 0;
                }
                if add_solid && ((color >> K055555_MIXSHIFT) & 3) != 0 {
                    solid_mode |= 2;
                }
                if add_shadow {
                    spri = if (opset & 0x20) != 0 { pri } else { shd_pri[usize::from(shadow_idx)] };
                }
            }

            if add_solid {
                let order = (u32::from(pri) << 24)
                    | (u32::from(zcode) << 16)
                    | ((offs as u32) << 5)
                    | (u32::from(solid_mode) << 4);
                objpool.push(GxObj { order, offs: offs as i32, code: raw_code, color });
            }
            if add_shadow && (color & K055555_SKIPSHADOW) == 0 {
                let order = (u32::from(spri) << 24)
                    | (u32::from(zcode) << 16)
                    | ((offs as u32) << 5)
                    | (u32::from(shadow_mode) << 4)
                    | u32::from(shadow_idx);
                objpool.push(GxObj { order, offs: offs as i32, code: raw_code, color });
            }
        }

        // Reverse then stable-sort descending (matches konamigx_v.cpp lines 614-618).
        objpool.reverse();
        objpool.sort_by_key(|o| std::cmp::Reverse(o.order));

        // Reuse per-pixel sprite Z-buffer and shadow Z-buffer across frames (zero per-frame alloc).
        obj_zbuf.fill(0xFF);
        shd_zbuf.fill(0xFF);

        let vinmix = self.k055555.read_reg(k55::VINMIX);
        let vmixon = self.k055555.read_reg(k55::VINMIX_ON);
        let osinmix = self.k055555.read_reg(k55::OSINMIX);
        let martchmp_force_b = self.variant == MystwarrVariant::Martchmp
            && oinprion == 0xEF
            && self.k054338.read_word(13) != 0;

        for obj in &objpool {
            if obj.offs >= 0 {
                if (disp & 0x10) == 0 {
                    continue;
                }
                let drawmode = ((obj.order >> 4) & 0x0F) as u8;
                let shadow_idx = (obj.order & 0x03) as usize;
                let zcode = ((obj.order >> 16) & 0xFF) as u8;
                let pri = ((obj.order >> 24) & 0xFF) as u8;

                let (alpha, additive) = if (drawmode & 2) != 0 {
                    let mix = ((obj.color >> K055555_MIXSHIFT) & 3) as u8;
                    if mix != 0 {
                        let (a, add) = self.k054338.alpha_params(mix);
                        if a == 0 {
                            continue;
                        }
                        (a, add)
                    } else {
                        (255, false)
                    }
                } else {
                    (255, false)
                };

                self.draw_gx_sprite(
                    surface,
                    obj_zbuf,
                    shd_zbuf,
                    obj.offs as usize,
                    obj.code,
                    (obj.color & K055555_COLORMASK) as usize,
                    alpha,
                    additive,
                    drawmode,
                    shadow_idx,
                    zcode,
                    pri,
                );
            } else if obj.offs == -1 {
                let layer = obj.code;
                if (disp & (1 << layer)) == 0 {
                    continue;
                }
                let shift = layer * 2;
                let (mix_internal, mix_external) = if martchmp_force_b && layer == 1 {
                    (1u8, 0u8)
                } else {
                    let on = (vmixon >> shift) & 3;
                    let internal = ((vinmix >> shift) & 3) & on;
                    let external = self.last_alpha_tile_mix_code & !on & 3;
                    (internal, external)
                };

                let (alpha0, add0) = if mix_internal != 0 {
                    self.k054338.alpha_params(mix_internal)
                } else {
                    (255, false)
                };
                let (alpha1, add1) = if mix_external != 0 {
                    self.k054338.alpha_params(mix_external)
                } else {
                    (255, false)
                };

                let variant = self.variant;
                let base_col = layer_colorbase[layer];
                let mut found_mix = self.last_alpha_tile_mix_code;

                let eval_tile = |found_mix: &mut u8,
                                 code: usize,
                                 color: usize,
                                 fx: bool,
                                 fy: bool,
                                 attr: u16| {
                    let (final_col, cat) = match variant {
                        MystwarrVariant::Mystwarr => {
                            let mc = ((attr >> 2) & 3) as u8;
                            if mc != 0 {
                                *found_mix = mc;
                            }
                            (base_col | ((color >> 1) & 0x0F), u8::from(mc != 0))
                        }
                        MystwarrVariant::Viostorm | MystwarrVariant::Metamrph => {
                            let mc = (attr & 3) as u8;
                            if mc != 0 {
                                *found_mix = mc;
                            }
                            (base_col | ((color >> 2) & 0x0F), u8::from(mc != 0))
                        }
                        MystwarrVariant::Dadandrn | MystwarrVariant::Martchmp => {
                            (base_col | ((color >> 1) & 0x1E), 0)
                        }
                        MystwarrVariant::Gaiapols => (base_col | ((color >> 2) & 0x0F), 0),
                    };
                    K056832Tile { code, color: final_col, flip_x: fx, flip_y: fy, category: cat }
                };

                if alpha1 < 255 {
                    draw_k056832_layer_alpha(
                        &self.k056832,
                        surface,
                        layer,
                        &self.tile_gfx,
                        &self.palette,
                        alpha1,
                        add1,
                        Some(1),
                        0,
                        0xFF,
                        |_l, code, color, fx, fy, attr| {
                            eval_tile(&mut found_mix, code, color, fx, fy, attr)
                        },
                    );
                    draw_k056832_layer_alpha(
                        &self.k056832,
                        surface,
                        layer,
                        &self.tile_gfx,
                        &self.palette,
                        alpha0,
                        add0,
                        Some(0),
                        0,
                        0xFF,
                        |_l, code, color, fx, fy, attr| {
                            eval_tile(&mut found_mix, code, color, fx, fy, attr)
                        },
                    );
                } else {
                    draw_k056832_layer_alpha(
                        &self.k056832,
                        surface,
                        layer,
                        &self.tile_gfx,
                        &self.palette,
                        alpha0,
                        add0,
                        None,
                        0,
                        0xFF,
                        |_l, code, color, fx, fy, attr| {
                            eval_tile(&mut found_mix, code, color, fx, fy, attr)
                        },
                    );
                }
                self.last_alpha_tile_mix_code = found_mix;
            } else if obj.offs == -4 {
                // K053250 LVC (Metamorphic Force)
                if (disp & 0x20) != 0
                    && let Some(lvc) = &self.lvc
                {
                    lvc.draw(surface, &self.palette, sub1_colorbase << 4);
                }
            } else if obj.offs == -2 && (disp & 0x20) != 0 {
                // K053936 ROZ (Dadandarn 8bpp / Gaiapolis 4bpp)
                let mix_sub1 = if osinmix != 0xFF { (osinmix >> 2) & 3 } else { 0 };
                let (roz_alpha, roz_add) =
                    if mix_sub1 != 0 { self.k054338.alpha_params(mix_sub1) } else { (255, false) };
                if roz_alpha > 0 {
                    self.draw_roz_layer(surface, sub1_colorbase, roz_alpha, roz_add);
                }
            }
        }
    }

    fn draw_roz_layer(
        &self,
        surface: &mut KonamiSurface,
        sub1_colorbase: usize,
        alpha: u8,
        additive: bool,
    ) {
        if self.roz_gfx.count == 0 || self.roz_map_rom.is_empty() {
            return;
        }
        let map_w = 512 * 16;
        let map_h = 512 * 16;
        let map_clip = if self.roz_clip_en {
            Some((self.roz_clip_minx, self.roz_clip_maxx, self.roz_clip_miny, self.roz_clip_maxy))
        } else {
            None
        };
        let params = K053936DrawParams {
            clip: surface.full_clip(),
            map_w,
            map_h,
            map_clip,
            opaque: false,
            prio_val: 0,
            prio_mask: 0xFF,
            alpha,
            additive,
        };
        let map_rom = self.roz_map_rom.as_slice();
        let map_len = map_rom.len();
        let map_pow2 = map_len.is_power_of_two();
        let map_mask = map_len - 1;
        let gfx = &self.roz_gfx;
        let palette = &self.palette;

        match self.variant {
            MystwarrVariant::Dadandrn => {
                let pal_base = sub1_colorbase * 256;
                self.k053936.zoom_draw_tiled(surface, gfx, palette, params, |tx, ty| {
                    let tile_index = ((ty & 511) << 9) | (tx & 511);
                    let (i1, i2) = if map_pow2 {
                        (tile_index & map_mask, (0x40000 + tile_index) & map_mask)
                    } else {
                        (tile_index % map_len, (0x40000 + tile_index) % map_len)
                    };
                    let b1 = map_rom[i1];
                    let b2 = map_rom[i2];
                    let tileno = usize::from(b2) | (usize::from(b1 & 0x1F) << 8);
                    let fx = (b1 & 0x40) != 0;
                    (tileno, pal_base, fx, false)
                });
            }
            MystwarrVariant::Gaiapols => {
                let sub_base = sub1_colorbase << 4;
                self.k053936.zoom_draw_tiled(surface, gfx, palette, params, |tx, ty| {
                    let tile_index = ((ty & 511) << 9) | (tx & 511);
                    let (i1, i2, i3) = if map_pow2 {
                        (
                            (tile_index >> 1) & map_mask,
                            (0x20000 + tile_index) & map_mask,
                            (0x60000 + tile_index) & map_mask,
                        )
                    } else {
                        (
                            (tile_index >> 1) % map_len,
                            (0x20000 + tile_index) % map_len,
                            (0x60000 + tile_index) % map_len,
                        )
                    };
                    let b1 = map_rom[i1];
                    let b2 = map_rom[i2];
                    let b3 = map_rom[i3];
                    let tileno = usize::from(b3) | (usize::from(b2 & 0x3F) << 8);
                    let mut col = usize::from(if (tile_index & 1) != 0 {
                        b1 & 0x0F
                    } else {
                        (b1 >> 4) & 0x0F
                    });
                    if (b2 & 0x80) != 0 {
                        col |= 0x10;
                    }
                    col |= sub_base;
                    (tileno, col * 16, false, false)
                });
            }
            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_gx_sprite(
        &self,
        surface: &mut KonamiSurface,
        obj_zbuf: &mut [u8],
        shd_zbuf: &mut [u8],
        offs: usize,
        raw_code: usize,
        color: usize,
        alpha: u8,
        additive: bool,
        drawmode: u8,
        shadow_idx: usize,
        zcode: u8,
        pri: u8,
    ) {
        const X_OFFSET: [usize; 8] = [0, 1, 4, 5, 16, 17, 20, 21];
        const Y_OFFSET: [usize; 8] = [0, 2, 8, 10, 32, 34, 40, 42];

        let gfx = &self.sprite_gfx;
        if gfx.count == 0 {
            return;
        }
        let ram = &self.k055673.ram;
        let w0 = ram[offs];
        let w6 = ram[offs + 6];

        let mut xa = 0usize;
        let mut ya = 0usize;
        if (raw_code & 0x01) != 0 {
            xa += 1;
        }
        if (raw_code & 0x02) != 0 {
            ya += 1;
        }
        if (raw_code & 0x04) != 0 {
            xa += 2;
        }
        if (raw_code & 0x08) != 0 {
            ya += 2;
        }
        if (raw_code & 0x10) != 0 {
            xa += 4;
        }
        if (raw_code & 0x20) != 0 {
            ya += 4;
        }
        let base_code = raw_code & !0x3F;

        let mut oy = i32::from(ram[offs + 2] & 0x3FF);
        let mut ox = i32::from(ram[offs + 3] & 0x3FF);
        let raw_zy = i32::from(ram[offs + 4] & 0x3FF);
        let zoomy = if raw_zy != 0 { (0x40_0000 + (raw_zy >> 1)) / raw_zy } else { 0x80_0000 };
        let (zoomx, scalex, scaley) = if (w0 & 0x4000) == 0 {
            let raw_zx = i32::from(ram[offs + 5] & 0x3FF);
            let zx = if raw_zx != 0 { (0x40_0000 + (raw_zx >> 1)) / raw_zx } else { 0x80_0000 };
            (zx, raw_zx, raw_zy)
        } else {
            (zoomy, raw_zy, raw_zy)
        };
        let nozoom = scalex == 0x40 && scaley == 0x40;

        let mut flipx = (w0 & 0x1000) != 0;
        let mut flipy = (w0 & 0x2000) != 0;
        let mirrorx = (w6 & 0x4000) != 0;
        if mirrorx {
            flipx = false;
        }
        let mirrory = (w6 & 0x8000) != 0;

        let flipscreen_x = (self.k055673.kx46_regs[5] & 0x01) != 0;
        let flipscreen_y = (self.k055673.kx46_regs[5] & 0x02) != 0;
        if flipscreen_x {
            ox = -ox;
            if !mirrorx {
                flipx = !flipx;
            }
        }
        if flipscreen_y {
            oy = -oy;
            if !mirrory {
                flipy = !flipy;
            }
        }

        let opset = self.k055673.kx47_regs[6];
        let (wrapsize, xwraplim, ywraplim) = if (opset & 0x40) != 0 {
            (512i32, 512 - 64, 512 - 128)
        } else {
            (1024i32, 1024 - 384, 1024 - 512)
        };
        let offx =
            i32::from(i16::from_be_bytes([self.k055673.kx46_regs[0], self.k055673.kx46_regs[1]]));
        let offy =
            i32::from(i16::from_be_bytes([self.k055673.kx46_regs[2], self.k055673.kx46_regs[3]]));

        ox += self.k055673.dx;
        oy -= self.k055673.dy;
        let wrap_mask = wrapsize - 1;
        ox = (ox - offx) & wrap_mask;
        oy = (-oy - offy) & wrap_mask;
        if ox >= xwraplim {
            ox -= wrapsize;
        }
        if oy >= ywraplim {
            oy -= wrapsize;
        }

        let size = usize::from((w0 >> 8) & 0x0F);
        let width = 1usize << (size & 3);
        let height = 1usize << ((size >> 2) & 3);
        ox -= (zoomx * (width as i32)) >> 13;
        oy -= (zoomy * (height as i32)) >> 13;

        let gran = gfx.granularity;
        let shdpen = if drawmode == 5 { 1u8 } else { (gran - 1) as u8 };
        let pal_base = color * gran;
        let surf_w = surface.width as i32;
        let surf_h = surface.height as i32;
        let surf_wu = surface.width as usize;
        let origin_x = surface.origin_x;
        let origin_y = surface.origin_y;
        let shadow_delta =
            if shadow_idx < 3 { self.palette.shadow_rgb[shadow_idx] } else { [-80, -80, -80] };
        let pal_rgba = self.palette.rgba.as_slice();
        let pal_len = pal_rgba.len();
        let pal_pow2 = pal_len > 0 && pal_len.is_power_of_two();
        let pal_mask = pal_len.wrapping_sub(1);
        let (fb_pixels, _) = surface.fb.rgba_mut().as_chunks_mut::<4>();
        let is_shadow_pass = drawmode >= 4;
        let skip_shadow_pen = (drawmode & 1) != 0;
        let use_alpha = (drawmode & 2) != 0 && (alpha < 255 || additive);
        let mut tx_lut = [0u8; 512];

        for y in 0..height {
            let (sy, zh) = if nozoom {
                (oy + (y as i32) * 16, 16)
            } else {
                let s = oy + ((zoomy * (y as i32) + (1 << 11)) >> 12);
                let e = oy + ((zoomy * ((y + 1) as i32) + (1 << 11)) >> 12);
                (s, e - s)
            };
            if zh <= 0 {
                continue;
            }
            let dst_y = sy - origin_y;
            let y0 = (-dst_y).max(0);
            let y1 = (surf_h - dst_y).min(zh);
            if y0 >= y1 {
                continue;
            }
            for x in 0..width {
                let (sx, zw) = if nozoom {
                    (ox + (x as i32) * 16, 16)
                } else {
                    let s = ox + ((zoomx * (x as i32) + (1 << 11)) >> 12);
                    let e = ox + ((zoomx * ((x + 1) as i32) + (1 << 11)) >> 12);
                    (s, e - s)
                };
                if zw <= 0 {
                    continue;
                }
                let dst_x = sx - origin_x;
                let x0 = (-dst_x).max(0);
                let x1 = (surf_w - dst_x).min(zw);
                if x0 >= x1 {
                    continue;
                }
                let mut tempcode = base_code;
                let fx = if mirrorx {
                    if (!flipx) ^ ((x << 1) < width) {
                        tempcode += X_OFFSET[(width - 1 - x + xa) & 7];
                        true
                    } else {
                        tempcode += X_OFFSET[(x + xa) & 7];
                        false
                    }
                } else {
                    tempcode += X_OFFSET[(if flipx { width - 1 - x + xa } else { x + xa }) & 7];
                    flipx
                };
                let fy = if mirrory {
                    if (!flipy) ^ ((y << 1) >= height) {
                        tempcode += Y_OFFSET[(height - 1 - y + ya) & 7];
                        true
                    } else {
                        tempcode += Y_OFFSET[(y + ya) & 7];
                        false
                    }
                } else {
                    tempcode += Y_OFFSET[(if flipy { height - 1 - y + ya } else { y + ya }) & 7];
                    flipy
                };

                let tile = gfx.tile(tempcode);
                if tile.len() < 256 {
                    continue;
                }
                let span_w = (x1 - x0) as usize;
                let dst_x0 = (dst_x + x0) as usize;
                let use_lut = span_w <= 512;
                if use_lut {
                    if zw == 16 {
                        for (k, slot) in tx_lut[..span_w].iter_mut().enumerate() {
                            let tx = (x0 + (k as i32)) as u8;
                            *slot = if fx { 15 - tx } else { tx };
                        }
                    } else {
                        for (k, slot) in tx_lut[..span_w].iter_mut().enumerate() {
                            let dx = x0 + (k as i32);
                            let tx = ((dx * 16) / zw).clamp(0, 15) as u8;
                            *slot = if fx { 15 - tx } else { tx };
                        }
                    }
                }

                let passes = if mirrory && height == 1 { 2 } else { 1 };
                for pass in 0..passes {
                    let p_fy = if pass == 0 { fy } else { !fy };
                    for dy in y0..y1 {
                        let py = (dst_y + dy) as usize;
                        let ty = if zh == 16 {
                            dy as usize
                        } else {
                            ((dy * 16) / zh).clamp(0, 15) as usize
                        };
                        let src_row = if p_fy { 15 - ty } else { ty };
                        let tile_row = &tile[src_row * 16..src_row * 16 + 16];
                        let row_off = py * surf_wu + dst_x0;
                        let dst_rgba = &mut fb_pixels[row_off..row_off + span_w];

                        if is_shadow_pass {
                            let shd_row = &mut shd_zbuf[row_off * 2..(row_off + span_w) * 2];
                            for k in 0..span_w {
                                let src_x = if use_lut {
                                    usize::from(tx_lut[k])
                                } else {
                                    let dx = x0 + (k as i32);
                                    let tx = if zw == 16 {
                                        dx as usize
                                    } else {
                                        ((dx * 16) / zw).clamp(0, 15) as usize
                                    };
                                    if fx { 15 - tx } else { tx }
                                };
                                let pen = tile_row[src_x];
                                if pen < shdpen {
                                    continue;
                                }
                                let sidx = k * 2;
                                if shd_row[sidx] < zcode || shd_row[sidx + 1] <= pri {
                                    continue;
                                }
                                shd_row[sidx] = zcode;
                                shd_row[sidx + 1] = pri;
                                dst_rgba[k][0] = (i16::from(dst_rgba[k][0]) + shadow_delta[0])
                                    .clamp(0, 255)
                                    as u8;
                                dst_rgba[k][1] = (i16::from(dst_rgba[k][1]) + shadow_delta[1])
                                    .clamp(0, 255)
                                    as u8;
                                dst_rgba[k][2] = (i16::from(dst_rgba[k][2]) + shadow_delta[2])
                                    .clamp(0, 255)
                                    as u8;
                            }
                        } else {
                            let obj_row = &mut obj_zbuf[row_off..row_off + span_w];
                            if !use_alpha && !skip_shadow_pen && use_lut && pal_pow2 {
                                let tx_slice = &tx_lut[..span_w];
                                for k in 0..span_w {
                                    let pen = tile_row[usize::from(tx_slice[k])];
                                    if pen != 0 && obj_row[k] >= zcode {
                                        obj_row[k] = zcode;
                                        dst_rgba[k] =
                                            pal_rgba[(pal_base + usize::from(pen)) & pal_mask];
                                    }
                                }
                            } else {
                                for k in 0..span_w {
                                    let src_x = if use_lut {
                                        usize::from(tx_lut[k])
                                    } else {
                                        let dx = x0 + (k as i32);
                                        let tx = if zw == 16 {
                                            dx as usize
                                        } else {
                                            ((dx * 16) / zw).clamp(0, 15) as usize
                                        };
                                        if fx { 15 - tx } else { tx }
                                    };
                                    let pen = tile_row[src_x];
                                    if pen == 0 || (skip_shadow_pen && pen >= shdpen) {
                                        continue;
                                    }
                                    if obj_row[k] < zcode {
                                        continue;
                                    }
                                    obj_row[k] = zcode;
                                    let idx = pal_base + usize::from(pen);
                                    let src = if pal_pow2 {
                                        pal_rgba[idx & pal_mask]
                                    } else {
                                        self.palette.get(idx)
                                    };
                                    if use_alpha {
                                        dst_rgba[k] =
                                            alpha_blend(dst_rgba[k], src, alpha, additive);
                                    } else {
                                        dst_rgba[k] = src;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

impl Stateful for MystwarrBoard {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MWBD", 1, |io, _| {
            state_u16_slice(io, &mut self.work_ram);
            state_u16_slice(io, &mut self.extra_ram);
            state_u16_slice(io, &mut self.spriteram);
            state_u16_slice(io, &mut self.dummy_lvc_ram);
            state_u16_slice(io, &mut self.dummy_lvc_reg);
            io.bytes(&mut self.sound_ram);
            io.bytes(&mut self.sound_ext_ram1);
            io.bytes(&mut self.sound_ext_ram2);
            self.palette.state(io);
            self.k056832.state(io);
            self.k055673.state(io);
            self.k055555.state(io);
            self.k054338.state(io);
            self.k053252.state(io);
            self.k054000.state(io);
            self.k053936.state(io);
            if let Some(lvc) = &mut self.lvc {
                lvc.state(io);
            }
            self.roz_enable.state(io);
            let mut rb = self.roz_rombank as u8;
            rb.state(io);
            self.roz_rombank = usize::from(rb);
            self.roz_clip_raw.state(io);
            self.roz_clip_en.state(io);
            self.roz_clip_minx.state(io);
            self.roz_clip_maxx.state(io);
            self.roz_clip_miny.state(io);
            self.roz_clip_maxy.state(io);
            state_u16_slice(io, &mut self.prot_data);
            self.prot_rng.state(io);
            self.mw_irq_control.state(io);
            self.m68k_ipl_mask.state(io);
            self.last_alpha_tile_mix_code.state(io);
            self.eeprom.state(io);
            self.current_scanline.state(io);
            self.frame_count.state(io);
            self.k054321.state(io);
            self.k054539_1.state(io);
            self.k054539_2.state(io);
            self.sound_ctrl.state(io);
            self.sound_nmi_pending.state(io);
            self.sound_irq_pending.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// CPU Bus Adapters
// ---------------------------------------------------------------------------

struct MainBus<'a>(&'a mut MystwarrBoard);

impl M68kBus for MainBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        self.0.main_read_byte_raw(addr)
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.main_read_word_raw(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        self.0.main_write_byte_raw(addr, val);
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.main_write_word_raw(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        for lvl in (1..=7u8).rev() {
            if (self.0.m68k_ipl_mask & (1 << lvl)) != 0 {
                return lvl;
            }
        }
        0
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.m68k_ipl_mask != 0 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level < 8 {
            self.0.m68k_ipl_mask &= !(1 << level);
        }
        None
    }
}

struct SoundBus<'a>(&'a mut MystwarrBoard);

impl Z80Bus for SoundBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => {
                if self.0.sound_rom.is_empty() {
                    0xFF
                } else {
                    self.0.sound_rom[usize::from(addr) % self.0.sound_rom.len()]
                }
            }
            0x8000..=0xBFFF => {
                if self.0.sound_rom.is_empty() {
                    0xFF
                } else {
                    let bank = usize::from(self.0.sound_ctrl & 0x0F);
                    let idx = (bank * 0x4000 + usize::from(addr - 0x8000)) % self.0.sound_rom.len();
                    self.0.sound_rom[idx]
                }
            }
            0xC000..=0xDFFF => self.0.sound_ram[usize::from(addr - 0xC000)],
            0xE000..=0xE22F => self.0.read_k539_1(addr - 0xE000),
            0xE230..=0xE3FF => self.0.sound_ext_ram1[usize::from(addr - 0xE230)],
            0xE400..=0xE62F => self.0.read_k539_2(addr - 0xE400),
            0xE630..=0xE7FF => self.0.sound_ext_ram2[usize::from(addr - 0xE630)],
            0xF000..=0xF003 => self.0.k054321.sound_read(usize::from(addr - 0xF000)),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC000..=0xDFFF => self.0.sound_ram[usize::from(addr - 0xC000)] = val,
            0xE000..=0xE22F => self.0.write_k539_1(addr - 0xE000, val),
            0xE230..=0xE3FF => self.0.sound_ext_ram1[usize::from(addr - 0xE230)] = val,
            0xE400..=0xE62F => self.0.write_k539_2(addr - 0xE400, val),
            0xE630..=0xE7FF => self.0.sound_ext_ram2[usize::from(addr - 0xE630)] = val,
            0xF000..=0xF003 => self.0.k054321.sound_write(usize::from(addr - 0xF000), val),
            0xF800 => {
                self.0.sound_ctrl = val;
                if (val & 0x10) == 0 {
                    self.0.sound_nmi_pending = false;
                }
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _val: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.sound_irq_pending
    }

    fn nmi(&mut self, _at: u64) -> bool {
        self.0.sound_nmi_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.sound_irq_pending || self.0.sound_nmi_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.sound_irq_pending = false;
        0xFF
    }
}

// ---------------------------------------------------------------------------
// Driver Wrapper
// ---------------------------------------------------------------------------

/// Konami Pre-GX (`mystwarr.cpp`) arcade machine driver.
pub struct MystwarrDriver {
    desc: &'static RomSetDesc,
    main_cpu: M68kCpu,
    z80: Z80Cpu,
    board: MystwarrBoard,
    surface: KonamiSurface,
    obj_zbuf: Vec<u8>,
    shd_zbuf: Vec<u8>,
    mixer: AudioMixer,
    k539_buf: Vec<i16>,
    k539_frac: f64,
    m68k_cycle: u64,
    z80_cycle: u64,
    cpu_speed_percent: u32,
}

impl MystwarrDriver {
    /// Creates a new Konami Pre-GX driver from a loaded ROM set.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let board = MystwarrBoard::new(rom_set)?;
        let (ox, oy) = board.variant.screen_origin();
        let surface = KonamiSurface::new(desc.screen.width, desc.screen.height, ox, oy);
        let npix = (desc.screen.width as usize) * (desc.screen.height as usize);
        let mut drv = Self {
            desc,
            main_cpu: M68kCpu::new(),
            z80: crate::z80::power_on(),
            board,
            surface,
            obj_zbuf: vec![0xFF; npix],
            shd_zbuf: vec![0xFF; npix * 2],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            k539_buf: Vec::with_capacity(1800),
            k539_frac: 0.0,
            m68k_cycle: 0,
            z80_cycle: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
        };
        drv.apply_config(config);
        drv.reset();
        Ok(drv)
    }

    fn dispatch_scanline_irq(&mut self, scanline: usize) {
        let prev = self.board.m68k_ipl_mask;
        match self.board.variant {
            MystwarrVariant::Mystwarr => {
                if (self.board.mw_irq_control & 0x01) != 0 {
                    if scanline == 240 {
                        self.board.m68k_ipl_mask |= 1 << 2;
                    } else if scanline == 0 {
                        self.board.m68k_ipl_mask |= 1 << 4;
                    }
                }
            }
            MystwarrVariant::Viostorm | MystwarrVariant::Metamrph => {
                if scanline == 24 {
                    self.board.m68k_ipl_mask |= 1 << 6;
                } else if scanline == 248 && self.board.k055673.is_irq_enabled() {
                    self.board.m68k_ipl_mask |= 1 << 5;
                }
            }
            MystwarrVariant::Martchmp => {
                if (self.board.mw_irq_control & 0x40) != 0 {
                    if scanline == 247 && self.board.k055673.is_irq_enabled() {
                        self.board.m68k_ipl_mask |= 1 << 6;
                    } else if scanline == 23 {
                        self.board.m68k_ipl_mask |= 1 << 2;
                    }
                }
            }
            MystwarrVariant::Dadandrn | MystwarrVariant::Gaiapols => {
                if scanline == 240 {
                    self.board.m68k_ipl_mask |= 1 << 5;
                }
            }
        }
        if self.board.m68k_ipl_mask != prev {
            self.main_cpu.invalidate_irq_cache();
        }
    }
}

impl ArcadeDriver for MystwarrDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.board.variant {
            MystwarrVariant::Mystwarr => {
                "M68000 @ 16 MHz + Z80 @ 8 MHz, K056832 5bpp + K055673 5bpp + K055555 + K054338, 2x K054539".to_string()
            }
            MystwarrVariant::Viostorm => {
                "M68000 @ 16 MHz + Z80 @ 8 MHz, K056832 + K055673 + K055555 + K054338 + K055550, 2x K054539".to_string()
            }
            MystwarrVariant::Metamrph => {
                "M68000 @ 16 MHz + Z80 @ 8 MHz, K056832 + K055673 + K053250 LVC + K055555 + K054338, 2x K054539".to_string()
            }
            MystwarrVariant::Dadandrn => {
                "M68000 @ 16 MHz + Z80 @ 8 MHz, K056832 5bpp + K055673 5bpp + K053936 8bpp ROZ + K055550, 2x K054539".to_string()
            }
            MystwarrVariant::Gaiapols => {
                "M68000 @ 16 MHz + Z80 @ 8 MHz, K056832 + K055673 + K053936 4bpp ROZ + K054000, 2x K054539".to_string()
            }
            MystwarrVariant::Martchmp => {
                "M68000 @ 16 MHz + Z80 @ 8 MHz, K056832 5bpp + K055673 5bpp + K053990 + K055555 + K054338, K054539".to_string()
            }
        }
    }

    fn reset(&mut self) {
        self.board.reset();
        self.m68k_cycle = 0;
        self.z80_cycle = 0;
        self.k539_frac = 0.0;
        self.main_cpu.set_cycles(0);
        {
            let mut bus = MainBus(&mut self.board);
            self.main_cpu.reset(&mut bus);
        }
        self.z80.reset();
        self.mixer.reset();
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
    }

    fn fast_boot_frames(&self) -> usize {
        960
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.input = *input;
        self.board.frame_count = self.board.frame_count.wrapping_add(1);

        let total_m68k = (M68K_CYCLES_PER_FRAME * u64::from(self.cpu_speed_percent)) / 100;
        let m68k_start = self.m68k_cycle;
        let z80_start = self.z80_cycle;
        let k539_per_line = (K054539_RATE / REFRESH_HZ) / (TOTAL_SCANLINES as f64);
        let dual = self.board.variant.has_dual_k054539();
        let render_before_vblank = self.board.variant == MystwarrVariant::Martchmp;
        let mut rendered = false;

        self.k539_buf.clear();

        for line in 0..TOTAL_SCANLINES {
            self.board.current_scanline = line as i32;
            self.dispatch_scanline_irq(line);

            let m68k_target =
                m68k_start + (total_m68k * ((line + 1) as u64)) / (TOTAL_SCANLINES as u64);
            {
                let mut bus = MainBus(&mut self.board);
                self.main_cpu.run(&mut bus, m68k_target);
            }
            self.m68k_cycle = m68k_target;

            let z80_line_start =
                z80_start + (Z80_CYCLES_PER_FRAME * (line as u64)) / (TOTAL_SCANLINES as u64);
            let z80_line_end =
                z80_start + (Z80_CYCLES_PER_FRAME * ((line + 1) as u64)) / (TOTAL_SCANLINES as u64);
            let z80_delta = (z80_line_end - z80_line_start) as i32;

            // Advance K054539 timer & Z80 sound CPU in 2 sub-slices per scanline.
            for sub in 0..2 {
                let sub_target = if sub == 0 {
                    z80_line_start + (z80_line_end - z80_line_start) / 2
                } else {
                    z80_line_end
                };
                self.board.advance_sound_timer(z80_delta / 2);
                if self.board.sound_nmi_pending {
                    self.board.sound_nmi_pending = false;
                    self.z80.nmi();
                }
                {
                    let mut sbus = SoundBus(&mut self.board);
                    self.z80.run(&mut sbus, sub_target);
                }
                self.z80_cycle = sub_target;
            }

            self.k539_frac += k539_per_line;
            let k_n = self.k539_frac as usize;
            self.k539_frac -= k_n as f64;
            let (gl, gr) = self.board.k054321.stereo_gains_q8();
            let (eff_l, eff_r) = if self.board.k054321.active == 0 && self.board.k054321.volume == 0
            {
                (256, 256)
            } else {
                (gl, gr)
            };
            for _ in 0..k_n {
                let (l1, r1) = self.board.k054539_1.step_sample_stereo(&self.board.pcm_rom);
                let (l2, r2) = if dual {
                    self.board.k054539_2.step_sample_stereo(&self.board.pcm_rom)
                } else {
                    (0, 0)
                };
                if render_audio {
                    // MAME swaps K054539 stereo routes (channel 0 -> right, channel 1 -> left).
                    let raw_l = i32::from(r1) + i32::from(r2);
                    let raw_r = i32::from(l1) + i32::from(l2);
                    let out_l = ((raw_l * eff_l) >> 8)
                        .clamp(i32::from(i16::MIN), i32::from(i16::MAX))
                        as i16;
                    let out_r = ((raw_r * eff_r) >> 8)
                        .clamp(i32::from(i16::MIN), i32::from(i16::MAX))
                        as i16;
                    self.k539_buf.push(out_l);
                    self.k539_buf.push(out_r);
                }
            }

            if render_video && render_before_vblank && line == 240 {
                self.board.render_frame(&mut self.surface, &mut self.obj_zbuf, &mut self.shd_zbuf);
                rendered = true;
            }
        }

        if render_video && !rendered {
            self.board.render_frame(&mut self.surface, &mut self.obj_zbuf, &mut self.shd_zbuf);
        }

        self.mixer.begin_frame(OUT_SAMPLES_PER_FRAME);
        if render_audio {
            self.mixer.mix_resampled_stereo(&self.k539_buf, route(1.0, K054539));
        }
        self.mixer.finish_frame(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.surface.as_video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.board.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.board.eeprom.load(data);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MWDR", 1, |io, _| {
            self.main_cpu.state(io);
            self.z80.state(io);
            self.m68k_cycle.state(io);
            self.z80_cycle.state(io);
            self.k539_frac.state(io);
            self.board.state(io);
        });
        if io.loading() {
            self.board.palette.rebuild();
            self.mixer.reset();
        }
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.work_ram)
    }
}
