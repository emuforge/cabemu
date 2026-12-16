//! Irem M62 arcade board family driver.
//!
//! Covers all 12 M62 board variants (26 sets) modeled from MAME `mame0289`
//! (`m62.cpp`, `m62.h`, `m62_v.cpp`, `iremipt.h`, BSD-3-Clause):
//! - Kung-Fu Master / Spartan X (`kungfum`, `kungfumd`, `spartanx`, `kungfub`, `kungfub2`, `kungfub3s`)
//! - The Battle-Road (`battroad`)
//! - Lode Runner I / II / III / IV (`ldrun`, `ldruna`, `ldrun2`, `ldrun3`, `ldrun3j`, `ldrun3jc`, `ldrun4`)
//! - Lot Lot (`lotlot`)
//! - Kid Niki / Kaiketsu Yanchamaru (`kidniki`, `kidnikiu`, `kidnikib`, `yanchamr`, `yanjamar`, `lithero`)
//! - Spelunker / Spelunker II (`spelunkr`, `spelunkrj`, `spelunk2`)
//! - Youjyuden (`youjyudn`)
//! - Horizon (`horizon`)

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::Framebuffer;
use forge_state::{StateIo, Stateful, state_enum};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::irem_audio::{IremAudio, IremAudioVariant};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "irem_m62";

const TOTAL_SCANLINES: u32 = 284;
const VISIBLE_SCANLINES: u32 = 256;

/// M62 hardware sub-variant selecting memory maps, banking, tile layouts, and priority rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum M62Variant {
    Kungfum,
    Battroad,
    Ldrun,
    Ldrun2,
    Ldrun3,
    Ldrun4,
    Lotlot,
    Kidniki,
    Spelunkr,
    Spelunk2,
    Youjyudn,
    Horizon,
}

state_enum!(M62Variant {
    Kungfum,
    Battroad,
    Ldrun,
    Ldrun2,
    Ldrun3,
    Ldrun4,
    Lotlot,
    Kidniki,
    Spelunkr,
    Spelunk2,
    Youjyudn,
    Horizon,
});

impl M62Variant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "battroad" => Self::Battroad,
            "ldrun" | "ldruna" => Self::Ldrun,
            "ldrun2" => Self::Ldrun2,
            "ldrun3" | "ldrun3j" | "ldrun3jc" => Self::Ldrun3,
            "ldrun4" => Self::Ldrun4,
            "lotlot" => Self::Lotlot,
            "kidniki" | "kidnikiu" | "kidnikib" | "yanchamr" | "yanjamar" | "lithero" => {
                Self::Kidniki
            }
            "spelunkr" | "spelunkrj" => Self::Spelunkr,
            "spelunk2" => Self::Spelunk2,
            "youjyudn" => Self::Youjyudn,
            "horizon" => Self::Horizon,
            _ => Self::Kungfum,
        }
    }

    const fn cpu_clock_hz(self) -> u64 {
        match self {
            Self::Kungfum | Self::Battroad | Self::Youjyudn => 18_432_000 / 6,
            _ => 24_000_000 / 6,
        }
    }

    const fn vis_min_x(self) -> i32 {
        match self {
            Self::Kungfum | Self::Battroad | Self::Youjyudn | Self::Horizon => 128,
            _ => 64,
        }
    }

    const fn width(self) -> u32 {
        match self {
            Self::Kungfum | Self::Battroad | Self::Youjyudn | Self::Horizon => 256,
            _ => 384,
        }
    }

    const fn default_dsw2(self) -> u8 {
        match self {
            // Upright cabinet = bit 1 clear (0xFD), except ldrun4 where bit 1 = 2P lives (5).
            Self::Ldrun4 => 0xFF,
            // Demo sounds ON = bit 3 clear on lotlot; Allow continue YES = bit 3 clear on spelunkr.
            Self::Lotlot | Self::Spelunkr => 0xF5,
            _ => 0xFD,
        }
    }
}

/// Decoded indexed-color tile/sprite bitmap sheet.
#[derive(Clone, Debug)]
struct GfxSheet {
    tile_w: usize,
    tile_h: usize,
    count: usize,
    /// Flat pixel array (`count * tile_w * tile_h`), values `0..=7`.
    pixels: Vec<u8>,
}

impl GfxSheet {
    fn empty() -> Self {
        Self { tile_w: 8, tile_h: 8, count: 0, pixels: Vec::new() }
    }

    #[inline]
    fn pixel(&self, code: usize, x: usize, y: usize) -> u8 {
        if self.count == 0 {
            return 0;
        }
        let tile = code % self.count;
        self.pixels[(tile * self.tile_h + y) * self.tile_w + x]
    }
}

/// Computes the 16-entry TTL resistor-DAC voltage table for M62 (`{2200, 1000, 470, 220}`,
/// common 470-ohm pulldown, 5V VCC, TTL output levels).
fn m62_res_net_4bit(val: u8) -> u8 {
    const RES: [f64; 4] = [2200.0, 1000.0, 470.0, 220.0];
    const R_PD: f64 = 470.0;
    const R_TTL_HI: f64 = 130.0;
    const V_TTL_HI: f64 = 3.4;

    if val == 0 {
        return 0;
    }
    let mut g_tot = 1.0 / R_PD;
    let mut i_tot = 0.0;
    for (bit, &r) in RES.iter().enumerate() {
        if (val & (1 << bit)) != 0 {
            let g = 1.0 / (r + R_TTL_HI);
            g_tot += g;
            i_tot += V_TTL_HI * g;
        } else {
            g_tot += 1.0 / r;
        }
    }
    let v = i_tot / g_tot;
    ((v / 5.0) * 255.0).round().clamp(0.0, 255.0) as u8
}

/// Computes resistor-DAC voltage for `battroad` foreground PROM (no pulldown).
fn battroad_res_net(val: u8, resistors: &[f64]) -> u8 {
    if val == 0 {
        return 0;
    }
    let mut g_tot = 0.0;
    let mut i_tot = 0.0;
    for (bit, &r) in resistors.iter().enumerate() {
        if (val & (1 << bit)) != 0 {
            let g = 1.0 / (r + 130.0);
            g_tot += g;
            i_tot += 3.4 * g;
        } else {
            g_tot += 1.0 / r;
        }
    }
    if g_tot == 0.0 {
        return 0;
    }
    let v = i_tot / g_tot;
    ((v / 3.4) * 255.0).round().clamp(0.0, 255.0) as u8
}

fn decode_m62_prom_palette(prom: &[u8]) -> Vec<[u8; 4]> {
    let mut pal = vec![[0, 0, 0, 0xFF]; 256];
    for (i, slot) in pal.iter_mut().enumerate() {
        let r = m62_res_net_4bit(prom.get(i).copied().unwrap_or(0) & 0x0F);
        let g = m62_res_net_4bit(prom.get(0x100 + i).copied().unwrap_or(0) & 0x0F);
        let b = m62_res_net_4bit(prom.get(0x200 + i).copied().unwrap_or(0) & 0x0F);
        *slot = [r, g, b, 0xFF];
    }
    pal
}

fn decode_spelunk2_prom_palette(prom: &[u8]) -> Vec<[u8; 4]> {
    let mut pal = vec![[0, 0, 0, 0xFF]; 512];
    for (i, slot) in pal.iter_mut().enumerate() {
        let rg = prom.get(i).copied().unwrap_or(0);
        let b_raw = prom.get(0x200 + i).copied().unwrap_or(0);
        let r = m62_res_net_4bit(rg & 0x0F);
        let g = m62_res_net_4bit((rg >> 4) & 0x0F);
        let b = m62_res_net_4bit(b_raw & 0x0F);
        *slot = [r, g, b, 0xFF];
    }
    pal
}

fn decode_battroad_fg_palette(prom: &[u8]) -> Vec<[u8; 4]> {
    let mut pal = vec![[0, 0, 0, 0xFF]; 32];
    for (i, slot) in pal.iter_mut().enumerate() {
        let b_byte = prom.get(i).copied().unwrap_or(0);
        let r = battroad_res_net((b_byte >> 6) & 0x03, &[470.0, 220.0]);
        let g = battroad_res_net((b_byte >> 3) & 0x07, &[1000.0, 470.0, 220.0]);
        let b = battroad_res_net(b_byte & 0x07, &[1000.0, 470.0, 220.0]);
        *slot = [r, g, b, 0xFF];
    }
    pal
}

/// Applies MAME's `m62_amplify_contrast` normalization across the active M62 palettes.
fn amplify_m62_contrast(
    chr_pal: &mut [[u8; 4]],
    spr_pal: &mut [[u8; 4]],
    mut fg_pal: Option<&mut [[u8; 4]]>,
) {
    let mut ymax = 1u32;
    let mut scan = |pal: &[[u8; 4]]| {
        for c in pal {
            let y = 299 * u32::from(c[0]) + 587 * u32::from(c[1]) + 114 * u32::from(c[2]);
            if y > ymax {
                ymax = y;
            }
        }
    };
    scan(chr_pal);
    scan(spr_pal);
    if let Some(ref fg) = fg_pal {
        scan(fg);
    }

    let gain = 255_000.0 / (ymax as f64);
    let scale = |pal: &mut [[u8; 4]]| {
        for c in pal.iter_mut() {
            c[0] = ((f64::from(c[0]) * gain).round().clamp(0.0, 255.0)) as u8;
            c[1] = ((f64::from(c[1]) * gain).round().clamp(0.0, 255.0)) as u8;
            c[2] = ((f64::from(c[2]) * gain).round().clamp(0.0, 255.0)) as u8;
        }
    };
    scale(chr_pal);
    scale(spr_pal);
    if let Some(ref mut fg) = fg_pal {
        scale(fg);
    }
}

/// Decodes `gfx_8x8x3_planar`: planes `{ 2/3, 1/3, 0/3 }` (MSB at 2/3, LSB at 0).
fn decode_8x8x3_planar(data: &[u8]) -> GfxSheet {
    let plane_bytes = data.len() / 3;
    let count = plane_bytes / 8;
    let mut pixels = vec![0u8; count * 64];
    for tile in 0..count {
        for y in 0..8 {
            let b0 = data[tile * 8 + y];
            let b1 = data[plane_bytes + tile * 8 + y];
            let b2 = data[plane_bytes * 2 + tile * 8 + y];
            for x in 0..8 {
                let shift = 7 - x;
                let pen =
                    ((b0 >> shift) & 1) | (((b1 >> shift) & 1) << 1) | (((b2 >> shift) & 1) << 2);
                pixels[tile * 64 + y * 8 + x] = pen;
            }
        }
    }
    GfxSheet { tile_w: 8, tile_h: 8, count, pixels }
}

/// Decodes `youjyudn_tilelayout`: 8x16, 3bpp, planes `{ 2/3, 1/3, 0/3 }`, 16 bytes/tile.
fn decode_8x16x3_planar(data: &[u8]) -> GfxSheet {
    let plane_bytes = data.len() / 3;
    let count = plane_bytes / 16;
    let mut pixels = vec![0u8; count * 128];
    for tile in 0..count {
        for y in 0..16 {
            let b0 = data[tile * 16 + y];
            let b1 = data[plane_bytes + tile * 16 + y];
            let b2 = data[plane_bytes * 2 + tile * 16 + y];
            for x in 0..8 {
                let shift = 7 - x;
                let pen =
                    ((b0 >> shift) & 1) | (((b1 >> shift) & 1) << 1) | (((b2 >> shift) & 1) << 2);
                pixels[tile * 128 + y * 8 + x] = pen;
            }
        }
    }
    GfxSheet { tile_w: 8, tile_h: 16, count, pixels }
}

/// Decodes M62 `spritelayout`: 16x16, 3bpp, planes `{ 2/3, 1/3, 0/3 }`, 32 bytes/sprite.
fn decode_16x16x3_sprites(data: &[u8]) -> GfxSheet {
    let plane_bytes = data.len() / 3;
    let count = plane_bytes / 32;
    let mut pixels = vec![0u8; count * 256];
    for tile in 0..count {
        let base = tile * 32;
        for y in 0..16 {
            for half in 0..2 {
                let off = base + half * 16 + y;
                let b0 = data[off];
                let b1 = data[plane_bytes + off];
                let b2 = data[plane_bytes * 2 + off];
                for bit in 0..8 {
                    let shift = 7 - bit;
                    let pen = ((b0 >> shift) & 1)
                        | (((b1 >> shift) & 1) << 1)
                        | (((b2 >> shift) & 1) << 2);
                    pixels[tile * 256 + y * 16 + half * 8 + bit] = pen;
                }
            }
        }
    }
    GfxSheet { tile_w: 16, tile_h: 16, count, pixels }
}

/// Decodes `battroad_charlayout`: 8x8, 2bpp, MSB plane at `0`, LSB plane at `0x2000`.
fn decode_battroad_fg(data: &[u8]) -> GfxSheet {
    let count = (data.len() / 16).min(1024);
    let mut pixels = vec![0u8; count * 64];
    for tile in 0..count {
        for y in 0..8 {
            let b_msb = data.get(tile * 8 + y).copied().unwrap_or(0);
            let b_lsb = data.get(0x2000 + tile * 8 + y).copied().unwrap_or(0);
            for x in 0..8 {
                let shift = 7 - x;
                let pen = ((b_lsb >> shift) & 1) | (((b_msb >> shift) & 1) << 1);
                pixels[tile * 64 + y * 8 + x] = pen;
            }
        }
    }
    GfxSheet { tile_w: 8, tile_h: 8, count, pixels }
}

/// Decodes `lotlot_charlayout`: 12x10, 3bpp, 256 chars, planes `{ 0, 0x2000, 0x4000 }` (MSB first).
fn decode_lotlot_12x10(data: &[u8]) -> GfxSheet {
    let count = 256usize;
    let mut pixels = vec![0u8; count * 12 * 10];
    for tile in 0..count {
        let base = tile * 32;
        for y in 0..10 {
            let lo0 = data.get(base + y).copied().unwrap_or(0);
            let lo1 = data.get(0x2000 + base + y).copied().unwrap_or(0);
            let lo2 = data.get(0x4000 + base + y).copied().unwrap_or(0);
            let hi0 = data.get(base + 16 + y).copied().unwrap_or(0);
            let hi1 = data.get(0x2000 + base + 16 + y).copied().unwrap_or(0);
            let hi2 = data.get(0x4000 + base + 16 + y).copied().unwrap_or(0);
            for x in 0..4 {
                let s = 7 - x;
                let pen = (((lo0 >> s) & 1) << 2) | (((lo1 >> s) & 1) << 1) | ((lo2 >> s) & 1);
                pixels[(tile * 10 + y) * 12 + x] = pen;
            }
            for x in 0..8 {
                let s = 7 - x;
                let pen = (((hi0 >> s) & 1) << 2) | (((hi1 >> s) & 1) << 1) | ((hi2 >> s) & 1);
                pixels[(tile * 10 + y) * 12 + 4 + x] = pen;
            }
        }
    }
    GfxSheet { tile_w: 12, tile_h: 10, count, pixels }
}

/// Decodes `kidniki_charlayout`: 12x8, 3bpp, 1024 chars, planes `{ 0, 0x4000, 0x8000 }` (MSB first).
fn decode_kidniki_12x8(data: &[u8]) -> GfxSheet {
    let count = 1024usize;
    let mut pixels = vec![0u8; count * 12 * 8];
    for tile in 0..count {
        let base = tile * 16;
        for y in 0..8 {
            let lo0 = data.get(base + y).copied().unwrap_or(0);
            let lo1 = data.get(0x4000 + base + y).copied().unwrap_or(0);
            let lo2 = data.get(0x8000 + base + y).copied().unwrap_or(0);
            let hi0 = data.get(base + 8 + y).copied().unwrap_or(0);
            let hi1 = data.get(0x4000 + base + 8 + y).copied().unwrap_or(0);
            let hi2 = data.get(0x8000 + base + 8 + y).copied().unwrap_or(0);
            for x in 0..4 {
                let s = 7 - x;
                let pen = (((lo0 >> s) & 1) << 2) | (((lo1 >> s) & 1) << 1) | ((lo2 >> s) & 1);
                pixels[(tile * 8 + y) * 12 + x] = pen;
            }
            for x in 0..8 {
                let s = 7 - x;
                let pen = (((hi0 >> s) & 1) << 2) | (((hi1 >> s) & 1) << 1) | ((hi2 >> s) & 1);
                pixels[(tile * 8 + y) * 12 + 4 + x] = pen;
            }
        }
    }
    GfxSheet { tile_w: 12, tile_h: 8, count, pixels }
}

/// Decodes `spelunk2_charlayout`: 12x8, 3bpp, 512 chars, planes `{ 0, 0x4000, 0x8000 }` (MSB first).
fn decode_spelunk_12x8(data: &[u8]) -> GfxSheet {
    let count = 512usize;
    let mut pixels = vec![0u8; count * 12 * 8];
    for tile in 0..count {
        let base = tile * 8;
        for y in 0..8 {
            let lo0 = data.get(base + y).copied().unwrap_or(0);
            let lo1 = data.get(0x4000 + base + y).copied().unwrap_or(0);
            let lo2 = data.get(0x8000 + base + y).copied().unwrap_or(0);
            let hi0 = data.get(0x2000 + base + y).copied().unwrap_or(0);
            let hi1 = data.get(0x6000 + base + y).copied().unwrap_or(0);
            let hi2 = data.get(0xA000 + base + y).copied().unwrap_or(0);
            for x in 0..4 {
                let s = 7 - x;
                let pen = (((lo0 >> s) & 1) << 2) | (((lo1 >> s) & 1) << 1) | ((lo2 >> s) & 1);
                pixels[(tile * 8 + y) * 12 + x] = pen;
            }
            for x in 0..8 {
                let s = 7 - x;
                let pen = (((hi0 >> s) & 1) << 2) | (((hi1 >> s) & 1) << 1) | ((hi2 >> s) & 1);
                pixels[(tile * 8 + y) * 12 + 4 + x] = pen;
            }
        }
    }
    GfxSheet { tile_w: 12, tile_h: 8, count, pixels }
}

/// Rearranges `spelunkr` / `spelunk2` `gfx3` ROM_CONTINUE layout from linear 3x 16 KiB loads.
fn rearrange_spelunk_gfx3(raw: &[u8], is_spelunk2: bool) -> Vec<u8> {
    let mut out = vec![0u8; 0xC000];
    let normal_dsts: [usize; 8] = [0x0000, 0x2000, 0x0800, 0x2800, 0x1000, 0x3000, 0x1800, 0x3800];
    let sp2_plane0: [usize; 8] = [0x0000, 0x2000, 0x0800, 0x2800, 0x0000, 0x3000, 0x0800, 0x3800];
    let sp1_plane0: [usize; 8] = [0x0000, 0x2000, 0x0800, 0x2800, 0x1000, 0x3000, 0x0800, 0x3800];
    for plane in 0..3 {
        let dsts = if plane == 0 {
            if is_spelunk2 { &sp2_plane0 } else { &sp1_plane0 }
        } else {
            &normal_dsts
        };
        for (chunk, &dst_off) in dsts.iter().enumerate() {
            let src_start = plane * 0x4000 + chunk * 0x0800;
            let dst_start = plane * 0x4000 + dst_off;
            if src_start + 0x0800 <= raw.len() && dst_start + 0x0800 <= out.len() {
                out[dst_start..dst_start + 0x0800]
                    .copy_from_slice(&raw[src_start..src_start + 0x0800]);
            }
        }
    }
    out
}

/// Rearranges `kidnikib` / `yanjamar` `gfx2` ROM_CONTINUE layout from linear 6x 32 KiB loads.
fn rearrange_kidnikib_gfx2(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; 0x30000];
    let map: [(usize, usize, usize); 6] = [
        (0x00000, 0x00000, 0x0C000),
        (0x08000, 0x08000, 0x04000),
        (0x10000, 0x10000, 0x1C000),
        (0x18000, 0x18000, 0x14000),
        (0x20000, 0x20000, 0x2C000),
        (0x28000, 0x28000, 0x24000),
    ];
    for (src, dst0, dst1) in map {
        if src + 0x8000 <= raw.len() {
            out[dst0..dst0 + 0x4000].copy_from_slice(&raw[src..src + 0x4000]);
            out[dst1..dst1 + 0x4000].copy_from_slice(&raw[src + 0x4000..src + 0x8000]);
        }
    }
    out
}

/// Irem M62 arcade board driver instance.
pub struct M62Driver {
    desc: &'static RomSetDesc,
    variant: M62Variant,
    cpu: Z80Cpu,
    main_rom: Vec<u8>,
    work_ram: [u8; 0x1000],
    tile_ram: [u8; 0x2000],
    text_ram: [u8; 0x1000],
    sprite_ram: [u8; 0x0200],
    scroll_ram: [u8; 0x0040],
    sprite_height_prom: [u8; 32],
    chr_palette: Vec<[u8; 4]>,
    spr_palette: Vec<[u8; 4]>,
    fg_palette: Vec<[u8; 4]>,
    chr_gfx: GfxSheet,
    spr_gfx: GfxSheet,
    fg_gfx: GfxSheet,
    audio: IremAudio,
    audio_sync_cycle: u64,
    vblank_irq: bool,
    flipscreen: bool,
    bg_hscroll: i32,
    bg_vscroll: i32,
    kidniki_bg_bank: u8,
    kidniki_text_vscroll: i32,
    ldrun3_mask: bool,
    spelunkr_palbank: u8,
    bank1: u8,
    bank2: u8,
    ldrun2_bankswap: u8,
    ldrun2_bankctrl: [u8; 2],
    config: DriverConfig,
    fb: Framebuffer,
}

struct M62Bus<'a> {
    variant: M62Variant,
    main_rom: &'a [u8],
    work_ram: &'a mut [u8; 0x1000],
    tile_ram: &'a mut [u8; 0x2000],
    text_ram: &'a mut [u8; 0x1000],
    sprite_ram: &'a mut [u8; 0x0200],
    scroll_ram: &'a mut [u8; 0x0040],
    audio: &'a mut IremAudio,
    audio_sync_cycle: &'a mut u64,
    cpu_clock_hz: u64,
    render_audio: bool,
    vblank_irq: &'a mut bool,
    flipscreen: &'a mut bool,
    bg_hscroll: &'a mut i32,
    bg_vscroll: &'a mut i32,
    kidniki_bg_bank: &'a mut u8,
    kidniki_text_vscroll: &'a mut i32,
    ldrun3_mask: &'a mut bool,
    spelunkr_palbank: &'a mut u8,
    bank1: &'a mut u8,
    bank2: &'a mut u8,
    ldrun2_bankswap: &'a mut u8,
    ldrun2_bankctrl: &'a mut [u8; 2],
    ports: [u8; 5],
}

impl M62Bus<'_> {
    #[inline]
    fn read_bank(&self, base: usize, bank_idx: u8, bank_size: usize, offset: usize) -> u8 {
        let addr = base + usize::from(bank_idx) * bank_size + offset;
        self.main_rom.get(addr).copied().unwrap_or(0xFF)
    }

    fn sync_audio(&mut self, at: u64) {
        if at > *self.audio_sync_cycle {
            let delta = at - *self.audio_sync_cycle;
            *self.audio_sync_cycle = at;
            self.audio.step_for_main_cycles(delta, self.cpu_clock_hz, self.render_audio);
        }
    }
}

impl Z80Bus for M62Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let a = usize::from(addr);
        match self.variant {
            M62Variant::Kungfum => match addr {
                0x0000..=0x7FFF => self.main_rom.get(a).copied().unwrap_or(0xFF),
                0xD000..=0xDFFF => self.tile_ram[a - 0xD000],
                0xE000..=0xEFFF => self.work_ram[a - 0xE000],
                _ => 0xFF,
            },
            M62Variant::Battroad => match addr {
                0x0000..=0x7FFF => self.main_rom.get(a).copied().unwrap_or(0xFF),
                0xA000..=0xBFFF => self.read_bank(0x10000, *self.bank1 & 0x0F, 0x2000, a - 0xA000),
                0xC800..=0xCFFF => self.text_ram[a - 0xC800],
                0xD000..=0xDFFF => self.tile_ram[a - 0xD000],
                0xE000..=0xEFFF => self.work_ram[a - 0xE000],
                _ => 0xFF,
            },
            M62Variant::Ldrun => match addr {
                0x0000..=0x7FFF => self.main_rom.get(a).copied().unwrap_or(0xFF),
                0xD000..=0xDFFF => self.tile_ram[a - 0xD000],
                0xE000..=0xEFFF => self.work_ram[a - 0xE000],
                _ => 0xFF,
            },
            M62Variant::Ldrun2 => match addr {
                0x0000..=0x7FFF => self.main_rom.get(a).copied().unwrap_or(0xFF),
                0x8000..=0x9FFF => self.read_bank(0x10000, *self.bank1 & 0x01, 0x2000, a - 0x8000),
                0xD000..=0xDFFF => self.tile_ram[a - 0xD000],
                0xE000..=0xEFFF => self.work_ram[a - 0xE000],
                _ => 0xFF,
            },
            M62Variant::Ldrun3 => match addr {
                0x0000..=0xBFFF => self.main_rom.get(a).copied().unwrap_or(0xFF),
                0xC800 => 5,
                0xCC00 | 0xCFFF => 7,
                0xD000..=0xDFFF => self.tile_ram[a - 0xD000],
                0xE000..=0xEFFF => self.work_ram[a - 0xE000],
                _ => 0xFF,
            },
            M62Variant::Ldrun4 => match addr {
                0x0000..=0x7FFF => self.main_rom.get(a).copied().unwrap_or(0xFF),
                0x8000..=0xBFFF => self.read_bank(0x10000, *self.bank1 & 0x01, 0x4000, a - 0x8000),
                0xD000..=0xDFFF => self.tile_ram[a - 0xD000],
                0xE000..=0xEFFF => self.work_ram[a - 0xE000],
                _ => 0xFF,
            },
            M62Variant::Lotlot => match addr {
                0x0000..=0x7FFF => self.main_rom.get(a).copied().unwrap_or(0xFF),
                0xA000..=0xAFFF => self.text_ram[a - 0xA000],
                0xD000..=0xDFFF => self.tile_ram[a - 0xD000],
                0xE000..=0xEFFF => self.work_ram[a - 0xE000],
                _ => 0xFF,
            },
            M62Variant::Kidniki => match addr {
                0x0000..=0x7FFF => self.main_rom.get(a).copied().unwrap_or(0xFF),
                0x8000..=0x9FFF => self.read_bank(0x10000, *self.bank1 & 0x0F, 0x2000, a - 0x8000),
                0xA000..=0xAFFF => self.tile_ram[a - 0xA000],
                0xD000..=0xDFFF => self.text_ram[a - 0xD000],
                0xE000..=0xEFFF => self.work_ram[a - 0xE000],
                _ => 0xFF,
            },
            M62Variant::Spelunkr => match addr {
                0x0000..=0x7FFF => self.main_rom.get(a).copied().unwrap_or(0xFF),
                0x8000..=0x9FFF => self.read_bank(0x10000, *self.bank1 & 0x03, 0x2000, a - 0x8000),
                0xA000..=0xBFFF => self.tile_ram[a - 0xA000],
                0xC800..=0xCFFF => self.text_ram[a - 0xC800],
                0xE000..=0xEFFF => self.work_ram[a - 0xE000],
                _ => 0xFF,
            },
            M62Variant::Spelunk2 => match addr {
                0x0000..=0x7FFF => self.main_rom.get(a).copied().unwrap_or(0xFF),
                0x8000..=0x8FFF => self.read_bank(0x20000, *self.bank1 & 0x03, 0x1000, a - 0x8000),
                0x9000..=0x9FFF => self.read_bank(0x10000, *self.bank2 & 0x0F, 0x1000, a - 0x9000),
                0xA000..=0xBFFF => self.tile_ram[a - 0xA000],
                0xC800..=0xCFFF => self.text_ram[a - 0xC800],
                0xE000..=0xEFFF => self.work_ram[a - 0xE000],
                _ => 0xFF,
            },
            M62Variant::Youjyudn => match addr {
                0x0000..=0x7FFF => self.main_rom.get(a).copied().unwrap_or(0xFF),
                0x8000..=0xBFFF => self.read_bank(0x10000, *self.bank1 & 0x01, 0x4000, a - 0x8000),
                0xC800..=0xCFFF => self.text_ram[a - 0xC800],
                0xD000..=0xD7FF => self.tile_ram[a - 0xD000],
                0xE000..=0xEFFF => self.work_ram[a - 0xE000],
                _ => 0xFF,
            },
            M62Variant::Horizon => match addr {
                0x0000..=0xBFFF => self.main_rom.get(a).copied().unwrap_or(0xFF),
                0xC000..=0xC1FF => self.sprite_ram[a - 0xC000],
                0xC800..=0xC83F => self.scroll_ram[a - 0xC800],
                0xD000..=0xDFFF => self.tile_ram[a - 0xD000],
                0xE000..=0xEFFF => self.work_ram[a - 0xE000],
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        let a = usize::from(addr);
        match self.variant {
            M62Variant::Kungfum => match addr {
                0xA000 => *self.bg_hscroll = (*self.bg_hscroll & 0xFF00) | i32::from(val),
                0xB000 => *self.bg_hscroll = (*self.bg_hscroll & 0x00FF) | (i32::from(val) << 8),
                0xC000..=0xC0FF => self.sprite_ram[a - 0xC000] = val,
                0xD000..=0xDFFF => self.tile_ram[a - 0xD000] = val,
                0xE000..=0xEFFF => self.work_ram[a - 0xE000] = val,
                _ => {}
            },
            M62Variant::Battroad => match addr {
                0xC000..=0xC0FF => self.sprite_ram[a - 0xC000] = val,
                0xC800..=0xCFFF => self.text_ram[a - 0xC800] = val,
                0xD000..=0xDFFF => self.tile_ram[a - 0xD000] = val,
                0xE000..=0xEFFF => self.work_ram[a - 0xE000] = val,
                _ => {}
            },
            M62Variant::Ldrun | M62Variant::Ldrun2 | M62Variant::Ldrun3 => match addr {
                0xC000..=0xC0FF => self.sprite_ram[a - 0xC000] = val,
                0xD000..=0xDFFF => self.tile_ram[a - 0xD000] = val,
                0xE000..=0xEFFF => self.work_ram[a - 0xE000] = val,
                _ => {}
            },
            M62Variant::Ldrun4 => match addr {
                0xC000..=0xC0FF => self.sprite_ram[a - 0xC000] = val,
                0xC800 => *self.bank1 = val & 0x01,
                0xD000..=0xDFFF => self.tile_ram[a - 0xD000] = val,
                0xE000..=0xEFFF => self.work_ram[a - 0xE000] = val,
                _ => {}
            },
            M62Variant::Lotlot => match addr {
                0xA000..=0xAFFF => self.text_ram[a - 0xA000] = val,
                0xC000..=0xC0FF => self.sprite_ram[a - 0xC000] = val,
                0xD000..=0xDFFF => self.tile_ram[a - 0xD000] = val,
                0xE000..=0xEFFF => self.work_ram[a - 0xE000] = val,
                _ => {}
            },
            M62Variant::Kidniki => match addr {
                0xA000..=0xAFFF => self.tile_ram[a - 0xA000] = val,
                0xC000..=0xC0FF => self.sprite_ram[a - 0xC000] = val,
                0xD000..=0xDFFF => self.text_ram[a - 0xD000] = val,
                0xE000..=0xEFFF => self.work_ram[a - 0xE000] = val,
                _ => {}
            },
            M62Variant::Spelunkr => match addr {
                0xA000..=0xBFFF => self.tile_ram[a - 0xA000] = val,
                0xC000..=0xC0FF => self.sprite_ram[a - 0xC000] = val,
                0xC800..=0xCFFF => self.text_ram[a - 0xC800] = val,
                0xD000 => *self.bg_vscroll = (*self.bg_vscroll & 0xFF00) | i32::from(val),
                0xD001 => *self.bg_vscroll = (*self.bg_vscroll & 0x00FF) | (i32::from(val) << 8),
                0xD002 => *self.bg_hscroll = (*self.bg_hscroll & 0xFF00) | i32::from(val),
                0xD003 => *self.bg_hscroll = (*self.bg_hscroll & 0x00FF) | (i32::from(val) << 8),
                0xD004 => *self.bank1 = val & 0x03,
                0xD005 => *self.spelunkr_palbank = val & 0x01,
                0xE000..=0xEFFF => self.work_ram[a - 0xE000] = val,
                _ => {}
            },
            M62Variant::Spelunk2 => match addr {
                0xA000..=0xBFFF => self.tile_ram[a - 0xA000] = val,
                0xC000..=0xC0FF => self.sprite_ram[a - 0xC000] = val,
                0xC800..=0xCFFF => self.text_ram[a - 0xC800] = val,
                0xD000 => *self.bg_vscroll = (*self.bg_vscroll & 0xFF00) | i32::from(val),
                0xD001 => *self.bg_hscroll = (*self.bg_hscroll & 0xFF00) | i32::from(val),
                0xD002 => {
                    *self.bg_hscroll =
                        (*self.bg_hscroll & 0x00FF) | (i32::from((val & 0x02) >> 1) << 8);
                    *self.bg_vscroll = (*self.bg_vscroll & 0x00FF) | (i32::from(val & 0x01) << 8);
                    *self.spelunkr_palbank = (val & 0x0C) >> 2;
                }
                0xD003 => {
                    *self.bank1 = (val & 0xC0) >> 6;
                    *self.bank2 = (val & 0x3C) >> 2;
                }
                0xE000..=0xEFFF => self.work_ram[a - 0xE000] = val,
                _ => {}
            },
            M62Variant::Youjyudn => match addr {
                0xC000..=0xC0FF => self.sprite_ram[a - 0xC000] = val,
                0xC800..=0xCFFF => self.text_ram[a - 0xC800] = val,
                0xD000..=0xD7FF => self.tile_ram[a - 0xD000] = val,
                0xE000..=0xEFFF => self.work_ram[a - 0xE000] = val,
                _ => {}
            },
            M62Variant::Horizon => match addr {
                0xC000..=0xC1FF => self.sprite_ram[a - 0xC000] = val,
                0xC800..=0xC83F => self.scroll_ram[a - 0xC800] = val,
                0xD000..=0xDFFF => self.tile_ram[a - 0xD000] = val,
                0xE000..=0xEFFF => self.work_ram[a - 0xE000] = val,
                _ => {}
            },
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        match p {
            0x00..=0x04 => self.ports[usize::from(p)],
            0x80 if self.variant == M62Variant::Ldrun2 => {
                if *self.ldrun2_bankswap > 0 {
                    *self.ldrun2_bankswap -= 1;
                    if *self.ldrun2_bankswap == 0 {
                        *self.bank1 = 1;
                    }
                }
                0
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, val: u8, at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        match p {
            0x00 => {
                self.sync_audio(at);
                self.audio.write_cmd(val);
            }
            0x01 => {
                let dsw2_flip = (!self.ports[4]) & 0x01;
                *self.flipscreen = ((val ^ dsw2_flip) & 0x01) != 0;
            }
            _ => match (self.variant, p) {
                (M62Variant::Battroad, 0x80) => {
                    *self.bg_vscroll = (*self.bg_vscroll & 0xFF00) | i32::from(val);
                }
                (M62Variant::Battroad, 0x81) => {
                    *self.bg_hscroll = (*self.bg_hscroll & 0x00FF) | (i32::from(val) << 8);
                }
                (M62Variant::Battroad, 0x82) => {
                    *self.bg_hscroll = (*self.bg_hscroll & 0xFF00) | i32::from(val);
                }
                (M62Variant::Battroad, 0x83) => {
                    *self.bank1 = val & 0x0F;
                }
                (M62Variant::Ldrun2, 0x80) => {
                    const BANKS: [u8; 30] = [
                        0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 1, 0, 1, 1, 1,
                        1, 1, 1, 1, 1,
                    ];
                    self.ldrun2_bankctrl[0] = val;
                    if (1..=30).contains(&val) {
                        *self.bank1 = BANKS[usize::from(val - 1)];
                    }
                }
                (M62Variant::Ldrun2, 0x81) => {
                    self.ldrun2_bankctrl[1] = val;
                    if self.ldrun2_bankctrl[0] == 0x01 && val == 0x0D {
                        *self.ldrun2_bankswap = 2;
                    } else {
                        *self.ldrun2_bankswap = 0;
                    }
                }
                (M62Variant::Ldrun3, 0x80) => {
                    *self.bg_vscroll = (*self.bg_vscroll & 0xFF00) | i32::from(val);
                }
                (M62Variant::Ldrun3, 0x81) => {
                    *self.ldrun3_mask = (val & 0x01) != 0;
                }
                (M62Variant::Ldrun4, 0x82) => {
                    *self.bg_hscroll = (*self.bg_hscroll & 0x00FF) | (i32::from(val) << 8);
                }
                (M62Variant::Ldrun4, 0x83) => {
                    *self.bg_hscroll = (*self.bg_hscroll & 0xFF00) | i32::from(val);
                }
                (M62Variant::Kidniki, 0x80) => {
                    *self.bg_hscroll = (*self.bg_hscroll & 0xFF00) | i32::from(val);
                }
                (M62Variant::Kidniki, 0x81) => {
                    *self.bg_hscroll = (*self.bg_hscroll & 0x00FF) | (i32::from(val) << 8);
                }
                (M62Variant::Kidniki, 0x82) => {
                    *self.kidniki_text_vscroll =
                        (*self.kidniki_text_vscroll & 0xFF00) | i32::from(val);
                }
                (M62Variant::Kidniki, 0x83) => {
                    *self.kidniki_text_vscroll =
                        (*self.kidniki_text_vscroll & 0x00FF) | (i32::from(val) << 8);
                }
                (M62Variant::Kidniki, 0x84) => {
                    *self.kidniki_bg_bank = val & 0x01;
                }
                (M62Variant::Kidniki, 0x85) => {
                    *self.bank1 = val & 0x0F;
                }
                (M62Variant::Youjyudn, 0x80) => {
                    *self.bg_hscroll = (*self.bg_hscroll & 0x00FF) | (i32::from(val) << 8);
                }
                (M62Variant::Youjyudn, 0x81) => {
                    *self.bg_hscroll = (*self.bg_hscroll & 0xFF00) | i32::from(val);
                }
                (M62Variant::Youjyudn, 0x83) => {
                    *self.bank1 = val & 0x01;
                }
                _ => {}
            },
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.vblank_irq
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if *self.vblank_irq { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.vblank_irq = false;
        0xFF
    }
}

impl M62Driver {
    fn build_ports(&self, input: &FrameInput) -> [u8; 5] {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut system = 0xFFu8;
        if p1.has(ArcadePad::START) {
            system &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            system &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            system &= !0x04;
        }
        if p1.has(ArcadePad::COIN) {
            system &= !0x08;
        }

        let mut in1 = 0xFFu8;
        if p1.has(ArcadePad::RIGHT) {
            in1 &= !0x01;
        }
        if p1.has(ArcadePad::LEFT) {
            in1 &= !0x02;
        }
        if p1.has(ArcadePad::DOWN) {
            in1 &= !0x04;
        }
        if p1.has(ArcadePad::UP) {
            in1 &= !0x08;
        }
        if p1.has(ArcadePad::BTN2) {
            in1 &= !0x20;
        }
        if p1.has(ArcadePad::BTN1) {
            in1 &= !0x80;
        }

        let mut in2 = 0xFFu8;
        if p2.has(ArcadePad::RIGHT) {
            in2 &= !0x01;
        }
        if p2.has(ArcadePad::LEFT) {
            in2 &= !0x02;
        }
        if p2.has(ArcadePad::DOWN) {
            in2 &= !0x04;
        }
        if p2.has(ArcadePad::UP) {
            in2 &= !0x08;
        }
        if p2.has(ArcadePad::COIN) {
            in2 &= !0x10;
        }
        if p2.has(ArcadePad::BTN2) {
            in2 &= !0x20;
        }
        if p2.has(ArcadePad::BTN1) {
            in2 &= !0x80;
        }

        let mut dsw1 = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            0xFF
        };
        if self.config.free_play && self.variant != M62Variant::Horizon {
            dsw1 &= 0x0F; // Coin Mode 1 Free Play = 0x00 in bits 7..4.
        }
        match self.config.difficulty {
            Difficulty::Hard | Difficulty::Hardest => match self.variant {
                M62Variant::Kungfum => dsw1 &= !0x01,
                M62Variant::Battroad | M62Variant::Kidniki => dsw1 &= !0x04,
                _ => {}
            },
            _ => {}
        }

        let mut dsw2 = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            self.variant.default_dsw2()
        };
        if input.service_active || p1.has(ArcadePad::TEST) {
            dsw2 &= !0x80;
        }

        [system, in1, in2, dsw1, dsw2]
    }

    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);
        let width = self.variant.width() as i32;
        let min_x = self.variant.vis_min_x();

        match self.variant {
            M62Variant::Kungfum => {
                self.draw_kungfum_bg(min_x, width, 0);
                self.draw_sprites(min_x, width, 0x1F, 0x00, 0x00);
                self.draw_kungfum_bg(min_x, width, 1);
            }
            M62Variant::Ldrun | M62Variant::Ldrun2 => {
                let threshold = if self.variant == M62Variant::Ldrun { 0x0C } else { 0x04 };
                self.draw_ldrun_bg(min_x, width, threshold, false);
                self.draw_sprites(min_x, width, 0x0F, 0x10, 0x00);
                self.draw_ldrun_bg(min_x, width, threshold, true);
                self.draw_sprites(min_x, width, 0x0F, 0x10, 0x10);
            }
            M62Variant::Ldrun3 => {
                self.draw_ldrun_bg(min_x, width, 0x04, false);
                self.draw_sprites(min_x, width, 0x0F, 0x10, 0x00);
                self.draw_ldrun_bg(min_x, width, 0x04, true);
                self.draw_sprites(min_x, width, 0x0F, 0x10, 0x10);
                if self.ldrun3_mask {
                    for y in (0..8).chain(248..256) {
                        for x in 0..width {
                            self.fb.put_pixel_prio(x, y, [0, 0, 0, 0xFF], 0);
                        }
                    }
                }
            }
            M62Variant::Battroad => {
                self.draw_battroad_bg(min_x, width, false);
                self.draw_sprites(min_x, width, 0x0F, 0x10, 0x00);
                self.draw_battroad_bg(min_x, width, true);
                self.draw_sprites(min_x, width, 0x0F, 0x10, 0x10);
                self.draw_battroad_fg(min_x, width);
            }
            M62Variant::Ldrun4 => {
                self.draw_ldrun4_bg(min_x, width);
                self.draw_sprites(min_x, width, 0x1F, 0x00, 0x00);
            }
            M62Variant::Lotlot => {
                self.draw_lotlot_bg(min_x, width);
                self.draw_lotlot_fg(min_x, width);
                self.draw_sprites(min_x, width, 0x1F, 0x00, 0x00);
            }
            M62Variant::Kidniki => {
                self.draw_kidniki_bg(min_x, width, false);
                self.draw_sprites(min_x, width, 0x1F, 0x00, 0x00);
                self.draw_kidniki_bg(min_x, width, true);
                self.draw_kidniki_fg(min_x, width);
            }
            M62Variant::Spelunkr => {
                self.draw_spelunk_bg(min_x, width, false);
                self.draw_sprites(min_x, width, 0x1F, 0x00, 0x00);
                self.draw_spelunk_fg(min_x, width, -64);
            }
            M62Variant::Spelunk2 => {
                self.draw_spelunk_bg(min_x, width, true);
                self.draw_sprites(min_x, width, 0x1F, 0x00, 0x00);
                self.draw_spelunk_fg(min_x, width, -65);
            }
            M62Variant::Youjyudn => {
                self.draw_youjyudn_bg(min_x, width, false);
                self.draw_sprites(min_x, width, 0x1F, 0x00, 0x00);
                self.draw_youjyudn_bg(min_x, width, true);
                self.draw_youjyudn_fg(min_x, width);
            }
            M62Variant::Horizon => {
                self.draw_horizon_bg(min_x, width, false);
                self.draw_sprites(min_x, width, 0x1F, 0x00, 0x00);
                self.draw_horizon_bg(min_x, width, true);
            }
        }
    }

    #[inline]
    fn screen_coords(&self, min_x: i32, fb_x: i32, fb_y: i32) -> (i32, i32) {
        let sx = min_x + fb_x;
        if self.flipscreen { (511 - sx, 255 - fb_y) } else { (sx, fb_y) }
    }

    fn draw_kungfum_bg(&mut self, min_x: i32, width: i32, category: u8) {
        for fb_y in 0..256i32 {
            for fb_x in 0..width {
                let (sx, sy) = self.screen_coords(min_x, fb_x, fb_y);
                let row = (sy >> 3) & 31;
                let scrollx = if row < 6 { 0 } else { self.bg_hscroll };
                let mx = (sx + scrollx).rem_euclid(512);
                let col = (mx >> 3) as usize;
                let tile_idx = (row as usize) * 64 + col;
                let color_byte = self.tile_ram[tile_idx + 0x800];
                let tile_cat = u8::from(row < 6 || ((color_byte & 0x1F) >> 1) > 0x0C);
                if tile_cat != category {
                    continue;
                }
                let code =
                    usize::from(self.tile_ram[tile_idx]) | (usize::from(color_byte & 0xC0) << 2);
                let flipx = (color_byte & 0x20) != 0;
                let px = if flipx { 7 - (mx & 7) } else { mx & 7 } as usize;
                let py = (sy & 7) as usize;
                let pen = self.chr_gfx.pixel(code, px, py);
                let pal_idx = usize::from(color_byte & 0x1F) * 8 + usize::from(pen);
                if let Some(&rgba) = self.chr_palette.get(pal_idx) {
                    self.fb.put_pixel_prio(fb_x, fb_y, rgba, 0);
                }
            }
        }
    }

    fn draw_ldrun_bg(&mut self, min_x: i32, width: i32, threshold: u8, front: bool) {
        for fb_y in 0..256i32 {
            for fb_x in 0..width {
                let (sx, sy) = self.screen_coords(min_x, fb_x, fb_y);
                let mx = (sx + self.bg_hscroll).rem_euclid(512);
                let my = (sy + self.bg_vscroll).rem_euclid(256);
                let tile_idx = ((my >> 3) as usize) * 64 + ((mx >> 3) as usize);
                let code_lo = self.tile_ram[tile_idx << 1];
                let attr = self.tile_ram[(tile_idx << 1) | 1];
                let high_prio = ((attr & 0x1F) >> 1) >= threshold;
                if front && !high_prio {
                    continue;
                }
                let code = usize::from(code_lo) | (usize::from(attr & 0xC0) << 2);
                let flipx = (attr & 0x20) != 0;
                let px = if flipx { 7 - (mx & 7) } else { mx & 7 } as usize;
                let py = (my & 7) as usize;
                let pen = self.chr_gfx.pixel(code, px, py);
                if front && pen == 0 {
                    continue;
                }
                let pal_idx = usize::from(attr & 0x1F) * 8 + usize::from(pen);
                if let Some(&rgba) = self.chr_palette.get(pal_idx) {
                    self.fb.put_pixel_prio(fb_x, fb_y, rgba, 0);
                }
            }
        }
    }

    fn draw_battroad_bg(&mut self, min_x: i32, width: i32, front: bool) {
        for fb_y in 0..256i32 {
            for fb_x in 0..width {
                let (sx, sy) = self.screen_coords(min_x, fb_x, fb_y);
                let mx = (sx + self.bg_hscroll).rem_euclid(512);
                let my = (sy + self.bg_vscroll).rem_euclid(256);
                let tile_idx = ((my >> 3) as usize) * 64 + ((mx >> 3) as usize);
                let code_lo = self.tile_ram[tile_idx << 1];
                let attr = self.tile_ram[(tile_idx << 1) | 1];
                let high_prio = ((attr & 0x1F) >> 1) >= 0x04;
                if front && !high_prio {
                    continue;
                }
                let code = usize::from(code_lo)
                    | (usize::from(attr & 0x40) << 3)
                    | (usize::from(attr & 0x10) << 4);
                let flipx = (attr & 0x20) != 0;
                let px = if flipx { 7 - (mx & 7) } else { mx & 7 } as usize;
                let py = (my & 7) as usize;
                let pen = self.chr_gfx.pixel(code, px, py);
                if front && pen == 0 {
                    continue;
                }
                let pal_idx = usize::from(attr & 0x0F) * 8 + usize::from(pen);
                if let Some(&rgba) = self.chr_palette.get(pal_idx) {
                    self.fb.put_pixel_prio(fb_x, fb_y, rgba, 0);
                }
            }
        }
    }

    fn draw_battroad_fg(&mut self, min_x: i32, width: i32) {
        for fb_y in 0..256i32 {
            for fb_x in 0..width {
                let (sx, sy) = self.screen_coords(min_x, fb_x, fb_y);
                let mx = (sx + 128).rem_euclid(256);
                let my = sy.rem_euclid(256);
                let tile_idx = ((my >> 3) as usize) * 32 + ((mx >> 3) as usize);
                let code_lo = self.text_ram[tile_idx << 1];
                let attr = self.text_ram[(tile_idx << 1) | 1];
                let code = usize::from(code_lo)
                    | (usize::from(attr & 0x40) << 3)
                    | (usize::from(attr & 0x10) << 4);
                let pen = self.fg_gfx.pixel(code, (mx & 7) as usize, (my & 7) as usize);
                if pen == 0 {
                    continue;
                }
                let pal_idx =
                    (usize::from(attr & 0x0F) * 4 + usize::from(pen)) % self.fg_palette.len();
                self.fb.put_pixel_prio(fb_x, fb_y, self.fg_palette[pal_idx], 0);
            }
        }
    }

    fn draw_ldrun4_bg(&mut self, min_x: i32, width: i32) {
        let scrollx = self.bg_hscroll - 2;
        for fb_y in 0..256i32 {
            for fb_x in 0..width {
                let (sx, sy) = self.screen_coords(min_x, fb_x, fb_y);
                let mx = (sx + scrollx).rem_euclid(512);
                let my = sy.rem_euclid(256);
                let tile_idx = ((my >> 3) as usize) * 64 + ((mx >> 3) as usize);
                let code_lo = self.tile_ram[tile_idx << 1];
                let attr = self.tile_ram[(tile_idx << 1) | 1];
                let code = usize::from(code_lo)
                    | (usize::from(attr & 0xC0) << 2)
                    | (usize::from(attr & 0x20) << 5);
                let pen = self.chr_gfx.pixel(code, (mx & 7) as usize, (my & 7) as usize);
                let pal_idx = usize::from(attr & 0x1F) * 8 + usize::from(pen);
                if let Some(&rgba) = self.chr_palette.get(pal_idx) {
                    self.fb.put_pixel_prio(fb_x, fb_y, rgba, 0);
                }
            }
        }
    }

    fn draw_lotlot_bg(&mut self, min_x: i32, width: i32) {
        let map_w = 32 * 12;
        let map_h = 64 * 10;
        let scrollx = self.bg_hscroll - 64;
        let scrolly = self.bg_vscroll + 32;
        for fb_y in 0..256i32 {
            for fb_x in 0..width {
                let (sx, sy) = self.screen_coords(min_x, fb_x, fb_y);
                let mx = (sx + scrollx).rem_euclid(map_w) as usize;
                let my = (sy + scrolly).rem_euclid(map_h) as usize;
                let tile_idx = (my / 10) * 32 + (mx / 12);
                let code_lo = self.tile_ram[tile_idx << 1];
                let attr = self.tile_ram[(tile_idx << 1) | 1];
                let code = usize::from(code_lo) | (usize::from(attr & 0xC0) << 2);
                let flipx = (attr & 0x20) != 0;
                let px = if flipx { 11 - (mx % 12) } else { mx % 12 };
                let pen = self.chr_gfx.pixel(code, px, my % 10);
                let pal_idx = usize::from(attr & 0x1F) * 8 + usize::from(pen);
                if let Some(&rgba) = self.chr_palette.get(pal_idx) {
                    self.fb.put_pixel_prio(fb_x, fb_y, rgba, 0);
                }
            }
        }
    }

    fn draw_lotlot_fg(&mut self, min_x: i32, width: i32) {
        let map_w = 32 * 12;
        let map_h = 64 * 10;
        for fb_y in 0..256i32 {
            for fb_x in 0..width {
                let (sx, sy) = self.screen_coords(min_x, fb_x, fb_y);
                let mx = (sx - 64).rem_euclid(map_w) as usize;
                let my = (sy + 32).rem_euclid(map_h) as usize;
                let tile_idx = (my / 10) * 32 + (mx / 12);
                let code_lo = self.text_ram[tile_idx << 1];
                let attr = self.text_ram[(tile_idx << 1) | 1];
                let code = usize::from(code_lo) | (usize::from(attr & 0xC0) << 2);
                let pen = self.fg_gfx.pixel(code, mx % 12, my % 10);
                if pen == 0 {
                    continue;
                }
                let pal_idx = usize::from(attr & 0x1F) * 8 + usize::from(pen);
                if let Some(&rgba) = self.fg_palette.get(pal_idx) {
                    self.fb.put_pixel_prio(fb_x, fb_y, rgba, 0);
                }
            }
        }
    }

    fn draw_kidniki_bg(&mut self, min_x: i32, width: i32, front: bool) {
        let bank_bits = usize::from(self.kidniki_bg_bank) << 11;
        for fb_y in 0..256i32 {
            for fb_x in 0..width {
                let (sx, sy) = self.screen_coords(min_x, fb_x, fb_y);
                let mx = (sx + self.bg_hscroll).rem_euclid(512);
                let my = sy.rem_euclid(256);
                let tile_idx = ((my >> 3) as usize) * 64 + ((mx >> 3) as usize);
                let code_lo = self.tile_ram[tile_idx << 1];
                let attr = self.tile_ram[(tile_idx << 1) | 1];
                let high_prio = (attr & 0xE0) == 0xE0;
                if front && !high_prio {
                    continue;
                }
                let code = usize::from(code_lo) | (usize::from(attr & 0xE0) << 3) | bank_bits;
                let pen = self.chr_gfx.pixel(code, (mx & 7) as usize, (my & 7) as usize);
                if front && pen == 0 {
                    continue;
                }
                let pal_idx = usize::from(attr & 0x1F) * 8 + usize::from(pen);
                if let Some(&rgba) = self.chr_palette.get(pal_idx) {
                    self.fb.put_pixel_prio(fb_x, fb_y, rgba, 0);
                }
            }
        }
    }

    fn draw_kidniki_fg(&mut self, min_x: i32, width: i32) {
        let map_w = 32 * 12;
        let map_h = 64 * 8;
        let scrolly = self.kidniki_text_vscroll + 128;
        for fb_y in 0..256i32 {
            for fb_x in 0..width {
                let (sx, sy) = self.screen_coords(min_x, fb_x, fb_y);
                let mx = (sx - 64).rem_euclid(map_w) as usize;
                let my = (sy + scrolly).rem_euclid(map_h) as usize;
                let tile_idx = (my >> 3) * 32 + (mx / 12);
                let code_lo = self.text_ram[tile_idx << 1];
                let attr = self.text_ram[(tile_idx << 1) | 1];
                let code = usize::from(code_lo) | (usize::from(attr & 0xC0) << 2);
                let pen = self.fg_gfx.pixel(code, mx % 12, my & 7);
                if pen == 0 {
                    continue;
                }
                let pal_idx = usize::from(attr & 0x1F) * 8 + usize::from(pen);
                if let Some(&rgba) = self.chr_palette.get(pal_idx) {
                    self.fb.put_pixel_prio(fb_x, fb_y, rgba, 0);
                }
            }
        }
    }

    fn draw_spelunk_bg(&mut self, min_x: i32, width: i32, is_spelunk2: bool) {
        let scrollx = if is_spelunk2 { self.bg_hscroll - 1 } else { self.bg_hscroll };
        let scrolly = self.bg_vscroll + 128;
        let pal_hi = usize::from(self.spelunkr_palbank) << 4;
        for fb_y in 0..256i32 {
            for fb_x in 0..width {
                let (sx, sy) = self.screen_coords(min_x, fb_x, fb_y);
                let mx = (sx + scrollx).rem_euclid(512);
                let my = (sy + scrolly).rem_euclid(512);
                let tile_idx = ((my >> 3) as usize) * 64 + ((mx >> 3) as usize);
                let code_lo = self.tile_ram[tile_idx << 1];
                let attr = self.tile_ram[(tile_idx << 1) | 1];
                let code = if is_spelunk2 {
                    usize::from(code_lo) | (usize::from(attr & 0xF0) << 4)
                } else {
                    usize::from(code_lo)
                        | (usize::from(attr & 0x10) << 4)
                        | (usize::from(attr & 0x20) << 6)
                        | (usize::from(attr & 0xC0) << 3)
                };
                let pen = self.chr_gfx.pixel(code, (mx & 7) as usize, (my & 7) as usize);
                let color = usize::from(attr & 0x0F) | pal_hi;
                let pal_idx = color * 8 + usize::from(pen);
                if let Some(&rgba) = self.chr_palette.get(pal_idx) {
                    self.fb.put_pixel_prio(fb_x, fb_y, rgba, 0);
                }
            }
        }
    }

    fn draw_spelunk_fg(&mut self, min_x: i32, width: i32, fg_scrollx: i32) {
        let map_w = 32 * 12;
        let map_h = 32 * 8;
        let pal_hi = usize::from(self.spelunkr_palbank) << 4;
        for fb_y in 0..256i32 {
            for fb_x in 0..width {
                let (sx, sy) = self.screen_coords(min_x, fb_x, fb_y);
                let mx = (sx + fg_scrollx).rem_euclid(map_w) as usize;
                let my = sy.rem_euclid(map_h) as usize;
                let tile_idx = (my >> 3) * 32 + (mx / 12);
                let code_lo = self.text_ram[tile_idx << 1];
                let attr = self.text_ram[(tile_idx << 1) | 1];
                let code = usize::from(code_lo) | (usize::from(attr & 0x10) << 4);
                let pen = self.fg_gfx.pixel(code, mx % 12, my & 7);
                if pen == 0 {
                    continue;
                }
                let color = usize::from(attr & 0x0F) | pal_hi;
                let pal_idx = color * 8 + usize::from(pen);
                if let Some(&rgba) = self.chr_palette.get(pal_idx) {
                    self.fb.put_pixel_prio(fb_x, fb_y, rgba, 0);
                }
            }
        }
    }

    fn draw_youjyudn_bg(&mut self, min_x: i32, width: i32, front: bool) {
        for fb_y in 0..256i32 {
            for fb_x in 0..width {
                let (sx, sy) = self.screen_coords(min_x, fb_x, fb_y);
                let mx = (sx + self.bg_hscroll).rem_euclid(512);
                let my = sy.rem_euclid(256);
                let tile_idx = ((my >> 4) as usize) * 64 + ((mx >> 3) as usize);
                let code_lo = self.tile_ram[tile_idx << 1];
                let attr = self.tile_ram[(tile_idx << 1) | 1];
                let high_prio = ((attr & 0x1F) >> 1) >= 0x08;
                if front && !high_prio {
                    continue;
                }
                let code = usize::from(code_lo) | (usize::from(attr & 0x60) << 3);
                let pen = self.chr_gfx.pixel(code, (mx & 7) as usize, (my & 15) as usize);
                if front && pen == 0 {
                    continue;
                }
                let pal_idx = usize::from(attr & 0x1F) * 8 + usize::from(pen);
                if let Some(&rgba) = self.chr_palette.get(pal_idx) {
                    self.fb.put_pixel_prio(fb_x, fb_y, rgba, 0);
                }
            }
        }
    }

    fn draw_youjyudn_fg(&mut self, min_x: i32, width: i32) {
        let map_w = 32 * 12;
        let map_h = 32 * 8;
        for fb_y in 0..256i32 {
            for fb_x in 0..width {
                let (sx, sy) = self.screen_coords(min_x, fb_x, fb_y);
                let mx = (sx - 64).rem_euclid(map_w) as usize;
                let my = sy.rem_euclid(map_h) as usize;
                let tile_idx = (my >> 3) * 32 + (mx / 12);
                let code_lo = self.text_ram[tile_idx << 1];
                let attr = self.text_ram[(tile_idx << 1) | 1];
                let code = usize::from(code_lo) | (usize::from(attr & 0xC0) << 2);
                let pen = self.fg_gfx.pixel(code, mx % 12, my & 7);
                if pen == 0 {
                    continue;
                }
                // gfx_m62_fg_youjyudn starts at palette entry 128.
                let pal_idx = 128 + usize::from(attr & 0x0F) * 8 + usize::from(pen);
                if let Some(&rgba) = self.chr_palette.get(pal_idx) {
                    self.fb.put_pixel_prio(fb_x, fb_y, rgba, 0);
                }
            }
        }
    }

    fn draw_horizon_bg(&mut self, min_x: i32, width: i32, front: bool) {
        for fb_y in 0..256i32 {
            for fb_x in 0..width {
                let (sx, sy) = self.screen_coords(min_x, fb_x, fb_y);
                let row = ((sy >> 3) & 31) as usize;
                let scrollx = i32::from(self.scroll_ram[row << 1])
                    | (i32::from(self.scroll_ram[(row << 1) | 1]) << 8);
                let mx = (sx + scrollx).rem_euclid(512);
                let tile_idx = row * 64 + ((mx >> 3) as usize);
                let code_lo = self.tile_ram[tile_idx << 1];
                let attr = self.tile_ram[(tile_idx << 1) | 1];
                let high_prio = ((attr & 0x1F) >> 1) >= 0x08;
                if front && !high_prio {
                    continue;
                }
                let code = usize::from(code_lo)
                    | (usize::from(attr & 0xC0) << 2)
                    | (usize::from(attr & 0x20) << 5);
                let pen = self.chr_gfx.pixel(code, (mx & 7) as usize, (sy & 7) as usize);
                if front && pen == 0 {
                    continue;
                }
                let pal_idx = usize::from(attr & 0x1F) * 8 + usize::from(pen);
                if let Some(&rgba) = self.chr_palette.get(pal_idx) {
                    self.fb.put_pixel_prio(fb_x, fb_y, rgba, 0);
                }
            }
        }
    }

    fn draw_sprites(
        &mut self,
        min_x: i32,
        width: i32,
        colormask: u8,
        prioritymask: u8,
        priority: u8,
    ) {
        let spr_bytes = if self.variant == M62Variant::Horizon { 0x200 } else { 0x100 };
        let mut offs = 0usize;
        while offs < spr_bytes {
            let attr0 = self.sprite_ram[offs];
            if (attr0 & prioritymask) == priority {
                let mut code = (i32::from(self.sprite_ram[offs + 4]))
                    | (i32::from(self.sprite_ram[offs + 5] & 0x07) << 8);
                let col = usize::from(attr0 & colormask);
                let mut sx = 256 * i32::from(self.sprite_ram[offs + 7] & 1)
                    + i32::from(self.sprite_ram[offs + 6]);
                let mut sy = 256 + 128
                    - 15
                    - (256 * i32::from(self.sprite_ram[offs + 3] & 1)
                        + i32::from(self.sprite_ram[offs + 2]));
                let mut flipx = (self.sprite_ram[offs + 5] & 0x40) != 0;
                let mut flipy = (self.sprite_ram[offs + 5] & 0x80) != 0;

                let mut i = i32::from(self.sprite_height_prom[((code >> 5) & 0x1F) as usize]);
                if i == 1 {
                    code &= !1;
                    sy -= 16;
                } else if i == 2 {
                    i = 3;
                    code &= !3;
                    sy -= 3 * 16;
                }

                if self.flipscreen {
                    sx = 496 - sx;
                    sy = 242 - i * 16 - sy;
                    flipx = !flipx;
                    flipy = !flipy;
                }

                let incr = if flipy {
                    code += i;
                    -1
                } else {
                    1
                };

                while i >= 0 {
                    let tile_code = (code + i * incr) as usize;
                    let draw_y = sy + 16 * i;
                    for py in 0..16i32 {
                        let fy = draw_y + py;
                        if !(0..256).contains(&fy) {
                            continue;
                        }
                        let src_y = if flipy { 15 - py } else { py } as usize;
                        for px in 0..16i32 {
                            let fx = sx + px - min_x;
                            if !(0..width).contains(&fx) {
                                continue;
                            }
                            let src_x = if flipx { 15 - px } else { px } as usize;
                            let pen = self.spr_gfx.pixel(tile_code, src_x, src_y);
                            if pen == 0 {
                                continue;
                            }
                            let pal_idx = col * 8 + usize::from(pen);
                            if let Some(&rgba) = self.spr_palette.get(pal_idx) {
                                self.fb.put_pixel_prio(fx, fy, rgba, 0);
                            }
                        }
                    }
                    i -= 1;
                }
            }
            offs += 8;
        }
    }
}

impl ArcadeDriver for M62Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Irem M62 ({:?}): Z80 @ {:.3} MHz + MC6803 + 2x AY-3-8910 + 2x MSM5205",
            self.variant,
            self.variant.cpu_clock_hz() as f64 / 1_000_000.0
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let ports = self.build_ports(input);
        let cpu_clock = self.variant.cpu_clock_hz();
        let refresh_hz = self.desc.screen.refresh_hz;
        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let frame_cycles =
            ((cpu_clock as f64 / refresh_hz) * (speed_pct as f64 / 100.0)).round() as u64;
        let vblank_cycles =
            frame_cycles * u64::from(VISIBLE_SCANLINES) / u64::from(TOTAL_SCANLINES);

        let start_cycle = self.cpu.cycles();
        self.audio_sync_cycle = start_cycle;
        self.audio.begin_frame();

        // Active display period (scanlines 0..256).
        {
            let mut bus = M62Bus {
                variant: self.variant,
                main_rom: &self.main_rom,
                work_ram: &mut self.work_ram,
                tile_ram: &mut self.tile_ram,
                text_ram: &mut self.text_ram,
                sprite_ram: &mut self.sprite_ram,
                scroll_ram: &mut self.scroll_ram,
                audio: &mut self.audio,
                audio_sync_cycle: &mut self.audio_sync_cycle,
                cpu_clock_hz: cpu_clock,
                render_audio,
                vblank_irq: &mut self.vblank_irq,
                flipscreen: &mut self.flipscreen,
                bg_hscroll: &mut self.bg_hscroll,
                bg_vscroll: &mut self.bg_vscroll,
                kidniki_bg_bank: &mut self.kidniki_bg_bank,
                kidniki_text_vscroll: &mut self.kidniki_text_vscroll,
                ldrun3_mask: &mut self.ldrun3_mask,
                spelunkr_palbank: &mut self.spelunkr_palbank,
                bank1: &mut self.bank1,
                bank2: &mut self.bank2,
                ldrun2_bankswap: &mut self.ldrun2_bankswap,
                ldrun2_bankctrl: &mut self.ldrun2_bankctrl,
                ports,
            };
            self.cpu.run(&mut bus, start_cycle + vblank_cycles);
        }

        if render_video {
            self.render_frame();
        }

        // Assert VBLANK IRQ at scanline 256 and run VBLANK period (scanlines 256..284).
        self.vblank_irq = true;
        {
            let mut bus = M62Bus {
                variant: self.variant,
                main_rom: &self.main_rom,
                work_ram: &mut self.work_ram,
                tile_ram: &mut self.tile_ram,
                text_ram: &mut self.text_ram,
                sprite_ram: &mut self.sprite_ram,
                scroll_ram: &mut self.scroll_ram,
                audio: &mut self.audio,
                audio_sync_cycle: &mut self.audio_sync_cycle,
                cpu_clock_hz: cpu_clock,
                render_audio,
                vblank_irq: &mut self.vblank_irq,
                flipscreen: &mut self.flipscreen,
                bg_hscroll: &mut self.bg_hscroll,
                bg_vscroll: &mut self.bg_vscroll,
                kidniki_bg_bank: &mut self.kidniki_bg_bank,
                kidniki_text_vscroll: &mut self.kidniki_text_vscroll,
                ldrun3_mask: &mut self.ldrun3_mask,
                spelunkr_palbank: &mut self.spelunkr_palbank,
                bank1: &mut self.bank1,
                bank2: &mut self.bank2,
                ldrun2_bankswap: &mut self.ldrun2_bankswap,
                ldrun2_bankctrl: &mut self.ldrun2_bankctrl,
                ports,
            };
            self.cpu.run(&mut bus, start_cycle + frame_cycles);
        }

        let end_cycle = self.cpu.cycles();
        if end_cycle > self.audio_sync_cycle {
            let delta = end_cycle - self.audio_sync_cycle;
            self.audio_sync_cycle = end_cycle;
            self.audio.step_for_main_cycles(delta, cpu_clock, render_audio);
        }
        let _ = self.audio.finish_frame(refresh_hz, render_audio);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.work_ram.fill(0);
        self.tile_ram.fill(0);
        self.text_ram.fill(0);
        self.sprite_ram.fill(0);
        self.scroll_ram.fill(0);
        self.audio.reset();
        self.audio_sync_cycle = 0;
        self.vblank_irq = false;
        self.flipscreen = false;
        self.bg_hscroll = 0;
        self.bg_vscroll = 0;
        self.kidniki_bg_bank = 0;
        self.kidniki_text_vscroll = 0;
        self.ldrun3_mask = false;
        self.spelunkr_palbank = 0;
        self.bank1 = 0;
        self.bank2 = 0;
        self.ldrun2_bankswap = 0;
        self.ldrun2_bankctrl = [0; 2];
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"IM62", 1, |io, _| {
            self.variant.state(io);
            self.cpu.state(io);
            self.work_ram.state(io);
            self.tile_ram.state(io);
            self.text_ram.state(io);
            self.sprite_ram.state(io);
            self.scroll_ram.state(io);
            self.audio.state(io);
            self.audio_sync_cycle.state(io);
            self.vblank_irq.state(io);
            self.flipscreen.state(io);
            self.bg_hscroll.state(io);
            self.bg_vscroll.state(io);
            self.kidniki_bg_bank.state(io);
            self.kidniki_text_vscroll.state(io);
            self.ldrun3_mask.state(io);
            self.spelunkr_palbank.state(io);
            self.bank1.state(io);
            self.bank2.state(io);
            self.ldrun2_bankswap.state(io);
            self.ldrun2_bankctrl.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Constructs an [`M62Driver`] from a loaded ROM set and board configuration.
///
/// # Errors
/// Returns an error if required ROM regions are missing from `rom_set`.
pub fn create(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let variant = M62Variant::from_shortname(rom_set.desc.shortname);
    let mut main_rom = rom_set
        .region("maincpu")
        .ok_or_else(|| format!("m62 '{}': missing 'maincpu' region", rom_set.desc.shortname))?
        .to_vec();

    // Handle kidniki/kidnikiu ROM_CONTINUE(0x28000, 0x8000) for dr12.8l.
    if matches!(rom_set.desc.shortname, "kidniki" | "kidnikiu") && main_rom.len() >= 0x30000 {
        let second_half = main_rom[0x20000..0x28000].to_vec();
        main_rom[0x28000..0x30000].copy_from_slice(&second_half);
        main_rom[0x20000..0x28000].fill(0);
    }

    let audio_rom = rom_set
        .region("audiocpu")
        .ok_or_else(|| format!("m62 '{}': missing 'audiocpu' region", rom_set.desc.shortname))?
        .to_vec();

    let gfx1_raw = rom_set
        .region("gfx1")
        .ok_or_else(|| format!("m62 '{}': missing 'gfx1' region", rom_set.desc.shortname))?;
    let gfx2_raw = rom_set
        .region("gfx2")
        .ok_or_else(|| format!("m62 '{}': missing 'gfx2' region", rom_set.desc.shortname))?;

    // Decode BG tiles.
    let chr_gfx = match variant {
        M62Variant::Lotlot => decode_lotlot_12x10(gfx1_raw),
        M62Variant::Youjyudn => {
            // 3x 32 KiB ROMs where the second 16 KiB half of each is active.
            let mut stripped = vec![0u8; 0x0C000];
            for p in 0..3 {
                let src = p * 0x8000 + 0x4000;
                if src + 0x4000 <= gfx1_raw.len() {
                    stripped[p * 0x4000..(p + 1) * 0x4000]
                        .copy_from_slice(&gfx1_raw[src..src + 0x4000]);
                }
            }
            decode_8x16x3_planar(&stripped)
        }
        _ => decode_8x8x3_planar(gfx1_raw),
    };

    // Decode sprites (handling kidnikib / yanjamar split sprite ROMs).
    let spr_gfx = if matches!(rom_set.desc.shortname, "kidnikib" | "yanjamar") {
        let rearranged = rearrange_kidnikib_gfx2(gfx2_raw);
        decode_16x16x3_sprites(&rearranged)
    } else {
        decode_16x16x3_sprites(gfx2_raw)
    };

    // Decode optional FG layer.
    let fg_gfx = if let Some(gfx3_raw) = rom_set.region("gfx3") {
        match variant {
            M62Variant::Battroad => decode_battroad_fg(gfx3_raw),
            M62Variant::Lotlot => decode_lotlot_12x10(gfx3_raw),
            M62Variant::Kidniki | M62Variant::Youjyudn => decode_kidniki_12x8(gfx3_raw),
            M62Variant::Spelunkr => {
                let rearranged = rearrange_spelunk_gfx3(gfx3_raw, false);
                decode_spelunk_12x8(&rearranged)
            }
            M62Variant::Spelunk2 => {
                let rearranged = rearrange_spelunk_gfx3(gfx3_raw, true);
                decode_spelunk_12x8(&rearranged)
            }
            _ => GfxSheet::empty(),
        }
    } else {
        GfxSheet::empty()
    };

    let mut sprite_height_prom = [0u8; 32];
    if let Some(prom) = rom_set.region("spr_height_prom") {
        let len = prom.len().min(32);
        sprite_height_prom[..len].copy_from_slice(&prom[..len]);
    }

    let chr_proms = rom_set.region("chr_color_proms").unwrap_or(&[]);
    let spr_proms = rom_set.region("spr_color_proms").unwrap_or(&[]);
    let fg_proms = rom_set.region("fg_color_proms");

    let mut chr_palette = if variant == M62Variant::Spelunk2 {
        decode_spelunk2_prom_palette(chr_proms)
    } else {
        decode_m62_prom_palette(chr_proms)
    };
    let mut spr_palette = decode_m62_prom_palette(spr_proms);
    let mut fg_palette = match (variant, fg_proms) {
        (M62Variant::Battroad, Some(p)) => decode_battroad_fg_palette(p),
        (M62Variant::Lotlot, Some(p)) => decode_m62_prom_palette(p),
        _ => Vec::new(),
    };

    if variant == M62Variant::Lotlot && !fg_palette.is_empty() {
        amplify_m62_contrast(&mut chr_palette, &mut spr_palette, Some(&mut fg_palette));
    } else {
        amplify_m62_contrast(&mut chr_palette, &mut spr_palette, None);
    }

    let audio = IremAudio::new(IremAudioVariant::M62, audio_rom);
    let fb = Framebuffer::new(variant.width(), VISIBLE_SCANLINES);

    let mut drv = M62Driver {
        desc: rom_set.desc,
        variant,
        cpu: crate::z80::power_on(),
        main_rom,
        work_ram: [0; 0x1000],
        tile_ram: [0; 0x2000],
        text_ram: [0; 0x1000],
        sprite_ram: [0; 0x0200],
        scroll_ram: [0; 0x0040],
        sprite_height_prom,
        chr_palette,
        spr_palette,
        fg_palette,
        chr_gfx,
        spr_gfx,
        fg_gfx,
        audio,
        audio_sync_cycle: 0,
        vblank_irq: false,
        flipscreen: false,
        bg_hscroll: 0,
        bg_vscroll: 0,
        kidniki_bg_bank: 0,
        kidniki_text_vscroll: 0,
        ldrun3_mask: false,
        spelunkr_palbank: 0,
        bank1: 0,
        bank2: 0,
        ldrun2_bankswap: 0,
        ldrun2_bankctrl: [0; 2],
        config: *config,
        fb,
    };
    drv.reset();
    Ok(Box::new(drv))
}
