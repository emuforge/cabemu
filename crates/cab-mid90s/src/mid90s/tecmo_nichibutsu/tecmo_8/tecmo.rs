//! Tecmo 8-bit Z80 arcade board driver (`rygar`, `gemini`, `silkworm`, `backfirt` and clones).
//!
//! Hardware overview (from audited MAME `mame0289` BSD-3-Clause `src/mame/tecmo/tecmo.cpp`
//! and `src/mame/shared/tecmo_spr.cpp`):
//! - Main CPU: Zilog Z80 @ 6.0 MHz (`rygar`) or 8.0 MHz (`gemini`, `silkworm`, `backfirt`),
//!   VBlank maskable `/INT` (`HOLD_LINE`), 2 KiB ROM bank window at `$F000..=$F7FF`.
//! - Sound CPU: Zilog Z80 @ 4.0 MHz (4.03 MHz on `geminib`), command NMI from main CPU `$F806`
//!   with separate acknowledge, maskable `/INT` driven by Yamaha OPL timers.
//! - Audio:
//!   - `rygar`: Yamaha YM3526 (OPL) @ 4.0 MHz + OKI MSM5205 @ 400 kHz (`/48`, 4-bit ADPCM).
//!   - `gemini` / `silkworm` / `backfirt`: Yamaha YM3812 (OPL2) @ 4.0 MHz + OKI MSM5205 @ 384 kHz
//!     (`/48`, 4-bit ADPCM; omitted on `geminib`, `silkwormp`, `silkwormb`, `silkwormb2`, `backfirtb`).
//!   - Native-rate OPL and MSM5205 buffers are resampled cleanly via `cab_sched::AudioMixer`.
//! - Video: `256 x 224` visible (`y = 16..240`, `ROT0` except `gemini*` `ROT90`), 1024-entry
//!   big-endian `xBRG_444` palette, three 4bpp packed tilemaps (`BG` 16x16, `FG` 16x16 with
//!   `scrolldx = -48`, `TX` 8x8), and chained 8x8..64x64 sprites with 4-level tile priority.
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM5205, OPL, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_msm5205::{BitWidth, Msm5205};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{DecodedGfx, SoundLatch, dip_override, expand4};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Tecmo 8-bit Z80 hardware (`rygar`, `silkworm`, `gemini`, `backfirt`).
pub const DRIVER_ID: &str = "tecmo";

/// Visible framebuffer width in pixels.
const SCREEN_WIDTH: usize = 256;
/// Visible framebuffer height in pixels.
const SCREEN_HEIGHT: usize = 224;
/// Total vertical scanlines (`VTOTAL = 264`).
const TOTAL_SCANLINES: usize = 264;
/// First visible scanline (`VBEND = 16`).
const VIS_Y_START: usize = 16;
/// First blank scanline (`VBSTART = 240`).
const VIS_Y_END: usize = 240;
/// Slices per frame (`132` slices = 2 scanlines per slice, ~7.8 kHz inter-CPU sync).
const SLICES_PER_FRAME: usize = 132;

/// Chained sprite tile offset layout matching `tecmo_spr.cpp`.
const SPRITE_LAYOUT: [[usize; 8]; 8] = [
    [0, 1, 4, 5, 16, 17, 20, 21],
    [2, 3, 6, 7, 18, 19, 22, 23],
    [8, 9, 12, 13, 24, 25, 28, 29],
    [10, 11, 14, 15, 26, 27, 30, 31],
    [32, 33, 36, 37, 48, 49, 52, 53],
    [34, 35, 38, 39, 50, 51, 54, 55],
    [40, 41, 44, 45, 56, 57, 60, 61],
    [42, 43, 46, 47, 58, 59, 62, 63],
];

/// Main CPU memory map layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MainMapKind {
    Rygar,
    Gemini,
    Silkworm,
}

/// Sound CPU memory map and audio chip layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SoundMapKind {
    Rygar,
    Gemini,
    GeminiBootleg,
    SilkwormJ,
    SilkwormProto,
}

/// Input port wiring profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InputProfile {
    Rygar,
    Gemini,
    Backfirt,
    Silkworm,
    SilkwormProto,
}

/// Static hardware profile for one Tecmo 8-bit set.
#[derive(Clone, Copy, Debug)]
struct HardwareProfile {
    video_type: u8,
    main_map: MainMapKind,
    sound_map: SoundMapKind,
    input_profile: InputProfile,
    main_clock_hz: u64,
    sound_clock_hz: u64,
    msm_clock_hz: u64,
    has_msm: bool,
    is_ym3812: bool,
    refresh_hz: f64,
}

impl HardwareProfile {
    fn for_shortname(name: &str) -> Self {
        match name {
            "rygar" | "rygar2" | "rygar3" | "rygarj" | "rygarj2" => Self {
                video_type: 0,
                main_map: MainMapKind::Rygar,
                sound_map: SoundMapKind::Rygar,
                input_profile: InputProfile::Rygar,
                main_clock_hz: 6_000_000,
                sound_clock_hz: 4_000_000,
                msm_clock_hz: 400_000,
                has_msm: true,
                is_ym3812: false,
                refresh_hz: 59.1856,
            },
            "gemini" | "geminij" => Self {
                video_type: 2,
                main_map: MainMapKind::Gemini,
                sound_map: SoundMapKind::Gemini,
                input_profile: InputProfile::Gemini,
                main_clock_hz: 8_000_000,
                sound_clock_hz: 4_000_000,
                msm_clock_hz: 384_000,
                has_msm: true,
                is_ym3812: true,
                refresh_hz: 59.1856,
            },
            "geminib" => Self {
                video_type: 2,
                main_map: MainMapKind::Gemini,
                sound_map: SoundMapKind::GeminiBootleg,
                input_profile: InputProfile::Gemini,
                main_clock_hz: 8_000_000,
                sound_clock_hz: 4_030_000,
                msm_clock_hz: 0,
                has_msm: false,
                is_ym3812: true,
                refresh_hz: 59.6295,
            },
            "backfirt" => Self {
                video_type: 2,
                main_map: MainMapKind::Gemini,
                sound_map: SoundMapKind::Gemini,
                input_profile: InputProfile::Backfirt,
                main_clock_hz: 8_000_000,
                sound_clock_hz: 4_000_000,
                msm_clock_hz: 384_000,
                has_msm: true,
                is_ym3812: true,
                refresh_hz: 59.1856,
            },
            "backfirtb" => Self {
                video_type: 2,
                main_map: MainMapKind::Gemini,
                sound_map: SoundMapKind::SilkwormProto,
                input_profile: InputProfile::Backfirt,
                main_clock_hz: 8_000_000,
                sound_clock_hz: 4_000_000,
                msm_clock_hz: 0,
                has_msm: false,
                is_ym3812: true,
                refresh_hz: 59.1856,
            },
            "silkworm" => Self {
                video_type: 1,
                main_map: MainMapKind::Silkworm,
                sound_map: SoundMapKind::Gemini,
                input_profile: InputProfile::Silkworm,
                main_clock_hz: 8_000_000,
                sound_clock_hz: 4_000_000,
                msm_clock_hz: 384_000,
                has_msm: true,
                is_ym3812: true,
                refresh_hz: 59.1856,
            },
            "silkwormj" => Self {
                video_type: 1,
                main_map: MainMapKind::Silkworm,
                sound_map: SoundMapKind::SilkwormJ,
                input_profile: InputProfile::Silkworm,
                main_clock_hz: 8_000_000,
                sound_clock_hz: 4_000_000,
                msm_clock_hz: 384_000,
                has_msm: true,
                is_ym3812: true,
                refresh_hz: 59.1856,
            },
            _ => Self {
                // silkwormp, silkwormb, silkwormb2
                video_type: 1,
                main_map: MainMapKind::Silkworm,
                sound_map: SoundMapKind::SilkwormProto,
                input_profile: InputProfile::SilkwormProto,
                main_clock_hz: 8_000_000,
                sound_clock_hz: 4_000_000,
                msm_clock_hz: 0,
                has_msm: false,
                is_ym3812: true,
                refresh_hz: 59.1856,
            },
        }
    }
}

/// Constructs a boxed [`TecmoBoard`] driver instance.
///
/// # Errors
/// Returns an error string if required ROM regions are missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(TecmoBoard::new(roms, config)?))
}

/// Decodes big-endian `xBRG_444` (`hi = xxxxBBBB`, `lo = RRRRGGGG`) into RGBA8888.
#[inline]
const fn decode_xbrg444_be(hi: u8, lo: u8) -> [u8; 4] {
    [expand4(lo >> 4), expand4(lo & 0x0F), expand4(hi & 0x0F), 0xFF]
}

/// Tecmo 8-bit Z80 arcade board implementation (`rygar`, `gemini`, `silkworm`, `backfirt`).
pub struct TecmoBoard {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,
    hw: HardwareProfile,

    // Immutable ROM and decoded graphics
    main_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    adpcm_rom: Vec<u8>,
    tx_gfx: DecodedGfx,
    fg_gfx: DecodedGfx,
    bg_gfx: DecodedGfx,
    spr_gfx: DecodedGfx,

    // CPUs
    main_cpu: Z80Cpu,
    sound_cpu: Z80Cpu,

    // Volatile RAM
    work_ram: [u8; 0x1000],
    tx_ram: [u8; 0x0800],
    fg_ram: [u8; 0x0400],
    bg_ram: [u8; 0x0400],
    sprite_ram: [u8; 0x0800],
    palette_ram: [u8; 0x0800],
    palette: [[u8; 4]; 1024],
    sound_ram: [u8; 0x0800],
    sound_patch_ram: [u8; 0x0080],

    // Video registers and per-scanline scroll latches
    fg_scroll: [u8; 3],
    bg_scroll: [u8; 3],
    fg_scroll_x_line: [u16; SCREEN_HEIGHT],
    fg_scroll_y_line: [u8; SCREEN_HEIGHT],
    bg_scroll_x_line: [u16; SCREEN_HEIGHT],
    bg_scroll_y_line: [u8; SCREEN_HEIGHT],
    flip_screen: bool,
    main_bank: u8,

    // Interrupt & sound latch state
    main_irq_pending: bool,
    sound_nmi_pending: bool,
    sound_latch: SoundLatch,

    // Audio chips: Yamaha OPL (YM3526 / YM3812) + OKI MSM5205
    opl: Opl,
    opl_cycle_accum: u64,
    msm: Msm5205,
    msm_cycle_accum: u64,
    adpcm_end: u8,
    adpcm_pos: u16,
    adpcm_toggle: bool,
    adpcm_enabled: bool,
    adpcm_vol: u8,
    opl_scratch: Vec<i16>,
    msm_scratch: Vec<i16>,

    // Input and output buffers
    input: FrameInput,
    framebuffer: Framebuffer,
    prio_buf: Vec<u8>,
    audio_mixer: AudioMixer,
    frame_count: u64,
}

impl TecmoBoard {
    /// Creates a new Tecmo 8-bit board from loaded ROM regions and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(roms: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let hw = HardwareProfile::for_shortname(roms.desc.shortname);
        let raw_main = roms.require_region("maincpu")?;
        let raw_sound = roms.require_region("soundcpu")?;
        let raw_tx = roms.require_region("txtiles")?;
        let raw_fg = roms.require_region("fgtiles")?;
        let raw_bg = roms.require_region("bgtiles")?;
        let raw_spr = roms.require_region("sprites")?;
        let adpcm_rom = roms.region("adpcm").map(<[u8]>::to_vec).unwrap_or_default();

        let mut main_rom = vec![0xFFu8; 0x20000];
        let mlen = raw_main.len().min(0x20000);
        main_rom[..mlen].copy_from_slice(&raw_main[..mlen]);

        let mut sound_rom = vec![0xFFu8; 0x8000];
        let slen = raw_sound.len().min(0x8000);
        sound_rom[..slen].copy_from_slice(&raw_sound[..slen]);

        // Decode 8x8x4 packed MSB-first tiles (`txtiles` and `sprites`)
        const PLANES_4: [usize; 4] = [0, 1, 2, 3];
        const X_PACKED_8: [usize; 8] = [0, 4, 8, 12, 16, 20, 24, 28];
        const Y_PACKED_8: [usize; 8] = [0, 32, 64, 96, 128, 160, 192, 224];
        let tx_gfx = DecodedGfx::decode(raw_tx, &PLANES_4, &X_PACKED_8, &Y_PACKED_8, 256, 0);
        let spr_gfx = DecodedGfx::decode(raw_spr, &PLANES_4, &X_PACKED_8, &Y_PACKED_8, 256, 0);

        // Decode 16x16x4 row-2x2-group packed MSB-first tiles (`fgtiles` and `bgtiles`)
        const X_PACKED_16: [usize; 16] =
            [0, 4, 8, 12, 16, 20, 24, 28, 256, 260, 264, 268, 272, 276, 280, 284];
        const Y_PACKED_16: [usize; 16] =
            [0, 32, 64, 96, 128, 160, 192, 224, 512, 544, 576, 608, 640, 672, 704, 736];
        let fg_gfx = DecodedGfx::decode(raw_fg, &PLANES_4, &X_PACKED_16, &Y_PACKED_16, 1024, 0);
        let bg_gfx = DecodedGfx::decode(raw_bg, &PLANES_4, &X_PACKED_16, &Y_PACKED_16, 1024, 0);

        let opl = if hw.is_ym3812 { Opl::ym3812() } else { Opl::ym3526() };
        let mut msm = Msm5205::new();
        msm.set_bit_width(BitWidth::Bit4);
        msm.set_s1_s2(true, false); // /48 prescaler (S48_4B)
        msm.set_reset(true);

        let mut board = Self {
            rom_set: roms.desc,
            config: *config,
            hw,
            main_rom,
            sound_rom,
            adpcm_rom,
            tx_gfx,
            fg_gfx,
            bg_gfx,
            spr_gfx,
            main_cpu: crate::z80::power_on(),
            sound_cpu: crate::z80::power_on(),
            work_ram: [0; 0x1000],
            tx_ram: [0; 0x0800],
            fg_ram: [0; 0x0400],
            bg_ram: [0; 0x0400],
            sprite_ram: [0; 0x0800],
            palette_ram: [0; 0x0800],
            palette: [[0, 0, 0, 0xFF]; 1024],
            sound_ram: [0; 0x0800],
            sound_patch_ram: [0; 0x0080],
            fg_scroll: [0; 3],
            bg_scroll: [0; 3],
            fg_scroll_x_line: [0; SCREEN_HEIGHT],
            fg_scroll_y_line: [0; SCREEN_HEIGHT],
            bg_scroll_x_line: [0; SCREEN_HEIGHT],
            bg_scroll_y_line: [0; SCREEN_HEIGHT],
            flip_screen: false,
            main_bank: 0,
            main_irq_pending: false,
            sound_nmi_pending: false,
            sound_latch: SoundLatch::default(),
            opl,
            opl_cycle_accum: 0,
            msm,
            msm_cycle_accum: 0,
            adpcm_end: 0,
            adpcm_pos: 0,
            adpcm_toggle: false,
            adpcm_enabled: false,
            adpcm_vol: 15,
            opl_scratch: Vec::with_capacity(1024),
            msm_scratch: Vec::with_capacity(1024),
            input: FrameInput::default(),
            framebuffer: Framebuffer::new(SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
            prio_buf: vec![0; SCREEN_WIDTH * SCREEN_HEIGHT],
            audio_mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
        };
        board.reset();
        Ok(board)
    }

    fn rebuild_palette(&mut self) {
        for i in 0..1024 {
            let hi = self.palette_ram[i * 2];
            let lo = self.palette_ram[i * 2 + 1];
            self.palette[i] = decode_xbrg444_be(hi, lo);
        }
    }

    fn write_palette(&mut self, offset: usize, val: u8) {
        let idx = offset & 0x7FF;
        self.palette_ram[idx] = val;
        let entry = idx >> 1;
        self.palette[entry] =
            decode_xbrg444_be(self.palette_ram[entry * 2], self.palette_ram[entry * 2 + 1]);
    }

    fn read_joy1(&self) -> u8 {
        let p = self.input.pads[0];
        let mut v = 0u8;
        if p.has(ArcadePad::LEFT) {
            v |= 0x01;
        }
        if p.has(ArcadePad::RIGHT) {
            v |= 0x02;
        }
        if p.has(ArcadePad::DOWN) {
            v |= 0x04;
        }
        if p.has(ArcadePad::UP) {
            v |= 0x08;
        }
        v
    }

    fn read_buttons1(&self) -> u8 {
        let p = self.input.pads[0];
        let mut v = 0u8;
        match self.hw.input_profile {
            InputProfile::Rygar => {
                if p.has(ArcadePad::BTN1) {
                    v |= 0x01;
                }
                if p.has(ArcadePad::BTN2) {
                    v |= 0x02;
                }
                if p.has(ArcadePad::SERVICE) || self.input.service_active {
                    v |= 0x04;
                }
            }
            InputProfile::Gemini | InputProfile::Backfirt => {
                if p.has(ArcadePad::BTN2) {
                    v |= 0x01;
                }
                if p.has(ArcadePad::BTN1) {
                    v |= 0x02;
                }
            }
            InputProfile::Silkworm | InputProfile::SilkwormProto => {
                if p.has(ArcadePad::BTN2) {
                    v |= 0x01;
                }
                if p.has(ArcadePad::BTN1) {
                    v |= 0x02;
                }
                if p.has(ArcadePad::BTN3) {
                    v |= 0x04;
                }
            }
        }
        v
    }

    fn read_joy2(&self) -> u8 {
        let p = self.input.pads[1];
        let mut v = 0u8;
        let swap_lr = matches!(self.hw.input_profile, InputProfile::Rygar | InputProfile::Backfirt);
        if swap_lr {
            if p.has(ArcadePad::RIGHT) {
                v |= 0x01;
            }
            if p.has(ArcadePad::LEFT) {
                v |= 0x02;
            }
        } else {
            if p.has(ArcadePad::LEFT) {
                v |= 0x01;
            }
            if p.has(ArcadePad::RIGHT) {
                v |= 0x02;
            }
        }
        if p.has(ArcadePad::DOWN) {
            v |= 0x04;
        }
        if p.has(ArcadePad::UP) {
            v |= 0x08;
        }
        v
    }

    fn read_buttons2(&self) -> u8 {
        let p = self.input.pads[1];
        let mut v = 0u8;
        match self.hw.input_profile {
            InputProfile::Rygar => {
                if p.has(ArcadePad::BTN1) {
                    v |= 0x01;
                }
                if p.has(ArcadePad::BTN2) {
                    v |= 0x02;
                }
            }
            InputProfile::Gemini | InputProfile::Backfirt => {
                if p.has(ArcadePad::BTN2) {
                    v |= 0x01;
                }
                if p.has(ArcadePad::BTN1) {
                    v |= 0x02;
                }
            }
            InputProfile::Silkworm | InputProfile::SilkwormProto => {
                if p.has(ArcadePad::BTN2) {
                    v |= 0x01;
                }
                if p.has(ArcadePad::BTN1) {
                    v |= 0x02;
                }
                if p.has(ArcadePad::BTN3) {
                    v |= 0x04;
                }
            }
        }
        v
    }

    fn read_sys(&self, idx: u8) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0u8;
        match (self.hw.input_profile, idx) {
            (InputProfile::Rygar, 0) => {
                if p2.has(ArcadePad::START) {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::START) {
                    v |= 0x02;
                }
                if p2.has(ArcadePad::COIN) {
                    v |= 0x04;
                }
                if p1.has(ArcadePad::COIN) {
                    v |= 0x08;
                }
            }
            (InputProfile::Gemini, 1) => {
                if p1.has(ArcadePad::START) {
                    v |= 0x01;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x02;
                }
                if p1.has(ArcadePad::COIN) {
                    v |= 0x04;
                }
                if p2.has(ArcadePad::COIN) {
                    v |= 0x08;
                }
            }
            (InputProfile::Backfirt, 1) => {
                if p2.has(ArcadePad::START) {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::START) {
                    v |= 0x02;
                }
                if p1.has(ArcadePad::COIN) {
                    v |= 0x04;
                }
                if p2.has(ArcadePad::COIN) {
                    v |= 0x08;
                }
            }
            (InputProfile::Silkworm, 2) => {
                if p1.has(ArcadePad::START) {
                    v |= 0x01;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x02;
                }
                if p1.has(ArcadePad::COIN) {
                    v |= 0x04;
                }
                if p2.has(ArcadePad::COIN) {
                    v |= 0x08;
                }
            }
            (InputProfile::SilkwormProto, 2) => {
                if p1.has(ArcadePad::START) {
                    v |= 0x01;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x02;
                }
                if p2.has(ArcadePad::COIN) {
                    v |= 0x04;
                }
                if p1.has(ArcadePad::COIN) {
                    v |= 0x08;
                }
            }
            (InputProfile::SilkwormProto, 3) if p1.has(ArcadePad::BTN4) => {
                v |= 0x01;
            }
            _ => {}
        }
        v
    }

    fn read_dswa(&self) -> u8 {
        let def = match self.hw.input_profile {
            InputProfile::Rygar => 0x40, // Upright, 3 lives, 1C/1C
            InputProfile::Gemini | InputProfile::Backfirt => 0x00,
            InputProfile::Silkworm | InputProfile::SilkwormProto => 0x80, // Demo sounds On
        };
        dip_override(self.input.dip_a, self.config.dip_a, def)
    }

    fn read_dswb(&self) -> u8 {
        let def = match self.hw.input_profile {
            InputProfile::Rygar => {
                let diff = match self.config.difficulty {
                    Difficulty::Default
                    | Difficulty::Easiest
                    | Difficulty::Easy
                    | Difficulty::Normal => 0x00,
                    Difficulty::Hard => 0x10,
                    Difficulty::Hardest => 0x30,
                };
                0x80 | diff // Allow continue = Yes
            }
            InputProfile::Gemini => {
                // Demo sounds On (0x00), 3 lives (0x00)
                match self.config.difficulty {
                    Difficulty::Default
                    | Difficulty::Easiest
                    | Difficulty::Easy
                    | Difficulty::Normal => 0x00,
                    Difficulty::Hard => 0x04,
                    Difficulty::Hardest => 0x0C,
                }
            }
            InputProfile::Backfirt => 0x40,
            InputProfile::Silkworm => match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x10,
                Difficulty::Default | Difficulty::Normal => 0x30,
                Difficulty::Hard => 0x40,
                Difficulty::Hardest => 0x50,
            }, // Allow continue = Yes (0x00)
            InputProfile::SilkwormProto => 0x60,
        };
        dip_override(self.input.dip_b, self.config.dip_b, def)
    }

    fn adpcm_start_w(&mut self, data: u8) {
        if !self.hw.has_msm {
            return;
        }
        self.adpcm_pos = u16::from(data) << 8;
        self.adpcm_toggle = false;
        self.adpcm_enabled = true;
        self.msm.set_reset(false);
    }

    fn step_adpcm_vck(&mut self) {
        if !self.adpcm_enabled || self.adpcm_rom.is_empty() {
            return;
        }
        let byte = self.adpcm_rom[usize::from(self.adpcm_pos) % self.adpcm_rom.len()];
        if self.adpcm_toggle {
            self.msm.write_data(byte & 0x0F);
            let hi = (self.adpcm_pos >> 8) as u8;
            self.adpcm_pos = self.adpcm_pos.wrapping_add(1);
            if (self.adpcm_pos & 0xFF) == 0 && hi == self.adpcm_end {
                self.adpcm_enabled = false;
                self.msm.set_reset(true);
            }
        } else {
            self.msm.write_data(byte >> 4);
        }
        self.adpcm_toggle = !self.adpcm_toggle;
    }

    fn step_sound_chips(&mut self, sound_cycles: u64, render_audio: bool) {
        // OPL runs at sound_clock_hz, 72 clocks per native sample (~55,555 Hz at 4 MHz).
        let opl_div = u64::from(self.opl.clocks_per_sample());
        self.opl_cycle_accum += sound_cycles;
        let opl_samples = self.opl_cycle_accum / opl_div;
        self.opl_cycle_accum %= opl_div;

        if opl_samples > 0 {
            if render_audio {
                for _ in 0..opl_samples {
                    self.opl_scratch.push(self.opl.step_sample());
                }
            } else {
                self.opl.step_timers_only(opl_samples as u32);
            }
        }

        // MSM5205 runs at hw.msm_clock_hz (/48 prescaler -> ~8.33 kHz or 8.0 kHz).
        // Always emit one sample per VCK period across the full frame so partial-frame
        // ADPCM hits are never time-stretched during resampling.
        if self.hw.has_msm && self.hw.msm_clock_hz > 0 {
            let vck_denom = self.hw.sound_clock_hz * 48;
            self.msm_cycle_accum += sound_cycles * self.hw.msm_clock_hz;
            let vck_ticks = self.msm_cycle_accum / vck_denom;
            self.msm_cycle_accum %= vck_denom;

            for _ in 0..vck_ticks {
                let sample = if self.adpcm_enabled {
                    self.step_adpcm_vck();
                    let decoded = self.msm.step_vck();
                    ((i32::from(decoded) * i32::from(self.adpcm_vol)) / 15).clamp(-32768, 32767)
                        as i16
                } else {
                    0
                };
                if render_audio {
                    self.msm_scratch.push(sample);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tilemap_16_layer(
        rgba: &mut [u8],
        prio: &mut [u8],
        gfx: &DecodedGfx,
        ram: &[u8; 0x0400],
        palette: &[[u8; 4]; 1024],
        color_offset: usize,
        scroll_x_line: &[u16; SCREEN_HEIGHT],
        scroll_y_line: &[u8; SCREEN_HEIGHT],
        gemini_format: bool,
        flip: bool,
        prio_bit: u8,
    ) {
        for sy in 0..SCREEN_HEIGHT {
            let raw_sx = i32::from(scroll_x_line[sy]);
            let raw_sy = i32::from(scroll_y_line[sy]);
            let map_y = if flip {
                (255 - (sy as i32 + VIS_Y_START as i32) + raw_sy) & 255
            } else {
                (sy as i32 + VIS_Y_START as i32 + raw_sy) & 255
            } as usize;
            let ty = map_y >> 4;
            let py = map_y & 15;
            let dst_row = sy * SCREEN_WIDTH;

            for sx in 0..SCREEN_WIDTH {
                // MAME `set_scrolldx(-48, 256 + 48)`:
                let map_x = if flip {
                    (511 - (sx as i32 + 256 + 48) - raw_sx) & 511
                } else {
                    (sx as i32 + raw_sx - 48) & 511
                } as usize;
                let tx = map_x >> 4;
                let px = map_x & 15;
                let tile_idx = ty * 32 + tx;
                let lo = ram[tile_idx];
                let attr = ram[tile_idx + 0x200];
                let (code, color) = if gemini_format {
                    (usize::from(lo) + (usize::from(attr & 0x70) << 4), usize::from(attr & 0x0F))
                } else {
                    (usize::from(lo) + (usize::from(attr & 0x07) << 8), usize::from(attr >> 4))
                };
                let tile = gfx.tile(code);
                if tile.is_empty() {
                    continue;
                }
                let pen = tile[py * 16 + px];
                if pen == 0 {
                    continue;
                }
                let cidx = color_offset + color * 16 + usize::from(pen);
                let pixel = dst_row + sx;
                prio[pixel] |= prio_bit;
                let off = pixel * 4;
                rgba[off..off + 4].copy_from_slice(&palette[cidx & 0x3FF]);
            }
        }
    }

    fn render_frame(&mut self) {
        let bg_fill = self.palette[0x100];
        self.framebuffer.clear(bg_fill);
        let rgba = self.framebuffer.rgba_mut();
        let prio = &mut self.prio_buf;
        prio.fill(0);
        let flip = self.flip_screen;
        let gemini_tiles = self.hw.video_type == 2;

        // 1. Background 16x16 tilemap (colors 768..1023, priority bit 1)
        Self::draw_tilemap_16_layer(
            rgba,
            prio,
            &self.bg_gfx,
            &self.bg_ram,
            &self.palette,
            768,
            &self.bg_scroll_x_line,
            &self.bg_scroll_y_line,
            gemini_tiles,
            flip,
            1,
        );

        // 2. Foreground 16x16 tilemap (colors 512..767, priority bit 2)
        Self::draw_tilemap_16_layer(
            rgba,
            prio,
            &self.fg_gfx,
            &self.fg_ram,
            &self.palette,
            512,
            &self.fg_scroll_x_line,
            &self.fg_scroll_y_line,
            gemini_tiles,
            flip,
            2,
        );

        // 3. Text 8x8 tilemap (colors 256..511, priority bit 4)
        for ty in 0..32usize {
            for tx in 0..32usize {
                let tile_idx = ty * 32 + tx;
                let attr = self.tx_ram[tile_idx + 0x400];
                let code = usize::from(self.tx_ram[tile_idx]) + (usize::from(attr & 0x03) << 8);
                let color = usize::from(attr >> 4);
                let tile = self.tx_gfx.tile(code);
                if tile.is_empty() {
                    continue;
                }
                let base_x = if flip { (31 - tx) as i32 * 8 } else { tx as i32 * 8 };
                let base_y = if flip {
                    (31 - ty) as i32 * 8 - VIS_Y_START as i32
                } else {
                    ty as i32 * 8 - VIS_Y_START as i32
                };
                for py in 0..8usize {
                    let dy = base_y + py as i32;
                    if !(0..SCREEN_HEIGHT as i32).contains(&dy) {
                        continue;
                    }
                    let src_y = if flip { 7 - py } else { py };
                    let dst_row = (dy as usize) * SCREEN_WIDTH;
                    for px in 0..8usize {
                        let dx = base_x + px as i32;
                        if !(0..SCREEN_WIDTH as i32).contains(&dx) {
                            continue;
                        }
                        let src_x = if flip { 7 - px } else { px };
                        let pen = tile[src_y * 8 + src_x];
                        if pen == 0 {
                            continue;
                        }
                        let pixel = dst_row + dx as usize;
                        prio[pixel] |= 4;
                        let cidx = 256 + color * 16 + usize::from(pen);
                        let off = pixel * 4;
                        rgba[off..off + 4].copy_from_slice(&self.palette[cidx & 0x3FF]);
                    }
                }
            }
        }

        // 4. Chained sprites (`tecmo_spr_device::draw_sprites_8bit`, colors 0..255)
        let video_type = self.hw.video_type;
        let mut offs = self.sprite_ram.len() - 8;
        loop {
            let bank = self.sprite_ram[offs];
            if (bank & 0x04) != 0 {
                let flags = self.sprite_ram[offs + 3];
                let pri_level = (flags >> 6) & 3;
                // Mask of tilemap priority bits that obscure this sprite:
                // 0 -> none, 1 -> tx (4), 2 -> fg|tx (6), 3 -> bg|fg|tx (7).
                let obscure_mask: u8 = match pri_level {
                    0 => 0,
                    1 => 4,
                    2 => 6,
                    _ => 7,
                };

                let which = self.sprite_ram[offs + 1];
                let size_code = self.sprite_ram[offs + 2] & 3;
                let mut code = if video_type != 0 {
                    usize::from(which) + (usize::from(bank & 0xF8) << 5)
                } else {
                    usize::from(which) + (usize::from(bank & 0xF0) << 4)
                };
                code &= !((1usize << (size_code * 2)) - 1);
                let size = 1usize << size_code;

                let mut xpos =
                    i32::from(self.sprite_ram[offs + 5]) - (i32::from(flags & 0x10) << 4);
                let mut ypos =
                    i32::from(self.sprite_ram[offs + 4]) - (i32::from(flags & 0x20) << 3);
                let mut flipx = (bank & 0x01) != 0;
                let mut flipy = (bank & 0x02) != 0;

                if flip {
                    xpos = 256 - (8 * size as i32) - xpos;
                    ypos = 256 - (8 * size as i32) - ypos;
                    flipx = !flipx;
                    flipy = !flipy;
                }
                let color_base = usize::from(flags & 0x0F) * 16;

                for (y, row) in SPRITE_LAYOUT.iter().enumerate().take(size) {
                    for (x, &tile_off) in row.iter().enumerate().take(size) {
                        let sx = xpos + 8 * (if flipx { size - 1 - x } else { x }) as i32;
                        let sy = ypos + 8 * (if flipy { size - 1 - y } else { y }) as i32
                            - VIS_Y_START as i32;
                        if sx >= SCREEN_WIDTH as i32
                            || sy >= SCREEN_HEIGHT as i32
                            || sx + 8 <= 0
                            || sy + 8 <= 0
                        {
                            continue;
                        }
                        let tile = self.spr_gfx.tile(code + tile_off);
                        if tile.is_empty() {
                            continue;
                        }
                        let y_start = (-sy).max(0) as usize;
                        let y_end = (SCREEN_HEIGHT as i32 - sy).min(8) as usize;
                        let x_start = (-sx).max(0) as usize;
                        let x_end = (SCREEN_WIDTH as i32 - sx).min(8) as usize;
                        for py in y_start..y_end {
                            let src_y = if flipy { 7 - py } else { py };
                            let dst_row = ((sy + py as i32) as usize) * SCREEN_WIDTH;
                            for px in x_start..x_end {
                                let src_x = if flipx { 7 - px } else { px };
                                let pen = tile[src_y * 8 + src_x];
                                if pen == 0 {
                                    continue;
                                }
                                let pixel = dst_row + (sx + px as i32) as usize;
                                if (prio[pixel] & obscure_mask) != 0 {
                                    continue;
                                }
                                let off = pixel * 4;
                                rgba[off..off + 4]
                                    .copy_from_slice(&self.palette[color_base + usize::from(pen)]);
                            }
                        }
                    }
                }
            }
            if offs == 0 {
                break;
            }
            offs -= 8;
        }
    }
}

struct TecmoMainBus<'a> {
    board: &'a mut TecmoBoard,
}

impl Z80Bus for TecmoMainBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0xBFFF => self.board.main_rom[usize::from(address)],
            0xC000..=0xEFFF => match self.board.hw.main_map {
                MainMapKind::Rygar => match address {
                    0xC000..=0xCFFF => self.board.work_ram[usize::from(address - 0xC000)],
                    0xD000..=0xD7FF => self.board.tx_ram[usize::from(address - 0xD000)],
                    0xD800..=0xDBFF => self.board.fg_ram[usize::from(address - 0xD800)],
                    0xDC00..=0xDFFF => self.board.bg_ram[usize::from(address - 0xDC00)],
                    0xE000..=0xE7FF => self.board.sprite_ram[usize::from(address - 0xE000)],
                    0xE800..=0xEFFF => self.board.palette_ram[usize::from(address - 0xE800)],
                    _ => 0xFF,
                },
                MainMapKind::Gemini => match address {
                    0xC000..=0xCFFF => self.board.work_ram[usize::from(address - 0xC000)],
                    0xD000..=0xD7FF => self.board.tx_ram[usize::from(address - 0xD000)],
                    0xD800..=0xDBFF => self.board.fg_ram[usize::from(address - 0xD800)],
                    0xDC00..=0xDFFF => self.board.bg_ram[usize::from(address - 0xDC00)],
                    0xE000..=0xE7FF => self.board.palette_ram[usize::from(address - 0xE000)],
                    0xE800..=0xEFFF => self.board.sprite_ram[usize::from(address - 0xE800)],
                    _ => 0xFF,
                },
                MainMapKind::Silkworm => match address {
                    0xC000..=0xC3FF => self.board.bg_ram[usize::from(address - 0xC000)],
                    0xC400..=0xC7FF => self.board.fg_ram[usize::from(address - 0xC400)],
                    0xC800..=0xCFFF => self.board.tx_ram[usize::from(address - 0xC800)],
                    0xD000..=0xDFFF => self.board.work_ram[usize::from(address - 0xD000)],
                    0xE000..=0xE7FF => self.board.sprite_ram[usize::from(address - 0xE000)],
                    0xE800..=0xEFFF => self.board.palette_ram[usize::from(address - 0xE800)],
                    _ => 0xFF,
                },
            },
            0xF000..=0xF7FF => {
                let bank_off = 0x10000 + usize::from(self.board.main_bank & 0x1F) * 0x800;
                let idx = bank_off + usize::from(address - 0xF000);
                self.board.main_rom.get(idx).copied().unwrap_or(0xFF)
            }
            0xF800 => self.board.read_joy1(),
            0xF801 => self.board.read_buttons1(),
            0xF802 => self.board.read_joy2(),
            0xF803 => self.board.read_buttons2(),
            0xF804 => self.board.read_sys(0),
            0xF805 => self.board.read_sys(1),
            0xF806 => self.board.read_dswa() & 0x0F,
            0xF807 => (self.board.read_dswa() >> 4) & 0x0F,
            0xF808 => self.board.read_dswb() & 0x0F,
            0xF809 => (self.board.read_dswb() >> 4) & 0x0F,
            0xF80E => self.board.read_sys(3),
            0xF80F => self.board.read_sys(2),
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xC000..=0xEFFF => match self.board.hw.main_map {
                MainMapKind::Rygar => match address {
                    0xC000..=0xCFFF => self.board.work_ram[usize::from(address - 0xC000)] = value,
                    0xD000..=0xD7FF => self.board.tx_ram[usize::from(address - 0xD000)] = value,
                    0xD800..=0xDBFF => self.board.fg_ram[usize::from(address - 0xD800)] = value,
                    0xDC00..=0xDFFF => self.board.bg_ram[usize::from(address - 0xDC00)] = value,
                    0xE000..=0xE7FF => self.board.sprite_ram[usize::from(address - 0xE000)] = value,
                    0xE800..=0xEFFF => {
                        self.board.write_palette(usize::from(address - 0xE800), value);
                    }
                    _ => {}
                },
                MainMapKind::Gemini => match address {
                    0xC000..=0xCFFF => self.board.work_ram[usize::from(address - 0xC000)] = value,
                    0xD000..=0xD7FF => self.board.tx_ram[usize::from(address - 0xD000)] = value,
                    0xD800..=0xDBFF => self.board.fg_ram[usize::from(address - 0xD800)] = value,
                    0xDC00..=0xDFFF => self.board.bg_ram[usize::from(address - 0xDC00)] = value,
                    0xE000..=0xE7FF => {
                        self.board.write_palette(usize::from(address - 0xE000), value);
                    }
                    0xE800..=0xEFFF => self.board.sprite_ram[usize::from(address - 0xE800)] = value,
                    _ => {}
                },
                MainMapKind::Silkworm => match address {
                    0xC000..=0xC3FF => self.board.bg_ram[usize::from(address - 0xC000)] = value,
                    0xC400..=0xC7FF => self.board.fg_ram[usize::from(address - 0xC400)] = value,
                    0xC800..=0xCFFF => self.board.tx_ram[usize::from(address - 0xC800)] = value,
                    0xD000..=0xDFFF => self.board.work_ram[usize::from(address - 0xD000)] = value,
                    0xE000..=0xE7FF => self.board.sprite_ram[usize::from(address - 0xE000)] = value,
                    0xE800..=0xEFFF => {
                        self.board.write_palette(usize::from(address - 0xE800), value);
                    }
                    _ => {}
                },
            },
            0xF800..=0xF802 => self.board.fg_scroll[usize::from(address - 0xF800)] = value,
            0xF803..=0xF805 => self.board.bg_scroll[usize::from(address - 0xF803)] = value,
            0xF806 => {
                let was_pending = self.board.sound_latch.pending;
                self.board.sound_latch.write(value);
                if !was_pending {
                    self.board.sound_nmi_pending = true;
                }
            }
            0xF807 => self.board.flip_screen = (value & 1) != 0,
            0xF808 => self.board.main_bank = value >> 3,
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
        self.board.main_irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.board.main_irq_pending = false;
        0xFF
    }
}

struct TecmoSoundBus<'a> {
    board: &'a mut TecmoBoard,
}

impl Z80Bus for TecmoSoundBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match self.board.hw.sound_map {
            SoundMapKind::Rygar => match address {
                0x0000..=0x3FFF => self.board.sound_rom[usize::from(address)],
                0x4000..=0x47FF => self.board.sound_ram[usize::from(address - 0x4000)],
                0xC000 => self.board.sound_latch.peek(),
                _ => 0xFF,
            },
            SoundMapKind::Gemini | SoundMapKind::GeminiBootleg => match address {
                0x0000..=0x7FFF => self.board.sound_rom[usize::from(address)],
                0x8000..=0x87FF => self.board.sound_ram[usize::from(address - 0x8000)],
                0xC000 => self.board.sound_latch.peek(),
                _ => 0xFF,
            },
            SoundMapKind::SilkwormJ | SoundMapKind::SilkwormProto => match address {
                0x2000..=0x207F => self.board.sound_patch_ram[usize::from(address - 0x2000)],
                0x0000..=0x7FFF => self.board.sound_rom[usize::from(address)],
                0x8000..=0x87FF => self.board.sound_ram[usize::from(address - 0x8000)],
                0xC000 => self.board.sound_latch.peek(),
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match self.board.hw.sound_map {
            SoundMapKind::Rygar => match address {
                0x4000..=0x47FF => self.board.sound_ram[usize::from(address - 0x4000)] = value,
                0x8000..=0x8001 => self.board.opl.write_port((address & 1) as u8, value),
                0xC000 => self.board.adpcm_start_w(value),
                0xD000 => self.board.adpcm_end = value,
                0xE000 => self.board.adpcm_vol = value & 0x0F,
                0xF000 => self.board.sound_latch.pending = false,
                _ => {}
            },
            SoundMapKind::Gemini => match address {
                0x8000..=0x87FF => self.board.sound_ram[usize::from(address - 0x8000)] = value,
                0xA000..=0xA001 => self.board.opl.write_port((address & 1) as u8, value),
                0xC000 => self.board.adpcm_start_w(value),
                0xC400 => self.board.adpcm_end = value,
                0xC800 => self.board.adpcm_vol = value & 0x0F,
                0xCC00 => self.board.sound_latch.pending = false,
                _ => {}
            },
            SoundMapKind::GeminiBootleg => match address {
                0x8000..=0x87FF => self.board.sound_ram[usize::from(address - 0x8000)] = value,
                0xA000..=0xA001 => self.board.opl.write_port((address & 1) as u8, value),
                0xCC00 => self.board.sound_latch.pending = false,
                _ => {}
            },
            SoundMapKind::SilkwormJ => match address {
                0x2000..=0x207F => {
                    self.board.sound_patch_ram[usize::from(address - 0x2000)] = value;
                }
                0x8000..=0x87FF => self.board.sound_ram[usize::from(address - 0x8000)] = value,
                0xA000..=0xA001 => self.board.opl.write_port((address & 1) as u8, value),
                0xC000 => self.board.adpcm_start_w(value),
                0xC400 => self.board.adpcm_end = value,
                0xC800 => self.board.adpcm_vol = value & 0x0F,
                0xCC00 => self.board.sound_latch.pending = false,
                _ => {}
            },
            SoundMapKind::SilkwormProto => match address {
                0x2000..=0x207F => {
                    self.board.sound_patch_ram[usize::from(address - 0x2000)] = value;
                }
                0x8000..=0x87FF => self.board.sound_ram[usize::from(address - 0x8000)] = value,
                0xA000..=0xA001 => self.board.opl.write_port((address & 1) as u8, value),
                0xCC00 => self.board.sound_latch.pending = false,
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

    fn int(&mut self, _at: u64) -> bool {
        self.board.opl.irq()
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.board.sound_nmi_pending {
            self.board.sound_nmi_pending = false;
            true
        } else {
            false
        }
    }
}

impl ArcadeDriver for TecmoBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        let opl_name = if self.hw.is_ym3812 { "YM3812" } else { "YM3526" };
        let msm_name = if self.hw.has_msm { " + MSM5205" } else { "" };
        format!(
            "Tecmo 8-bit ({}): 2x Z80 ({:.1} / {:.2} MHz), {opl_name}{msm_name}, 256x224",
            self.rom_set.shortname,
            self.hw.main_clock_hz as f64 / 1_000_000.0,
            self.hw.sound_clock_hz as f64 / 1_000_000.0,
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.input = *input;
        self.opl_scratch.clear();
        self.msm_scratch.clear();

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let main_frame_cycles =
            ((self.hw.main_clock_hz as f64 / self.hw.refresh_hz).round() as u64) * speed_pct / 100;
        let sound_frame_cycles =
            (self.hw.sound_clock_hz as f64 / self.hw.refresh_hz).round() as u64;
        let main_per_slice = main_frame_cycles / (SLICES_PER_FRAME as u64);
        let sound_per_slice = sound_frame_cycles / (SLICES_PER_FRAME as u64);

        for slice in 0..SLICES_PER_FRAME {
            let scanline = (slice * TOTAL_SCANLINES) / SLICES_PER_FRAME;
            let next_scanline = ((slice + 1) * TOTAL_SCANLINES) / SLICES_PER_FRAME;

            // Latch per-scanline scroll values for any visible lines covered by this slice
            if render_video {
                let fg_x = u16::from(self.fg_scroll[0]) + (u16::from(self.fg_scroll[1]) << 8);
                let fg_y = self.fg_scroll[2];
                let bg_x = u16::from(self.bg_scroll[0]) + (u16::from(self.bg_scroll[1]) << 8);
                let bg_y = self.bg_scroll[2];
                for line in scanline..next_scanline {
                    if (VIS_Y_START..VIS_Y_END).contains(&line) {
                        let vis = line - VIS_Y_START;
                        self.fg_scroll_x_line[vis] = fg_x;
                        self.fg_scroll_y_line[vis] = fg_y;
                        self.bg_scroll_x_line[vis] = bg_x;
                        self.bg_scroll_y_line[vis] = bg_y;
                    }
                }
            }

            // VBlank IRQ at scanline 240 (slice 120 of 132)
            if scanline <= VIS_Y_END && next_scanline > VIS_Y_END {
                self.main_irq_pending = true;
            }

            let mut main_cpu = std::mem::take(&mut self.main_cpu);
            let target_main = main_cpu.cycles() + main_per_slice;
            {
                let mut bus = TecmoMainBus { board: self };
                main_cpu.run(&mut bus, target_main);
            }
            self.main_cpu = main_cpu;

            let mut sound_cpu = std::mem::take(&mut self.sound_cpu);
            let start_sound = sound_cpu.cycles();
            let target_sound = start_sound + sound_per_slice;
            {
                let mut bus = TecmoSoundBus { board: self };
                sound_cpu.run(&mut bus, target_sound);
            }
            let elapsed_sound = sound_cpu.cycles().saturating_sub(start_sound);
            self.sound_cpu = sound_cpu;

            self.step_sound_chips(elapsed_sound, render_audio);
        }

        if render_video {
            self.render_frame();
        }

        let target_samples = (f64::from(DEFAULT_SAMPLE_RATE) / self.hw.refresh_hz).round() as usize;
        self.audio_mixer.begin_frame(target_samples);
        if render_audio {
            if !self.opl_scratch.is_empty() {
                let opl = if self.hw.is_ym3812 { 0.33 } else { 1.0 };
                self.audio_mixer.mix_resampled_mono(&self.opl_scratch, route(opl, OPL));
            }
            if !self.msm_scratch.is_empty() {
                self.audio_mixer.mix_resampled_mono(&self.msm_scratch, route(0.50, MSM5205));
            }
        }
        self.audio_mixer.finish_frame(false);
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.sound_cpu = crate::z80::power_on();
        self.work_ram.fill(0);
        self.tx_ram.fill(0);
        self.fg_ram.fill(0);
        self.bg_ram.fill(0);
        self.sprite_ram.fill(0);
        self.palette_ram.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.sound_ram.fill(0);
        self.sound_patch_ram.fill(0);
        self.fg_scroll = [0; 3];
        self.bg_scroll = [0; 3];
        self.fg_scroll_x_line.fill(0);
        self.fg_scroll_y_line.fill(0);
        self.bg_scroll_x_line.fill(0);
        self.bg_scroll_y_line.fill(0);
        self.flip_screen = false;
        self.main_bank = 0;
        self.main_irq_pending = false;
        self.sound_nmi_pending = false;
        self.sound_latch.clear();
        self.opl.reset();
        self.opl_cycle_accum = 0;
        self.msm.reset();
        self.msm.set_bit_width(BitWidth::Bit4);
        self.msm.set_s1_s2(true, false);
        self.msm.set_reset(true);
        self.msm_cycle_accum = 0;
        self.adpcm_end = 0;
        self.adpcm_pos = 0;
        self.adpcm_toggle = false;
        self.adpcm_enabled = false;
        self.adpcm_vol = 15;
        self.opl_scratch.clear();
        self.msm_scratch.clear();
        self.audio_mixer.reset();
        self.framebuffer.clear([0, 0, 0, 0xFF]);
        self.frame_count = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.framebuffer.width(),
            height: self.framebuffer.height(),
            rgba: self.framebuffer.rgba(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio_mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        match self.hw.main_map {
            MainMapKind::Silkworm => 520,
            MainMapKind::Gemini => 180,
            MainMapKind::Rygar => 120,
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TCM8", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            self.work_ram.state(io);
            self.tx_ram.state(io);
            self.fg_ram.state(io);
            self.bg_ram.state(io);
            self.sprite_ram.state(io);
            self.palette_ram.state(io);
            self.sound_ram.state(io);
            self.sound_patch_ram.state(io);
            self.fg_scroll.state(io);
            self.bg_scroll.state(io);
            self.flip_screen.state(io);
            self.main_bank.state(io);
            self.main_irq_pending.state(io);
            self.sound_nmi_pending.state(io);
            self.sound_latch.state(io);
            self.opl.state(io);
            self.opl_cycle_accum.state(io);
            self.msm.state(io);
            self.msm_cycle_accum.state(io);
            self.adpcm_end.state(io);
            self.adpcm_pos.state(io);
            self.adpcm_toggle.state(io);
            self.adpcm_enabled.state(io);
            self.adpcm_vol.state(io);
            self.audio_mixer.state(io);
            self.frame_count.state(io);
            if io.loading() {
                self.rebuild_palette();
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}
