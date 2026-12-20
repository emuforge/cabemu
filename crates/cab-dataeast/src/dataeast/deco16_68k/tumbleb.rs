//! Data East Tumblepop Bootleg / SemiCom / Unico / Comad / Gameace 68000 arcade board driver.
//!
//! Covers all 21 sets from audited MAME `mame0289` (`BSD-3-Clause`):
//! `src/mame/dataeast/tumbleb.cpp` and `src/mame/shared/decospr.cpp`.
//!
//! Hardware variants covered:
//! - **Tumble Pop Bootleg 1 (`tumbleb`)**: M68000 @ 14 MHz, direct OKI M6295 @ 800 kHz,
//!   12-bit `xBGR_444` palette, dual tilemap + bootleg DECO 52 sprites.
//! - **Tumble Pop Bootleg 2 / Pang Pang (`tumbleb2`, `pangpang`)**: M68000 @ 14 MHz,
//!   simulated protected PIC16C57 music/SFX controller driving banked OKI M6295.
//! - **Jump Kids (`jumpkids`)**: M68000 @ 12 MHz, Z80 @ 4 MHz + bank-switched OKI M6295 @ 1 MHz.
//! - **Super Trio (`suprtrio`)**: M68000 @ 14 MHz (decrypted code & tiles), Z80 @ 4 MHz + banked
//!   OKI M6295 @ 1 MHz, 15-bit `xBGR_555` palette, protection latch at `0xEE0001`.
//! - **Unico (`fncywld`, `magipur`)**: M68000 @ 12 MHz, direct YM2151 @ 4 MHz + OKI M6295 @ 1 MHz,
//!   2048-entry `xRGB_444` palette, 2-word tilemap entries, transparent pen 15.
//! - **First Amusement / Mijin / SemiCom (`metlsavr`, `magicbal`, `chokchok`, `wlstar`,
//!   `htchctch`, `cookbib`, `cookbiba`, `carket`, `wondl96`, `sdfight`, `bcstry`, `bcstrya`,
//!   `semibase`, `dquizgo`)**: M68000 @ 15 MHz, Z80 @ 3.75 MHz, YM2151 @ 3.75 MHz (3.579545 MHz on
//!   `metlsavr`/`magicbal`), OKI M6295 @ 1.024 MHz, Intel 87C52 / AT89C52 protection MCU
//!   (`forge-mcs51`) or reset-copied `protdata` shared RAM block, `xBGR_444` or `xBGR_555` palette.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_mcs51::{
    Bus as Mcs51Bus, CLOCKS_PER_CYCLE as MCS51_CLOCKS_PER_CYCLE, Cpu as Mcs51Cpu,
    Model as Mcs51Model,
};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::{CLOCKS_PER_SAMPLE as OPM_CLOCKS_PER_SAMPLE, Ym2151};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    Deco16Palette, optional_region, read_rom_u8, read_rom_u16, read_word_ram,
    stereo_frames_per_video_frame, write_word_ram,
};
use crate::dataeast::shared::{DecoScreen, DecoSpr, DecodedGfx};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver identifier registered for the Tumblepop Bootleg / SemiCom / Unico 68000 family.
pub const DRIVER_ID: &str = "deco_tumbleb";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Data East Tumblepop Bootleg / SemiCom 68000";

const SCREEN_WIDTH: u32 = 320;
const SCREEN_HEIGHT: u32 = 240;
const Y_CLIP_TOP: i32 = 8;

/// `tumbleb2` / `pangpang` simulated PIC16C57 command lookup table.
/// `-2` selects a music command, `0` is ignored, positive values trigger OKI SFX samples.
#[rustfmt::skip]
const TUMBLEB_SOUND_LOOKUP: [i8; 256] = [
    0x00,   -2, 0x00, 0x00,   -2,   -2,   -2,   -2,   -2,   -2,   -2,   -2,   -2,   -2, 0x00,   -2,
      -2, 0x00,   -2, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18,
    0x19, 0x00, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27,
    0x28, 0x29, 0x2A, 0x2B, 0x2C, 0x2D, 0x2E, 0x2F, 0x30, 0x31, 0x32, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MainMapKind {
    Tumblepb,
    Jumpkids,
    Pangpang,
    Suprtrio,
    Fncywld,
    Magipur,
    Semicom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SoundKind {
    DirectOki,
    Tumbleb2Sim,
    JumpkidsZ80,
    UnicoDirectYmOki,
    SuprtrioZ80,
    SemicomZ80YmOki,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProtKind {
    None,
    ProtData,
    Mcs51Mcu,
    SuprtrioLatch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TilebankKind {
    None,
    Bcstory,
    Chokchok,
    Wlstar,
    Suprtrio,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PaletteKind {
    Xbgr444,
    Xrgb444,
    Xbgr555,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TileFormat {
    Standard,
    Unico,
    Pangpang,
    Suprtrio,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScreenUpdateKind {
    Tumblepb,
    SemicomAltOffsets,
    Bcstory,
    Semibase,
    Sdfight,
    Suprtrio,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DswKind {
    Tumblepb,
    Metlsavr,
    Suprtrio,
    Fncywld,
    Htchctch,
    Chokchok,
    Magicbal,
    Wlstar,
    Wondl96,
    Sdfight,
    Bcstory,
    Semibase,
    Dquizgo,
    Carket,
}

#[derive(Clone, Copy, Debug)]
struct VariantConfig {
    main_map: MainMapKind,
    sound_kind: SoundKind,
    prot_kind: ProtKind,
    prot_base_words: usize,
    bcstory_1a0_hack: bool,
    tilebank_kind: TilebankKind,
    pal_kind: PaletteKind,
    pal_entries: usize,
    tile_format: TileFormat,
    pf1_8x8_rows: usize,
    screen_update: ScreenUpdateKind,
    dsw_kind: DswKind,
    m68k_clock_hz: u32,
    z80_clock_hz: u32,
    mcu_clock_hz: u32,
    ym2151_clock_hz: u32,
    oki_clock_hz: u32,
    refresh_hz: f64,
    /// The frame rate, `num / den` Hz (`tumbleb.cpp`: `set_refresh_hz`, or `set_raw` for `suprtrio`).
    rate: (u64, u64),
    /// The part of a frame that VBLANK lasts (`set_vblank_time`, or the lines outside the visible
    /// area).
    vblank: (u64, u64),
    total_scanlines: u32,
    spriteram_words: usize,
    pf1_words: usize,
    pf2_words: usize,
    mainram_words: usize,
    extra_ram_words: usize,
    extra_ram2_words: usize,
}

impl VariantConfig {
    fn for_shortname(name: &str) -> Result<Self, String> {
        let semicom_base = Self {
            main_map: MainMapKind::Semicom,
            sound_kind: SoundKind::SemicomZ80YmOki,
            prot_kind: ProtKind::ProtData,
            prot_base_words: 0,
            bcstory_1a0_hack: false,
            tilebank_kind: TilebankKind::Bcstory,
            pal_kind: PaletteKind::Xbgr555,
            pal_entries: 1024,
            tile_format: TileFormat::Standard,
            pf1_8x8_rows: 32,
            screen_update: ScreenUpdateKind::Tumblepb,
            dsw_kind: DswKind::Htchctch,
            m68k_clock_hz: 15_000_000,
            z80_clock_hz: 3_750_000,
            mcu_clock_hz: 0,
            ym2151_clock_hz: 3_750_000,
            oki_clock_hz: 1_024_000,
            refresh_hz: 60.0,
            rate: (60, 1),
            vblank: (2400 * 60, 1_000_000),
            total_scanlines: 282,
            spriteram_words: 0x800,
            pf1_words: 0x1000,
            pf2_words: 0x800,
            mainram_words: 0x2000,
            extra_ram_words: 0x800,
            extra_ram2_words: 0x1000,
        };

        let cfg = match name {
            "tumbleb" => Self {
                main_map: MainMapKind::Tumblepb,
                sound_kind: SoundKind::DirectOki,
                prot_kind: ProtKind::None,
                prot_base_words: 0,
                bcstory_1a0_hack: false,
                tilebank_kind: TilebankKind::None,
                pal_kind: PaletteKind::Xbgr444,
                pal_entries: 1024,
                tile_format: TileFormat::Standard,
                pf1_8x8_rows: 32,
                screen_update: ScreenUpdateKind::Tumblepb,
                dsw_kind: DswKind::Tumblepb,
                m68k_clock_hz: 14_000_000,
                z80_clock_hz: 0,
                mcu_clock_hz: 0,
                ym2151_clock_hz: 0,
                oki_clock_hz: 800_000,
                refresh_hz: 58.0,
                rate: (58, 1),
                vblank: (529 * 58, 1_000_000),
                total_scanlines: 256,
                spriteram_words: 0x400,
                pf1_words: 0x800,
                pf2_words: 0x800,
                mainram_words: 0x2000,
                extra_ram_words: 0x400,
                extra_ram2_words: 0,
            },
            "tumbleb2" => Self {
                main_map: MainMapKind::Tumblepb,
                sound_kind: SoundKind::Tumbleb2Sim,
                prot_kind: ProtKind::None,
                prot_base_words: 0,
                bcstory_1a0_hack: false,
                tilebank_kind: TilebankKind::None,
                pal_kind: PaletteKind::Xbgr444,
                pal_entries: 1024,
                tile_format: TileFormat::Standard,
                pf1_8x8_rows: 32,
                screen_update: ScreenUpdateKind::Tumblepb,
                dsw_kind: DswKind::Tumblepb,
                m68k_clock_hz: 14_000_000,
                z80_clock_hz: 0,
                mcu_clock_hz: 0,
                ym2151_clock_hz: 0,
                oki_clock_hz: 800_000,
                refresh_hz: 58.0,
                rate: (58, 1),
                vblank: (529 * 58, 1_000_000),
                total_scanlines: 256,
                spriteram_words: 0x400,
                pf1_words: 0x800,
                pf2_words: 0x800,
                mainram_words: 0x2000,
                extra_ram_words: 0x400,
                extra_ram2_words: 0,
            },
            "jumpkids" => Self {
                main_map: MainMapKind::Jumpkids,
                sound_kind: SoundKind::JumpkidsZ80,
                prot_kind: ProtKind::None,
                prot_base_words: 0,
                bcstory_1a0_hack: false,
                tilebank_kind: TilebankKind::None,
                pal_kind: PaletteKind::Xbgr444,
                pal_entries: 1024,
                tile_format: TileFormat::Standard,
                pf1_8x8_rows: 32,
                screen_update: ScreenUpdateKind::Tumblepb,
                dsw_kind: DswKind::Tumblepb,
                m68k_clock_hz: 12_000_000,
                z80_clock_hz: 4_000_000,
                mcu_clock_hz: 0,
                ym2151_clock_hz: 0,
                oki_clock_hz: 1_000_000,
                refresh_hz: 60.0,
                rate: (60, 1),
                vblank: (529 * 60, 1_000_000),
                total_scanlines: 256,
                spriteram_words: 0x400,
                pf1_words: 0x800,
                pf2_words: 0x800,
                mainram_words: 0x2000,
                extra_ram_words: 0x400,
                extra_ram2_words: 0,
            },
            "pangpang" => Self {
                main_map: MainMapKind::Pangpang,
                sound_kind: SoundKind::Tumbleb2Sim,
                prot_kind: ProtKind::None,
                prot_base_words: 0,
                bcstory_1a0_hack: false,
                tilebank_kind: TilebankKind::None,
                pal_kind: PaletteKind::Xbgr444,
                pal_entries: 1024,
                tile_format: TileFormat::Pangpang,
                pf1_8x8_rows: 32,
                screen_update: ScreenUpdateKind::Tumblepb,
                dsw_kind: DswKind::Tumblepb,
                m68k_clock_hz: 14_000_000,
                z80_clock_hz: 0,
                mcu_clock_hz: 0,
                ym2151_clock_hz: 0,
                oki_clock_hz: 1_000_000,
                refresh_hz: 58.0,
                rate: (58, 1),
                vblank: (1529 * 58, 1_000_000),
                total_scanlines: 264,
                spriteram_words: 0x400,
                pf1_words: 0x1000,
                pf2_words: 0x1000,
                mainram_words: 0x2000,
                extra_ram_words: 0x400,
                extra_ram2_words: 0,
            },
            "suprtrio" => Self {
                main_map: MainMapKind::Suprtrio,
                sound_kind: SoundKind::SuprtrioZ80,
                prot_kind: ProtKind::SuprtrioLatch,
                prot_base_words: 0,
                bcstory_1a0_hack: false,
                tilebank_kind: TilebankKind::Suprtrio,
                pal_kind: PaletteKind::Xbgr555,
                pal_entries: 1024,
                tile_format: TileFormat::Suprtrio,
                pf1_8x8_rows: 32,
                screen_update: ScreenUpdateKind::Suprtrio,
                dsw_kind: DswKind::Suprtrio,
                m68k_clock_hz: 14_000_000,
                z80_clock_hz: 4_000_000,
                mcu_clock_hz: 0,
                ym2151_clock_hz: 0,
                oki_clock_hz: 1_000_000,
                refresh_hz: 7_000_000.0 / (442.0 * 274.0),
                rate: (7_000_000, 442 * 274),
                vblank: (34, 274),
                total_scanlines: 274,
                spriteram_words: 0x800,
                pf1_words: 0x800,
                pf2_words: 0x800,
                mainram_words: 0x4000,
                extra_ram_words: 0,
                extra_ram2_words: 0,
            },
            "fncywld" => Self {
                main_map: MainMapKind::Fncywld,
                sound_kind: SoundKind::UnicoDirectYmOki,
                prot_kind: ProtKind::None,
                prot_base_words: 0,
                bcstory_1a0_hack: false,
                tilebank_kind: TilebankKind::None,
                pal_kind: PaletteKind::Xrgb444,
                pal_entries: 2048,
                tile_format: TileFormat::Unico,
                pf1_8x8_rows: 32,
                screen_update: ScreenUpdateKind::Tumblepb,
                dsw_kind: DswKind::Fncywld,
                m68k_clock_hz: 12_000_000,
                z80_clock_hz: 0,
                mcu_clock_hz: 0,
                ym2151_clock_hz: 4_000_000,
                oki_clock_hz: 1_000_000,
                refresh_hz: 60.0,
                rate: (60, 1),
                vblank: (529 * 60, 1_000_000),
                total_scanlines: 256,
                spriteram_words: 0x400,
                pf1_words: 0x1000,
                pf2_words: 0x1000,
                mainram_words: 0x8000,
                extra_ram_words: 0x400,
                extra_ram2_words: 0,
            },
            "magipur" => Self {
                main_map: MainMapKind::Magipur,
                sound_kind: SoundKind::UnicoDirectYmOki,
                prot_kind: ProtKind::None,
                prot_base_words: 0,
                bcstory_1a0_hack: false,
                tilebank_kind: TilebankKind::None,
                pal_kind: PaletteKind::Xrgb444,
                pal_entries: 2048,
                tile_format: TileFormat::Unico,
                pf1_8x8_rows: 32,
                screen_update: ScreenUpdateKind::Tumblepb,
                dsw_kind: DswKind::Fncywld,
                m68k_clock_hz: 12_000_000,
                z80_clock_hz: 0,
                mcu_clock_hz: 0,
                ym2151_clock_hz: 4_000_000,
                oki_clock_hz: 1_000_000,
                refresh_hz: 60.0,
                rate: (60, 1),
                vblank: (529 * 60, 1_000_000),
                total_scanlines: 256,
                spriteram_words: 0x400,
                pf1_words: 0x1000,
                pf2_words: 0x1000,
                mainram_words: 0x8000,
                extra_ram_words: 0x400,
                extra_ram2_words: 0,
            },
            "metlsavr" => Self {
                tilebank_kind: TilebankKind::Chokchok,
                pal_kind: PaletteKind::Xbgr444,
                screen_update: ScreenUpdateKind::SemicomAltOffsets,
                dsw_kind: DswKind::Metlsavr,
                ym2151_clock_hz: 3_579_545,
                ..semicom_base
            },
            "magicbal" => Self {
                tilebank_kind: TilebankKind::Chokchok,
                pal_kind: PaletteKind::Xbgr444,
                screen_update: ScreenUpdateKind::SemicomAltOffsets,
                dsw_kind: DswKind::Magicbal,
                ym2151_clock_hz: 3_579_545,
                ..semicom_base
            },
            "chokchok" => Self {
                prot_kind: ProtKind::Mcs51Mcu,
                mcu_clock_hz: 15_000_000,
                tilebank_kind: TilebankKind::Chokchok,
                pal_kind: PaletteKind::Xbgr444,
                screen_update: ScreenUpdateKind::Tumblepb,
                dsw_kind: DswKind::Chokchok,
                ..semicom_base
            },
            "wlstar" => Self {
                prot_kind: ProtKind::Mcs51Mcu,
                mcu_clock_hz: 15_000_000,
                tilebank_kind: TilebankKind::Wlstar,
                screen_update: ScreenUpdateKind::SemicomAltOffsets,
                dsw_kind: DswKind::Wlstar,
                ..semicom_base
            },
            "htchctch" => Self {
                prot_kind: ProtKind::Mcs51Mcu,
                mcu_clock_hz: 15_000_000,
                dsw_kind: DswKind::Htchctch,
                ..semicom_base
            },
            "cookbib" | "cookbiba" => Self {
                screen_update: ScreenUpdateKind::SemicomAltOffsets,
                dsw_kind: DswKind::Htchctch,
                ..semicom_base
            },
            "carket" => Self {
                tilebank_kind: TilebankKind::Chokchok,
                dsw_kind: DswKind::Carket,
                ..semicom_base
            },
            "wondl96" => Self {
                prot_kind: ProtKind::Mcs51Mcu,
                prot_base_words: 0x100,
                mcu_clock_hz: 15_000_000,
                tilebank_kind: TilebankKind::Wlstar,
                screen_update: ScreenUpdateKind::SemicomAltOffsets,
                dsw_kind: DswKind::Wondl96,
                ..semicom_base
            },
            "sdfight" => Self {
                bcstory_1a0_hack: true,
                pf1_8x8_rows: 64,
                screen_update: ScreenUpdateKind::Sdfight,
                dsw_kind: DswKind::Sdfight,
                ..semicom_base
            },
            "bcstry" | "bcstrya" => Self {
                bcstory_1a0_hack: true,
                screen_update: ScreenUpdateKind::Bcstory,
                dsw_kind: DswKind::Bcstory,
                ..semicom_base
            },
            "semibase" => Self {
                bcstory_1a0_hack: true,
                screen_update: ScreenUpdateKind::Semibase,
                dsw_kind: DswKind::Semibase,
                ..semicom_base
            },
            "dquizgo" => Self {
                prot_kind: ProtKind::Mcs51Mcu,
                prot_base_words: 0x100,
                mcu_clock_hz: 15_000_000,
                screen_update: ScreenUpdateKind::SemicomAltOffsets,
                dsw_kind: DswKind::Dquizgo,
                ..semicom_base
            },
            _ => return Err(format!("unsupported tumbleb set '{name}'")),
        };
        Ok(cfg)
    }

    const fn uses_z80(self) -> bool {
        self.z80_clock_hz > 0
    }

    const fn uses_ym2151(self) -> bool {
        self.ym2151_clock_hz > 0
    }

    const fn uses_mcu(self) -> bool {
        matches!(self.prot_kind, ProtKind::Mcs51Mcu) && self.mcu_clock_hz > 0
    }
}

/// Rearranges `tilegfx` bytes matching MAME `tumblepb_gfx_rearrange(1)`.
fn tumblepb_gfx_rearrange(rom: &mut [u8]) {
    let len = rom.len();
    for i in 0..len {
        if (i & 0x20) == 0 && i + 0x20 < len {
            rom.swap(i, i + 0x20);
        }
    }
    let half = len / 2;
    for i in 0..half {
        rom.swap(i, i + half);
    }
}

/// Decrypts Super Trio 68000 program ROM (word address permutation).
fn suprtrio_decrypt_code(rom: &mut [u8]) {
    let words = rom.len() / 2;
    let buf = rom.to_vec();
    for i in 0..words {
        let mut j = i ^ 0x06;
        if (i & 1) == 0 {
            j ^= 0x02;
        }
        if (i & 3) == 0 {
            j ^= 0x08;
        }
        if j < words {
            rom[i * 2] = buf[j * 2];
            rom[i * 2 + 1] = buf[j * 2 + 1];
        }
    }
}

/// Decrypts Super Trio tile GFX ROM (word address permutation).
fn suprtrio_decrypt_gfx(rom: &mut [u8]) {
    let words = rom.len() / 2;
    let buf = rom.to_vec();
    for i in 0..words {
        let mut j = i ^ 0x02;
        if (i & 1) != 0 {
            j ^= 0x04;
        }
        if j < words {
            rom[i * 2] = buf[j * 2];
            rom[i * 2 + 1] = buf[j * 2 + 1];
        }
    }
}

/// Interleaves `src` bytes into `dst` starting at `dst_offset` with stride 2.
fn scatter_skip1(dst: &mut [u8], dst_offset: usize, src: &[u8]) {
    for (i, &b) in src.iter().enumerate() {
        let pos = dst_offset + i * 2;
        if pos < dst.len() {
            dst[pos] = b;
        }
    }
}

/// Assembles `maincpu` from raw ROMs for sets using `ROM_CONTINUE` (`sdfight`, `bcstry*`, `semibase`).
fn assemble_maincpu(rom_set: &LoadedRomSet) -> Result<Vec<u8>, String> {
    if let Some(direct) = rom_set.region("maincpu") {
        let mut rom = direct.to_vec();
        if rom_set.desc.shortname == "suprtrio" {
            suprtrio_decrypt_code(&mut rom);
        }
        return Ok(rom);
    }
    let raw = rom_set.region("maincpu_raw").ok_or_else(|| {
        format!("missing maincpu/maincpu_raw region for '{}'", rom_set.desc.shortname)
    })?;
    let mut out = vec![0u8; 0x10_0000];
    match rom_set.desc.shortname {
        "sdfight" => {
            if raw.len() < 0x10_0000 {
                return Err("sdfight maincpu_raw truncated".to_owned());
            }
            let odd = &raw[0x00000..0x80000];
            let even = &raw[0x80000..0x10_0000];
            scatter_skip1(&mut out, 0xC0001, &odd[0x00000..0x20000]);
            scatter_skip1(&mut out, 0x80001, &odd[0x20000..0x40000]);
            scatter_skip1(&mut out, 0x40001, &odd[0x40000..0x60000]);
            scatter_skip1(&mut out, 0x00001, &odd[0x60000..0x80000]);
            scatter_skip1(&mut out, 0xC0000, &even[0x00000..0x20000]);
            scatter_skip1(&mut out, 0x80000, &even[0x20000..0x40000]);
            scatter_skip1(&mut out, 0x40000, &even[0x40000..0x60000]);
            scatter_skip1(&mut out, 0x00000, &even[0x60000..0x80000]);
        }
        "bcstry" | "bcstrya" | "semibase" => {
            if raw.len() < 0x80000 {
                return Err(format!("{} maincpu_raw truncated", rom_set.desc.shortname));
            }
            let odd = &raw[0x00000..0x40000];
            let even = &raw[0x40000..0x80000];
            scatter_skip1(&mut out, 0x40001, &odd[0x00000..0x20000]);
            scatter_skip1(&mut out, 0x00001, &odd[0x20000..0x40000]);
            scatter_skip1(&mut out, 0x40000, &even[0x00000..0x20000]);
            scatter_skip1(&mut out, 0x00000, &even[0x20000..0x40000]);
        }
        other => return Err(format!("unexpected maincpu_raw assembly for '{other}'")),
    }
    Ok(out)
}

/// Assembles `audiocpu` from raw ROMs for sets swapping 16 KiB banks (`bcstry*`, `semibase`).
fn assemble_audiocpu(rom_set: &LoadedRomSet) -> Vec<u8> {
    if let Some(direct) = rom_set.region("audiocpu") {
        return direct.to_vec();
    }
    let Some(raw) = rom_set.region("audiocpu_raw") else {
        return Vec::new();
    };
    let mut out = vec![0u8; 0x10000];
    if raw.len() >= 0x10000 {
        out[0x4000..0x8000].copy_from_slice(&raw[0x0000..0x4000]);
        out[0x0000..0x4000].copy_from_slice(&raw[0x4000..0x8000]);
        out[0xC000..0x10000].copy_from_slice(&raw[0x8000..0xC000]);
        out[0x8000..0xC000].copy_from_slice(&raw[0xC000..0x10000]);
    }
    out
}

/// Assembles `tilegfx` from raw ROMs for sets using `ROM_CONTINUE` / `ROM_IGNORE`.
fn assemble_tilegfx(rom_set: &LoadedRomSet) -> Result<Vec<u8>, String> {
    let name = rom_set.desc.shortname;
    let mut out = if let Some(direct) = rom_set.region("tilegfx") {
        direct.to_vec()
    } else {
        let raw = rom_set
            .region("tilegfx_raw")
            .ok_or_else(|| format!("missing tilegfx/tilegfx_raw region for '{name}'"))?;
        match name {
            "magipur" => {
                let mut buf = vec![0u8; 0x10_0000];
                if raw.len() >= 0x10_0000 {
                    scatter_skip1(&mut buf, 0x00001, &raw[0x00000..0x40000]);
                    scatter_skip1(&mut buf, 0x00000, &raw[0x40000..0x80000]);
                    scatter_skip1(&mut buf, 0x80001, &raw[0x80000..0xC0000]);
                    scatter_skip1(&mut buf, 0x80000, &raw[0xC0000..0x10_0000]);
                }
                buf
            }
            "suprtrio" => {
                let mut buf = vec![0u8; 0x10_0000];
                if raw.len() >= 0x10_0000 {
                    buf[0x00000..0x20000].copy_from_slice(&raw[0x00000..0x20000]);
                    buf[0x40000..0x60000].copy_from_slice(&raw[0x20000..0x40000]);
                    buf[0x20000..0x40000].copy_from_slice(&raw[0x40000..0x60000]);
                    buf[0x60000..0x80000].copy_from_slice(&raw[0x60000..0x80000]);
                    buf[0x80000..0xA0000].copy_from_slice(&raw[0x80000..0xA0000]);
                    buf[0xC0000..0xE0000].copy_from_slice(&raw[0xA0000..0xC0000]);
                    buf[0xA0000..0xC0000].copy_from_slice(&raw[0xC0000..0xE0000]);
                    buf[0xE0000..0x10_0000].copy_from_slice(&raw[0xE0000..0x10_0000]);
                }
                buf
            }
            "pangpang" => {
                let mut buf = vec![0u8; 0x10_0000];
                if raw.len() >= 0x10_0000 {
                    let r11 = &raw[0x00000..0x40000];
                    let r10 = &raw[0x40000..0x80000];
                    let r6 = &raw[0x80000..0xC0000];
                    let r7 = &raw[0xC0000..0x10_0000];
                    scatter_skip1(&mut buf, 0x00000, &r11[0x00000..0x20000]);
                    scatter_skip1(&mut buf, 0x80000, &r11[0x20000..0x40000]);
                    scatter_skip1(&mut buf, 0x00001, &r10[0x00000..0x20000]);
                    scatter_skip1(&mut buf, 0x80001, &r10[0x20000..0x40000]);
                    scatter_skip1(&mut buf, 0x40000, &r6[0x00000..0x20000]);
                    scatter_skip1(&mut buf, 0xC0000, &r6[0x20000..0x40000]);
                    scatter_skip1(&mut buf, 0x40001, &r7[0x00000..0x20000]);
                    scatter_skip1(&mut buf, 0xC0001, &r7[0x20000..0x40000]);
                }
                buf
            }
            "dquizgo" => {
                let mut buf = vec![0u8; 0x80000];
                if raw.len() >= 0x10_0000 {
                    // First 0x40000 of srom5 (odd) and srom6 (even); upper half ignored.
                    scatter_skip1(&mut buf, 0x00001, &raw[0x00000..0x40000]);
                    scatter_skip1(&mut buf, 0x00000, &raw[0x80000..0xC0000]);
                }
                buf
            }
            "chokchok" | "wlstar" | "carket" | "wondl96" => {
                // Canonical 2-chip SemiCom tilegfx_raw: [even_ab, odd_ab]
                let mut buf = vec![0u8; 0x20_0000];
                if raw.len() >= 0x10_0000 {
                    let even_ab = &raw[0x00000..0x80000];
                    let odd_ab = &raw[0x80000..0x10_0000];
                    scatter_skip1(&mut buf, 0x00_0000, &even_ab[0x00000..0x20000]);
                    scatter_skip1(&mut buf, 0x10_0000, &even_ab[0x20000..0x40000]);
                    scatter_skip1(&mut buf, 0x04_0000, &even_ab[0x40000..0x60000]);
                    scatter_skip1(&mut buf, 0x14_0000, &even_ab[0x60000..0x80000]);
                    scatter_skip1(&mut buf, 0x00_0001, &odd_ab[0x00000..0x20000]);
                    scatter_skip1(&mut buf, 0x10_0001, &odd_ab[0x20000..0x40000]);
                    scatter_skip1(&mut buf, 0x04_0001, &odd_ab[0x40000..0x60000]);
                    scatter_skip1(&mut buf, 0x14_0001, &odd_ab[0x60000..0x80000]);
                }
                buf
            }
            "sdfight" | "bcstry" | "bcstrya" | "semibase" => {
                // Canonical 4-chip SemiCom tilegfx_raw: [even_ab, odd_ab, even_cd, odd_cd]
                let mut buf = vec![0u8; 0x20_0000];
                if raw.len() >= 0x20_0000 {
                    let even_ab = &raw[0x00_0000..0x08_0000];
                    let odd_ab = &raw[0x08_0000..0x10_0000];
                    let even_cd = &raw[0x10_0000..0x18_0000];
                    let odd_cd = &raw[0x18_0000..0x20_0000];
                    scatter_skip1(&mut buf, 0x00_0000, &even_ab[0x00000..0x20000]);
                    scatter_skip1(&mut buf, 0x10_0000, &even_ab[0x20000..0x40000]);
                    scatter_skip1(&mut buf, 0x04_0000, &even_ab[0x40000..0x60000]);
                    scatter_skip1(&mut buf, 0x14_0000, &even_ab[0x60000..0x80000]);
                    scatter_skip1(&mut buf, 0x00_0001, &odd_ab[0x00000..0x20000]);
                    scatter_skip1(&mut buf, 0x10_0001, &odd_ab[0x20000..0x40000]);
                    scatter_skip1(&mut buf, 0x04_0001, &odd_ab[0x40000..0x60000]);
                    scatter_skip1(&mut buf, 0x14_0001, &odd_ab[0x60000..0x80000]);
                    scatter_skip1(&mut buf, 0x08_0000, &even_cd[0x00000..0x20000]);
                    scatter_skip1(&mut buf, 0x18_0000, &even_cd[0x20000..0x40000]);
                    scatter_skip1(&mut buf, 0x0C_0000, &even_cd[0x40000..0x60000]);
                    scatter_skip1(&mut buf, 0x1C_0000, &even_cd[0x60000..0x80000]);
                    scatter_skip1(&mut buf, 0x08_0001, &odd_cd[0x00000..0x20000]);
                    scatter_skip1(&mut buf, 0x18_0001, &odd_cd[0x20000..0x40000]);
                    scatter_skip1(&mut buf, 0x0C_0001, &odd_cd[0x40000..0x60000]);
                    scatter_skip1(&mut buf, 0x1C_0001, &odd_cd[0x60000..0x80000]);
                }
                buf
            }
            _ => return Err(format!("unexpected tilegfx_raw assembly for '{name}'")),
        }
    };

    if name == "suprtrio" {
        suprtrio_decrypt_gfx(&mut out);
    } else {
        tumblepb_gfx_rearrange(&mut out);
    }
    Ok(out)
}

/// Assembles `sprgfx` from raw ROMs (`magipur` uses `ROM_CONTINUE`).
fn assemble_sprgfx(rom_set: &LoadedRomSet) -> Result<Vec<u8>, String> {
    if let Some(direct) = rom_set.region("sprgfx") {
        return Ok(direct.to_vec());
    }
    let raw = rom_set.region("sprgfx_raw").ok_or_else(|| {
        format!("missing sprgfx/sprgfx_raw region for '{}'", rom_set.desc.shortname)
    })?;
    let mut buf = vec![0u8; 0x10_0000];
    if raw.len() >= 0x10_0000 {
        // magipur: unico_4 -> 0x80000 (even/odd), unico_5 -> 0x00000 (even/odd)
        scatter_skip1(&mut buf, 0x80000, &raw[0x00000..0x40000]);
        scatter_skip1(&mut buf, 0x80001, &raw[0x40000..0x80000]);
        scatter_skip1(&mut buf, 0x00000, &raw[0x80000..0xC0000]);
        scatter_skip1(&mut buf, 0x00001, &raw[0xC0000..0x10_0000]);
    }
    Ok(buf)
}

/// Assembles `oki` sample ROM, handling `ROM_RELOAD` (`tumbleb2`, `pangpang`) and
/// `ROM_CONTINUE` (`suprtrio`).
fn assemble_oki(rom_set: &LoadedRomSet) -> Result<Vec<u8>, String> {
    let name = rom_set.desc.shortname;
    if let Some(raw) = rom_set.region("oki_raw") {
        // suprtrio: rom3h (0x30000 at 0x00000, 0x50000 at 0x40000) + rom3l (0x20000 at 0x90000)
        let mut out = vec![0u8; 0xB0000];
        if raw.len() >= 0xA0000 {
            out[0x00000..0x30000].copy_from_slice(&raw[0x00000..0x30000]);
            out[0x40000..0x90000].copy_from_slice(&raw[0x30000..0x80000]);
            out[0x90000..0xB0000].copy_from_slice(&raw[0x80000..0xA0000]);
        }
        return Ok(out);
    }
    let src = rom_set.region("oki").ok_or_else(|| format!("missing oki region for '{name}'"))?;
    if matches!(name, "tumbleb2" | "pangpang") {
        // ROM_RELOAD(0x80000, 0x80000)
        let mut out = vec![0u8; 0x10_0000];
        let copy_len = src.len().min(0x80000);
        out[..copy_len].copy_from_slice(&src[..copy_len]);
        out[0x80000..0x80000 + copy_len].copy_from_slice(&src[..copy_len]);
        return Ok(out);
    }
    Ok(src.to_vec())
}

/// Decodes MAME `tcharlayout` (8x8, 4bpp, 2-half planar with `planes = [half+8, half+0, 8, 0]`).
fn decode_tcharlayout(rom: &[u8]) -> DecodedGfx {
    let half = rom.len() / 2;
    let count = half / 16;
    let mut pixels = vec![0u8; count * 64];
    for t in 0..count {
        let base = t * 16;
        let dst_tile = t * 64;
        for y in 0..8usize {
            let off = base + y * 2;
            let p0 = rom[off];
            let p1 = rom[off + 1];
            let p2 = rom[half + off];
            let p3 = rom[half + off + 1];
            let row = dst_tile + y * 8;
            for x in 0..8usize {
                let s = 7 - x;
                pixels[row + x] = (((p3 >> s) & 1) << 3)
                    | (((p2 >> s) & 1) << 2)
                    | (((p1 >> s) & 1) << 1)
                    | ((p0 >> s) & 1);
            }
        }
    }
    DecodedGfx { width: 8, height: 8, count, pixels }
}

/// Decodes MAME `tlayout` (16x16, 4bpp, 2-half planar with right/left 8px column halves swapped).
fn decode_tlayout(rom: &[u8]) -> DecodedGfx {
    let half = rom.len() / 2;
    let count = half / 64;
    let mut pixels = vec![0u8; count * 256];
    for t in 0..count {
        let base = t * 64;
        let dst_tile = t * 256;
        for y in 0..16usize {
            let row = dst_tile + y * 16;
            // Left 8 pixels come from +32 bytes; right 8 pixels come from +0 bytes.
            for half_x in 0..2usize {
                let x_byte_off = if half_x == 0 { 32 } else { 0 };
                let off = base + x_byte_off + y * 2;
                let p0 = rom[off];
                let p1 = rom[off + 1];
                let p2 = rom[half + off];
                let p3 = rom[half + off + 1];
                let x_base = row + half_x * 8;
                for x in 0..8usize {
                    let s = 7 - x;
                    pixels[x_base + x] = (((p3 >> s) & 1) << 3)
                        | (((p2 >> s) & 1) << 2)
                        | (((p1 >> s) & 1) << 1)
                        | ((p0 >> s) & 1);
                }
            }
        }
    }
    DecodedGfx { width: 16, height: 16, count, pixels }
}

/// Decodes MAME `suprtrio_tlayout` (16x16, 4bpp, 4-quarter planar with swapped rows 0/1 and 4/5).
fn decode_suprtrio_tlayout(rom: &[u8]) -> DecodedGfx {
    const Y_BYTES: [usize; 16] = [1, 0, 2, 3, 5, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
    let q = rom.len() / 4;
    let count = q / 32;
    let mut pixels = vec![0u8; count * 256];
    for t in 0..count {
        let base = t * 32;
        let dst_tile = t * 256;
        for (y, &yb) in Y_BYTES.iter().enumerate() {
            let row = dst_tile + y * 16;
            for half_x in 0..2usize {
                let off = base + half_x * 16 + yb;
                let p3 = rom[2 * q + off];
                let p2 = rom[off];
                let p1 = rom[3 * q + off];
                let p0 = rom[q + off];
                let x_base = row + half_x * 8;
                for x in 0..8usize {
                    let s = 7 - x;
                    pixels[x_base + x] = (((p3 >> s) & 1) << 3)
                        | (((p2 >> s) & 1) << 2)
                        | (((p1 >> s) & 1) << 1)
                        | ((p0 >> s) & 1);
                }
            }
        }
    }
    DecodedGfx { width: 16, height: 16, count, pixels }
}

#[inline]
fn xrgb444_rgb(w: u16) -> (u8, u8, u8) {
    let r = (((w >> 8) & 0x0F) as u8) * 17;
    let g = (((w >> 4) & 0x0F) as u8) * 17;
    let b = ((w & 0x0F) as u8) * 17;
    (r, g, b)
}

#[inline]
fn xbgr555_rgb(w: u16) -> (u8, u8, u8) {
    let r5 = (w & 0x1F) as u8;
    let g5 = ((w >> 5) & 0x1F) as u8;
    let b5 = ((w >> 10) & 0x1F) as u8;
    ((r5 << 3) | (r5 >> 2), (g5 << 3) | (g5 >> 2), (b5 << 3) | (b5 >> 2))
}

struct TumblebState {
    cfg: VariantConfig,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    protdata: Vec<u8>,
    oki_rom: Vec<u8>,
    oki2_rom: Vec<u8>,
    oki_window: Vec<u8>,

    mainram: Vec<u16>,
    extra_ram: Vec<u16>,
    extra_ram2: Vec<u16>,
    spriteram: Vec<u16>,
    pf1_data: Vec<u16>,
    pf2_data: Vec<u16>,
    control_0: [u16; 8],
    tilebank: u16,
    pal: Deco16Palette,

    sound_ram: [u8; 0x800],
    soundlatch: u8,
    z80_irq_pending: bool,
    oki_bank: u8,

    ym2151: Ym2151,
    oki: Oki6295,

    music_command: u8,
    music_bank: u8,
    music_is_playing: u8,

    semicom_prot_offset: u8,
    suprtrio_prot_latch: u8,

    irq6_pending: bool,
    in_vblank: bool,
    m68k_pc: u32,
    rng_state: u32,

    input: FrameInput,
    free_play: bool,
    difficulty: Difficulty,
}

impl TumblebState {
    fn reset(&mut self) {
        self.mainram.fill(0);
        self.extra_ram.fill(0);
        self.extra_ram2.fill(0);
        self.spriteram.fill(0);
        self.pf1_data.fill(0);
        self.pf2_data.fill(0);
        self.control_0 = [0; 8];
        self.tilebank = 0;
        self.pal.reset();
        self.refresh_palette();

        self.sound_ram.fill(0);
        self.soundlatch = 0;
        self.z80_irq_pending = false;
        self.oki_bank = 0;

        self.ym2151.reset();
        self.oki.reset();
        self.music_command = 0;
        self.music_bank = 0;
        self.music_is_playing = 0;
        self.rebuild_oki_window();

        self.semicom_prot_offset = 0;
        self.suprtrio_prot_latch = 0;
        self.irq6_pending = false;
        self.in_vblank = false;
        self.m68k_pc = 0;
        self.rng_state = 0x1234_5678;

        // Magic Purple maps RAM at 0x000000 and copies the initial 68k vector table from ROM.
        if self.cfg.main_map == MainMapKind::Magipur && self.main_rom.len() >= 0x80 {
            for (dst, &pair) in
                self.mainram.iter_mut().zip(self.main_rom[..0x80].as_chunks::<2>().0)
            {
                *dst = u16::from_be_bytes(pair);
            }
        }

        // SemiCom sets without a decapped MCU populate shared RAM from protdata on every reset.
        if self.cfg.prot_kind == ProtKind::ProtData && !self.protdata.is_empty() {
            for (dst, &pair) in self.mainram.iter_mut().zip(self.protdata.as_chunks::<2>().0) {
                *dst = u16::from_be_bytes(pair);
            }
        }
    }

    fn rebuild_oki_window(&mut self) {
        self.oki_window.fill(0);
        let base_copy = self.oki_rom.len().min(0x40000);
        self.oki_window[..base_copy].copy_from_slice(&self.oki_rom[..base_copy]);

        match self.cfg.sound_kind {
            SoundKind::Tumbleb2Sim => {
                self.apply_tumbleb2_music_bank(self.music_bank);
            }
            SoundKind::JumpkidsZ80 => {
                self.apply_jumpkids_oki_bank(self.oki_bank);
            }
            SoundKind::SuprtrioZ80 | SoundKind::SemicomZ80YmOki => {
                if self.oki_rom.len() > 0x40000 {
                    self.apply_semicom_oki_bank(self.oki_bank);
                }
            }
            SoundKind::DirectOki | SoundKind::UnicoDirectYmOki => {}
        }
    }

    fn apply_tumbleb2_music_bank(&mut self, bank: u8) {
        self.music_bank = bank;
        let src_off = 0x80000 + 0x38000 + usize::from(bank) * 0x8000;
        if src_off + 0x8000 <= self.oki_rom.len() {
            self.oki_window[0x38000..0x40000]
                .copy_from_slice(&self.oki_rom[src_off..src_off + 0x8000]);
        }
    }

    fn apply_jumpkids_oki_bank(&mut self, data: u8) {
        let bank = data & 0x03;
        self.oki_bank = bank;
        let src_off = usize::from(bank) * 0x20000;
        if src_off + 0x20000 <= self.oki2_rom.len() {
            self.oki_window[0x20000..0x40000]
                .copy_from_slice(&self.oki2_rom[src_off..src_off + 0x20000]);
        }
    }

    fn apply_semicom_oki_bank(&mut self, data: u8) {
        self.oki_bank = data;
        let src_off = usize::from(data) * 0x10000 + 0x40000;
        if src_off + 0x10000 <= self.oki_rom.len() {
            self.oki_window[0x30000..0x40000]
                .copy_from_slice(&self.oki_rom[src_off..src_off + 0x10000]);
        }
    }

    fn tumbleb2_playmusic(&mut self) {
        if self.music_is_playing != 0 {
            let status = self.oki.read_status();
            if (status & 0x08) == 0 {
                self.oki.write(0x80 | (self.music_command & 0x7F), &self.oki_window);
                self.oki.write(0x82, &self.oki_window);
            }
        }
    }

    fn tumbleb2_play_sound(&mut self, sound: u8) {
        let status = self.oki.read_status();
        if (status & 0x01) == 0 {
            self.oki.write(0x80 | sound, &self.oki_window);
            self.oki.write(0x12, &self.oki_window);
        } else if (status & 0x02) == 0 {
            self.oki.write(0x80 | sound, &self.oki_window);
            self.oki.write(0x22, &self.oki_window);
        } else if (status & 0x04) == 0 {
            self.oki.write(0x80 | sound, &self.oki_window);
            self.oki.write(0x42, &self.oki_window);
        }
    }

    fn process_tumbleb2_music_command(&mut self, data: u8) {
        let status = self.oki.read_status();
        if data == 1 {
            if (status & 0x08) != 0 {
                self.oki.write(0x40, &self.oki_window);
                self.music_is_playing = 0;
            }
        } else if self.music_is_playing != data {
            self.music_is_playing = data;
            self.oki.write(0x40, &self.oki_window);
            let (bank, cmd) = match data {
                0x04 => (1, 0x38),
                0x05 | 0x0C => (6, 0x38),
                0x06 | 0x0A => (2, 0x38),
                0x07 | 0x09 => (4, 0x38),
                0x08 => (3, 0x38),
                0x0B => (5, 0x38),
                0x0D => (7, 0x38),
                0x0F => (0, 0x33),
                0x12 => (0, 0x34),
                _ => (8, 0x38),
            };
            self.music_command = cmd;
            self.apply_tumbleb2_music_bank(bank);
            self.tumbleb2_playmusic();
        }
    }

    fn tumbleb2_soundmcu_w(&mut self, data: u16) {
        let cmd = (data & 0xFF) as u8;
        let mapped = TUMBLEB_SOUND_LOOKUP[usize::from(cmd)];
        if mapped == -2 {
            self.process_tumbleb2_music_command(cmd);
        } else if mapped > 0 {
            self.tumbleb2_play_sound(mapped as u8);
        }
    }

    #[inline]
    fn next_rand_u16(&mut self) -> u16 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        (x & 0xFFFF) as u16
    }

    #[inline]
    fn write_palette(&mut self, word_offset: usize, data: u16, mem_mask: u16) {
        if self.pal.ram_lo.is_empty() {
            return;
        }
        let idx = word_offset % self.pal.ram_lo.len();
        let w = (self.pal.ram_lo[idx] & !mem_mask) | (data & mem_mask);
        self.pal.ram_lo[idx] = w;
        match self.cfg.pal_kind {
            PaletteKind::Xbgr444 => {
                self.pal.write_xbgr444(idx, w, 0xFFFF);
            }
            PaletteKind::Xrgb444 => {
                let (r, g, b) = xrgb444_rgb(w);
                self.pal.palette.set_rgb(idx, r, g, b);
            }
            PaletteKind::Xbgr555 => {
                let (r, g, b) = xbgr555_rgb(w);
                self.pal.palette.set_rgb(idx, r, g, b);
            }
        }
    }

    fn refresh_palette(&mut self) {
        match self.cfg.pal_kind {
            PaletteKind::Xbgr444 => self.pal.refresh_all_xbgr444(),
            PaletteKind::Xrgb444 => {
                for (idx, &w) in self.pal.ram_lo.iter().enumerate() {
                    let (r, g, b) = xrgb444_rgb(w);
                    self.pal.palette.set_rgb(idx, r, g, b);
                }
            }
            PaletteKind::Xbgr555 => {
                for (idx, &w) in self.pal.ram_lo.iter().enumerate() {
                    let (r, g, b) = xbgr555_rgb(w);
                    self.pal.palette.set_rgb(idx, r, g, b);
                }
            }
        }
    }

    fn read_players(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFFFu16;
        if p1.has(ArcadePad::UP) {
            v &= !0x0001;
        }
        if p1.has(ArcadePad::DOWN) {
            v &= !0x0002;
        }
        if p1.has(ArcadePad::LEFT) {
            v &= !0x0004;
        }
        if p1.has(ArcadePad::RIGHT) {
            v &= !0x0008;
        }
        if p1.has(ArcadePad::BTN1) {
            v &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) {
            v &= !0x0020;
        }
        if p1.has(ArcadePad::BTN3) {
            v &= !0x0040;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x0080;
        }
        if p2.has(ArcadePad::UP) {
            v &= !0x0100;
        }
        if p2.has(ArcadePad::DOWN) {
            v &= !0x0200;
        }
        if p2.has(ArcadePad::LEFT) {
            v &= !0x0400;
        }
        if p2.has(ArcadePad::RIGHT) {
            v &= !0x0800;
        }
        if p2.has(ArcadePad::BTN1) {
            v &= !0x1000;
        }
        if p2.has(ArcadePad::BTN2) {
            v &= !0x2000;
        }
        if p2.has(ArcadePad::BTN3) {
            v &= !0x4000;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x8000;
        }
        v
    }

    fn read_system(&self) -> u16 {
        if self.cfg.bcstory_1a0_hack && self.m68k_pc == 0x0560 {
            return 0x01A0;
        }

        if self.cfg.prot_kind == ProtKind::SuprtrioLatch {
            let mut v = 0xFF0Fu16 | (u16::from(self.suprtrio_prot_latch & 0x0F) << 4);
            if self.input.pads[0].has(ArcadePad::COIN) {
                v &= !0x0001;
            }
            return v;
        }

        if self.cfg.dsw_kind == DswKind::Semibase {
            let mut v = 0x00FFu16;
            if self.input.pads[0].has(ArcadePad::COIN) {
                v &= !0x0001;
            }
            if self.input.pads[1].has(ArcadePad::COIN) {
                v &= !0x0002;
            }
            if self.input.pads[2].has(ArcadePad::COIN) {
                v &= !0x0004;
            }
            if self.input.pads[3].has(ArcadePad::COIN) {
                v &= !0x0008;
            }
            return v;
        }

        let mut v = 0x00F7u16;
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x0001;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x0002;
        }
        if self.cfg.dsw_kind == DswKind::Wondl96 {
            // MAME PORT_BIT(0x0004, IP_ACTIVE_HIGH, IPT_UNKNOWN): bit 2 must stay 0.
            v &= !0x0004;
        } else if self.input.pads[0].has(ArcadePad::SERVICE) {
            v &= !0x0004;
        }
        if self.in_vblank {
            v |= 0x0008;
        }
        v
    }

    fn read_dsw(&self) -> u16 {
        let mut dsw: u16 = match self.cfg.dsw_kind {
            DswKind::Tumblepb => 0xFEFF,
            DswKind::Metlsavr => 0xFFFF,
            DswKind::Suprtrio => 0xFF10,
            DswKind::Fncywld => 0xFFF7,
            DswKind::Htchctch => 0x7FFF,
            DswKind::Chokchok => 0x3FFF,
            DswKind::Magicbal => 0xFF7F,
            DswKind::Wlstar => 0x7FFF,
            DswKind::Wondl96 => 0xFF7F,
            DswKind::Sdfight => 0xFF7F,
            DswKind::Bcstory => 0xDF7F,
            DswKind::Semibase => 0xFF7F,
            DswKind::Dquizgo => 0xFF7F,
            DswKind::Carket => 0xFF7F,
        };

        if self.free_play {
            match self.cfg.dsw_kind {
                DswKind::Suprtrio => dsw |= 0x0007,
                DswKind::Wondl96 => dsw &= !0x0001,
                DswKind::Sdfight | DswKind::Bcstory | DswKind::Semibase | DswKind::Dquizgo => {
                    dsw &= !0x0100;
                }
                _ => {}
            }
        }

        if self.input.service_active {
            match self.cfg.dsw_kind {
                DswKind::Suprtrio => dsw |= 0x0080,
                DswKind::Metlsavr | DswKind::Htchctch | DswKind::Chokchok => dsw &= !0x0100,
                DswKind::Sdfight
                | DswKind::Bcstory
                | DswKind::Semibase
                | DswKind::Dquizgo
                | DswKind::Carket => dsw &= !0x0001,
                _ => {}
            }
        }

        if self.difficulty != Difficulty::Default {
            match self.cfg.dsw_kind {
                DswKind::Tumblepb => {
                    let bits = match self.difficulty {
                        Difficulty::Easiest | Difficulty::Easy => 0x1000,
                        Difficulty::Normal | Difficulty::Default => 0x3000,
                        Difficulty::Hard => 0x2000,
                        Difficulty::Hardest => 0x0000,
                    };
                    dsw = (dsw & !0x3000) | bits;
                }
                DswKind::Suprtrio => {
                    if matches!(self.difficulty, Difficulty::Hard | Difficulty::Hardest) {
                        dsw |= 0x0020;
                    } else {
                        dsw &= !0x0020;
                    }
                }
                DswKind::Fncywld => {
                    let bits = match self.difficulty {
                        Difficulty::Easiest | Difficulty::Easy => 0x3000,
                        Difficulty::Normal | Difficulty::Default => 0x2000,
                        Difficulty::Hard => 0x1000,
                        Difficulty::Hardest => 0x0000,
                    };
                    dsw = (dsw & !0x3000) | bits;
                }
                DswKind::Htchctch | DswKind::Chokchok => {
                    let bits = match self.difficulty {
                        Difficulty::Easiest | Difficulty::Easy => 0x0000,
                        Difficulty::Normal | Difficulty::Default => 0x0600,
                        Difficulty::Hard => 0x0200,
                        Difficulty::Hardest => 0x0400,
                    };
                    dsw = (dsw & !0x0600) | bits;
                }
                DswKind::Wlstar => {
                    let bits = match self.difficulty {
                        Difficulty::Easiest | Difficulty::Easy => 0x0000,
                        Difficulty::Normal | Difficulty::Default => 0x00C0,
                        Difficulty::Hard => 0x0040,
                        Difficulty::Hardest => 0x0080,
                    };
                    dsw = (dsw & !0x00C0) | bits;
                }
                DswKind::Wondl96 => {
                    let bits = match self.difficulty {
                        Difficulty::Easiest => 0x0400,
                        Difficulty::Easy => 0x0800,
                        Difficulty::Normal | Difficulty::Default => 0x0E00,
                        Difficulty::Hard => 0x0A00,
                        Difficulty::Hardest => 0x0C00,
                    };
                    dsw = (dsw & !0x0E00) | bits;
                }
                DswKind::Sdfight | DswKind::Bcstory | DswKind::Semibase | DswKind::Dquizgo => {
                    let bits = match self.difficulty {
                        Difficulty::Easiest => 0x0004,
                        Difficulty::Easy => 0x0008,
                        Difficulty::Normal | Difficulty::Default => 0x000E,
                        Difficulty::Hard => 0x000A,
                        Difficulty::Hardest => 0x000C,
                    };
                    dsw = (dsw & !0x000E) | bits;
                }
                DswKind::Carket => {
                    let bits = match self.difficulty {
                        Difficulty::Easiest | Difficulty::Easy => 0x0000,
                        Difficulty::Normal | Difficulty::Default => 0x0006,
                        Difficulty::Hard => 0x0002,
                        Difficulty::Hardest => 0x0004,
                    };
                    dsw = (dsw & !0x0006) | bits;
                }
                DswKind::Metlsavr | DswKind::Magicbal => {}
            }
        }

        dsw
    }

    fn read_controls(&self, byte_off: u32) -> u16 {
        match byte_off & 0x0E {
            0x00 => self.read_players(),
            0x02 => self.read_dsw(),
            0x08 => self.read_system(),
            _ => 0,
        }
    }

    fn write_tilebank(&mut self, data: u16, mem_mask: u16) {
        let masked = data & mem_mask;
        match self.cfg.tilebank_kind {
            TilebankKind::None => {}
            TilebankKind::Bcstory => self.tilebank = masked,
            TilebankKind::Chokchok => self.tilebank = masked.wrapping_shl(1),
            TilebankKind::Wlstar => self.tilebank = data & 0x4000,
            TilebankKind::Suprtrio => self.tilebank = masked.wrapping_shl(14),
        }
    }

    fn m68k_read_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match self.cfg.main_map {
            MainMapKind::Tumblepb => match a {
                0x00_0000..=0x07_FFFE => read_rom_u16(&self.main_rom, a as usize),
                0x10_0000 => 0xFFFF,
                0x12_0000..=0x12_3FFE => {
                    read_word_ram(&self.mainram, ((a - 0x12_0000) >> 1) as usize)
                }
                0x14_0000..=0x14_07FE => self.pal.read_lo(((a - 0x14_0000) >> 1) as usize),
                0x16_0000..=0x16_07FE => {
                    read_word_ram(&self.spriteram, ((a - 0x16_0000) >> 1) as usize)
                }
                0x18_0000..=0x18_000E => self.read_controls(a - 0x18_0000),
                0x1A_0000..=0x1A_07FE => {
                    read_word_ram(&self.extra_ram, ((a - 0x1A_0000) >> 1) as usize)
                }
                0x32_0000..=0x32_0FFE => {
                    read_word_ram(&self.pf1_data, ((a - 0x32_0000) >> 1) as usize)
                }
                0x32_2000..=0x32_2FFE => {
                    read_word_ram(&self.pf2_data, ((a - 0x32_2000) >> 1) as usize)
                }
                _ => 0,
            },
            MainMapKind::Jumpkids => match a {
                0x00_0000..=0x07_FFFE => read_rom_u16(&self.main_rom, a as usize),
                0x12_0000..=0x12_3FFE => {
                    read_word_ram(&self.mainram, ((a - 0x12_0000) >> 1) as usize)
                }
                0x14_0000..=0x14_07FE => self.pal.read_lo(((a - 0x14_0000) >> 1) as usize),
                0x16_0000..=0x16_07FE => {
                    read_word_ram(&self.spriteram, ((a - 0x16_0000) >> 1) as usize)
                }
                0x18_0000..=0x18_000E => self.read_controls(a - 0x18_0000),
                0x1A_0000..=0x1A_07FE => {
                    read_word_ram(&self.extra_ram, ((a - 0x1A_0000) >> 1) as usize)
                }
                0x32_0000..=0x32_0FFE => {
                    read_word_ram(&self.pf1_data, ((a - 0x32_0000) >> 1) as usize)
                }
                0x32_2000..=0x32_2FFE => {
                    read_word_ram(&self.pf2_data, ((a - 0x32_2000) >> 1) as usize)
                }
                _ => 0,
            },
            MainMapKind::Pangpang => match a {
                0x00_0000..=0x07_FFFE => read_rom_u16(&self.main_rom, a as usize),
                0x12_0000..=0x12_3FFE => {
                    read_word_ram(&self.mainram, ((a - 0x12_0000) >> 1) as usize)
                }
                0x14_0000..=0x14_07FE => self.pal.read_lo(((a - 0x14_0000) >> 1) as usize),
                0x16_0000..=0x16_07FE => {
                    read_word_ram(&self.spriteram, ((a - 0x16_0000) >> 1) as usize)
                }
                0x18_0000..=0x18_000E => self.read_controls(a - 0x18_0000),
                0x1A_0000..=0x1A_07FE => {
                    read_word_ram(&self.extra_ram, ((a - 0x1A_0000) >> 1) as usize)
                }
                0x32_0000..=0x32_1FFE => {
                    read_word_ram(&self.pf1_data, ((a - 0x32_0000) >> 1) as usize)
                }
                0x34_0000..=0x34_1FFE => {
                    read_word_ram(&self.pf2_data, ((a - 0x34_0000) >> 1) as usize)
                }
                _ => 0,
            },
            MainMapKind::Suprtrio => match a {
                0x00_0000..=0x07_FFFE => read_rom_u16(&self.main_rom, a as usize),
                0x70_0000..=0x70_0FFE => {
                    read_word_ram(&self.spriteram, ((a - 0x70_0000) >> 1) as usize)
                }
                0xA0_0000..=0xA0_000E => self.control_0[((a - 0xA0_0000) >> 1) as usize],
                0xA2_0000..=0xA2_0FFE => {
                    read_word_ram(&self.pf1_data, ((a - 0xA2_0000) >> 1) as usize)
                }
                0xA2_2000..=0xA2_2FFE => {
                    read_word_ram(&self.pf2_data, ((a - 0xA2_2000) >> 1) as usize)
                }
                0xCF_0000..=0xCF_05FE => self.pal.read_lo(((a - 0xCF_0000) >> 1) as usize),
                0xE0_0000 => self.read_players(),
                0xE4_0000 => self.read_system(),
                0xE8_0002 => self.read_dsw(),
                0xF0_0000..=0xF0_7FFE => {
                    read_word_ram(&self.mainram, ((a - 0xF0_0000) >> 1) as usize)
                }
                _ => 0,
            },
            MainMapKind::Fncywld => match a {
                0x00_0000..=0x0F_FFFE => read_rom_u16(&self.main_rom, a as usize),
                0xFF_0000..=0xFF_FFFE => {
                    read_word_ram(&self.mainram, ((a - 0xFF_0000) >> 1) as usize)
                }
                _ => self.unico_read_word(a),
            },
            MainMapKind::Magipur => match a {
                0x00_0000..=0x00_FFFE => read_word_ram(&self.mainram, (a >> 1) as usize),
                0xF0_0000..=0xFF_FFFE => read_rom_u16(&self.main_rom, (a - 0xF0_0000) as usize),
                _ => self.unico_read_word(a),
            },
            MainMapKind::Semicom => match a {
                0x00_0000..=0x0F_FFFE => read_rom_u16(&self.main_rom, a as usize),
                0x10_0000..=0x10_000E => self.next_rand_u16(),
                0x12_0000..=0x12_3FFE => {
                    read_word_ram(&self.mainram, ((a - 0x12_0000) >> 1) as usize)
                }
                0x14_0000..=0x14_0FFE => self.pal.read_lo(((a - 0x14_0000) >> 1) as usize),
                0x16_0000..=0x16_0FFE => {
                    read_word_ram(&self.spriteram, ((a - 0x16_0000) >> 1) as usize)
                }
                0x18_0000..=0x18_000E => self.read_controls(a - 0x18_0000),
                0x1A_0000..=0x1A_0FFE => {
                    read_word_ram(&self.extra_ram, ((a - 0x1A_0000) >> 1) as usize)
                }
                0x32_0000..=0x32_1FFE => {
                    read_word_ram(&self.pf1_data, ((a - 0x32_0000) >> 1) as usize)
                }
                0x32_2000..=0x32_2FFE => {
                    read_word_ram(&self.pf2_data, ((a - 0x32_2000) >> 1) as usize)
                }
                0x34_1000..=0x34_2FFE => {
                    read_word_ram(&self.extra_ram2, ((a - 0x34_1000) >> 1) as usize)
                }
                _ => 0,
            },
        }
    }

    fn unico_read_word(&self, a: u32) -> u16 {
        match a {
            0x10_0000 => 0xFF00 | u16::from(self.ym2151.read_port(0)),
            0x10_0002 => 0xFF00 | u16::from(self.ym2151.read_port(1)),
            0x10_0004 => 0xFF00 | u16::from(self.oki.read_status()),
            0x14_0000..=0x14_0FFE => self.pal.read_lo(((a - 0x14_0000) >> 1) as usize),
            0x16_0000..=0x16_07FE => {
                read_word_ram(&self.spriteram, ((a - 0x16_0000) >> 1) as usize)
            }
            0x18_0000..=0x18_000E => self.read_controls(a - 0x18_0000),
            0x1A_0000..=0x1A_07FE => {
                read_word_ram(&self.extra_ram, ((a - 0x1A_0000) >> 1) as usize)
            }
            0x32_0000..=0x32_1FFE => read_word_ram(&self.pf1_data, ((a - 0x32_0000) >> 1) as usize),
            0x32_2000..=0x32_3FFE => read_word_ram(&self.pf2_data, ((a - 0x32_2000) >> 1) as usize),
            _ => 0,
        }
    }

    fn m68k_write_word(&mut self, addr: u32, data: u16, mem_mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match self.cfg.main_map {
            MainMapKind::Tumblepb => match a {
                0x10_0000 => match self.cfg.sound_kind {
                    SoundKind::DirectOki => {
                        let cmd = if mem_mask == 0xFFFF {
                            (data & 0xFF) as u8
                        } else {
                            ((data >> 8) & 0xFF) as u8
                        };
                        self.oki.write(cmd, &self.oki_window);
                    }
                    SoundKind::Tumbleb2Sim => self.tumbleb2_soundmcu_w(data),
                    _ => {}
                },
                0x12_0000..=0x12_3FFE => {
                    write_word_ram(
                        &mut self.mainram,
                        ((a - 0x12_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x14_0000..=0x14_07FE => {
                    self.write_palette(((a - 0x14_0000) >> 1) as usize, data, mem_mask);
                }
                0x16_0000..=0x16_07FE => {
                    write_word_ram(
                        &mut self.spriteram,
                        ((a - 0x16_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x1A_0000..=0x1A_07FE => {
                    write_word_ram(
                        &mut self.extra_ram,
                        ((a - 0x1A_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x30_0000..=0x30_000E => {
                    let idx = ((a - 0x30_0000) >> 1) as usize;
                    self.control_0[idx] = (self.control_0[idx] & !mem_mask) | (data & mem_mask);
                }
                0x32_0000..=0x32_0FFE => {
                    write_word_ram(
                        &mut self.pf1_data,
                        ((a - 0x32_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x32_2000..=0x32_2FFE => {
                    write_word_ram(
                        &mut self.pf2_data,
                        ((a - 0x32_2000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                _ => {}
            },
            MainMapKind::Jumpkids => match a {
                0x10_0000 => {
                    self.soundlatch = (data & 0xFF) as u8;
                    self.z80_irq_pending = true;
                }
                0x12_0000..=0x12_3FFE => {
                    write_word_ram(
                        &mut self.mainram,
                        ((a - 0x12_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x14_0000..=0x14_07FE => {
                    self.write_palette(((a - 0x14_0000) >> 1) as usize, data, mem_mask);
                }
                0x16_0000..=0x16_07FE => {
                    write_word_ram(
                        &mut self.spriteram,
                        ((a - 0x16_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x1A_0000..=0x1A_07FE => {
                    write_word_ram(
                        &mut self.extra_ram,
                        ((a - 0x1A_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x30_0000..=0x30_000E => {
                    let idx = ((a - 0x30_0000) >> 1) as usize;
                    self.control_0[idx] = (self.control_0[idx] & !mem_mask) | (data & mem_mask);
                }
                0x32_0000..=0x32_0FFE => {
                    write_word_ram(
                        &mut self.pf1_data,
                        ((a - 0x32_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x32_2000..=0x32_2FFE => {
                    write_word_ram(
                        &mut self.pf2_data,
                        ((a - 0x32_2000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                _ => {}
            },
            MainMapKind::Pangpang => match a {
                0x10_0000 => self.tumbleb2_soundmcu_w(data),
                0x12_0000..=0x12_3FFE => {
                    write_word_ram(
                        &mut self.mainram,
                        ((a - 0x12_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x14_0000..=0x14_07FE => {
                    self.write_palette(((a - 0x14_0000) >> 1) as usize, data, mem_mask);
                }
                0x16_0000..=0x16_07FE => {
                    write_word_ram(
                        &mut self.spriteram,
                        ((a - 0x16_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x1A_0000..=0x1A_07FE => {
                    write_word_ram(
                        &mut self.extra_ram,
                        ((a - 0x1A_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x30_0000..=0x30_000E => {
                    let idx = ((a - 0x30_0000) >> 1) as usize;
                    self.control_0[idx] = (self.control_0[idx] & !mem_mask) | (data & mem_mask);
                }
                0x32_0000..=0x32_1FFE => {
                    write_word_ram(
                        &mut self.pf1_data,
                        ((a - 0x32_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x34_0000..=0x34_1FFE => {
                    write_word_ram(
                        &mut self.pf2_data,
                        ((a - 0x34_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                _ => {}
            },
            MainMapKind::Suprtrio => match a {
                0x70_0000..=0x70_0FFE => {
                    write_word_ram(
                        &mut self.spriteram,
                        ((a - 0x70_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0xA0_0000..=0xA0_000E => {
                    let idx = ((a - 0xA0_0000) >> 1) as usize;
                    self.control_0[idx] = (self.control_0[idx] & !mem_mask) | (data & mem_mask);
                }
                0xA2_0000..=0xA2_0FFE => {
                    write_word_ram(
                        &mut self.pf1_data,
                        ((a - 0xA2_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0xA2_2000..=0xA2_2FFE => {
                    write_word_ram(
                        &mut self.pf2_data,
                        ((a - 0xA2_2000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0xCF_0000..=0xCF_05FE => {
                    self.write_palette(((a - 0xCF_0000) >> 1) as usize, data, mem_mask);
                }
                0xE0_0000 => self.write_tilebank(data, mem_mask),
                0xEC_0000 => {
                    if (mem_mask & 0x00FF) != 0 {
                        self.soundlatch = (data & 0xFF) as u8;
                    }
                }
                0xEE_0000 => {
                    if (mem_mask & 0x00FF) != 0 {
                        self.suprtrio_prot_latch = (data & 0x0F) as u8;
                    }
                }
                0xF0_0000..=0xF0_7FFE => {
                    write_word_ram(
                        &mut self.mainram,
                        ((a - 0xF0_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                _ => {}
            },
            MainMapKind::Fncywld => match a {
                0xFF_0000..=0xFF_FFFE => {
                    write_word_ram(
                        &mut self.mainram,
                        ((a - 0xFF_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                _ => self.unico_write_word(a, data, mem_mask),
            },
            MainMapKind::Magipur => match a {
                0x00_0000..=0x00_FFFE => {
                    write_word_ram(&mut self.mainram, (a >> 1) as usize, data, mem_mask);
                }
                _ => self.unico_write_word(a, data, mem_mask),
            },
            MainMapKind::Semicom => match a {
                0x10_0000 => {
                    if (mem_mask & 0x00FF) != 0 {
                        self.soundlatch = (data & 0xFF) as u8;
                    }
                }
                0x10_0002 => self.write_tilebank(data, mem_mask),
                0x12_0000..=0x12_3FFE => {
                    write_word_ram(
                        &mut self.mainram,
                        ((a - 0x12_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x14_0000..=0x14_0FFE => {
                    self.write_palette(((a - 0x14_0000) >> 1) as usize, data, mem_mask);
                }
                0x16_0000..=0x16_0FFE => {
                    write_word_ram(
                        &mut self.spriteram,
                        ((a - 0x16_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x1A_0000..=0x1A_0FFE => {
                    write_word_ram(
                        &mut self.extra_ram,
                        ((a - 0x1A_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x30_0000..=0x30_000E => {
                    let idx = ((a - 0x30_0000) >> 1) as usize;
                    self.control_0[idx] = (self.control_0[idx] & !mem_mask) | (data & mem_mask);
                }
                0x32_0000..=0x32_1FFE => {
                    write_word_ram(
                        &mut self.pf1_data,
                        ((a - 0x32_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x32_2000..=0x32_2FFE => {
                    write_word_ram(
                        &mut self.pf2_data,
                        ((a - 0x32_2000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x34_1000..=0x34_2FFE => {
                    write_word_ram(
                        &mut self.extra_ram2,
                        ((a - 0x34_1000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                _ => {}
            },
        }
    }

    fn unico_write_word(&mut self, a: u32, data: u16, mem_mask: u16) {
        match a {
            0x10_0000 => {
                if (mem_mask & 0x00FF) != 0 {
                    self.ym2151.write_port(0, (data & 0xFF) as u8);
                }
            }
            0x10_0002 => {
                if (mem_mask & 0x00FF) != 0 {
                    self.ym2151.write_port(1, (data & 0xFF) as u8);
                }
            }
            0x10_0004 => {
                if (mem_mask & 0x00FF) != 0 {
                    self.oki.write((data & 0xFF) as u8, &self.oki_window);
                }
            }
            0x14_0000..=0x14_0FFE => {
                self.write_palette(((a - 0x14_0000) >> 1) as usize, data, mem_mask);
            }
            0x16_0000..=0x16_07FE => {
                write_word_ram(
                    &mut self.spriteram,
                    ((a - 0x16_0000) >> 1) as usize,
                    data,
                    mem_mask,
                );
            }
            0x1A_0000..=0x1A_07FE => {
                write_word_ram(
                    &mut self.extra_ram,
                    ((a - 0x1A_0000) >> 1) as usize,
                    data,
                    mem_mask,
                );
            }
            0x30_0000..=0x30_000E => {
                let idx = ((a - 0x30_0000) >> 1) as usize;
                self.control_0[idx] = (self.control_0[idx] & !mem_mask) | (data & mem_mask);
            }
            0x32_0000..=0x32_1FFE => {
                write_word_ram(&mut self.pf1_data, ((a - 0x32_0000) >> 1) as usize, data, mem_mask);
            }
            0x32_2000..=0x32_3FFE => {
                write_word_ram(&mut self.pf2_data, ((a - 0x32_2000) >> 1) as usize, data, mem_mask);
            }
            _ => {}
        }
    }
}

struct TumblebM68kBus<'a> {
    st: &'a mut TumblebState,
}

impl M68kBus for TumblebM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.st.m68k_read_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.st.m68k_read_word(addr)
    }

    fn fetch_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.st.m68k_pc = addr.wrapping_add(2) & 0x00FF_FFFF;
        self.st.m68k_read_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let dup = (u16::from(val) << 8) | u16::from(val);
        let mask = if (addr & 1) == 0 { 0xFF00 } else { 0x00FF };
        self.st.m68k_write_word(addr & !1, dup, mask);
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.st.m68k_write_word(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.st.irq6_pending { 6 } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.st.irq6_pending { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 6 {
            self.st.irq6_pending = false;
        }
        None
    }
}

struct TumblebZ80Bus<'a> {
    st: &'a mut TumblebState,
}

impl Z80Bus for TumblebZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match self.st.cfg.sound_kind {
            SoundKind::JumpkidsZ80 => match address {
                0x0000..=0x0FFF => read_rom_u8(&self.st.audio_rom, usize::from(address)),
                0x8000..=0x87FF => self.st.sound_ram[usize::from(address - 0x8000)],
                0x9800 => self.st.oki.read_status(),
                0xA000 => self.st.soundlatch,
                _ => 0xFF,
            },
            SoundKind::SuprtrioZ80 => match address {
                0x0000..=0xCFFF => read_rom_u8(&self.st.audio_rom, usize::from(address)),
                0xD000..=0xD7FF => self.st.sound_ram[usize::from(address - 0xD000)],
                0xF002 => self.st.oki.read_status(),
                0xF008 => self.st.soundlatch,
                _ => 0xFF,
            },
            SoundKind::SemicomZ80YmOki => match address {
                0x0000..=0xCFFF => read_rom_u8(&self.st.audio_rom, usize::from(address)),
                0xD000..=0xD7FF => self.st.sound_ram[usize::from(address - 0xD000)],
                0xF000..=0xF001 => self.st.ym2151.read_port((address & 1) as u8),
                0xF002 => self.st.oki.read_status(),
                0xF008 => self.st.soundlatch,
                _ => 0xFF,
            },
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match self.st.cfg.sound_kind {
            SoundKind::JumpkidsZ80 => match address {
                0x8000..=0x87FF => self.st.sound_ram[usize::from(address - 0x8000)] = value,
                0x9000 => self.st.apply_jumpkids_oki_bank(value),
                0x9800 => self.st.oki.write(value, &self.st.oki_window),
                _ => {}
            },
            SoundKind::SuprtrioZ80 => match address {
                0xD000..=0xD7FF => self.st.sound_ram[usize::from(address - 0xD000)] = value,
                0xF002 => self.st.oki.write(value, &self.st.oki_window),
                0xF00E => self.st.apply_semicom_oki_bank(value),
                _ => {}
            },
            SoundKind::SemicomZ80YmOki => match address {
                0xD000..=0xD7FF => self.st.sound_ram[usize::from(address - 0xD000)] = value,
                0xF000..=0xF001 => self.st.ym2151.write_port((address & 1) as u8, value),
                0xF002 => self.st.oki.write(value, &self.st.oki_window),
                0xF00E => self.st.apply_semicom_oki_bank(value),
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
        match self.st.cfg.sound_kind {
            SoundKind::JumpkidsZ80 => self.st.z80_irq_pending,
            SoundKind::SemicomZ80YmOki => self.st.ym2151.irq(),
            _ => false,
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.int(at) { at } else { at.saturating_add(128) }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        if self.st.cfg.sound_kind == SoundKind::JumpkidsZ80 {
            self.st.z80_irq_pending = false;
        }
        0xFF
    }
}

struct SemiComMcuBus<'a> {
    st: &'a mut TumblebState,
}

impl Mcs51Bus for SemiComMcuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        if self.st.mcu_rom.is_empty() {
            0x00
        } else {
            self.st.mcu_rom[usize::from(address) % self.st.mcu_rom.len()]
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _at: u64) {
        let idx = self.st.cfg.prot_base_words + usize::from(self.st.semicom_prot_offset);
        match port {
            0 => {
                if idx < self.st.mainram.len() {
                    self.st.mainram[idx] = (self.st.mainram[idx] & 0xFF00) | u16::from(value);
                }
            }
            1 => {
                if idx < self.st.mainram.len() {
                    self.st.mainram[idx] =
                        (self.st.mainram[idx] & 0x00FF) | (u16::from(value) << 8);
                }
            }
            2 => {
                self.st.semicom_prot_offset = value;
            }
            _ => {}
        }
    }
}

/// Complete Data East Tumblepop Bootleg / SemiCom / Unico 68000 arcade board driver.
pub struct TumblebBoard {
    rom_set: &'static RomSetDesc,
    cpu_speed_percent: u32,
    m68k: M68kCpu,
    z80: Z80Cpu,
    mcu: Mcs51Cpu,
    st: TumblebState,

    tile_8x8: DecodedGfx,
    tile_16x16: DecodedGfx,
    spr_gfx: DecodedGfx,
    sprgen: DecoSpr,
    screen: DecoScreen,

    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    m68k_frac: f64,
    z80_frac: f64,
    mcu_frac: f64,
    ym_frac: f64,
    oki_frac: f64,
    frame_count: u64,
}

impl TumblebBoard {
    /// Constructs a new [`TumblebBoard`] from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if the ROM set shortname is unsupported or a required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let cfg = VariantConfig::for_shortname(rom_set.desc.shortname)?;
        let main_rom = assemble_maincpu(rom_set)?;
        let audio_rom = assemble_audiocpu(rom_set);
        let mcu_rom = optional_region(rom_set, "protection");
        let protdata = optional_region(rom_set, "user1");
        let tilegfx_raw = assemble_tilegfx(rom_set)?;
        let sprgfx_raw = assemble_sprgfx(rom_set)?;
        let oki_rom = assemble_oki(rom_set)?;
        let oki2_rom = optional_region(rom_set, "oki2");

        let tile_8x8 = decode_tcharlayout(&tilegfx_raw);
        let tile_16x16 = if cfg.tile_format == TileFormat::Suprtrio {
            decode_suprtrio_tlayout(&tilegfx_raw)
        } else {
            decode_tlayout(&tilegfx_raw)
        };
        let spr_gfx = decode_tlayout(&sprgfx_raw);

        let mut sprgen = DecoSpr::new();
        sprgen.is_bootleg = true;
        if cfg.tile_format == TileFormat::Unico {
            sprgen.transpen = 15;
        }

        let st = TumblebState {
            cfg,
            main_rom,
            audio_rom,
            mcu_rom,
            protdata,
            oki_rom,
            oki2_rom,
            oki_window: vec![0u8; 0x40000],
            mainram: vec![0u16; cfg.mainram_words],
            extra_ram: vec![0u16; cfg.extra_ram_words],
            extra_ram2: vec![0u16; cfg.extra_ram2_words],
            spriteram: vec![0u16; cfg.spriteram_words],
            pf1_data: vec![0u16; cfg.pf1_words],
            pf2_data: vec![0u16; cfg.pf2_words],
            control_0: [0u16; 8],
            tilebank: 0,
            pal: Deco16Palette::new(cfg.pal_entries),
            sound_ram: [0u8; 0x800],
            soundlatch: 0,
            z80_irq_pending: false,
            oki_bank: 0,
            ym2151: Ym2151::new(),
            oki: Oki6295::new(true),
            music_command: 0,
            music_bank: 0,
            music_is_playing: 0,
            semicom_prot_offset: 0,
            suprtrio_prot_latch: 0,
            irq6_pending: false,
            in_vblank: false,
            m68k_pc: 0,
            rng_state: 0x1234_5678,
            input: FrameInput::default(),
            free_play: config.free_play,
            difficulty: config.difficulty,
        };

        let mut board = Self {
            rom_set: rom_set.desc,
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
            m68k: M68kCpu::new(),
            z80: crate::z80::power_on(),
            mcu: Mcs51Cpu::new(Mcs51Model::I8052),
            st,
            tile_8x8,
            tile_16x16,
            spr_gfx,
            sprgen,
            screen: DecoScreen::new(SCREEN_WIDTH, SCREEN_HEIGHT),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ym_buf: Vec::with_capacity(4096),
            oki_buf: Vec::with_capacity(1024),
            m68k_frac: 0.0,
            z80_frac: 0.0,
            mcu_frac: 0.0,
            ym_frac: 0.0,
            oki_frac: 0.0,
            frame_count: 0,
        };
        board.reset();
        Ok(board)
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tilemap_8x8(
        &mut self,
        scrollx: i32,
        scrolly: i32,
        flip: bool,
        pal_base: usize,
        transpen: Option<u8>,
    ) {
        let rows = self.st.cfg.pf1_8x8_rows;
        let map_w = 64 * 8;
        let map_h = rows * 8;
        let w_mask = map_w - 1;
        let h_mask = map_h - 1;
        let screen_w = SCREEN_WIDTH as usize;
        let screen_h = SCREEN_HEIGHT as usize;

        for sy in 0..screen_h {
            let vy =
                if flip { (screen_h - 1 - sy) as i32 + Y_CLIP_TOP } else { sy as i32 + Y_CLIP_TOP };
            let src_y = (vy.wrapping_add(scrolly)) as usize & h_mask;
            let row = src_y >> 3;
            let py = src_y & 7;

            for sx in 0..screen_w {
                let vx = if flip { (screen_w - 1 - sx) as i32 } else { sx as i32 };
                let src_x = (vx.wrapping_add(scrollx)) as usize & w_mask;
                let col = src_x >> 3;
                let px = src_x & 7;
                let tile_idx = row * 64 + col;

                let (code, color) = match self.st.cfg.tile_format {
                    TileFormat::Standard | TileFormat::Suprtrio => {
                        let data = read_word_ram(&self.st.pf1_data, tile_idx);
                        (
                            usize::from((data & 0x0FFF) | self.st.tilebank),
                            usize::from((data >> 12) & 0x0F),
                        )
                    }
                    TileFormat::Unico => {
                        let data = read_word_ram(&self.st.pf1_data, tile_idx * 2);
                        let attr = read_word_ram(&self.st.pf1_data, tile_idx * 2 + 1);
                        (usize::from(data & 0x1FFF), usize::from(attr & 0x1F))
                    }
                    TileFormat::Pangpang => {
                        let attr = read_word_ram(&self.st.pf1_data, tile_idx * 2);
                        let data = read_word_ram(&self.st.pf1_data, tile_idx * 2 + 1);
                        (usize::from(data & 0x1FFF), usize::from((attr >> 12) & 0x0F))
                    }
                };

                let tile = self.tile_8x8.tile(code);
                if tile.is_empty() {
                    continue;
                }
                let pen = tile[py * 8 + px];
                if transpen.is_some_and(|tp| pen == tp) {
                    continue;
                }
                let pal_idx = pal_base + (color << 4) + usize::from(pen);
                self.screen.set_pixel(sx as u32, sy as u32, self.st.pal.palette.get(pal_idx));
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tilemap_16x16(
        &mut self,
        use_pf2: bool,
        scrollx: i32,
        scrolly: i32,
        flip: bool,
        pal_base: usize,
        transpen: Option<u8>,
    ) {
        let map_w = 64 * 16;
        let map_h = 32 * 16;
        let w_mask = map_w - 1;
        let h_mask = map_h - 1;
        let screen_w = SCREEN_WIDTH as usize;
        let screen_h = SCREEN_HEIGHT as usize;
        let ram = if use_pf2 { &self.st.pf2_data } else { &self.st.pf1_data };

        for sy in 0..screen_h {
            let vy =
                if flip { (screen_h - 1 - sy) as i32 + Y_CLIP_TOP } else { sy as i32 + Y_CLIP_TOP };
            let src_y = (vy.wrapping_add(scrolly)) as usize & h_mask;
            let row = src_y >> 4;
            let py = src_y & 15;

            for sx in 0..screen_w {
                let vx = if flip { (screen_w - 1 - sx) as i32 } else { sx as i32 };
                let src_x = (vx.wrapping_add(scrollx)) as usize & w_mask;
                let col = src_x >> 4;
                let px = src_x & 15;
                // MAME tumblep_scan mapper
                let tile_idx = (col & 0x1F) + ((row & 0x1F) << 5) + ((col & 0x60) << 5);

                let (code, color) = match self.st.cfg.tile_format {
                    TileFormat::Standard | TileFormat::Suprtrio => {
                        let data = read_word_ram(ram, tile_idx);
                        (
                            usize::from((data & 0x0FFF) | (self.st.tilebank >> 2)),
                            usize::from((data >> 12) & 0x0F),
                        )
                    }
                    TileFormat::Unico => {
                        let data = read_word_ram(ram, tile_idx * 2);
                        let attr = read_word_ram(ram, tile_idx * 2 + 1);
                        (usize::from(data & 0x1FFF), usize::from(attr & 0x1F))
                    }
                    TileFormat::Pangpang => {
                        let attr = read_word_ram(ram, tile_idx * 2);
                        let data = read_word_ram(ram, tile_idx * 2 + 1);
                        let c = if use_pf2 {
                            usize::from(data & 0x0FFF) + 0x1000
                        } else {
                            usize::from(data & 0x1FFF)
                        };
                        (c, usize::from((attr >> 12) & 0x0F))
                    }
                };

                let tile = self.tile_16x16.tile(code);
                if tile.is_empty() {
                    continue;
                }
                let pen = tile[py * 16 + px];
                if transpen.is_some_and(|tp| pen == tp) {
                    continue;
                }
                let pal_idx = pal_base + (color << 4) + usize::from(pen);
                self.screen.set_pixel(sx as u32, sy as u32, self.st.pal.palette.get(pal_idx));
            }
        }
    }

    fn render_video(&mut self) {
        self.screen.clear([0, 0, 0, 0xFF]);

        if self.st.cfg.screen_update == ScreenUpdateKind::Suprtrio {
            let pf1x = -i32::from(self.st.control_0[1]) - 6;
            let pf1y = -i32::from(self.st.control_0[2]);
            let pf2x = -i32::from(self.st.control_0[3]) - 2;
            let pf2y = -i32::from(self.st.control_0[4]);

            self.draw_tilemap_16x16(true, pf2x, pf2y, false, 0x200, None);
            self.draw_tilemap_16x16(false, pf1x, pf1y, false, 0x100, Some(0));
            self.sprgen.flip_screen = false;
            self.sprgen.draw_sprites(
                &mut self.screen,
                &self.st.pal.palette,
                &self.spr_gfx,
                &self.st.spriteram,
                self.frame_count,
                Y_CLIP_TOP,
                0,
                |col, _ext| (col >> 9) & 0x0F,
                None::<fn(u16, bool) -> u8>,
            );
            return;
        }

        let flip = (self.st.control_0[0] & 0x80) != 0;
        let (pf1x_offs, pf1y_offs, pf2x_offs, pf2y_offs) = match self.st.cfg.screen_update {
            ScreenUpdateKind::Tumblepb => {
                let offs = if flip { 1 } else { -1 };
                let offs2 = if flip { -3 } else { -5 };
                (offs2, 0, offs, 0)
            }
            ScreenUpdateKind::SemicomAltOffsets => (-5, 0, -1, 2),
            ScreenUpdateKind::Bcstory => {
                let offs = if flip { 1 } else { 8 };
                let offs2 = if flip { -3 } else { 8 };
                (offs2, 0, offs, 0)
            }
            ScreenUpdateKind::Semibase => (-2, 0, -1, 0),
            ScreenUpdateKind::Sdfight => (-5, -16, -1, 0),
            ScreenUpdateKind::Suprtrio => (0, 0, 0, 0),
        };

        let pf1x = i32::from(self.st.control_0[1]) + pf1x_offs;
        let pf1y = i32::from(self.st.control_0[2]) + pf1y_offs;
        let pf2x = i32::from(self.st.control_0[3]) + pf2x_offs;
        let pf2y = i32::from(self.st.control_0[4]) + pf2y_offs;

        let (pf1_8_base, pf1_16_base, pf2_base, transpen, spr_col_mask) =
            if self.st.cfg.tile_format == TileFormat::Unico {
                (0x400usize, 0x200usize, 0x400usize, 15u8, 0x1Fu16)
            } else {
                (0x100usize, 0x100usize, 0x200usize, 0u8, 0x0Fu16)
            };

        self.draw_tilemap_16x16(true, pf2x, pf2y, flip, pf2_base, None);
        if (self.st.control_0[6] & 0x80) != 0 {
            self.draw_tilemap_8x8(pf1x, pf1y, flip, pf1_8_base, Some(transpen));
        } else {
            self.draw_tilemap_16x16(false, pf1x, pf1y, flip, pf1_16_base, Some(transpen));
        }

        self.sprgen.flip_screen = flip;
        self.sprgen.draw_sprites(
            &mut self.screen,
            &self.st.pal.palette,
            &self.spr_gfx,
            &self.st.spriteram,
            self.frame_count,
            Y_CLIP_TOP,
            0,
            |col, _ext| (col >> 9) & spr_col_mask,
            None::<fn(u16, bool) -> u8>,
        );
    }
}

impl ArcadeDriver for TumblebBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        let cfg = self.st.cfg;
        let snd = match cfg.sound_kind {
            SoundKind::DirectOki => "OKI M6295",
            SoundKind::Tumbleb2Sim => "OKI M6295 (PIC sim)",
            SoundKind::JumpkidsZ80 => "Z80 + OKI M6295",
            SoundKind::UnicoDirectYmOki => "YM2151 + OKI M6295",
            SoundKind::SuprtrioZ80 => "Z80 + OKI M6295",
            SoundKind::SemicomZ80YmOki => "Z80 + YM2151 + OKI M6295",
        };
        let mcu = if cfg.uses_mcu() { " + 87C52 MCU" } else { "" };
        format!(
            "M68000 @ {:.2} MHz{mcu}, {snd}, DECO 52 bootleg video",
            f64::from(cfg.m68k_clock_hz) / 1_000_000.0
        )
    }

    fn reset(&mut self) {
        self.st.reset();
        self.sprgen.reset();
        {
            let mut bus = TumblebM68kBus { st: &mut self.st };
            self.m68k.reset(&mut bus);
        }
        self.z80.reset();
        self.mcu.reset();
        self.mixer.reset();
        self.m68k_frac = 0.0;
        self.z80_frac = 0.0;
        self.mcu_frac = 0.0;
        self.ym_frac = 0.0;
        self.oki_frac = 0.0;
        self.frame_count = 0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.st.input = *input;
        let cfg = self.st.cfg;
        let lines = f64::from(cfg.total_scanlines);

        let z80_per_line = if cfg.uses_z80() {
            f64::from(cfg.z80_clock_hz) / (cfg.refresh_hz * lines)
        } else {
            0.0
        };
        let mcu_per_line = if cfg.uses_mcu() {
            (f64::from(cfg.mcu_clock_hz) / (MCS51_CLOCKS_PER_CYCLE as f64))
                / (cfg.refresh_hz * lines)
        } else {
            0.0
        };
        let ym_per_line = if cfg.uses_ym2151() {
            (f64::from(cfg.ym2151_clock_hz) / f64::from(OPM_CLOCKS_PER_SAMPLE))
                / (cfg.refresh_hz * lines)
        } else {
            0.0
        };
        let oki_per_line = (f64::from(cfg.oki_clock_hz)
            / f64::from(self.st.oki.clocks_per_sample()))
            / (cfg.refresh_hz * lines);

        self.ym_buf.clear();
        self.oki_buf.clear();

        // Super Trio polls the soundlatch tightly; use 2 sub-slices per scanline for tighter sync.
        let sub_slices: u32 = if cfg.sound_kind == SoundKind::SuprtrioZ80 { 2 } else { 1 };
        let sub_div = f64::from(sub_slices);

        // Frames start at VBLANK with `irq6_line_hold`, none at power on; the 68000 runs on the
        // frame grid and VBLANK lasts the part of the frame MAME's screen gives it.
        let (m68k_start, m68k_end) = crate::frame::bounds_rate(
            self.m68k.cycles(),
            u64::from(cfg.m68k_clock_hz) * u64::from(self.cpu_speed_percent) / 100,
            cfg.rate.0,
            cfg.rate.1,
        );
        let m68k_span = m68k_end as i64 - m68k_start;
        let slices = i64::from(cfg.total_scanlines * sub_slices);
        let mut slice = 0i64;

        for line in 0..cfg.total_scanlines {
            self.st.in_vblank =
                u64::from(line) * cfg.vblank.1 < cfg.vblank.0 * u64::from(cfg.total_scanlines);
            if line == 0 && m68k_start >= 0 {
                self.st.irq6_pending = true;
                self.m68k.invalidate_irq_cache();
                if cfg.sound_kind == SoundKind::Tumbleb2Sim {
                    self.st.tumbleb2_playmusic();
                }
            }

            for _ in 0..sub_slices {
                if mcu_per_line > 0.0 {
                    self.mcu_frac += mcu_per_line / sub_div;
                    let step = self.mcu_frac as u64;
                    self.mcu_frac -= step as f64;
                    if step > 0 {
                        let target = self.mcu.cycles().saturating_add(step);
                        let mut bus = SemiComMcuBus { st: &mut self.st };
                        self.mcu.run(&mut bus, target);
                    }
                }

                slice += 1;
                let target = (m68k_start + m68k_span * slice / slices) as u64;
                if target > self.m68k.cycles() {
                    let mut bus = TumblebM68kBus { st: &mut self.st };
                    self.m68k.run(&mut bus, target);
                }

                if ym_per_line > 0.0 {
                    self.ym_frac += ym_per_line / sub_div;
                    let n = self.ym_frac as usize;
                    self.ym_frac -= n as f64;
                    for _ in 0..n {
                        let (l, r) = self.st.ym2151.step_sample();
                        if render_audio {
                            self.ym_buf.push(l);
                            self.ym_buf.push(r);
                        }
                    }
                }

                if z80_per_line > 0.0 {
                    self.z80_frac += z80_per_line / sub_div;
                    let z80_step = self.z80_frac as u64;
                    self.z80_frac -= z80_step as f64;
                    if z80_step > 0 {
                        let target = self.z80.cycles().saturating_add(z80_step);
                        let mut bus = TumblebZ80Bus { st: &mut self.st };
                        self.z80.run(&mut bus, target);
                    }
                }

                if oki_per_line > 0.0 {
                    self.oki_frac += oki_per_line / sub_div;
                    let n = self.oki_frac as usize;
                    self.oki_frac -= n as f64;
                    for _ in 0..n {
                        let s = self.st.oki.step_sample(&self.st.oki_window);
                        if render_audio {
                            self.oki_buf.push(s);
                        }
                    }
                }
            }
        }

        if render_video {
            self.render_video();
        }

        if render_audio {
            let out_frames = stereo_frames_per_video_frame(DEFAULT_SAMPLE_RATE, cfg.refresh_hz);
            self.mixer.begin_frame(out_frames);
            if !self.ym_buf.is_empty() {
                self.mixer.mix_resampled_sum(&self.ym_buf, route(0.10, YM2151));
            }
            if !self.oki_buf.is_empty() {
                let oki = match cfg.sound_kind {
                    SoundKind::SuprtrioZ80 => 0.50,
                    _ if cfg.uses_ym2151() => 1.0,
                    _ => 0.70,
                };
                self.mixer.mix_resampled_mono(&self.oki_buf, route(oki, MSM6295));
            }
            self.mixer.finish_frame(false);
        }

        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
        self.st.free_play = config.free_play;
        self.st.difficulty = config.difficulty;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TMBL", 1, |io, _| {
            self.m68k.state(io);
            self.z80.state(io);
            self.mcu.state(io);
            self.mixer.state(io);
            self.sprgen.state(io);

            self.st.mainram.state(io);
            self.st.extra_ram.state(io);
            self.st.extra_ram2.state(io);
            self.st.spriteram.state(io);
            self.st.pf1_data.state(io);
            self.st.pf2_data.state(io);
            self.st.control_0.state(io);
            self.st.tilebank.state(io);
            self.st.pal.ram_lo.state(io);

            self.st.sound_ram.state(io);
            self.st.soundlatch.state(io);
            self.st.z80_irq_pending.state(io);
            self.st.oki_bank.state(io);
            self.st.ym2151.state(io);
            self.st.oki.state(io);

            self.st.music_command.state(io);
            self.st.music_bank.state(io);
            self.st.music_is_playing.state(io);

            self.st.semicom_prot_offset.state(io);
            self.st.suprtrio_prot_latch.state(io);

            self.st.irq6_pending.state(io);
            self.st.in_vblank.state(io);
            self.st.m68k_pc.state(io);
            self.st.rng_state.state(io);

            self.m68k_frac.state(io);
            self.z80_frac.state(io);
            self.mcu_frac.state(io);
            self.ym_frac.state(io);
            self.oki_frac.state(io);
            self.frame_count.state(io);

            if io.loading() {
                self.st.refresh_palette();
                self.st.rebuild_oki_window();
            }
        });
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.st.mainram)
    }
}

/// Instantiates a boxed [`TumblebBoard`] driver for the loaded ROM set.
///
/// # Errors
/// Returns an error if the set is unknown or required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(TumblebBoard::new(rom_set, config)?))
}
