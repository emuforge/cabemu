//! SNK / Jaleco Lasso (`lasso`) arcade board driver.
//!
//! Covers all 4 hardware variants and 7 ROM sets from audited MAME `mame0289`
//! (`src/mame/snk/lasso.cpp`, `BSD-3-Clause`):
//! - `lasso` (SNK, 1982): 3x MOS 6502 @ `705.56 kHz` (main, audio, lasso blitter),
//!   2x SN76489 @ `2.82225 MHz`, 2bpp 8x8 tilemap + 16x16 sprites + `256 x 256 x 1`
//!   lasso pixel layer, `256 x 224` Rotate90 @ 61 Hz.
//! - `chameleo` (Jaleco, 1983): 2x MOS 6502 @ `750 kHz`, 2x SN76489 @ `3 MHz`,
//!   2bpp tilemap + sprites, `256 x 224` Horizontal @ 59 Hz.
//! - `wwjgtin` / `photof` (Jaleco / Casio, 1984): 2x MOS 6502 @ `750 kHz`,
//!   2x SN76489 @ `3 MHz`, additional `128 x 64` 16x16 scrolling track tilemap in ROM,
//!   dynamic last-3 palette entries, reverse-order sprites behind foreground,
//!   `256 x 224` Horizontal @ 59 Hz.
//! - `pinbo` / `pinboa` / `pinbos` (Jaleco, 1984): MOS 6502 @ `750 kHz` + Z80 @ `3 MHz`,
//!   2x AY-3-8910 @ `1.5 MHz`, 3bpp tilemap + sprites, 256-entry `RGB_444` PROM palette,
//!   `256 x 224` Rotate90 @ 59 Hz.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{SN76489, route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_6502::{Bus as Bus6502, Cpu as Cpu6502, Variant as Cpu6502Variant};
use forge_sn76489::{Kind as SnKind, Psg as Sn76489};
use forge_state::{StateIo, Stateful};
use forge_ym2149::{AY_CLOCKS_PER_STEP, Ym2149};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for SNK / Jaleco Lasso hardware.
pub const DRIVER_ID: &str = "lasso";

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VIS_Y0: i32 = 16;

const LASSO_CPU_HZ: u64 = 11_289_000 / 16; // 705_562 Hz
const CHAMELEO_CPU_HZ: u64 = 18_000_000 / 24; // 750_000 Hz
const PINBO_Z80_HZ: u64 = 18_000_000 / 6; // 3_000_000 Hz
const LASSO_REFRESH_HZ: u64 = 61;
const CHAMELEO_REFRESH_HZ: u64 = 59;
const SLICES_PER_FRAME: u64 = 100; // ~6 kHz quantum for 3-CPU lasso synchronization

// On Pinbo: Z80 is 3 MHz and AY-3-8910 is 1.5 MHz (2 Z80 cycles = 1 AY clock).
// 1 AY step = 8 AY clocks = 16 Z80 cycles (187.5 kHz). Averaging 4 steps yields a
// native 46,875 Hz mono stream (zero ZOH point-sampling) resampled cleanly to 44.1 kHz.
const PINBO_Z80_PER_AY_STEP: u64 = (AY_CLOCKS_PER_STEP as u64) * 2; // 16 Z80 cycles
const PINBO_AY_STEPS_PER_SAMPLE: u8 = 4; // 187_500 / 4 = 46_875 Hz

/// Hardware variant within the Lasso board family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LassoVariant {
    /// SNK Lasso: 3x 6502 + 2x SN76489 + 256x256x1 bitmap layer.
    Lasso,
    /// Jaleco Chameleon: 2x 6502 + 2x SN76489.
    Chameleo,
    /// Jaleco / Casio Wai Wai Jockey Gate-In! / Photo Finish: 2x 6502 + 2x SN76489 + track layer.
    Wwjgtin,
    /// Jaleco Pinbo: 6502 + Z80 + 2x AY-3-8910 + 3bpp graphics + RGB_444 PROMs.
    Pinbo,
}

impl LassoVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "chameleo" => Self::Chameleo,
            "wwjgtin" | "photof" => Self::Wwjgtin,
            "pinbo" | "pinboa" | "pinbos" => Self::Pinbo,
            _ => Self::Lasso,
        }
    }

    const fn main_cpu_hz(self) -> u64 {
        match self {
            Self::Lasso => LASSO_CPU_HZ,
            Self::Chameleo | Self::Wwjgtin | Self::Pinbo => CHAMELEO_CPU_HZ,
        }
    }

    const fn refresh_hz(self) -> u64 {
        match self {
            Self::Lasso => LASSO_REFRESH_HZ,
            Self::Chameleo | Self::Wwjgtin | Self::Pinbo => CHAMELEO_REFRESH_HZ,
        }
    }

    const fn spriteram_len(self) -> usize {
        match self {
            Self::Lasso | Self::Chameleo => 0x80,
            Self::Wwjgtin | Self::Pinbo => 0x100,
        }
    }

    const fn bpp(self) -> usize {
        match self {
            Self::Pinbo => 3,
            Self::Lasso | Self::Chameleo | Self::Wwjgtin => 2,
        }
    }
}

/// Expands 4-bit RGB channels (`0..=15`) to RGBA8888.
fn pal4_rgba(r: u8, g: u8, b: u8) -> [u8; 4] {
    [(r << 4) | r, (g << 4) | g, (b << 4) | b, 0xFF]
}

/// Converts a Lasso-family `BBGGGRRR` color PROM / register byte to RGBA8888.
fn decode_bbgggrrr(data: u8) -> [u8; 4] {
    let r = 0x21 * (data & 1) + 0x47 * ((data >> 1) & 1) + 0x97 * ((data >> 2) & 1);
    let g = 0x21 * ((data >> 3) & 1) + 0x47 * ((data >> 4) & 1) + 0x97 * ((data >> 5) & 1);
    let b = 0x52 * ((data >> 6) & 1) + 0xAD * ((data >> 7) & 1);
    [r, g, b, 0xFF]
}

/// Rearranges contiguous raw `gfx1` ROM chips into MAME's `ROM_CONTINUE` planar layout.
fn rearrange_gfx1(variant: LassoVariant, raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; raw.len()];
    match variant {
        LassoVariant::Lasso => {
            // Two 0x2000 ROMs; each 0x800 chunk maps to offsets [0x0000, 0x1000, 0x0800, 0x1800].
            const DST: [usize; 4] = [0x0000, 0x1000, 0x0800, 0x1800];
            for chip in 0..2 {
                let base = chip * 0x2000;
                for (i, &dst_off) in DST.iter().enumerate() {
                    let s = base + i * 0x800;
                    let d = base + dst_off;
                    if s + 0x800 <= raw.len() && d + 0x800 <= out.len() {
                        out[d..d + 0x800].copy_from_slice(&raw[s..s + 0x800]);
                    }
                }
            }
        }
        LassoVariant::Chameleo => {
            // Two 0x2000 ROMs; each 0x800 chunk maps to offsets [0x0800, 0x1800, 0x0000, 0x1000].
            const DST: [usize; 4] = [0x0800, 0x1800, 0x0000, 0x1000];
            for chip in 0..2 {
                let base = chip * 0x2000;
                for (i, &dst_off) in DST.iter().enumerate() {
                    let s = base + i * 0x800;
                    let d = base + dst_off;
                    if s + 0x800 <= raw.len() && d + 0x800 <= out.len() {
                        out[d..d + 0x800].copy_from_slice(&raw[s..s + 0x800]);
                    }
                }
            }
        }
        LassoVariant::Wwjgtin | LassoVariant::Pinbo => {
            // Two (wwjgtin) or three (pinbo) 0x4000 ROMs; eight 0x800 chunks per chip.
            const DST: [usize; 8] =
                [0x0000, 0x2000, 0x0800, 0x2800, 0x1000, 0x3000, 0x1800, 0x3800];
            let chips = raw.len() / 0x4000;
            for chip in 0..chips {
                let base = chip * 0x4000;
                for (i, &dst_off) in DST.iter().enumerate() {
                    let s = base + i * 0x800;
                    let d = base + dst_off;
                    if s + 0x800 <= raw.len() && d + 0x800 <= out.len() {
                        out[d..d + 0x800].copy_from_slice(&raw[s..s + 0x800]);
                    }
                }
            }
        }
    }
    out
}

/// Decodes 8x8 planar characters from rearranged `gfx1` (2bpp for Lasso/Chameleo/Wwjgtin, 3bpp for Pinbo).
fn decode_chars(gfx1: &[u8], bpp: usize) -> Vec<u8> {
    let frac_den = bpp * 2; // 4 for 2bpp, 6 for 3bpp
    let plane_bytes = gfx1.len() / frac_den;
    let num_tiles = plane_bytes / 8;
    let mut out = vec![0u8; num_tiles * 64];

    for t in 0..num_tiles {
        for y in 0..8 {
            let off = t * 8 + y;
            let dst = t * 64 + y * 8;
            for x in 0..8 {
                let shift = 7 - x;
                let mut pen = 0u8;
                for p in 0..bpp {
                    let plane_base = (p * 2) * plane_bytes;
                    let bit = (gfx1[plane_base + off] >> shift) & 1;
                    pen = (pen << 1) | bit;
                }
                out[dst + x] = pen;
            }
        }
    }
    out
}

/// Decodes 16x16 planar sprites from rearranged `gfx1` (2bpp or 3bpp).
fn decode_sprites(gfx1: &[u8], bpp: usize) -> Vec<u8> {
    let frac_den = bpp * 2;
    let plane_bytes = gfx1.len() / frac_den;
    let num_sprites = plane_bytes / 32;
    let mut out = vec![0u8; num_sprites * 256];

    for s in 0..num_sprites {
        for y in 0..16 {
            let y_base = if y < 8 { y } else { 16 + (y - 8) };
            let dst = s * 256 + y * 16;
            for x in 0..16 {
                let x_byte = if x < 8 { 0 } else { 8 };
                let shift = 7 - (x & 7);
                let off = s * 32 + y_base + x_byte;
                let mut pen = 0u8;
                for p in 0..bpp {
                    let plane_base = (p * 2 + 1) * plane_bytes;
                    let bit = (gfx1[plane_base + off] >> shift) & 1;
                    pen = (pen << 1) | bit;
                }
                out[dst + x] = pen;
            }
        }
    }
    out
}

/// Decodes 16x16 4bpp track tiles for `wwjgtin` / `photof` (`wwjgtin_tracklayout`).
fn decode_wwjgtin_track(gfx2: &[u8]) -> Vec<u8> {
    if gfx2.len() < 0x4000 {
        return Vec::new();
    }
    let plane_bytes = gfx2.len() / 4;
    let planes = [plane_bytes, plane_bytes * 3, 0, plane_bytes * 2];
    let num_tiles = plane_bytes / 32;
    let mut out = vec![0u8; num_tiles * 256];

    for t in 0..num_tiles {
        for y in 0..16 {
            let y_base = if y < 8 { y } else { 16 + (y - 8) };
            let dst = t * 256 + y * 16;
            for x in 0..16 {
                let x_byte = if x < 8 { 0 } else { 8 };
                let shift = 7 - (x & 7);
                let off = t * 32 + y_base + x_byte;
                let mut pen = 0u8;
                for &plane_base in &planes {
                    let bit = (gfx2[plane_base + off] >> shift) & 1;
                    pen = (pen << 1) | bit;
                }
                out[dst + x] = pen;
            }
        }
    }
    out
}

/// Builds the static `wwjgtin` 256-entry indirect palette table for the track layer.
fn build_wwjgtin_track_ctab() -> [u8; 256] {
    let mut table = [0u8; 256];
    for (i, slot) in table.iter_mut().enumerate() {
        *slot = if (i & 0x03) != 0 { ((((i & 0xF0) >> 2) + (i & 0x03)) & 0x3F) as u8 } else { 0 };
    }
    table
}

/// Internal shared board state accessed by CPU buses.
struct LassoState {
    rom_set: &'static RomSetDesc,
    variant: LassoVariant,
    config: DriverConfig,

    // Immutable ROM regions and decoded graphics.
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    blitter_rom: Vec<u8>,
    track_map_rom: Vec<u8>,
    proms: Vec<u8>,
    chars: Vec<u8>,
    sprites: Vec<u8>,
    track_tiles: Vec<u8>,
    track_ctab: [u8; 256],

    // Main RAM & Video RAM.
    work_ram: Vec<u8>,     // 0x800 bytes (wwjgtin uses 0x800, others 0x400)
    extra_ram_c: Vec<u8>,  // Chameleon 0x0C00..=0x0FFF (1 KiB)
    extra_ram_10: Vec<u8>, // Chameleon 0x1080..=0x10FF (128 bytes)
    videoram: [u8; 0x400],
    colorram: [u8; 0x400],
    spriteram: [u8; 0x100],
    share1: [u8; 0x800], // Shared RAM between main 6502 and blitter 6502 (lasso)
    bitmap_ram: Vec<u8>, // 0x2000 bytes (256 x 256 x 1 lasso pixel layer)
    back_color: u8,
    vidctrl: u8,
    gfxbank: u8,
    last_colors: [u8; 3],
    track_scroll: [u8; 4],
    palette_rgba: Vec<[u8; 4]>,

    // Interrupt & sound latch state.
    main_irq_pending: bool,
    main_nmi_line: bool,
    soundlatch: u8,
    soundlatch_pending: bool,

    // Audio subsystem (6502 + 2x SN76489, OR Pinbo Z80 + 2x AY-3-8910).
    audio_ram: Vec<u8>, // 0x200 for 6502 variants, 0x1000 for Pinbo Z80
    chip_data: u8,
    sn: [Sn76489; 2],
    sn_ready_at: [u64; 2],
    ay: [Ym2149; 2],
    ay_addr: [u8; 2],
    pinbo_last_z80_cycle: u64,
    pinbo_z80_rem: u64,
    pinbo_ay_step_acc: f32,
    pinbo_ay_step_cnt: u8,
    ay_mono_buf: Vec<i16>,
    render_audio: bool,

    // Frame input snapshot and counters.
    input: FrameInput,
    sample_frac: u64,
    frame_count: u64,
}

impl LassoState {
    fn new(rom_set: &LoadedRomSet, config: DriverConfig) -> Result<Self, String> {
        let variant = LassoVariant::from_shortname(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let blitter_rom = rom_set.region("blitter").map(<[u8]>::to_vec).unwrap_or_default();
        let gfx1_raw = rom_set.require_region("gfx1")?;
        let gfx1 = rearrange_gfx1(variant, gfx1_raw);
        let chars = decode_chars(&gfx1, variant.bpp());
        let sprites = decode_sprites(&gfx1, variant.bpp());
        let track_tiles = rom_set.region("gfx2").map(decode_wwjgtin_track).unwrap_or_default();
        let track_map_rom = rom_set.region("user1").map(<[u8]>::to_vec).unwrap_or_default();
        let proms = rom_set.require_region("proms")?.to_vec();

        let pal_size = if variant == LassoVariant::Pinbo { 256 } else { 64 };
        let audio_ram_len = if variant == LassoVariant::Pinbo { 0x1000 } else { 0x200 };

        let mut st = Self {
            rom_set: rom_set.desc,
            variant,
            config,
            main_rom,
            audio_rom,
            blitter_rom,
            track_map_rom,
            proms,
            chars,
            sprites,
            track_tiles,
            track_ctab: build_wwjgtin_track_ctab(),
            work_ram: vec![0; 0x800],
            extra_ram_c: vec![0; 0x400],
            extra_ram_10: vec![0; 0x80],
            videoram: [0; 0x400],
            colorram: [0; 0x400],
            spriteram: [0; 0x100],
            share1: [0; 0x800],
            bitmap_ram: vec![0; 0x2000],
            back_color: 0,
            vidctrl: 0,
            gfxbank: 0,
            last_colors: [0; 3],
            track_scroll: [0; 4],
            palette_rgba: vec![[0, 0, 0, 0xFF]; pal_size],
            main_irq_pending: false,
            main_nmi_line: false,
            soundlatch: 0,
            soundlatch_pending: false,
            audio_ram: vec![0; audio_ram_len],
            chip_data: 0,
            sn: [Sn76489::new(SnKind::Ti), Sn76489::new(SnKind::Ti)],
            sn_ready_at: [0; 2],
            ay: [Ym2149::ay38910(), Ym2149::ay38910()],
            ay_addr: [0; 2],
            pinbo_last_z80_cycle: 0,
            pinbo_z80_rem: 0,
            pinbo_ay_step_acc: 0.0,
            pinbo_ay_step_cnt: 0,
            ay_mono_buf: Vec::with_capacity(1024),
            render_audio: true,
            input: FrameInput::default(),
            sample_frac: 0,
            frame_count: 0,
        };
        st.init_palette();
        Ok(st)
    }

    fn init_palette(&mut self) {
        if self.variant == LassoVariant::Pinbo {
            for (i, slot) in self.palette_rgba.iter_mut().enumerate().take(256) {
                let r = self.proms.get(i).copied().unwrap_or(0) & 0x0F;
                let g = self.proms.get(0x100 + i).copied().unwrap_or(0) & 0x0F;
                let b = self.proms.get(0x200 + i).copied().unwrap_or(0) & 0x0F;
                *slot = pal4_rgba(r, g, b);
            }
        } else {
            for (i, slot) in self.palette_rgba.iter_mut().enumerate().take(64) {
                let b = self.proms.get(i).copied().unwrap_or(0);
                *slot = decode_bbgggrrr(b);
            }
        }
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.extra_ram_c.fill(0);
        self.extra_ram_10.fill(0);
        self.videoram.fill(0);
        self.colorram.fill(0);
        self.spriteram.fill(0);
        self.share1.fill(0);
        self.bitmap_ram.fill(0);
        self.back_color = 0;
        self.vidctrl = 0;
        self.gfxbank = 0;
        self.last_colors = [0; 3];
        self.track_scroll = [0; 4];
        self.init_palette();
        self.main_irq_pending = false;
        self.main_nmi_line = false;
        self.soundlatch = 0;
        self.soundlatch_pending = false;
        self.audio_ram.fill(0);
        self.chip_data = 0;
        self.sn = [Sn76489::new(SnKind::Ti), Sn76489::new(SnKind::Ti)];
        self.sn_ready_at = [0; 2];
        self.ay = [Ym2149::ay38910(), Ym2149::ay38910()];
        self.ay_addr = [0; 2];
        self.pinbo_last_z80_cycle = 0;
        self.pinbo_z80_rem = 0;
        self.pinbo_ay_step_acc = 0.0;
        self.pinbo_ay_step_cnt = 0;
        self.ay_mono_buf.clear();
        self.sample_frac = 0;
        self.frame_count = 0;
    }

    fn encode_player_port(&self, p: usize) -> u8 {
        let pad = self.input.pads[p];
        let ax = self.input.axes[p];
        let mut v = 0u8;
        if pad.has(ArcadePad::RIGHT) || ax[0] > 8_192 {
            v |= 0x01;
        }
        if pad.has(ArcadePad::LEFT) || ax[0] < -8_192 {
            v |= 0x02;
        }
        if pad.has(ArcadePad::UP) || ax[1] > 8_192 {
            v |= 0x04;
        }
        if pad.has(ArcadePad::DOWN) || ax[1] < -8_192 {
            v |= 0x08;
        }
        match self.variant {
            LassoVariant::Pinbo => {
                // Pinbo swaps BTN1 (0x20) and BTN2 (0x10).
                if pad.has(ArcadePad::BTN2) {
                    v |= 0x10;
                }
                if pad.has(ArcadePad::BTN1) {
                    v |= 0x20;
                }
            }
            LassoVariant::Chameleo => {
                if pad.has(ArcadePad::BTN1) {
                    v |= 0x10;
                }
            }
            LassoVariant::Lasso | LassoVariant::Wwjgtin => {
                if pad.has(ArcadePad::BTN1) {
                    v |= 0x10;
                }
                if pad.has(ArcadePad::BTN2) {
                    v |= 0x20;
                }
            }
        }
        v
    }

    fn port_1806(&self) -> u8 {
        if self.input.dip_a != 0 {
            return self.input.dip_a;
        }
        if self.config.dip_a != 0 {
            return self.config.dip_a;
        }
        match self.variant {
            LassoVariant::Lasso => 0x81, // Upright, 1C/1C, 3 lives, Warm-Up Instructions On
            LassoVariant::Chameleo => 0x01, // Upright, 1C/1C, 3 lives
            LassoVariant::Wwjgtin => 0x00, // Default controls, 1C/1C
            LassoVariant::Pinbo => 0x01, // Upright, 1C/1C, default lives
        }
    }

    fn port_1807(&self) -> u8 {
        let dsw_low = if self.input.dip_b != 0 {
            self.input.dip_b & 0x0F
        } else if self.config.dip_b != 0 {
            self.config.dip_b & 0x0F
        } else {
            match self.variant {
                LassoVariant::Lasso => 0x00,    // Warm-Up On, English
                LassoVariant::Chameleo => 0x08, // Demo Sounds On
                LassoVariant::Wwjgtin => 0x02,  // Bonus 20k, Demo Sounds On
                LassoVariant::Pinbo => 0x0A,    // Controls Normal, Demo Sounds On
            }
        };

        // Bits 4..5 are active-low COIN2/COIN1; bits 6..7 are active-high START2/START1.
        let mut v = dsw_low | 0x30;
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x10;
        }
        if self.input.pads[0].has(ArcadePad::COIN) || self.input.pads[0].has(ArcadePad::SERVICE) {
            v &= !0x20;
        }
        if self.variant == LassoVariant::Wwjgtin {
            if self.input.pads[0].has(ArcadePad::START) {
                v |= 0x40;
            }
            if self.input.pads[1].has(ArcadePad::START) {
                v |= 0x80;
            }
        } else {
            if self.input.pads[1].has(ArcadePad::START) {
                v |= 0x40;
            }
            if self.input.pads[0].has(ArcadePad::START) {
                v |= 0x80;
            }
        }
        v
    }

    fn write_vidctrl(&mut self, data: u8) {
        self.vidctrl = data;
        match self.variant {
            LassoVariant::Lasso | LassoVariant::Chameleo => {
                self.gfxbank = (data >> 2) & 0x01;
            }
            LassoVariant::Wwjgtin => {
                self.gfxbank = (((!data) >> 2) & 0x01) | (((data >> 4) & 0x01) << 1);
            }
            LassoVariant::Pinbo => {
                self.gfxbank = (data >> 2) & 0x03;
            }
        }
    }

    fn main_read(&mut self, addr: u16) -> u8 {
        // 6502 IRQ vector fetch clears the HOLD_LINE VBlank IRQ latch.
        if (addr == 0xFFFE || addr == 0xFFFF) && self.main_irq_pending {
            self.main_irq_pending = false;
        }

        match self.variant {
            LassoVariant::Lasso => match addr {
                0x0000..=0x03FF => self.work_ram[usize::from(addr)],
                0x0400..=0x07FF => self.videoram[usize::from(addr - 0x0400)],
                0x0800..=0x0BFF => self.colorram[usize::from(addr - 0x0800)],
                0x0C00..=0x0C7F => self.spriteram[usize::from(addr - 0x0C00)],
                0x1000..=0x17FF => self.share1[usize::from(addr - 0x1000)],
                0x1804 => self.encode_player_port(0),
                0x1805 => self.encode_player_port(1),
                0x1806 => self.port_1806(),
                0x1807 => self.port_1807(),
                0x8000..=0xFFFF => {
                    let idx = 0x8000 | usize::from(addr & 0x3FFF);
                    self.main_rom.get(idx).copied().unwrap_or(0xFF)
                }
                _ => 0xFF,
            },
            LassoVariant::Chameleo => match addr {
                0x0000..=0x03FF => self.work_ram[usize::from(addr)],
                0x0400..=0x07FF => self.videoram[usize::from(addr - 0x0400)],
                0x0800..=0x0BFF => self.colorram[usize::from(addr - 0x0800)],
                0x0C00..=0x0FFF => self.extra_ram_c[usize::from(addr - 0x0C00)],
                0x1000..=0x107F => self.spriteram[usize::from(addr - 0x1000)],
                0x1080..=0x10FF => self.extra_ram_10[usize::from(addr - 0x1080)],
                0x1804 => self.encode_player_port(0),
                0x1805 => self.encode_player_port(1),
                0x1806 => self.port_1806(),
                0x1807 => self.port_1807(),
                0x4000..=0xBFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0xE000..=0xFFFF => {
                    let idx = 0xA000 + usize::from(addr - 0xE000);
                    self.main_rom.get(idx).copied().unwrap_or(0xFF)
                }
                _ => 0xFF,
            },
            LassoVariant::Wwjgtin => match addr {
                0x0000..=0x07FF => self.work_ram[usize::from(addr)],
                0x0800..=0x0BFF => self.videoram[usize::from(addr - 0x0800)],
                0x0C00..=0x0FFF => self.colorram[usize::from(addr - 0x0C00)],
                0x1000..=0x10FF => self.spriteram[usize::from(addr - 0x1000)],
                0x1804 => self.encode_player_port(0),
                0x1805 => self.encode_player_port(1),
                0x1806 => self.port_1806(),
                0x1807 => self.port_1807(),
                0x4000..=0xBFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0xC000..=0xFFFF => {
                    let idx = 0x8000 + usize::from(addr - 0xC000);
                    self.main_rom.get(idx).copied().unwrap_or(0xFF)
                }
                _ => 0xFF,
            },
            LassoVariant::Pinbo => match addr {
                0x0000..=0x03FF => self.work_ram[usize::from(addr)],
                0x0400..=0x07FF => self.videoram[usize::from(addr - 0x0400)],
                0x0800..=0x0BFF => self.colorram[usize::from(addr - 0x0800)],
                0x1000..=0x10FF => self.spriteram[usize::from(addr - 0x1000)],
                0x1804 => self.encode_player_port(0),
                0x1805 => self.encode_player_port(1),
                0x1806 => self.port_1806(),
                0x1807 => self.port_1807(),
                0x2000..=0x3FFF | 0x6000..=0xBFFF => {
                    self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
                }
                0xE000..=0xFFFF => {
                    let idx = 0xA000 + usize::from(addr - 0xE000);
                    self.main_rom.get(idx).copied().unwrap_or(0xFF)
                }
                _ => 0xFF,
            },
        }
    }

    fn main_write(&mut self, addr: u16, val: u8) {
        match self.variant {
            LassoVariant::Lasso => match addr {
                0x0000..=0x03FF => self.work_ram[usize::from(addr)] = val,
                0x0400..=0x07FF => self.videoram[usize::from(addr - 0x0400)] = val,
                0x0800..=0x0BFF => self.colorram[usize::from(addr - 0x0800)] = val,
                0x0C00..=0x0C7F => self.spriteram[usize::from(addr - 0x0C00)] = val,
                0x1000..=0x17FF => self.share1[usize::from(addr - 0x1000)] = val,
                0x1800 => {
                    self.soundlatch = val;
                    self.soundlatch_pending = true;
                }
                0x1801 => self.back_color = val,
                0x1802 => self.write_vidctrl(val),
                _ => {}
            },
            LassoVariant::Chameleo => match addr {
                0x0000..=0x03FF => self.work_ram[usize::from(addr)] = val,
                0x0400..=0x07FF => self.videoram[usize::from(addr - 0x0400)] = val,
                0x0800..=0x0BFF => self.colorram[usize::from(addr - 0x0800)] = val,
                0x0C00..=0x0FFF => self.extra_ram_c[usize::from(addr - 0x0C00)] = val,
                0x1000..=0x107F => self.spriteram[usize::from(addr - 0x1000)] = val,
                0x1080..=0x10FF => self.extra_ram_10[usize::from(addr - 0x1080)] = val,
                0x1800 => {
                    self.soundlatch = val;
                    self.soundlatch_pending = true;
                }
                0x1801 => self.back_color = val,
                0x1802 => self.write_vidctrl(val),
                _ => {}
            },
            LassoVariant::Wwjgtin => match addr {
                0x0000..=0x07FF => self.work_ram[usize::from(addr)] = val,
                0x0800..=0x0BFF => self.videoram[usize::from(addr - 0x0800)] = val,
                0x0C00..=0x0FFF => self.colorram[usize::from(addr - 0x0C00)] = val,
                0x1000..=0x10FF => self.spriteram[usize::from(addr - 0x1000)] = val,
                0x1800 => {
                    self.soundlatch = val;
                    self.soundlatch_pending = true;
                }
                0x1801 => self.back_color = val,
                0x1802 => self.write_vidctrl(val),
                0x1C00..=0x1C02 => self.last_colors[usize::from(addr - 0x1C00)] = val,
                0x1C04..=0x1C07 => self.track_scroll[usize::from(addr - 0x1C04)] = val,
                _ => {}
            },
            LassoVariant::Pinbo => match addr {
                0x0000..=0x03FF => self.work_ram[usize::from(addr)] = val,
                0x0400..=0x07FF => self.videoram[usize::from(addr - 0x0400)] = val,
                0x0800..=0x0BFF => self.colorram[usize::from(addr - 0x0800)] = val,
                0x1000..=0x10FF => self.spriteram[usize::from(addr - 0x1000)] = val,
                0x1800 => {
                    self.soundlatch = val;
                    self.soundlatch_pending = true;
                }
                0x1801 => self.back_color = val,
                0x1802 => self.write_vidctrl(val),
                _ => {}
            },
        }
    }

    fn audio6502_read(&mut self, addr: u16, sn_clock: u64) -> u8 {
        match addr {
            0x0000..=0x01FF => self.audio_ram[usize::from(addr)],
            0xB004 => {
                let r0 = u8::from(sn_clock >= self.sn_ready_at[0]);
                let r1 = u8::from(sn_clock >= self.sn_ready_at[1]);
                r0 | (r1 << 1)
            }
            0xB005 => {
                self.soundlatch_pending = false;
                self.soundlatch
            }
            _ => match self.variant {
                LassoVariant::Lasso => match addr {
                    0x5000..=0x7FFF => {
                        self.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
                    }
                    0xF000..=0xFFFF => {
                        let idx = 0x7000 + usize::from(addr - 0xF000);
                        self.audio_rom.get(idx).copied().unwrap_or(0xFF)
                    }
                    _ => 0xFF,
                },
                LassoVariant::Chameleo => match addr {
                    0x1000..=0x1FFF | 0x6000..=0x7FFF => {
                        self.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
                    }
                    0xF000..=0xFFFF => {
                        let idx = 0x7000 + usize::from(addr - 0xF000);
                        self.audio_rom.get(idx).copied().unwrap_or(0xFF)
                    }
                    _ => 0xFF,
                },
                LassoVariant::Wwjgtin => match addr {
                    0x4000..=0x7FFF | 0xC000..=0xFFFF => {
                        let idx = 0x4000 | usize::from(addr & 0x3FFF);
                        self.audio_rom.get(idx).copied().unwrap_or(0xFF)
                    }
                    _ => 0xFF,
                },
                LassoVariant::Pinbo => 0xFF,
            },
        }
    }

    fn audio6502_write(&mut self, addr: u16, val: u8, sn_clock: u64) {
        match addr {
            0x0000..=0x01FF => self.audio_ram[usize::from(addr)] = val,
            0xB000 => self.chip_data = val,
            0xB001 => {
                // Bit-reversed byte written to selected SN76489 chip(s) (active-low bits 0, 1).
                let byte = self.chip_data.reverse_bits();
                for (i, (sn, ready_at)) in
                    self.sn.iter_mut().zip(self.sn_ready_at.iter_mut()).enumerate()
                {
                    if (val & (1 << i)) == 0 {
                        let wait = sn.write(byte, sn_clock);
                        *ready_at = sn_clock.saturating_add(u64::from(wait));
                    }
                }
            }
            _ => {}
        }
    }

    fn blitter_read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x07FF => self.share1[usize::from(addr)],
            0x2000..=0x3FFF => self.bitmap_ram[usize::from(addr - 0x2000)],
            0x8000..=0xFFFF => {
                let idx = 0x8000 | usize::from(addr & 0x0FFF);
                self.blitter_rom.get(idx).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn blitter_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x07FF => self.share1[usize::from(addr)] = val,
            0x2000..=0x3FFF => self.bitmap_ram[usize::from(addr - 0x2000)] = val,
            _ => {}
        }
    }

    /// Advances both Pinbo AY-3-8910 chips to `z80_at` at native step rate (`187.5 kHz`),
    /// averaging 4 steps per emitted `46.875 kHz` sample to avoid aliasing.
    fn catch_up_pinbo_ay(&mut self, z80_at: u64) {
        if z80_at <= self.pinbo_last_z80_cycle {
            return;
        }
        let dz = z80_at - self.pinbo_last_z80_cycle;
        self.pinbo_last_z80_cycle = z80_at;

        let total = self.pinbo_z80_rem + dz;
        let steps = total / PINBO_Z80_PER_AY_STEP;
        self.pinbo_z80_rem = total % PINBO_Z80_PER_AY_STEP;

        for _ in 0..steps {
            self.ay[0].clock_many(u32::from(AY_CLOCKS_PER_STEP));
            self.ay[1].clock_many(u32::from(AY_CLOCKS_PER_STEP));
            if self.render_audio {
                let sum = self.ay[0].output() + self.ay[1].output();
                self.pinbo_ay_step_acc += sum;
                self.pinbo_ay_step_cnt += 1;
                if self.pinbo_ay_step_cnt >= PINBO_AY_STEPS_PER_SAMPLE {
                    let avg = self.pinbo_ay_step_acc / f32::from(PINBO_AY_STEPS_PER_SAMPLE);
                    let pcm = (avg * 5_000.0) as i16;
                    self.ay_mono_buf.push(pcm);
                    self.pinbo_ay_step_acc = 0.0;
                    self.pinbo_ay_step_cnt = 0;
                }
            }
        }
    }
}

struct MainBus6502<'a>(&'a mut LassoState);

impl Bus6502 for MainBus6502<'_> {
    fn read(&mut self, address: u16) -> u8 {
        self.0.main_read(address)
    }

    fn write(&mut self, address: u16, value: u8) {
        self.0.main_write(address, value);
    }

    fn nmi(&mut self) -> bool {
        self.0.main_nmi_line
    }

    fn irq(&mut self) -> bool {
        self.0.main_irq_pending
    }
}

struct AudioBus6502<'a> {
    state: &'a mut LassoState,
    sn_clock: u64,
}

impl Bus6502 for AudioBus6502<'_> {
    fn read(&mut self, address: u16) -> u8 {
        // Each 6502 bus cycle equals 4 SN76489 input clocks on all 6502 variants.
        let v = self.state.audio6502_read(address, self.sn_clock);
        self.sn_clock = self.sn_clock.saturating_add(4);
        v
    }

    fn write(&mut self, address: u16, value: u8) {
        self.state.audio6502_write(address, value, self.sn_clock);
        self.sn_clock = self.sn_clock.saturating_add(4);
    }

    fn irq(&mut self) -> bool {
        self.state.soundlatch_pending
    }
}

struct BlitterBus6502<'a>(&'a mut LassoState);

impl Bus6502 for BlitterBus6502<'_> {
    fn read(&mut self, address: u16) -> u8 {
        self.0.blitter_read(address)
    }

    fn write(&mut self, address: u16, value: u8) {
        self.0.blitter_write(address, value);
    }
}

struct PinboZ80Bus<'a>(&'a mut LassoState);

impl Z80Bus for PinboZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x1FFF => self.0.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xF000..=0xFFFF => self.0.audio_ram[usize::from(address - 0xF000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if address >= 0xF000 {
            self.0.audio_ram[usize::from(address - 0xF000)] = value;
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match port & 0xFF {
            0x02 => {
                self.0.catch_up_pinbo_ay(at);
                self.0.ay[0].read(self.0.ay_addr[0])
            }
            0x06 => {
                self.0.catch_up_pinbo_ay(at);
                self.0.ay[1].read(self.0.ay_addr[1])
            }
            0x08 => {
                self.0.soundlatch_pending = false;
                self.0.soundlatch
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port & 0xFF {
            0x00 => self.0.ay_addr[0] = value & 0x0F,
            0x01 => {
                self.0.catch_up_pinbo_ay(at);
                self.0.ay[0].write(self.0.ay_addr[0], value);
            }
            0x04 => self.0.ay_addr[1] = value & 0x0F,
            0x05 => {
                self.0.catch_up_pinbo_ay(at);
                self.0.ay[1].write(self.0.ay_addr[1], value);
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.soundlatch_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.soundlatch_pending { at } else { u64::MAX }
    }
}

/// Complete SNK / Jaleco Lasso arcade board driver.
pub struct LassoBoard {
    main_cpu: Cpu6502,
    audio_cpu_6502: Cpu6502,
    blitter_cpu: Cpu6502,
    audio_cpu_z80: Z80Cpu,
    state: LassoState,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl LassoBoard {
    /// Creates a new Lasso-family board from a validated ROM set and configuration.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let state = LassoState::new(rom_set, *config)?;
        let mut board = Self {
            main_cpu: Cpu6502::new(Cpu6502Variant::Nmos),
            audio_cpu_6502: Cpu6502::new(Cpu6502Variant::Nmos),
            blitter_cpu: Cpu6502::new(Cpu6502Variant::Nmos),
            audio_cpu_z80: crate::z80::power_on(),
            state,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        board.reset();
        Ok(board)
    }

    fn put_pen(&mut self, x: usize, y: usize, pen: usize) {
        let color = self.state.palette_rgba[pen % self.state.palette_rgba.len()];
        let idx = (y * (SCREEN_W as usize) + x) * 4;
        self.fb.rgba_mut()[idx..idx + 4].copy_from_slice(&color);
    }

    fn render_bg_tilemap(&mut self) {
        let num_tiles = self.state.chars.len() / 64;
        if num_tiles == 0 {
            return;
        }
        let flip_x = (self.state.vidctrl & 0x01) != 0;
        let flip_y = (self.state.vidctrl & 0x02) != 0;
        let color_shift = if self.state.variant == LassoVariant::Pinbo { 3 } else { 2 };

        for fb_y in 0..SCREEN_H as usize {
            let sy = if flip_y { 255 - (fb_y + VIS_Y0 as usize) } else { fb_y + VIS_Y0 as usize };
            let tile_row = sy >> 3;
            let py = sy & 7;

            for fb_x in 0..SCREEN_W as usize {
                let sx = if flip_x { 255 - fb_x } else { fb_x };
                let tile_col = sx >> 3;
                let px = sx & 7;
                let idx = (tile_row << 5) | tile_col;
                let raw_code = usize::from(self.state.videoram[idx]);
                let raw_color = usize::from(self.state.colorram[idx]);

                let code = if self.state.variant == LassoVariant::Pinbo {
                    (raw_code + ((raw_color & 0x30) << 4)) % num_tiles
                } else {
                    (raw_code | (usize::from(self.state.gfxbank) << 8)) % num_tiles
                };
                let pen = self.state.chars[code * 64 + py * 8 + px];
                if pen != 0 {
                    let color = raw_color & 0x0F;
                    self.put_pen(fb_x, fb_y, (color << color_shift) + usize::from(pen));
                }
            }
        }
    }

    fn render_wwjgtin_track(&mut self) {
        let num_tiles = self.state.track_tiles.len() / 256;
        if (self.state.vidctrl & 0x08) == 0
            || num_tiles == 0
            || self.state.track_map_rom.len() < 0x4000
        {
            self.fb.clear([0, 0, 0, 0xFF]);
            return;
        }

        let flip_x = (self.state.vidctrl & 0x01) != 0;
        let flip_y = (self.state.vidctrl & 0x02) != 0;
        let scrollx =
            usize::from(self.state.track_scroll[0]) + usize::from(self.state.track_scroll[1]) * 256;
        let scrolly =
            usize::from(self.state.track_scroll[2]) + usize::from(self.state.track_scroll[3]) * 256;

        for fb_y in 0..SCREEN_H as usize {
            let screen_y =
                if flip_y { 255 - (fb_y + VIS_Y0 as usize) } else { fb_y + VIS_Y0 as usize };
            let map_y = (screen_y + scrolly) & 0x3FF;
            let tile_row = map_y >> 4;
            let py = map_y & 0x0F;

            for fb_x in 0..SCREEN_W as usize {
                let screen_x = if flip_x { 255 - fb_x } else { fb_x };
                let map_x = (screen_x + scrollx) & 0x7FF;
                let tile_col = map_x >> 4;
                let px = map_x & 0x0F;

                let tile_idx = (tile_row << 7) | tile_col;
                let code = usize::from(self.state.track_map_rom[tile_idx]) % num_tiles;
                let color = usize::from(self.state.track_map_rom[tile_idx + 0x2000] & 0x0F);
                let pixel = usize::from(self.state.track_tiles[code * 256 + py * 16 + px]);
                let pal_idx = usize::from(self.state.track_ctab[(color << 4) | (pixel & 0x0F)]);
                self.put_pen(fb_x, fb_y, pal_idx);
            }
        }
    }

    fn render_lasso_layer(&mut self) {
        let flip_x = (self.state.vidctrl & 0x01) != 0;
        let flip_y = (self.state.vidctrl & 0x02) != 0;
        let color = self.state.palette_rgba[0x3F];

        for offs in 0..0x2000usize {
            let mut y = (offs >> 5) as u8;
            if flip_y {
                y = !y;
            }
            let yi = i32::from(y);
            if !(VIS_Y0..VIS_Y0 + SCREEN_H as i32).contains(&yi) {
                continue;
            }
            let fb_y = (yi - VIS_Y0) as usize;
            let mut x = ((offs & 0x1F) << 3) as u8;
            let mut data = self.state.bitmap_ram[offs];
            if flip_x {
                x = !x;
            }
            for _ in 0..8 {
                if (data & 0x80) != 0 {
                    let idx = (fb_y * (SCREEN_W as usize) + usize::from(x)) * 4;
                    self.fb.rgba_mut()[idx..idx + 4].copy_from_slice(&color);
                }
                x = if flip_x { x.wrapping_sub(1) } else { x.wrapping_add(1) };
                data <<= 1;
            }
        }
    }

    fn render_sprites(&mut self, reverse: bool) {
        let num_sprites = self.state.sprites.len() / 256;
        if num_sprites == 0 {
            return;
        }
        let len = self.state.variant.spriteram_len();
        let flip_screen_x = (self.state.vidctrl & 0x01) != 0;
        let flip_screen_y = (self.state.vidctrl & 0x02) != 0;
        let color_shift = if self.state.variant == LassoVariant::Pinbo { 3 } else { 2 };

        let count = len / 4;
        for step in 0..count {
            let offs = if reverse { step * 4 } else { (count - 1 - step) * 4 };
            let s0 = self.state.spriteram[offs];
            let s1 = self.state.spriteram[offs + 1];
            let s2 = self.state.spriteram[offs + 2];
            let s3 = self.state.spriteram[offs + 3];

            let mut sx = i32::from(s3);
            let mut sy = i32::from(s0);
            let mut flipx = (s1 & 0x40) != 0;
            let mut flipy = (s1 & 0x80) != 0;

            if flip_screen_x {
                sx = 240 - sx;
                flipx = !flipx;
            }
            if flip_screen_y {
                flipy = !flipy;
            } else {
                sy = 240 - sy;
            }

            let code =
                (usize::from(s1 & 0x3F) | (usize::from(self.state.gfxbank) << 6)) % num_sprites;
            let color = usize::from(s2 & 0x0F);
            let wrap_dx = if flip_screen_x { 256 } else { -256 };

            for base_x in [sx, sx + wrap_dx] {
                for ty in 0..16i32 {
                    let py = sy + ty;
                    if !(VIS_Y0..VIS_Y0 + SCREEN_H as i32).contains(&py) {
                        continue;
                    }
                    let fb_y = (py - VIS_Y0) as usize;
                    let src_y = if flipy { 15 - ty } else { ty } as usize;
                    let src_row = code * 256 + src_y * 16;

                    for tx in 0..16i32 {
                        let px = base_x + tx;
                        if !(0..SCREEN_W as i32).contains(&px) {
                            continue;
                        }
                        let src_x = if flipx { 15 - tx } else { tx } as usize;
                        let pen = self.state.sprites[src_row + src_x];
                        if pen != 0 {
                            self.put_pen(
                                px as usize,
                                fb_y,
                                (color << color_shift) + usize::from(pen),
                            );
                        }
                    }
                }
            }
        }
    }

    fn render_frame(&mut self) {
        match self.state.variant {
            LassoVariant::Lasso => {
                let bg = decode_bbgggrrr(self.state.back_color);
                self.state.palette_rgba[0] = bg;
                self.fb.clear(bg);
                self.render_bg_tilemap();
                self.render_lasso_layer();
                self.render_sprites(false);
            }
            LassoVariant::Chameleo => {
                let bg = decode_bbgggrrr(self.state.back_color);
                self.state.palette_rgba[0] = bg;
                self.fb.clear(bg);
                self.render_bg_tilemap();
                self.render_sprites(false);
            }
            LassoVariant::Wwjgtin => {
                self.state.palette_rgba[0] = decode_bbgggrrr(self.state.back_color);
                for (i, &c) in self.state.last_colors.iter().enumerate() {
                    self.state.palette_rgba[0x3D + i] = decode_bbgggrrr(c);
                }
                self.render_wwjgtin_track();
                self.render_sprites(true);
                self.render_bg_tilemap();
            }
            LassoVariant::Pinbo => {
                let bc = self.state.back_color;
                let bg = pal4_rgba(bc & 0x07, (bc >> 3) & 0x07, (bc >> 4) & 0x0C);
                self.state.palette_rgba[0] = bg;
                self.fb.clear(bg);
                self.render_bg_tilemap();
                self.render_sprites(false);
            }
        }
    }
}

impl ArcadeDriver for LassoBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.state.rom_set
    }

    fn hardware_summary(&self) -> String {
        match self.state.variant {
            LassoVariant::Lasso => {
                "SNK Lasso: 3x MOS 6502 @ 705.6 kHz, 2x SN76489 @ 2.82 MHz, 256x224 Rotate90 @ 61 Hz"
                    .to_owned()
            }
            LassoVariant::Chameleo => {
                "Jaleco Chameleon: 2x MOS 6502 @ 750 kHz, 2x SN76489 @ 3 MHz, 256x224 @ 59 Hz"
                    .to_owned()
            }
            LassoVariant::Wwjgtin => format!(
                "Jaleco Wai Wai Jockey ({}): 2x MOS 6502 @ 750 kHz, 2x SN76489 @ 3 MHz, 256x224 @ 59 Hz",
                self.state.rom_set.shortname
            ),
            LassoVariant::Pinbo => format!(
                "Jaleco Pinbo ({}): MOS 6502 @ 750 kHz, Z80 @ 3 MHz, 2x AY-3-8910 @ 1.5 MHz, 256x224 Rotate90 @ 59 Hz",
                self.state.rom_set.shortname
            ),
        }
    }

    fn reset(&mut self) {
        self.state.reset();
        self.main_cpu = Cpu6502::new(Cpu6502Variant::Nmos);
        self.audio_cpu_6502 = Cpu6502::new(Cpu6502Variant::Nmos);
        self.blitter_cpu = Cpu6502::new(Cpu6502Variant::Nmos);
        self.audio_cpu_z80.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio = render_audio;
        self.state.ay_mono_buf.clear();

        // Coin insertion drives main 6502 /NMI (edge-triggered inside forge-6502).
        self.state.main_nmi_line = input.pads[0].has(ArcadePad::COIN)
            || input.pads[1].has(ArcadePad::COIN)
            || input.pads[0].has(ArcadePad::SERVICE);

        let refresh_hz = self.state.variant.refresh_hz();
        self.state.sample_frac += u64::from(DEFAULT_SAMPLE_RATE);
        let out_frames = ((self.state.sample_frac / refresh_hz) as usize).max(1);
        self.state.sample_frac %= refresh_hz;

        let speed_pct = u64::from(self.state.config.cpu_speed_percent.clamp(50, 400));
        let main_frame_cycles = ((self.state.variant.main_cpu_hz() / refresh_hz) * speed_pct) / 100;
        let audio_6502_frame_cycles = self.state.variant.main_cpu_hz() / refresh_hz;
        let z80_frame_cycles = PINBO_Z80_HZ / refresh_hz;

        let main_start = self.main_cpu.cycles();
        let audio6502_start = self.audio_cpu_6502.cycles();
        let blitter_start = self.blitter_cpu.cycles();
        let z80_start = self.audio_cpu_z80.cycles();

        for s in 0..SLICES_PER_FRAME {
            let main_target = main_start + ((s + 1) * main_frame_cycles) / SLICES_PER_FRAME;
            {
                let mut bus = MainBus6502(&mut self.state);
                while self.main_cpu.cycles() < main_target {
                    self.main_cpu.step(&mut bus);
                }
            }

            if self.state.variant == LassoVariant::Lasso {
                let blitter_target =
                    blitter_start + ((s + 1) * audio_6502_frame_cycles) / SLICES_PER_FRAME;
                let mut bus = BlitterBus6502(&mut self.state);
                while self.blitter_cpu.cycles() < blitter_target {
                    self.blitter_cpu.step(&mut bus);
                }
            }

            if self.state.variant == LassoVariant::Pinbo {
                let z80_target = z80_start + ((s + 1) * z80_frame_cycles) / SLICES_PER_FRAME;
                {
                    let mut bus = PinboZ80Bus(&mut self.state);
                    self.audio_cpu_z80.run(&mut bus, z80_target);
                }
                self.state.catch_up_pinbo_ay(self.audio_cpu_z80.cycles());
            } else {
                let audio_target =
                    audio6502_start + ((s + 1) * audio_6502_frame_cycles) / SLICES_PER_FRAME;
                let sn_clock_start = self.audio_cpu_6502.cycles() * 4;
                let mut bus = AudioBus6502 { state: &mut self.state, sn_clock: sn_clock_start };
                while self.audio_cpu_6502.cycles() < audio_target {
                    self.audio_cpu_6502.step(&mut bus);
                }
            }
        }

        // VBlank IRQ (HOLD_LINE, cleared on 6502 IRQ vector fetch).
        self.state.main_irq_pending = true;

        if self.state.variant == LassoVariant::Pinbo {
            if render_audio {
                self.mixer.begin_frame(out_frames);
                self.mixer.mix_resampled_mono(&self.state.ay_mono_buf, route(0.50, ssg(5_000.0)));
                let _ = self.mixer.finish_frame(false);
            }
        } else {
            let sn_end = self.audio_cpu_6502.cycles() * 4;
            self.state.sn[0].run_to(sn_end);
            self.state.sn[1].run_to(sn_end);
            if render_audio {
                self.mixer.begin_frame(out_frames);
                self.mixer.mix_resampled_stereo(self.state.sn[0].samples(), route(0.50, SN76489));
                self.mixer.mix_resampled_stereo(self.state.sn[1].samples(), route(0.50, SN76489));
                let _ = self.mixer.finish_frame(false);
            }
            self.state.sn[0].clear();
            self.state.sn[1].clear();
        }

        if render_video {
            self.render_frame();
        }
        self.state.frame_count += 1;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        30
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"LASS", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu_6502.state(io);
            self.blitter_cpu.state(io);
            self.audio_cpu_z80.state(io);
            self.state.work_ram.state(io);
            self.state.extra_ram_c.state(io);
            self.state.extra_ram_10.state(io);
            self.state.videoram.state(io);
            self.state.colorram.state(io);
            self.state.spriteram.state(io);
            self.state.share1.state(io);
            self.state.bitmap_ram.state(io);
            self.state.back_color.state(io);
            self.state.vidctrl.state(io);
            self.state.gfxbank.state(io);
            self.state.last_colors.state(io);
            self.state.track_scroll.state(io);
            self.state.main_irq_pending.state(io);
            self.state.main_nmi_line.state(io);
            self.state.soundlatch.state(io);
            self.state.soundlatch_pending.state(io);
            self.state.audio_ram.state(io);
            self.state.chip_data.state(io);
            self.state.sn[0].state(io);
            self.state.sn[1].state(io);
            self.state.sn_ready_at.state(io);
            self.state.ay[0].state(io);
            self.state.ay[1].state(io);
            self.state.ay_addr.state(io);
            self.state.pinbo_last_z80_cycle.state(io);
            self.state.pinbo_z80_rem.state(io);
            self.state.pinbo_ay_step_acc.state(io);
            self.state.pinbo_ay_step_cnt.state(io);
            self.state.sample_frac.state(io);
            self.state.frame_count.state(io);
            self.mixer.state(io);
            if io.loading() {
                self.state.init_palette();
            }
        });
    }
}

/// Constructs a Lasso board driver instance.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(LassoBoard::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::namco_snk::snk_mod::lasso_roms;

    #[test]
    fn rom_manifest_contains_all_seven_sets_across_four_hardware_variants() {
        assert_eq!(lasso_roms::ROM_SETS.len(), 7);
        let names: Vec<&str> = lasso_roms::ROM_SETS.iter().map(|s| s.shortname).collect();
        assert_eq!(
            names,
            vec!["lasso", "chameleo", "wwjgtin", "photof", "pinbo", "pinboa", "pinbos"]
        );
        for desc in lasso_roms::ROM_SETS {
            assert_eq!(desc.driver_id, DRIVER_ID);
        }
        assert_eq!(LassoVariant::from_shortname("lasso"), LassoVariant::Lasso);
        assert_eq!(LassoVariant::from_shortname("chameleo"), LassoVariant::Chameleo);
        assert_eq!(LassoVariant::from_shortname("wwjgtin"), LassoVariant::Wwjgtin);
        assert_eq!(LassoVariant::from_shortname("photof"), LassoVariant::Wwjgtin);
        assert_eq!(LassoVariant::from_shortname("pinbo"), LassoVariant::Pinbo);
        assert_eq!(LassoVariant::from_shortname("pinboa"), LassoVariant::Pinbo);
        assert_eq!(LassoVariant::from_shortname("pinbos"), LassoVariant::Pinbo);
    }

    #[test]
    fn bbgggrrr_palette_decoder_matches_resistor_weights() {
        assert_eq!(decode_bbgggrrr(0x00), [0x00, 0x00, 0x00, 0xFF]);
        assert_eq!(decode_bbgggrrr(0xFF), [0xFF, 0xFF, 0xFF, 0xFF]);
        assert_eq!(decode_bbgggrrr(0x07), [0xFF, 0x00, 0x00, 0xFF]);
        assert_eq!(decode_bbgggrrr(0x38), [0x00, 0xFF, 0x00, 0xFF]);
        assert_eq!(decode_bbgggrrr(0xC0), [0x00, 0x00, 0xFF, 0xFF]);
    }

    #[test]
    fn gfx1_rearranger_maps_lasso_and_chameleo_chunks_to_planar_banks() {
        let mut raw = vec![0u8; 0x4000];
        for chunk in 0..8 {
            raw[chunk * 0x800] = (chunk + 1) as u8;
        }
        let lasso = rearrange_gfx1(LassoVariant::Lasso, &raw);
        assert_eq!(lasso[0x0000], 1);
        assert_eq!(lasso[0x1000], 2);
        assert_eq!(lasso[0x0800], 3);
        assert_eq!(lasso[0x1800], 4);
        assert_eq!(lasso[0x2000], 5);
        assert_eq!(lasso[0x3000], 6);

        let chameleo = rearrange_gfx1(LassoVariant::Chameleo, &raw);
        assert_eq!(chameleo[0x0800], 1);
        assert_eq!(chameleo[0x1800], 2);
        assert_eq!(chameleo[0x0000], 3);
        assert_eq!(chameleo[0x1000], 4);
    }

    #[test]
    fn wwjgtin_track_palette_table_maps_pen_zero_to_background() {
        let ctab = build_wwjgtin_track_ctab();
        assert_eq!(ctab[0x00], 0);
        assert_eq!(ctab[0x10], 0);
        assert_eq!(ctab[0x11], 5);
        assert_eq!(ctab[0xF3], 0x3F);
    }

    #[test]
    fn sound_latch_and_chip_bit_reversal_match_sn76489_wiring() {
        // MAME bitswap<8>(data, 0,1,2,3,4,5,6,7) equals u8::reverse_bits().
        assert_eq!(0x01u8.reverse_bits(), 0x80);
        assert_eq!(0x85u8.reverse_bits(), 0xA1);
    }
}
