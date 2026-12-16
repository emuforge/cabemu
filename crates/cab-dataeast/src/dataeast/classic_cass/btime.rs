//! Classic Data East Burger Time (`btime`) arcade board family driver.
//!
//! Covers all 16 sets present in the ROM library from audited MAME `mame0289`
//! (`src/mame/dataeast/btime.cpp`, `deco222.cpp`, `decocpu7.cpp`, `BSD-3-Clause`):
//! - Burger Time (`btime`, `btime2`, `btime3`, `btimem`): DECO CPU-7 @ 1.5 MHz,
//!   6502 @ 500 kHz, 2x AY-3-8910 @ 1.5 MHz, dynamic 16-color palette RAM, scrolled BG.
//! - Lock'n'Chase (`lnc`) and Minky Monkey (`mmonkey`, `mmonkeyj`): DECO C10707 @ 1.5 MHz,
//!   6502 @ 500 kHz, 2x AY-3-8910 @ 1.5 MHz, 8-color PROM, Minky Monkey protection.
//! - Burnin' Rubber / Bump 'n' Jump (`brubber`, `bnj`): DECO C10707 @ 750 kHz,
//!   6502 @ 500 kHz, 2x AY-3-8910 @ 1.5 MHz, 512x256 scrolled BG RAM, char priority.
//! - Zoar (`zoar`): DECO CPU-7 @ 1.5 MHz, 6502 @ 500 kHz, 2x AY-3-8910 @ 3 MHz,
//!   64-color PROMs, dedicated sprite ROMs (`gfx3`), scrolled BG map.
//! - Disco No.1 (`disco`, `discof`): DECO CPU-7 @ 750 kHz, 6502 @ 500 kHz,
//!   2x AY-3-8910 @ 1.5 MHz, 24 KiB dynamic character/sprite RAM, 32-color PROM.
//! - Dommy (`dommy`), Scrambled Egg / Eggs (`scregg`, `eggs`), Rock Duck (`rockduck`):
//!   MOS 6502 @ 1.5 MHz, direct-mapped dual AY-3-8910 @ 1.5 MHz, 8-color PROM.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::Framebuffer;
use forge_6502::{Bus as Bus6502, Cpu as Cpu6502, Variant as Cpu6502Variant};
use forge_deco16::{
    Bus as Deco16Bus, Config as Deco16Config, Cpu as Deco16Cpu, DecryptorConfig,
    apply_bit_permutation,
};
use forge_state::{StateIo, Stateful};

use super::btime_roms::ROM_SETS;
use super::sound::{DualAySynth, decode_bbgggrrr, decode_bgr233_inverted, decode_lnc_prom};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for the classic Data East Burger Time hardware family.
pub const DRIVER_ID: &str = "btime";

const TOTAL_LINES: u32 = 272;
const VIS_Y0: usize = 8;
const VIS_H: usize = 240;
const REFRESH_HZ_MILLI: u64 = 57_445; // 6_000_000 / (384 * 272) = 57.4449 Hz

/// DECO CPU-7 opcode bit permutation matching `bitswap<8>(res, 6, 5, 3, 4, 2, 7, 1, 0)`.
const CPU7_BIT_MAP: [u8; 8] = [0, 1, 7, 2, 4, 3, 5, 6];

/// Hardware sub-variant within the `btime` board family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BtimeVariant {
    /// Burger Time (`btime`, `btime2`, `btime3`, `btimem`).
    Btime,
    /// Lock'n'Chase (`lnc`).
    Lnc,
    /// Minky Monkey (`mmonkey`, `mmonkeyj`).
    Mmonkey,
    /// Burnin' Rubber / Bump 'n' Jump (`brubber`, `bnj`).
    Bnj,
    /// Zoar (`zoar`).
    Zoar,
    /// Disco No.1 (`disco`, `discof`).
    Disco,
    /// Dommy (`dommy`).
    Dommy,
    /// Scrambled Egg / Eggs / Rock Duck (`scregg`, `eggs`, `rockduck`).
    Scregg,
}

impl BtimeVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "lnc" => Self::Lnc,
            "mmonkey" | "mmonkeyj" => Self::Mmonkey,
            "brubber" | "bnj" => Self::Bnj,
            "zoar" => Self::Zoar,
            "disco" | "discof" => Self::Disco,
            "dommy" => Self::Dommy,
            "scregg" | "eggs" | "rockduck" => Self::Scregg,
            _ => Self::Btime,
        }
    }

    const fn uses_cpu7(self) -> bool {
        matches!(self, Self::Btime | Self::Zoar | Self::Disco)
    }

    const fn uses_deco222(self) -> bool {
        matches!(self, Self::Lnc | Self::Mmonkey | Self::Bnj)
    }

    const fn has_audio_cpu(self) -> bool {
        !matches!(self, Self::Dommy | Self::Scregg)
    }

    const fn audio_nmi_via_ay(self) -> bool {
        matches!(self, Self::Lnc | Self::Mmonkey | Self::Zoar | Self::Disco)
    }

    const fn main_cycles_per_line(self) -> u32 {
        match self {
            Self::Bnj | Self::Disco => 48, // 750 kHz = 6 MHz / 8, 384 / 8 = 48
            _ => 96,                       // 1.5 MHz = 6 MHz / 4, 384 / 4 = 96
        }
    }

    const fn main_cpu_hz(self) -> u64 {
        match self {
            Self::Bnj | Self::Disco => 750_000,
            _ => 1_500_000,
        }
    }

    const fn ay_clock_hz(self) -> u64 {
        match self {
            Self::Zoar => 3_000_000,
            _ => 1_500_000,
        }
    }

    const fn ay_clocks_per_line(self) -> u64 {
        match self {
            Self::Zoar => 192, // 3 MHz = 6 MHz / 2, 384 / 2 = 192
            _ => 96,           // 1.5 MHz = 6 MHz / 4, 384 / 4 = 96
        }
    }

    const fn vis_x0(self) -> usize {
        match self {
            Self::Bnj | Self::Zoar => 0,
            _ => 8,
        }
    }

    const fn vis_width(self) -> u32 {
        match self {
            Self::Bnj | Self::Zoar => 256,
            _ => 240,
        }
    }
}

/// Decodes 8x8 3bpp planar tiles (`gfx_8x8x3_planar`, planes `{2/3, 1/3, 0/3}`).
fn decode_chars_8x8x3(raw: &[u8]) -> Vec<u8> {
    let plane_len = raw.len() / 3;
    let num_tiles = plane_len / 8;
    let mut out = vec![0u8; num_tiles * 64];
    for t in 0..num_tiles {
        for y in 0..8 {
            let b2 = raw[2 * plane_len + t * 8 + y];
            let b1 = raw[plane_len + t * 8 + y];
            let b0 = raw[t * 8 + y];
            let dst = t * 64 + y * 8;
            for x in 0..8 {
                let shift = 7 - x;
                out[dst + x] =
                    (((b2 >> shift) & 1) << 2) | (((b1 >> shift) & 1) << 1) | ((b0 >> shift) & 1);
            }
        }
    }
    out
}

/// Decodes 16x16 3bpp planar tiles/sprites (`tile16layout`).
fn decode_tiles_16x16x3(raw: &[u8]) -> Vec<u8> {
    let plane_len = raw.len() / 3;
    let num_tiles = plane_len / 32;
    let mut out = vec![0u8; num_tiles * 256];
    for t in 0..num_tiles {
        for y in 0..16 {
            let dst = t * 256 + y * 16;
            // Left 8 pixels come from +16+y, right 8 pixels come from +0+y.
            for half in 0..2 {
                let byte_off = t * 32 + (if half == 0 { 16 } else { 0 }) + y;
                let b2 = raw[2 * plane_len + byte_off];
                let b1 = raw[plane_len + byte_off];
                let b0 = raw[byte_off];
                for x in 0..8 {
                    let shift = 7 - x;
                    out[dst + half * 8 + x] = (((b2 >> shift) & 1) << 2)
                        | (((b1 >> shift) & 1) << 1)
                        | ((b0 >> shift) & 1);
                }
            }
        }
    }
    out
}

/// Decodes 16x16 3bpp `bnj_tile16layout` background tiles.
fn decode_bnj_bg_16x16(raw: &[u8]) -> Vec<u8> {
    let half_len = raw.len() / 2;
    let num_tiles = half_len / 64;
    let mut out = vec![0u8; num_tiles * 256];
    for t in 0..num_tiles {
        for y in 0..16 {
            let dst = t * 256 + y * 16;
            for group in 0..4 {
                let col_group = 3 - group;
                let byte_off = t * 64 + col_group * 16 + y;
                let hi_byte = raw[half_len + byte_off];
                let lo_byte = raw[byte_off];
                for bit in 0..4 {
                    let p2 = (hi_byte >> (3 - bit)) & 1;
                    let p1 = (lo_byte >> (7 - bit)) & 1;
                    let p0 = (lo_byte >> (3 - bit)) & 1;
                    out[dst + group * 4 + bit] = (p2 << 2) | (p1 << 1) | p0;
                }
            }
        }
    }
    out
}

/// Returns a single pixel from dynamic 24 KiB `disco_charram` (8x8 char).
#[inline]
fn disco_char_pixel(charram: &[u8], code: usize, x: usize, y: usize) -> u8 {
    let off = (code & 0x3FF) * 8 + y;
    let shift = 7 - x;
    let p2 = (charram[0x4000 + off] >> shift) & 1;
    let p1 = (charram[0x2000 + off] >> shift) & 1;
    let p0 = (charram[off] >> shift) & 1;
    (p2 << 2) | (p1 << 1) | p0
}

/// Returns a single pixel from dynamic 24 KiB `disco_charram` (16x16 sprite).
#[inline]
fn disco_sprite_pixel(charram: &[u8], code: usize, x: usize, y: usize) -> u8 {
    let off = (code & 0xFF) * 32 + (if x < 8 { 16 } else { 0 }) + y;
    let shift = 7 - (x & 7);
    let p2 = (charram[0x4000 + off] >> shift) & 1;
    let p1 = (charram[0x2000 + off] >> shift) & 1;
    let p0 = (charram[off] >> shift) & 1;
    (p2 << 2) | (p1 << 1) | p0
}

/// Swaps X and Y tile coordinates for mirrored video/color RAM ports.
#[inline]
const fn mirror_xy(offset: usize) -> usize {
    let x = offset / 32;
    let y = offset % 32;
    32 * y + x
}

/// Classic Data East Burger Time family arcade board state.
pub struct BtimeBoard {
    desc: &'static RomSetDesc,
    variant: BtimeVariant,

    // Static ROMs and pre-decoded graphics
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    bg_map: Vec<u8>,
    chars: Vec<u8>,
    sprites: Vec<u8>,
    bg_tiles: Vec<u8>,
    num_chars: usize,
    num_sprites: usize,
    num_bg_tiles: usize,
    prom_palette: [[u8; 4]; 64],
    has_prom: bool,

    // Sound
    synth: DualAySynth,

    // Board RAM
    work_ram: Vec<u8>,
    videoram: [u8; 0x400],
    colorram: [u8; 0x400],
    bnj_bgram: [u8; 0x400],
    disco_charram: Vec<u8>,
    disco_spriteram: [u8; 0x20],
    palette_ram: [u8; 0x10],
    zoar_scrollram: [u8; 4],
    mmonkey_ram: [u8; 0x1000],

    // Video & protection latches
    palette_rgba: [[u8; 4]; 64],
    flip_screen: bool,
    btime_palette: u8,
    lnc_charbank: u8,
    bnj_scroll: [u8; 2],
    prot_command: u8,
    prot_status: u8,
    prot_value: u8,
    prot_ret: u8,

    // Interrupts, CPU-7 latch, sound latch, and timing
    cpu7_had_written: bool,
    main_irq_hold: bool,
    main_irq_line: bool,
    main_nmi_line: bool,
    prev_coin1: bool,
    prev_coin2: bool,
    sound_latch: u8,
    audio_irq: bool,
    audio_nmi_enable: bool,
    audio_nmi_clk: bool,
    vblank: bool,

    // Configuration & inputs
    input: FrameInput,
    dsw1_base: u8,
    dsw2_base: u8,
    cpu_speed_percent: u32,

    // Video scratch buffers
    screen_idx: Vec<u8>,
    bnj_bg_idx: Vec<u8>,
    fb: Framebuffer,
}

impl BtimeBoard {
    /// Creates a new `btime`-family board instance from a validated ROM set.
    ///
    /// # Errors
    /// Returns an error if a required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, _config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let variant = BtimeVariant::from_shortname(desc.shortname);

        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        if main_rom.len() < 0x10000 {
            main_rom.resize(0x10000, 0xFF);
        }

        // Apply ROM_RELOAD / ROM_COPY / init patches per MAME btime.cpp.
        match desc.shortname {
            "zoar" => {
                // init_zoar: patch undocumented opcode at 0xD50A..0xD512.
                main_rom[0xD50A..0xD512].fill(0xEA);
            }
            "scregg" | "eggs" => {
                // ROM_RELOAD(0xf000, 0x1000) of 0x7000..0x8000 for 6502 vectors.
                let vec_page = main_rom[0x7000..0x8000].to_vec();
                main_rom[0xF000..0x10000].copy_from_slice(&vec_page);
            }
            "rockduck" => {
                let raw = main_rom.clone();
                // ROM_COPY 0x5000 -> 0x3000, 0x7000 -> 0x5000, 0x9000 -> 0x7000, ROM_RELOAD 0x8000 -> 0xe000.
                main_rom[0x3000..0x4000].copy_from_slice(&raw[0x5000..0x6000]);
                main_rom[0x5000..0x6000].copy_from_slice(&raw[0x7000..0x8000]);
                main_rom[0x7000..0x8000].copy_from_slice(&raw[0x9000..0xA000]);
                main_rom[0xE000..0x10000].copy_from_slice(&raw[0x8000..0xA000]);
            }
            _ => {}
        }

        let audio_rom = if variant.has_audio_cpu() {
            let mut r = rom_set.require_region("audiocpu")?.to_vec();
            if r.len() < 0x10000 {
                r.resize(0x10000, 0xFF);
            }
            r
        } else {
            vec![0xFF; 0x10000]
        };

        let bg_map = rom_set.region("bg_map").unwrap_or(&[]).to_vec();

        // Decode static graphics ROMs.
        let (chars, sprites) = if variant == BtimeVariant::Disco {
            (Vec::new(), Vec::new())
        } else {
            let mut gfx1 = rom_set.require_region("gfx1")?.to_vec();
            if desc.shortname == "rockduck" {
                for b in &mut gfx1[0x2000..0x6000] {
                    // bitswap<8>(x, 2, 0, 3, 6, 1, 4, 7, 5)
                    *b = apply_bit_permutation(*b, [5, 7, 4, 1, 6, 3, 0, 2], 0);
                }
            }
            let c = decode_chars_8x8x3(&gfx1);
            let s = if variant == BtimeVariant::Zoar {
                let gfx3 = rom_set.require_region("gfx3")?;
                decode_tiles_16x16x3(gfx3)
            } else {
                decode_tiles_16x16x3(&gfx1)
            };
            (c, s)
        };

        let bg_tiles = match variant {
            BtimeVariant::Btime | BtimeVariant::Zoar => {
                let gfx2 = rom_set.require_region("gfx2")?;
                decode_tiles_16x16x3(gfx2)
            }
            BtimeVariant::Bnj => {
                let gfx2 = rom_set.require_region("gfx2")?;
                decode_bnj_bg_16x16(gfx2)
            }
            _ => Vec::new(),
        };

        let num_chars = chars.len() / 64;
        let num_sprites = sprites.len() / 256;
        let num_bg_tiles = bg_tiles.len() / 256;

        // Decode color PROMs when present.
        let mut prom_palette = [[0u8, 0, 0, 0xFF]; 64];
        let mut has_prom = false;
        if let Some(prom_raw) = rom_set.region("proms") {
            let mut prom = prom_raw.to_vec();
            let all_zero = prom.iter().take(32).all(|&b| b == 0);
            if desc.shortname == "dommy" && prom.len() >= 32 {
                // Match ROM_LOAD(0x18, 0x08) + ROM_CONTINUE(0x00, 0x18).
                prom[..32].rotate_left(8);
            }
            if !all_zero {
                has_prom = true;
                let entries = match variant {
                    BtimeVariant::Zoar => 64.min(prom.len()),
                    BtimeVariant::Disco => 32.min(prom.len()),
                    BtimeVariant::Lnc | BtimeVariant::Mmonkey => 8.min(prom.len()),
                    _ => 8.min(prom.len()),
                };
                for (i, slot) in prom_palette.iter_mut().take(entries).enumerate() {
                    *slot = match variant {
                        BtimeVariant::Lnc | BtimeVariant::Mmonkey => decode_lnc_prom(prom[i]),
                        _ => decode_bbgggrrr(prom[i]),
                    };
                }
            } else if desc.shortname == "rockduck" {
                // Fallback primary palette when optional BAD_DUMP PROM is omitted.
                has_prom = true;
                const FALLBACK: [[u8; 4]; 8] = [
                    [0x00, 0x00, 0x00, 0xFF],
                    [0xFF, 0x00, 0x00, 0xFF],
                    [0x00, 0xFF, 0x00, 0xFF],
                    [0xFF, 0xFF, 0x00, 0xFF],
                    [0x00, 0x00, 0xFF, 0xFF],
                    [0xFF, 0x00, 0xFF, 0xFF],
                    [0x00, 0xFF, 0xFF, 0xFF],
                    [0xFF, 0xFF, 0xFF, 0xFF],
                ];
                prom_palette[..8].copy_from_slice(&FALLBACK);
            }
        }

        let synth = DualAySynth::new(variant.ay_clock_hz(), [0.45, 0.45]);

        let work_ram_size = match variant {
            BtimeVariant::Lnc | BtimeVariant::Mmonkey => 0x3C00,
            BtimeVariant::Disco => 0x0500,
            _ => 0x0800,
        };

        let (dsw1_base, dsw2_base) = default_dips(desc.shortname, variant);

        Ok(Self {
            desc,
            variant,
            main_rom,
            audio_rom,
            bg_map,
            chars,
            sprites,
            bg_tiles,
            num_chars,
            num_sprites,
            num_bg_tiles,
            prom_palette,
            has_prom,
            synth,
            work_ram: vec![0; work_ram_size],
            videoram: [0; 0x400],
            colorram: [0; 0x400],
            bnj_bgram: [0; 0x400],
            disco_charram: vec![0; 0x6000],
            disco_spriteram: [0; 0x20],
            palette_ram: [0; 0x10],
            zoar_scrollram: [0; 4],
            mmonkey_ram: [0; 0x1000],
            palette_rgba: prom_palette,
            flip_screen: false,
            btime_palette: 0,
            lnc_charbank: 1,
            bnj_scroll: [0; 2],
            prot_command: 0,
            prot_status: 0,
            prot_value: 0,
            prot_ret: 0,
            cpu7_had_written: false,
            main_irq_hold: false,
            main_irq_line: false,
            main_nmi_line: false,
            prev_coin1: false,
            prev_coin2: false,
            sound_latch: 0,
            audio_irq: false,
            audio_nmi_enable: false,
            audio_nmi_clk: false,
            vblank: false,
            input: FrameInput::default(),
            dsw1_base,
            dsw2_base,
            cpu_speed_percent: 100,
            screen_idx: vec![0; 256 * 256],
            bnj_bg_idx: vec![0; 512 * 256],
            fb: Framebuffer::new(variant.vis_width(), VIS_H as u32),
        })
    }

    fn effective_dsw1(&self) -> u8 {
        let base = if self.input.dip_a != 0 { self.input.dip_a } else { self.dsw1_base };
        match self.variant {
            BtimeVariant::Disco => base,
            BtimeVariant::Zoar => (u8::from(!self.vblank) << 7) | (base & 0x7F),
            _ => (u8::from(self.vblank) << 7) | (base & 0x7F),
        }
    }

    fn effective_dsw2(&self) -> u8 {
        if self.input.dip_b != 0 { self.input.dip_b } else { self.dsw2_base }
    }

    fn read_p1(&self) -> u8 {
        let p1 = self.input.pads[0];
        match self.variant {
            BtimeVariant::Disco => {
                let mut v = 0u8;
                if p1.has(ArcadePad::RIGHT) {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::LEFT) {
                    v |= 0x02;
                }
                if p1.has(ArcadePad::UP) {
                    v |= 0x04;
                }
                if p1.has(ArcadePad::DOWN) {
                    v |= 0x08;
                }
                if p1.has(ArcadePad::BTN1) {
                    v |= 0x10;
                }
                if p1.has(ArcadePad::START) {
                    v |= 0x80;
                }
                v
            }
            BtimeVariant::Dommy | BtimeVariant::Scregg => {
                let mut v = 0xFFu8;
                if p1.has(ArcadePad::RIGHT) {
                    v &= !0x01;
                }
                if p1.has(ArcadePad::LEFT) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::UP) {
                    v &= !0x04;
                }
                if p1.has(ArcadePad::DOWN) {
                    v &= !0x08;
                }
                if p1.has(ArcadePad::BTN1) {
                    v &= !0x10;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x40;
                }
                if self.input.pads[1].has(ArcadePad::COIN) {
                    v &= !0x80;
                }
                v
            }
            _ => {
                let mut v = 0xFFu8;
                if p1.has(ArcadePad::RIGHT) {
                    v &= !0x01;
                }
                if p1.has(ArcadePad::LEFT) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::UP) {
                    v &= !0x04;
                }
                if p1.has(ArcadePad::DOWN) {
                    v &= !0x08;
                }
                if p1.has(ArcadePad::BTN1) {
                    v &= !0x10;
                }
                if self.variant == BtimeVariant::Zoar && p1.has(ArcadePad::BTN2) {
                    v &= !0x20;
                }
                v
            }
        }
    }

    fn read_p2(&self) -> u8 {
        let p2 = self.input.pads[1];
        match self.variant {
            BtimeVariant::Disco => {
                let mut v = 0u8;
                if p2.has(ArcadePad::RIGHT) {
                    v |= 0x01;
                }
                if p2.has(ArcadePad::LEFT) {
                    v |= 0x02;
                }
                if p2.has(ArcadePad::UP) {
                    v |= 0x04;
                }
                if p2.has(ArcadePad::DOWN) {
                    v |= 0x08;
                }
                if p2.has(ArcadePad::BTN1) {
                    v |= 0x10;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x80;
                }
                v
            }
            BtimeVariant::Dommy | BtimeVariant::Scregg => {
                let mut v = 0xFFu8;
                if p2.has(ArcadePad::RIGHT) {
                    v &= !0x01;
                }
                if p2.has(ArcadePad::LEFT) {
                    v &= !0x02;
                }
                if p2.has(ArcadePad::UP) {
                    v &= !0x04;
                }
                if p2.has(ArcadePad::DOWN) {
                    v &= !0x08;
                }
                if p2.has(ArcadePad::BTN1) {
                    v &= !0x10;
                }
                if self.input.pads[0].has(ArcadePad::START) {
                    v &= !0x40;
                }
                if p2.has(ArcadePad::START) {
                    v &= !0x80;
                }
                v
            }
            _ => {
                let mut v = 0xFFu8;
                if p2.has(ArcadePad::RIGHT) {
                    v &= !0x01;
                }
                if p2.has(ArcadePad::LEFT) {
                    v &= !0x02;
                }
                if p2.has(ArcadePad::UP) {
                    v &= !0x04;
                }
                if p2.has(ArcadePad::DOWN) {
                    v &= !0x08;
                }
                if p2.has(ArcadePad::BTN1) {
                    v &= !0x10;
                }
                if self.variant == BtimeVariant::Zoar && p2.has(ArcadePad::BTN2) {
                    v &= !0x20;
                }
                v
            }
        }
    }

    fn read_system(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        match self.variant {
            BtimeVariant::Btime => {
                // Start1/Start2 active LOW; Coin1/Coin2 active HIGH.
                let mut v = 0x3Fu8;
                if p1.has(ArcadePad::START) {
                    v &= !0x01;
                }
                if p2.has(ArcadePad::START) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::COIN) {
                    v |= 0x40;
                }
                if p2.has(ArcadePad::COIN) {
                    v |= 0x80;
                }
                v
            }
            BtimeVariant::Disco => {
                // Bits 0..4 active LOW (unused = 1), Coin1/Coin2 active HIGH.
                let mut v = 0x1Fu8;
                if p1.has(ArcadePad::COIN) {
                    v |= 0x40;
                }
                if p2.has(ArcadePad::COIN) {
                    v |= 0x80;
                }
                v
            }
            BtimeVariant::Bnj => {
                // Active LOW: Start1 = bit 3, Start2 = bit 4, Coin1 = bit 6, Coin2 = bit 7.
                let mut v = 0xFFu8;
                if p1.has(ArcadePad::START) {
                    v &= !0x08;
                }
                if p2.has(ArcadePad::START) {
                    v &= !0x10;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x40;
                }
                if p2.has(ArcadePad::COIN) {
                    v &= !0x80;
                }
                v
            }
            BtimeVariant::Zoar => {
                // Active LOW: Start1=0, Start2=1, P1 Btn3=2, P2 Btn3=3, Coin1=6, Coin2=7.
                let mut v = 0xFFu8;
                if p1.has(ArcadePad::START) {
                    v &= !0x01;
                }
                if p2.has(ArcadePad::START) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::BTN3) {
                    v &= !0x04;
                }
                if p2.has(ArcadePad::BTN3) {
                    v &= !0x08;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x40;
                }
                if p2.has(ArcadePad::COIN) {
                    v &= !0x80;
                }
                v
            }
            BtimeVariant::Lnc | BtimeVariant::Mmonkey => {
                // Active LOW: Start1=0, Start2=1, Coin1=6, Coin2=7.
                let mut v = 0xFFu8;
                if p1.has(ArcadePad::START) {
                    v &= !0x01;
                }
                if p2.has(ArcadePad::START) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x40;
                }
                if p2.has(ArcadePad::COIN) {
                    v &= !0x80;
                }
                v
            }
            BtimeVariant::Dommy | BtimeVariant::Scregg => 0xFF,
        }
    }

    fn update_coin_interrupts(&mut self) {
        let c1 = self.input.pads[0].has(ArcadePad::COIN);
        let c2 = self.input.pads[1].has(ArcadePad::COIN);
        let edge1 = c1 && !self.prev_coin1;
        let edge2 = c2 && !self.prev_coin2;
        self.prev_coin1 = c1;
        self.prev_coin2 = c2;

        match self.variant {
            BtimeVariant::Btime | BtimeVariant::Disco | BtimeVariant::Zoar => {
                if edge1 || edge2 {
                    self.main_irq_hold = true;
                }
            }
            BtimeVariant::Lnc | BtimeVariant::Mmonkey | BtimeVariant::Bnj => {
                self.main_nmi_line = c1 || c2;
            }
            BtimeVariant::Dommy | BtimeVariant::Scregg => {}
        }
    }

    fn write_palette_ram(&mut self, offset: usize, data: u8) {
        let idx = offset & 0x0F;
        self.palette_ram[idx] = data;
        if !self.has_prom {
            self.palette_rgba[idx] = decode_bgr233_inverted(data);
        }
    }

    fn write_sound_latch(&mut self, data: u8) {
        self.sound_latch = data;
        self.audio_irq = true;
    }

    fn mmonkey_protection_r(&self, offset: usize) -> u8 {
        match offset {
            0x0000 => self.prot_status,
            0x0E00 => self.prot_ret,
            0x0D00..=0x0D02 => self.mmonkey_ram[offset],
            _ => 0,
        }
    }

    fn mmonkey_protection_w(&mut self, offset: usize, data: u8) {
        match offset {
            0x0000 => {
                if data == 0 {
                    match self.prot_command {
                        0 => {
                            let s1 = u32::from(self.mmonkey_ram[0x0D00] & 0x0F)
                                + 10 * u32::from(self.mmonkey_ram[0x0D00] >> 4)
                                + 100 * u32::from(self.mmonkey_ram[0x0D01] & 0x0F)
                                + 1_000 * u32::from(self.mmonkey_ram[0x0D01] >> 4)
                                + 10_000 * u32::from(self.mmonkey_ram[0x0D02] & 0x0F)
                                + 100_000 * u32::from(self.mmonkey_ram[0x0D02] >> 4);
                            let s2 = u32::from(self.mmonkey_ram[0x0D03] & 0x0F)
                                + 10 * u32::from(self.mmonkey_ram[0x0D03] >> 4)
                                + 100 * u32::from(self.mmonkey_ram[0x0D04] & 0x0F)
                                + 1_000 * u32::from(self.mmonkey_ram[0x0D04] >> 4)
                                + 10_000 * u32::from(self.mmonkey_ram[0x0D05] & 0x0F)
                                + 100_000 * u32::from(self.mmonkey_ram[0x0D05] >> 4);
                            let mut r = s1 + s2;
                            for slot in &mut self.mmonkey_ram[0x0D00..0x0D03] {
                                let lo = (r % 10) as u8;
                                r /= 10;
                                let hi = (r % 10) as u8;
                                r /= 10;
                                *slot = lo | (hi << 4);
                            }
                        }
                        1 => {
                            for i in 0..0x100usize {
                                if self.mmonkey_ram[0x0F00 + i] == self.prot_value {
                                    self.prot_ret = i as u8;
                                    break;
                                }
                            }
                        }
                        _ => {}
                    }
                    self.prot_status = 0;
                }
            }
            0x0C00 => self.prot_command = data,
            0x0E00 => self.prot_value = data,
            0x0D00..=0x0D05 | 0x0F00..=0x0FFF => self.mmonkey_ram[offset] = data,
            _ => {}
        }
    }

    fn main_read(&mut self, addr: u16) -> u8 {
        if addr == 0xFFFE || addr == 0xFFFF {
            self.main_irq_hold = false;
        }
        let a = usize::from(addr);
        match self.variant {
            BtimeVariant::Btime => match addr {
                0x0000..=0x07FF => self.work_ram[a],
                0x0C00..=0x0C0F => self.palette_ram[a - 0x0C00],
                0x1000..=0x13FF => self.videoram[a - 0x1000],
                0x1400..=0x17FF => self.colorram[a - 0x1400],
                0x1800..=0x1BFF => self.videoram[mirror_xy(a - 0x1800)],
                0x1C00..=0x1FFF => self.colorram[mirror_xy(a - 0x1C00)],
                0x4000 => self.read_p1(),
                0x4001 => self.read_p2(),
                0x4002 => self.read_system(),
                0x4003 => self.effective_dsw1(),
                0x4004 => self.effective_dsw2(),
                0xB000..=0xFFFF => self.main_rom[a],
                _ => 0xFF,
            },
            BtimeVariant::Bnj => match addr {
                0x0000..=0x07FF => self.work_ram[a],
                0x1000 => self.effective_dsw1(),
                0x1001 => self.effective_dsw2(),
                0x1002 => self.read_p1(),
                0x1003 => self.read_p2(),
                0x1004 => self.read_system(),
                0x4000..=0x43FF => self.videoram[a - 0x4000],
                0x4400..=0x47FF => self.colorram[a - 0x4400],
                0x4800..=0x4BFF => self.videoram[mirror_xy(a - 0x4800)],
                0x4C00..=0x4FFF => self.colorram[mirror_xy(a - 0x4C00)],
                0x5000..=0x53FF => self.bnj_bgram[a - 0x5000],
                0x5C00..=0x5C0F => self.palette_ram[a - 0x5C00],
                0xA000..=0xFFFF => self.main_rom[a],
                _ => 0xFF,
            },
            BtimeVariant::Zoar => match addr {
                0x0000..=0x07FF => self.work_ram[a],
                0x9800 => self.effective_dsw1(),
                0x9801 => self.effective_dsw2(),
                0x9802 => self.read_p1(),
                0x9803 => self.read_p2(),
                0x9804 => self.read_system(),
                0xD000..=0xFFFF => self.main_rom[a],
                _ => 0xFF,
            },
            BtimeVariant::Lnc => match addr {
                0x0000..=0x3BFF => self.work_ram[a],
                0x3C00..=0x3FFF => self.videoram[a - 0x3C00],
                0x7C00..=0x7FFF => self.videoram[mirror_xy(a - 0x7C00)],
                0x8000 => self.effective_dsw1(),
                0x8001 => self.effective_dsw2(),
                0x9000 => self.read_p1(),
                0x9001 => self.read_p2(),
                0x9002 => self.read_system(),
                0xB000..=0xB1FF => self.mmonkey_ram[a - 0xB000],
                0xC000..=0xFFFF => self.main_rom[a],
                _ => 0xFF,
            },
            BtimeVariant::Mmonkey => match addr {
                0x0000..=0x3BFF => self.work_ram[a],
                0x3C00..=0x3FFF => self.videoram[a - 0x3C00],
                0x7C00..=0x7FFF => self.videoram[mirror_xy(a - 0x7C00)],
                0x8000 => self.effective_dsw1(),
                0x8001 => self.effective_dsw2(),
                0x9000 => self.read_p1(),
                0x9001 => self.read_p2(),
                0x9002 => self.read_system(),
                0xB000..=0xBFFF => self.mmonkey_protection_r(a - 0xB000),
                0xC000..=0xFFFF => self.main_rom[a],
                _ => 0xFF,
            },
            BtimeVariant::Disco => match addr {
                0x0000..=0x04FF => self.work_ram[a],
                0x2000..=0x7FFF => self.disco_charram[a - 0x2000],
                0x8000..=0x83FF => self.videoram[a - 0x8000],
                0x8400..=0x87FF => self.colorram[a - 0x8400],
                0x8800..=0x881F => self.disco_spriteram[a - 0x8800],
                0x9000 => self.read_system(),
                0x9200 => self.read_p1(),
                0x9400 => self.read_p2(),
                0x9800 => self.effective_dsw1(),
                0x9A00 => self.effective_dsw2(),
                0x9C00 => (u8::from(self.vblank) << 7) | 0x7F,
                0xA000..=0xFFFF => self.main_rom[a],
                _ => 0xFF,
            },
            BtimeVariant::Dommy => match addr {
                0x0000..=0x07FF => self.work_ram[a],
                0x2000..=0x23FF => self.videoram[a - 0x2000],
                0x2400..=0x27FF => self.colorram[a - 0x2400],
                0x2800..=0x2BFF => self.videoram[mirror_xy(a - 0x2800)],
                0x4000 => self.effective_dsw1(),
                0x4001 => self.effective_dsw2(),
                0x4002 => self.read_p1(),
                0x4003 => self.read_p2(),
                0x4004..=0x4005 => {
                    self.main_irq_line = false;
                    0
                }
                0xA000..=0xFFFF => self.main_rom[a],
                _ => 0xFF,
            },
            BtimeVariant::Scregg => match addr {
                0x0000..=0x07FF => self.work_ram[a],
                0x1000..=0x13FF => self.videoram[a - 0x1000],
                0x1400..=0x17FF => self.colorram[a - 0x1400],
                0x1800..=0x1BFF => self.videoram[mirror_xy(a - 0x1800)],
                0x1C00..=0x1FFF => self.colorram[mirror_xy(a - 0x1C00)],
                0x2000 => self.effective_dsw1(),
                0x2001 => self.effective_dsw2(),
                0x2002 => self.read_p1(),
                0x2003 => self.read_p2(),
                0x2004..=0x2005 => {
                    self.main_irq_line = false;
                    0
                }
                0x3000..=0x7FFF | 0xF000..=0xFFFF => self.main_rom[a],
                _ => 0xFF,
            },
        }
    }

    fn main_write(&mut self, addr: u16, data: u8) {
        self.cpu7_had_written = true;
        let a = usize::from(addr);
        match self.variant {
            BtimeVariant::Btime => match addr {
                0x0000..=0x07FF => self.work_ram[a] = data,
                0x0C00..=0x0C0F => self.write_palette_ram(a - 0x0C00, data),
                0x1000..=0x13FF => self.videoram[a - 0x1000] = data,
                0x1400..=0x17FF => self.colorram[a - 0x1400] = data,
                0x1800..=0x1BFF => self.videoram[mirror_xy(a - 0x1800)] = data,
                0x1C00..=0x1FFF => self.colorram[mirror_xy(a - 0x1C00)] = data,
                0x4002 => self.flip_screen = (data & 0x01) != 0,
                0x4003 => self.write_sound_latch(data),
                0x4004 => self.bnj_scroll[0] = data,
                _ => {}
            },
            BtimeVariant::Bnj => match addr {
                0x0000..=0x07FF => self.work_ram[a] = data,
                0x1001 => {
                    if (self.effective_dsw1() & 0x40) != 0 {
                        self.flip_screen = (data & 0x01) != 0;
                    }
                }
                0x1002 => self.write_sound_latch(data),
                0x4000..=0x43FF => self.videoram[a - 0x4000] = data,
                0x4400..=0x47FF => self.colorram[a - 0x4400] = data,
                0x4800..=0x4BFF => self.videoram[mirror_xy(a - 0x4800)] = data,
                0x4C00..=0x4FFF => self.colorram[mirror_xy(a - 0x4C00)] = data,
                0x5000..=0x53FF => self.bnj_bgram[a - 0x5000] = data,
                0x5400 => self.bnj_scroll[0] = data,
                0x5800 => self.bnj_scroll[1] = data,
                0x5C00..=0x5C0F => self.write_palette_ram(a - 0x5C00, data),
                _ => {}
            },
            BtimeVariant::Zoar => match addr {
                0x0000..=0x07FF => self.work_ram[a] = data,
                0x8000..=0x83FF => self.videoram[a - 0x8000] = data,
                0x8400..=0x87FF => self.colorram[a - 0x8400] = data,
                0x8800..=0x8BFF => self.videoram[mirror_xy(a - 0x8800)] = data,
                0x8C00..=0x8FFF => self.colorram[mirror_xy(a - 0x8C00)] = data,
                0x9000 => {
                    self.btime_palette = (data & 0x30) >> 3;
                    if (self.effective_dsw1() & 0x40) != 0 {
                        self.flip_screen = (data & 0x80) != 0;
                    }
                }
                0x9800..=0x9803 => self.zoar_scrollram[a - 0x9800] = data,
                0x9804 => self.bnj_scroll[1] = data,
                0x9805 => self.bnj_scroll[0] = data,
                0x9806 => self.write_sound_latch(data),
                _ => {}
            },
            BtimeVariant::Lnc => match addr {
                0x0000..=0x3BFF => self.work_ram[a] = data,
                0x3C00..=0x3FFF => {
                    let off = a - 0x3C00;
                    self.videoram[off] = data;
                    self.colorram[off] = self.lnc_charbank;
                }
                0x7800..=0x7BFF => self.colorram[a - 0x7800] = data,
                0x7C00..=0x7FFF => {
                    let off = mirror_xy(a - 0x7C00);
                    self.videoram[off] = data;
                    self.colorram[off] = self.lnc_charbank;
                }
                0x8001 => {
                    if (self.effective_dsw1() & 0x40) != 0 {
                        self.flip_screen = (data & 0x01) != 0;
                    }
                }
                0x8003 => self.lnc_charbank = data,
                0x9002 => self.write_sound_latch(data),
                0xB000..=0xB1FF => self.mmonkey_ram[a - 0xB000] = data,
                _ => {}
            },
            BtimeVariant::Mmonkey => match addr {
                0x0000..=0x3BFF => self.work_ram[a] = data,
                0x3C00..=0x3FFF => {
                    let off = a - 0x3C00;
                    self.videoram[off] = data;
                    self.colorram[off] = self.lnc_charbank;
                }
                0x7800..=0x7BFF => self.colorram[a - 0x7800] = data,
                0x7C00..=0x7FFF => {
                    let off = mirror_xy(a - 0x7C00);
                    self.videoram[off] = data;
                    self.colorram[off] = self.lnc_charbank;
                }
                0x8001 => {
                    if (self.effective_dsw1() & 0x40) != 0 {
                        self.flip_screen = (data & 0x01) != 0;
                    }
                }
                0x8003 => self.lnc_charbank = data,
                0x9002 => self.write_sound_latch(data),
                0xB000..=0xBFFF => self.mmonkey_protection_w(a - 0xB000, data),
                _ => {}
            },
            BtimeVariant::Disco => match addr {
                0x0000..=0x04FF => self.work_ram[a] = data,
                0x2000..=0x7FFF => self.disco_charram[a - 0x2000] = data,
                0x8000..=0x83FF => self.videoram[a - 0x8000] = data,
                0x8400..=0x87FF => self.colorram[a - 0x8400] = data,
                0x8800..=0x881F => self.disco_spriteram[a - 0x8800] = data,
                0x9A00 => self.write_sound_latch(data),
                0x9C00 => {
                    self.btime_palette = (data >> 2) & 0x03;
                    if (self.effective_dsw1() & 0x40) == 0 {
                        self.flip_screen = (data & 0x01) != 0;
                    }
                }
                _ => {}
            },
            BtimeVariant::Dommy => match addr {
                0x0000..=0x07FF => self.work_ram[a] = data,
                0x2000..=0x23FF => self.videoram[a - 0x2000] = data,
                0x2400..=0x27FF => self.colorram[a - 0x2400] = data,
                0x2800..=0x2BFF => self.videoram[mirror_xy(a - 0x2800)] = data,
                0x4000 => self.main_irq_line = false,
                0x4001 => self.flip_screen = (data & 0x01) != 0,
                0x4004 => self.synth.write_address(0, data),
                0x4005 => self.synth.write_data(0, data),
                0x4006 => self.synth.write_address(1, data),
                0x4007 => self.synth.write_data(1, data),
                _ => {}
            },
            BtimeVariant::Scregg => match addr {
                0x0000..=0x07FF => self.work_ram[a] = data,
                0x1000..=0x13FF => self.videoram[a - 0x1000] = data,
                0x1400..=0x17FF => self.colorram[a - 0x1400] = data,
                0x1800..=0x1BFF => self.videoram[mirror_xy(a - 0x1800)] = data,
                0x1C00..=0x1FFF => self.colorram[mirror_xy(a - 0x1C00)] = data,
                0x2000 => self.flip_screen = (data & 0x01) != 0,
                0x2001 => self.main_irq_line = false,
                0x2004 => self.synth.write_address(0, data),
                0x2005 => self.synth.write_data(0, data),
                0x2006 => self.synth.write_address(1, data),
                0x2007 => self.synth.write_data(1, data),
                _ => {}
            },
        }
    }

    fn audio_read(&mut self, addr: u16, audio_ram: &[u8; 0x400]) -> u8 {
        match self.variant {
            BtimeVariant::Disco => match addr {
                0x0000..=0x03FF => audio_ram[usize::from(addr)],
                0x8000..=0x8FFF => self.sound_latch,
                0xF000..=0xFFFF => self.audio_rom[usize::from(addr)],
                _ => 0xFF,
            },
            _ => match addr {
                0x0000..=0x1FFF => audio_ram[usize::from(addr & 0x03FF)],
                0xA000..=0xBFFF => {
                    self.audio_irq = false;
                    self.sound_latch
                }
                0xE000..=0xFFFF => self.audio_rom[0xE000 | usize::from(addr & 0x0FFF)],
                _ => 0xFF,
            },
        }
    }

    fn audio_write(&mut self, addr: u16, data: u8, audio_ram: &mut [u8; 0x400]) {
        match self.variant {
            BtimeVariant::Disco => match addr {
                0x0000..=0x03FF => audio_ram[usize::from(addr)] = data,
                0x4000..=0x4FFF => {
                    self.synth.write_data(0, data);
                    if self.variant.audio_nmi_via_ay() {
                        self.audio_nmi_enable = (self.synth.port_a_out(0) & 1) == 0;
                    }
                }
                0x5000..=0x5FFF => self.synth.write_address(0, data),
                0x6000..=0x6FFF => self.synth.write_data(1, data),
                0x7000..=0x7FFF => self.synth.write_address(1, data),
                0x8000..=0x8FFF => self.audio_irq = false,
                _ => {}
            },
            _ => match addr {
                0x0000..=0x1FFF => audio_ram[usize::from(addr & 0x03FF)] = data,
                0x2000..=0x3FFF => {
                    self.synth.write_data(0, data);
                    if self.variant.audio_nmi_via_ay() {
                        self.audio_nmi_enable = (self.synth.port_a_out(0) & 1) == 0;
                    }
                }
                0x4000..=0x5FFF => self.synth.write_address(0, data),
                0x6000..=0x7FFF => self.synth.write_data(1, data),
                0x8000..=0x9FFF => self.synth.write_address(1, data),
                0xC000..=0xDFFF if !self.variant.audio_nmi_via_ay() => {
                    self.audio_nmi_enable = (data & 1) != 0;
                }
                _ => {}
            },
        }
    }

    fn draw_chars(&mut self, transparent: bool, color_bank: u8, priority: i8) {
        let pal_base = (color_bank & 7) << 3;
        let flip = self.flip_screen;
        for offs in 0..0x400usize {
            let mut tx = 31 - (offs / 32);
            let mut ty = offs % 32;
            let code =
                usize::from(self.videoram[offs]) + 256 * usize::from(self.colorram[offs] & 3);
            if priority != -1 && (((code >> 7) & 1) as i8) != priority {
                continue;
            }
            if flip {
                tx = 31 - tx;
                ty = 31 - ty;
            }
            let base_x = tx * 8;
            let base_y = ty * 8;
            if self.variant == BtimeVariant::Disco {
                for py in 0..8usize {
                    let sy = if flip { 7 - py } else { py };
                    let row = (base_y + py) * 256 + base_x;
                    for px in 0..8usize {
                        let sx = if flip { 7 - px } else { px };
                        let pen = disco_char_pixel(&self.disco_charram, code, sx, sy);
                        if !transparent || pen != 0 {
                            self.screen_idx[row + px] = pal_base | pen;
                        }
                    }
                }
            } else if self.num_chars > 0 {
                let tile_base = (code % self.num_chars) * 64;
                for py in 0..8usize {
                    let sy = if flip { 7 - py } else { py };
                    let row = (base_y + py) * 256 + base_x;
                    let src_row = tile_base + sy * 8;
                    for px in 0..8usize {
                        let sx = if flip { 7 - px } else { px };
                        let pen = self.chars[src_row + sx];
                        if !transparent || pen != 0 {
                            self.screen_idx[row + px] = pal_base | pen;
                        }
                    }
                }
            }
        }
    }

    fn draw_sprites(
        &mut self,
        color_bank: u8,
        y_adj: i32,
        y_adj_flip: i32,
        use_disco_ram: bool,
        vram_start: usize,
        interleave: usize,
    ) {
        let pal_base = (color_bank & 7) << 3;
        let flip = self.flip_screen;
        for i in 0..8usize {
            let offs = vram_start + i * 4 * interleave;
            let (b0, b1, b2, b3) = if use_disco_ram {
                (
                    self.disco_spriteram[offs],
                    self.disco_spriteram[offs + interleave],
                    self.disco_spriteram[offs + 2 * interleave],
                    self.disco_spriteram[offs + 3 * interleave],
                )
            } else {
                (
                    self.videoram[offs],
                    self.videoram[offs + interleave],
                    self.videoram[offs + 2 * interleave],
                    self.videoram[offs + 3 * interleave],
                )
            };
            if (b0 & 0x01) == 0 {
                continue;
            }
            let mut sx = 240 - i32::from(b3);
            let mut sy = 240 - i32::from(b2);
            let mut flipx = (b0 & 0x04) != 0;
            let mut flipy = (b0 & 0x02) != 0;
            if flip {
                sx = 240 - sx;
                sy = 240 - sy + y_adj_flip;
                flipx = !flipx;
                flipy = !flipy;
            }
            sy -= y_adj;
            let code = usize::from(b1);

            for pass in 0..2 {
                let draw_y = if pass == 0 { sy } else { sy + if flip { -256 } else { 256 } };
                self.blit_sprite_16x16(code, sx, draw_y, flipx, flipy, pal_base);
            }
        }
    }

    fn blit_sprite_16x16(
        &mut self,
        code: usize,
        dst_x: i32,
        dst_y: i32,
        flipx: bool,
        flipy: bool,
        pal_base: u8,
    ) {
        if self.variant != BtimeVariant::Disco && self.num_sprites == 0 {
            return;
        }
        let tile_base =
            if self.variant == BtimeVariant::Disco { 0 } else { (code % self.num_sprites) * 256 };
        for py in 0..16i32 {
            let y = dst_y + py;
            if !(0..256).contains(&y) {
                continue;
            }
            let sy = if flipy { (15 - py) as usize } else { py as usize };
            let row = (y as usize) * 256;
            for px in 0..16i32 {
                let x = dst_x + px;
                if !(0..256).contains(&x) {
                    continue;
                }
                let sx = if flipx { (15 - px) as usize } else { px as usize };
                let pen = if self.variant == BtimeVariant::Disco {
                    disco_sprite_pixel(&self.disco_charram, code, sx, sy)
                } else {
                    self.sprites[tile_base + sy * 16 + sx]
                };
                if pen != 0 {
                    self.screen_idx[row + x as usize] = pal_base | pen;
                }
            }
        }
    }

    fn draw_background_map(&mut self, tmap: [u8; 4], color_bank: u8, pal_offset: u8) {
        if self.num_bg_tiles == 0 || self.bg_map.is_empty() {
            return;
        }
        let pal_base = pal_offset + ((color_bank & 7) << 3);
        let flip = self.flip_screen;
        let mut scroll =
            -(i32::from(self.bnj_scroll[1]) | (i32::from(self.bnj_scroll[0] & 0x03) << 8));
        for i in 0..5usize {
            let tile_offset = usize::from(tmap[i & 3]) * 0x100;
            if scroll > 256 {
                break;
            }
            if scroll >= -256 {
                for offs in 0..0x100usize {
                    let mut bx = 240 - (16 * ((offs / 16) as i32) + scroll) - 1;
                    let mut by = 16 * ((offs % 16) as i32);
                    if flip {
                        bx = 240 - bx;
                        by = 240 - by;
                    }
                    let code = usize::from(self.bg_map[(tile_offset + offs) % self.bg_map.len()]);
                    let tile_base = (code % self.num_bg_tiles) * 256;
                    for py in 0..16i32 {
                        let y = by + py;
                        if !(0..256).contains(&y) {
                            continue;
                        }
                        let sy = if flip { (15 - py) as usize } else { py as usize };
                        let row = (y as usize) * 256;
                        for px in 0..16i32 {
                            let x = bx + px;
                            if !(0..256).contains(&x) {
                                continue;
                            }
                            let sx = if flip { (15 - px) as usize } else { px as usize };
                            let pen = self.bg_tiles[tile_base + sy * 16 + sx];
                            self.screen_idx[row + x as usize] = (pal_base + pen) & 0x3F;
                        }
                    }
                }
            }
            scroll += 256;
        }
    }

    fn render_frame(&mut self) {
        self.screen_idx.fill(0);
        match self.variant {
            BtimeVariant::Btime => {
                if (self.bnj_scroll[0] & 0x10) != 0 {
                    let mut start = if self.flip_screen { 0u8 } else { 1u8 };
                    let mut tmap = [0u8; 4];
                    for slot in &mut tmap {
                        *slot = start | (self.bnj_scroll[0] & 0x04);
                        start = (start + 1) & 0x03;
                    }
                    self.draw_background_map(tmap, 0, 8);
                    self.draw_chars(true, 0, -1);
                } else {
                    self.draw_chars(false, 0, -1);
                }
                self.draw_sprites(0, 1, 0, false, 0, 0x20);
            }
            BtimeVariant::Bnj => {
                if self.bnj_scroll[0] != 0 && self.num_bg_tiles > 0 {
                    let flip = self.flip_screen;
                    for offs in (0..0x200usize).rev() {
                        let mut sx = 16
                            * if offs < 0x100 { (offs % 0x80) / 8 } else { (offs % 0x80) / 8 + 16 };
                        let mut sy =
                            16 * if (offs % 0x100) < 0x80 { offs % 8 } else { (offs % 8) + 8 };
                        sx = 496 - sx;
                        if flip {
                            sx = 496 - sx;
                            sy = 240 - sy;
                        }
                        let code =
                            usize::from(self.bnj_bgram[offs] >> 4) + ((offs & 0x80) >> 3) + 32;
                        let tile_base = (code % self.num_bg_tiles) * 256;
                        for py in 0..16usize {
                            let ty = if flip { 15 - py } else { py };
                            let row = (sy + py) * 512 + sx;
                            for px in 0..16usize {
                                let tx = if flip { 15 - px } else { px };
                                self.bnj_bg_idx[row + px] =
                                    8 + self.bg_tiles[tile_base + ty * 16 + tx];
                            }
                        }
                    }
                    let mut scroll = i32::from(self.bnj_scroll[0] & 0x02) * 128 + 511
                        - i32::from(self.bnj_scroll[1]);
                    if !flip {
                        scroll = 767 - scroll;
                    }
                    for y in 0..256usize {
                        let dst_row = y * 256;
                        let src_row = y * 512;
                        for x in 0..256usize {
                            let sx = ((x as i32 - scroll).rem_euclid(512)) as usize;
                            self.screen_idx[dst_row + x] = self.bnj_bg_idx[src_row + sx];
                        }
                    }
                    self.draw_chars(true, 0, 1);
                    self.draw_sprites(0, 0, 0, false, 0, 0x20);
                    self.draw_chars(true, 0, 0);
                } else {
                    self.draw_chars(false, 0, -1);
                    self.draw_sprites(0, 0, 0, false, 0, 0x20);
                }
            }
            BtimeVariant::Zoar => {
                let pal = self.btime_palette;
                if (self.bnj_scroll[0] & 0x04) != 0 {
                    let tmap = self.zoar_scrollram;
                    self.draw_background_map(tmap, pal, 0);
                    self.draw_chars(true, pal + 1, -1);
                } else {
                    self.draw_chars(false, pal + 1, -1);
                }
                self.draw_sprites(pal + 1, 1, 2, false, 0x1F, 0x20);
                self.draw_sprites(pal + 1, 1, 2, false, 0x00, 0x20);
            }
            BtimeVariant::Lnc => {
                self.draw_chars(false, 0, -1);
                self.draw_sprites(0, 1, 2, false, 0, 0x20);
            }
            BtimeVariant::Mmonkey | BtimeVariant::Dommy | BtimeVariant::Scregg => {
                self.draw_chars(false, 0, -1);
                self.draw_sprites(0, 0, 0, false, 0, 0x20);
            }
            BtimeVariant::Disco => {
                let pal = self.btime_palette;
                self.draw_chars(false, pal, -1);
                self.draw_sprites(pal, 0, 0, true, 0, 1);
            }
        }

        let x0 = self.variant.vis_x0();
        let w = self.variant.vis_width() as usize;
        let dst = self.fb.rgba_mut();
        for y in 0..VIS_H {
            let src_row = (VIS_Y0 + y) * 256 + x0;
            let dst_row = y * w * 4;
            for x in 0..w {
                let pen = usize::from(self.screen_idx[src_row + x] & 0x3F);
                let rgba = self.palette_rgba[pen];
                let d = dst_row + x * 4;
                dst[d..d + 4].copy_from_slice(&rgba);
            }
        }
    }
}

/// Default factory DIP switches per game from MAME `btime.cpp`.
fn default_dips(shortname: &str, variant: BtimeVariant) -> (u8, u8) {
    match variant {
        BtimeVariant::Btime => match shortname {
            "btime3" | "btimem" => (0x3F, 0x0F),
            _ => (0x3F, 0xEB),
        },
        BtimeVariant::Lnc => (0x3F, 0xFF),
        BtimeVariant::Mmonkey => (0x3F, 0xE9),
        BtimeVariant::Bnj => (0x3F, 0xF7),
        BtimeVariant::Zoar => (0x3F, 0xEF),
        BtimeVariant::Disco => (0xC0, 0x00),
        BtimeVariant::Dommy | BtimeVariant::Scregg => (0x3F, 0x85),
    }
}

/// Temporary `forge_deco16::Bus` adapter for stepping the main CPU.
struct MainBus<'a> {
    board: &'a mut BtimeBoard,
}

impl Deco16Bus for MainBus<'_> {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        self.board.main_read(addr)
    }

    #[inline]
    fn write(&mut self, addr: u16, value: u8) {
        self.board.main_write(addr, value);
    }

    #[inline]
    fn fetch_opcode(&mut self, addr: u16) -> u8 {
        let mut res = self.board.main_read(addr);
        if self.board.variant.uses_cpu7() && self.board.cpu7_had_written {
            self.board.cpu7_had_written = false;
            if (addr & 0x0104) == 0x0104 {
                res = apply_bit_permutation(res, CPU7_BIT_MAP, 0);
            }
        }
        res
    }

    #[inline]
    fn irq(&mut self) -> bool {
        self.board.main_irq_hold || self.board.main_irq_line
    }

    #[inline]
    fn nmi(&mut self) -> bool {
        self.board.main_nmi_line
    }
}

/// Separate audio RAM wrapper so `AudioBus` can borrow both board and audio RAM cleanly.
struct AudioBus<'a> {
    board: &'a mut BtimeBoard,
    ram: &'a mut [u8; 0x400],
}

impl Bus6502 for AudioBus<'_> {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        self.board.audio_read(addr, self.ram)
    }

    #[inline]
    fn write(&mut self, addr: u16, value: u8) {
        self.board.audio_write(addr, value, self.ram);
    }

    #[inline]
    fn irq(&mut self) -> bool {
        self.board.audio_irq
    }

    #[inline]
    fn nmi(&mut self) -> bool {
        self.board.audio_nmi_enable && self.board.audio_nmi_clk
    }
}

/// Complete `btime` board wrapper holding CPUs and `audio_ram` alongside [`BtimeBoard`] to keep
/// disjoint borrows during CPU stepping without allocation.
pub struct BtimeDriver {
    main_cpu: Deco16Cpu,
    audio_cpu: Cpu6502,
    board: BtimeBoard,
    audio_ram: [u8; 0x400],
}

impl BtimeDriver {
    /// Instantiates a new [`BtimeDriver`] from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let board = BtimeBoard::new(rom_set, config)?;
        let main_decryptor = if board.variant.uses_deco222() {
            DecryptorConfig::deco222()
        } else {
            DecryptorConfig::Identity
        };
        let mut drv = Self {
            main_cpu: Deco16Cpu::with_config(Deco16Config::encrypted_6502(main_decryptor)),
            audio_cpu: Cpu6502::new(Cpu6502Variant::Nmos),
            board,
            audio_ram: [0; 0x400],
        };
        drv.apply_config(config);
        drv.reset();
        Ok(drv)
    }
}

impl ArcadeDriver for BtimeDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.board.desc
    }

    fn hardware_summary(&self) -> String {
        let cpu_name = if self.board.variant.uses_cpu7() {
            "DECO CPU-7"
        } else if self.board.variant.uses_deco222() {
            "DECO C10707"
        } else {
            "MOS 6502"
        };
        if self.board.variant.has_audio_cpu() {
            format!(
                "{cpu_name} @ {} kHz + 6502 @ 500 kHz + 2x AY-3-8910",
                self.board.variant.main_cpu_hz() / 1000
            )
        } else {
            format!("{cpu_name} @ 1500 kHz + 2x AY-3-8910")
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.input = *input;
        self.board.update_coin_interrupts();
        self.board.synth.begin_frame();

        let base_main = u64::from(self.board.variant.main_cycles_per_line());
        let main_per_line =
            ((base_main * u64::from(self.board.cpu_speed_percent)) / 100).max(1) as u32;
        let audio_per_line: u32 = 32; // 500 kHz = 6 MHz / 12, 384 / 12 = 32
        let ay_per_line = self.board.variant.ay_clocks_per_line();
        let has_audio_cpu = self.board.variant.has_audio_cpu();
        let is_scregg = matches!(self.board.variant, BtimeVariant::Dommy | BtimeVariant::Scregg);

        // Frames start at VBLANK (line 248 of 272), on each CPU's clock. The 8VCK timers first
        // fire at line 0, so line 248 changes nothing at power on.
        let (main_start, _) = crate::frame::bounds(
            self.main_cpu.cycles(),
            u64::from(main_per_line) * u64::from(TOTAL_LINES),
        );
        let (audio_start, _) = crate::frame::bounds(
            self.audio_cpu.cycles(),
            u64::from(audio_per_line) * u64::from(TOTAL_LINES),
        );
        for l in 0..TOTAL_LINES {
            let scanline = (248 + l) % TOTAL_LINES;
            self.board.vblank = !(8..248).contains(&scanline);

            if (scanline & 7) == 0 && (l != 0 || main_start >= 0) {
                let phase = (scanline & 8) != 0;
                if has_audio_cpu {
                    self.board.audio_nmi_clk = phase;
                }
                if is_scregg {
                    self.board.main_irq_line = phase;
                }
            }

            // Step main CPU for one scanline.
            let main_target = (main_start + i64::from(main_per_line) * i64::from(l + 1)) as u64;
            while self.main_cpu.cycles() < main_target {
                let mut bus = MainBus { board: &mut self.board };
                self.main_cpu.step(&mut bus);
            }

            // Step audio CPU for one scanline (when present).
            if has_audio_cpu {
                let audio_target =
                    (audio_start + i64::from(audio_per_line) * i64::from(l + 1)) as u64;
                while self.audio_cpu.cycles() < audio_target {
                    let mut bus = AudioBus { board: &mut self.board, ram: &mut self.audio_ram };
                    self.audio_cpu.step(&mut bus);
                }
            }

            self.board.synth.advance_ay_clocks(ay_per_line, render_audio);
        }

        self.board.synth.finish_frame(REFRESH_HZ_MILLI, render_audio);
        if render_video {
            self.board.render_frame();
        }
    }

    fn reset(&mut self) {
        self.board.work_ram.fill(0);
        self.audio_ram.fill(0);
        self.board.videoram.fill(0);
        self.board.colorram.fill(0);
        self.board.bnj_bgram.fill(0);
        self.board.disco_charram.fill(0);
        self.board.disco_spriteram.fill(0);
        self.board.palette_ram.fill(0);
        self.board.zoar_scrollram.fill(0);
        self.board.mmonkey_ram.fill(0);
        self.board.palette_rgba = self.board.prom_palette;
        self.board.flip_screen = false;
        self.board.btime_palette = 0;
        self.board.lnc_charbank = 1;
        self.board.bnj_scroll = [0; 2];
        self.board.prot_command = 0;
        self.board.prot_status = 0;
        self.board.prot_value = 0;
        self.board.prot_ret = 0;
        self.board.cpu7_had_written = false;
        self.board.main_irq_hold = false;
        self.board.main_irq_line = false;
        self.board.main_nmi_line = false;
        self.board.prev_coin1 = false;
        self.board.prev_coin2 = false;
        self.board.sound_latch = 0;
        self.board.audio_irq = false;
        self.board.audio_nmi_enable = false;
        self.board.audio_nmi_clk = false;
        self.board.vblank = false;
        self.main_cpu.reset();
        self.audio_cpu.reset();
        self.board.synth.reset();
        self.board.fb.clear([0, 0, 0, 0xFF]);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.board.fb.width(),
            height: self.board.fb.height(),
            rgba: self.board.fb.rgba(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.board.synth.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.board.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
        if config.dip_a != 0 {
            self.board.dsw1_base = config.dip_a;
        }
        if config.dip_b != 0 {
            self.board.dsw2_base = config.dip_b;
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BTIM", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.board.synth.state(io);
            self.board.work_ram.state(io);
            self.audio_ram.state(io);
            self.board.videoram.state(io);
            self.board.colorram.state(io);
            self.board.bnj_bgram.state(io);
            self.board.disco_charram.state(io);
            self.board.disco_spriteram.state(io);
            self.board.palette_ram.state(io);
            self.board.zoar_scrollram.state(io);
            self.board.mmonkey_ram.state(io);
            self.board.flip_screen.state(io);
            self.board.btime_palette.state(io);
            self.board.lnc_charbank.state(io);
            self.board.bnj_scroll.state(io);
            self.board.prot_command.state(io);
            self.board.prot_status.state(io);
            self.board.prot_value.state(io);
            self.board.prot_ret.state(io);
            self.board.cpu7_had_written.state(io);
            self.board.main_irq_hold.state(io);
            self.board.main_irq_line.state(io);
            self.board.main_nmi_line.state(io);
            self.board.prev_coin1.state(io);
            self.board.prev_coin2.state(io);
            self.board.sound_latch.state(io);
            self.board.audio_irq.state(io);
            self.board.audio_nmi_enable.state(io);
            self.board.audio_nmi_clk.state(io);
            self.board.vblank.state(io);
            if io.loading() && !self.board.has_prom {
                for i in 0..16 {
                    self.board.palette_rgba[i] = decode_bgr233_inverted(self.board.palette_ram[i]);
                }
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.work_ram)
    }
}

/// Constructs a `btime`-family arcade driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(BtimeDriver::new(rom_set, config)?))
}

/// Returns all 16 ROM set descriptors for the `btime` board family.
#[must_use]
pub fn rom_sets() -> &'static [&'static RomSetDesc] {
    ROM_SETS
}
