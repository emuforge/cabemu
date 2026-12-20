//! Technos Japan Motorola 68000 arcade board drivers:
//!
//! - `technos_ddragon3`: Double Dragon 3, The Combatribes, and WWF WrestleFest
//!   (M68000 + Z80 + YM2151 + OKI6295; 2 or 3 tilemap layers + buffered sprites).
//! - `technos_wwfsstar`: WWF Superstars and bootlegs
//!   (M68000 + Z80 + YM2151 or dual YM2203 + OKI6295; FG0/BG0 + sprites).
//! - `technos_shadfrce`: Shadow Force
//!   (M68000 + Z80 + YM2151 + OKI6295; 4bpp FG, 6bpp BG0/BG1, 5bpp buffered sprites).
//! - `technos_blockout`: Block Out and Agress
//!   (M68000 + Z80 + YM2151 + OKI6295; dual 8-bit bitmap layers + 1bpp wireframe overlay).
//!
//! Hardware architecture derived from audited MAME `mame0289` BSD-3-Clause sources:
//! `src/mame/technos/ddragon3.h`, `ddragon3.cpp`, `ddragon3_v.cpp`, `wwfsstar.cpp`,
//! `shadfrce.cpp`, and `blockout.cpp`.
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, MSM6295, YM2151, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    GfxLayout, SoundLatch, active_low_r_l_u_d_b123, bgr444_rgba, bgr555_rgba, decode_gfx_count,
    player_dirs, state_palette, state_u16_slice,
};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Double Dragon 3 / The Combatribes / WWF WrestleFest.
pub const DRIVER_DDRAGON3: &str = "technos_ddragon3";
/// Board driver identifier for WWF Superstars.
pub const DRIVER_WWFSSTAR: &str = "technos_wwfsstar";
/// Board driver identifier for Shadow Force.
pub const DRIVER_SHADFRCE: &str = "technos_shadfrce";
/// Board driver identifier for Block Out / Agress.
pub const DRIVER_BLOCKOUT: &str = "technos_blockout";

const Z80_CLOCK_HZ: u64 = 3_579_545;
const YM_CLOCK_HZ: u64 = 3_579_545;
const OKI_CLOCK_STD_HZ: u64 = 1_056_000;
const OKI_CLOCK_SHADFRCE_HZ: u64 = 13_495_200 / 8;

/// All four boards share the exact HSync / VTotal timing: `15_625 / 272` Hz (`~57.44485 Hz`).
const SCANLINES_PER_FRAME: u32 = 272;
const HSYNC_HZ: u64 = 15_625;
const Z80_CYCLES_PER_FRAME: u64 = (Z80_CLOCK_HZ * SCANLINES_PER_FRAME as u64) / HSYNC_HZ;

/// Registered M68000 Technos board driver factories.
static M68K_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: DRIVER_DDRAGON3,
        family_name: "Technos Double Dragon 3 / Combatribes / WWF WrestleFest",
        create: create_ddragon3,
    },
    DriverFactory {
        driver_id: DRIVER_WWFSSTAR,
        family_name: "Technos WWF Superstars",
        create: create_wwfsstar,
    },
    DriverFactory {
        driver_id: DRIVER_SHADFRCE,
        family_name: "Technos Shadow Force",
        create: create_shadfrce,
    },
    DriverFactory {
        driver_id: DRIVER_BLOCKOUT,
        family_name: "Technos Block Out / Agress",
        create: create_blockout,
    },
];

/// Returns all 4 M68000-based Technos board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    M68K_DRIVERS
}

/// Returns all static ROM set descriptors for M68000-based Technos boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    super::m68k_roms::ROM_SETS.to_vec()
}

#[inline]
fn combine_u16(dst: &mut u16, val: u16, mask: u16) {
    *dst = (*dst & !mask) | (val & mask);
}

#[inline]
fn read_be_u16(mem: &[u8], off: usize) -> u16 {
    if off + 1 < mem.len() { u16::from_be_bytes([mem[off], mem[off + 1]]) } else { 0xFFFF }
}

#[inline]
fn write_be_u16(mem: &mut [u8], off: usize, val: u16, mask: u16) {
    if off + 1 < mem.len() {
        if (mask & 0xFF00) != 0 {
            mem[off] = (val >> 8) as u8;
        }
        if (mask & 0x00FF) != 0 {
            mem[off + 1] = val as u8;
        }
    }
}

#[inline]
fn scale_rgb(c: [u8; 4], brt: u8) -> [u8; 4] {
    if brt == 0xFF {
        return c;
    }
    let b = u16::from(brt);
    [
        ((u16::from(c[0]) * b) / 255) as u8,
        ((u16::from(c[1]) * b) / 255) as u8,
        ((u16::from(c[2]) * b) / 255) as u8,
        0xFF,
    ]
}

/// Decodes an 8x8 4bpp Technos character ROM (`tiles8x8_layout`).
fn decode_tiles_8x8x4(rom: &[u8]) -> (Vec<u8>, usize) {
    let count = rom.len() / 32;
    let layout = GfxLayout {
        width: 8,
        height: 8,
        plane_offsets: &[0, 2, 4, 6],
        x_offsets: &[1, 0, 65, 64, 129, 128, 193, 192],
        y_offsets: &[0, 8, 16, 24, 32, 40, 48, 56],
        char_increment: 32 * 8,
    };
    (decode_gfx_count(rom, &layout, count), count)
}

/// Decodes a 16x16 4bpp `ddragon3`/`wwfwfest` tile ROM (`wwf_tile_layout`).
fn decode_wwf_tiles_16x16(rom: &[u8]) -> (Vec<u8>, usize) {
    let count = rom.len() / 128;
    let half = (rom.len() / 2) * 8;
    let planes = [8, 0, half + 8, half];
    let layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &planes,
        x_offsets: &[0, 1, 2, 3, 4, 5, 6, 7, 256, 257, 258, 259, 260, 261, 262, 263],
        y_offsets: &[0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240],
        char_increment: 64 * 8,
    };
    (decode_gfx_count(rom, &layout, count), count)
}

/// Decodes a 16x16 4bpp `ddragon3`/`wwfwfest` sprite ROM (`wwf_sprite_layout`).
fn decode_wwf_sprites_16x16(rom: &[u8]) -> (Vec<u8>, usize) {
    let count = rom.len() / 128;
    let q = (rom.len() / 4) * 8;
    let planes = [0, q, q * 2, q * 3];
    let layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &planes,
        x_offsets: &[0, 1, 2, 3, 4, 5, 6, 7, 128, 129, 130, 131, 132, 133, 134, 135],
        y_offsets: &[0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120],
        char_increment: 32 * 8,
    };
    (decode_gfx_count(rom, &layout, count), count)
}

/// Decodes a 16x16 4bpp `wwfsstar` tile/sprite ROM (`tiles16x16_layout`).
fn decode_wwfsstar_16x16(rom: &[u8]) -> (Vec<u8>, usize) {
    let count = rom.len() / 128;
    let half = (rom.len() / 2) * 8;
    let planes = [half, half + 4, 0, 4];
    let layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &planes,
        x_offsets: &[3, 2, 1, 0, 131, 130, 129, 128, 259, 258, 257, 256, 387, 386, 385, 384],
        y_offsets: &[0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120],
        char_increment: 64 * 8,
    };
    (decode_gfx_count(rom, &layout, count), count)
}

/// Decodes a 16x16 5bpp `shadfrce` sprite ROM (`sp16x16x5_layout`).
fn decode_shadfrce_sprites_16x16x5(rom: &[u8]) -> (Vec<u8>, usize) {
    let count = rom.len() / 160;
    let fifth = (rom.len() / 5) * 8;
    let planes = [fifth * 4, fifth * 3, fifth * 2, fifth, 0];
    let layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &planes,
        x_offsets: &[0, 1, 2, 3, 4, 5, 6, 7, 128, 129, 130, 131, 132, 133, 134, 135],
        y_offsets: &[0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120],
        char_increment: 16 * 16,
    };
    (decode_gfx_count(rom, &layout, count), count)
}

/// Decodes a 16x16 6bpp `shadfrce` background tile ROM (`bg16x16x6_layout`).
fn decode_shadfrce_bg_16x16x6(rom: &[u8]) -> (Vec<u8>, usize) {
    let count = rom.len() / 192;
    let third = (rom.len() / 3) * 8;
    let planes = [8, 0, third + 8, third, third * 2 + 8, third * 2];
    let layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &planes,
        x_offsets: &[0, 1, 2, 3, 4, 5, 6, 7, 256, 257, 258, 259, 260, 261, 262, 263],
        y_offsets: &[0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240],
        char_increment: 2 * 16 * 16,
    };
    (decode_gfx_count(rom, &layout, count), count)
}

/// Blits a decoded `w x h` sprite clipped to vertical framebuffer band `[fy0..fy1)`.
#[allow(clippy::too_many_arguments)]
#[inline]
fn blit_tile_band(
    fb: &mut Framebuffer,
    gfx: &[u8],
    tile_count: usize,
    tile_w: usize,
    tile_h: usize,
    tile_idx: usize,
    palette: &[[u8; 4]],
    color_base: usize,
    dx: i32,
    dy: i32,
    flip_x: bool,
    flip_y: bool,
    transparent_pen: Option<u8>,
    fy0: i32,
    fy1: i32,
) {
    if tile_count == 0 || fy0 >= fy1 {
        return;
    }
    let fw = fb.width() as i32;
    let tw = tile_w as i32;
    let th = tile_h as i32;
    if dx + tw <= 0 || dx >= fw || dy + th <= fy0 || dy >= fy1 {
        return;
    }
    let tile_stride = tile_w * tile_h;
    let src_base = (tile_idx % tile_count) * tile_stride;
    if src_base + tile_stride > gfx.len() || palette.is_empty() {
        return;
    }

    let y0 = 0.max(fy0 - dy);
    let y1 = th.min(fy1 - dy);
    let x0 = 0.max(-dx);
    let x1 = tw.min(fw - dx);
    let fb_w = fb.width() as usize;
    let rgba = fb.rgba_mut();
    let pal_len = palette.len();

    for py in y0..y1 {
        let sy = if flip_y { tile_h - 1 - py as usize } else { py as usize };
        let src_row = src_base + sy * tile_w;
        let dst_row = ((dy + py) as usize) * fb_w;
        for px in x0..x1 {
            let sx = if flip_x { tile_w - 1 - px as usize } else { px as usize };
            let pen = gfx[src_row + sx];
            if transparent_pen == Some(pen) {
                continue;
            }
            let cidx = color_base + usize::from(pen);
            let col = if cidx < pal_len { palette[cidx] } else { [0, 0, 0, 0xFF] };
            let off = (dst_row + (dx + px) as usize) * 4;
            rgba[off..off + 4].copy_from_slice(&col);
        }
    }
}

// ============================================================================
// Shared Technos Z80 + YM2151 / 2x YM2203 + OKI6295 Sound Subsystem
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SoundMapKind {
    /// ROM `0x0000..=0x7FFF`, RAM `0x8000..=0x87FF`, YM2151 `0x8800..=0x8801`, OKI `0x9800`, latch `0xA000`.
    Map8800,
    /// ROM `0x0000..=0xBFFF`, RAM `0xC000..=0xC7FF`, YM2151 `0xC800..=0xC801`, OKI `0xD800`, latch `0xE000`, bank `0xE800`.
    MapC800,
    /// Same as `MapC800`, plus extra 4 KiB RAM at `0xF000..=0xFFFF`.
    MapShadfrce,
    /// Bootleg `wwfsstarb2`: 2x YM2203 at `0x8800..=0x8803`, OKI `0x9800`, latch `0xA000`.
    MapWwfsstarB2,
}

struct TechnosSoundState {
    kind: SoundMapKind,
    oki_clock_hz: u64,
    /// MAME's routes of each side of the FM and of the MSM6295.
    ym_route: f64,
    oki_route: f64,
    /// WrestleFest has one speaker, which takes both sides.
    mono: bool,
    z80_rom: Vec<u8>,
    z80_ram: Vec<u8>,
    z80_hi_ram: Vec<u8>,
    oki_rom: Vec<u8>,
    latch: SoundLatch,
    nmi_prev: bool,
    oki_bank: u8,
    ym2151: Ym2151,
    ym2203_1: Ym2203,
    ym2203_2: Ym2203,
    oki: Oki6295,
    last_z80_cycle: u64,
    ym_rem: u64,
    ym2_rem: u64,
    oki_rem: u64,
    render_audio: bool,
    ym_stereo_buf: Vec<i16>,
    ym1_mono_buf: Vec<i16>,
    ym2_mono_buf: Vec<i16>,
    oki_buf: Vec<i16>,
}

impl TechnosSoundState {
    fn new(
        kind: SoundMapKind,
        oki_clock_hz: u64,
        ym_route: f64,
        oki_route: f64,
        z80_rom: Vec<u8>,
        oki_rom: Vec<u8>,
    ) -> Self {
        let hi_ram_len = if kind == SoundMapKind::MapShadfrce { 0x1000 } else { 0 };
        Self {
            kind,
            oki_clock_hz,
            ym_route,
            oki_route,
            mono: false,
            z80_rom,
            z80_ram: vec![0u8; 0x0800],
            z80_hi_ram: vec![0u8; hi_ram_len],
            oki_rom,
            latch: SoundLatch::default(),
            nmi_prev: false,
            oki_bank: 0,
            ym2151: Ym2151::new(),
            ym2203_1: Ym2203::new(),
            ym2203_2: Ym2203::new(),
            oki: Oki6295::new(true),
            last_z80_cycle: 0,
            ym_rem: 0,
            ym2_rem: 0,
            oki_rem: 0,
            render_audio: false,
            ym_stereo_buf: Vec::with_capacity(2048),
            ym1_mono_buf: Vec::with_capacity(1024),
            ym2_mono_buf: Vec::with_capacity(1024),
            oki_buf: Vec::with_capacity(1024),
        }
    }

    fn reset(&mut self) {
        self.z80_ram.fill(0);
        self.z80_hi_ram.fill(0);
        self.latch.reset();
        self.nmi_prev = false;
        self.oki_bank = 0;
        self.ym2151.reset();
        self.ym2203_1.reset();
        self.ym2203_2.reset();
        self.oki.reset();
        self.oki.set_pin7(true);
        self.last_z80_cycle = 0;
        self.ym_rem = 0;
        self.ym2_rem = 0;
        self.oki_rem = 0;
        self.ym_stereo_buf.clear();
        self.ym1_mono_buf.clear();
        self.ym2_mono_buf.clear();
        self.oki_buf.clear();
    }

    fn begin_frame(&mut self, render_audio: bool) {
        self.render_audio = render_audio;
        self.ym_stereo_buf.clear();
        self.ym1_mono_buf.clear();
        self.ym2_mono_buf.clear();
        self.oki_buf.clear();
    }

    fn catch_up(&mut self, at_z80: u64) {
        if at_z80 <= self.last_z80_cycle {
            return;
        }
        let dz = at_z80 - self.last_z80_cycle;
        self.last_z80_cycle = at_z80;

        if self.kind == SoundMapKind::MapWwfsstarB2 {
            let denom1 = Z80_CLOCK_HZ * u64::from(self.ym2203_1.clocks_per_sample());
            let total1 = u128::from(self.ym_rem) + u128::from(dz) * u128::from(YM_CLOCK_HZ);
            let s1 = (total1 / u128::from(denom1)) as u32;
            self.ym_rem = (total1 % u128::from(denom1)) as u64;
            if s1 > 0 {
                if self.render_audio {
                    for _ in 0..s1 {
                        self.ym1_mono_buf.push(half(self.ym2203_1.step_sample_mixed(
                            route(self.ym_route, YM2203_FM),
                            route(self.ym_route, YM2203_SSG),
                        )));
                    }
                } else {
                    self.ym2203_1.step_timers_only(s1);
                }
            }

            let denom2 = Z80_CLOCK_HZ * u64::from(self.ym2203_2.clocks_per_sample());
            let total2 = u128::from(self.ym2_rem) + u128::from(dz) * u128::from(YM_CLOCK_HZ);
            let s2 = (total2 / u128::from(denom2)) as u32;
            self.ym2_rem = (total2 % u128::from(denom2)) as u64;
            if s2 > 0 {
                if self.render_audio {
                    for _ in 0..s2 {
                        self.ym2_mono_buf.push(half(self.ym2203_2.step_sample_mixed(
                            route(self.ym_route, YM2203_FM),
                            route(self.ym_route, YM2203_SSG),
                        )));
                    }
                } else {
                    self.ym2203_2.step_timers_only(s2);
                }
            }
        } else {
            let denom = Z80_CLOCK_HZ * u64::from(forge_ym2151::CLOCKS_PER_SAMPLE);
            let total = u128::from(self.ym_rem) + u128::from(dz) * u128::from(YM_CLOCK_HZ);
            let samples = (total / u128::from(denom)) as u32;
            self.ym_rem = (total % u128::from(denom)) as u64;
            if samples > 0 {
                if self.render_audio {
                    for _ in 0..samples {
                        let (l, r) = self.ym2151.step_sample();
                        self.ym_stereo_buf.push(l);
                        self.ym_stereo_buf.push(r);
                    }
                } else {
                    self.ym2151.step_timers_only(samples);
                }
            }
        }

        if !self.oki_rom.is_empty() {
            let oki_denom = Z80_CLOCK_HZ * u64::from(self.oki.clocks_per_sample());
            let oki_total =
                u128::from(self.oki_rem) + u128::from(dz) * u128::from(self.oki_clock_hz);
            let oki_samples = (oki_total / u128::from(oki_denom)) as u32;
            self.oki_rem = (oki_total % u128::from(oki_denom)) as u64;
            if oki_samples > 0 {
                let bank_base = if self.oki_rom.len() > 0x4_0000 {
                    usize::from(self.oki_bank & 1) * 0x4_0000
                } else {
                    0
                };
                let bank_end = (bank_base + 0x4_0000).min(self.oki_rom.len());
                for _ in 0..oki_samples {
                    let s = self.oki.step_sample(&self.oki_rom[bank_base..bank_end]);
                    if self.render_audio {
                        self.oki_buf.push(s);
                    }
                }
            }
        }
    }

    #[inline]
    fn ym_irq(&self) -> bool {
        if self.kind == SoundMapKind::MapWwfsstarB2 {
            self.ym2203_1.irq()
        } else {
            self.ym2151.irq()
        }
    }

    fn mix_into(&self, mixer: &mut AudioMixer, out_frames: usize) {
        if !self.render_audio {
            return;
        }
        mixer.begin_frame(out_frames);
        if self.kind == SoundMapKind::MapWwfsstarB2 {
            if !self.ym1_mono_buf.is_empty() {
                mixer.mix_resampled_mono(&self.ym1_mono_buf, DOUBLE);
            }
            if !self.ym2_mono_buf.is_empty() {
                mixer.mix_resampled_mono(&self.ym2_mono_buf, DOUBLE);
            }
        } else if !self.ym_stereo_buf.is_empty() {
            let gain = route(self.ym_route, YM2151);
            if self.mono {
                mixer.mix_resampled_sum(&self.ym_stereo_buf, gain);
            } else {
                mixer.mix_resampled_stereo(&self.ym_stereo_buf, gain);
            }
        }
        if !self.oki_buf.is_empty() {
            mixer.mix_resampled_mono(&self.oki_buf, route(self.oki_route, MSM6295));
        }
        let _ = mixer.finish_frame(false);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.z80_ram);
        if !self.z80_hi_ram.is_empty() {
            io.bytes(&mut self.z80_hi_ram);
        }
        self.latch.state(io);
        self.nmi_prev.state(io);
        self.oki_bank.state(io);
        self.ym2151.state(io);
        self.ym2203_1.state(io);
        self.ym2203_2.state(io);
        self.oki.state(io);
        self.last_z80_cycle.state(io);
        self.ym_rem.state(io);
        self.ym2_rem.state(io);
        self.oki_rem.state(io);
    }
}

struct TechnosZ80Bus<'a>(&'a mut TechnosSoundState);

impl Z80Bus for TechnosZ80Bus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match self.0.kind {
            SoundMapKind::Map8800 => match address {
                0x0000..=0x7FFF => {
                    self.0.z80_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0x8000..=0x87FF => self.0.z80_ram[usize::from(address - 0x8000)],
                0x8800..=0x8801 => {
                    self.0.catch_up(at);
                    self.0.ym2151.read_status()
                }
                0x9800 => {
                    self.0.catch_up(at);
                    self.0.oki.read_status()
                }
                0xA000 => {
                    let v = self.0.latch.read();
                    self.0.nmi_prev = false;
                    v
                }
                _ => 0xFF,
            },
            SoundMapKind::MapC800 | SoundMapKind::MapShadfrce => match address {
                0x0000..=0xBFFF => {
                    self.0.z80_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0xC000..=0xC7FF => self.0.z80_ram[usize::from(address - 0xC000)],
                0xC800..=0xC801 => {
                    self.0.catch_up(at);
                    self.0.ym2151.read_port((address & 1) as u8)
                }
                0xD800 => {
                    self.0.catch_up(at);
                    self.0.oki.read_status()
                }
                0xE000 => {
                    let v = self.0.latch.read();
                    self.0.nmi_prev = false;
                    v
                }
                0xF000..=0xFFFF if self.0.kind == SoundMapKind::MapShadfrce => {
                    self.0.z80_hi_ram[usize::from(address - 0xF000)]
                }
                _ => 0xFF,
            },
            SoundMapKind::MapWwfsstarB2 => match address {
                0x0000..=0x7FFF => {
                    self.0.z80_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0x8000..=0x87FF => self.0.z80_ram[usize::from(address - 0x8000)],
                0x8800..=0x8801 => {
                    self.0.catch_up(at);
                    self.0.ym2203_1.read_port((address & 1) as u8)
                }
                0x8802..=0x8803 => {
                    self.0.catch_up(at);
                    self.0.ym2203_2.read_port((address & 1) as u8)
                }
                0x9800 => {
                    self.0.catch_up(at);
                    self.0.oki.read_status()
                }
                0xA000 => {
                    let v = self.0.latch.read();
                    self.0.nmi_prev = false;
                    v
                }
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match self.0.kind {
            SoundMapKind::Map8800 => match address {
                0x8000..=0x87FF => self.0.z80_ram[usize::from(address - 0x8000)] = value,
                0x8800..=0x8801 => {
                    self.0.catch_up(at);
                    self.0.ym2151.write_port((address & 1) as u8, value);
                }
                0x9800 => {
                    self.0.catch_up(at);
                    let bank_base = if self.0.oki_rom.len() > 0x4_0000 {
                        usize::from(self.0.oki_bank & 1) * 0x4_0000
                    } else {
                        0
                    };
                    let bank_end = (bank_base + 0x4_0000).min(self.0.oki_rom.len());
                    self.0.oki.write(value, &self.0.oki_rom[bank_base..bank_end]);
                }
                _ => {}
            },
            SoundMapKind::MapC800 | SoundMapKind::MapShadfrce => match address {
                0xC000..=0xC7FF => self.0.z80_ram[usize::from(address - 0xC000)] = value,
                0xC800..=0xC801 => {
                    self.0.catch_up(at);
                    self.0.ym2151.write_port((address & 1) as u8, value);
                }
                0xD800 => {
                    self.0.catch_up(at);
                    let bank_base = if self.0.oki_rom.len() > 0x4_0000 {
                        usize::from(self.0.oki_bank & 1) * 0x4_0000
                    } else {
                        0
                    };
                    let bank_end = (bank_base + 0x4_0000).min(self.0.oki_rom.len());
                    self.0.oki.write(value, &self.0.oki_rom[bank_base..bank_end]);
                }
                0xE800 => {
                    self.0.catch_up(at);
                    self.0.oki_bank = value & 1;
                }
                0xF000..=0xFFFF if self.0.kind == SoundMapKind::MapShadfrce => {
                    self.0.z80_hi_ram[usize::from(address - 0xF000)] = value;
                }
                _ => {}
            },
            SoundMapKind::MapWwfsstarB2 => match address {
                0x8000..=0x87FF => self.0.z80_ram[usize::from(address - 0x8000)] = value,
                0x8800..=0x8801 => {
                    self.0.catch_up(at);
                    self.0.ym2203_1.write_port((address & 1) as u8, value);
                }
                0x8802..=0x8803 => {
                    self.0.catch_up(at);
                    self.0.ym2203_2.write_port((address & 1) as u8, value);
                }
                0x9800 => {
                    self.0.catch_up(at);
                    self.0.oki.write(value, &self.0.oki_rom);
                }
                _ => {}
            },
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.0.catch_up(at);
        self.0.ym_irq()
    }

    fn nmi(&mut self, _at: u64) -> bool {
        let cur = self.0.latch.pending;
        let edge = cur && !self.0.nmi_prev;
        self.0.nmi_prev = cur;
        edge
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        let cur = self.0.latch.pending;
        if !cur {
            self.0.nmi_prev = false;
            u64::MAX
        } else if !self.0.nmi_prev {
            at
        } else {
            u64::MAX
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.ym_irq() { at } else { (at / 64 + 1) * 64 }
    }
}

/// Computes exact audio sample count for one `15_625 / 272` Hz Technos video frame.
#[inline]
fn next_audio_frame_samples(rem: &mut u64) -> usize {
    *rem += u64::from(DEFAULT_SAMPLE_RATE) * u64::from(SCANLINES_PER_FRAME);
    let out = (*rem / HSYNC_HZ) as usize;
    *rem %= HSYNC_HZ;
    out
}

// ============================================================================
// 1. Technos Double Dragon 3 / The Combatribes / WWF WrestleFest
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Dd3Variant {
    Ddragon3,
    Ddragon3b,
    Ctribe,
    Wwfwfest,
    Wwfwfstb,
}

impl Dd3Variant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "ddragon3b" => Self::Ddragon3b,
            "ctribe" | "ctribeua" | "ctribeu1" | "ctribej" | "ctribeb" | "ctribeb2" => Self::Ctribe,
            "wwfwfestub" => Self::Wwfwfstb,
            "wwfwfest" | "wwfwfestu" | "wwfwfestu1" | "wwfwfestj" | "wwfwfestk" => Self::Wwfwfest,
            _ => Self::Ddragon3,
        }
    }

    #[inline]
    const fn is_wwfwfest(self) -> bool {
        matches!(self, Self::Wwfwfest | Self::Wwfwfstb)
    }

    #[inline]
    const fn m68k_clock_hz(self) -> u64 {
        if self.is_wwfwfest() { 12_000_000 } else { 10_000_000 }
    }

    #[inline]
    const fn vblank_level(self) -> u8 {
        if self.is_wwfwfest() { 3 } else { 6 }
    }

    #[inline]
    const fn raster_level(self) -> u8 {
        if self.is_wwfwfest() { 2 } else { 5 }
    }

    #[inline]
    const fn uses_555_palette(self) -> bool {
        matches!(self, Self::Ddragon3 | Self::Ddragon3b)
    }
}

struct Ddragon3State {
    variant: Dd3Variant,
    wwfwfest_no_fbi: bool,
    main_rom: Vec<u8>,
    main_ram: Vec<u8>,
    fg_vram: Vec<u16>,
    bg_vram: Vec<u16>,
    bg_extra_ram: Vec<u16>,
    fg0_vram: Vec<u16>,
    spriteram: Vec<u16>,
    spriteram_buf: Vec<u16>,
    palette_ram: Vec<u16>,
    palette: Vec<[u8; 4]>,

    // Decoded graphics atlases.
    bg_tiles: Vec<u8>,
    bg_tile_count: usize,
    sprites: Vec<u8>,
    sprite_count: usize,
    fg0_tiles: Vec<u8>,
    fg0_tile_count: usize,

    // Video registers.
    vreg: u16,
    pri: u8,
    bg_scrollx: u16,
    bg_scrolly: u16,
    fg_scrollx: u16,
    fg_scrolly: u16,
    bg_tilebase: u16,
    flip_screen: bool,
    sprite_xoff: i32,
    bg0_dx: i32,
    bg1_dx: [i32; 2],

    // IRQs & timing.
    vblank_irq_pending: bool,
    raster_irq_pending: bool,
    in_vblank: bool,

    // Inputs & DIPs.
    input: FrameInput,
    dsw1: u8,
    dsw2: u8,

    // Audio.
    sound: TechnosSoundState,
}

impl Ddragon3State {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let shortname = rom_set.desc.shortname;
        let variant = Dd3Variant::from_shortname(shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let z80_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
        let mut oki_rom = rom_set.region("oki").unwrap_or(&[]).to_vec();

        // `ctribeb` has ROM_LOAD at 0x20000 + ROM_CONTINUE at 0x00000 for its 256 KiB OKI ROM.
        if shortname == "ctribeb" && oki_rom.len() >= 0x4_0000 {
            let (lo, hi) = oki_rom.split_at_mut(0x2_0000);
            lo.swap_with_slice(&mut hi[..0x2_0000]);
        }

        let (bg_tiles, bg_tile_count, sprites, sprite_count, fg0_tiles, fg0_tile_count) =
            if variant.is_wwfwfest() {
                let (fg0, fg0_c) = decode_tiles_8x8x4(rom_set.require_region("gfx1")?);
                let (spr, spr_c) = decode_wwf_sprites_16x16(rom_set.require_region("gfx2")?);
                let (bg, bg_c) = decode_wwf_tiles_16x16(rom_set.require_region("gfx3")?);
                (bg, bg_c, spr, spr_c, fg0, fg0_c)
            } else {
                let (bg, bg_c) = decode_wwf_tiles_16x16(rom_set.require_region("gfx1")?);
                let (spr, spr_c) = decode_wwf_sprites_16x16(rom_set.require_region("gfx2")?);
                (bg, bg_c, spr, spr_c, Vec::new(), 0)
            };

        let (sound_kind, ym_gain, oki_gain) = match variant {
            Dd3Variant::Ctribe => (SoundMapKind::Map8800, 0.60, 0.40),
            Dd3Variant::Wwfwfest | Dd3Variant::Wwfwfstb => (SoundMapKind::MapC800, 0.33, 0.66),
            Dd3Variant::Ddragon3 | Dd3Variant::Ddragon3b => (SoundMapKind::MapC800, 0.25, 0.75),
        };

        let pal_len = if variant.is_wwfwfest() { 8192 } else { 768 };
        let spr_words = if variant.is_wwfwfest() { 0x1000 } else { 0x0800 };
        let bg_words = if variant.is_wwfwfest() { 0x0800 } else { 0x0400 };
        let fg0_words = if variant.is_wwfwfest() { 0x1000 } else { 0 };
        let bg_extra_words = if variant == Dd3Variant::Ctribe { 0x0400 } else { 0 };

        let (sprite_xoff, bg0_dx, bg1_dx) =
            if variant == Dd3Variant::Wwfwfstb { (2, -4, [-4, -2]) } else { (0, 0, [0, 0]) };

        let mut st = Self {
            variant,
            wwfwfest_no_fbi: matches!(shortname, "wwfwfestj" | "wwfwfestk"),
            main_rom,
            main_ram: vec![0u8; 0x4000],
            fg_vram: vec![0u16; 0x0800],
            bg_vram: vec![0u16; bg_words],
            bg_extra_ram: vec![0u16; bg_extra_words],
            fg0_vram: vec![0u16; fg0_words],
            spriteram: vec![0u16; spr_words],
            spriteram_buf: vec![0u16; spr_words],
            palette_ram: vec![0u16; pal_len],
            palette: vec![[0, 0, 0, 0xFF]; pal_len],
            bg_tiles,
            bg_tile_count,
            sprites,
            sprite_count,
            fg0_tiles,
            fg0_tile_count,
            vreg: 0,
            pri: 0,
            bg_scrollx: 0,
            bg_scrolly: 0,
            fg_scrollx: 0,
            fg_scrolly: 0,
            bg_tilebase: 0,
            flip_screen: false,
            sprite_xoff,
            bg0_dx,
            bg1_dx,
            vblank_irq_pending: false,
            raster_irq_pending: false,
            in_vblank: false,
            input: FrameInput::default(),
            dsw1: 0xFF,
            dsw2: 0xFF,
            sound: TechnosSoundState::new(
                sound_kind,
                OKI_CLOCK_STD_HZ,
                ym_gain,
                oki_gain,
                z80_rom,
                oki_rom,
            ),
        };
        st.sound.mono = variant.is_wwfwfest();
        st.apply_config(config);
        Ok(st)
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        let (def1, def2) = if self.variant.is_wwfwfest() {
            // DSW1: 1C/1C, continue = start price (bit 4=0), demo sounds on, FBI logo per region.
            // DSW2: Normal difficulty, 4 players (bits 2..3 = 0x0C).
            let d1 = if self.wwfwfest_no_fbi { 0x6F } else { 0xEF };
            (d1, 0xFF)
        } else {
            // Enable 3-player mode by default (SW2:8 = bit 7 = 0) so all 3 players work out of the box.
            (0xFF, 0x7F)
        };
        self.dsw1 = if config.dip_a != 0 { config.dip_a } else { def1 };
        self.dsw2 = if config.dip_b != 0 { config.dip_b } else { def2 };

        // Apply difficulty override to SW2 bits 0..1 (common across all 3 games).
        let diff_bits = match config.difficulty {
            Difficulty::Default => None,
            Difficulty::Easiest | Difficulty::Easy => Some(0x02),
            Difficulty::Normal => Some(0x03),
            Difficulty::Hard => Some(0x01),
            Difficulty::Hardest => Some(0x00),
        };
        if let Some(bits) = diff_bits {
            self.dsw2 = (self.dsw2 & !0x03) | bits;
        }
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.fg_vram.fill(0);
        self.bg_vram.fill(0);
        self.bg_extra_ram.fill(0);
        self.fg0_vram.fill(0);
        self.spriteram.fill(0);
        self.spriteram_buf.fill(0);
        self.palette_ram.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.vreg = 0;
        self.pri = 0;
        self.bg_scrollx = 0;
        self.bg_scrolly = 0;
        self.fg_scrollx = 0;
        self.fg_scrolly = 0;
        self.bg_tilebase = 0;
        self.flip_screen = false;
        self.vblank_irq_pending = false;
        self.raster_irq_pending = false;
        self.in_vblank = false;
        self.sound.reset();
    }

    #[inline]
    fn write_palette(&mut self, idx: usize, val: u16, mask: u16) {
        if idx < self.palette_ram.len() {
            combine_u16(&mut self.palette_ram[idx], val, mask);
            let raw = self.palette_ram[idx];
            self.palette[idx] =
                if self.variant.uses_555_palette() { bgr555_rgba(raw) } else { bgr444_rgba(raw) };
        }
    }

    #[inline]
    fn wwfwfest_player_byte(&self, player: usize) -> u8 {
        let pad = self.input.pads[player];
        let (up, down, left, right) = player_dirs(&self.input, player);
        let mut v = 0xFFu8;
        if right {
            v &= !0x01;
        }
        if left {
            v &= !0x02;
        }
        if up {
            v &= !0x04;
        }
        if down {
            v &= !0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if pad.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        if pad.has(ArcadePad::START) {
            v &= !0x80;
        }
        v
    }

    #[inline]
    fn effective_dsw2(&self) -> u8 {
        let mut d = self.dsw2;
        if !self.variant.is_wwfwfest()
            && (self.input.service_active || self.input.pads[0].has(ArcadePad::TEST))
        {
            // SW2:5 (bit 4) is Service/Test mode (active low) on ddragon3 and ctribe.
            d &= !0x10;
        }
        d
    }

    fn read_port_ddragon3(&self, offset: usize) -> u16 {
        match offset {
            0 => {
                let p1 = active_low_r_l_u_d_b123(&self.input, 0, true);
                let p2 = active_low_r_l_u_d_b123(&self.input, 1, true);
                u16::from(p1) | (u16::from(p2) << 8)
            }
            1 => {
                let mut sys = 0xFFu8;
                if self.input.pads[0].has(ArcadePad::COIN) {
                    sys &= !0x01;
                }
                if self.input.pads[1].has(ArcadePad::COIN)
                    || self.input.pads[2].has(ArcadePad::COIN)
                {
                    sys &= !0x02;
                }
                if self.input.pads[0].has(ArcadePad::SERVICE)
                    || self.input.pads[1].has(ArcadePad::SERVICE)
                {
                    sys &= !0x04;
                }
                0xFF00 | u16::from(sys)
            }
            2 => u16::from(self.dsw1) | (u16::from(self.effective_dsw2()) << 8),
            3 => 0xFF00 | u16::from(active_low_r_l_u_d_b123(&self.input, 2, true)),
            _ => 0xFFFF,
        }
    }

    fn read_port_ctribe(&self, offset: usize) -> u16 {
        let dsw1 = self.dsw1;
        let dsw2 = self.effective_dsw2();
        match offset {
            0 => {
                let p1 = active_low_r_l_u_d_b123(&self.input, 0, true);
                let mut hi = 0xC0u8;
                if !self.input.pads[0].has(ArcadePad::COIN) {
                    hi |= 0x01;
                }
                if !(self.input.pads[1].has(ArcadePad::COIN)
                    || self.input.pads[2].has(ArcadePad::COIN))
                {
                    hi |= 0x02;
                }
                if !(self.input.pads[0].has(ArcadePad::SERVICE)
                    || self.input.pads[1].has(ArcadePad::SERVICE))
                {
                    hi |= 0x04;
                }
                if self.variant == Dd3Variant::Ctribe {
                    if self.in_vblank {
                        hi |= 0x08;
                    }
                } else {
                    hi |= 0x08;
                }
                // Bits 12..13 = SW1:7,8 (dsw1 bits 6..7)
                hi |= (dsw1 & 0xC0) >> 2;
                u16::from(p1) | (u16::from(hi) << 8)
            }
            1 => {
                let p2 = active_low_r_l_u_d_b123(&self.input, 1, true);
                let hi = 0xC0 | (dsw1 & 0x3F);
                u16::from(p2) | (u16::from(hi) << 8)
            }
            2 => {
                let p3 = active_low_r_l_u_d_b123(&self.input, 2, true);
                let hi = 0xC0 | (dsw2 & 0x3F);
                u16::from(p3) | (u16::from(hi) << 8)
            }
            3 => {
                let hi = 0xFC | ((dsw2 & 0xC0) >> 6);
                0x00FF | (u16::from(hi) << 8)
            }
            _ => 0xFFFF,
        }
    }

    fn read_port_wwfwfest(&self, offset: usize) -> u16 {
        let dsw1 = self.dsw1;
        let dsw2 = self.dsw2;
        match offset {
            0 => {
                let p1 = self.wwfwfest_player_byte(0);
                let any_coin = self.input.pads.iter().any(|p| p.has(ArcadePad::COIN));
                let any_service = self.input.pads.iter().any(|p| p.has(ArcadePad::SERVICE));
                let mut hi = 0xCCu8; // bits 10,11,14,15 active-low unused
                if !any_coin {
                    hi |= 0x01;
                }
                if !any_service {
                    hi |= 0x02;
                }
                // Bits 12..13 = dsw_c0_r<1> = (DSW2 & 0xC0) >> 6
                hi |= (dsw2 & 0xC0) >> 2;
                u16::from(p1) | (u16::from(hi) << 8)
            }
            1 => {
                let p2 = self.wwfwfest_player_byte(1);
                let hi = 0xC0 | (dsw2 & 0x3F);
                u16::from(p2) | (u16::from(hi) << 8)
            }
            2 => {
                let p3 = self.wwfwfest_player_byte(2);
                let hi = 0xC0 | (dsw1 & 0x3F);
                u16::from(p3) | (u16::from(hi) << 8)
            }
            3 => {
                let p4 = self.wwfwfest_player_byte(3);
                let mut hi = 0xF8u8 | ((dsw1 & 0xC0) >> 6);
                // Bit 10 (hi bit 2) = vblank ACTIVE LOW!
                if !self.in_vblank {
                    hi |= 0x04;
                }
                u16::from(p4) | (u16::from(hi) << 8)
            }
            _ => 0xFFFF,
        }
    }

    fn read_scroll(&self, offset: usize) -> u16 {
        match offset {
            0 => self.fg_scrollx,
            1 => self.fg_scrolly,
            2 => self.bg_scrollx,
            3 => self.bg_scrolly,
            5 => u16::from(self.flip_screen),
            6 => self.bg_tilebase,
            _ => 0,
        }
    }

    fn write_scroll(&mut self, offset: usize, val: u16, mask: u16) {
        match offset {
            0 => combine_u16(&mut self.fg_scrollx, val, mask),
            1 => combine_u16(&mut self.fg_scrolly, val, mask),
            2 => combine_u16(&mut self.bg_scrollx, val, mask),
            3 => combine_u16(&mut self.bg_scrolly, val, mask),
            5 => self.flip_screen = (val & 0x01) != 0,
            6 => {
                combine_u16(&mut self.bg_tilebase, val, mask);
                self.bg_tilebase &= 0x01FF;
            }
            _ => {}
        }
    }

    fn read_m68k_word(&self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFF;
        match self.variant {
            Dd3Variant::Ddragon3 => match a {
                0x00_0000..=0x07_FFFF => read_be_u16(&self.main_rom, a as usize),
                0x08_0000..=0x08_0FFF => self.fg_vram[((a - 0x08_0000) >> 1) as usize],
                0x08_2000..=0x08_27FF => self.bg_vram[((a - 0x08_2000) >> 1) as usize],
                0x10_0000..=0x10_0007 => self.read_port_ddragon3(((a - 0x10_0000) >> 1) as usize),
                0x14_0000..=0x14_05FF => self.palette_ram[((a - 0x14_0000) >> 1) as usize],
                0x18_0000..=0x18_0FFF => self.spriteram[((a - 0x18_0000) >> 1) as usize],
                0x1C_0000..=0x1C_3FFF => read_be_u16(&self.main_ram, (a - 0x1C_0000) as usize),
                _ => 0xFFFF,
            },
            Dd3Variant::Ddragon3b | Dd3Variant::Ctribe => match a {
                0x00_0000..=0x07_FFFF => read_be_u16(&self.main_rom, a as usize),
                0x08_0000..=0x08_0FFF => self.fg_vram[((a - 0x08_0000) >> 1) as usize],
                0x08_1000..=0x08_1FFF => self.spriteram[((a - 0x08_1000) >> 1) as usize],
                0x08_2000..=0x08_27FF => self.bg_vram[((a - 0x08_2000) >> 1) as usize],
                0x08_2800..=0x08_2FFF if self.variant == Dd3Variant::Ctribe => {
                    self.bg_extra_ram[((a - 0x08_2800) >> 1) as usize]
                }
                0x0C_0000..=0x0C_000F if self.variant == Dd3Variant::Ctribe => {
                    self.read_scroll(((a - 0x0C_0000) >> 1) as usize)
                }
                0x10_0000..=0x10_05FF => self.palette_ram[((a - 0x10_0000) >> 1) as usize],
                0x18_0000..=0x18_0007 => self.read_port_ctribe(((a - 0x18_0000) >> 1) as usize),
                0x1C_0000..=0x1C_3FFF => read_be_u16(&self.main_ram, (a - 0x1C_0000) as usize),
                _ => 0xFFFF,
            },
            Dd3Variant::Wwfwfest | Dd3Variant::Wwfwfstb => match a {
                0x00_0000..=0x07_FFFF => read_be_u16(&self.main_rom, a as usize),
                0x08_0000..=0x08_0FFF => self.fg_vram[((a - 0x08_0000) >> 1) as usize],
                0x08_2000..=0x08_2FFF => self.bg_vram[((a - 0x08_2000) >> 1) as usize],
                0x0C_0000..=0x0C_1FFF => self.fg0_vram[((a - 0x0C_0000) >> 1) as usize],
                0x0C_2000..=0x0C_3FFF => self.spriteram[((a - 0x0C_2000) >> 1) as usize],
                0x10_0000..=0x10_0007 => self.read_scroll(((a - 0x10_0000) >> 1) as usize),
                0x14_0020..=0x14_0027 => self.read_port_wwfwfest(((a - 0x14_0020) >> 1) as usize),
                0x18_0000..=0x18_FFFF => {
                    let off = ((a - 0x18_0000) >> 1) as usize;
                    let idx = (off & 0x000F) | ((off & 0x7FC0) >> 2);
                    self.palette_ram[idx]
                }
                0x1C_0000..=0x1C_3FFF => read_be_u16(&self.main_ram, (a - 0x1C_0000) as usize),
                _ => 0xFFFF,
            },
        }
    }

    fn write_m68k_word(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFF;
        match self.variant {
            Dd3Variant::Ddragon3 => match a {
                0x08_0000..=0x08_0FFF => {
                    combine_u16(&mut self.fg_vram[((a - 0x08_0000) >> 1) as usize], val, mask);
                }
                0x08_2000..=0x08_27FF => {
                    combine_u16(&mut self.bg_vram[((a - 0x08_2000) >> 1) as usize], val, mask);
                }
                0x0C_0000..=0x0C_000F => {
                    self.write_scroll(((a - 0x0C_0000) >> 1) as usize, val, mask);
                }
                0x10_0000..=0x10_0001 => combine_u16(&mut self.vreg, val, mask),
                0x10_0002..=0x10_0003 if (mask & 0x00FF) != 0 => {
                    self.sound.latch.write((val & 0xFF) as u8);
                }
                0x10_0004..=0x10_0005 => self.vblank_irq_pending = false,
                0x10_0006..=0x10_0007 => self.raster_irq_pending = false,
                0x14_0000..=0x14_05FF => {
                    self.write_palette(((a - 0x14_0000) >> 1) as usize, val, mask);
                }
                0x18_0000..=0x18_0FFF => {
                    combine_u16(&mut self.spriteram[((a - 0x18_0000) >> 1) as usize], val, mask);
                }
                0x1C_0000..=0x1C_3FFF => {
                    write_be_u16(&mut self.main_ram, (a - 0x1C_0000) as usize, val, mask);
                }
                _ => {}
            },
            Dd3Variant::Ddragon3b | Dd3Variant::Ctribe => match a {
                0x08_0000..=0x08_0FFF => {
                    combine_u16(&mut self.fg_vram[((a - 0x08_0000) >> 1) as usize], val, mask);
                }
                0x08_1000..=0x08_1FFF => {
                    combine_u16(&mut self.spriteram[((a - 0x08_1000) >> 1) as usize], val, mask);
                }
                0x08_2000..=0x08_27FF => {
                    combine_u16(&mut self.bg_vram[((a - 0x08_2000) >> 1) as usize], val, mask);
                }
                0x08_2800..=0x08_2FFF if self.variant == Dd3Variant::Ctribe => {
                    combine_u16(&mut self.bg_extra_ram[((a - 0x08_2800) >> 1) as usize], val, mask);
                }
                0x0C_0000..=0x0C_000F => {
                    self.write_scroll(((a - 0x0C_0000) >> 1) as usize, val, mask);
                }
                0x10_0000..=0x10_05FF => {
                    self.write_palette(((a - 0x10_0000) >> 1) as usize, val, mask);
                }
                0x14_0000..=0x14_0001 => combine_u16(&mut self.vreg, val, mask),
                0x14_0002..=0x14_0003 if (mask & 0x00FF) != 0 => {
                    self.sound.latch.write((val & 0xFF) as u8);
                }
                0x14_0004..=0x14_0005 => self.vblank_irq_pending = false,
                0x14_0006..=0x14_0007 => self.raster_irq_pending = false,
                0x14_0008..=0x14_0009 => {
                    self.spriteram_buf.copy_from_slice(&self.spriteram);
                }
                0x1C_0000..=0x1C_3FFF => {
                    write_be_u16(&mut self.main_ram, (a - 0x1C_0000) as usize, val, mask);
                }
                _ => {}
            },
            Dd3Variant::Wwfwfest | Dd3Variant::Wwfwfstb => match a {
                0x08_0000..=0x08_0FFF => {
                    combine_u16(&mut self.fg_vram[((a - 0x08_0000) >> 1) as usize], val, mask);
                }
                0x08_2000..=0x08_2FFF => {
                    combine_u16(&mut self.bg_vram[((a - 0x08_2000) >> 1) as usize], val, mask);
                }
                0x0C_0000..=0x0C_1FFF => {
                    // 8-bit VRAM with M68000 byte smearing on upper or lower byte writes.
                    let byte = if mask == 0xFF00 { (val >> 8) & 0xFF } else { val & 0xFF };
                    self.fg0_vram[((a - 0x0C_0000) >> 1) as usize] = byte;
                }
                0x0C_2000..=0x0C_3FFF => {
                    combine_u16(&mut self.spriteram[((a - 0x0C_2000) >> 1) as usize], val, mask);
                }
                0x10_0000..=0x10_0007 => {
                    self.write_scroll(((a - 0x10_0000) >> 1) as usize, val, mask);
                }
                0x10_000A..=0x10_000B => self.flip_screen = (val & 1) != 0,
                0x14_0000..=0x14_0001 => self.vblank_irq_pending = false,
                0x14_0002..=0x14_0003 => self.raster_irq_pending = false,
                0x14_0008..=0x14_0009 => {
                    self.spriteram_buf.copy_from_slice(&self.spriteram);
                }
                0x14_000C..=0x14_000D => {
                    self.sound.latch.write((val & 0xFF) as u8);
                }
                0x14_0010..=0x14_0011 if (mask & 0x00FF) != 0 => {
                    self.pri = (val & 0xFF) as u8;
                }
                0x18_0000..=0x18_FFFF => {
                    let off = ((a - 0x18_0000) >> 1) as usize;
                    let idx = (off & 0x000F) | ((off & 0x7FC0) >> 2);
                    self.write_palette(idx, val, mask);
                }
                0x1C_0000..=0x1C_3FFF => {
                    write_be_u16(&mut self.main_ram, (a - 0x1C_0000) as usize, val, mask);
                }
                _ => {}
            },
        }
    }

    fn draw_bg_layer_band(
        &self,
        fb: &mut Framebuffer,
        scrollx: i32,
        scrolly: i32,
        opaque: bool,
        fy0: i32,
        fy1: i32,
    ) {
        if self.bg_tile_count == 0 || fy0 >= fy1 {
            return;
        }
        let pal_base = if self.variant.is_wwfwfest() { 0x0C00usize } else { 512usize };
        let tilebase_hi = usize::from(self.bg_tilebase & 1) << 12;
        let fw = fb.width() as i32;
        let fb_w = fb.width() as usize;
        let pal_len = self.palette.len();
        let rgba = fb.rgba_mut();

        for fy in fy0..fy1 {
            let sy = fy + 8;
            let sample_y = if self.flip_screen { 255 - sy } else { sy };
            let my = (sample_y + scrolly).rem_euclid(512) as usize;
            let ty = my >> 4;
            let py = my & 15;
            let dst_row = (fy as usize) * fb_w;

            for fx in 0..fw {
                let sample_x = if self.flip_screen { fw - 1 - fx } else { fx };
                let mx = (sample_x + scrollx).rem_euclid(512) as usize;
                let tx = mx >> 4;
                let px = mx & 15;
                let attr = self.bg_vram[ty * 32 + tx];
                let code = ((usize::from(attr) & 0x0FFF) | tilebase_hi) % self.bg_tile_count;
                let pen = self.bg_tiles[code * 256 + py * 16 + px];
                if !opaque && pen == 0 {
                    continue;
                }
                let color = usize::from((attr >> 12) & 0x0F);
                let cidx = pal_base + color * 16 + usize::from(pen);
                let col = if cidx < pal_len { self.palette[cidx] } else { [0, 0, 0, 0xFF] };
                let off = (dst_row + fx as usize) * 4;
                rgba[off..off + 4].copy_from_slice(&col);
            }
        }
    }

    fn draw_fg_layer_band(
        &self,
        fb: &mut Framebuffer,
        scrollx: i32,
        scrolly: i32,
        opaque: bool,
        fy0: i32,
        fy1: i32,
    ) {
        if self.bg_tile_count == 0 || fy0 >= fy1 {
            return;
        }
        let pal_base = if self.variant.is_wwfwfest() { 0x1000usize } else { 256usize };
        let fw = fb.width() as i32;
        let fb_w = fb.width() as usize;
        let pal_len = self.palette.len();
        let rgba = fb.rgba_mut();

        for fy in fy0..fy1 {
            let sy = fy + 8;
            let sample_y = if self.flip_screen { 255 - sy } else { sy };
            let my = (sample_y + scrolly).rem_euclid(512) as usize;
            let ty = my >> 4;
            let py_base = my & 15;
            let dst_row = (fy as usize) * fb_w;

            for fx in 0..fw {
                let sample_x = if self.flip_screen { fw - 1 - fx } else { fx };
                let mx = (sample_x + scrollx).rem_euclid(512) as usize;
                let tx = mx >> 4;
                let px_base = mx & 15;
                let idx = (ty * 32 + tx) * 2;
                let attr = self.fg_vram[idx];
                let code = (usize::from(self.fg_vram[idx + 1]) & 0x1FFF) % self.bg_tile_count;
                // TILE_FLIPYX((attr & 0x00c0) >> 6): bit 6 flips X, bit 7 flips Y.
                let flip_x = (attr & 0x0040) != 0;
                let flip_y = (attr & 0x0080) != 0;
                let py = if flip_y { 15 - py_base } else { py_base };
                let px = if flip_x { 15 - px_base } else { px_base };
                let pen = self.bg_tiles[code * 256 + py * 16 + px];
                if !opaque && pen == 0 {
                    continue;
                }
                let color = usize::from(attr & 0x000F);
                let cidx = pal_base + color * 16 + usize::from(pen);
                let col = if cidx < pal_len { self.palette[cidx] } else { [0, 0, 0, 0xFF] };
                let off = (dst_row + fx as usize) * 4;
                rgba[off..off + 4].copy_from_slice(&col);
            }
        }
    }

    fn draw_fg0_text_band(&self, fb: &mut Framebuffer, fy0: i32, fy1: i32) {
        if self.fg0_tile_count == 0 || fy0 >= fy1 {
            return;
        }
        let fw = fb.width() as i32;
        let fb_w = fb.width() as usize;
        let pal_len = self.palette.len();
        let rgba = fb.rgba_mut();

        for fy in fy0..fy1 {
            let sy = fy + 8;
            let sample_y = if self.flip_screen { 255 - sy } else { sy };
            let my = (sample_y & 0xFF) as usize;
            let ty = my >> 3;
            let py = my & 7;
            let dst_row = (fy as usize) * fb_w;

            for fx in 0..fw {
                let sample_x = if self.flip_screen { fw - 1 - fx } else { fx };
                let mx = (sample_x & 0x1FF) as usize;
                let tx = mx >> 3;
                let px = mx & 7;
                let idx = (ty * 64 + tx) * 2;
                let w0 = self.fg0_vram[idx];
                let w1 = self.fg0_vram[idx + 1];
                let code = (usize::from(w0 & 0x00FF) | (usize::from(w1 & 0x000F) << 8))
                    % self.fg0_tile_count;
                let pen = self.fg0_tiles[code * 64 + py * 8 + px];
                if pen == 0 {
                    continue;
                }
                let color = usize::from((w1 & 0x00F0) >> 4);
                let cidx = color * 16 + usize::from(pen);
                let col = if cidx < pal_len { self.palette[cidx] } else { [0, 0, 0, 0xFF] };
                let off = (dst_row + fx as usize) * 4;
                rgba[off..off + 4].copy_from_slice(&col);
            }
        }
    }

    fn draw_sprites_band(&self, fb: &mut Framebuffer, fy0: i32, fy1: i32) {
        if self.sprite_count == 0 || fy0 >= fy1 {
            return;
        }
        let pal_base = if self.variant.is_wwfwfest() { 0x0400usize } else { 0usize };
        let len = self.spriteram_buf.len();
        let mut off = 0usize;
        while off + 8 <= len {
            let s1 = self.spriteram_buf[off + 1];
            if (s1 & 0x0001) != 0 {
                let s0 = self.spriteram_buf[off];
                let s2 = self.spriteram_buf[off + 2];
                let s3 = self.spriteram_buf[off + 3];
                let s4 = self.spriteram_buf[off + 4];
                let s5 = self.spriteram_buf[off + 5];

                let mut xpos = i32::from(s5 & 0x00FF) | (i32::from(s1 & 0x0004) << 6);
                if xpos > 512 - 16 {
                    xpos -= 512;
                }
                xpos += self.sprite_xoff;

                let raw_y = i32::from(s0 & 0x00FF) | (i32::from(s1 & 0x0002) << 7);
                let mut ypos = ((256 - raw_y) & 0x1FF) - 16;

                let mut flipx = (s1 & 0x0010) != 0;
                let mut flipy = (s1 & 0x0008) != 0;

                let chain = ((s1 & 0x00E0) >> 5) as u8;
                let bw = 8 - chain.leading_zeros();
                let cmask = !((1u16 << bw) - 1);
                let number = ((s2 & 0x00FF) | ((s3 & 0x00FF) << 8)) & cmask;
                let color_base = pal_base + usize::from(s4 & 0x000F) * 16;

                if self.flip_screen {
                    flipy = !flipy;
                    flipx = !flipx;
                    ypos = 240 - ypos - self.sprite_xoff;
                    xpos = 304 - xpos;
                }

                let chain_i = i32::from(chain);
                for count in 0..=chain_i {
                    let sy = if self.flip_screen {
                        if !flipy { ypos + 16 * chain_i - 16 * count } else { ypos + 16 * count }
                    } else if flipy {
                        ypos - 16 * chain_i + 16 * count
                    } else {
                        ypos - 16 * count
                    };
                    blit_tile_band(
                        fb,
                        &self.sprites,
                        self.sprite_count,
                        16,
                        16,
                        usize::from(number).wrapping_add(count as usize),
                        &self.palette,
                        color_base,
                        xpos,
                        sy - 8,
                        flipx,
                        flipy,
                        Some(0),
                        fy0,
                        fy1,
                    );
                }
            }
            off += 8;
        }
    }

    fn render_band(&self, fb: &mut Framebuffer, sy0: i32, sy1: i32) {
        let fy0 = (sy0 - 8).clamp(0, 240);
        let fy1 = (sy1 - 8).clamp(0, 240);
        if fy0 >= fy1 {
            return;
        }
        let bg_sx = i32::from(self.bg_scrollx);
        let bg_sy = i32::from(self.bg_scrolly);
        let fg_sx = i32::from(self.fg_scrollx);
        let fg_sy = i32::from(self.fg_scrolly);

        match self.variant {
            Dd3Variant::Ddragon3 | Dd3Variant::Ddragon3b => match self.vreg & 0x60 {
                0x40 => {
                    self.draw_bg_layer_band(fb, bg_sx, bg_sy, true, fy0, fy1);
                    self.draw_fg_layer_band(fb, fg_sx, fg_sy, false, fy0, fy1);
                    self.draw_sprites_band(fb, fy0, fy1);
                }
                0x60 => {
                    self.draw_fg_layer_band(fb, fg_sx, fg_sy, true, fy0, fy1);
                    self.draw_bg_layer_band(fb, bg_sx, bg_sy, false, fy0, fy1);
                    self.draw_sprites_band(fb, fy0, fy1);
                }
                _ => {
                    self.draw_bg_layer_band(fb, bg_sx, bg_sy, true, fy0, fy1);
                    self.draw_sprites_band(fb, fy0, fy1);
                    self.draw_fg_layer_band(fb, fg_sx, fg_sy, false, fy0, fy1);
                }
            },
            Dd3Variant::Ctribe => {
                if (self.vreg & 8) != 0 {
                    self.draw_fg_layer_band(fb, fg_sx, fg_sy, true, fy0, fy1);
                    self.draw_sprites_band(fb, fy0, fy1);
                    self.draw_bg_layer_band(fb, bg_sx, bg_sy, false, fy0, fy1);
                } else {
                    self.draw_bg_layer_band(fb, bg_sx, bg_sy, true, fy0, fy1);
                    self.draw_fg_layer_band(fb, fg_sx, fg_sy, false, fy0, fy1);
                    self.draw_sprites_band(fb, fy0, fy1);
                }
            }
            Dd3Variant::Wwfwfest | Dd3Variant::Wwfwfstb => {
                match self.pri {
                    0x78 => {
                        self.draw_bg_layer_band(fb, bg_sx + self.bg1_dx[0], bg_sy, true, fy0, fy1);
                        self.draw_fg_layer_band(fb, fg_sx + self.bg0_dx, fg_sy, false, fy0, fy1);
                        self.draw_sprites_band(fb, fy0, fy1);
                    }
                    0x7B => {
                        self.draw_fg_layer_band(fb, bg_sx + self.bg0_dx, bg_sy, true, fy0, fy1);
                        self.draw_bg_layer_band(fb, fg_sx + self.bg1_dx[1], fg_sy, false, fy0, fy1);
                        self.draw_sprites_band(fb, fy0, fy1);
                    }
                    0x7C => {
                        self.draw_fg_layer_band(fb, bg_sx + self.bg0_dx, bg_sy, true, fy0, fy1);
                        self.draw_sprites_band(fb, fy0, fy1);
                        self.draw_bg_layer_band(fb, fg_sx + self.bg1_dx[1], fg_sy, false, fy0, fy1);
                    }
                    _ => {
                        let fb_w = fb.width() as usize;
                        let rgba = fb.rgba_mut();
                        for fy in fy0..fy1 {
                            let row = (fy as usize) * fb_w * 4;
                            for px in 0..fb_w {
                                let o = row + px * 4;
                                rgba[o..o + 4].copy_from_slice(&[0, 0, 0, 0xFF]);
                            }
                        }
                    }
                }
                self.draw_fg0_text_band(fb, fy0, fy1);
            }
        }
    }
}

struct Ddragon3M68kBus<'a>(&'a mut Ddragon3State);

impl M68kBus for Ddragon3M68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.0.read_m68k_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_m68k_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.0.write_m68k_word(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.0.write_m68k_word(addr & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_m68k_word(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        let vb = if self.0.vblank_irq_pending { self.0.variant.vblank_level() } else { 0 };
        let ras = if self.0.raster_irq_pending { self.0.variant.raster_level() } else { 0 };
        vb.max(ras)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.vblank_irq_pending || self.0.raster_irq_pending { at } else { u64::MAX }
    }
}

/// Technos `ddragon3` / `ctribe` / `wwfwfest` arcade board driver.
pub struct Ddragon3Board {
    desc: &'static RomSetDesc,
    state: Ddragon3State,
    m68k: M68kCpu,
    z80: Z80Cpu,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_sample_rem: u64,
    cpu_speed_percent: u32,
}

impl Ddragon3Board {
    /// Creates a new `technos_ddragon3` board instance from `rom_set` and `config`.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let state = Ddragon3State::new(rom_set, config)?;
        let mut board = Self {
            desc: rom_set.desc,
            state,
            m68k: M68kCpu::new(),
            z80: crate::z80::power_on(),
            fb: Framebuffer::new(320, 240),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_sample_rem: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
        };
        board.reset();
        Ok(board)
    }
}

impl ArcadeDriver for Ddragon3Board {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let mhz = self.state.variant.m68k_clock_hz() / 1_000_000;
        if self.state.variant.is_wwfwfest() {
            format!("Technos TA-0031 (68000 {mhz} MHz + Z80 + YM2151 + OKI6295, 4P)")
        } else {
            format!("Technos TA-0030 (68000 {mhz} MHz + Z80 + YM2151 + OKI6295, 3P)")
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.sound.begin_frame(render_audio);

        let m68k_per_frame = (self.state.variant.m68k_clock_hz()
            * u64::from(SCANLINES_PER_FRAME)
            * u64::from(self.cpu_speed_percent))
            / (HSYNC_HZ * 100);
        let has_z80 = !self.state.sound.z80_rom.is_empty();
        let m68k_start = self.m68k.cycles();
        let mut z80_acc = 0u64;
        let mut rendered_sy = 8i32;

        for line in 0..SCANLINES_PER_FRAME {
            self.state.in_vblank = !(8..248).contains(&line);

            if line % 16 == 0 {
                if render_video && line > 8 && line <= 248 {
                    self.state.render_band(&mut self.fb, rendered_sy, line as i32);
                    rendered_sy = line as i32;
                }
                self.state.raster_irq_pending = true;
                self.m68k.invalidate_irq_cache();
            }
            if line == 248 {
                if render_video && rendered_sy < 248 {
                    self.state.render_band(&mut self.fb, rendered_sy, 248);
                    rendered_sy = 248;
                }
                if matches!(self.state.variant, Dd3Variant::Ddragon3 | Dd3Variant::Wwfwfstb) {
                    self.state.spriteram_buf.copy_from_slice(&self.state.spriteram);
                }
                self.state.vblank_irq_pending = true;
                self.m68k.invalidate_irq_cache();
            }

            let m68k_target = m68k_start
                + (m68k_per_frame * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);
            if self.m68k.cycles() < m68k_target {
                let mut bus = Ddragon3M68kBus(&mut self.state);
                self.m68k.run(&mut bus, m68k_target);
            }

            let next_z80 =
                (Z80_CYCLES_PER_FRAME * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);
            let z80_slice = next_z80 - z80_acc;
            z80_acc = next_z80;
            if has_z80 && z80_slice > 0 {
                let z80_target = self.z80.cycles() + z80_slice;
                let mut zbus = TechnosZ80Bus(&mut self.state.sound);
                self.z80.run(&mut zbus, z80_target);
            }
        }

        let z80_end = if has_z80 {
            self.z80.cycles()
        } else {
            self.state.sound.last_z80_cycle + Z80_CYCLES_PER_FRAME
        };
        self.state.sound.catch_up(z80_end);

        let out_frames = next_audio_frame_samples(&mut self.audio_sample_rem);
        self.state.sound.mix_into(&mut self.mixer, out_frames);
    }

    fn reset(&mut self) {
        self.state.reset();
        self.m68k = M68kCpu::new();
        {
            let mut bus = Ddragon3M68kBus(&mut self.state);
            self.m68k.reset(&mut bus);
        }
        self.m68k.set_cycles(0);
        self.z80 = crate::z80::power_on();
        self.z80.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
        self.audio_sample_rem = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
        self.state.apply_config(config);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TDD3", 1, |io, _| {
            self.m68k.state(io);
            self.z80.state(io);
            io.bytes(&mut self.state.main_ram);
            state_u16_slice(&mut self.state.fg_vram, io);
            state_u16_slice(&mut self.state.bg_vram, io);
            if !self.state.bg_extra_ram.is_empty() {
                state_u16_slice(&mut self.state.bg_extra_ram, io);
            }
            if !self.state.fg0_vram.is_empty() {
                state_u16_slice(&mut self.state.fg0_vram, io);
            }
            state_u16_slice(&mut self.state.spriteram, io);
            state_u16_slice(&mut self.state.spriteram_buf, io);
            state_u16_slice(&mut self.state.palette_ram, io);
            state_palette(&mut self.state.palette, io);
            self.state.vreg.state(io);
            self.state.pri.state(io);
            self.state.bg_scrollx.state(io);
            self.state.bg_scrolly.state(io);
            self.state.fg_scrollx.state(io);
            self.state.fg_scrolly.state(io);
            self.state.bg_tilebase.state(io);
            self.state.flip_screen.state(io);
            self.state.vblank_irq_pending.state(io);
            self.state.raster_irq_pending.state(io);
            self.state.in_vblank.state(io);
            self.state.sound.state(io);
            self.audio_sample_rem.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }
}

fn create_ddragon3(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Ddragon3Board::new(rom_set, config)?))
}

// ============================================================================
// 2. Technos WWF Superstars (`technos_wwfsstar`)
// ============================================================================

/// Quadrant tilemap mapper for `wwfsstar` 32x32 BG0 layer.
#[inline]
const fn wwfsstar_bg0_scan(col: usize, row: usize) -> usize {
    (col & 0x0F) + ((row & 0x0F) << 4) + ((col & 0x10) << 4) + ((row & 0x10) << 5)
}

struct WwfsstarState {
    is_bootleg_2203: bool,
    main_rom: Vec<u8>,
    main_ram: Vec<u8>,
    fg0_vram: Vec<u16>,
    bg0_vram: Vec<u16>,
    spriteram: Vec<u16>,
    palette_ram: Vec<u16>,
    palette: Vec<[u8; 4]>,
    scroll: [u16; 2],
    flip_screen: bool,

    fg_tiles: Vec<u8>,
    fg_tile_count: usize,
    sprites: Vec<u8>,
    sprite_count: usize,
    bg_tiles: Vec<u8>,
    bg_tile_count: usize,

    irq6_pending: bool,
    irq5_pending: bool,
    vblank: bool,

    input: FrameInput,
    dsw1: u8,
    dsw2: u8,
    sound: TechnosSoundState,
}

impl WwfsstarState {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let is_bootleg_2203 = rom_set.desc.shortname == "wwfsstarb2";
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let z80_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
        let oki_rom = rom_set.region("oki").unwrap_or(&[]).to_vec();

        let (fg_tiles, fg_tile_count) = decode_tiles_8x8x4(rom_set.require_region("fgtiles")?);
        let (sprites, sprite_count) = decode_wwfsstar_16x16(rom_set.require_region("sprites")?);
        let (bg_tiles, bg_tile_count) = decode_wwfsstar_16x16(rom_set.require_region("bgtiles")?);

        let sound_kind =
            if is_bootleg_2203 { SoundMapKind::MapWwfsstarB2 } else { SoundMapKind::Map8800 };

        let mut st = Self {
            is_bootleg_2203,
            main_rom,
            main_ram: vec![0u8; 0x4000],
            fg0_vram: vec![0u16; 0x0800],
            bg0_vram: vec![0u16; 0x0800],
            spriteram: vec![0u16; 0x0200],
            palette_ram: vec![0u16; 384],
            palette: vec![[0, 0, 0, 0xFF]; 384],
            scroll: [0; 2],
            flip_screen: false,
            fg_tiles,
            fg_tile_count,
            sprites,
            sprite_count,
            bg_tiles,
            bg_tile_count,
            irq6_pending: false,
            irq5_pending: false,
            vblank: false,
            input: FrameInput::default(),
            dsw1: 0xFF,
            dsw2: 0xFF,
            sound: TechnosSoundState::new(
                sound_kind,
                OKI_CLOCK_STD_HZ,
                0.45,
                0.47,
                z80_rom,
                oki_rom,
            ),
        };
        st.apply_config(config);
        Ok(st)
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.dsw1 = if config.dip_a != 0 { config.dip_a } else { 0xFF };
        self.dsw2 = if config.dip_b != 0 { config.dip_b } else { 0xFF };
        let diff_bits = match config.difficulty {
            Difficulty::Default => None,
            Difficulty::Easiest | Difficulty::Easy => Some(0x01),
            Difficulty::Normal => Some(0x03),
            Difficulty::Hard => Some(0x02),
            Difficulty::Hardest => Some(0x00),
        };
        if let Some(bits) = diff_bits {
            self.dsw2 = (self.dsw2 & !0x03) | bits;
        }
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.fg0_vram.fill(0);
        self.bg0_vram.fill(0);
        self.spriteram.fill(0);
        self.palette_ram.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.scroll = [0; 2];
        self.flip_screen = false;
        self.irq6_pending = false;
        self.irq5_pending = false;
        self.vblank = false;
        self.sound.reset();
    }

    fn read_p1(&self) -> u16 {
        let pad = self.input.pads[0];
        let (up, down, left, right) = player_dirs(&self.input, 0);
        let mut v = 0xFFu8;
        if right {
            v &= !0x01;
        }
        if left {
            v &= !0x02;
        }
        if up {
            v &= !0x04;
        }
        if down {
            v &= !0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if pad.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        if pad.has(ArcadePad::START) {
            v &= !0x80;
        }
        0xFF00 | u16::from(v)
    }

    fn read_p2(&self) -> u16 {
        let pad = self.input.pads[1];
        let (up, down, left, right) = player_dirs(&self.input, 1);
        let mut v = 0xFFu8;
        if right {
            v &= !0x01;
        }
        if left {
            v &= !0x02;
        }
        if up {
            v &= !0x04;
        }
        if down {
            v &= !0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if pad.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        // Button C (1P/2P VS CPU): mapped to P3 Start or P1/P2 BTN3 for convenience.
        if self.input.pads[2].has(ArcadePad::START)
            || self.input.pads[0].has(ArcadePad::BTN3)
            || pad.has(ArcadePad::BTN3)
        {
            v &= !0x40;
        }
        if pad.has(ArcadePad::START) {
            v &= !0x80;
        }
        0xFF00 | u16::from(v)
    }

    fn read_system(&self) -> u16 {
        let mut v = 0xFEu8;
        if self.vblank {
            v |= 0x01;
        }
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x04;
        }
        if self.input.pads[0].has(ArcadePad::SERVICE) || self.input.pads[1].has(ArcadePad::SERVICE)
        {
            v &= !0x08;
        }
        0xFF00 | u16::from(v)
    }

    fn read_m68k_word(&self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x00_0000..=0x03_FFFF => read_be_u16(&self.main_rom, a as usize),
            0x08_0000..=0x08_0FFF => self.fg0_vram[((a - 0x08_0000) >> 1) as usize],
            0x0C_0000..=0x0C_0FFF => self.bg0_vram[((a - 0x0C_0000) >> 1) as usize],
            0x10_0000..=0x10_03FF => self.spriteram[((a - 0x10_0000) >> 1) as usize],
            0x14_0000..=0x14_02FF => self.palette_ram[((a - 0x14_0000) >> 1) as usize],
            0x18_0000..=0x18_0001 => 0xFF00 | u16::from(self.dsw1),
            0x18_0002..=0x18_0003 => 0xFF00 | u16::from(self.dsw2),
            0x18_0004..=0x18_0005 => self.read_p1(),
            0x18_0006..=0x18_0007 => self.read_p2(),
            0x18_0008..=0x18_0009 => self.read_system(),
            0x1C_0000..=0x1C_3FFF => read_be_u16(&self.main_ram, (a - 0x1C_0000) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_m68k_word(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x08_0000..=0x08_0FFF => {
                combine_u16(&mut self.fg0_vram[((a - 0x08_0000) >> 1) as usize], val, mask);
            }
            0x0C_0000..=0x0C_0FFF => {
                combine_u16(&mut self.bg0_vram[((a - 0x0C_0000) >> 1) as usize], val, mask);
            }
            0x10_0000..=0x10_03FF => {
                combine_u16(&mut self.spriteram[((a - 0x10_0000) >> 1) as usize], val, mask);
            }
            0x14_0000..=0x14_02FF => {
                let idx = ((a - 0x14_0000) >> 1) as usize;
                combine_u16(&mut self.palette_ram[idx], val, mask);
                self.palette[idx] = bgr444_rgba(self.palette_ram[idx]);
            }
            0x18_0000..=0x18_0001 => self.irq6_pending = false,
            0x18_0002..=0x18_0003 => self.irq5_pending = false,
            0x18_0004..=0x18_0005 => combine_u16(&mut self.scroll[0], val, mask),
            0x18_0006..=0x18_0007 => combine_u16(&mut self.scroll[1], val, mask),
            0x18_0008..=0x18_0009 if (mask & 0x00FF) != 0 => {
                self.sound.latch.write((val & 0xFF) as u8);
            }
            0x18_000A..=0x18_000B => self.flip_screen = (val & 1) != 0,
            0x1C_0000..=0x1C_3FFF => {
                write_be_u16(&mut self.main_ram, (a - 0x1C_0000) as usize, val, mask);
            }
            _ => {}
        }
    }

    fn render_band(&self, fb: &mut Framebuffer, sy0: i32, sy1: i32) {
        let fy0 = (sy0 - 8).clamp(0, 240);
        let fy1 = (sy1 - 8).clamp(0, 240);
        if fy0 >= fy1 {
            return;
        }
        let fw = fb.width() as i32;
        let fb_w = fb.width() as usize;
        let pal_len = self.palette.len();

        // 1. BG0 (opaque 32x32 16x16 tiles with quadrant scan mapper).
        if self.bg_tile_count > 0 {
            let sx_reg = i32::from(self.scroll[0]);
            let sy_reg = i32::from(self.scroll[1]);
            let rgba = fb.rgba_mut();
            for fy in fy0..fy1 {
                let sy = fy + 8;
                let sample_y = if self.flip_screen { 255 - sy } else { sy };
                let my = (sample_y + sy_reg).rem_euclid(512) as usize;
                let ty = my >> 4;
                let py = my & 15;
                let dst_row = (fy as usize) * fb_w;
                for fx in 0..fw {
                    let sample_x = if self.flip_screen { fw - 1 - fx } else { fx };
                    let mx = (sample_x + sx_reg).rem_euclid(512) as usize;
                    let tx = mx >> 4;
                    let px_base = mx & 15;
                    let tile_idx = wwfsstar_bg0_scan(tx, ty) * 2;
                    let w0 = self.bg0_vram[tile_idx];
                    let w1 = self.bg0_vram[tile_idx + 1];
                    let code = (usize::from(w1 & 0x00FF) | (usize::from(w0 & 0x000F) << 8))
                        % self.bg_tile_count;
                    let flipx = (w0 & 0x0080) != 0;
                    let px = if flipx { 15 - px_base } else { px_base };
                    let pen = self.bg_tiles[code * 256 + py * 16 + px];
                    let colbank = usize::from((w0 & 0x0070) >> 4);
                    let cidx = 256 + colbank * 16 + usize::from(pen);
                    let col = if cidx < pal_len { self.palette[cidx] } else { [0, 0, 0, 0xFF] };
                    let off = (dst_row + fx as usize) * 4;
                    rgba[off..off + 4].copy_from_slice(&col);
                }
            }
        }

        // 2. Sprites (10 bytes = 5 words per sprite, unbuffered).
        if self.sprite_count > 0 {
            let mut off = 0usize;
            while off + 5 <= self.spriteram.len() {
                let s1 = self.spriteram[off + 1];
                if (s1 & 0x0001) != 0 {
                    let s0 = self.spriteram[off];
                    let s2 = self.spriteram[off + 2];
                    let s3 = self.spriteram[off + 3];
                    let s4 = self.spriteram[off + 4];

                    let raw_y = i32::from(s0 & 0x00FF) | (i32::from(s1 & 0x0004) << 6);
                    let mut ypos = ((256 - raw_y) & 0x1FF) - 16;
                    let raw_x = i32::from(s4 & 0x00FF) | (i32::from(s1 & 0x0008) << 5);
                    let mut xpos = ((256 - raw_x) & 0x1FF) - 16;

                    let mut flipx = (s2 & 0x0080) != 0;
                    let mut flipy = (s2 & 0x0040) != 0;
                    let chain = i32::from((s1 & 0x0002) >> 1) + 1;
                    let mut number = usize::from(s3 & 0x00FF) | (usize::from(s2 & 0x003F) << 8);
                    number &= !(chain as usize - 1);
                    let color_base = 128 + usize::from((s1 & 0x00F0) >> 4) * 16;

                    if self.flip_screen {
                        flipy = !flipy;
                        flipx = !flipx;
                        ypos = 240 - ypos;
                        xpos = 240 - xpos;
                    }

                    for count in 0..chain {
                        let sy = if self.flip_screen {
                            if !flipy {
                                ypos + 16 * count
                            } else {
                                ypos + 16 * (chain - 1) - 16 * count
                            }
                        } else if !flipy {
                            ypos - 16 * (chain - 1) + 16 * count
                        } else {
                            ypos - 16 * count
                        };
                        blit_tile_band(
                            fb,
                            &self.sprites,
                            self.sprite_count,
                            16,
                            16,
                            number + count as usize,
                            &self.palette,
                            color_base,
                            xpos,
                            sy - 8,
                            flipx,
                            flipy,
                            Some(0),
                            fy0,
                            fy1,
                        );
                    }
                }
                off += 5;
            }
        }

        // 3. FG0 (32x32 8x8 text overlay, transparent pen 0).
        if self.fg_tile_count > 0 {
            let rgba = fb.rgba_mut();
            for fy in fy0..fy1 {
                let sy = fy + 8;
                let sample_y = if self.flip_screen { 255 - sy } else { sy };
                let my = (sample_y & 0xFF) as usize;
                let ty = my >> 3;
                let py = my & 7;
                let dst_row = (fy as usize) * fb_w;
                for fx in 0..fw {
                    let sample_x = if self.flip_screen { fw - 1 - fx } else { fx };
                    let mx = (sample_x & 0xFF) as usize;
                    let tx = mx >> 3;
                    let px = mx & 7;
                    let idx = (ty * 32 + tx) * 2;
                    let w0 = self.fg0_vram[idx];
                    let w1 = self.fg0_vram[idx + 1];
                    let code = (usize::from(w1 & 0x00FF) | (usize::from(w0 & 0x000F) << 8))
                        % self.fg_tile_count;
                    let pen = self.fg_tiles[code * 64 + py * 8 + px];
                    if pen == 0 {
                        continue;
                    }
                    let colbank = usize::from((w0 & 0x00F0) >> 4);
                    let cidx = colbank * 16 + usize::from(pen);
                    let col = if cidx < pal_len { self.palette[cidx] } else { [0, 0, 0, 0xFF] };
                    let off = (dst_row + fx as usize) * 4;
                    rgba[off..off + 4].copy_from_slice(&col);
                }
            }
        }
    }
}

struct WwfsstarM68kBus<'a>(&'a mut WwfsstarState);

impl M68kBus for WwfsstarM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.0.read_m68k_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_m68k_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.0.write_m68k_word(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.0.write_m68k_word(addr & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_m68k_word(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.irq6_pending {
            6
        } else if self.0.irq5_pending {
            5
        } else {
            0
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.irq6_pending || self.0.irq5_pending { at } else { u64::MAX }
    }
}

/// Technos WWF Superstars (`technos_wwfsstar`) arcade board driver.
pub struct WwfsstarBoard {
    desc: &'static RomSetDesc,
    state: WwfsstarState,
    m68k: M68kCpu,
    z80: Z80Cpu,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_sample_rem: u64,
    cpu_speed_percent: u32,
}

impl WwfsstarBoard {
    /// Creates a new `technos_wwfsstar` board instance from `rom_set` and `config`.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let state = WwfsstarState::new(rom_set, config)?;
        let mut board = Self {
            desc: rom_set.desc,
            state,
            m68k: M68kCpu::new(),
            z80: crate::z80::power_on(),
            fb: Framebuffer::new(256, 240),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_sample_rem: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
        };
        board.reset();
        Ok(board)
    }
}

impl ArcadeDriver for WwfsstarBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.state.is_bootleg_2203 {
            "Technos WWF Superstars bootleg (68000 10 MHz + Z80 + 2x YM2203 + OKI6295)".to_string()
        } else {
            "Technos TA-0024 WWF Superstars (68000 10 MHz + Z80 + YM2151 + OKI6295)".to_string()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.sound.begin_frame(render_audio);

        let m68k_per_frame =
            (10_000_000u64 * u64::from(SCANLINES_PER_FRAME) * u64::from(self.cpu_speed_percent))
                / (HSYNC_HZ * 100);
        let has_z80 = !self.state.sound.z80_rom.is_empty();
        let m68k_start = self.m68k.cycles();
        let mut z80_acc = 0u64;
        let mut rendered_sy = 8i32;

        for line in 0..SCANLINES_PER_FRAME {
            if line == 0 {
                self.state.vblank = false;
            }
            if line % 16 == 0 {
                if render_video && line > 8 && line <= 248 {
                    self.state.render_band(&mut self.fb, rendered_sy, line as i32);
                    rendered_sy = line as i32;
                }
                self.state.irq5_pending = true;
                self.m68k.invalidate_irq_cache();
            }
            if line == 240 {
                self.state.vblank = true;
                if render_video && rendered_sy < 240 {
                    self.state.render_band(&mut self.fb, rendered_sy, 240);
                    rendered_sy = 240;
                }
                self.state.irq6_pending = true;
                self.m68k.invalidate_irq_cache();
            }
            if line == 248 && render_video && rendered_sy < 248 {
                self.state.render_band(&mut self.fb, rendered_sy, 248);
                rendered_sy = 248;
            }

            let m68k_target = m68k_start
                + (m68k_per_frame * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);
            if self.m68k.cycles() < m68k_target {
                let mut bus = WwfsstarM68kBus(&mut self.state);
                self.m68k.run(&mut bus, m68k_target);
            }

            let next_z80 =
                (Z80_CYCLES_PER_FRAME * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);
            let z80_slice = next_z80 - z80_acc;
            z80_acc = next_z80;
            if has_z80 && z80_slice > 0 {
                let z80_target = self.z80.cycles() + z80_slice;
                let mut zbus = TechnosZ80Bus(&mut self.state.sound);
                self.z80.run(&mut zbus, z80_target);
            }
        }

        let z80_end = if has_z80 {
            self.z80.cycles()
        } else {
            self.state.sound.last_z80_cycle + Z80_CYCLES_PER_FRAME
        };
        self.state.sound.catch_up(z80_end);

        let out_frames = next_audio_frame_samples(&mut self.audio_sample_rem);
        self.state.sound.mix_into(&mut self.mixer, out_frames);
    }

    fn reset(&mut self) {
        self.state.reset();
        self.m68k = M68kCpu::new();
        {
            let mut bus = WwfsstarM68kBus(&mut self.state);
            self.m68k.reset(&mut bus);
        }
        self.m68k.set_cycles(0);
        self.z80 = crate::z80::power_on();
        self.z80.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
        self.audio_sample_rem = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
        self.state.apply_config(config);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TWWS", 1, |io, _| {
            self.m68k.state(io);
            self.z80.state(io);
            io.bytes(&mut self.state.main_ram);
            state_u16_slice(&mut self.state.fg0_vram, io);
            state_u16_slice(&mut self.state.bg0_vram, io);
            state_u16_slice(&mut self.state.spriteram, io);
            state_u16_slice(&mut self.state.palette_ram, io);
            state_palette(&mut self.state.palette, io);
            state_u16_slice(&mut self.state.scroll, io);
            self.state.flip_screen.state(io);
            self.state.irq6_pending.state(io);
            self.state.irq5_pending.state(io);
            self.state.vblank.state(io);
            self.state.sound.state(io);
            self.audio_sample_rem.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }
}

fn create_wwfsstar(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(WwfsstarBoard::new(rom_set, config)?))
}

// ============================================================================
// 3. Technos Shadow Force (`technos_shadfrce`)
// ============================================================================

struct ShadfrceState {
    is_us_6btn: bool,
    main_rom: Vec<u8>,
    main_ram: Vec<u8>,
    bg0_vram: Vec<u16>,
    bg0_pad_ram: Vec<u16>,
    bg1_vram: Vec<u16>,
    bg1_pad_ram: Vec<u16>,
    fg_vram: Vec<u16>,
    spriteram: Vec<u16>,
    spriteram_buf: Vec<u16>,
    palette_ram: Vec<u16>,
    palette: Vec<[u8; 4]>,

    chars: Vec<u8>,
    char_count: usize,
    sprites: Vec<u8>,
    sprite_count: usize,
    tiles: Vec<u8>,
    tile_count: usize,

    bg0_scrollx: u16,
    bg0_scrolly: u16,
    bg1_scrollx: u16,
    bg1_scrolly: u16,
    flip_screen: bool,
    screen_brt: u8,
    video_enable: bool,
    irqs_enable: bool,
    raster_scanline: u16,
    raster_irq_enable: bool,
    prev_irq_w: u16,
    vblank: u8,

    irq1_pending: bool,
    irq2_pending: bool,
    irq3_pending: bool,

    bg0_prio: Vec<u8>,

    input: FrameInput,
    dsw1: u8,
    dsw2: u8,
    sound: TechnosSoundState,
}

impl ShadfrceState {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let is_us_6btn = rom_set.desc.shortname == "shadfrceu";
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let z80_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
        let oki_rom = rom_set.region("oki").unwrap_or(&[]).to_vec();

        let (chars, char_count) = decode_tiles_8x8x4(rom_set.require_region("chars")?);
        let (sprites, sprite_count) =
            decode_shadfrce_sprites_16x16x5(rom_set.require_region("sprites")?);
        let (tiles, tile_count) = decode_shadfrce_bg_16x16x6(rom_set.require_region("tiles")?);

        let mut st = Self {
            is_us_6btn,
            main_rom,
            main_ram: vec![0u8; 0x1_0000],
            bg0_vram: vec![0u16; 0x0800],
            bg0_pad_ram: vec![0u16; 0x0800],
            bg1_vram: vec![0u16; 0x0400],
            bg1_pad_ram: vec![0u16; 0x0C00],
            fg_vram: vec![0u16; 0x1000],
            spriteram: vec![0u16; 0x1000],
            spriteram_buf: vec![0u16; 0x1000],
            palette_ram: vec![0u16; 0x4000],
            palette: vec![[0, 0, 0, 0xFF]; 0x4000],
            chars,
            char_count,
            sprites,
            sprite_count,
            tiles,
            tile_count,
            bg0_scrollx: 0,
            bg0_scrolly: 0,
            bg1_scrollx: 0,
            bg1_scrolly: 0,
            flip_screen: false,
            screen_brt: 0xFF,
            video_enable: false,
            irqs_enable: false,
            raster_scanline: 0,
            raster_irq_enable: false,
            prev_irq_w: 0,
            vblank: 0,
            irq1_pending: false,
            irq2_pending: false,
            irq3_pending: false,
            bg0_prio: vec![0u8; 320 * 240],
            input: FrameInput::default(),
            dsw1: 0xFE,
            dsw2: if is_us_6btn { 0xFB } else { 0xFF },
            sound: TechnosSoundState::new(
                SoundMapKind::MapShadfrce,
                OKI_CLOCK_SHADFRCE_HZ,
                0.50,
                0.50,
                z80_rom,
                oki_rom,
            ),
        };
        st.apply_config(config);
        Ok(st)
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        let def1 = 0xFE;
        let def2 = if self.is_us_6btn { 0xFB } else { 0xFF };
        self.dsw1 = if config.dip_a != 0 { config.dip_a } else { def1 };
        self.dsw2 = if config.dip_b != 0 { config.dip_b } else { def2 };
        if config.free_play {
            self.dsw1 &= !0x10;
        }
        let diff_bits = match config.difficulty {
            Difficulty::Default => None,
            Difficulty::Easiest | Difficulty::Easy => Some(0x02),
            Difficulty::Normal => Some(0x03),
            Difficulty::Hard => Some(0x01),
            Difficulty::Hardest => Some(0x00),
        };
        if let Some(bits) = diff_bits {
            self.dsw2 = (self.dsw2 & !0x03) | bits;
        }
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.bg0_vram.fill(0);
        self.bg0_pad_ram.fill(0);
        self.bg1_vram.fill(0);
        self.bg1_pad_ram.fill(0);
        self.fg_vram.fill(0);
        self.spriteram.fill(0);
        self.spriteram_buf.fill(0);
        self.palette_ram.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.bg0_scrollx = 0;
        self.bg0_scrolly = 0;
        self.bg1_scrollx = 0;
        self.bg1_scrolly = 0;
        self.flip_screen = false;
        self.screen_brt = 0xFF;
        self.video_enable = false;
        self.irqs_enable = false;
        self.raster_scanline = 0;
        self.raster_irq_enable = false;
        self.prev_irq_w = 0;
        self.vblank = 0;
        self.irq1_pending = false;
        self.irq2_pending = false;
        self.irq3_pending = false;
        self.bg0_prio.fill(0);
        self.sound.reset();
    }

    fn read_inputs(&self, offset: usize) -> u16 {
        let mut dsw1 = self.dsw1;
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            dsw1 &= !0x80;
        }
        let dsw2 = self.dsw2;

        match offset {
            0 => {
                let p1 = active_low_r_l_u_d_b123(&self.input, 0, true);
                let mut sys = 0x0Fu8;
                if self.input.pads[0].has(ArcadePad::COIN) {
                    sys &= !0x01;
                }
                if self.input.pads[1].has(ArcadePad::COIN) {
                    sys &= !0x02;
                }
                if self.input.pads[0].has(ArcadePad::SERVICE)
                    || self.input.pads[1].has(ArcadePad::SERVICE)
                {
                    sys &= !0x04;
                }
                u16::from(p1) | (u16::from(dsw2 & 0xC0) << 6) | (u16::from(sys & 0x0F) << 8)
            }
            1 => {
                let p2 = active_low_r_l_u_d_b123(&self.input, 1, true);
                u16::from(p2) | (u16::from(dsw2 & 0x3F) << 8)
            }
            2 => {
                let mut extra = 0xFFu8;
                if self.is_us_6btn {
                    let p1 = self.input.pads[0];
                    let p2 = self.input.pads[1];
                    if p1.has(ArcadePad::BTN4) {
                        extra &= !0x01;
                    }
                    if p1.has(ArcadePad::BTN5) {
                        extra &= !0x02;
                    }
                    if p1.has(ArcadePad::BTN6) {
                        extra &= !0x04;
                    }
                    if p2.has(ArcadePad::BTN4) {
                        extra &= !0x08;
                    }
                    if p2.has(ArcadePad::BTN5) {
                        extra &= !0x10;
                    }
                    if p2.has(ArcadePad::BTN6) {
                        extra &= !0x20;
                    }
                }
                u16::from(extra) | (u16::from(dsw1 & 0x3F) << 8)
            }
            3 => {
                let misc = 0xFFu16;
                0x00FF
                    | (u16::from(dsw1 & 0xC0) << 2)
                    | ((misc & 0x38) << 8)
                    | (u16::from(self.vblank) << 8)
            }
            _ => 0xFFFF,
        }
    }

    fn read_m68k_word(&self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x00_0000..=0x0F_FFFF => read_be_u16(&self.main_rom, a as usize),
            0x10_0000..=0x10_0FFF => self.bg0_vram[((a - 0x10_0000) >> 1) as usize],
            0x10_1000..=0x10_1FFF => self.bg0_pad_ram[((a - 0x10_1000) >> 1) as usize],
            0x10_2000..=0x10_27FF => self.bg1_vram[((a - 0x10_2000) >> 1) as usize],
            0x10_2800..=0x10_3FFF => self.bg1_pad_ram[((a - 0x10_2800) >> 1) as usize],
            0x14_0000..=0x14_1FFF => self.fg_vram[((a - 0x14_0000) >> 1) as usize],
            0x14_2000..=0x14_3FFF => self.spriteram[((a - 0x14_2000) >> 1) as usize],
            0x18_0000..=0x18_7FFF => self.palette_ram[((a - 0x18_0000) >> 1) as usize],
            0x1C_000A..=0x1C_000B | 0x1D_000C..=0x1D_000D => 0,
            0x1D_0020..=0x1D_0027 => self.read_inputs(((a - 0x1D_0020) >> 1) as usize),
            0x1F_0000..=0x1F_FFFF => read_be_u16(&self.main_ram, (a - 0x1F_0000) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_m68k_word(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x10_0000..=0x10_0FFF => {
                combine_u16(&mut self.bg0_vram[((a - 0x10_0000) >> 1) as usize], val, mask);
            }
            0x10_1000..=0x10_1FFF => {
                combine_u16(&mut self.bg0_pad_ram[((a - 0x10_1000) >> 1) as usize], val, mask);
            }
            0x10_2000..=0x10_27FF => {
                combine_u16(&mut self.bg1_vram[((a - 0x10_2000) >> 1) as usize], val, mask);
            }
            0x10_2800..=0x10_3FFF => {
                combine_u16(&mut self.bg1_pad_ram[((a - 0x10_2800) >> 1) as usize], val, mask);
            }
            0x14_0000..=0x14_1FFF => {
                combine_u16(&mut self.fg_vram[((a - 0x14_0000) >> 1) as usize], val, mask);
            }
            0x14_2000..=0x14_3FFF => {
                combine_u16(&mut self.spriteram[((a - 0x14_2000) >> 1) as usize], val, mask);
            }
            0x18_0000..=0x18_7FFF => {
                let idx = ((a - 0x18_0000) >> 1) as usize;
                combine_u16(&mut self.palette_ram[idx], val, mask);
                self.palette[idx] = bgr555_rgba(self.palette_ram[idx]);
            }
            0x1C_0000..=0x1C_0001 => self.bg0_scrollx = val & 0x1FF,
            0x1C_0002..=0x1C_0003 => self.bg0_scrolly = val & 0x1FF,
            0x1C_0004..=0x1C_0005 => self.bg1_scrollx = val & 0x1FF,
            0x1C_0006..=0x1C_0007 => self.bg1_scrolly = val & 0x1FF,
            0x1C_000A..=0x1C_000B => self.flip_screen = (val & 0x01) != 0,
            0x1D_0000..=0x1D_0001 => self.irq3_pending = false,
            0x1D_0002..=0x1D_0003 => self.irq2_pending = false,
            0x1D_0004..=0x1D_0005 => self.irq1_pending = false,
            0x1D_0006..=0x1D_0007 => {
                self.irqs_enable = (val & 1) != 0;
                self.video_enable = (val & 8) != 0;
                if (self.prev_irq_w & 4) == 0 && (val & 4) != 0 {
                    self.raster_irq_enable = true;
                }
                if (self.prev_irq_w & 4) != 0 && (val & 4) == 0 {
                    self.raster_irq_enable = false;
                }
                self.prev_irq_w = val;
            }
            0x1D_0008..=0x1D_0009 => self.raster_scanline = val,
            0x1D_000C..=0x1D_000D => {
                // 0x1D000C (high byte) = soundlatch, 0x1D000D (low byte) = screen brightness.
                if (mask & 0xFF00) != 0 {
                    self.sound.latch.write((val >> 8) as u8);
                }
                if (mask & 0x00FF) != 0 {
                    self.screen_brt = (val & 0xFF) as u8;
                }
            }
            0x1F_0000..=0x1F_FFFF => {
                write_be_u16(&mut self.main_ram, (a - 0x1F_0000) as usize, val, mask);
            }
            _ => {}
        }
    }

    fn render_band(&mut self, fb: &mut Framebuffer, sy0: i32, sy1: i32) {
        let fy0 = (sy0 - 8).clamp(0, 240);
        let fy1 = (sy1 - 8).clamp(0, 240);
        if fy0 >= fy1 {
            return;
        }
        let fw = fb.width() as i32;
        let fb_w = fb.width() as usize;
        let brt = self.screen_brt;
        let flip_screen = self.flip_screen;
        let band_start = (fy0 as usize) * fb_w;
        let band_end = (fy1 as usize) * fb_w;

        // Clear priority band.
        self.bg0_prio[band_start..band_end].fill(0);

        if !self.video_enable {
            fb.rgba_mut().as_chunks_mut::<4>().0[band_start..band_end].fill([0, 0, 0, 0xFF]);
            return;
        }

        // When BG1 is present, it fills every pixel in the band opaquely, so brightness scaling
        // can be applied once at the end of the band instead of per pixel in every layer.
        let defer_brt = self.tile_count > 0;
        let layer_brt = if defer_brt { 0xFF } else { brt };

        // 1. BG1 (opaque 32x32 16x16 6bpp tiles) & 2. BG0 (transparent pen 0, bg0_prio=1).
        if self.tile_count > 0 {
            let tile_count = self.tile_count;
            let tiles_pow2 = tile_count.is_power_of_two();
            let tile_mask = tile_count - 1;
            let sx = i32::from(self.bg1_scrollx);
            let sy_reg = i32::from(self.bg1_scrolly);
            let fb_px = fb.rgba_mut().as_chunks_mut::<4>().0;
            let mx1_start =
                if flip_screen { ((fw - 1 + sx) & 511) as usize } else { (sx & 511) as usize };

            for fy in fy0..fy1 {
                let sy = fy + 8;
                let sample_y = if flip_screen { 255 - sy } else { sy };
                let my = ((sample_y + sy_reg) & 511) as usize;
                let ty = my >> 4;
                let py = my & 15;
                let vram_row = ty * 32;
                let dst_row = &mut fb_px[(fy as usize) * fb_w..(fy as usize + 1) * fb_w];

                let mut fx = 0usize;
                let mut mx = mx1_start;
                if !flip_screen {
                    while fx < fb_w {
                        let tx = mx >> 4;
                        let px = mx & 15;
                        let span = (16 - px).min(fb_w - fx);
                        let w = self.bg1_vram[vram_row + tx];
                        let raw_code = usize::from(w) & 0x0FFF;
                        let code =
                            if tiles_pow2 { raw_code & tile_mask } else { raw_code % tile_count };
                        let colour = usize::from((w & 0xF000) >> 12) + 64;
                        let pal_base = 0x2000 + colour * 64;
                        let pal = &self.palette[pal_base..pal_base + 64];
                        let row_off = code * 256 + py * 16;
                        let src = &self.tiles[row_off + px..row_off + px + span];
                        for (dst, &pen) in dst_row[fx..fx + span].iter_mut().zip(src.iter()) {
                            *dst = pal[usize::from(pen)];
                        }
                        fx += span;
                        mx = (mx + span) & 511;
                    }
                } else {
                    while fx < fb_w {
                        let tx = mx >> 4;
                        let px = mx & 15;
                        let span = (px + 1).min(fb_w - fx);
                        let w = self.bg1_vram[vram_row + tx];
                        let raw_code = usize::from(w) & 0x0FFF;
                        let code =
                            if tiles_pow2 { raw_code & tile_mask } else { raw_code % tile_count };
                        let colour = usize::from((w & 0xF000) >> 12) + 64;
                        let pal_base = 0x2000 + colour * 64;
                        let pal = &self.palette[pal_base..pal_base + 64];
                        let row_off = code * 256 + py * 16;
                        let src = &self.tiles[row_off + px + 1 - span..row_off + px + 1];
                        for (dst, &pen) in dst_row[fx..fx + span].iter_mut().zip(src.iter().rev()) {
                            *dst = pal[usize::from(pen)];
                        }
                        fx += span;
                        mx = mx.wrapping_sub(span) & 511;
                    }
                }
            }

            // 2. BG0 (transparent pen 0, writes priority=1 to bg0_prio).
            let sx0 = i32::from(self.bg0_scrollx);
            let sy0_reg = i32::from(self.bg0_scrolly);
            let mx0_start =
                if flip_screen { ((fw - 1 + sx0) & 511) as usize } else { (sx0 & 511) as usize };

            for fy in fy0..fy1 {
                let sy = fy + 8;
                let sample_y = if flip_screen { 255 - sy } else { sy };
                let my = ((sample_y + sy0_reg) & 511) as usize;
                let ty = my >> 4;
                let py_base = my & 15;
                let vram_row = ty * 32;
                let row_start = (fy as usize) * fb_w;
                let dst_row = &mut fb_px[row_start..row_start + fb_w];
                let prio_row = &mut self.bg0_prio[row_start..row_start + fb_w];

                let mut fx = 0usize;
                let mut mx = mx0_start;
                if !flip_screen {
                    while fx < fb_w {
                        let tx = mx >> 4;
                        let px_base = mx & 15;
                        let span = (16 - px_base).min(fb_w - fx);
                        let idx = (vram_row + tx) * 2;
                        let w0 = self.bg0_vram[idx];
                        let w1 = self.bg0_vram[idx + 1];
                        let raw_code = usize::from(w1) & 0x3FFF;
                        let code =
                            if tiles_pow2 { raw_code & tile_mask } else { raw_code % tile_count };
                        let flip_y = (w0 & 0x0080) != 0;
                        let py = if flip_y { 15 - py_base } else { py_base };
                        let row_off = code * 256 + py * 16;
                        let tile_row = &self.tiles[row_off..row_off + 16];
                        if tile_row != [0u8; 16] {
                            let flip_x = (w0 & 0x0040) != 0;
                            let mut colour = usize::from(w0 & 0x001F);
                            if (colour & 0x10) != 0 {
                                colour ^= 0x30;
                            }
                            let pal_base = 0x2000 + colour * 64;
                            let pal = &self.palette[pal_base..pal_base + 64];
                            let dst_span = &mut dst_row[fx..fx + span];
                            let prio_span = &mut prio_row[fx..fx + span];
                            if !flip_x {
                                let src = &tile_row[px_base..px_base + span];
                                for ((dst, prio), &pen) in
                                    dst_span.iter_mut().zip(prio_span.iter_mut()).zip(src.iter())
                                {
                                    if pen != 0 {
                                        *prio = 1;
                                        *dst = pal[usize::from(pen)];
                                    }
                                }
                            } else {
                                let src = &tile_row[16 - px_base - span..16 - px_base];
                                for ((dst, prio), &pen) in dst_span
                                    .iter_mut()
                                    .zip(prio_span.iter_mut())
                                    .zip(src.iter().rev())
                                {
                                    if pen != 0 {
                                        *prio = 1;
                                        *dst = pal[usize::from(pen)];
                                    }
                                }
                            }
                        }
                        fx += span;
                        mx = (mx + span) & 511;
                    }
                } else {
                    while fx < fb_w {
                        let tx = mx >> 4;
                        let px_base = mx & 15;
                        let span = (px_base + 1).min(fb_w - fx);
                        let idx = (vram_row + tx) * 2;
                        let w0 = self.bg0_vram[idx];
                        let w1 = self.bg0_vram[idx + 1];
                        let raw_code = usize::from(w1) & 0x3FFF;
                        let code =
                            if tiles_pow2 { raw_code & tile_mask } else { raw_code % tile_count };
                        let flip_y = (w0 & 0x0080) != 0;
                        let py = if flip_y { 15 - py_base } else { py_base };
                        let row_off = code * 256 + py * 16;
                        let tile_row = &self.tiles[row_off..row_off + 16];
                        if tile_row != [0u8; 16] {
                            let flip_x = (w0 & 0x0040) != 0;
                            let mut colour = usize::from(w0 & 0x001F);
                            if (colour & 0x10) != 0 {
                                colour ^= 0x30;
                            }
                            let pal_base = 0x2000 + colour * 64;
                            let pal = &self.palette[pal_base..pal_base + 64];
                            let dst_span = &mut dst_row[fx..fx + span];
                            let prio_span = &mut prio_row[fx..fx + span];
                            if !flip_x {
                                let src = &tile_row[px_base + 1 - span..px_base + 1];
                                for ((dst, prio), &pen) in dst_span
                                    .iter_mut()
                                    .zip(prio_span.iter_mut())
                                    .zip(src.iter().rev())
                                {
                                    if pen != 0 {
                                        *prio = 1;
                                        *dst = pal[usize::from(pen)];
                                    }
                                }
                            } else {
                                let src = &tile_row[15 - px_base..15 - px_base + span];
                                for ((dst, prio), &pen) in
                                    dst_span.iter_mut().zip(prio_span.iter_mut()).zip(src.iter())
                                {
                                    if pen != 0 {
                                        *prio = 1;
                                        *dst = pal[usize::from(pen)];
                                    }
                                }
                            }
                        }
                        fx += span;
                        mx = mx.wrapping_sub(span) & 511;
                    }
                }
            }
        }

        // 3. Buffered 5bpp sprites (reverse order, wraparound, BG0 priority masking).
        if self.sprite_count > 0 {
            let spr_count = self.sprite_count;
            let spr_pow2 = spr_count.is_power_of_two();
            let spr_mask = spr_count - 1;
            let fb_px = fb.rgba_mut().as_chunks_mut::<4>().0;
            let mut off = self.spriteram_buf.len();
            while off >= 8 {
                off -= 8;
                let s0 = self.spriteram_buf[off];
                if (s0 & 0x0004) == 0 {
                    continue;
                }
                let s1 = self.spriteram_buf[off + 1];
                let s4 = self.spriteram_buf[off + 4];
                let s5 = self.spriteram_buf[off + 5];

                let xpos = ((i32::from(s4 & 0x0001) << 8) | i32::from(s5 & 0x00FF)) + 1;
                if (xpos + 16 <= 0 || xpos >= fw) && (xpos - 0x200 + 16 <= 0 || xpos - 0x200 >= fw)
                {
                    continue;
                }

                let ypos = 0x100 - ((i32::from(s0 & 0x0003) << 8) | i32::from(s1 & 0x00FF));
                let height = i32::from((s0 & 0x00E0) >> 5) + 1;
                let top_y = ypos - height * 16 - 8;
                let bot_y = ypos - 8;
                if (bot_y <= fy0 || top_y >= fy1) && (bot_y + 0x200 <= fy0 || top_y + 0x200 >= fy1)
                {
                    continue;
                }

                let s2 = self.spriteram_buf[off + 2];
                let s3 = self.spriteram_buf[off + 3];
                let tile = (usize::from(s2 & 0x00FF) << 8) | usize::from(s3 & 0x00FF);
                let flipx = (s0 & 0x0010) != 0;
                let flipy = (s0 & 0x0008) != 0;
                let mut pal = usize::from(s4 & 0x003E);
                if (pal & 0x20) != 0 {
                    pal ^= 0x60;
                }
                let color_base = 0x1000 + pal * 32;
                let pal_slice = &self.palette[color_base..color_base + 32];
                let behind_bg0 = (s4 & 0x0040) != 0;

                for hcount in 0..height {
                    let base_y = ypos - hcount * 16 - 16 - 8;
                    let y_in_0 = base_y + 16 > fy0 && base_y < fy1;
                    let y_in_1 = base_y + 0x200 + 16 > fy0 && base_y + 0x200 < fy1;
                    if !y_in_0 && !y_in_1 {
                        continue;
                    }
                    let raw_tile = tile + hcount as usize;
                    let tile_idx =
                        if spr_pow2 { raw_tile & spr_mask } else { raw_tile % spr_count };
                    let src_base = tile_idx * 256;

                    for wy in [base_y, base_y + 0x200] {
                        if wy + 16 <= fy0 || wy >= fy1 {
                            continue;
                        }
                        let y0 = 0.max(fy0 - wy);
                        let y1 = 16.min(fy1 - wy);
                        for wx in [xpos, xpos - 0x200] {
                            if wx + 16 <= 0 || wx >= fw {
                                continue;
                            }
                            let x0 = 0.max(-wx) as usize;
                            let x1 = 16.min(fw - wx) as usize;
                            let span = x1 - x0;
                            let dst_x0 = (wx + x0 as i32) as usize;

                            for py in y0..y1 {
                                let sy = if flipy { 15 - py as usize } else { py as usize };
                                let src_row =
                                    &self.sprites[src_base + sy * 16..src_base + sy * 16 + 16];
                                if src_row == [0u8; 16] {
                                    continue;
                                }
                                let p_start = ((wy + py) as usize) * fb_w + dst_x0;
                                let dst_span = &mut fb_px[p_start..p_start + span];
                                let prio_span = &self.bg0_prio[p_start..p_start + span];
                                if !flipx {
                                    blit_shadfrce_sprite_span(
                                        dst_span,
                                        prio_span,
                                        src_row[x0..x1].iter().copied(),
                                        pal_slice,
                                        behind_bg0,
                                        layer_brt,
                                    );
                                } else {
                                    blit_shadfrce_sprite_span(
                                        dst_span,
                                        prio_span,
                                        src_row[16 - x1..16 - x0].iter().rev().copied(),
                                        pal_slice,
                                        behind_bg0,
                                        layer_brt,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }

        // 4. FG 8x8 text overlay (64x32, 4bpp, transparent pen 0).
        if self.char_count > 0 {
            let char_count = self.char_count;
            let char_pow2 = char_count.is_power_of_two();
            let char_mask = char_count - 1;
            let fb_px = fb.rgba_mut().as_chunks_mut::<4>().0;
            let mx_start = if flip_screen { ((fw - 1) & 0x1FF) as usize } else { 0usize };

            for fy in fy0..fy1 {
                let sy = fy + 8;
                let sample_y = if flip_screen { 255 - sy } else { sy };
                let my = (sample_y & 0xFF) as usize;
                let ty = my >> 3;
                let py = my & 7;
                let vram_row = ty * 64;
                let dst_row = &mut fb_px[(fy as usize) * fb_w..(fy as usize + 1) * fb_w];

                let mut fx = 0usize;
                let mut mx = mx_start;
                if !flip_screen {
                    while fx < fb_w {
                        let tx = mx >> 3;
                        let px = mx & 7;
                        let span = (8 - px).min(fb_w - fx);
                        let idx = (vram_row + tx) * 2;
                        let w0 = self.fg_vram[idx];
                        let w1 = self.fg_vram[idx + 1];
                        let raw_code = usize::from(w0 & 0x00FF) | (usize::from(w1 & 0x000F) << 8);
                        let code =
                            if char_pow2 { raw_code & char_mask } else { raw_code % char_count };
                        let row_off = code * 64 + py * 8;
                        let tile_row = &self.chars[row_off..row_off + 8];
                        if tile_row != [0u8; 8] {
                            let colour = usize::from((w1 & 0x00F0) >> 4);
                            // tileinfo.set(0, tileno, colour * 4, 0) on 4bpp = colour * 64.
                            let pal_base = colour * 64;
                            let pal = &self.palette[pal_base..pal_base + 16];
                            let src = &tile_row[px..px + span];
                            if layer_brt == 0xFF {
                                for (dst, &pen) in dst_row[fx..fx + span].iter_mut().zip(src.iter())
                                {
                                    if pen != 0 {
                                        *dst = pal[usize::from(pen)];
                                    }
                                }
                            } else {
                                for (dst, &pen) in dst_row[fx..fx + span].iter_mut().zip(src.iter())
                                {
                                    if pen != 0 {
                                        *dst = scale_rgb(pal[usize::from(pen)], layer_brt);
                                    }
                                }
                            }
                        }
                        fx += span;
                        mx = (mx + span) & 0x1FF;
                    }
                } else {
                    while fx < fb_w {
                        let tx = mx >> 3;
                        let px = mx & 7;
                        let span = (px + 1).min(fb_w - fx);
                        let idx = (vram_row + tx) * 2;
                        let w0 = self.fg_vram[idx];
                        let w1 = self.fg_vram[idx + 1];
                        let raw_code = usize::from(w0 & 0x00FF) | (usize::from(w1 & 0x000F) << 8);
                        let code =
                            if char_pow2 { raw_code & char_mask } else { raw_code % char_count };
                        let row_off = code * 64 + py * 8;
                        let tile_row = &self.chars[row_off..row_off + 8];
                        if tile_row != [0u8; 8] {
                            let colour = usize::from((w1 & 0x00F0) >> 4);
                            let pal_base = colour * 64;
                            let pal = &self.palette[pal_base..pal_base + 16];
                            let src = &tile_row[px + 1 - span..px + 1];
                            if layer_brt == 0xFF {
                                for (dst, &pen) in
                                    dst_row[fx..fx + span].iter_mut().zip(src.iter().rev())
                                {
                                    if pen != 0 {
                                        *dst = pal[usize::from(pen)];
                                    }
                                }
                            } else {
                                for (dst, &pen) in
                                    dst_row[fx..fx + span].iter_mut().zip(src.iter().rev())
                                {
                                    if pen != 0 {
                                        *dst = scale_rgb(pal[usize::from(pen)], layer_brt);
                                    }
                                }
                            }
                        }
                        fx += span;
                        mx = mx.wrapping_sub(span) & 0x1FF;
                    }
                }
            }
        }

        if defer_brt && brt != 0xFF {
            let fb_px = fb.rgba_mut().as_chunks_mut::<4>().0;
            for px in &mut fb_px[band_start..band_end] {
                *px = scale_rgb(*px, brt);
            }
        }
    }
}

#[inline]
fn blit_shadfrce_sprite_span<I: Iterator<Item = u8>>(
    dst_span: &mut [[u8; 4]],
    prio_span: &[u8],
    src_iter: I,
    pal_slice: &[[u8; 4]],
    behind_bg0: bool,
    brt: u8,
) {
    if brt == 0xFF {
        if !behind_bg0 {
            for (dst, pen) in dst_span.iter_mut().zip(src_iter) {
                if pen != 0 {
                    *dst = pal_slice[usize::from(pen)];
                }
            }
        } else {
            for ((dst, &prio), pen) in dst_span.iter_mut().zip(prio_span.iter()).zip(src_iter) {
                if pen != 0 && prio == 0 {
                    *dst = pal_slice[usize::from(pen)];
                }
            }
        }
    } else if !behind_bg0 {
        for (dst, pen) in dst_span.iter_mut().zip(src_iter) {
            if pen != 0 {
                *dst = scale_rgb(pal_slice[usize::from(pen)], brt);
            }
        }
    } else {
        for ((dst, &prio), pen) in dst_span.iter_mut().zip(prio_span.iter()).zip(src_iter) {
            if pen != 0 && prio == 0 {
                *dst = scale_rgb(pal_slice[usize::from(pen)], brt);
            }
        }
    }
}

struct ShadfrceM68kBus<'a>(&'a mut ShadfrceState);

impl M68kBus for ShadfrceM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.0.read_m68k_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_m68k_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.0.write_m68k_word(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.0.write_m68k_word(addr & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_m68k_word(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.irq3_pending {
            3
        } else if self.0.irq2_pending {
            2
        } else if self.0.irq1_pending {
            1
        } else {
            0
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.irq3_pending || self.0.irq2_pending || self.0.irq1_pending {
            at
        } else {
            u64::MAX
        }
    }
}

/// Technos Shadow Force (`technos_shadfrce`) arcade board driver.
pub struct ShadfrceBoard {
    desc: &'static RomSetDesc,
    state: ShadfrceState,
    m68k: M68kCpu,
    z80: Z80Cpu,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_sample_rem: u64,
    cpu_speed_percent: u32,
}

impl ShadfrceBoard {
    /// Creates a new `technos_shadfrce` board instance from `rom_set` and `config`.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let state = ShadfrceState::new(rom_set, config)?;
        let mut board = Self {
            desc: rom_set.desc,
            state,
            m68k: M68kCpu::new(),
            z80: crate::z80::power_on(),
            fb: Framebuffer::new(320, 240),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_sample_rem: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
        };
        board.reset();
        Ok(board)
    }
}

impl ArcadeDriver for ShadfrceBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Technos TA-0032 Shadow Force (68000 14 MHz + Z80 + YM2151 + OKI6295)".to_string()
    }

    fn fast_boot_frames(&self) -> usize {
        1140
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.sound.begin_frame(render_audio);

        let m68k_per_frame =
            (14_000_000u64 * u64::from(SCANLINES_PER_FRAME) * u64::from(self.cpu_speed_percent))
                / (HSYNC_HZ * 100);
        let has_z80 = !self.state.sound.z80_rom.is_empty();
        let m68k_start = self.m68k.cycles();
        let mut z80_acc = 0u64;
        let mut rendered_sy = 8i32;

        for line in 0..SCANLINES_PER_FRAME {
            if line == 0 {
                self.state.vblank = 0;
            } else if line == 247 {
                self.state.vblank = 4;
            }

            if self.state.raster_irq_enable && line == u32::from(self.state.raster_scanline) {
                self.state.raster_scanline = (self.state.raster_scanline + 1) % 240;
                let end_sy = i32::from(self.state.raster_scanline);
                if render_video && end_sy > rendered_sy && end_sy <= 248 {
                    self.state.render_band(&mut self.fb, rendered_sy, end_sy);
                    rendered_sy = end_sy;
                }
                self.state.irq1_pending = true;
                self.m68k.invalidate_irq_cache();
            }

            if self.state.irqs_enable && line % 16 == 0 {
                if render_video && (line as i32) > rendered_sy && line <= 248 {
                    self.state.render_band(&mut self.fb, rendered_sy, line as i32);
                    rendered_sy = line as i32;
                }
                self.state.irq2_pending = true;
                self.m68k.invalidate_irq_cache();
            }

            if line == 248 {
                if render_video && rendered_sy < 248 {
                    self.state.render_band(&mut self.fb, rendered_sy, 248);
                    rendered_sy = 248;
                }
                self.state.spriteram_buf.copy_from_slice(&self.state.spriteram);
                if self.state.irqs_enable {
                    self.state.irq3_pending = true;
                    self.m68k.invalidate_irq_cache();
                }
            }

            let m68k_target = m68k_start
                + (m68k_per_frame * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);
            if self.m68k.cycles() < m68k_target {
                let mut bus = ShadfrceM68kBus(&mut self.state);
                self.m68k.run(&mut bus, m68k_target);
            }

            let next_z80 =
                (Z80_CYCLES_PER_FRAME * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);
            let z80_slice = next_z80 - z80_acc;
            z80_acc = next_z80;
            if has_z80 && z80_slice > 0 {
                let z80_target = self.z80.cycles() + z80_slice;
                let mut zbus = TechnosZ80Bus(&mut self.state.sound);
                self.z80.run(&mut zbus, z80_target);
            }
        }

        let z80_end = if has_z80 {
            self.z80.cycles()
        } else {
            self.state.sound.last_z80_cycle + Z80_CYCLES_PER_FRAME
        };
        self.state.sound.catch_up(z80_end);

        let out_frames = next_audio_frame_samples(&mut self.audio_sample_rem);
        self.state.sound.mix_into(&mut self.mixer, out_frames);
    }

    fn reset(&mut self) {
        self.state.reset();
        self.m68k = M68kCpu::new();
        {
            let mut bus = ShadfrceM68kBus(&mut self.state);
            self.m68k.reset(&mut bus);
        }
        self.m68k.set_cycles(0);
        self.z80 = crate::z80::power_on();
        self.z80.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
        self.audio_sample_rem = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
        self.state.apply_config(config);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TSHF", 1, |io, _| {
            self.m68k.state(io);
            self.z80.state(io);
            io.bytes(&mut self.state.main_ram);
            state_u16_slice(&mut self.state.bg0_vram, io);
            state_u16_slice(&mut self.state.bg0_pad_ram, io);
            state_u16_slice(&mut self.state.bg1_vram, io);
            state_u16_slice(&mut self.state.bg1_pad_ram, io);
            state_u16_slice(&mut self.state.fg_vram, io);
            state_u16_slice(&mut self.state.spriteram, io);
            state_u16_slice(&mut self.state.spriteram_buf, io);
            state_u16_slice(&mut self.state.palette_ram, io);
            state_palette(&mut self.state.palette, io);
            self.state.bg0_scrollx.state(io);
            self.state.bg0_scrolly.state(io);
            self.state.bg1_scrollx.state(io);
            self.state.bg1_scrolly.state(io);
            self.state.flip_screen.state(io);
            self.state.screen_brt.state(io);
            self.state.video_enable.state(io);
            self.state.irqs_enable.state(io);
            self.state.raster_scanline.state(io);
            self.state.raster_irq_enable.state(io);
            self.state.prev_irq_w.state(io);
            self.state.vblank.state(io);
            self.state.irq1_pending.state(io);
            self.state.irq2_pending.state(io);
            self.state.irq3_pending.state(io);
            self.state.sound.state(io);
            self.audio_sample_rem.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }
}

fn create_shadfrce(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(ShadfrceBoard::new(rom_set, config)?))
}

// ============================================================================
// 4. Technos Block Out / Agress (`technos_blockout`)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BlockoutVariant {
    Blockout,
    BlockoutJ,
    Agress,
}

/// Custom weighted `xBGR_444` resistor DAC used by Block Out / Agress.
#[inline]
const fn blockout_xbgr444(raw: u16) -> [u8; 4] {
    #[inline]
    const fn chan(nib: u16) -> u8 {
        let b0 = (nib & 1) as u8;
        let b1 = ((nib >> 1) & 1) as u8;
        let b2 = ((nib >> 2) & 1) as u8;
        let b3 = ((nib >> 3) & 1) as u8;
        0x0E * b0 + 0x1F * b1 + 0x43 * b2 + 0x8F * b3
    }
    [chan(raw), chan(raw >> 4), chan(raw >> 8), 0xFF]
}

struct BlockoutState {
    variant: BlockoutVariant,
    main_rom: Vec<u8>,
    videoram: Vec<u8>,
    work_ram1: Vec<u8>,
    work_ram2: Vec<u8>,
    frontvideoram: Vec<u16>,
    extra_ram: Vec<u8>,
    palette_ram: Vec<u16>,
    palette: Vec<[u8; 4]>,
    front_color: u16,

    irq6_pending: bool,
    irq5_pending: bool,

    input: FrameInput,
    dsw1: u8,
    dsw2: u8,
    sound: TechnosSoundState,
}

impl BlockoutState {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let shortname = rom_set.desc.shortname;
        let variant = match shortname {
            "blockoutj" => BlockoutVariant::BlockoutJ,
            "agress" | "agressb" => BlockoutVariant::Agress,
            _ => BlockoutVariant::Blockout,
        };
        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        // `init_agress`: patch TRACE exception vector/opcode at 0x82 to 0x2700 (big-endian).
        if variant == BlockoutVariant::Agress && main_rom.len() > 0x83 {
            main_rom[0x82] = 0x27;
            main_rom[0x83] = 0x00;
        }
        let z80_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
        let oki_rom = rom_set.region("oki").unwrap_or(&[]).to_vec();

        let mut st = Self {
            variant,
            main_rom,
            videoram: vec![0u8; 0x4_0000],
            work_ram1: vec![0u8; 0xC000],
            work_ram2: vec![0u8; 0xC000],
            frontvideoram: vec![0u16; 0x4000],
            extra_ram: vec![0u8; 0x1_8000],
            palette_ram: vec![0u16; 512],
            palette: vec![[0, 0, 0, 0xFF]; 513],
            front_color: 0,
            irq6_pending: false,
            irq5_pending: false,
            input: FrameInput::default(),
            dsw1: 0xFF,
            dsw2: 0xFF,
            sound: TechnosSoundState::new(
                SoundMapKind::Map8800,
                OKI_CLOCK_STD_HZ,
                0.60,
                0.50,
                z80_rom,
                oki_rom,
            ),
        };
        st.apply_config(config);
        Ok(st)
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.dsw1 = if config.dip_a != 0 { config.dip_a } else { 0xFF };
        self.dsw2 = if config.dip_b != 0 { config.dip_b } else { 0xFF };
        let diff_bits = match config.difficulty {
            Difficulty::Default => None,
            Difficulty::Easiest | Difficulty::Easy => Some(0x02),
            Difficulty::Normal => Some(0x03),
            Difficulty::Hard => Some(0x01),
            Difficulty::Hardest => Some(0x00),
        };
        if let Some(bits) = diff_bits {
            self.dsw2 = (self.dsw2 & !0x03) | bits;
        }
    }

    fn reset(&mut self) {
        self.videoram.fill(0);
        self.work_ram1.fill(0);
        self.work_ram2.fill(0);
        self.frontvideoram.fill(0);
        self.extra_ram.fill(0);
        self.palette_ram.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.front_color = 0;
        self.irq6_pending = false;
        self.irq5_pending = false;
        self.sound.reset();
    }

    fn read_player(&self, player: usize) -> u16 {
        let pad = self.input.pads[player];
        let (up, down, left, right) = player_dirs(&self.input, player);
        let mut v = 0xFFu8;
        if right {
            v &= !0x01;
        }
        if left {
            v &= !0x02;
        }
        if up {
            v &= !0x04;
        }
        if down {
            v &= !0x08;
        }
        match self.variant {
            BlockoutVariant::Blockout => {
                // Bit 4 = Drop (BTN4), Bit 5 = B (BTN2), Bit 6 = C (BTN3).
                if pad.has(ArcadePad::BTN4) {
                    v &= !0x10;
                }
                if pad.has(ArcadePad::BTN2) {
                    v &= !0x20;
                }
                if pad.has(ArcadePad::BTN3) {
                    v &= !0x40;
                }
            }
            BlockoutVariant::BlockoutJ | BlockoutVariant::Agress => {
                if pad.has(ArcadePad::BTN1) {
                    v &= !0x10;
                }
                if pad.has(ArcadePad::BTN2) {
                    v &= !0x20;
                }
                if pad.has(ArcadePad::BTN3) {
                    v &= !0x40;
                }
            }
        }
        if pad.has(ArcadePad::START) {
            v &= !0x80;
        }
        0xFF00 | u16::from(v)
    }

    fn read_system(&self) -> u16 {
        let mut v = 0xFFu8;
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x04;
        }
        if self.input.pads[2].has(ArcadePad::COIN) || self.input.pads[0].has(ArcadePad::SERVICE) {
            v &= !0x08;
        }
        0xFF00 | u16::from(v)
    }

    fn read_dsw2(&self) -> u16 {
        let mut v = self.dsw2;
        if self.variant == BlockoutVariant::Blockout {
            // SW2:7 = P1 A Button (BTN1), SW2:8 = P2 A Button (BTN1).
            v |= 0xC0;
            if self.input.pads[0].has(ArcadePad::BTN1) {
                v &= !0x40;
            }
            if self.input.pads[1].has(ArcadePad::BTN1) {
                v &= !0x80;
            }
        }
        0xFF00 | u16::from(v)
    }

    fn read_m68k_word(&self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x00_0000..=0x03_FFFF => read_be_u16(&self.main_rom, a as usize),
            0x10_0000..=0x10_0001 => self.read_player(0),
            0x10_0002..=0x10_0003 => self.read_player(1),
            0x10_0004..=0x10_0005 => self.read_system(),
            0x10_0006..=0x10_0007 => 0xFF00 | u16::from(self.dsw1),
            0x10_0008..=0x10_0009 => self.read_dsw2(),
            0x18_0000..=0x1B_FFFF => read_be_u16(&self.videoram, (a - 0x18_0000) as usize),
            0x1D_4000..=0x1D_FFFF => read_be_u16(&self.work_ram1, (a - 0x1D_4000) as usize),
            0x1F_4000..=0x1F_FFFF => read_be_u16(&self.work_ram2, (a - 0x1F_4000) as usize),
            0x20_0000..=0x20_7FFF => self.frontvideoram[((a - 0x20_0000) >> 1) as usize],
            0x20_8000..=0x21_FFFF => read_be_u16(&self.extra_ram, (a - 0x20_8000) as usize),
            0x28_0200..=0x28_05FF => self.palette_ram[((a - 0x28_0200) >> 1) as usize],
            _ => 0xFFFF,
        }
    }

    fn write_m68k_word(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x10_0010..=0x10_0011 => self.irq6_pending = false,
            0x10_0012..=0x10_0013 => self.irq5_pending = false,
            0x10_0014..=0x10_0015 if (mask & 0x00FF) != 0 => {
                self.sound.latch.write((val & 0xFF) as u8);
            }
            0x18_0000..=0x1B_FFFF => {
                write_be_u16(&mut self.videoram, (a - 0x18_0000) as usize, val, mask);
            }
            0x1D_4000..=0x1D_FFFF => {
                write_be_u16(&mut self.work_ram1, (a - 0x1D_4000) as usize, val, mask);
            }
            0x1F_4000..=0x1F_FFFF => {
                write_be_u16(&mut self.work_ram2, (a - 0x1F_4000) as usize, val, mask);
            }
            0x20_0000..=0x20_7FFF => {
                combine_u16(&mut self.frontvideoram[((a - 0x20_0000) >> 1) as usize], val, mask);
            }
            0x20_8000..=0x21_FFFF => {
                write_be_u16(&mut self.extra_ram, (a - 0x20_8000) as usize, val, mask);
            }
            0x28_0002..=0x28_0003 => {
                combine_u16(&mut self.front_color, val, mask);
                self.palette[512] = blockout_xbgr444(self.front_color);
            }
            0x28_0200..=0x28_05FF => {
                let idx = ((a - 0x28_0200) >> 1) as usize;
                combine_u16(&mut self.palette_ram[idx], val, mask);
                self.palette[idx] = blockout_xbgr444(self.palette_ram[idx]);
            }
            _ => {}
        }
    }

    fn render_frame(&self, fb: &mut Framebuffer) {
        let front_wire_col = self.palette[512];
        let rgba = fb.rgba_mut();

        // Visible area is x = 0..320, y = 10..250.
        for fy in 0..240usize {
            let y = fy + 10;
            let row_base = y << 9;
            let wire_row = y << 6;
            let dst_row = fy * 320;
            for x in 0..320usize {
                let d = self.frontvideoram[wire_row + (x >> 3)];
                let col = if (d & (1u16 << (7 - (x & 7)))) != 0 {
                    front_wire_col
                } else {
                    let front = self.videoram[row_base | x];
                    let pen = if front != 0 {
                        usize::from(front)
                    } else {
                        usize::from(self.videoram[0x2_0000 | row_base | x]) | 0x100
                    };
                    self.palette[pen]
                };
                let o = (dst_row + x) * 4;
                rgba[o..o + 4].copy_from_slice(&col);
            }
        }
    }
}

struct BlockoutM68kBus<'a>(&'a mut BlockoutState);

impl M68kBus for BlockoutM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        if (0x18_0000..=0x1B_FFFF).contains(&a) {
            return self.0.videoram[(a - 0x18_0000) as usize];
        }
        let w = self.0.read_m68k_word(a & !1);
        if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_m68k_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x00FF_FFFF;
        if (0x18_0000..=0x1B_FFFF).contains(&a) {
            self.0.videoram[(a - 0x18_0000) as usize] = val;
            return;
        }
        if (a & 1) == 0 {
            self.0.write_m68k_word(a & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.0.write_m68k_word(a & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_m68k_word(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.irq6_pending {
            6
        } else if self.0.irq5_pending {
            5
        } else {
            0
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.irq6_pending || self.0.irq5_pending { at } else { u64::MAX }
    }
}

/// Technos Block Out / Agress (`technos_blockout`) arcade board driver.
pub struct BlockoutBoard {
    desc: &'static RomSetDesc,
    state: BlockoutState,
    m68k: M68kCpu,
    z80: Z80Cpu,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_sample_rem: u64,
    cpu_speed_percent: u32,
}

impl BlockoutBoard {
    /// Creates a new `technos_blockout` board instance from `rom_set` and `config`.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let state = BlockoutState::new(rom_set, config)?;
        let mut board = Self {
            desc: rom_set.desc,
            state,
            m68k: M68kCpu::new(),
            z80: crate::z80::power_on(),
            fb: Framebuffer::new(320, 240),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_sample_rem: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
        };
        board.reset();
        Ok(board)
    }
}

impl ArcadeDriver for BlockoutBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Technos TA-0029 Block Out / Agress (68000 10 MHz + Z80 + YM2151 + OKI6295)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.sound.begin_frame(render_audio);

        let m68k_per_frame =
            (10_000_000u64 * u64::from(SCANLINES_PER_FRAME) * u64::from(self.cpu_speed_percent))
                / (HSYNC_HZ * 100);
        let has_z80 = !self.state.sound.z80_rom.is_empty();
        let m68k_start = self.m68k.cycles();
        let mut z80_acc = 0u64;

        for line in 0..SCANLINES_PER_FRAME {
            if line == 0 {
                self.state.irq5_pending = true;
                self.m68k.invalidate_irq_cache();
            }
            if line == 250 {
                if render_video {
                    self.state.render_frame(&mut self.fb);
                }
                self.state.irq6_pending = true;
                self.m68k.invalidate_irq_cache();
            }

            let m68k_target = m68k_start
                + (m68k_per_frame * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);
            if self.m68k.cycles() < m68k_target {
                let mut bus = BlockoutM68kBus(&mut self.state);
                self.m68k.run(&mut bus, m68k_target);
            }

            let next_z80 =
                (Z80_CYCLES_PER_FRAME * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);
            let z80_slice = next_z80 - z80_acc;
            z80_acc = next_z80;
            if has_z80 && z80_slice > 0 {
                let z80_target = self.z80.cycles() + z80_slice;
                let mut zbus = TechnosZ80Bus(&mut self.state.sound);
                self.z80.run(&mut zbus, z80_target);
            }
        }

        let z80_end = if has_z80 {
            self.z80.cycles()
        } else {
            self.state.sound.last_z80_cycle + Z80_CYCLES_PER_FRAME
        };
        self.state.sound.catch_up(z80_end);

        let out_frames = next_audio_frame_samples(&mut self.audio_sample_rem);
        self.state.sound.mix_into(&mut self.mixer, out_frames);
    }

    fn reset(&mut self) {
        self.state.reset();
        self.m68k = M68kCpu::new();
        {
            let mut bus = BlockoutM68kBus(&mut self.state);
            self.m68k.reset(&mut bus);
        }
        self.m68k.set_cycles(0);
        self.z80 = crate::z80::power_on();
        self.z80.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
        self.audio_sample_rem = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
        self.state.apply_config(config);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TBLK", 1, |io, _| {
            self.m68k.state(io);
            self.z80.state(io);
            io.bytes(&mut self.state.videoram);
            io.bytes(&mut self.state.work_ram1);
            io.bytes(&mut self.state.work_ram2);
            state_u16_slice(&mut self.state.frontvideoram, io);
            io.bytes(&mut self.state.extra_ram);
            state_u16_slice(&mut self.state.palette_ram, io);
            state_palette(&mut self.state.palette, io);
            self.state.front_color.state(io);
            self.state.irq6_pending.state(io);
            self.state.irq5_pending.state(io);
            self.state.sound.state(io);
            self.audio_sample_rem.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.work_ram1)
    }
}

fn create_blockout(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(BlockoutBoard::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m68k_driver_and_rom_set_counts() {
        let drvs = drivers();
        assert_eq!(drvs.len(), 4);
        let sets = rom_sets();
        assert_eq!(sets.len(), 33);
        let parents = sets.iter().filter(|d| d.parent.is_none()).count();
        let clones = sets.iter().filter(|d| d.parent.is_some()).count();
        assert_eq!(parents, 7);
        assert_eq!(clones, 26);

        for desc in &sets {
            assert!(
                drvs.iter().any(|f| f.driver_id == desc.driver_id),
                "unknown driver_id {} for {}",
                desc.driver_id,
                desc.shortname
            );
            if let Some(p) = desc.parent {
                assert!(
                    sets.iter().any(|d| d.shortname == p && d.parent.is_none()),
                    "missing parent {p} for clone {}",
                    desc.shortname
                );
            }
        }
    }

    #[test]
    fn blockout_palette_dac_bounds() {
        assert_eq!(blockout_xbgr444(0x0000), [0, 0, 0, 0xFF]);
        assert_eq!(blockout_xbgr444(0x0FFF), [255, 255, 255, 0xFF]);
        assert_eq!(blockout_xbgr444(0x000F), [255, 0, 0, 0xFF]);
        assert_eq!(blockout_xbgr444(0x00F0), [0, 255, 0, 0xFF]);
        assert_eq!(blockout_xbgr444(0x0F00), [0, 0, 255, 0xFF]);
    }

    #[test]
    fn wwfsstar_bg0_quadrant_mapper() {
        assert_eq!(wwfsstar_bg0_scan(0, 0), 0);
        assert_eq!(wwfsstar_bg0_scan(15, 0), 15);
        assert_eq!(wwfsstar_bg0_scan(0, 15), 240);
        assert_eq!(wwfsstar_bg0_scan(16, 0), 256);
        assert_eq!(wwfsstar_bg0_scan(0, 16), 512);
        assert_eq!(wwfsstar_bg0_scan(31, 31), 1023);
    }
}
