//! Early 8-bit Konami 1982-1983 arcade board drivers:
//! - `timeplt`: Time Pilot, Space Pilot, Power Surge, Chance Kun, Bikkuri Card (Z80 + TimepltAudio)
//! - `pooyan`: Pooyan, Pootan (Z80 + TimepltAudio)
//! - `tutankhm`: Tutankham (MC6809E + 4bpp bitmap VRAM + starfield + TimepltAudio)
//! - `junofrst`: Juno First (Konami-1 + 16x16 nibble blitter + Z80 + I8039 + AY-3-8910 + DAC)
//! - `rocnrope`: Roc'n Rope, Ropeman (Konami-1 + TimepltAudio)
//! - `gyruss`: Gyruss, Venus (Z80 + Konami-1 + Z80 sound + I8039 + 5x AY-3-8910 stereo + DAC)
//!
//! Hardware details derived from audited BSD-3-Clause MAME `mame0289` sources:
//! `src/mame/konami/{timeplt,pooyan,tutankhm,tutankhm_v,junofrst,rocnrope,gyruss}.cpp`
//! and `src/mame/shared/timeplt_a.{h,cpp}`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DAC, DOUBLE, SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m6809::Bus as M6809Bus;
use forge_mcs48::{Bus as Mcs48Bus, Cpu as Mcs48Cpu, Model as Mcs48Model};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::konami::kearly::shared::{
    DcBlocker, Konami1Cpu, RcFilter3R, TimepltAudio, ay8910_channel_f32, load_region_padded,
    samples_for_frame, scale_cycles,
};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// All 6 early Konami 1982-1983 driver factories.
pub static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: "timeplt",
        family_name: "Konami Time Pilot (1982)",
        create: create_timeplt,
    },
    DriverFactory {
        driver_id: "pooyan",
        family_name: "Konami Pooyan (1982)",
        create: create_pooyan,
    },
    DriverFactory {
        driver_id: "tutankhm",
        family_name: "Konami Tutankham (1982)",
        create: create_tutankhm,
    },
    DriverFactory {
        driver_id: "junofrst",
        family_name: "Konami Juno First (1983)",
        create: create_junofrst,
    },
    DriverFactory {
        driver_id: "rocnrope",
        family_name: "Konami Roc'n Rope (1983)",
        create: create_rocnrope,
    },
    DriverFactory {
        driver_id: "gyruss",
        family_name: "Konami Gyruss (1983)",
        create: create_gyruss,
    },
];

// ---------------------------------------------------------------------------
// Shared input & GFX decoding helpers for 1982-1983 boards
// ---------------------------------------------------------------------------

/// Encodes standard Konami `IN0` system port (active-low: bit 0=Coin1, 1=Coin2, 2=Service,
/// 3=Start1, 4=Start2).
#[inline]
fn konami_system_port(input: &FrameInput) -> u8 {
    let mut v = 0xFFu8;
    if input.pads[0].has(ArcadePad::COIN) {
        v &= !0x01;
    }
    if input.pads[1].has(ArcadePad::COIN) {
        v &= !0x02;
    }
    if input.pads[0].has(ArcadePad::SERVICE) || input.service_active {
        v &= !0x04;
    }
    if input.pads[0].has(ArcadePad::START) {
        v &= !0x08;
    }
    if input.pads[1].has(ArcadePad::START) {
        v &= !0x10;
    }
    v
}

/// Encodes standard Konami 8-way player port (active-low: L=0, R=1, U=2, D=3, B1=4, B2=5, B3=6).
#[inline]
fn konami_player_port(pad: ArcadePad, axes: [i16; 4], swap_b12: bool) -> u8 {
    let mut v = 0xFFu8;
    let left = pad.has(ArcadePad::LEFT) || axes[0] < -10_000;
    let right = pad.has(ArcadePad::RIGHT) || axes[0] > 10_000;
    let up = pad.has(ArcadePad::UP) || axes[1] > 10_000;
    let down = pad.has(ArcadePad::DOWN) || axes[1] < -10_000;
    if left {
        v &= !0x01;
    }
    if right {
        v &= !0x02;
    }
    if up {
        v &= !0x04;
    }
    if down {
        v &= !0x08;
    }
    let b1 = pad.has(ArcadePad::BTN1);
    let b2 = pad.has(ArcadePad::BTN2);
    let b3 = pad.has(ArcadePad::BTN3);
    if swap_b12 {
        if b2 {
            v &= !0x10;
        }
        if b1 {
            v &= !0x20;
        }
    } else {
        if b1 {
            v &= !0x10;
        }
        if b2 {
            v &= !0x20;
        }
    }
    if b3 {
        v &= !0x40;
    }
    v
}

/// Decodes 2bpp Konami 8x8 tiles (16 bytes/tile, 2 half-columns). MAME `planeoffset {4, 0}`: the
/// pen's high bit is byte bit 3 - x, its low bit byte bit 7 - x.
fn decode_konami_2bpp_8x8(rom: &[u8]) -> Vec<u8> {
    let count = rom.len() / 16;
    let mut out = vec![0u8; count * 64];
    for t in 0..count {
        let base = t * 16;
        let dst = t * 64;
        for y in 0..8 {
            let b_left = rom[base + y];
            let b_right = rom[base + 8 + y];
            for x in 0..4 {
                let shift = 3 - x;
                let p0 = (b_left >> shift) & 1;
                let p1 = (b_left >> (4 + shift)) & 1;
                out[dst + y * 8 + x] = (p0 << 1) | p1;
                let q0 = (b_right >> shift) & 1;
                let q1 = (b_right >> (4 + shift)) & 1;
                out[dst + y * 8 + 4 + x] = (q0 << 1) | q1;
            }
        }
    }
    out
}

/// Decodes 2bpp Konami 16x16 sprites (64 bytes/sprite, 4x2 blocks of 4x8 pixels).
fn decode_konami_2bpp_16x16(rom: &[u8], swap_planes: bool) -> Vec<u8> {
    let count = rom.len() / 64;
    let mut out = vec![0u8; count * 256];
    for s in 0..count {
        let base = s * 64;
        let dst = s * 256;
        for y in 0..16 {
            let y_off = if y < 8 { y } else { 32 + (y - 8) };
            for blk in 0..4 {
                let b = rom[base + y_off + blk * 8];
                for x in 0..4 {
                    let shift = 3 - x;
                    let lo = (b >> shift) & 1;
                    let hi = (b >> (4 + shift)) & 1;
                    let px = if swap_planes { (hi << 1) | lo } else { (lo << 1) | hi };
                    out[dst + y * 16 + blk * 4 + x] = px;
                }
            }
        }
    }
    out
}

/// Decodes 4bpp Konami 8x8 tiles (2 halves of region, 16 bytes/tile per half).
fn decode_konami_4bpp_8x8(rom: &[u8]) -> Vec<u8> {
    let half = rom.len() / 2;
    let count = half / 16;
    let mut out = vec![0u8; count * 64];
    for t in 0..count {
        let base = t * 16;
        let dst = t * 64;
        for y in 0..8 {
            for col in 0..2 {
                let b_lo = rom[base + col * 8 + y];
                let b_hi = rom[half + base + col * 8 + y];
                for x in 0..4 {
                    let shift = 3 - x;
                    let p0 = (b_lo >> shift) & 1;
                    let p1 = (b_lo >> (4 + shift)) & 1;
                    let p2 = (b_hi >> shift) & 1;
                    let p3 = (b_hi >> (4 + shift)) & 1;
                    out[dst + y * 8 + col * 4 + x] = (p2 << 3) | (p3 << 2) | (p0 << 1) | p1;
                }
            }
        }
    }
    out
}

/// Decodes 4bpp Konami 16x16 sprites (2 halves of region, 64 bytes/sprite per half).
fn decode_konami_4bpp_16x16(rom: &[u8]) -> Vec<u8> {
    let half = rom.len() / 2;
    let count = half / 64;
    let mut out = vec![0u8; count * 256];
    for s in 0..count {
        let base = s * 64;
        let dst = s * 256;
        for y in 0..16 {
            let y_off = if y < 8 { y } else { 32 + (y - 8) };
            for blk in 0..4 {
                let b_lo = rom[base + y_off + blk * 8];
                let b_hi = rom[half + base + y_off + blk * 8];
                for x in 0..4 {
                    let shift = 3 - x;
                    let p0 = (b_lo >> shift) & 1;
                    let p1 = (b_lo >> (4 + shift)) & 1;
                    let p2 = (b_hi >> shift) & 1;
                    let p3 = (b_hi >> (4 + shift)) & 1;
                    out[dst + y * 16 + blk * 4 + x] = (p2 << 3) | (p3 << 2) | (p0 << 1) | p1;
                }
            }
        }
    }
    out
}

/// Decodes a Konami 3-bit R, 3-bit G, 2-bit B resistor-network palette PROM using exact MAME
/// `compute_resistor_weights` values for `{1000, 470, 220}` ohm with `pull_down` (1000 or 470).
fn decode_konami_resistor_prom32(prom: &[u8], max_val: f64, pull_down: f64) -> [[u8; 4]; 32] {
    let calc_weights = |res: &[f64]| -> Vec<f64> {
        let mut g = Vec::with_capacity(res.len());
        let mut sum_g = 0.0f64;
        for &r in res {
            let gi = 1.0 / r;
            g.push(gi);
            sum_g += gi;
        }
        let g_pd = if pull_down > 0.0 { 1.0 / pull_down } else { 0.0 };
        let scale = max_val / (sum_g / (sum_g + g_pd));
        g.into_iter().map(|gi| scale * (gi / (sum_g + g_pd))).collect()
    };
    let w_rg = calc_weights(&[1000.0, 470.0, 220.0]);
    let w_b = calc_weights(&[470.0, 220.0]);
    let mut out = [[0, 0, 0, 0xFF]; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        let b = prom.get(i).copied().unwrap_or(0);
        let r = (f64::from(b & 1) * w_rg[0]
            + f64::from((b >> 1) & 1) * w_rg[1]
            + f64::from((b >> 2) & 1) * w_rg[2]
            + 0.5)
            .clamp(0.0, 255.0) as u8;
        let g = (f64::from((b >> 3) & 1) * w_rg[0]
            + f64::from((b >> 4) & 1) * w_rg[1]
            + f64::from((b >> 5) & 1) * w_rg[2]
            + 0.5)
            .clamp(0.0, 255.0) as u8;
        let bl = (f64::from((b >> 6) & 1) * w_b[0] + f64::from((b >> 7) & 1) * w_b[1] + 0.5)
            .clamp(0.0, 255.0) as u8;
        *slot = [r, g, bl, 0xFF];
    }
    out
}

/// Converts a raw Galaxian/Tutankham 8-bit `BBGGGRRR` palette RAM byte into RGBA8888 (`tutankhm_v.cpp`).
#[inline]
fn tutankhm_raw_to_rgba(raw: u8) -> [u8; 4] {
    // 1000, 470, 220 ohm with 470 ohm pulldown normalized to RGB_MAXIMUM=224 (tutankhm_v.cpp).
    const W_RG: [u16; 3] = [30, 64, 130];
    const W_B: [u16; 2] = [71, 153];
    let r = (u16::from(raw & 1) * W_RG[0]
        + u16::from((raw >> 1) & 1) * W_RG[1]
        + u16::from((raw >> 2) & 1) * W_RG[2])
        .min(255) as u8;
    let g = (u16::from((raw >> 3) & 1) * W_RG[0]
        + u16::from((raw >> 4) & 1) * W_RG[1]
        + u16::from((raw >> 5) & 1) * W_RG[2])
        .min(255) as u8;
    let b =
        (u16::from((raw >> 6) & 1) * W_B[0] + u16::from((raw >> 7) & 1) * W_B[1]).min(255) as u8;
    [r, g, b, 0xFF]
}

// ===========================================================================
// 1. TIME PILOT (`timeplt`, `psurge`, `bikkuric`, `chkun`)
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TimepltVariant {
    Standard,
    Psurge,
    Bikkuric,
    Chkun,
}

struct TimepltDriver {
    desc: &'static RomSetDesc,
    variant: TimepltVariant,
    main_rom: Vec<u8>,
    tiles: Vec<u8>,
    sprites: Vec<u8>,
    tile_count: usize,
    sprite_count: usize,
    tile_pal: [[u8; 4]; 128],
    sprite_pal: [[u8; 4]; 256],

    cpu: Z80Cpu,
    audio: TimepltAudio,
    colorram: [u8; 0x400],
    videoram: [u8; 0x400],
    workram: [u8; 0x800],
    extram: [u8; 0x800],
    spriteram0: [u8; 0x100],
    spriteram1: [u8; 0x100],

    nmi_enable: bool,
    flip_screen: bool,
    video_enable: bool,
    current_scanline: u8,
    dsw0: u8,
    dsw1: u8,
    cpu_speed_pct: u32,
    sample_frac: f64,
    fb: Framebuffer,
    mixer: AudioMixer,
}

struct TimepltBus<'a> {
    variant: TimepltVariant,
    main_rom: &'a [u8],
    colorram: &'a mut [u8; 0x400],
    videoram: &'a mut [u8; 0x400],
    workram: &'a mut [u8; 0x800],
    extram: &'a mut [u8; 0x800],
    spriteram0: &'a mut [u8; 0x100],
    spriteram1: &'a mut [u8; 0x100],
    audio: &'a mut TimepltAudio,
    nmi_enable: &'a mut bool,
    flip_screen: &'a mut bool,
    video_enable: &'a mut bool,
    scanline: u8,
    in0: u8,
    in1: u8,
    in2: u8,
    dsw0: u8,
    dsw1: u8,
}

impl Z80Bus for TimepltBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x5FFF => self.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x6004 if self.variant == TimepltVariant::Psurge => 0x80,
            0x6000..=0x67FF
                if matches!(self.variant, TimepltVariant::Bikkuric | TimepltVariant::Chkun) =>
            {
                self.extram[usize::from(address - 0x6000)]
            }
            0xA000..=0xA3FF => self.colorram[usize::from(address & 0x3FF)],
            0xA400..=0xA7FF => self.videoram[usize::from(address & 0x3FF)],
            0xA800..=0xAFFF => self.workram[usize::from(address - 0xA800)],
            0xB000..=0xBFFF => {
                if (address & 0x0400) == 0 {
                    self.spriteram0[usize::from(address & 0xFF)]
                } else {
                    self.spriteram1[usize::from(address & 0xFF)]
                }
            }
            0xC000..=0xCFFF => match address & 0x0300 {
                0x0000 => self.scanline,
                0x0200 => self.dsw1,
                0x0300 => match address & 0x0060 {
                    0x0000 => self.in0,
                    0x0020 => self.in1,
                    0x0040 => self.in2,
                    _ => self.dsw0,
                },
                _ => 0xFF,
            },
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x6000..=0x67FF
                if matches!(self.variant, TimepltVariant::Bikkuric | TimepltVariant::Chkun) =>
            {
                self.extram[usize::from(address - 0x6000)] = value;
            }
            0xA000..=0xA3FF => self.colorram[usize::from(address & 0x3FF)] = value,
            0xA400..=0xA7FF => self.videoram[usize::from(address & 0x3FF)] = value,
            0xA800..=0xAFFF => self.workram[usize::from(address - 0xA800)] = value,
            0xB000..=0xBFFF => {
                if (address & 0x0400) == 0 {
                    self.spriteram0[usize::from(address & 0xFF)] = value;
                } else {
                    self.spriteram1[usize::from(address & 0xFF)] = value;
                }
            }
            0xC000..=0xCFFF => match address & 0x0300 {
                0x0000 => self.audio.write_command(value),
                0x0200 => {} // watchdog reset
                0x0300 if (address & 0x00F0) == 0 => {
                    let bit = (value & 1) != 0;
                    let is_psurge = self.variant == TimepltVariant::Psurge;
                    match (address >> 1) & 7 {
                        0 if !is_psurge => *self.nmi_enable = bit,
                        1 => *self.flip_screen = !bit,
                        2 => self.audio.set_irq_trigger(bit),
                        3 => self.audio.set_mute(bit),
                        4 if !is_psurge => *self.video_enable = bit,
                        _ => {}
                    }
                }
                _ => {}
            },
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
        false
    }
}

impl TimepltDriver {
    fn render_scanline(&mut self, line: usize) {
        if !(16..240).contains(&line) {
            return;
        }
        let dst_y = line - 16;
        let row_off = dst_y * 256 * 4;
        let rgba = self.fb.rgba_mut();

        if !self.video_enable {
            for x in 0..256 {
                let p = row_off + x * 4;
                rgba[p..p + 4].copy_from_slice(&[0, 0, 0, 0xFF]);
            }
            return;
        }

        let bikkuric = matches!(self.variant, TimepltVariant::Bikkuric | TimepltVariant::Chkun);
        let eff_y = if self.flip_screen { 255 - line } else { line };
        let ty = eff_y >> 3;
        let py_base = eff_y & 7;

        // Pass 1: Background tiles (category 0) and track foreground mask (category 1)
        let mut fg_mask = [false; 256];
        for (screen_x, fg_slot) in fg_mask.iter_mut().enumerate() {
            let eff_x = if self.flip_screen { 255 - screen_x } else { screen_x };
            let tx = eff_x >> 3;
            let px_base = eff_x & 7;
            let tile_idx = ty * 32 + tx;
            let attr = self.colorram[tile_idx];
            let (code, color, flipx, flipy, cat) = if bikkuric {
                let c = usize::from(self.videoram[tile_idx]) + ((usize::from(attr) & 0x60) << 3);
                (c, usize::from(attr & 0x1F), false, false, (attr & 0x80) != 0)
            } else {
                let c = usize::from(self.videoram[tile_idx]) + 8 * usize::from(attr & 0x20);
                (
                    c,
                    usize::from(attr & 0x1F),
                    (attr & 0x40) != 0,
                    (attr & 0x80) != 0,
                    (attr & 0x10) != 0,
                )
            };
            *fg_slot = cat;
            let gx = if flipx { 7 - px_base } else { px_base };
            let gy = if flipy { 7 - py_base } else { py_base };
            let tile = code % self.tile_count.max(1);
            let pen = self.tiles[tile * 64 + gy * 8 + gx];
            let c = self.tile_pal[(color * 4 + usize::from(pen)) & 0x7F];
            let p = row_off + screen_x * 4;
            rgba[p..p + 4].copy_from_slice(&c);
        }

        // Pass 2: Sprites (drawn in reverse order 0x3E down to 0x10, step -2; screen-space coords)
        if self.sprite_count > 0 {
            let mut offs = 0x3Ei32;
            while offs >= 0x10 {
                let o = offs as usize;
                let sx = i32::from(self.spriteram0[o]);
                let sy = 241 - i32::from(self.spriteram1[o + 1]);
                let code = usize::from(self.spriteram0[o + 1]) % self.sprite_count;
                let attr = self.spriteram1[o];
                let color = usize::from(attr & 0x3F);
                let flipx = (attr & 0x40) == 0;
                let flipy = (attr & 0x80) != 0;

                // Match MAME sprite Y against `line`
                let dy = (line as i32) - sy;
                if (0..16).contains(&dy) {
                    let gy = if flipy { 15 - dy } else { dy } as usize;
                    for dx in 0..16 {
                        let px_screen = sx + dx;
                        if (0..256).contains(&px_screen) && !fg_mask[px_screen as usize] {
                            let gx = if flipx { 15 - dx } else { dx } as usize;
                            let pen = self.sprites[code * 256 + gy * 16 + gx];
                            if pen != 0 {
                                let c = self.sprite_pal[(color * 4 + usize::from(pen)) & 0xFF];
                                let p = row_off + (px_screen as usize) * 4;
                                rgba[p..p + 4].copy_from_slice(&c);
                            }
                        }
                    }
                }
                offs -= 2;
            }
        }
    }
}

fn create_timeplt(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let variant = match rom_set.desc.shortname {
        "psurge" => TimepltVariant::Psurge,
        "bikkuric" => TimepltVariant::Bikkuric,
        "chkun" => TimepltVariant::Chkun,
        _ => TimepltVariant::Standard,
    };
    let main_rom = load_region_padded(rom_set, "maincpu", 0x6000);
    let sound_rom = load_region_padded(rom_set, "timeplt_audio:tpsound", 0x3000);
    let tiles_raw = load_region_padded(rom_set, "tiles", 0x2000);
    let sprites_raw = load_region_padded(rom_set, "sprites", 0x2000);
    let proms = load_region_padded(rom_set, "proms", 0x240);

    // Exact Time Pilot 5-bit resistor-network palette (timeplt.cpp:208-245)
    let mut base_pal = [[0u8, 0, 0, 0xFF]; 32];
    for (i, slot) in base_pal.iter_mut().enumerate() {
        let p0 = proms[i];
        let p1 = proms[i + 32];
        let r = 0x19 * ((p1 >> 1) & 1)
            + 0x24 * ((p1 >> 2) & 1)
            + 0x35 * ((p1 >> 3) & 1)
            + 0x40 * ((p1 >> 4) & 1)
            + 0x4D * ((p1 >> 5) & 1);
        let g = 0x19 * ((p1 >> 6) & 1)
            + 0x24 * ((p1 >> 7) & 1)
            + 0x35 * (p0 & 1)
            + 0x40 * ((p0 >> 1) & 1)
            + 0x4D * ((p0 >> 2) & 1);
        let b = 0x19 * ((p0 >> 3) & 1)
            + 0x24 * ((p0 >> 4) & 1)
            + 0x35 * ((p0 >> 5) & 1)
            + 0x40 * ((p0 >> 6) & 1)
            + 0x4D * ((p0 >> 7) & 1);
        *slot = [r, g, b, 0xFF];
    }
    let mut sprite_pal = [[0u8, 0, 0, 0xFF]; 256];
    for (i, slot) in sprite_pal.iter_mut().enumerate() {
        let idx = usize::from(proms[64 + i] & 0x0F);
        *slot = base_pal[idx];
    }
    let mut tile_pal = [[0u8, 0, 0, 0xFF]; 128];
    for (i, slot) in tile_pal.iter_mut().enumerate() {
        let idx = usize::from(proms[64 + 256 + i] & 0x0F) + 0x10;
        *slot = base_pal[idx];
    }

    let tiles = decode_konami_2bpp_8x8(&tiles_raw);
    let sprites = decode_konami_2bpp_16x16(
        &sprites_raw,
        matches!(variant, TimepltVariant::Chkun | TimepltVariant::Bikkuric),
    );
    let tile_count = tiles.len() / 64;
    let sprite_count = sprites.len() / 256;

    let mut drv = TimepltDriver {
        desc: rom_set.desc,
        variant,
        main_rom,
        tiles,
        sprites,
        tile_count,
        sprite_count,
        tile_pal,
        sprite_pal,
        cpu: crate::z80::power_on(),
        audio: TimepltAudio::new(sound_rom, TimepltAudio::DEFAULT_CLOCK_HZ, false),
        colorram: [0; 0x400],
        videoram: [0; 0x400],
        workram: [0; 0x800],
        extram: [0; 0x800],
        spriteram0: [0; 0x100],
        spriteram1: [0; 0x100],
        nmi_enable: false,
        flip_screen: false,
        video_enable: variant == TimepltVariant::Psurge,
        current_scanline: 0,
        dsw0: 0xFF,
        dsw1: 0x4B, // 3 lives, upright, 10k/50k, diff 4, demo sounds ON
        cpu_speed_pct: 100,
        sample_frac: 0.0,
        fb: Framebuffer::new(256, 224),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    drv.apply_config(config);
    drv.reset();
    Ok(Box::new(drv))
}

impl ArcadeDriver for TimepltDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Z80 @ 3.072 MHz + Z80/2x AY-3-8910 (timeplt_a) | 256x224".to_string()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_pct = config.cpu_speed_percent;
        match self.variant {
            TimepltVariant::Standard => {
                self.dsw0 = if config.free_play { 0x00 } else { 0xFF };
                let diff_bits = match config.difficulty {
                    Difficulty::Easiest => 0x70,
                    Difficulty::Easy => 0x60,
                    Difficulty::Normal | Difficulty::Default => 0x40,
                    Difficulty::Hard => 0x20,
                    Difficulty::Hardest => 0x00,
                };
                self.dsw1 = 0x0B | diff_bits; // 3 lives, upright, 10k/50k, demo sounds ON
            }
            TimepltVariant::Psurge => {
                self.dsw0 = 0xFF;
                self.dsw1 = 0x7F; // 1C1C, stop at junctions yes
            }
            TimepltVariant::Chkun => {
                self.dsw0 = 0x7F; // Freeze OFF
                self.dsw1 = 0xFE; // 1C1C
            }
            TimepltVariant::Bikkuric => {
                self.dsw0 = 0xFF;
                self.dsw1 = 0xFF; // 2C1C (MAME default)
            }
        }
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.audio.reset();
        self.colorram.fill(0);
        self.videoram.fill(0);
        self.workram.fill(0);
        self.extram.fill(0);
        self.spriteram0.fill(0);
        self.spriteram1.fill(0);
        self.nmi_enable = false;
        self.flip_screen = false;
        self.video_enable = self.variant == TimepltVariant::Psurge;
        self.current_scanline = 0;
        self.sample_frac = 0.0;
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let in0 = konami_system_port(input);
        let (in1, in2) = match self.variant {
            TimepltVariant::Chkun => {
                let mut p = 0xFFu8;
                if input.pads[0].has(ArcadePad::BTN4) {
                    p &= !0x01;
                }
                if input.pads[0].has(ArcadePad::BTN2) {
                    p &= !0x04;
                }
                if input.pads[0].has(ArcadePad::BTN3) {
                    p &= !0x08;
                }
                if input.pads[0].has(ArcadePad::BTN1) {
                    p &= !0x10;
                }
                if input.pads[0].has(ArcadePad::BTN5) {
                    p &= !0x20;
                }
                (p, 0xFF)
            }
            TimepltVariant::Bikkuric => {
                let mut p = 0xFFu8;
                if input.pads[0].has(ArcadePad::LEFT) {
                    p &= !0x01;
                }
                if input.pads[0].has(ArcadePad::UP) {
                    p &= !0x04;
                }
                if input.pads[0].has(ArcadePad::DOWN) {
                    p &= !0x08;
                }
                if input.pads[0].has(ArcadePad::BTN1) {
                    p &= !0x10;
                }
                if input.pads[0].has(ArcadePad::RIGHT) {
                    p &= !0x20;
                }
                (p, 0xFF)
            }
            _ => (
                konami_player_port(input.pads[0], input.axes[0], false),
                konami_player_port(input.pads[1], input.axes[1], false),
            ),
        };

        let sample_count = samples_for_frame(self.desc.screen.refresh_hz, &mut self.sample_frac);
        self.mixer.begin_frame(sample_count);

        // 3.072 MHz / 60 Hz = 51,200 T-states across 256 scanlines (200 T-states/line)
        let cycles_per_line = u64::from(scale_cycles(200, self.cpu_speed_pct));
        for line in 0..256usize {
            self.current_scanline = line as u8;
            let target = self.cpu.cycles().saturating_add(cycles_per_line);
            {
                let mut bus = TimepltBus {
                    variant: self.variant,
                    main_rom: &self.main_rom,
                    colorram: &mut self.colorram,
                    videoram: &mut self.videoram,
                    workram: &mut self.workram,
                    extram: &mut self.extram,
                    spriteram0: &mut self.spriteram0,
                    spriteram1: &mut self.spriteram1,
                    audio: &mut self.audio,
                    nmi_enable: &mut self.nmi_enable,
                    flip_screen: &mut self.flip_screen,
                    video_enable: &mut self.video_enable,
                    scanline: self.current_scanline,
                    in0,
                    in1,
                    in2,
                    dsw0: self.dsw0,
                    dsw1: self.dsw1,
                };
                self.cpu.run(&mut bus, target);
            }
            if render_video && (16..240).contains(&line) {
                self.render_scanline(line);
            }
            if line == 240 && (self.nmi_enable || self.variant == TimepltVariant::Psurge) {
                self.cpu.nmi();
            }
        }

        self.audio.step_samples(sample_count, &mut self.mixer, render_audio);
        let _ = self.mixer.finish_frame(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.workram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TPLT", 1, |io, _| {
            self.cpu.state(io);
            self.audio.state(io);
            self.colorram.state(io);
            self.videoram.state(io);
            self.workram.state(io);
            self.extram.state(io);
            self.spriteram0.state(io);
            self.spriteram1.state(io);
            self.nmi_enable.state(io);
            self.flip_screen.state(io);
            self.video_enable.state(io);
            self.current_scanline.state(io);
            self.dsw0.state(io);
            self.dsw1.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
        });
    }
}

// ===========================================================================
// 2. POOYAN (`pooyan`, `pooyans`, `pootan`)
// ===========================================================================

struct PooyanDriver {
    desc: &'static RomSetDesc,
    main_rom: Vec<u8>,
    tiles: Vec<u8>,
    sprites: Vec<u8>,
    tile_count: usize,
    sprite_count: usize,
    base_pal: [[u8; 4]; 32],
    tile_lut: [u8; 256],
    sprite_lut: [u8; 256],

    cpu: Z80Cpu,
    audio: TimepltAudio,
    colorram: [u8; 0x400],
    videoram: [u8; 0x400],
    workram: [u8; 0x800],
    spriteram0: [u8; 0x100],
    spriteram1: [u8; 0x100],

    nmi_enable: bool,
    flip_screen: bool,
    dsw0: u8,
    dsw1: u8,
    cpu_speed_pct: u32,
    sample_frac: f64,
    fb: Framebuffer,
    mixer: AudioMixer,
}

struct PooyanBus<'a> {
    main_rom: &'a [u8],
    colorram: &'a mut [u8; 0x400],
    videoram: &'a mut [u8; 0x400],
    workram: &'a mut [u8; 0x800],
    spriteram0: &'a mut [u8; 0x100],
    spriteram1: &'a mut [u8; 0x100],
    audio: &'a mut TimepltAudio,
    nmi_enable: &'a mut bool,
    flip_screen: &'a mut bool,
    in0: u8,
    in1: u8,
    in2: u8,
    dsw0: u8,
    dsw1: u8,
}

impl Z80Bus for PooyanBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0x83FF => self.colorram[usize::from(address & 0x3FF)],
            0x8400..=0x87FF => self.videoram[usize::from(address & 0x3FF)],
            0x8800..=0x8FFF => self.workram[usize::from(address - 0x8800)],
            0x9000..=0x9FFF => {
                if (address & 0x0400) == 0 {
                    self.spriteram0[usize::from(address & 0xFF)]
                } else {
                    self.spriteram1[usize::from(address & 0xFF)]
                }
            }
            0xA000..=0xFFFF => {
                if (address & 0x0180) == 0x0000 {
                    self.dsw1
                } else if (address & 0x0180) == 0x0080 {
                    match address & 0x0060 {
                        0x0000 => self.in0,
                        0x0020 => self.in1,
                        0x0040 => self.in2,
                        _ => self.dsw0,
                    }
                } else {
                    0xFF
                }
            }
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x8000..=0x83FF => self.colorram[usize::from(address & 0x3FF)] = value,
            0x8400..=0x87FF => self.videoram[usize::from(address & 0x3FF)] = value,
            0x8800..=0x8FFF => self.workram[usize::from(address - 0x8800)] = value,
            0x9000..=0x9FFF => {
                if (address & 0x0400) == 0 {
                    self.spriteram0[usize::from(address & 0xFF)] = value;
                } else {
                    self.spriteram1[usize::from(address & 0xFF)] = value;
                }
            }
            0xA000..=0xFFFF => match address & 0x0180 {
                0x0000 => {} // watchdog reset
                0x0100 => self.audio.write_command(value),
                0x0180 => {
                    let bit = (value & 1) != 0;
                    match address & 7 {
                        0 => *self.nmi_enable = bit,
                        1 => self.audio.set_irq_trigger(bit),
                        2 => self.audio.set_mute(bit),
                        7 => *self.flip_screen = !bit,
                        _ => {}
                    }
                }
                _ => {}
            },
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
        false
    }
}

impl PooyanDriver {
    fn render_frame(&mut self) {
        let rgba = self.fb.rgba_mut();
        // 32x32 4bpp tilemap, visible scanlines 16..240 (rows 2..30)
        for line in 16..240usize {
            let dst_y = line - 16;
            let eff_y = if self.flip_screen { 255 - line } else { line };
            let ty = eff_y >> 3;
            let py = eff_y & 7;
            let row_off = dst_y * 256 * 4;
            for sx in 0..256usize {
                let eff_x = if self.flip_screen { 255 - sx } else { sx };
                let tx = eff_x >> 3;
                let px = eff_x & 7;
                let idx = ty * 32 + tx;
                let attr = self.colorram[idx];
                let code = usize::from(self.videoram[idx]) % self.tile_count.max(1);
                let color = usize::from(attr & 0x0F);
                let flipx = (attr & 0x40) != 0;
                let flipy = (attr & 0x80) != 0;
                let gx = if flipx { 7 - px } else { px };
                let gy = if flipy { 7 - py } else { py };
                let pen = self.tiles[code * 64 + gy * 8 + gx];
                let pal_idx =
                    usize::from(self.tile_lut[color * 16 + usize::from(pen)] & 0x0F) | 0x10;
                let p = row_off + sx * 4;
                rgba[p..p + 4].copy_from_slice(&self.base_pal[pal_idx]);
            }
        }

        // Sprites: offs 0x10..0x40 step 2, transpen_mask on indirect color 0 (pooyan.cpp:223-240)
        if self.sprite_count > 0 {
            for offs in (0x10..0x40).step_by(2) {
                let sx = i32::from(self.spriteram0[offs]);
                let sy = 240 - i32::from(self.spriteram1[offs + 1]);
                let code = usize::from(self.spriteram0[offs + 1]) % self.sprite_count;
                let attr = self.spriteram1[offs];
                let color = usize::from(attr & 0x0F);
                let flipx = (attr & 0x40) == 0;
                let flipy = (attr & 0x80) != 0;

                for dy in 0..16i32 {
                    let y = sy + dy;
                    if !(16..240).contains(&y) {
                        continue;
                    }
                    let gy = if flipy { 15 - dy } else { dy } as usize;
                    let row_off = ((y - 16) as usize) * 256 * 4;
                    for dx in 0..16i32 {
                        let x = sx + dx;
                        if !(0..256).contains(&x) {
                            continue;
                        }
                        let gx = if flipx { 15 - dx } else { dx } as usize;
                        let pen = self.sprites[code * 256 + gy * 16 + gx];
                        let indirect = self.sprite_lut[color * 16 + usize::from(pen)] & 0x0F;
                        if indirect != 0 {
                            let p = row_off + (x as usize) * 4;
                            rgba[p..p + 4].copy_from_slice(&self.base_pal[usize::from(indirect)]);
                        }
                    }
                }
            }
        }
    }
}

fn create_pooyan(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = load_region_padded(rom_set, "maincpu", 0x8000);
    let sound_rom = load_region_padded(rom_set, "timeplt_audio:tpsound", 0x3000);
    let tiles_raw = load_region_padded(rom_set, "tiles", 0x2000);
    let sprites_raw = load_region_padded(rom_set, "sprites", 0x2000);
    let proms = load_region_padded(rom_set, "proms", 0x220);

    let base_pal = decode_konami_resistor_prom32(&proms[..0x20], 255.0, 1000.0);
    let mut tile_lut = [0u8; 256];
    tile_lut.copy_from_slice(&proms[0x20..0x120]);
    let mut sprite_lut = [0u8; 256];
    sprite_lut.copy_from_slice(&proms[0x120..0x220]);

    let tiles = decode_konami_4bpp_8x8(&tiles_raw);
    let sprites = decode_konami_4bpp_16x16(&sprites_raw);
    let tile_count = tiles.len() / 64;
    let sprite_count = sprites.len() / 256;

    let mut drv = PooyanDriver {
        desc: rom_set.desc,
        main_rom,
        tiles,
        sprites,
        tile_count,
        sprite_count,
        base_pal,
        tile_lut,
        sprite_lut,
        cpu: crate::z80::power_on(),
        audio: TimepltAudio::new(sound_rom, TimepltAudio::DEFAULT_CLOCK_HZ, false),
        colorram: [0; 0x400],
        videoram: [0; 0x400],
        workram: [0; 0x800],
        spriteram0: [0; 0x100],
        spriteram1: [0; 0x100],
        nmi_enable: false,
        flip_screen: false,
        dsw0: 0xFF,
        dsw1: 0x7B, // 3 lives, upright, 50K/80K, diff 1, demo sounds ON
        cpu_speed_pct: 100,
        sample_frac: 0.0,
        fb: Framebuffer::new(256, 224),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    drv.apply_config(config);
    drv.reset();
    Ok(Box::new(drv))
}

impl ArcadeDriver for PooyanDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Z80 @ 3.072 MHz + Z80/2x AY-3-8910 (timeplt_a) | 256x224".to_string()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_pct = config.cpu_speed_percent;
        self.dsw0 = if config.free_play { 0xF0 } else { 0xFF };
        let diff_bits = match config.difficulty {
            Difficulty::Easiest | Difficulty::Default => 0x70,
            Difficulty::Easy => 0x60,
            Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        self.dsw1 = 0x0B | diff_bits;
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.audio.reset();
        self.colorram.fill(0);
        self.videoram.fill(0);
        self.workram.fill(0);
        self.spriteram0.fill(0);
        self.spriteram1.fill(0);
        self.nmi_enable = false;
        self.flip_screen = false;
        self.sample_frac = 0.0;
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let in0 = konami_system_port(input);
        let pooyan_pad = |pad: ArcadePad, axes: [i16; 4]| -> u8 {
            let mut v = 0xFFu8;
            if pad.has(ArcadePad::UP) || axes[1] > 10_000 {
                v &= !0x04;
            }
            if pad.has(ArcadePad::DOWN) || axes[1] < -10_000 {
                v &= !0x08;
            }
            if pad.has(ArcadePad::BTN1) {
                v &= !0x10;
            }
            v
        };
        let in1 = pooyan_pad(input.pads[0], input.axes[0]);
        let in2 = pooyan_pad(input.pads[1], input.axes[1]);

        let sample_count = samples_for_frame(self.desc.screen.refresh_hz, &mut self.sample_frac);
        self.mixer.begin_frame(sample_count);

        // 3.072 MHz / 60.6061 Hz = 50,688 T-states per frame (192 T-states * 264 scanlines)
        let active_cycles = u64::from(scale_cycles(192 * 240, self.cpu_speed_pct));
        let vblank_cycles = u64::from(scale_cycles(192 * 24, self.cpu_speed_pct));
        {
            let target = self.cpu.cycles().saturating_add(active_cycles);
            let mut bus = PooyanBus {
                main_rom: &self.main_rom,
                colorram: &mut self.colorram,
                videoram: &mut self.videoram,
                workram: &mut self.workram,
                spriteram0: &mut self.spriteram0,
                spriteram1: &mut self.spriteram1,
                audio: &mut self.audio,
                nmi_enable: &mut self.nmi_enable,
                flip_screen: &mut self.flip_screen,
                in0,
                in1,
                in2,
                dsw0: self.dsw0,
                dsw1: self.dsw1,
            };
            self.cpu.run(&mut bus, target);
        }
        if render_video {
            self.render_frame();
        }
        if self.nmi_enable {
            self.cpu.nmi();
        }
        {
            let target = self.cpu.cycles().saturating_add(vblank_cycles);
            let mut bus = PooyanBus {
                main_rom: &self.main_rom,
                colorram: &mut self.colorram,
                videoram: &mut self.videoram,
                workram: &mut self.workram,
                spriteram0: &mut self.spriteram0,
                spriteram1: &mut self.spriteram1,
                audio: &mut self.audio,
                nmi_enable: &mut self.nmi_enable,
                flip_screen: &mut self.flip_screen,
                in0,
                in1,
                in2,
                dsw0: self.dsw0,
                dsw1: self.dsw1,
            };
            self.cpu.run(&mut bus, target);
        }

        self.audio.step_samples(sample_count, &mut self.mixer, render_audio);
        let _ = self.mixer.finish_frame(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.workram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"POOY", 1, |io, _| {
            self.cpu.state(io);
            self.audio.state(io);
            self.colorram.state(io);
            self.videoram.state(io);
            self.workram.state(io);
            self.spriteram0.state(io);
            self.spriteram1.state(io);
            self.nmi_enable.state(io);
            self.flip_screen.state(io);
            self.dsw0.state(io);
            self.dsw1.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
        });
    }
}

// ===========================================================================
// 3. TUTANKHAM (`tutankhm`, `tutankhms`, `tutankhmb`)
// ===========================================================================

const STAR_RNG_PERIOD: usize = (1 << 17) - 1;

fn build_tutankhm_stars() -> (Vec<u8>, [[u8; 4]; 64]) {
    let mut stars = vec![0u8; STAR_RNG_PERIOD];
    let mut shiftreg = 0u32;
    for slot in &mut stars {
        let enabled = (shiftreg & 0x1FE01) == 0x1FE00;
        let color = ((!shiftreg & 0x1F8) >> 3) as u8;
        *slot = color | if enabled { 0x80 } else { 0 };
        let newbit = ((shiftreg >> 12) ^ !shiftreg) & 1;
        shiftreg = (shiftreg >> 1) | (newbit << 16);
    }
    let minval = 224 * 130 / 150;
    let midval = 224 * 130 / 100;
    let maxval = 224 * 130 / 60;
    let starmap = [
        0u8,
        minval as u8,
        (minval + (255 - minval) * (midval - minval) / (maxval - minval)) as u8,
        255u8,
    ];
    let mut colors = [[0, 0, 0, 0xFF]; 64];
    for (i, slot) in colors.iter_mut().enumerate() {
        let r = starmap[((i >> 4) & 1) * 2 + ((i >> 5) & 1)];
        let g = starmap[((i >> 2) & 1) * 2 + ((i >> 3) & 1)];
        let b = starmap[(i & 1) * 2 + ((i >> 1) & 1)];
        *slot = [r, g, b, 0xFF];
    }
    (stars, colors)
}

struct TutankhmDriver {
    desc: &'static RomSetDesc,
    main_rom: Vec<u8>,
    stars: Vec<u8>,
    star_colors: [[u8; 4]; 64],

    cpu: Konami1Cpu,
    audio: TimepltAudio,
    videoram: Vec<u8>, // 0x8000 bytes
    workram: [u8; 0x800],
    pal_raw: [u8; 16],
    pal_rgba: [[u8; 4]; 16],
    scroll: u8,
    bank: u8,
    irq_enable: bool,
    irq_toggle: bool,
    flip_x: bool,
    flip_y: bool,
    stars_enabled: bool,
    stars_blink: u8,
    stars_blink_frames: u8,
    dsw1: u8,
    dsw2: u8,
    cpu_speed_pct: u32,
    sample_frac: f64,
    fb: Framebuffer,
    mixer: AudioMixer,
}

struct TutankhmBus<'a> {
    main_rom: &'a [u8],
    videoram: &'a mut [u8],
    workram: &'a mut [u8; 0x800],
    pal_raw: &'a mut [u8; 16],
    pal_rgba: &'a mut [[u8; 4]; 16],
    scroll: &'a mut u8,
    bank: &'a mut u8,
    irq_enable: &'a mut bool,
    cpu_irq_clear: &'a mut bool,
    flip_x: &'a mut bool,
    flip_y: &'a mut bool,
    stars_enabled: &'a mut bool,
    audio: &'a mut TimepltAudio,
    in0: u8,
    in1: u8,
    in2: u8,
    dsw1: u8,
    dsw2: u8,
}

impl M6809Bus for TutankhmBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.videoram[usize::from(addr)],
            0x8000..=0x80FF => self.pal_raw[usize::from(addr & 0x0F)],
            0x8100..=0x810F => *self.scroll,
            0x8120..=0x812F => 0xFF, // watchdog
            0x8160..=0x816F => self.dsw2,
            0x8180..=0x818F => self.in0,
            0x81A0..=0x81AF => self.in1,
            0x81C0..=0x81CF => self.in2,
            0x81E0..=0x81EF => self.dsw1,
            0x8200..=0x82FF => 0xFF,
            0x8800..=0x8FFF => self.workram[usize::from(addr - 0x8800)],
            0x9000..=0x9FFF => {
                let off =
                    0x10000 + usize::from(*self.bank & 0x0F) * 0x1000 + usize::from(addr & 0x0FFF);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xA000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x7FFF => self.videoram[usize::from(addr)] = val,
            0x8000..=0x80FF => {
                let idx = usize::from(addr & 0x0F);
                self.pal_raw[idx] = val;
                self.pal_rgba[idx] = tutankhm_raw_to_rgba(val);
            }
            0x8100..=0x810F => *self.scroll = val,
            0x8200..=0x82FF => {
                let bit = (val & 1) != 0;
                match addr & 7 {
                    0 => {
                        *self.irq_enable = bit;
                        if !bit {
                            *self.cpu_irq_clear = true;
                        }
                    }
                    4 => *self.stars_enabled = bit,
                    5 => self.audio.set_mute(bit),
                    6 => *self.flip_x = bit,
                    7 => *self.flip_y = bit,
                    _ => {}
                }
            }
            0x8300..=0x83FF => *self.bank = val & 0x0F,
            0x8600..=0x86FF => {
                self.audio.set_irq_trigger(false);
                self.audio.set_irq_trigger(true);
            }
            0x8700..=0x87FF => self.audio.write_command(val),
            0x8800..=0x8FFF => self.workram[usize::from(addr - 0x8800)] = val,
            _ => {}
        }
    }
}

impl TutankhmDriver {
    fn render_frame(&mut self) {
        let rgba = self.fb.rgba_mut();
        let xorx = if self.flip_x { 255usize } else { 0 };
        let xory = if self.flip_y { 255usize } else { 0 };
        let flipxor = if self.flip_x { 0xC0usize } else { 0 };
        let blink = self.stars_blink & 3;

        for y in 16..240usize {
            let row_off = (y - 16) * 256 * 4;
            let mut star_offs = (y * 512) % STAR_RNG_PERIOD;
            for x in 0..256usize {
                let effx = x ^ xorx;
                let yscroll = if effx < 192 { usize::from(self.scroll) } else { 0 };
                let effy = ((y ^ xory) + yscroll) & 0xFF;
                let vbyte = self.videoram[effy * 128 + (effx >> 1)];
                let pen = usize::from((vbyte >> (4 * (effx & 1))) & 0x0F);

                let mut color = self.pal_rgba[pen];
                if self.stars_enabled {
                    let h8q = ((!x) >> 3) & 1;
                    let enab = match blink {
                        0 => true,
                        1 => (y & 1) != 0,
                        2 => (y & 2) != 0,
                        _ => h8q != 0,
                    };
                    let enable_star =
                        (((y ^ h8q) & 1) != 0) && enab && (((x & 0xC0) ^ flipxor) != 0xC0);
                    let s0 = self.stars[star_offs];
                    star_offs = (star_offs + 1) % STAR_RNG_PERIOD;
                    let s1 = self.stars[star_offs];
                    star_offs = (star_offs + 1) % STAR_RNG_PERIOD;
                    if pen == 0 && enable_star {
                        if (s0 & 0x80) != 0 {
                            color = self.star_colors[usize::from(s0 & 0x3F)];
                        } else if (s1 & 0x80) != 0 {
                            color = self.star_colors[usize::from(s1 & 0x3F)];
                        }
                    }
                }
                let p = row_off + x * 4;
                rgba[p..p + 4].copy_from_slice(&color);
            }
        }
    }
}

fn create_tutankhm(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = load_region_padded(rom_set, "maincpu", 0x20000);
    let sound_rom = load_region_padded(rom_set, "timeplt_audio:tpsound", 0x3000);
    let (stars, star_colors) = build_tutankhm_stars();

    let mut drv = TutankhmDriver {
        desc: rom_set.desc,
        main_rom,
        stars,
        star_colors,
        cpu: Konami1Cpu::new(false, 0),
        audio: TimepltAudio::new(sound_rom, TimepltAudio::DEFAULT_CLOCK_HZ, false),
        videoram: vec![0; 0x8000],
        workram: [0; 0x800],
        pal_raw: [0; 16],
        pal_rgba: [[0, 0, 0, 0xFF]; 16],
        scroll: 0,
        bank: 0,
        irq_enable: false,
        irq_toggle: false,
        flip_x: false,
        flip_y: false,
        stars_enabled: false,
        stars_blink: 0,
        stars_blink_frames: 0,
        dsw1: 0xFF,
        dsw2: 0x6B, // 3 lives, upright, 30k, normal, 1 bomb/life, demo sounds ON
        cpu_speed_pct: 100,
        sample_frac: 0.0,
        fb: Framebuffer::new(256, 224),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    drv.apply_config(config);
    drv.reset();
    Ok(Box::new(drv))
}

impl ArcadeDriver for TutankhmDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "MC6809E @ 1.536 MHz + Z80/2x AY-3-8910 (timeplt_a) | 256x224 4bpp".to_string()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_pct = config.cpu_speed_percent;
        self.dsw1 = if config.free_play { 0xF0 } else { 0xFF };
        let diff = match config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x30,
            Difficulty::Normal | Difficulty::Default => 0x20,
            Difficulty::Hard => 0x10,
            Difficulty::Hardest => 0x00,
        };
        self.dsw2 = 0x4B | diff;
    }

    fn reset(&mut self) {
        self.videoram.fill(0);
        self.workram.fill(0);
        self.pal_raw.fill(0);
        self.pal_rgba = [[0, 0, 0, 0xFF]; 16];
        self.scroll = 0;
        self.bank = 0;
        self.irq_enable = false;
        self.irq_toggle = false;
        self.flip_x = false;
        self.flip_y = false;
        self.stars_enabled = false;
        self.stars_blink = 0;
        self.stars_blink_frames = 0;
        self.sample_frac = 0.0;
        self.audio.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();

        let mut clear = false;
        let mut bus = TutankhmBus {
            main_rom: &self.main_rom,
            videoram: &mut self.videoram,
            workram: &mut self.workram,
            pal_raw: &mut self.pal_raw,
            pal_rgba: &mut self.pal_rgba,
            scroll: &mut self.scroll,
            bank: &mut self.bank,
            irq_enable: &mut self.irq_enable,
            cpu_irq_clear: &mut clear,
            flip_x: &mut self.flip_x,
            flip_y: &mut self.flip_y,
            stars_enabled: &mut self.stars_enabled,
            audio: &mut self.audio,
            in0: 0xFF,
            in1: 0xFF,
            in2: 0xFF,
            dsw1: self.dsw1,
            dsw2: self.dsw2,
        };
        self.cpu.set_irq(false);
        self.cpu.reset(&mut bus);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let in0 = konami_system_port(input);
        let tut_pad = |pad: ArcadePad, axes: [i16; 4]| -> u8 {
            let mut v = 0xFFu8;
            if pad.has(ArcadePad::LEFT) || axes[0] < -10_000 {
                v &= !0x01;
            }
            if pad.has(ArcadePad::RIGHT) || axes[0] > 10_000 {
                v &= !0x02;
            }
            if pad.has(ArcadePad::UP) || axes[1] > 10_000 {
                v &= !0x04;
            }
            if pad.has(ArcadePad::DOWN) || axes[1] < -10_000 {
                v &= !0x08;
            }
            // Shoot Left = BTN1 or Right Stick Left; Shoot Right = BTN2 or Right Stick Right; Flash Bomb = BTN3/BTN4
            if pad.has(ArcadePad::BTN1) || axes[2] < -10_000 {
                v &= !0x10;
            }
            if pad.has(ArcadePad::BTN2) || axes[2] > 10_000 {
                v &= !0x20;
            }
            if pad.has(ArcadePad::BTN3) || pad.has(ArcadePad::BTN4) {
                v &= !0x40;
            }
            v
        };
        let in1 = tut_pad(input.pads[0], input.axes[0]);
        let in2 = tut_pad(input.pads[1], input.axes[1]);

        let sample_count = samples_for_frame(self.desc.screen.refresh_hz, &mut self.sample_frac);
        self.mixer.begin_frame(sample_count);

        // 1.536 MHz / 60.6061 Hz = 25,344 E-cycles/frame
        let frame_cycles = scale_cycles(25_344, self.cpu_speed_pct);
        let mut clear_irq = false;
        {
            let mut bus = TutankhmBus {
                main_rom: &self.main_rom,
                videoram: &mut self.videoram,
                workram: &mut self.workram,
                pal_raw: &mut self.pal_raw,
                pal_rgba: &mut self.pal_rgba,
                scroll: &mut self.scroll,
                bank: &mut self.bank,
                irq_enable: &mut self.irq_enable,
                cpu_irq_clear: &mut clear_irq,
                flip_x: &mut self.flip_x,
                flip_y: &mut self.flip_y,
                stars_enabled: &mut self.stars_enabled,
                audio: &mut self.audio,
                in0,
                in1,
                in2,
                dsw1: self.dsw1,
                dsw2: self.dsw2,
            };
            let mut done = 0u32;
            while done < frame_cycles {
                done = done.saturating_add(self.cpu.step(&mut bus));
                if *bus.cpu_irq_clear {
                    self.cpu.set_irq(false);
                    *bus.cpu_irq_clear = false;
                }
            }
        }
        self.irq_toggle = !self.irq_toggle;
        if self.irq_toggle && self.irq_enable {
            self.cpu.set_irq(true);
        }

        // 555 blink timer (~1.2 Hz -> advance every ~48 frames)
        self.stars_blink_frames = self.stars_blink_frames.wrapping_add(1);
        if self.stars_blink_frames >= 48 {
            self.stars_blink_frames = 0;
            self.stars_blink = self.stars_blink.wrapping_add(1);
        }

        if render_video {
            self.render_frame();
        }
        self.audio.step_samples(sample_count, &mut self.mixer, render_audio);
        let _ = self.mixer.finish_frame(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.workram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TUTA", 1, |io, _| {
            self.cpu.state(io);
            self.audio.state(io);
            self.videoram.state(io);
            self.workram.state(io);
            self.pal_raw.state(io);
            if io.loading() {
                for i in 0..16 {
                    self.pal_rgba[i] = tutankhm_raw_to_rgba(self.pal_raw[i]);
                }
            }
            self.scroll.state(io);
            self.bank.state(io);
            self.irq_enable.state(io);
            self.irq_toggle.state(io);
            self.flip_x.state(io);
            self.flip_y.state(io);
            self.stars_enabled.state(io);
            self.stars_blink.state(io);
            self.stars_blink_frames.state(io);
            self.dsw1.state(io);
            self.dsw2.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
        });
    }
}

// ===========================================================================
// 4. JUNO FIRST (`junofrst`, `junofrstg`)
// ===========================================================================

struct JunofrstDriver {
    desc: &'static RomSetDesc,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    blit_rom: Vec<u8>,

    main_cpu: Konami1Cpu,
    audio_cpu: Z80Cpu,
    mcu: Mcs48Cpu,
    ay: Ym2149,
    ay_addr: u8,
    filters: [RcFilter3R; 3],
    ay_dc: DcBlocker,
    dac_dc: DcBlocker,

    videoram: Vec<u8>, // 0x8000 bytes
    workram: [u8; 0xF00],
    audio_ram: [u8; 0x400],
    pal_raw: [u8; 16],
    pal_rgba: [[u8; 4]; 16],
    bank: u8,
    blitter: [u8; 4],
    irq_enable: bool,
    irq_toggle: bool,
    flip_x: bool,
    flip_y: bool,

    sound_latch: u8,
    sound_latch2: u8,
    last_sh_irq: u8,
    audio_irq_pending: bool,
    mcu_int: bool,
    mcu_status: u8,
    dac_val: u8,

    audio_z80_acc: u64,
    audio_ay_acc: u64,
    mcu_acc: u64,
    sample_buf: Vec<i16>,

    dsw1: u8,
    dsw2: u8,
    cpu_speed_pct: u32,
    sample_frac: f64,
    fb: Framebuffer,
    mixer: AudioMixer,
}

struct JunoMainBus<'a> {
    main_rom: &'a [u8],
    blit_rom: &'a [u8],
    videoram: &'a mut [u8],
    workram: &'a mut [u8; 0xF00],
    pal_raw: &'a mut [u8; 16],
    pal_rgba: &'a mut [[u8; 4]; 16],
    bank: &'a mut u8,
    blitter: &'a mut [u8; 4],
    irq_enable: &'a mut bool,
    cpu_irq_clear: &'a mut bool,
    flip_x: &'a mut bool,
    flip_y: &'a mut bool,
    sound_latch: &'a mut u8,
    last_sh_irq: &'a mut u8,
    audio_irq_pending: &'a mut bool,
    in0: u8,
    in1: u8,
    in2: u8,
    dsw1: u8,
    dsw2: u8,
}

impl JunoMainBus<'_> {
    fn run_blitter(&mut self) {
        let mut src = ((usize::from(self.blitter[2]) << 8) | usize::from(self.blitter[3])) & 0xFFFC;
        let mut dest = (usize::from(self.blitter[0]) << 8) | usize::from(self.blitter[1]);
        let copy = (self.blitter[3] & 1) != 0;

        for _ in 0..16 {
            for _ in 0..16 {
                let b = self.blit_rom.get(src >> 1).copied().unwrap_or(0);
                let mut pix = if (src & 1) != 0 { b & 0x0F } else { b >> 4 };
                src = src.wrapping_add(1);
                if pix != 0 {
                    if !copy {
                        pix = 0;
                    }
                    let idx = (dest >> 1) & 0x7FFF;
                    if (dest & 1) != 0 {
                        self.videoram[idx] = (self.videoram[idx] & 0x0F) | (pix << 4);
                    } else {
                        self.videoram[idx] = (self.videoram[idx] & 0xF0) | pix;
                    }
                }
                dest = dest.wrapping_add(1);
            }
            dest = dest.wrapping_add(240);
        }
    }
}

impl M6809Bus for JunoMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.videoram[usize::from(addr)],
            0x8000..=0x800F => self.pal_raw[usize::from(addr & 0x0F)],
            0x8010 => self.dsw2,
            0x801C => 0xFF, // watchdog
            0x8020 => self.in0,
            0x8024 => self.in1,
            0x8028 => self.in2,
            0x802C => self.dsw1,
            0x8100..=0x8FFF => self.workram[usize::from(addr - 0x8100)],
            0x9000..=0x9FFF => {
                let off =
                    0x10000 + usize::from(*self.bank & 0x0F) * 0x1000 + usize::from(addr & 0x0FFF);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xA000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x7FFF => self.videoram[usize::from(addr)] = val,
            0x8000..=0x800F => {
                let idx = usize::from(addr & 0x0F);
                self.pal_raw[idx] = val;
                self.pal_rgba[idx] = tutankhm_raw_to_rgba(val);
            }
            0x8030..=0x8037 => {
                let bit = (val & 1) != 0;
                match addr & 7 {
                    0 => {
                        *self.irq_enable = bit;
                        if !bit {
                            *self.cpu_irq_clear = true;
                        }
                    }
                    4 => *self.flip_x = bit,
                    5 => *self.flip_y = bit,
                    _ => {}
                }
            }
            0x8040 => {
                if *self.last_sh_irq == 0 && val == 1 {
                    *self.audio_irq_pending = true;
                }
                *self.last_sh_irq = val;
            }
            0x8050 => *self.sound_latch = val,
            0x8060 => *self.bank = val & 0x0F,
            0x8070..=0x8073 => {
                let idx = usize::from(addr - 0x8070);
                self.blitter[idx] = val;
                if idx == 3 {
                    self.run_blitter();
                }
            }
            0x8100..=0x8FFF => self.workram[usize::from(addr - 0x8100)] = val,
            _ => {}
        }
    }
}

struct JunoAudioBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x400],
    ay: &'a mut Ym2149,
    ay_addr: &'a mut u8,
    filters: &'a mut [RcFilter3R; 3],
    sound_latch: u8,
    sound_latch2: &'a mut u8,
    audio_irq_pending: &'a mut bool,
    mcu_int: &'a mut bool,
    mcu_status: u8,
}

impl Z80Bus for JunoAudioBus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0x0000..=0x0FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x2000..=0x23FF => self.ram[usize::from(address & 0x3FF)],
            0x3000 => self.sound_latch,
            0x4001 => {
                let timer = ((at / 512) & 0x0F) as u8;
                self.ay.set_port_a((timer << 4) | (self.mcu_status & 0x07));
                self.ay.read(*self.ay_addr)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x2000..=0x23FF => self.ram[usize::from(address & 0x3FF)] = value,
            0x4000 => *self.ay_addr = value & 0x0F,
            0x4002 => {
                self.ay.write(*self.ay_addr, value);
                if *self.ay_addr == 15 {
                    let mut d = value;
                    for f in self.filters.iter_mut() {
                        // junofrst: bit 0 = 0.047uF, bit 1 = 0.22uF (swap bit order vs timeplt)
                        let swapped = ((d & 1) << 1) | ((d >> 1) & 1);
                        f.set_konami_caps(swapped);
                        d >>= 2;
                    }
                }
            }
            0x5000 => *self.sound_latch2 = value,
            0x6000 => *self.mcu_int = true,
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
        *self.audio_irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.audio_irq_pending = false;
        0xFF
    }
}

struct JunoMcuBus<'a> {
    rom: &'a [u8],
    sound_latch2: u8,
    mcu_int: &'a mut bool,
    mcu_status: &'a mut u8,
    dac_val: &'a mut u8,
}

impl Mcs48Bus for JunoMcuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.rom.get(usize::from(address & 0x0FFF)).copied().unwrap_or(0xFF)
    }

    fn read_external(&mut self, _address: u8, _at: u64) -> u8 {
        self.sound_latch2
    }

    fn bus_input(&mut self, _at: u64) -> u8 {
        self.sound_latch2
    }

    fn output(&mut self, port: u8, value: u8, _at: u64) {
        if port == 1 {
            *self.dac_val = value;
        } else if port == 2 {
            if (value & 0x80) == 0 {
                *self.mcu_int = false;
            }
            *self.mcu_status = (value >> 4) & 0x07;
        }
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.mcu_int
    }
}

impl JunofrstDriver {
    fn render_frame(&mut self) {
        let rgba = self.fb.rgba_mut();
        let xorx = if self.flip_x { 255usize } else { 0 };
        let xory = if self.flip_y { 255usize } else { 0 };
        for y in 16..240usize {
            let row_off = (y - 16) * 256 * 4;
            let effy = y ^ xory;
            for x in 0..256usize {
                let effx = x ^ xorx;
                let vbyte = self.videoram[effy * 128 + (effx >> 1)];
                let pen = usize::from((vbyte >> (4 * (effx & 1))) & 0x0F);
                let p = row_off + x * 4;
                rgba[p..p + 4].copy_from_slice(&self.pal_rgba[pen]);
            }
        }
    }

    fn step_audio(&mut self, sample_count: usize, render_audio: bool) {
        self.sample_buf.clear();
        let sr = u64::from(DEFAULT_SAMPLE_RATE);
        let z80_clk = 1_789_772u64;
        let mcu_clk = 533_333u64; // 8 MHz / 15

        for _ in 0..sample_count {
            self.audio_z80_acc += z80_clk;
            let z_step = self.audio_z80_acc / sr;
            self.audio_z80_acc %= sr;
            if z_step > 0 {
                let target = self.audio_cpu.cycles().saturating_add(z_step);
                let mut bus = JunoAudioBus {
                    rom: &self.audio_rom,
                    ram: &mut self.audio_ram,
                    ay: &mut self.ay,
                    ay_addr: &mut self.ay_addr,
                    filters: &mut self.filters,
                    sound_latch: self.sound_latch,
                    sound_latch2: &mut self.sound_latch2,
                    audio_irq_pending: &mut self.audio_irq_pending,
                    mcu_int: &mut self.mcu_int,
                    mcu_status: self.mcu_status,
                };
                self.audio_cpu.run(&mut bus, target);
            }

            self.mcu_acc += mcu_clk;
            let m_step = self.mcu_acc / sr;
            self.mcu_acc %= sr;
            if m_step > 0 {
                let target = self.mcu.cycles().saturating_add(m_step);
                let mut bus = JunoMcuBus {
                    rom: &self.mcu_rom,
                    sound_latch2: self.sound_latch2,
                    mcu_int: &mut self.mcu_int,
                    mcu_status: &mut self.mcu_status,
                    dac_val: &mut self.dac_val,
                };
                self.mcu.run(&mut bus, target);
            }

            self.audio_ay_acc += z80_clk;
            let ay_step = (self.audio_ay_acc / sr) as u32;
            self.audio_ay_acc %= sr;
            if ay_step > 0 {
                self.ay.clock_many(ay_step);
            }

            if render_audio {
                let mut ay_sum = 0.0f32;
                for ch in 0..3 {
                    ay_sum += self.filters[ch].step(ay8910_channel_f32(&self.ay, ch));
                }
                let ay_ac = self.ay_dc.step(ay_sum) * 0.30 * SSG as f32;
                let dac_ac =
                    self.dac_dc.step((f32::from(self.dac_val) - 128.0) * route(0.25, DAC) as f32);
                let mixed = (ay_ac + dac_ac).clamp(-32767.0, 32767.0) as i16;
                self.sample_buf.push(mixed);
            }
        }
        if render_audio {
            self.mixer.mix_mono(&self.sample_buf, 256);
        }
    }
}

fn create_junofrst(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = load_region_padded(rom_set, "maincpu", 0x20000);
    let audio_rom = load_region_padded(rom_set, "audiocpu", 0x1000);
    let mcu_rom = load_region_padded(rom_set, "mcu", 0x1000);
    let blit_rom = load_region_padded(rom_set, "blitrom", 0x6000);

    let mut drv = JunofrstDriver {
        desc: rom_set.desc,
        main_rom,
        audio_rom,
        mcu_rom,
        blit_rom,
        main_cpu: Konami1Cpu::new(true, 0x0000),
        audio_cpu: crate::z80::power_on(),
        mcu: Mcs48Cpu::new(Mcs48Model::I8049),
        ay: Ym2149::ay38910(),
        ay_addr: 0,
        filters: [RcFilter3R::new(), RcFilter3R::new(), RcFilter3R::new()],
        ay_dc: DcBlocker::new(),
        dac_dc: DcBlocker::new(),
        videoram: vec![0; 0x8000],
        workram: [0; 0xF00],
        audio_ram: [0; 0x400],
        pal_raw: [0; 16],
        pal_rgba: [[0, 0, 0, 0xFF]; 16],
        bank: 0,
        blitter: [0; 4],
        irq_enable: false,
        irq_toggle: false,
        flip_x: false,
        flip_y: false,
        sound_latch: 0,
        sound_latch2: 0,
        last_sh_irq: 0,
        audio_irq_pending: false,
        mcu_int: false,
        mcu_status: 0,
        dac_val: 0x80,
        audio_z80_acc: 0,
        audio_ay_acc: 0,
        mcu_acc: 0,
        sample_buf: Vec::with_capacity(1024),
        dsw1: 0xFF,
        dsw2: 0x7B,
        cpu_speed_pct: 100,
        sample_frac: 0.0,
        fb: Framebuffer::new(256, 224),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    drv.apply_config(config);
    drv.reset();
    Ok(Box::new(drv))
}

impl ArcadeDriver for JunofrstDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami-1 @ 1.536 MHz + Z80/AY-3-8910 + I8039/DAC | 256x224 4bpp".to_string()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_pct = config.cpu_speed_percent;
        self.dsw1 = if config.free_play { 0xF0 } else { 0xFF };
        let diff = match config.difficulty {
            Difficulty::Easiest | Difficulty::Default => 0x70,
            Difficulty::Easy => 0x60,
            Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        self.dsw2 = 0x0B | diff;
    }

    fn reset(&mut self) {
        self.audio_cpu.reset();
        self.mcu.reset();
        self.ay = Ym2149::ay38910();
        self.ay_addr = 0;
        for f in &mut self.filters {
            f.set_konami_caps(0);
            f.reset();
        }
        self.ay_dc.reset();
        self.dac_dc.reset();
        self.videoram.fill(0);
        self.workram.fill(0);
        self.audio_ram.fill(0);
        self.pal_raw.fill(0);
        self.pal_rgba = [[0, 0, 0, 0xFF]; 16];
        self.bank = 0;
        self.blitter = [0; 4];
        self.irq_enable = false;
        self.irq_toggle = false;
        self.flip_x = false;
        self.flip_y = false;
        self.sound_latch = 0;
        self.sound_latch2 = 0;
        self.last_sh_irq = 0;
        self.audio_irq_pending = false;
        self.mcu_int = false;
        self.mcu_status = 0;
        self.dac_val = 0x80;
        self.audio_z80_acc = 0;
        self.audio_ay_acc = 0;
        self.mcu_acc = 0;
        self.sample_frac = 0.0;
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();

        let mut clear = false;
        let mut bus = JunoMainBus {
            main_rom: &self.main_rom,
            blit_rom: &self.blit_rom,
            videoram: &mut self.videoram,
            workram: &mut self.workram,
            pal_raw: &mut self.pal_raw,
            pal_rgba: &mut self.pal_rgba,
            bank: &mut self.bank,
            blitter: &mut self.blitter,
            irq_enable: &mut self.irq_enable,
            cpu_irq_clear: &mut clear,
            flip_x: &mut self.flip_x,
            flip_y: &mut self.flip_y,
            sound_latch: &mut self.sound_latch,
            last_sh_irq: &mut self.last_sh_irq,
            audio_irq_pending: &mut self.audio_irq_pending,
            in0: 0xFF,
            in1: 0xFF,
            in2: 0xFF,
            dsw1: self.dsw1,
            dsw2: self.dsw2,
        };
        self.main_cpu.set_irq(false);
        self.main_cpu.reset(&mut bus);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let in0 = konami_system_port(input);
        let in1 = konami_player_port(input.pads[0], input.axes[0], true); // B213 order
        let in2 = konami_player_port(input.pads[1], input.axes[1], true);

        let sample_count = samples_for_frame(self.desc.screen.refresh_hz, &mut self.sample_frac);
        self.mixer.begin_frame(sample_count);

        let frame_cycles = scale_cycles(25_344, self.cpu_speed_pct);
        let mut clear_irq = false;
        {
            let mut bus = JunoMainBus {
                main_rom: &self.main_rom,
                blit_rom: &self.blit_rom,
                videoram: &mut self.videoram,
                workram: &mut self.workram,
                pal_raw: &mut self.pal_raw,
                pal_rgba: &mut self.pal_rgba,
                bank: &mut self.bank,
                blitter: &mut self.blitter,
                irq_enable: &mut self.irq_enable,
                cpu_irq_clear: &mut clear_irq,
                flip_x: &mut self.flip_x,
                flip_y: &mut self.flip_y,
                sound_latch: &mut self.sound_latch,
                last_sh_irq: &mut self.last_sh_irq,
                audio_irq_pending: &mut self.audio_irq_pending,
                in0,
                in1,
                in2,
                dsw1: self.dsw1,
                dsw2: self.dsw2,
            };
            let mut done = 0u32;
            while done < frame_cycles {
                done = done.saturating_add(self.main_cpu.step(&mut bus));
                if *bus.cpu_irq_clear {
                    self.main_cpu.set_irq(false);
                    *bus.cpu_irq_clear = false;
                }
            }
        }
        self.irq_toggle = !self.irq_toggle;
        if self.irq_toggle && self.irq_enable {
            self.main_cpu.set_irq(true);
        }

        if render_video {
            self.render_frame();
        }
        self.step_audio(sample_count, render_audio);
        let _ = self.mixer.finish_frame(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.workram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"JUNO", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.mcu.state(io);
            self.ay.state(io);
            self.ay_addr.state(io);
            for f in &mut self.filters {
                f.state(io);
            }
            self.ay_dc.state(io);
            self.dac_dc.state(io);
            self.videoram.state(io);
            self.workram.state(io);
            self.audio_ram.state(io);
            self.pal_raw.state(io);
            if io.loading() {
                for i in 0..16 {
                    self.pal_rgba[i] = tutankhm_raw_to_rgba(self.pal_raw[i]);
                }
            }
            self.bank.state(io);
            self.blitter.state(io);
            self.irq_enable.state(io);
            self.irq_toggle.state(io);
            self.flip_x.state(io);
            self.flip_y.state(io);
            self.sound_latch.state(io);
            self.sound_latch2.state(io);
            self.last_sh_irq.state(io);
            self.audio_irq_pending.state(io);
            self.mcu_int.state(io);
            self.mcu_status.state(io);
            self.dac_val.state(io);
            self.audio_z80_acc.state(io);
            self.audio_ay_acc.state(io);
            self.mcu_acc.state(io);
            self.dsw1.state(io);
            self.dsw2.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
        });
    }
}

// ===========================================================================
// 5. ROC'N ROPE (`rocnrope`, `rocnropek`, `ropeman`)
// ===========================================================================

struct RocnropeDriver {
    desc: &'static RomSetDesc,
    main_rom: Vec<u8>,
    tiles: Vec<u8>,
    sprites: Vec<u8>,
    tile_count: usize,
    sprite_count: usize,
    base_pal: [[u8; 4]; 32],
    sprite_lut: [u8; 256],
    tile_lut: [u8; 256],

    cpu: Konami1Cpu,
    audio: TimepltAudio,
    ram4000: [u8; 0x800], // 0x4000..=0x47FF (0x4000..=0x402F = spr1, 0x4400..=0x442F = spr0)
    colorram: [u8; 0x400],
    videoram: [u8; 0x400],
    workram: [u8; 0x1000],
    vectors: [u8; 12], // 0xFFF2..=0xFFFD
    irq_mask: bool,
    flip_screen: bool,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
    cpu_speed_pct: u32,
    sample_frac: f64,
    fb: Framebuffer,
    mixer: AudioMixer,
}

struct RocnropeBus<'a> {
    main_rom: &'a [u8],
    ram4000: &'a mut [u8; 0x800],
    colorram: &'a mut [u8; 0x400],
    videoram: &'a mut [u8; 0x400],
    workram: &'a mut [u8; 0x1000],
    vectors: &'a mut [u8; 12],
    audio: &'a mut TimepltAudio,
    irq_mask: &'a mut bool,
    cpu_irq_clear: &'a mut bool,
    flip_screen: &'a mut bool,
    in0: u8,
    in1: u8,
    in2: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

impl M6809Bus for RocnropeBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x3000 => self.dsw2,
            0x3080 => self.in0,
            0x3081 => self.in1,
            0x3082 => self.in2,
            0x3083 => self.dsw1,
            0x3100 => self.dsw3,
            0x4000..=0x47FF => self.ram4000[usize::from(addr - 0x4000)],
            0x4800..=0x4BFF => self.colorram[usize::from(addr & 0x3FF)],
            0x4C00..=0x4FFF => self.videoram[usize::from(addr & 0x3FF)],
            0x5000..=0x5FFF => self.workram[usize::from(addr - 0x5000)],
            0xFFF2..=0xFFFD => self.vectors[usize::from(addr - 0xFFF2)],
            0x6000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x4000..=0x47FF => self.ram4000[usize::from(addr - 0x4000)] = val,
            0x4800..=0x4BFF => self.colorram[usize::from(addr & 0x3FF)] = val,
            0x4C00..=0x4FFF => self.videoram[usize::from(addr & 0x3FF)] = val,
            0x5000..=0x5FFF => self.workram[usize::from(addr - 0x5000)] = val,
            0x8000 => {} // watchdog
            0x8080..=0x8087 => {
                let bit = (val & 1) != 0;
                match addr & 7 {
                    0 => *self.flip_screen = !bit,
                    1 => self.audio.set_irq_trigger(bit),
                    2 => self.audio.set_mute(bit),
                    7 => {
                        *self.irq_mask = bit;
                        if !bit {
                            *self.cpu_irq_clear = true;
                        }
                    }
                    _ => {}
                }
            }
            0x8100 => self.audio.write_command(val),
            0x8182..=0x818D => self.vectors[usize::from(addr - 0x8182)] = val,
            0xFFF2..=0xFFFD => self.vectors[usize::from(addr - 0xFFF2)] = val,
            _ => {}
        }
    }
}

impl RocnropeDriver {
    fn render_frame(&mut self) {
        let rgba = self.fb.rgba_mut();
        for line in 16..240usize {
            let dst_y = line - 16;
            let eff_y = if self.flip_screen { 255 - line } else { line };
            let ty = eff_y >> 3;
            let py = eff_y & 7;
            let row_off = dst_y * 256 * 4;
            for sx in 0..256usize {
                let eff_x = if self.flip_screen { 255 - sx } else { sx };
                let tx = eff_x >> 3;
                let px = eff_x & 7;
                let idx = ty * 32 + tx;
                let attr = self.colorram[idx];
                let code = (usize::from(self.videoram[idx]) + 2 * usize::from(attr & 0x80))
                    % self.tile_count.max(1);
                let color = usize::from(attr & 0x0F);
                let flipx = (attr & 0x40) != 0;
                let flipy = (attr & 0x20) != 0;
                let gx = if flipx { 7 - px } else { px };
                let gy = if flipy { 7 - py } else { py };
                let pen = self.tiles[code * 64 + gy * 8 + gx];
                let pal_idx = usize::from(self.tile_lut[color * 16 + usize::from(pen)] & 0x0F);
                let p = row_off + sx * 4;
                rgba[p..p + 4].copy_from_slice(&self.base_pal[pal_idx]);
            }
        }

        if self.sprite_count > 0 {
            let mut offs = 0x2Ei32;
            while offs >= 0 {
                let o = offs as usize;
                let spr1_a = self.ram4000[o];
                let spr1_b = self.ram4000[o + 1];
                let spr0_a = self.ram4000[0x400 + o];
                let spr0_b = self.ram4000[0x400 + o + 1];
                let sx = 240 - i32::from(spr0_a);
                let sy = i32::from(spr1_b);
                let code = usize::from(spr0_b) % self.sprite_count;
                let color = usize::from(spr1_a & 0x0F);
                let flipx = (spr1_a & 0x40) != 0;
                let flipy = (spr1_a & 0x80) == 0;

                for dy in 0..16i32 {
                    let y = sy + dy;
                    if !(16..240).contains(&y) {
                        continue;
                    }
                    let gy = if flipy { 15 - dy } else { dy } as usize;
                    let row_off = ((y - 16) as usize) * 256 * 4;
                    for dx in 0..16i32 {
                        let x = sx + dx;
                        if !(0..256).contains(&x) {
                            continue;
                        }
                        let gx = if flipx { 15 - dx } else { dx } as usize;
                        let pen = self.sprites[code * 256 + gy * 16 + gx];
                        let indirect = self.sprite_lut[color * 16 + usize::from(pen)] & 0x0F;
                        if indirect != 0 {
                            let p = row_off + (x as usize) * 4;
                            rgba[p..p + 4].copy_from_slice(&self.base_pal[usize::from(indirect)]);
                        }
                    }
                }
                offs -= 2;
            }
        }
    }
}

fn create_rocnrope(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut main_rom = load_region_padded(rom_set, "maincpu", 0x10000);
    if rom_set.desc.shortname != "rocnropek" && main_rom.len() > 0x703D {
        main_rom[0x703D] = 0x98 ^ 0x22; // rocnrope.cpp::init_rocnrope
    }
    let sound_rom = load_region_padded(rom_set, "timeplt_audio:tpsound", 0x3000);
    let tiles_raw = load_region_padded(rom_set, "tiles", 0x4000);
    let sprites_raw = load_region_padded(rom_set, "sprites", 0x8000);
    let proms = load_region_padded(rom_set, "proms", 0x220);

    let base_pal = decode_konami_resistor_prom32(&proms[..0x20], 255.0, 1000.0);
    let mut sprite_lut = [0u8; 256];
    sprite_lut.copy_from_slice(&proms[0x20..0x120]);
    let mut tile_lut = [0u8; 256];
    tile_lut.copy_from_slice(&proms[0x120..0x220]);

    let tiles = decode_konami_4bpp_8x8(&tiles_raw);
    let sprites = decode_konami_4bpp_16x16(&sprites_raw);
    let tile_count = tiles.len() / 64;
    let sprite_count = sprites.len() / 256;

    let mut drv = RocnropeDriver {
        desc: rom_set.desc,
        main_rom,
        tiles,
        sprites,
        tile_count,
        sprite_count,
        base_pal,
        sprite_lut,
        tile_lut,
        cpu: Konami1Cpu::new(true, 0x0000),
        audio: TimepltAudio::new(sound_rom, TimepltAudio::DEFAULT_CLOCK_HZ, false),
        ram4000: [0; 0x800],
        colorram: [0; 0x400],
        videoram: [0; 0x400],
        workram: [0; 0x1000],
        vectors: [0; 12],
        irq_mask: false,
        flip_screen: false,
        dsw1: 0xFF,
        dsw2: 0x5B,
        dsw3: 0x96,
        cpu_speed_pct: 100,
        sample_frac: 0.0,
        fb: Framebuffer::new(256, 224),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    drv.apply_config(config);
    drv.reset();
    Ok(Box::new(drv))
}

impl ArcadeDriver for RocnropeDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami-1 @ 1.536 MHz + Z80/2x AY-3-8910 (timeplt_a) | 256x224".to_string()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_pct = config.cpu_speed_percent;
        self.dsw1 = if config.free_play { 0xF0 } else { 0xFF };
        let diff = match config.difficulty {
            Difficulty::Easiest => 0x78,
            Difficulty::Easy => 0x68,
            Difficulty::Normal | Difficulty::Default => 0x58,
            Difficulty::Hard => 0x28,
            Difficulty::Hardest => 0x00,
        };
        self.dsw2 = 0x03 | diff;
    }

    fn reset(&mut self) {
        self.ram4000.fill(0);
        self.colorram.fill(0);
        self.videoram.fill(0);
        self.workram.fill(0);
        self.vectors.fill(0xFF);
        self.irq_mask = false;
        self.flip_screen = false;
        self.sample_frac = 0.0;
        self.audio.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();

        let mut clear = false;
        let mut bus = RocnropeBus {
            main_rom: &self.main_rom,
            ram4000: &mut self.ram4000,
            colorram: &mut self.colorram,
            videoram: &mut self.videoram,
            workram: &mut self.workram,
            vectors: &mut self.vectors,
            audio: &mut self.audio,
            irq_mask: &mut self.irq_mask,
            cpu_irq_clear: &mut clear,
            flip_screen: &mut self.flip_screen,
            in0: 0xFF,
            in1: 0xFF,
            in2: 0xFF,
            dsw1: self.dsw1,
            dsw2: self.dsw2,
            dsw3: self.dsw3,
        };
        self.cpu.set_irq(false);
        self.cpu.reset(&mut bus);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let in0 = konami_system_port(input);
        let in1 = konami_player_port(input.pads[0], input.axes[0], false);
        let in2 = konami_player_port(input.pads[1], input.axes[1], false);

        let sample_count = samples_for_frame(self.desc.screen.refresh_hz, &mut self.sample_frac);
        self.mixer.begin_frame(sample_count);

        let frame_cycles = scale_cycles(25_600, self.cpu_speed_pct);
        let mut clear_irq = false;
        {
            let mut bus = RocnropeBus {
                main_rom: &self.main_rom,
                ram4000: &mut self.ram4000,
                colorram: &mut self.colorram,
                videoram: &mut self.videoram,
                workram: &mut self.workram,
                vectors: &mut self.vectors,
                audio: &mut self.audio,
                irq_mask: &mut self.irq_mask,
                cpu_irq_clear: &mut clear_irq,
                flip_screen: &mut self.flip_screen,
                in0,
                in1,
                in2,
                dsw1: self.dsw1,
                dsw2: self.dsw2,
                dsw3: self.dsw3,
            };
            let mut done = 0u32;
            while done < frame_cycles {
                done = done.saturating_add(self.cpu.step(&mut bus));
                if *bus.cpu_irq_clear {
                    self.cpu.set_irq(false);
                    *bus.cpu_irq_clear = false;
                }
            }
        }
        if self.irq_mask {
            self.cpu.set_irq(true);
        }

        if render_video {
            self.render_frame();
        }
        self.audio.step_samples(sample_count, &mut self.mixer, render_audio);
        let _ = self.mixer.finish_frame(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.workram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ROCR", 1, |io, _| {
            self.cpu.state(io);
            self.audio.state(io);
            self.ram4000.state(io);
            self.colorram.state(io);
            self.videoram.state(io);
            self.workram.state(io);
            self.vectors.state(io);
            self.irq_mask.state(io);
            self.flip_screen.state(io);
            self.dsw1.state(io);
            self.dsw2.state(io);
            self.dsw3.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
        });
    }
}

// ===========================================================================
// 6. GYRUSS (`gyruss`, `gyrussce`, `gyrussb`, `venus`) - FLAGSHIP
// ===========================================================================

const GYRUSS_TIMER_TABLE: [u8; 10] = [0x00, 0x01, 0x02, 0x03, 0x04, 0x09, 0x0A, 0x0B, 0x0A, 0x0D];
const GYRUSS_AY_CLOCK_HZ: u64 = 1_789_772;
const GYRUSS_AY_NATIVE_HZ: f64 = (GYRUSS_AY_CLOCK_HZ as f64) / 8.0;

/// Decodes Gyruss 8x16 4bpp sprite half (`base_offset` = `0x0000` for bank 0, `0x0010` for bank 1).
fn decode_gyruss_sprites(rom: &[u8], base_offset: usize) -> Vec<u8> {
    let count = 256usize;
    let mut out = vec![0u8; count * 8 * 16];
    for s in 0..count {
        let base = base_offset + s * 64;
        let dst = s * 128;
        for y in 0..16 {
            let y_off = if y < 8 { y } else { 32 + (y - 8) };
            for col in 0..2 {
                let lo = rom.get(base + y_off + col * 8).copied().unwrap_or(0);
                let hi = rom.get(0x4000 + base + y_off + col * 8).copied().unwrap_or(0);
                for x in 0..4 {
                    let shift = 3 - x;
                    let p0 = (lo >> shift) & 1;
                    let p1 = (lo >> (4 + shift)) & 1;
                    let p2 = (hi >> shift) & 1;
                    let p3 = (hi >> (4 + shift)) & 1;
                    out[dst + y * 8 + col * 4 + x] = (p2 << 3) | (p3 << 2) | (p0 << 1) | p1;
                }
            }
        }
    }
    out
}

struct GyrussDriver {
    desc: &'static RomSetDesc,
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    tiles: Vec<u8>,
    sprites: [Vec<u8>; 2],
    tile_count: usize,
    base_pal: [[u8; 4]; 32],
    sprite_lut: [u8; 256],
    tile_lut: [u8; 64],

    main_cpu: Z80Cpu,
    sub_cpu: Konami1Cpu,
    audio_cpu: Z80Cpu,
    mcu: Mcs48Cpu,
    ay: [Ym2149; 5],
    ay_addr: [u8; 5],
    filters: [[RcFilter3R; 3]; 2],
    dc_l: DcBlocker,
    dc_r: DcBlocker,

    colorram: [u8; 0x400],
    videoram: [u8; 0x400],
    main_ram: [u8; 0x1000],
    shared_ram: [u8; 0x800],
    sub_ram: [u8; 0x800], // 0x4040..=0x40FF is spriteram (0xC0 bytes)
    audio_ram: [u8; 0x400],

    master_nmi_mask: bool,
    slave_irq_mask: bool,
    flip_screen: bool,
    current_scanline: u8,

    sound_latch: u8,
    sound_latch2: u8,
    audio_irq_pending: bool,
    mcu_int: bool,
    dac_val: u8,

    audio_z80_acc: u64,
    audio_ay_acc: u64,
    mcu_acc: u64,
    stereo_buf: Vec<i16>,

    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
    cpu_speed_pct: u32,
    sample_frac: f64,
    fb: Framebuffer,
    mixer: AudioMixer,
}

struct GyrussMainBus<'a> {
    main_rom: &'a [u8],
    colorram: &'a mut [u8; 0x400],
    videoram: &'a mut [u8; 0x400],
    main_ram: &'a mut [u8; 0x1000],
    shared_ram: &'a mut [u8; 0x800],
    master_nmi_mask: &'a mut bool,
    flip_screen: &'a mut bool,
    sound_latch: &'a mut u8,
    audio_irq_pending: &'a mut bool,
    in0: u8,
    in1: u8,
    in2: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

impl Z80Bus for GyrussMainBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0x83FF => self.colorram[usize::from(address & 0x3FF)],
            0x8400..=0x87FF => self.videoram[usize::from(address & 0x3FF)],
            0x9000..=0x9FFF => self.main_ram[usize::from(address - 0x9000)],
            0xA000..=0xA7FF => self.shared_ram[usize::from(address - 0xA000)],
            0xC000 => self.dsw2,
            0xC080 => self.in0,
            0xC0A0 => self.in1,
            0xC0C0 => self.in2,
            0xC0E0 => self.dsw1,
            0xC100 => self.dsw3,
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x8000..=0x83FF => self.colorram[usize::from(address & 0x3FF)] = value,
            0x8400..=0x87FF => self.videoram[usize::from(address & 0x3FF)] = value,
            0x9000..=0x9FFF => self.main_ram[usize::from(address - 0x9000)] = value,
            0xA000..=0xA7FF => self.shared_ram[usize::from(address - 0xA000)] = value,
            0xC000 => {} // watchdog
            0xC080 => *self.audio_irq_pending = true,
            0xC100 => *self.sound_latch = value,
            0xC180..=0xC187 => {
                let bit = (value & 1) != 0;
                match address & 7 {
                    0 => *self.master_nmi_mask = bit,
                    5 => *self.flip_screen = bit,
                    _ => {}
                }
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
        false
    }
}

struct GyrussSubBus<'a> {
    sub_rom: &'a [u8],
    sub_ram: &'a mut [u8; 0x800],
    shared_ram: &'a mut [u8; 0x800],
    slave_irq_mask: &'a mut bool,
    clear_slave_irq: &'a mut bool,
    scanline: u8,
}

impl M6809Bus for GyrussSubBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000 => self.scanline,
            0x2000 => 0xFF,
            0x4000..=0x47FF => self.sub_ram[usize::from(addr - 0x4000)],
            0x6000..=0x67FF => self.shared_ram[usize::from(addr - 0x6000)],
            0xE000..=0xFFFF => self.sub_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x2000 => {
                *self.slave_irq_mask = (val & 1) != 0;
                if !*self.slave_irq_mask {
                    *self.clear_slave_irq = true;
                }
            }
            0x4000..=0x47FF => self.sub_ram[usize::from(addr - 0x4000)] = val,
            0x6000..=0x67FF => self.shared_ram[usize::from(addr - 0x6000)] = val,
            _ => {}
        }
    }
}

struct GyrussAudioBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x400],
    ay: &'a mut [Ym2149; 5],
    ay_addr: &'a mut [u8; 5],
    filters: &'a mut [[RcFilter3R; 3]; 2],
    sound_latch: u8,
    sound_latch2: &'a mut u8,
    audio_irq_pending: &'a mut bool,
    mcu_int: &'a mut bool,
}

impl Z80Bus for GyrussAudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x5FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x6000..=0x63FF => self.ram[usize::from(address & 0x3FF)],
            0x8000 => self.sound_latch,
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if (0x6000..=0x63FF).contains(&address) {
            self.ram[usize::from(address & 0x3FF)] = value;
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match port & 0xFF {
            0x01 => self.ay[0].read(self.ay_addr[0]),
            0x05 => self.ay[1].read(self.ay_addr[1]),
            0x09 => {
                let t = GYRUSS_TIMER_TABLE[((at / 1024) % 10) as usize];
                self.ay[2].set_port_a(t);
                self.ay[2].read(self.ay_addr[2])
            }
            0x0D => self.ay[3].read(self.ay_addr[3]),
            0x11 => self.ay[4].read(self.ay_addr[4]),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x00 => self.ay_addr[0] = value & 0x0F,
            0x02 => {
                self.ay[0].write(self.ay_addr[0], value);
                if self.ay_addr[0] == 15 {
                    let mut d = value;
                    for f in &mut self.filters[0] {
                        let swapped = ((d & 1) << 1) | ((d >> 1) & 1);
                        f.set_konami_caps_at_rate(swapped, GYRUSS_AY_NATIVE_HZ);
                        d >>= 2;
                    }
                }
            }
            0x04 => self.ay_addr[1] = value & 0x0F,
            0x06 => {
                self.ay[1].write(self.ay_addr[1], value);
                if self.ay_addr[1] == 15 {
                    let mut d = value;
                    for f in &mut self.filters[1] {
                        let swapped = ((d & 1) << 1) | ((d >> 1) & 1);
                        f.set_konami_caps_at_rate(swapped, GYRUSS_AY_NATIVE_HZ);
                        d >>= 2;
                    }
                }
            }
            0x08 => self.ay_addr[2] = value & 0x0F,
            0x0A => self.ay[2].write(self.ay_addr[2], value),
            0x0C => self.ay_addr[3] = value & 0x0F,
            0x0E => self.ay[3].write(self.ay_addr[3], value),
            0x10 => self.ay_addr[4] = value & 0x0F,
            0x12 => self.ay[4].write(self.ay_addr[4], value),
            0x14 => *self.mcu_int = true,
            0x18 => *self.sound_latch2 = value,
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.audio_irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.audio_irq_pending = false;
        0xFF
    }
}

struct GyrussMcuBus<'a> {
    rom: &'a [u8],
    sound_latch2: u8,
    mcu_int: &'a mut bool,
    dac_val: &'a mut u8,
}

impl Mcs48Bus for GyrussMcuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.rom.get(usize::from(address & 0x0FFF)).copied().unwrap_or(0xFF)
    }

    fn read_external(&mut self, _address: u8, _at: u64) -> u8 {
        self.sound_latch2
    }

    fn bus_input(&mut self, _at: u64) -> u8 {
        self.sound_latch2
    }

    fn output(&mut self, port: u8, value: u8, _at: u64) {
        if port == 1 {
            *self.dac_val = value;
        } else if port == 2 {
            *self.mcu_int = false;
        }
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.mcu_int
    }
}

impl GyrussDriver {
    fn render_scanline(&mut self, line: usize) {
        if !(16..240).contains(&line) {
            return;
        }
        let dst_y = line - 16;
        let row_off = dst_y * 256 * 4;
        let rgba = self.fb.rgba_mut();

        let eff_y = if self.flip_screen { 255 - line } else { line };
        let ty = eff_y >> 3;
        let py = eff_y & 7;

        let mut fg_mask = [false; 256];
        for (sx, fg_slot) in fg_mask.iter_mut().enumerate() {
            let eff_x = if self.flip_screen { 255 - sx } else { sx };
            let tx = eff_x >> 3;
            let px = eff_x & 7;
            let idx = ty * 32 + tx;
            let attr = self.colorram[idx];
            *fg_slot = (attr & 0x10) != 0;
            let code = (((usize::from(attr) & 0x20) << 3) | usize::from(self.videoram[idx]))
                % self.tile_count.max(1);
            let color = usize::from(attr & 0x0F);
            let flipx = (attr & 0x40) != 0;
            let flipy = (attr & 0x80) != 0;
            let gx = if flipx { 7 - px } else { px };
            let gy = if flipy { 7 - py } else { py };
            let pen = self.tiles[code * 64 + gy * 8 + gx];
            let pal_idx =
                usize::from(self.tile_lut[(color * 4 + usize::from(pen)) & 0x3F] & 0x0F) | 0x10;
            let p = row_off + sx * 4;
            rgba[p..p + 4].copy_from_slice(&self.base_pal[pal_idx]);
        }

        // Sprites: sub_ram[0x40..0x100] (`offs` = 0xBC down to 0, step -4)
        let spr = &self.sub_ram[0x40..0x100];
        let mut offs = 0xBCi32;
        while offs >= 0 {
            let o = offs as usize;
            let sx = i32::from(spr[o]);
            let sy = 241 - i32::from(spr[o + 3]);
            let dy = (line as i32) - sy;
            if (0..16).contains(&dy) {
                let bank = usize::from(spr[o + 1] & 1);
                let code =
                    (((usize::from(spr[o + 2]) & 0x20) << 2) | usize::from(spr[o + 1] >> 1)) & 0xFF;
                let color = usize::from(spr[o + 2] & 0x0F);
                let flipx = (spr[o + 2] & 0x40) == 0;
                let flipy = (spr[o + 2] & 0x80) != 0;
                let gy = if flipy { 15 - dy } else { dy } as usize;
                let gfx = &self.sprites[bank];
                for dx in 0..8i32 {
                    let px_screen = sx + dx;
                    if (0..256).contains(&px_screen) && !fg_mask[px_screen as usize] {
                        let gx = if flipx { 7 - dx } else { dx } as usize;
                        let pen = gfx[code * 128 + gy * 8 + gx];
                        if pen != 0 {
                            let pal_idx =
                                usize::from(self.sprite_lut[color * 16 + usize::from(pen)] & 0x0F);
                            let p = row_off + (px_screen as usize) * 4;
                            rgba[p..p + 4].copy_from_slice(&self.base_pal[pal_idx]);
                        }
                    }
                }
            }
            offs -= 4;
        }
    }

    fn step_audio(&mut self, sample_count: usize, render_audio: bool) {
        self.stereo_buf.clear();
        let sr = u64::from(DEFAULT_SAMPLE_RATE);
        let z80_clk = 3_579_545u64;
        let ay_clk = 1_789_772u64;
        let mcu_clk = 533_333u64;
        let ay_step_denom = sr * 8;

        for _ in 0..sample_count {
            self.audio_z80_acc += z80_clk;
            let z_step = self.audio_z80_acc / sr;
            self.audio_z80_acc %= sr;
            if z_step > 0 {
                let target = self.audio_cpu.cycles().saturating_add(z_step);
                let mut bus = GyrussAudioBus {
                    rom: &self.audio_rom,
                    ram: &mut self.audio_ram,
                    ay: &mut self.ay,
                    ay_addr: &mut self.ay_addr,
                    filters: &mut self.filters,
                    sound_latch: self.sound_latch,
                    sound_latch2: &mut self.sound_latch2,
                    audio_irq_pending: &mut self.audio_irq_pending,
                    mcu_int: &mut self.mcu_int,
                };
                self.audio_cpu.run(&mut bus, target);
            }

            self.mcu_acc += mcu_clk;
            let m_step = self.mcu_acc / sr;
            self.mcu_acc %= sr;
            if m_step > 0 {
                let target = self.mcu.cycles().saturating_add(m_step);
                let mut bus = GyrussMcuBus {
                    rom: &self.mcu_rom,
                    sound_latch2: self.sound_latch2,
                    mcu_int: &mut self.mcu_int,
                    dac_val: &mut self.dac_val,
                };
                self.mcu.run(&mut bus, target);
            }

            // Step all 5 AY-3-8910 chips at their native 8-clock half-step rate (~223.7 kHz)
            // and let AudioMixer's windowed-sinc filter decimate cleanly to 44.1 kHz so
            // ultrasonic period-0/1 waves do not alias into the audible >8 kHz band.
            self.audio_ay_acc += ay_clk;
            let ay_ticks = (self.audio_ay_acc / ay_step_denom) as u32;
            self.audio_ay_acc %= ay_step_denom;

            if render_audio {
                // What the resistors of MAME's `gyruss.cpp` leave of each chip.
                let dac = (f32::from(self.dac_val) - 128.0) * 64.0;
                for _ in 0..ay_ticks {
                    for chip in &mut self.ay {
                        chip.clock_many(8);
                    }
                    // Right: AY1 (filtered) + AY3 + AY4; Left: AY2 (filtered) + AY5 + I8039 DAC
                    let mut r_sum = 0.0f32;
                    let mut l_sum = 0.0f32;
                    for ch in 0..3 {
                        r_sum += self.filters[0][ch].step(ay8910_channel_f32(&self.ay[0], ch));
                        l_sum += self.filters[1][ch].step(ay8910_channel_f32(&self.ay[1], ch));
                    }
                    let ay3 = ay8910_channel_f32(&self.ay[2], 0)
                        + ay8910_channel_f32(&self.ay[2], 1)
                        + ay8910_channel_f32(&self.ay[2], 2);
                    let ay4 = ay8910_channel_f32(&self.ay[3], 0)
                        + ay8910_channel_f32(&self.ay[3], 1)
                        + ay8910_channel_f32(&self.ay[3], 2);
                    let ay5 = ay8910_channel_f32(&self.ay[4], 0)
                        + ay8910_channel_f32(&self.ay[4], 1)
                        + ay8910_channel_f32(&self.ay[4], 2);

                    let ssg = SSG as f32;
                    let r = (r_sum * 0.611 + (ay3 + ay4) * 0.403) * ssg;
                    let l = (l_sum * 0.668 + ay5 * 0.441) * ssg + dac;
                    self.stereo_buf.push(half(self.dc_l.step_with_r(l, 0.9992) as i32));
                    self.stereo_buf.push(half(self.dc_r.step_with_r(r, 0.9992) as i32));
                }
            } else if ay_ticks > 0 {
                for chip in &mut self.ay {
                    chip.clock_many(ay_ticks * 8);
                }
            }
        }
        if render_audio {
            self.mixer.mix_resampled_stereo(&self.stereo_buf, DOUBLE);
        }
    }
}

fn create_gyruss(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = load_region_padded(rom_set, "maincpu", 0x8000);
    let sub_rom = load_region_padded(rom_set, "sub", 0x10000);
    let audio_rom = load_region_padded(rom_set, "audiocpu", 0x6000);
    let mcu_rom = load_region_padded(rom_set, "audio2", 0x1000);
    let tiles_raw = load_region_padded(rom_set, "tiles", 0x2000);
    let sprites_raw = load_region_padded(rom_set, "sprites", 0x8000);
    let proms = load_region_padded(rom_set, "proms", 0x220);

    let base_pal = decode_konami_resistor_prom32(&proms[..0x20], 255.0, 470.0);
    let mut sprite_lut = [0u8; 256];
    sprite_lut.copy_from_slice(&proms[0x20..0x120]);
    let mut tile_lut = [0u8; 64];
    tile_lut.copy_from_slice(&proms[0x120..0x160]);

    let tiles = decode_konami_2bpp_8x8(&tiles_raw);
    let tile_count = tiles.len() / 64;
    let sprites =
        [decode_gyruss_sprites(&sprites_raw, 0x0000), decode_gyruss_sprites(&sprites_raw, 0x0010)];

    let mut drv = GyrussDriver {
        desc: rom_set.desc,
        main_rom,
        sub_rom,
        audio_rom,
        mcu_rom,
        tiles,
        sprites,
        tile_count,
        base_pal,
        sprite_lut,
        tile_lut,
        main_cpu: crate::z80::power_on(),
        sub_cpu: Konami1Cpu::new(true, 0x0000),
        audio_cpu: crate::z80::power_on(),
        mcu: Mcs48Cpu::new(Mcs48Model::I8049),
        ay: [
            Ym2149::ay38910(),
            Ym2149::ay38910(),
            Ym2149::ay38910(),
            Ym2149::ay38910(),
            Ym2149::ay38910(),
        ],
        ay_addr: [0; 5],
        filters: [
            [RcFilter3R::new(), RcFilter3R::new(), RcFilter3R::new()],
            [RcFilter3R::new(), RcFilter3R::new(), RcFilter3R::new()],
        ],
        dc_l: DcBlocker::new(),
        dc_r: DcBlocker::new(),
        colorram: [0; 0x400],
        videoram: [0; 0x400],
        main_ram: [0; 0x1000],
        shared_ram: [0; 0x800],
        sub_ram: [0; 0x800],
        audio_ram: [0; 0x400],
        master_nmi_mask: false,
        slave_irq_mask: false,
        flip_screen: false,
        current_scanline: 0,
        sound_latch: 0,
        sound_latch2: 0,
        audio_irq_pending: false,
        mcu_int: false,
        dac_val: 0x80,
        audio_z80_acc: 0,
        audio_ay_acc: 0,
        mcu_acc: 0,
        stereo_buf: Vec::with_capacity(2048),
        dsw1: 0xFF,
        dsw2: 0x3B, // 3 lives, upright, 30k/90k, diff 5, demo sounds ON
        dsw3: 0xFE, // Demo Music ON (bit 0 = 0)
        cpu_speed_pct: 100,
        sample_frac: 0.0,
        fb: Framebuffer::new(256, 224),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    drv.apply_config(config);
    drv.reset();
    Ok(Box::new(drv))
}

impl ArcadeDriver for GyrussDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Z80 @ 3.072 MHz + Konami-1 @ 1.536 MHz + Z80/5x AY-3-8910 Stereo + I8039/DAC | 256x224"
            .to_string()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_pct = config.cpu_speed_percent;
        self.dsw1 = if config.free_play { 0x00 } else { 0xFF };
        let diff = match config.difficulty {
            Difficulty::Easiest => 0x70,
            Difficulty::Easy => 0x50,
            Difficulty::Normal | Difficulty::Default => 0x30,
            Difficulty::Hard => 0x10,
            Difficulty::Hardest => 0x00,
        };
        let bonus = if self.desc.shortname == "gyrussce" { 0x00 } else { 0x08 };
        self.dsw2 = 0x03 | bonus | diff;
        self.dsw3 = 0xFE; // Demo Music ON
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.audio_cpu.reset();
        self.mcu.reset();
        for chip in &mut self.ay {
            *chip = Ym2149::ay38910();
        }
        self.ay_addr = [0; 5];
        for grp in &mut self.filters {
            for f in grp {
                f.set_konami_caps(0);
                f.reset();
            }
        }
        self.dc_l.reset();
        self.dc_r.reset();
        self.colorram.fill(0);
        self.videoram.fill(0);
        self.main_ram.fill(0);
        self.shared_ram.fill(0);
        self.sub_ram.fill(0);
        self.audio_ram.fill(0);
        self.master_nmi_mask = false;
        self.slave_irq_mask = false;
        self.flip_screen = false;
        self.current_scanline = 0;
        self.sound_latch = 0;
        self.sound_latch2 = 0;
        self.audio_irq_pending = false;
        self.mcu_int = false;
        self.dac_val = 0x80;
        self.audio_z80_acc = 0;
        self.audio_ay_acc = 0;
        self.mcu_acc = 0;
        self.sample_frac = 0.0;
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();

        let mut clear = false;
        let mut sub_bus = GyrussSubBus {
            sub_rom: &self.sub_rom,
            sub_ram: &mut self.sub_ram,
            shared_ram: &mut self.shared_ram,
            slave_irq_mask: &mut self.slave_irq_mask,
            clear_slave_irq: &mut clear,
            scanline: 0,
        };
        self.sub_cpu.set_irq(false);
        self.sub_cpu.reset(&mut sub_bus);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let in0 = konami_system_port(input);
        let in1 = konami_player_port(input.pads[0], input.axes[0], false);
        let in2 = konami_player_port(input.pads[1], input.axes[1], false);

        let sample_count = samples_for_frame(self.desc.screen.refresh_hz, &mut self.sample_frac);
        self.mixer.begin_frame(sample_count);

        // 256 scanlines/frame: Z80 @ 3.072 MHz (~198 T/line), Konami-1 @ 1.536 MHz (~99 E/line)
        let main_per_line = u64::from(scale_cycles(198, self.cpu_speed_pct));
        let sub_per_line = scale_cycles(99, self.cpu_speed_pct);

        for line in 0..256usize {
            self.current_scanline = line as u8;

            // Step Main Z80
            {
                let target = self.main_cpu.cycles().saturating_add(main_per_line);
                let mut bus = GyrussMainBus {
                    main_rom: &self.main_rom,
                    colorram: &mut self.colorram,
                    videoram: &mut self.videoram,
                    main_ram: &mut self.main_ram,
                    shared_ram: &mut self.shared_ram,
                    master_nmi_mask: &mut self.master_nmi_mask,
                    flip_screen: &mut self.flip_screen,
                    sound_latch: &mut self.sound_latch,
                    audio_irq_pending: &mut self.audio_irq_pending,
                    in0,
                    in1,
                    in2,
                    dsw1: self.dsw1,
                    dsw2: self.dsw2,
                    dsw3: self.dsw3,
                };
                self.main_cpu.run(&mut bus, target);
            }

            // Step Sub Konami-1 (reads current scanline for mid-frame sprite multiplexing!)
            let mut clear_slave_irq = false;
            {
                let mut bus = GyrussSubBus {
                    sub_rom: &self.sub_rom,
                    sub_ram: &mut self.sub_ram,
                    shared_ram: &mut self.shared_ram,
                    slave_irq_mask: &mut self.slave_irq_mask,
                    clear_slave_irq: &mut clear_slave_irq,
                    scanline: self.current_scanline,
                };
                self.sub_cpu.run_cycles(&mut bus, sub_per_line);
            }
            if clear_slave_irq {
                self.sub_cpu.set_irq(false);
            }

            if render_video && (16..240).contains(&line) {
                self.render_scanline(line);
            }

            if line == 240 {
                if self.master_nmi_mask {
                    self.main_cpu.nmi();
                }
                if self.slave_irq_mask {
                    self.sub_cpu.set_irq(true);
                }
            }
        }

        self.step_audio(sample_count, render_audio);
        let _ = self.mixer.finish_frame(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GYRS", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.audio_cpu.state(io);
            self.mcu.state(io);
            for chip in &mut self.ay {
                chip.state(io);
            }
            self.ay_addr.state(io);
            for grp in &mut self.filters {
                for f in grp {
                    f.state(io);
                    if io.loading() {
                        let bits = f.cap_bits();
                        f.set_konami_caps_at_rate(bits, GYRUSS_AY_NATIVE_HZ);
                    }
                }
            }
            self.dc_l.state(io);
            self.dc_r.state(io);
            self.colorram.state(io);
            self.videoram.state(io);
            self.main_ram.state(io);
            self.shared_ram.state(io);
            self.sub_ram.state(io);
            self.audio_ram.state(io);
            self.master_nmi_mask.state(io);
            self.slave_irq_mask.state(io);
            self.flip_screen.state(io);
            self.current_scanline.state(io);
            self.sound_latch.state(io);
            self.sound_latch2.state(io);
            self.audio_irq_pending.state(io);
            self.mcu_int.state(io);
            self.dac_val.state(io);
            self.audio_z80_acc.state(io);
            self.audio_ay_acc.state(io);
            self.mcu_acc.state(io);
            self.dsw1.state(io);
            self.dsw2.state(io);
            self.dsw3.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
        });
    }
}
