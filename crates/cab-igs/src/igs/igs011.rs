//! IGS011 Blitter-based 68000 arcade board family driver (`igs011`).
//!
//! Hardware documentation, memory maps, blitter behavior, protection state
//! machines, ROM decryption algorithms, and ROM manifests derive from audited
//! MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/igs/igs011.cpp`
//! - `src/mame/igs/igs011_video.h`
//! - `src/mame/igs/igs011_video.cpp`
//! - `src/mame/igs/igs012.h`
//! - `src/mame/igs/igs012.cpp`
//! - `src/mame/igs/igsmahjong.h`
//! - `src/mame/igs/igsmahjong.cpp`
//! - `src/devices/sound/ics2115.cpp`
//!
//! Supported board families (5 parents, 19 clones, 24 ROM sets):
//! - `drgnwrld` (+ 8 clones): 68000 @ 7.333 MHz, IGS011, IGS003, optional
//!   IGS012, OKIM6295, YM3812.
//! - `lhb` (+ 3 clones: `lhbv33c`, `dbc`, `ryukobou`): 68000, IGS011, 8255
//!   mahjong I/O, banked OKIM6295.
//! - `lhb2` (+ 4 clones: `lhb2cpgs`, `tygn`, `lhb3`, `nkishusp`): 68000,
//!   IGS011 (with 5th-bit `gfx_hi`), IGS003, banked OKIM6295, YM2413.
//! - `xymg` (+ 2 clones: `xymga`, `wlcc`): 68000, IGS011, IGS003 / 8255,
//!   banked OKIM6295.
//! - `vbowl` (+ 2 clones: `vbowlj`, `vbowlhk`): 68000, IGS011 (unpacked 4bpp +
//!   inverted `gfx_hi`), IGS003, IGS012, ICS2115 WaveFront, trackball/joystick.

use crate::igs::pgm_ics2115::PgmIcs2115;
use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::levels::{ICS2115, MSM6295, OPL, YM2413, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2413::Opll;

use crate::capcom::precps_8bit::common::YM2413_PATCHES;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "igs011";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "IGS011 Blitter Hardware";

// ============================================================================
// Clocks & Display Constants
// ============================================================================

/// Master crystal frequency (22 MHz).
const MASTER_XTAL_HZ: u64 = 22_000_000;
/// Main Motorola 68000 clock (`22 MHz / 3` = `7_333_333` Hz).
const CPU_CLOCK_HZ: u64 = MASTER_XTAL_HZ / 3;
/// Exact 68000 cycles per OKIM6295 native sample (`21 / 3 * 132 = 924`).
const OKI_CYCLES_PER_SAMPLE: u64 = 924;
/// YM3812 / YM2413 FM synthesizer clock (`3.579545 MHz`).
const FM_CLOCK_HZ: u64 = 3_579_545;
/// YM3812 clocks per native sample.
const OPL_CLOCKS_PER_SAMPLE: u64 = 72;
/// ICS2115 WaveFront master crystal clock (`33.8688 MHz`).
const ICS_CLOCK_HZ: u64 = 33_868_800;
/// Visible screen width in pixels.
const SCREEN_W: usize = 512;
/// Visible screen height in pixels.
const SCREEN_H: usize = 240;
/// Total scanlines per frame (matching MAME `set_size(512, 260)`).
const SCREEN_VTOTAL: u64 = 260;
/// Visible scanlines per frame before VBlank.
const SCREEN_VVIS: u64 = 240;
/// Standard native output stereo sample frames per 60 Hz video frame (`44_100 / 60`).
const AUDIO_FRAMES_PER_VIDEO_FRAME: usize = (DEFAULT_SAMPLE_RATE as usize) / 60;
/// Analog stick deadzone for digital directional fallback.
const STICK_DEADZONE: i16 = 10_000;

/// Common display specification for all IGS011 boards (512x240 @ 60 Hz, horizontal).
const SCREEN_IGS011: ScreenSpec = ScreenSpec {
    width: SCREEN_W as u32,
    height: SCREEN_H as u32,
    refresh_hz: 60.0,
    orientation: Orientation::Horizontal,
};

// ============================================================================
// Hardware Variant Profiles
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoardMap {
    Drgnwrld,
    DrgnwrldIgs012,
    Lhb,
    Xymg,
    Xymga,
    Wlcc,
    Lhb2,
    Lhb3,
    Nkishusp,
    Tygn,
    Vbowl,
    Vbowlhk,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SoundConfig {
    OkiOnly,
    OkiYm3812,
    OkiYm2413,
    Ics2115,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Prot2ReadKind {
    DrgnwrldV40k,
    DrgnwrldV21,
    DrgnwrldV20j,
    Lhb,
    Dbc,
    Ryukobou,
    Lhb2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InputKind {
    Drgnwrld,
    LhbMahjong,
    Lhb2Mahjong,
    NkishuspMahjong,
    XymgMahjong,
    WlccJoystick,
    TygnJoystick,
    Vbowl,
    Vbowlhk,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DecryptKind {
    DrgnwrldType1,
    DrgnwrldType2,
    DrgnwrldType3,
    DrgnwrldV40k,
    Lhb,
    Dbc,
    Ryukobou,
    Lhb2,
    Lhb3,
    Nkishusp,
    Tygn,
    Xymga,
    Wlcc,
    Vbowl,
    Vbowlhk,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GfxPrepKind {
    None,
    DrgnwrldDecrypt,
    Lhb2Decrypt,
    VbowlUnpackAndInvertHi,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PatchKind {
    None,
    Lhb2cpgs,
    Lhb3,
    Tygn,
    Nkishusp,
    VbowlBadDumpFix,
}

#[derive(Clone, Copy, Debug)]
struct GameProfile {
    map: BoardMap,
    sound: SoundConfig,
    prot2_read: Prot2ReadKind,
    input: InputKind,
    decrypt: DecryptKind,
    gfx_prep: GfxPrepKind,
    patch: PatchKind,
    timer_irq_level: u8,
    timer_ticks_per_frame: u8,
    irq_gated_by_lhb_enable: bool,
    has_igs012: bool,
    has_hopper: bool,
    has_trackball: bool,
    extra_ram_is_nvram: bool,
    default_dsw: [u8; 5],
}

fn profile_for_set(shortname: &str) -> Option<GameProfile> {
    match shortname {
        "drgnwrld" | "drgnwrldv30" | "drgnwrldv11h" | "drgnwrldv10c" => Some(GameProfile {
            map: BoardMap::Drgnwrld,
            sound: SoundConfig::OkiYm3812,
            prot2_read: Prot2ReadKind::DrgnwrldV20j,
            input: InputKind::Drgnwrld,
            decrypt: DecryptKind::DrgnwrldType1,
            gfx_prep: GfxPrepKind::DrgnwrldDecrypt,
            patch: PatchKind::None,
            timer_irq_level: 5,
            timer_ticks_per_frame: 4,
            irq_gated_by_lhb_enable: false,
            has_igs012: false,
            has_hopper: false,
            has_trackball: false,
            extra_ram_is_nvram: false,
            default_dsw: [0xFF, 0xFF, 0xFF, 0xFF, 0xFF],
        }),
        "drgnwrldv40k" | "drgnwrldv11ha" => Some(GameProfile {
            map: BoardMap::DrgnwrldIgs012,
            sound: SoundConfig::OkiYm3812,
            prot2_read: Prot2ReadKind::DrgnwrldV40k,
            input: InputKind::Drgnwrld,
            decrypt: DecryptKind::DrgnwrldV40k,
            gfx_prep: GfxPrepKind::DrgnwrldDecrypt,
            patch: PatchKind::None,
            timer_irq_level: 5,
            timer_ticks_per_frame: 4,
            irq_gated_by_lhb_enable: false,
            has_igs012: true,
            has_hopper: false,
            has_trackball: false,
            extra_ram_is_nvram: false,
            default_dsw: [0xFF, 0xFF, 0xFF, 0xFF, 0xFF],
        }),
        "drgnwrldv21" => Some(GameProfile {
            map: BoardMap::DrgnwrldIgs012,
            sound: SoundConfig::OkiYm3812,
            prot2_read: Prot2ReadKind::DrgnwrldV21,
            input: InputKind::Drgnwrld,
            decrypt: DecryptKind::DrgnwrldType2,
            gfx_prep: GfxPrepKind::DrgnwrldDecrypt,
            patch: PatchKind::None,
            timer_irq_level: 5,
            timer_ticks_per_frame: 4,
            irq_gated_by_lhb_enable: false,
            has_igs012: true,
            has_hopper: false,
            has_trackball: false,
            extra_ram_is_nvram: false,
            default_dsw: [0xFF, 0xFF, 0xFF, 0xFF, 0xFF],
        }),
        "drgnwrldv21j" | "drgnwrldv20j" => Some(GameProfile {
            map: BoardMap::DrgnwrldIgs012,
            sound: SoundConfig::OkiYm3812,
            prot2_read: Prot2ReadKind::DrgnwrldV20j,
            input: InputKind::Drgnwrld,
            decrypt: DecryptKind::DrgnwrldType3,
            gfx_prep: GfxPrepKind::DrgnwrldDecrypt,
            patch: PatchKind::None,
            timer_irq_level: 5,
            timer_ticks_per_frame: 4,
            irq_gated_by_lhb_enable: false,
            has_igs012: true,
            has_hopper: false,
            has_trackball: false,
            extra_ram_is_nvram: false,
            default_dsw: [0xFF, 0xFF, 0xFF, 0xFF, 0xFF],
        }),
        "lhb" | "lhbv33c" => Some(GameProfile {
            map: BoardMap::Lhb,
            sound: SoundConfig::OkiOnly,
            prot2_read: Prot2ReadKind::Lhb,
            input: InputKind::LhbMahjong,
            decrypt: DecryptKind::Lhb,
            gfx_prep: GfxPrepKind::None,
            patch: PatchKind::None,
            timer_irq_level: 5,
            timer_ticks_per_frame: 2,
            irq_gated_by_lhb_enable: true,
            has_igs012: false,
            has_hopper: true,
            has_trackball: false,
            extra_ram_is_nvram: false,
            default_dsw: [0xB2, 0xFF, 0xFF, 0xF0, 0xFF],
        }),
        "dbc" => Some(GameProfile {
            map: BoardMap::Lhb,
            sound: SoundConfig::OkiOnly,
            prot2_read: Prot2ReadKind::Dbc,
            input: InputKind::LhbMahjong,
            decrypt: DecryptKind::Dbc,
            gfx_prep: GfxPrepKind::None,
            patch: PatchKind::None,
            timer_irq_level: 5,
            timer_ticks_per_frame: 2,
            irq_gated_by_lhb_enable: true,
            has_igs012: false,
            has_hopper: true,
            has_trackball: false,
            extra_ram_is_nvram: false,
            default_dsw: [0xB2, 0xFF, 0xFF, 0xF0, 0xFF],
        }),
        "ryukobou" => Some(GameProfile {
            map: BoardMap::Lhb,
            sound: SoundConfig::OkiOnly,
            prot2_read: Prot2ReadKind::Ryukobou,
            input: InputKind::LhbMahjong,
            decrypt: DecryptKind::Ryukobou,
            gfx_prep: GfxPrepKind::None,
            patch: PatchKind::None,
            timer_irq_level: 5,
            timer_ticks_per_frame: 2,
            irq_gated_by_lhb_enable: true,
            has_igs012: false,
            has_hopper: true,
            has_trackball: false,
            extra_ram_is_nvram: false,
            default_dsw: [0xB2, 0xFF, 0xFF, 0xF0, 0xFF],
        }),
        "lhb2" => Some(GameProfile {
            map: BoardMap::Lhb2,
            sound: SoundConfig::OkiYm2413,
            prot2_read: Prot2ReadKind::Lhb2,
            input: InputKind::Lhb2Mahjong,
            decrypt: DecryptKind::Lhb2,
            gfx_prep: GfxPrepKind::Lhb2Decrypt,
            patch: PatchKind::None,
            timer_irq_level: 5,
            timer_ticks_per_frame: 4,
            irq_gated_by_lhb_enable: false,
            has_igs012: false,
            has_hopper: true,
            has_trackball: false,
            extra_ram_is_nvram: false,
            default_dsw: [0xE4, 0xFF, 0xFF, 0xFF, 0xFF],
        }),
        "lhb2cpgs" => Some(GameProfile {
            map: BoardMap::Lhb3,
            sound: SoundConfig::OkiYm2413,
            prot2_read: Prot2ReadKind::Lhb2,
            input: InputKind::Lhb2Mahjong,
            decrypt: DecryptKind::Lhb3,
            gfx_prep: GfxPrepKind::Lhb2Decrypt,
            patch: PatchKind::Lhb2cpgs,
            timer_irq_level: 5,
            timer_ticks_per_frame: 4,
            irq_gated_by_lhb_enable: false,
            has_igs012: false,
            has_hopper: true,
            has_trackball: false,
            extra_ram_is_nvram: false,
            default_dsw: [0xE4, 0xFF, 0xFF, 0xFF, 0xFF],
        }),
        "lhb3" => Some(GameProfile {
            map: BoardMap::Lhb3,
            sound: SoundConfig::OkiYm2413,
            prot2_read: Prot2ReadKind::Lhb2,
            input: InputKind::Lhb2Mahjong,
            decrypt: DecryptKind::Lhb3,
            gfx_prep: GfxPrepKind::Lhb2Decrypt,
            patch: PatchKind::Lhb3,
            timer_irq_level: 3,
            timer_ticks_per_frame: 4,
            irq_gated_by_lhb_enable: false,
            has_igs012: false,
            has_hopper: true,
            has_trackball: false,
            extra_ram_is_nvram: false,
            default_dsw: [0xE4, 0xFF, 0xFF, 0xFF, 0xFF],
        }),
        "nkishusp" => Some(GameProfile {
            map: BoardMap::Nkishusp,
            sound: SoundConfig::OkiYm2413,
            prot2_read: Prot2ReadKind::Lhb2,
            input: InputKind::NkishuspMahjong,
            decrypt: DecryptKind::Nkishusp,
            gfx_prep: GfxPrepKind::Lhb2Decrypt,
            patch: PatchKind::Nkishusp,
            timer_irq_level: 3,
            timer_ticks_per_frame: 4,
            irq_gated_by_lhb_enable: false,
            has_igs012: false,
            has_hopper: true,
            has_trackball: false,
            extra_ram_is_nvram: false,
            default_dsw: [0xE2, 0xFF, 0xFF, 0xFF, 0xFF],
        }),
        "tygn" => Some(GameProfile {
            map: BoardMap::Tygn,
            sound: SoundConfig::OkiYm2413,
            prot2_read: Prot2ReadKind::Lhb2,
            input: InputKind::TygnJoystick,
            decrypt: DecryptKind::Tygn,
            gfx_prep: GfxPrepKind::Lhb2Decrypt,
            patch: PatchKind::Tygn,
            timer_irq_level: 3,
            timer_ticks_per_frame: 4,
            irq_gated_by_lhb_enable: false,
            has_igs012: false,
            has_hopper: true,
            has_trackball: false,
            extra_ram_is_nvram: false,
            default_dsw: [0xFA, 0xFF, 0xFF, 0xFF, 0xFF],
        }),
        "xymg" => Some(GameProfile {
            map: BoardMap::Xymg,
            sound: SoundConfig::OkiOnly,
            prot2_read: Prot2ReadKind::Lhb,
            input: InputKind::XymgMahjong,
            decrypt: DecryptKind::Lhb,
            gfx_prep: GfxPrepKind::None,
            patch: PatchKind::None,
            timer_irq_level: 3,
            timer_ticks_per_frame: 1,
            irq_gated_by_lhb_enable: false,
            has_igs012: false,
            has_hopper: true,
            has_trackball: false,
            extra_ram_is_nvram: true,
            default_dsw: [0xFF, 0xFF, 0xFF, 0xFF, 0xFF],
        }),
        "xymga" => Some(GameProfile {
            map: BoardMap::Xymga,
            sound: SoundConfig::OkiOnly,
            prot2_read: Prot2ReadKind::Lhb,
            input: InputKind::XymgMahjong,
            decrypt: DecryptKind::Xymga,
            gfx_prep: GfxPrepKind::None,
            patch: PatchKind::None,
            timer_irq_level: 3,
            timer_ticks_per_frame: 1,
            irq_gated_by_lhb_enable: false,
            has_igs012: false,
            has_hopper: true,
            has_trackball: false,
            extra_ram_is_nvram: true,
            default_dsw: [0xFF, 0xFF, 0xFF, 0xFF, 0xFF],
        }),
        "wlcc" => Some(GameProfile {
            map: BoardMap::Wlcc,
            sound: SoundConfig::OkiOnly,
            prot2_read: Prot2ReadKind::Lhb,
            input: InputKind::WlccJoystick,
            decrypt: DecryptKind::Wlcc,
            gfx_prep: GfxPrepKind::None,
            patch: PatchKind::None,
            timer_irq_level: 3,
            timer_ticks_per_frame: 1,
            irq_gated_by_lhb_enable: false,
            has_igs012: false,
            has_hopper: true,
            has_trackball: false,
            extra_ram_is_nvram: false,
            default_dsw: [0xFF, 0xFF, 0xFF, 0xFF, 0xFF],
        }),
        "vbowl" => Some(GameProfile {
            map: BoardMap::Vbowl,
            sound: SoundConfig::Ics2115,
            prot2_read: Prot2ReadKind::DrgnwrldV20j,
            input: InputKind::Vbowl,
            decrypt: DecryptKind::Vbowl,
            gfx_prep: GfxPrepKind::VbowlUnpackAndInvertHi,
            patch: PatchKind::VbowlBadDumpFix,
            timer_irq_level: 3,
            timer_ticks_per_frame: 4,
            irq_gated_by_lhb_enable: false,
            has_igs012: true,
            has_hopper: false,
            has_trackball: true,
            extra_ram_is_nvram: false,
            default_dsw: [0xFF, 0xFE, 0xFF, 0xFF, 0xFF],
        }),
        "vbowlj" => Some(GameProfile {
            map: BoardMap::Vbowl,
            sound: SoundConfig::Ics2115,
            prot2_read: Prot2ReadKind::DrgnwrldV20j,
            input: InputKind::Vbowl,
            decrypt: DecryptKind::Vbowl,
            gfx_prep: GfxPrepKind::VbowlUnpackAndInvertHi,
            patch: PatchKind::None,
            timer_irq_level: 3,
            timer_ticks_per_frame: 4,
            irq_gated_by_lhb_enable: false,
            has_igs012: true,
            has_hopper: false,
            has_trackball: true,
            extra_ram_is_nvram: false,
            default_dsw: [0xFF, 0xFE, 0xFF, 0xFF, 0xFF],
        }),
        "vbowlhk" => Some(GameProfile {
            map: BoardMap::Vbowlhk,
            sound: SoundConfig::Ics2115,
            prot2_read: Prot2ReadKind::DrgnwrldV20j,
            input: InputKind::Vbowlhk,
            decrypt: DecryptKind::Vbowlhk,
            gfx_prep: GfxPrepKind::VbowlUnpackAndInvertHi,
            patch: PatchKind::None,
            timer_irq_level: 3,
            timer_ticks_per_frame: 4,
            irq_gated_by_lhb_enable: false,
            has_igs012: true,
            has_hopper: false,
            has_trackball: false,
            extra_ram_is_nvram: false,
            default_dsw: [0xFF, 0xFE, 0xFF, 0xFF, 0xFF],
        }),
        _ => None,
    }
}

// ============================================================================
// Bit Helpers, ROM Decryption, GFX Unpacking, and Patches
// ============================================================================

#[inline(always)]
fn bit(val: u8, n: u32) -> u8 {
    (val >> n) & 1
}

#[inline(always)]
fn bit16(val: u16, n: u32) -> u16 {
    (val >> n) & 1
}

#[inline(always)]
fn bitswap24(val: usize, bits: [u8; 24]) -> usize {
    let mut out = 0usize;
    for &b in &bits {
        out = (out << 1) | ((val >> b) & 1);
    }
    out
}

#[inline(always)]
fn read_be_u16(buf: &[u8], word_idx: usize) -> u16 {
    let off = word_idx * 2;
    u16::from_be_bytes([buf[off], buf[off + 1]])
}

#[inline(always)]
fn write_be_u16(buf: &mut [u8], word_idx: usize, val: u16) {
    let off = word_idx * 2;
    let [hi, lo] = val.to_be_bytes();
    buf[off] = hi;
    buf[off + 1] = lo;
}

/// Converts a 15-bit `xBGR_555` color word (`0BBBBBGGGGGRRRRR`) to RGBA8888.
#[inline(always)]
fn xbgr555_to_rgba(raw: u16) -> [u8; 4] {
    let r5 = (raw & 0x1F) as u8;
    let g5 = ((raw >> 5) & 0x1F) as u8;
    let b5 = ((raw >> 10) & 0x1F) as u8;
    [(r5 << 3) | (r5 >> 2), (g5 << 3) | (g5 >> 2), (b5 << 3) | (b5 >> 2), 0xFF]
}

fn decrypt_main_rom(rom: &mut [u8], kind: DecryptKind) {
    let words = (rom.len() / 2).min(0x4_0000);
    match kind {
        DecryptKind::Wlcc => {
            for i in 0..words {
                let mut x = read_be_u16(rom, i);
                if (i & 0x2000) == 0 || (i & 0x0004) == 0 || (i & 0x0090) == 0 {
                    x ^= 0x0004;
                }
                if (i & 0x0100) == 0x0100 || (i & 0x0040) == 0x0040 || (i & 0x0012) == 0x0012 {
                    x ^= 0x0020;
                }
                if (i & 0x2400) == 0
                    || (i & 0x4100) == 0x4100
                    || ((i & 0x2000) == 0x2000 && (i & 0x0C00) != 0)
                {
                    x ^= 0x0200;
                }
                if (x & 0x0024) == 0x0004 || (x & 0x0024) == 0x0020 {
                    x ^= 0x0024;
                }
                write_be_u16(rom, i, x);
            }
        }
        DecryptKind::Lhb => {
            for i in 0..words {
                let mut x = read_be_u16(rom, i);
                if (i & 0x1100) != 0x0100 {
                    x ^= 0x0200;
                }
                if (i & 0x0150) != 0 && (i & 0x0152) != 0x0010 {
                    x ^= 0x0004;
                }
                if (i & 0x2084) != 0x2084 && (i & 0x2094) != 0x2014 {
                    x ^= 0x0020;
                }
                write_be_u16(rom, i, x);
            }
        }
        DecryptKind::DrgnwrldType3 => {
            for i in 0..words {
                let mut x = read_be_u16(rom, i);
                if (i & 0x2000) == 0 || (i & 0x0004) == 0 || (i & 0x0090) == 0 {
                    x ^= 0x0004;
                }
                if (i & 0x0100) == 0x0100 || (i & 0x0040) == 0x0040 || (i & 0x0012) == 0x0012 {
                    x ^= 0x0020;
                }
                if (((i & 0x1000) == 0x1000) ^ ((i & 0x0100) == 0x0100))
                    || (i & 0x0880) == 0x0800
                    || (i & 0x0240) == 0x0240
                {
                    x ^= 0x0200;
                }
                if (x & 0x0024) == 0x0004 || (x & 0x0024) == 0x0020 {
                    x ^= 0x0024;
                }
                write_be_u16(rom, i, x);
            }
        }
        DecryptKind::DrgnwrldType2 => {
            for i in 0..words {
                let mut x = read_be_u16(rom, i);
                if (i & 0x0090) == 0 || (i & 0x2004) != 0x2004 {
                    x ^= 0x0004;
                }
                if (((i & 0x0050) == 0) || ((i & 0x0142) != 0)) && ((i & 0x0150) != 0) {
                    x ^= 0x0020;
                }
                if (i & 0x4280) == 0x4000 || (i & 0x4080) == 0 {
                    x ^= 0x0200;
                }
                if (i & 0x11A0) != 0x1000 {
                    x ^= 0x0200;
                }
                if (i & 0x0180) == 0x0100 {
                    x ^= 0x0200;
                }
                if (x & 0x0024) == 0x0020 || (x & 0x0024) == 0x0004 {
                    x ^= 0x0024;
                }
                write_be_u16(rom, i, x);
            }
        }
        DecryptKind::DrgnwrldType1 => {
            for i in 0..words {
                let mut x = read_be_u16(rom, i);
                if (i & 0x2000) == 0 || (i & 0x0004) == 0 || (i & 0x0090) == 0 {
                    x ^= 0x0004;
                }
                if (i & 0x0100) == 0x0100 || (i & 0x0040) == 0x0040 || (i & 0x0012) == 0x0012 {
                    x ^= 0x0020;
                }
                if (x & 0x0024) == 0x0004 || (x & 0x0024) == 0x0020 {
                    x ^= 0x0024;
                }
                write_be_u16(rom, i, x);
            }
        }
        DecryptKind::DrgnwrldV40k => {
            decrypt_main_rom(rom, DecryptKind::DrgnwrldType1);
            for i in 0..words {
                let mut x = read_be_u16(rom, i);
                if (i & 0x0800) != 0x0800 {
                    x ^= 0x0200;
                }
                if ((i & 0x3A00) == 0x0A00) ^ ((i & 0x3A00) == 0x2A00) {
                    x ^= 0x0200;
                }
                if ((i & 0x3AE0) == 0x0860) ^ ((i & 0x3AE0) == 0x2860) {
                    x ^= 0x0200;
                }
                if ((i & 0x1C00) == 0x1800) ^ ((i & 0x1E00) == 0x1E00) {
                    x ^= 0x0200;
                }
                if (i & 0x1EE0) == 0x1C60 {
                    x ^= 0x0200;
                }
                write_be_u16(rom, i, x);
            }
        }
        DecryptKind::Lhb2 => {
            const BITS: [u8; 24] = [
                23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 8, 11, 10, 9, 2, 7, 6, 5, 4, 3, 12, 1,
                0,
            ];
            let mut out = vec![0u8; words * 2];
            for i in 0..words {
                let mut x = read_be_u16(rom, i);
                if (i & 0x0054) != 0 && (i & 0x0056) != 0x0010 {
                    x ^= 0x0004;
                }
                if (i & 0x0204) == 0 {
                    x ^= 0x0008;
                }
                if (i & 0x3080) != 0x3080 && (i & 0x3090) != 0x3010 {
                    x ^= 0x0020;
                }
                let j = bitswap24(i, BITS);
                if j < words {
                    write_be_u16(&mut out, j, x);
                }
            }
            rom[..words * 2].copy_from_slice(&out);
        }
        DecryptKind::Lhb3 => {
            const BITS: [u8; 24] = [
                23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 8, 11, 10, 9, 2, 7, 6, 5, 4, 3, 12, 1,
                0,
            ];
            let mut out = vec![0u8; words * 2];
            for i in 0..words {
                let mut x = read_be_u16(rom, i);
                let j = bitswap24(i, BITS);
                if (j & 0x0100) != 0
                    || (j & 0x0040) != 0
                    || ((j & 0x0010) != 0 && (j & 0x0002) != 0)
                {
                    x ^= 0x0004;
                }
                if (j & 0x5000) == 0x1000 {
                    x ^= 0x0008;
                }
                if (j & 0x0004) == 0
                    || (j & 0x2000) == 0
                    || ((j & 0x0080) == 0 && (j & 0x0010) == 0)
                {
                    x ^= 0x0020;
                }
                if j < words {
                    write_be_u16(&mut out, j, x);
                }
            }
            rom[..words * 2].copy_from_slice(&out);
        }
        DecryptKind::Nkishusp => {
            const BITS: [u8; 24] = [
                23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 8, 11, 10, 9, 2, 7, 6, 5, 4, 3, 12, 1,
                0,
            ];
            let mut out = vec![0u8; words * 2];
            for i in 0..words {
                let mut x = read_be_u16(rom, i);
                let j = bitswap24(i, BITS);
                if (j & 0x0004) == 0
                    || (j & 0x2000) == 0
                    || ((j & 0x0080) == 0 && (j & 0x0010) == 0)
                {
                    x ^= 0x0020;
                }
                if (j & 0x0100) != 0
                    || (j & 0x0040) != 0
                    || ((j & 0x0010) != 0 && (j & 0x0002) != 0)
                {
                    x ^= 0x0004;
                }
                if (j & 0x4000) == 0 && (j & 0x1000) != 0 && (j & 0x0200) != 0 {
                    x ^= 0x0008;
                }
                if j < words {
                    write_be_u16(&mut out, j, x);
                }
            }
            rom[..words * 2].copy_from_slice(&out);
        }
        DecryptKind::Tygn => {
            const BITS: [u8; 24] = [
                23, 22, 21, 20, 19, 18, 17, 0, 2, 9, 5, 12, 14, 11, 8, 6, 3, 4, 16, 15, 13, 10, 7,
                1,
            ];
            let mut out = vec![0u8; words * 2];
            for i in 0..words {
                let mut x = read_be_u16(rom, i);
                let j = bitswap24(i, BITS);
                if (j & (0x0280 / 2)) != 0 || (j & (0x0024 / 2)) == (0x0024 / 2) {
                    x ^= 0x0004;
                }
                if (j & (0x4000 / 2)) != 0 {
                    if (((j & (0x0100 / 2)) == 0) ^ ((j & (0x0128 / 2)) == (0x0028 / 2)))
                        || (j & (0x0108 / 2)) == (0x0100 / 2)
                    {
                        x ^= 0x0020;
                    }
                } else {
                    x ^= 0x0020;
                }
                if (j & (0x8000 / 2)) == 0 && (j & (0x2000 / 2)) != 0 {
                    x ^= 0x0008;
                }
                if j < words {
                    write_be_u16(&mut out, j, x);
                }
            }
            rom[..words * 2].copy_from_slice(&out);
        }
        DecryptKind::Vbowl => {
            for i in 0..words {
                let mut x = read_be_u16(rom, i);
                if (i & 0x4100) == 0x0100 {
                    x ^= 0x0200;
                }
                if (i & 0x4000) == 0x4000 && (i & 0x0300) != 0x0100 {
                    x ^= 0x0200;
                }
                if (i & 0x5700) == 0x5100 {
                    x ^= 0x0200;
                }
                if (i & 0x5500) == 0x1000 {
                    x ^= 0x0200;
                }
                if (i & 0x0140) != 0 || (i & 0x0012) == 0x0012 {
                    x ^= 0x0004;
                }
                if (i & 0x2004) != 0x2004 || (i & 0x0090) == 0 {
                    x ^= 0x0020;
                }
                write_be_u16(rom, i, x);
            }
        }
        DecryptKind::Vbowlhk => {
            decrypt_main_rom(rom, DecryptKind::Vbowl);
            for i in 0..words {
                let mut x = read_be_u16(rom, i);
                if (i & 0xD700) == 0x0100 {
                    x ^= 0x0200;
                }
                if (i & 0xC700) == 0x0500 {
                    x ^= 0x0200;
                }
                if (i & 0xD500) == 0x4000 {
                    x ^= 0x0200;
                }
                if (i & 0xC500) == 0x4400 {
                    x ^= 0x0200;
                }
                if (i & 0xD100) == 0x8000 {
                    x ^= 0x0200;
                }
                if (i & 0xD700) == 0x9500 {
                    x ^= 0x0200;
                }
                if (i & 0xD300) == 0xC100 {
                    x ^= 0x0200;
                }
                if (i & 0xD500) == 0xD400 {
                    x ^= 0x0200;
                }
                write_be_u16(rom, i, x);
            }
        }
        DecryptKind::Dbc => {
            for i in 0..words {
                let mut x = read_be_u16(rom, i);
                if (i & (0x1000 / 2)) != 0 && (i & (0x0400 / 2)) == 0 {
                    x ^= 0x0200;
                }
                if (i & (0x4000 / 2)) != 0 {
                    if (i & (0x0100 / 2)) != 0 {
                        if (i & (0x0008 / 2)) == 0 {
                            x ^= 0x0020;
                        }
                    } else if (!i & (0x0028 / 2)) != 0 {
                        x ^= 0x0020;
                    }
                } else {
                    x ^= 0x0020;
                }
                if (i & (0x0200 / 2)) != 0
                    || (i & (0x0080 / 2)) == (0x0080 / 2)
                    || (i & (0x0024 / 2)) == (0x0024 / 2)
                {
                    x ^= 0x0004;
                }
                write_be_u16(rom, i, x);
            }
        }
        DecryptKind::Ryukobou => {
            for i in 0..words {
                let mut x = read_be_u16(rom, i);
                if (i & 0x0100) != 0 && (i & 0x0400) != 0 {
                    x ^= 0x0200;
                }
                if (i & 0x0004) == 0
                    || (i & 0x2000) == 0
                    || ((i & 0x0080) == 0 && (i & 0x0010) == 0)
                {
                    x ^= 0x0020;
                }
                if (i & 0x0100) != 0
                    || (i & 0x0040) != 0
                    || ((i & 0x0010) != 0 && (i & 0x0002) != 0)
                {
                    x ^= 0x0004;
                }
                write_be_u16(rom, i, x);
            }
        }
        DecryptKind::Xymga => {
            for i in 0..words {
                let mut x = read_be_u16(rom, i);
                if (i & 0x2300) == 0x2100
                    || ((i & 0x2000) == 0 && (i & 0x0300) != 0x0200 && (i & 0x0300) != 0x0100)
                {
                    x ^= 0x0200;
                }
                if (i & 0x0004) == 0
                    || (i & 0x2000) == 0
                    || ((i & 0x0080) == 0 && (i & 0x0010) == 0)
                {
                    x ^= 0x0020;
                }
                if (i & 0x0100) != 0
                    || (i & 0x0040) != 0
                    || ((i & 0x0010) != 0 && (i & 0x0002) != 0)
                {
                    x ^= 0x0004;
                }
                write_be_u16(rom, i, x);
            }
        }
    }
}

fn apply_rom_patches(rom: &mut [u8], kind: PatchKind) {
    let patches: &[(usize, u16)] = match kind {
        PatchKind::None => &[],
        PatchKind::VbowlBadDumpFix => &[(0x080E0, 0xE549)],
        PatchKind::Lhb2cpgs => &[
            (0x2807A, 0x6036),
            (0x2CD98, 0x6036),
            (0x31444, 0x6036),
            (0x32B7E, 0x6036),
            (0x34E88, 0x6036),
            (0x3F144, 0x6036),
        ],
        PatchKind::Lhb3 => &[
            (0x034A6, 0x6042),
            (0x1A236, 0x6034),
            (0x2534A, 0x6036),
            (0x283C8, 0x6038),
            (0x2A8D6, 0x6036),
            (0x2F076, 0x6036),
            (0x3093E, 0x6036),
            (0x3321E, 0x6036),
            (0x33B68, 0x6038),
            (0x3E608, 0x6034),
            (0x3FB66, 0x6036),
            (0x42BEE, 0x6034),
            (0x45724, 0x6034),
            (0x465E0, 0x6036),
            (0x48E26, 0x6000),
            (0x49496, 0x6036),
            (0x4B85A, 0x6038),
        ],
        PatchKind::Tygn => &[
            (0x036D8, 0x6042),
            (0x1C6A0, 0x6034),
            (0x2412A, 0x6036),
            (0x26DE6, 0x6038),
            (0x292CC, 0x6036),
            (0x2DA36, 0x6036),
            (0x2F2DC, 0x6036),
            (0x31BAE, 0x6036),
            (0x3D2A6, 0x6034),
            (0x3E824, 0x6036),
            (0x418AE, 0x6034),
            (0x443AC, 0x6034),
            (0x45272, 0x6036),
            (0x479B0, 0x6000),
            (0x48020, 0x6036),
            (0x4A3E4, 0x6038),
        ],
        PatchKind::Nkishusp => &[
            (0x03624, 0x6042),
            (0x1A9D2, 0x6034),
            (0x26306, 0x6036),
            (0x29190, 0x6038),
            (0x2B82A, 0x6036),
            (0x2FF20, 0x6036),
            (0x3151C, 0x6036),
            (0x33DFC, 0x6036),
            (0x3460E, 0x6038),
            (0x3F09E, 0x6034),
            (0x406A8, 0x6036),
            (0x4376A, 0x6034),
            (0x462D6, 0x6034),
            (0x471EC, 0x6036),
            (0x49C46, 0x6000),
            (0x4A2B6, 0x6036),
            (0x4C67A, 0x6038),
        ],
    };
    for &(byte_off, val) in patches {
        if byte_off + 1 < rom.len() {
            write_be_u16(rom, byte_off / 2, val);
        }
    }
}

fn prepare_gfx_roms(gfx: &mut [u8], gfx_hi: &mut [u8], kind: GfxPrepKind) {
    match kind {
        GfxPrepKind::None => {}
        GfxPrepKind::DrgnwrldDecrypt => {
            const BITS: [u8; 24] = [
                23, 22, 21, 20, 19, 18, 17, 16, 15, 12, 13, 14, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1,
                0,
            ];
            let len = gfx.len().min(0x40_0000);
            let mut out = vec![0u8; len];
            for (i, slot) in out.iter_mut().enumerate() {
                let src_idx = bitswap24(i, BITS);
                *slot = if src_idx < len { gfx[src_idx] } else { 0 };
            }
            gfx[..len].copy_from_slice(&out);
        }
        GfxPrepKind::Lhb2Decrypt => {
            const BITS: [u8; 24] = [
                23, 22, 21, 20, 19, 17, 16, 15, 13, 12, 10, 9, 8, 7, 6, 5, 4, 2, 1, 3, 11, 14, 18,
                0,
            ];
            let len = gfx.len().min(0x20_0000);
            let mut out = vec![0u8; len];
            for (i, slot) in out.iter_mut().enumerate() {
                let src_idx = bitswap24(i, BITS);
                *slot = if src_idx < len { gfx[src_idx] } else { 0 };
            }
            gfx[..len].copy_from_slice(&out);
        }
        GfxPrepKind::VbowlUnpackAndInvertHi => {
            if gfx.len() >= 0x80_0000 {
                for i in (0..0x40_0000).rev() {
                    let b = gfx[i];
                    gfx[i * 2 + 1] = (b & 0xF0) >> 4;
                    gfx[i * 2] = b & 0x0F;
                }
            }
            for b in gfx_hi.iter_mut() {
                *b = !*b;
            }
        }
    }
}

// ============================================================================
// IGS011 Blitter + Video + Dynamic Protection Chip
// ============================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct BlitterRegs {
    x: u16,
    y: u16,
    w: u16,
    h: u16,
    gfx_lo: u16,
    gfx_hi: u16,
    depth: u16,
    pen: u16,
    flags: u16,
}

#[derive(Clone, Debug)]
struct Igs011Chip {
    blitter: BlitterRegs,
    priority: u16,
    blitter_pen_hi: u8,
    prot: u8,
    prot_swap: u8,
    prot_addr: u32,
    prev_prot_addr: i32,
    layer_ram: [Vec<u8>; 4],
    priority_ram: Vec<u16>,
    gfx: Vec<u8>,
    gfx_hi: Vec<u8>,
}

impl Igs011Chip {
    fn new(gfx: Vec<u8>, gfx_hi: Vec<u8>) -> Self {
        Self {
            blitter: BlitterRegs::default(),
            priority: 0,
            blitter_pen_hi: 0,
            prot: 0,
            prot_swap: 0,
            prot_addr: 0,
            prev_prot_addr: -1,
            layer_ram: std::array::from_fn(|_| vec![0u8; 512 * 256]),
            priority_ram: vec![0u16; 0x800],
            gfx,
            gfx_hi,
        }
    }

    fn reset(&mut self) {
        self.blitter = BlitterRegs::default();
        self.priority = 0;
        self.blitter_pen_hi = 0;
        self.prot = 0;
        self.prot_swap = 0;
        self.prot_addr = 0;
        self.prev_prot_addr = -1;
        for buf in &mut self.layer_ram {
            buf.fill(0);
        }
        self.priority_ram.fill(0);
    }

    #[inline]
    fn prot_active(&self) -> bool {
        self.prev_prot_addr != -1
    }

    fn prot_addr_w(&mut self, data: u16) {
        self.prot = 0;
        self.prot_swap = 0;
        let d = i32::from(data);
        if self.prev_prot_addr != d {
            self.prot_addr = (u32::from(data) << 4) ^ 0x8340;
            self.prev_prot_addr = d;
        }
    }

    fn prot_w(&mut self, byte_offset: u32, data: u8) {
        match byte_offset & 6 {
            0 => {
                if data == 0x33 {
                    self.prot = self.prot_swap;
                }
            }
            2 => {
                if data == 0xFF {
                    self.prot = self.prot.wrapping_add(1);
                }
            }
            4 => {
                if data == 0xAA {
                    self.prot = self.prot.wrapping_sub(1);
                }
            }
            6 if data == 0x55 => {
                let x = self.prot;
                self.prot_swap = (bit(x, 1) << 3)
                    | ((bit(x, 2) | bit(x, 3)) << 2)
                    | (bit(x, 2) << 1)
                    | (bit(x, 0) & bit(x, 3));
            }
            _ => {}
        }
    }

    fn prot_r(&self) -> u16 {
        let x = self.prot;
        let b5 = (bit(x, 1) & bit(x, 2)) ^ 1;
        let b2 = bit(x, 0) ^ bit(x, 3);
        u16::from((b5 << 5) | (b2 << 2))
    }

    #[inline]
    fn layers_r(&self, offset: u32) -> u8 {
        let layer = ((((offset >> 18) & 1) << 1) | (offset & 1)) as usize;
        let byteoffset = ((offset >> 1) & 0x1_FFFF) as usize;
        self.layer_ram[layer][byteoffset]
    }

    #[inline]
    fn layers_w(&mut self, offset: u32, data: u8) {
        let layer = ((((offset >> 18) & 1) << 1) | (offset & 1)) as usize;
        let byteoffset = ((offset >> 1) & 0x1_FFFF) as usize;
        self.layer_ram[layer][byteoffset] = data;
    }

    fn write_blitter_reg(&mut self, reg_offset: u32, data: u16, mask: u16) {
        let combine = |cur: &mut u16| {
            *cur = (*cur & !mask) | (data & mask);
        };
        match reg_offset & 0x7800 {
            0x0000 => combine(&mut self.blitter.x),
            0x0800 => combine(&mut self.blitter.y),
            0x1000 => combine(&mut self.blitter.w),
            0x1800 => combine(&mut self.blitter.h),
            0x2000 => combine(&mut self.blitter.gfx_lo),
            0x2800 => combine(&mut self.blitter.gfx_hi),
            0x3000 => {
                combine(&mut self.blitter.flags);
                self.execute_blit();
            }
            0x3800 => combine(&mut self.blitter.pen),
            0x4000 => combine(&mut self.blitter.depth),
            _ => {}
        }
    }

    fn execute_blit(&mut self) {
        let flags = self.blitter.flags;
        if (flags & (1 << 10)) == 0 {
            return;
        }
        let layer = u32::from(flags & 0x0007);
        let opaque = (flags & (1 << 3)) == 0;
        let clear = (flags & (1 << 4)) != 0;
        let flipx = (flags & (1 << 5)) != 0;
        let flipy = (flags & (1 << 6)) != 0;

        let pen_hi = (self.blitter_pen_hi & 0x07) << 5;
        let hibpp_layers = 4u32.wrapping_sub(u32::from(self.blitter.depth & 0x07));
        let dst4 = layer >= hibpp_layers;
        let src4 = dst4 || (self.blitter.gfx_hi & 0x80) != 0;
        let shift = if dst4 { ((layer - hibpp_layers) & 0x01) << 2 } else { 0 };
        let mask = if dst4 { 0xF0u8 >> shift } else { 0x00u8 };
        let buffer = if dst4 { hibpp_layers + ((layer - hibpp_layers) >> 1) } else { layer };

        if buffer as usize >= 4 {
            return;
        }

        let mut z_base =
            (u32::from(self.blitter.gfx_hi & 0x7F) << 16) | u32::from(self.blitter.gfx_lo);
        let clear_pen = if src4 { (self.blitter.pen as u8) | 0xF0 } else { self.blitter.pen as u8 };

        let has_gfx_hi = !self.gfx_hi.is_empty();
        let trans_pen = if src4 {
            z_base <<= 1;
            if has_gfx_hi && (self.blitter.gfx_hi & 0x80) != 0 { 0x1F } else { 0x0F }
        } else if has_gfx_hi {
            0x1F
        } else {
            0xFF
        };

        let xstart = i32::from(self.blitter.x & 0x3FF)
            - if (self.blitter.x & 0x200) != 0 { 0x400 } else { 0 };
        let ystart = i32::from(self.blitter.y & 0x1FF)
            - if (self.blitter.y & 0x100) != 0 { 0x200 } else { 0 };
        let xsize = i32::from(self.blitter.w & 0x1FF) + 1;
        let ysize = i32::from(self.blitter.h & 0x0FF) + 1;

        let gfx_len = self.gfx.len();
        let gfx_hi_len = self.gfx_hi.len();
        if !clear && gfx_len == 0 {
            return;
        }

        // Clip Y iteration range [yi_start, yi_end) to visible layer height [0, 256).
        let (yi_start, yi_end) = if !flipy {
            ((-ystart).clamp(0, ysize), (256 - ystart).clamp(0, ysize))
        } else {
            ((ystart - 255).clamp(0, ysize), (ystart + 1).clamp(0, ysize))
        };
        if yi_start >= yi_end {
            return;
        }

        // Clip X iteration range [xi_start, xi_end) to visible layer width [0, 512).
        let (xi_start, xi_end) = if !flipx {
            ((-xstart).clamp(0, xsize), (512 - xstart).clamp(0, xsize))
        } else {
            ((xstart - 511).clamp(0, xsize), (xstart + 1).clamp(0, xsize))
        };
        if xi_start >= xi_end {
            return;
        }

        let x_count = (xi_end - xi_start) as usize;
        let x_lo =
            if !flipx { (xstart + xi_start) as usize } else { (xstart - (xi_end - 1)) as usize };
        let x_hi = x_lo + x_count;

        let dest = &mut self.layer_ram[buffer as usize];
        if clear {
            let clear_bits = (clear_pen & 0x0F) << shift;
            for yi in yi_start..yi_end {
                let y = if !flipy { (ystart + yi) as usize } else { (ystart - yi) as usize };
                let row_span = &mut dest[(y << 9) + x_lo..(y << 9) + x_hi];
                if !dst4 {
                    row_span.fill(clear_pen);
                } else {
                    for d in row_span {
                        *d = (*d & mask) | clear_bits;
                    }
                }
            }
            return;
        }

        let gfx = &self.gfx;
        let gfx_hi = &self.gfx_hi;
        let gfx_pow2 = gfx_len.is_power_of_two();
        let gfx_mask = gfx_len - 1;
        let gfx_hi_pow2 = gfx_hi_len.is_power_of_two();
        let gfx_hi_mask = gfx_hi_len.saturating_sub(1);
        let xsize_u32 = xsize as u32;
        let xi_start_u32 = xi_start as u32;

        // Fast path for standard 8bpp-to-8bpp blits without 5th-bit gfx_hi (drgnwrld, lhb, xymg).
        if !has_gfx_hi && gfx_pow2 && !src4 && !dst4 {
            for yi in yi_start..yi_end {
                let y = if !flipy { (ystart + yi) as usize } else { (ystart - yi) as usize };
                let row_span = &mut dest[(y << 9) + x_lo..(y << 9) + x_hi];
                let mut z = z_base
                    .wrapping_add((yi as u32).wrapping_mul(xsize_u32))
                    .wrapping_add(xi_start_u32);
                if opaque {
                    // trans_pen is 0xFF and (0xFF | pen_hi) == 0xFF, so every pixel is pen | pen_hi.
                    if !flipx {
                        for d in row_span.iter_mut() {
                            *d = gfx[(z as usize) & gfx_mask] | pen_hi;
                            z = z.wrapping_add(1);
                        }
                    } else {
                        for d in row_span.iter_mut().rev() {
                            *d = gfx[(z as usize) & gfx_mask] | pen_hi;
                            z = z.wrapping_add(1);
                        }
                    }
                } else if !flipx {
                    for d in row_span.iter_mut() {
                        let pen = gfx[(z as usize) & gfx_mask];
                        if pen != 0xFF {
                            *d = pen | pen_hi;
                        }
                        z = z.wrapping_add(1);
                    }
                } else {
                    for d in row_span.iter_mut().rev() {
                        let pen = gfx[(z as usize) & gfx_mask];
                        if pen != 0xFF {
                            *d = pen | pen_hi;
                        }
                        z = z.wrapping_add(1);
                    }
                }
            }
            return;
        }

        // General path supporting 4bpp src/dst, 5th-bit gfx_hi, and non-power-of-two ROM lengths.
        let blit_pixel = |d: &mut u8, z: u32| {
            let mut pen = if src4 {
                let half = (z >> 1) as usize;
                let idx = if gfx_pow2 { half & gfx_mask } else { half % gfx_len };
                (gfx[idx] >> ((z & 1) << 2)) & 0x0F
            } else {
                let raw = z as usize;
                let idx = if gfx_pow2 { raw & gfx_mask } else { raw % gfx_len };
                gfx[idx]
            };
            if has_gfx_hi {
                let eighth = (z >> 3) as usize;
                let hi_idx = if gfx_hi_pow2 { eighth & gfx_hi_mask } else { eighth % gfx_hi_len };
                let hi_bit = (gfx_hi[hi_idx] >> (z & 7)) & 1;
                pen = (pen & 0x0F) | (hi_bit << 4);
            }
            if pen != trans_pen || opaque {
                let val = if pen != trans_pen { pen | pen_hi } else { 0xFF };
                if dst4 {
                    *d = (*d & mask) | ((val & 0x0F) << shift);
                } else {
                    *d = val;
                }
            }
        };

        for yi in yi_start..yi_end {
            let y = if !flipy { (ystart + yi) as usize } else { (ystart - yi) as usize };
            let row_span = &mut dest[(y << 9) + x_lo..(y << 9) + x_hi];
            let mut z =
                z_base.wrapping_add((yi as u32).wrapping_mul(xsize_u32)).wrapping_add(xi_start_u32);
            if !flipx {
                for d in row_span.iter_mut() {
                    blit_pixel(d, z);
                    z = z.wrapping_add(1);
                }
            } else {
                for d in row_span.iter_mut().rev() {
                    blit_pixel(d, z);
                    z = z.wrapping_add(1);
                }
            }
        }
    }

    fn render_frame(&self, palette_rgba: &[[u8; 4]; 2048], out_rgba: &mut [u8]) {
        let pri_base = usize::from(self.priority & 7) * 256;
        let pri_ram = &self.priority_ram[pri_base..pri_base + 256];
        let hibpp_layers = 4u32.wrapping_sub(u32::from(self.blitter.depth & 0x07)).min(4) as usize;

        if (self.blitter.depth & 0x10) != 0 {
            let pri = usize::from(pri_ram[0xFF] & 7);
            let rgba = palette_rgba[(pri << 8) | 0xFF];
            for px in out_rgba.as_chunks_mut::<4>().0 {
                *px = rgba;
            }
            return;
        }

        let mut pri_lut = [0u8; 256];
        for (dst, &src) in pri_lut.iter_mut().zip(pri_ram.iter()) {
            *dst = (src & 7) as u8;
        }

        const PIXELS: usize = SCREEN_W * SCREEN_H;
        let r0 = &self.layer_ram[0][..PIXELS];
        let r1 = &self.layer_ram[1][..PIXELS];
        let r2 = &self.layer_ram[2][..PIXELS];
        let r3 = &self.layer_ram[3][..PIXELS];
        let out_pixels = &mut out_rgba.as_chunks_mut::<4>().0[..PIXELS];

        match hibpp_layers {
            4 => {
                for (i, dst) in out_pixels.iter_mut().enumerate() {
                    let p0 = r0[i];
                    let p1 = r1[i];
                    let p2 = r2[i];
                    let p3 = r3[i];
                    let pri_addr = 0xF0
                        | usize::from(p0 == 0xFF)
                        | (usize::from(p1 == 0xFF) << 1)
                        | (usize::from(p2 == 0xFF) << 2)
                        | (usize::from(p3 == 0xFF) << 3);
                    let pri = usize::from(pri_lut[pri_addr] & 7);
                    let packed = u64::from_le_bytes([p0, p1, p2, p3, 0xFF, 0xFF, 0xFF, 0xFF]);
                    let pix = ((packed >> (pri * 8)) & 0xFF) as usize;
                    *dst = palette_rgba[(pri << 8) | pix];
                }
            }
            3 => {
                for (i, dst) in out_pixels.iter_mut().enumerate() {
                    let p0 = r0[i];
                    let p1 = r1[i];
                    let p2 = r2[i];
                    let b3 = r3[i];
                    let l3 = b3 & 0x0F;
                    let l4 = b3 >> 4;
                    let pri_addr = 0xE0
                        | usize::from(p0 == 0xFF)
                        | (usize::from(p1 == 0xFF) << 1)
                        | (usize::from(p2 == 0xFF) << 2)
                        | (usize::from(l3 == 0x0F) << 3)
                        | (usize::from(l4 == 0x0F) << 4);
                    let pri = usize::from(pri_lut[pri_addr] & 7);
                    let packed = u64::from_le_bytes([p0, p1, p2, l3, l4, 0xFF, 0xFF, 0xFF]);
                    let pix = ((packed >> (pri * 8)) & 0xFF) as usize;
                    *dst = palette_rgba[(pri << 8) | pix];
                }
            }
            2 => {
                for (i, dst) in out_pixels.iter_mut().enumerate() {
                    let p0 = r0[i];
                    let p1 = r1[i];
                    let b2 = r2[i];
                    let b3 = r3[i];
                    let l2 = b2 & 0x0F;
                    let l3 = b2 >> 4;
                    let l4 = b3 & 0x0F;
                    let l5 = b3 >> 4;
                    let pri_addr = 0xC0
                        | usize::from(p0 == 0xFF)
                        | (usize::from(p1 == 0xFF) << 1)
                        | (usize::from(l2 == 0x0F) << 2)
                        | (usize::from(l3 == 0x0F) << 3)
                        | (usize::from(l4 == 0x0F) << 4)
                        | (usize::from(l5 == 0x0F) << 5);
                    let pri = usize::from(pri_lut[pri_addr] & 7);
                    let packed = u64::from_le_bytes([p0, p1, l2, l3, l4, l5, 0xFF, 0xFF]);
                    let pix = ((packed >> (pri * 8)) & 0xFF) as usize;
                    *dst = palette_rgba[(pri << 8) | pix];
                }
            }
            1 => {
                for (i, dst) in out_pixels.iter_mut().enumerate() {
                    let p0 = r0[i];
                    let b1 = r1[i];
                    let b2 = r2[i];
                    let b3 = r3[i];
                    let l1 = b1 & 0x0F;
                    let l2 = b1 >> 4;
                    let l3 = b2 & 0x0F;
                    let l4 = b2 >> 4;
                    let l5 = b3 & 0x0F;
                    let l6 = b3 >> 4;
                    let pri_addr = 0x80
                        | usize::from(p0 == 0xFF)
                        | (usize::from(l1 == 0x0F) << 1)
                        | (usize::from(l2 == 0x0F) << 2)
                        | (usize::from(l3 == 0x0F) << 3)
                        | (usize::from(l4 == 0x0F) << 4)
                        | (usize::from(l5 == 0x0F) << 5)
                        | (usize::from(l6 == 0x0F) << 6);
                    let pri = usize::from(pri_lut[pri_addr] & 7);
                    let packed = u64::from_le_bytes([p0, l1, l2, l3, l4, l5, l6, 0xFF]);
                    let pix = ((packed >> (pri * 8)) & 0xFF) as usize;
                    *dst = palette_rgba[(pri << 8) | pix];
                }
            }
            _ => {
                // hibpp_layers == 0: 8 x 4bpp layers packed as two nibbles per layer_ram byte.
                for (i, dst) in out_pixels.iter_mut().enumerate() {
                    let packed = u32::from_le_bytes([r0[i], r1[i], r2[i], r3[i]]);
                    let a = packed & (packed >> 1);
                    let m = a & (a >> 2) & 0x1111_1111;
                    let t = (m | (m >> 3)) & 0x0303_0303;
                    let t = (t | (t >> 6)) & 0x000F_000F;
                    let pri_addr = ((t | (t >> 12)) & 0xFF) as usize;
                    let pri = usize::from(pri_lut[pri_addr] & 7);
                    let pix = ((packed >> (pri * 4)) & 0x0F) as usize;
                    *dst = palette_rgba[(pri << 8) | pix];
                }
            }
        }
    }
}

impl Stateful for Igs011Chip {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"I01V", 1, |io, _| {
            self.blitter.x.state(io);
            self.blitter.y.state(io);
            self.blitter.w.state(io);
            self.blitter.h.state(io);
            self.blitter.gfx_lo.state(io);
            self.blitter.gfx_hi.state(io);
            self.blitter.depth.state(io);
            self.blitter.pen.state(io);
            self.blitter.flags.state(io);
            self.priority.state(io);
            self.blitter_pen_hi.state(io);
            self.prot.state(io);
            self.prot_swap.state(io);
            self.prot_addr.state(io);
            self.prev_prot_addr.state(io);
            for buf in &mut self.layer_ram {
                io.bytes(buf);
            }
            self.priority_ram.state(io);
        });
    }
}

// ============================================================================
// IGS012 Protection Chip
// ============================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Igs012Chip {
    prot: u8,
    prot_swap: u8,
    prot_mode: u8,
}

impl Igs012Chip {
    fn reset(&mut self) {
        self.prot = 0;
        self.prot_swap = 0;
        self.prot_mode = 0;
    }

    #[inline]
    fn mode_and_data(&self, mode: u8, data: u8, expected: u8) -> bool {
        self.prot_mode == mode && data == expected
    }

    fn write(&mut self, offset: u32, data: u8) {
        match offset & 0x70 {
            0x00 => {
                // SWAP (55 in mode 0, A5 in mode 1)
                if self.mode_and_data(0, data, 0x55) || self.mode_and_data(1, data, 0xA5) {
                    let x = self.prot;
                    let b3 = (bit(x, 3) | bit(x, 1)) ^ 1;
                    let b2 = bit(x, 2) & bit(x, 1);
                    let b1 = bit(x, 3) ^ bit(x, 0);
                    let b0 = bit(x, 2) ^ 1;
                    self.prot_swap = (b3 << 3) | (b2 << 2) | (b1 << 1) | b0;
                }
            }
            0x20 => {
                // DEC (AA in mode 0), INC (FA in mode 1)
                if self.mode_and_data(0, data, 0xAA) {
                    self.prot = self.prot.wrapping_sub(1) & 0x1F;
                } else if self.mode_and_data(1, data, 0xFA) {
                    self.prot = self.prot.wrapping_add(1) & 0x1F;
                }
            }
            0x30 => {
                // INC (FF in mode 0)
                if self.mode_and_data(0, data, 0xFF) {
                    self.prot = self.prot.wrapping_add(1) & 0x1F;
                }
            }
            0x40 => {
                // COPY (22 in mode 1)
                if self.mode_and_data(1, data, 0x22) {
                    self.prot = self.prot_swap;
                }
            }
            0x50 => {
                // COPY (33 in mode 0), DEC (5A in mode 1)
                if self.mode_and_data(0, data, 0x33) {
                    self.prot = self.prot_swap;
                } else if self.mode_and_data(1, data, 0x5A) {
                    self.prot = self.prot.wrapping_sub(1) & 0x1F;
                }
            }
            0x70 => {
                // MODE toggle (CC or DD in either mode)
                if data == 0xCC || data == 0xDD {
                    self.prot_mode ^= 1;
                }
            }
            _ => {}
        }
    }

    fn read(&self) -> u16 {
        let x = self.prot;
        let b1 = (bit(x, 3) | bit(x, 1)) ^ 1;
        let b0 = bit(x, 3) ^ bit(x, 0);
        u16::from((b1 << 1) | b0)
    }
}

impl Stateful for Igs012Chip {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"I012", 1, |io, _| {
            self.prot.state(io);
            self.prot_swap.state(io);
            self.prot_mode.state(io);
        });
    }
}

// ============================================================================
// IGS011 Board Driver & Bus
// ============================================================================

struct Igs011Driver {
    desc: &'static RomSetDesc,
    profile: GameProfile,
    config: DriverConfig,
    cpu: M68kCpu,
    main_rom: Vec<u8>,
    main_ram: Vec<u8>,
    extra_ram: Vec<u8>,
    oki_rom: Vec<u8>,
    ics_rom: Vec<u8>,
    igs011: Igs011Chip,
    igs012: Igs012Chip,
    palette_lo: Vec<u8>,
    palette_hi: Vec<u8>,
    palette_rgba: Box<[[u8; 4]; 2048]>,
    framebuffer: Vec<u8>,

    // Shared protection & I/O state
    dips_sel: u16,
    prot2: u8,
    igs003_reg: u16,
    igs003_prot_hold: u16,
    igs003_prot_x: u8,
    igs003_prot_y: u8,
    igs003_prot_z: u8,
    igs003_prot_h1: u8,
    igs003_prot_h2: u8,
    input_sel: u16,
    lhb_irq_enable: u16,
    oki_bank: u8,

    // Hopper simulation (50 ms pulse period = 3 frames @ 60 Hz)
    hopper_motor: bool,
    hopper_counter: u8,
    hopper_line: bool,

    // Virtua Bowling trackball state
    vbowl_trackball: [u16; 2],
    trackball_count: [u8; 2],
    trackball_accum_x: f32,
    trackball_accum_y: f32,

    // Interrupt & frame cycle accounting
    pending_irqs: u8,
    frame_cycle_rem: u64,

    // Sound chips and resampling buffers
    oki: Oki6295,
    oki_last_cycle: u64,
    oki_cycle_rem: u64,
    oki_buf: Vec<i16>,

    ym3812: Opl,
    ym3812_last_cycle: u64,
    ym3812_clock_rem: u128,
    ym3812_buf: Vec<i16>,

    ym2413: Opll,

    ics2115: PgmIcs2115,
    ics_last_cycle: u64,
    ics_clock_rem: u128,
    ics_buf: Vec<i16>,

    mixer: AudioMixer,
}

struct LoadedIgs011Roms {
    main_rom: Vec<u8>,
    gfx_rom: Vec<u8>,
    gfx_hi_rom: Vec<u8>,
    oki_rom: Vec<u8>,
    ics_rom: Vec<u8>,
}

impl Igs011Driver {
    fn new(
        desc: &'static RomSetDesc,
        profile: GameProfile,
        config: DriverConfig,
        roms: LoadedIgs011Roms,
    ) -> Self {
        let mut drv = Self {
            desc,
            profile,
            config,
            cpu: M68kCpu::new(),
            main_rom: roms.main_rom,
            main_ram: vec![0u8; 0x4000],
            extra_ram: vec![0u8; 0x4000],
            oki_rom: roms.oki_rom,
            ics_rom: roms.ics_rom,
            igs011: Igs011Chip::new(roms.gfx_rom, roms.gfx_hi_rom),
            igs012: Igs012Chip::default(),
            palette_lo: vec![0u8; 2048],
            palette_hi: vec![0u8; 2048],
            palette_rgba: Box::new([[0, 0, 0, 0xFF]; 2048]),
            framebuffer: vec![0u8; SCREEN_W * SCREEN_H * 4],
            dips_sel: 0,
            prot2: 0,
            igs003_reg: 0,
            igs003_prot_hold: 0,
            igs003_prot_x: 0,
            igs003_prot_y: 0,
            igs003_prot_z: 0,
            igs003_prot_h1: 0,
            igs003_prot_h2: 0,
            input_sel: 0,
            lhb_irq_enable: 0,
            oki_bank: 0,
            hopper_motor: false,
            hopper_counter: 0,
            hopper_line: false,
            vbowl_trackball: [0; 2],
            trackball_count: [0; 2],
            trackball_accum_x: 0.0,
            trackball_accum_y: 0.0,
            pending_irqs: 0,
            frame_cycle_rem: 0,
            oki: Oki6295::new(true),
            oki_last_cycle: 0,
            oki_cycle_rem: 0,
            oki_buf: Vec::with_capacity(256),
            ym3812: Opl::ym3812(),
            ym3812_last_cycle: 0,
            ym3812_clock_rem: 0,
            ym3812_buf: Vec::with_capacity(1024),
            ym2413: Opll::new(&YM2413_PATCHES),
            ics2115: PgmIcs2115::new(),
            ics_last_cycle: 0,
            ics_clock_rem: 0,
            ics_buf: Vec::with_capacity(1536),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        drv.reset();
        drv
    }

    #[inline]
    fn update_palette_entry(&mut self, idx: usize) {
        let raw = u16::from(self.palette_lo[idx]) | (u16::from(self.palette_hi[idx]) << 8);
        self.palette_rgba[idx] = xbgr555_to_rgba(raw);
    }

    fn rebuild_palette_cache(&mut self) {
        for idx in 0..2048 {
            self.update_palette_entry(idx);
        }
    }

    fn sync_oki_to(&mut self, at: u64, record: bool) {
        if self.profile.sound == SoundConfig::Ics2115 || at <= self.oki_last_cycle {
            return;
        }
        let delta = at - self.oki_last_cycle;
        self.oki_last_cycle = at;
        let total = self.oki_cycle_rem + delta;
        let samples = total / OKI_CYCLES_PER_SAMPLE;
        self.oki_cycle_rem = total % OKI_CYCLES_PER_SAMPLE;
        if samples == 0 {
            return;
        }
        let rom_len = self.oki_rom.len();
        let bank = usize::from(self.oki_bank & 1);
        let (start, end) = if rom_len >= 0x8_0000 {
            (bank * 0x4_0000, (bank + 1) * 0x4_0000)
        } else {
            (0, rom_len)
        };
        for _ in 0..samples {
            let s = self.oki.step_sample(&self.oki_rom[start..end]);
            if record {
                self.oki_buf.push(s);
            }
        }
    }

    fn sync_ym3812_to(&mut self, at: u64, record: bool) {
        if self.profile.sound != SoundConfig::OkiYm3812 || at <= self.ym3812_last_cycle {
            return;
        }
        let delta = at - self.ym3812_last_cycle;
        self.ym3812_last_cycle = at;
        let denom = u128::from(CPU_CLOCK_HZ) * u128::from(OPL_CLOCKS_PER_SAMPLE);
        let total = self.ym3812_clock_rem + u128::from(delta) * u128::from(FM_CLOCK_HZ);
        let samples = total / denom;
        self.ym3812_clock_rem = total % denom;
        for _ in 0..samples {
            let s = self.ym3812.step_sample();
            if record {
                self.ym3812_buf.push(s);
            }
        }
    }

    #[inline]
    fn opll_tick_for_cycle(at: u64) -> u64 {
        ((u128::from(at) * u128::from(FM_CLOCK_HZ)) / u128::from(CPU_CLOCK_HZ)) as u64
    }

    fn sync_ics_to(&mut self, at: u64, record: bool) {
        if self.profile.sound != SoundConfig::Ics2115 || at <= self.ics_last_cycle {
            return;
        }
        let delta = at - self.ics_last_cycle;
        self.ics_last_cycle = at;
        let denom = u128::from(CPU_CLOCK_HZ) * u128::from(self.ics2115.clocks_per_sample());
        let total = self.ics_clock_rem + u128::from(delta) * u128::from(ICS_CLOCK_HZ);
        let samples = total / denom;
        self.ics_clock_rem = total % denom;
        for _ in 0..samples {
            let (l, r) = self.ics2115.step_sample_stereo(&self.ics_rom);
            if record {
                self.ics_buf.push(l);
                self.ics_buf.push(r);
            }
        }
    }

    fn effective_dsw(&self, input: &FrameInput) -> [u8; 5] {
        let mut dsw = self.profile.default_dsw;
        match self.profile.input {
            InputKind::Drgnwrld => {
                // Difficulty in SW1:4,5 (bits 4..3)
                let diff_bits = match self.config.difficulty {
                    Difficulty::Default => dsw[0] & 0x18,
                    Difficulty::Easiest | Difficulty::Easy => 0x18,
                    Difficulty::Normal => 0x10,
                    Difficulty::Hard => 0x08,
                    Difficulty::Hardest => 0x00,
                };
                dsw[0] = (dsw[0] & !0x18) | diff_bits;
            }
            InputKind::Vbowl | InputKind::Vbowlhk => {
                if self.config.free_play {
                    dsw[0] &= !0x80;
                }
                let diff_bits = match self.config.difficulty {
                    Difficulty::Default => dsw[1] & 0x03,
                    Difficulty::Easiest | Difficulty::Easy => 0x03,
                    Difficulty::Normal => 0x02,
                    Difficulty::Hard => 0x01,
                    Difficulty::Hardest => 0x00,
                };
                dsw[1] = (dsw[1] & !0x03) | diff_bits;
                if input.service_active || input.pads[0].has(ArcadePad::TEST) {
                    dsw[2] &= !0x80;
                }
            }
            _ => {}
        }
        dsw[0] ^= input.dip_a ^ self.config.dip_a;
        dsw[1] ^= input.dip_b ^ self.config.dip_b;
        dsw
    }

    fn read_dips(&self, count: usize, input: &FrameInput) -> u16 {
        let dsw = self.effective_dsw(input);
        let mut ret = 0xFFu16;
        for (i, &bank) in dsw.iter().take(count).enumerate() {
            if (self.dips_sel & (1 << i)) == 0 {
                ret &= u16::from(bank);
            }
        }
        // Bit 8 = blitter_busy_r() (always 0 in instant blitter model)
        ret & 0xFF
    }

    fn read_coin_port(&self, input: &FrameInput) -> u16 {
        let p0 = input.pads[0];
        let p1 = input.pads[1];
        let test = input.service_active || p0.has(ArcadePad::TEST);
        let service = p0.has(ArcadePad::SERVICE);
        let coin1 = p0.has(ArcadePad::COIN);
        let coin2 = p1.has(ArcadePad::COIN);
        let payout = p0.has(ArcadePad::BTN6);
        let hopper_active = self.profile.has_hopper && self.hopper_line;

        let mut v = 0xFFu8;
        match self.profile.input {
            InputKind::Drgnwrld => {
                if coin1 {
                    v &= !0x01;
                }
                if coin2 {
                    v &= !0x02;
                }
                if test {
                    v &= !0x04;
                }
                if service {
                    v &= !0x08;
                }
            }
            InputKind::Vbowl | InputKind::Vbowlhk => {
                if coin1 {
                    v &= !0x01;
                }
                if coin2 {
                    v &= !0x02;
                }
                if service {
                    v &= !0x08;
                }
            }
            InputKind::LhbMahjong | InputKind::XymgMahjong => {
                if hopper_active {
                    v &= !0x01;
                }
                if test {
                    v &= !0x04;
                }
                if service {
                    v &= !0x08;
                }
                if coin1 {
                    v &= !0x10;
                }
                if payout {
                    v &= !0x20;
                }
            }
            InputKind::WlccJoystick => {
                if coin1 {
                    v &= !0x01;
                }
                if test {
                    v &= !0x04;
                }
                if service {
                    v &= !0x08;
                }
                if payout {
                    v &= !0x40;
                }
                if hopper_active {
                    v &= !0x80;
                }
            }
            InputKind::Lhb2Mahjong | InputKind::NkishuspMahjong => {
                if coin1 {
                    v &= !0x01;
                }
                if test {
                    v &= !0x04;
                }
                if hopper_active {
                    v &= !0x08;
                }
                if service {
                    v &= !0x10;
                }
                if payout {
                    v &= !0x20;
                }
            }
            InputKind::TygnJoystick => {
                if coin1 {
                    v &= !0x01;
                }
                if test {
                    v &= !0x04;
                }
                if service {
                    v &= !0x08;
                }
                if hopper_active {
                    v &= !0x80;
                }
            }
        }
        u16::from(v)
    }

    #[inline]
    fn dir_bits(input: &FrameInput, player: usize) -> (bool, bool, bool, bool) {
        let p = input.pads[player];
        let ax = input.axes[player][0];
        let ay = input.axes[player][1];
        let up = p.has(ArcadePad::UP) || ay > STICK_DEADZONE;
        let down = p.has(ArcadePad::DOWN) || ay < -STICK_DEADZONE;
        let left = p.has(ArcadePad::LEFT) || ax < -STICK_DEADZONE;
        let right = p.has(ArcadePad::RIGHT) || ax > STICK_DEADZONE;
        (up, down, left, right)
    }

    fn read_in_port(&self, idx: usize, input: &FrameInput) -> u16 {
        let p0 = input.pads[0];
        let p1 = input.pads[1];
        let (u0, d0, l0, r0) = Self::dir_bits(input, 0);
        let (u1, d1, l1, r1) = Self::dir_bits(input, 1);

        let mut v = 0xFFu8;
        match self.profile.input {
            InputKind::Drgnwrld => match idx {
                0 => {
                    if p0.has(ArcadePad::START) {
                        v &= !0x01;
                    }
                    if d0 {
                        v &= !0x04;
                    }
                    if r0 {
                        v &= !0x10;
                    }
                    if p0.has(ArcadePad::BTN2) {
                        v &= !0x40;
                    }
                }
                1 => {
                    if u1 {
                        v &= !0x02;
                    }
                    if l1 {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::BTN1) {
                        v &= !0x20;
                    }
                    if p1.has(ArcadePad::BTN3) {
                        v &= !0x80;
                    }
                }
                2 => {
                    if u0 {
                        v &= !0x01;
                    }
                    if l0 {
                        v &= !0x02;
                    }
                    if p0.has(ArcadePad::BTN1) {
                        v &= !0x04;
                    }
                    if p0.has(ArcadePad::BTN3) {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x10;
                    }
                    if d1 {
                        v &= !0x20;
                    }
                    if r1 {
                        v &= !0x40;
                    }
                    if p1.has(ArcadePad::BTN2) {
                        v &= !0x80;
                    }
                }
                _ => {}
            },
            InputKind::Vbowl | InputKind::Vbowlhk => {
                let (p, u, d, l, r) =
                    if idx == 0 { (p0, u0, d0, l0, r0) } else { (p1, u1, d1, l1, r1) };
                if p.has(ArcadePad::START) {
                    v &= !0x01;
                }
                if u {
                    v &= !0x02;
                }
                if d {
                    v &= !0x04;
                }
                if l {
                    v &= !0x08;
                }
                if r {
                    v &= !0x10;
                }
                if p.has(ArcadePad::BTN1) || (idx == 0 && input.pointer.left) {
                    v &= !0x20;
                }
                if p.has(ArcadePad::BTN2) || (idx == 0 && input.pointer.right) {
                    v &= !0x40;
                }
                if p.has(ArcadePad::BTN3) {
                    v &= !0x80;
                }
            }
            InputKind::WlccJoystick | InputKind::TygnJoystick if idx == 0 => {
                if p0.has(ArcadePad::START) {
                    v &= !0x01;
                }
                if u0 {
                    v &= !0x02;
                }
                if d0 {
                    v &= !0x04;
                }
                if l0 {
                    v &= !0x08;
                }
                if r0 {
                    v &= !0x10;
                }
                if p0.has(ArcadePad::BTN1) {
                    v &= !0x20;
                }
                if p0.has(ArcadePad::BTN2) {
                    v &= !0x40;
                }
                if p0.has(ArcadePad::BTN3) {
                    v &= !0x80;
                }
            }
            _ => {}
        }
        u16::from(v)
    }

    fn read_key_matrix(&self, input: &FrameInput) -> u16 {
        let p0 = input.pads[0];
        let p1 = input.pads[1];
        let l2 = input.triggers[0][0] > 128;
        let r2 = input.triggers[0][1] > 128;

        let mut rows = [0xFFu8; 5];
        // KEY0: A(0), E(1), I(2), M(3), KAN(4), START1(5)
        if p0.has(ArcadePad::BTN1) {
            rows[0] &= !0x01;
        }
        if p0.has(ArcadePad::UP) {
            rows[0] &= !0x02;
        }
        if p1.has(ArcadePad::UP) {
            rows[0] &= !0x04;
        }
        if p1.has(ArcadePad::BTN1) {
            rows[0] &= !0x08;
        }
        if p1.has(ArcadePad::BTN5) {
            rows[0] &= !0x10;
        }
        if p0.has(ArcadePad::START) {
            rows[0] &= !0x20;
        }

        // KEY1: B(0), F(1), J(2), N(3), REACH(4), BET(5)
        if p0.has(ArcadePad::BTN2) {
            rows[1] &= !0x01;
        }
        if p0.has(ArcadePad::DOWN) {
            rows[1] &= !0x02;
        }
        if p1.has(ArcadePad::DOWN) {
            rows[1] &= !0x04;
        }
        if p1.has(ArcadePad::BTN2) {
            rows[1] &= !0x08;
        }
        if p0.has(ArcadePad::BTN5) {
            rows[1] &= !0x10;
        }
        if p0.has(ArcadePad::BTN4) {
            rows[1] &= !0x20;
        }

        // KEY2: C(0), G(1), K(2), CHI(3), RON(4)
        if p0.has(ArcadePad::BTN3) {
            rows[2] &= !0x01;
        }
        if p0.has(ArcadePad::LEFT) {
            rows[2] &= !0x02;
        }
        if p1.has(ArcadePad::LEFT) {
            rows[2] &= !0x04;
        }
        if p1.has(ArcadePad::BTN3) {
            rows[2] &= !0x08;
        }
        if p1.has(ArcadePad::BTN6) {
            rows[2] &= !0x10;
        }

        // KEY3: D(0), H(1), L(2), PON(3)
        if p0.has(ArcadePad::RIGHT) {
            rows[3] &= !0x01;
        }
        if p1.has(ArcadePad::RIGHT) {
            rows[3] &= !0x02;
        }
        if p1.has(ArcadePad::BTN4) {
            rows[3] &= !0x08;
        }

        // KEY4: LAST_CHANCE(0), SCORE(1), DOUBLE_UP(2), BIG(4), SMALL(5)
        if !matches!(self.profile.input, InputKind::Lhb2Mahjong | InputKind::NkishuspMahjong) {
            if p1.has(ArcadePad::START) {
                rows[4] &= !0x01;
            }
            if r2 {
                rows[4] &= !0x02;
            }
            if l2 {
                rows[4] &= !0x04;
            }
        }

        let mut ret = 0xFFFFu16;
        for (i, &row) in rows.iter().enumerate() {
            if (self.input_sel & (1 << i)) == 0 {
                ret &= 0xFF00 | u16::from(row);
            }
        }
        ret
    }

    // ---- Prot2 helpers ----

    fn drgnwrld_prot_swap_w(&mut self) {
        let x = self.prot2;
        self.prot2 = ((bit(x, 3) & bit(x, 0)) << 4)
            | (bit(x, 2) << 3)
            | ((bit(x, 0) | bit(x, 1)) << 2)
            | ((bit(x, 2) ^ bit(x, 4) ^ 1) << 1)
            | (bit(x, 1) ^ 1 ^ bit(x, 3));
    }

    fn lhb_prot_swap_w(&mut self) {
        let x = self.prot2;
        self.prot2 =
            (((bit(x, 0) ^ 1) | bit(x, 1)) << 2) | (bit(x, 2) << 1) | (bit(x, 0) & bit(x, 1));
    }

    fn wlcc_prot_swap_w(&mut self) {
        let x = self.prot2;
        self.prot2 = ((bit(x, 3) ^ bit(x, 2)) << 4)
            | ((bit(x, 2) ^ bit(x, 1)) << 3)
            | ((bit(x, 1) ^ bit(x, 0)) << 2)
            | ((bit(x, 4) ^ bit(x, 0) ^ 1) << 1)
            | (bit(x, 4) ^ bit(x, 3) ^ 1);
    }

    fn vbowl_prot_swap_w(&mut self) {
        let x = self.prot2;
        self.prot2 = ((bit(x, 3) ^ bit(x, 2)) << 4)
            | ((bit(x, 2) ^ bit(x, 1)) << 3)
            | ((bit(x, 1) ^ bit(x, 0)) << 2)
            | ((bit(x, 4) ^ bit(x, 0)) << 1)
            | (bit(x, 4) ^ bit(x, 3));
    }

    fn read_prot2(&self) -> u16 {
        let x = self.prot2;
        match self.profile.prot2_read {
            Prot2ReadKind::DrgnwrldV40k => {
                let b9 = ((bit(x, 4) ^ 1) & (bit(x, 0) ^ 1))
                    | ((bit(x, 3) & (bit(x, 2) ^ 1)) & ((bit(x, 1) ^ bit(x, 0)) ^ 1));
                u16::from(b9) << 9
            }
            Prot2ReadKind::DrgnwrldV21 => {
                let b9 = (bit(x, 4) ^ 1)
                    | ((bit(x, 0) ^ 1) & bit(x, 2))
                    | ((bit(x, 3) ^ bit(x, 1) ^ 1)
                        & ((((bit(x, 4) ^ 1) & bit(x, 0)) | bit(x, 2)) ^ 1));
                u16::from(b9) << 9
            }
            Prot2ReadKind::DrgnwrldV20j => {
                let b9 = ((bit(x, 4) ^ 1) | (bit(x, 0) ^ 1))
                    | ((bit(x, 3) | bit(x, 1)) ^ 1)
                    | ((bit(x, 2) & bit(x, 0)) ^ 1);
                u16::from(b9) << 9
            }
            Prot2ReadKind::Lhb => {
                let b9 = (bit(x, 2) ^ 1) | (bit(x, 1) & bit(x, 0));
                u16::from(b9) << 9
            }
            Prot2ReadKind::Dbc => {
                let b9 = (bit(x, 1) ^ 1) | ((bit(x, 0) ^ 1) & bit(x, 2));
                u16::from(b9) << 9
            }
            Prot2ReadKind::Ryukobou => {
                let b9 = ((bit(x, 1) ^ 1) | bit(x, 2)) & bit(x, 0);
                u16::from(b9) << 9
            }
            Prot2ReadKind::Lhb2 => {
                let b3 = (bit(x, 2) ^ 1) | (bit(x, 1) ^ 1) | bit(x, 0);
                u16::from(b3) << 3
            }
        }
    }

    fn read_vbowl_prot2(&self) -> u16 {
        let x = self.prot2;
        let b9 = if self.profile.map == BoardMap::Vbowlhk {
            ((bit(x, 4) ^ 1) & (bit(x, 3) ^ 1))
                | (((bit(x, 2) ^ 1) & (bit(x, 1) ^ 1)) ^ 1)
                | ((bit(x, 4) | (bit(x, 0) ^ 1)) ^ 1)
        } else {
            ((bit(x, 4) ^ 1) & (bit(x, 3) ^ 1))
                | ((bit(x, 2) & bit(x, 1)) ^ 1)
                | ((bit(x, 4) | bit(x, 0)) ^ 1)
        };
        u16::from(b9) << 9
    }

    // ---- IGS003 helpers ----

    fn igs003_id_rom(reg: u16) -> Option<u16> {
        match reg {
            0x20 => Some(0x49),
            0x21 => Some(0x47),
            0x22 => Some(0x53),
            0x24 => Some(0x41),
            0x25 => Some(0x41),
            0x26 => Some(0x7F),
            0x27 => Some(0x41),
            0x28 => Some(0x41),
            0x2A => Some(0x3E),
            0x2B => Some(0x41),
            0x2C => Some(0x49),
            0x2D => Some(0xF9),
            0x2E => Some(0x0A),
            0x30 => Some(0x26),
            0x31 => Some(0x49),
            0x32 => Some(0x49),
            0x33 => Some(0x49),
            0x34 => Some(0x32),
            _ => None,
        }
    }

    fn igs003_prot_hold_read(&self) -> u16 {
        let h = self.igs003_prot_hold;
        (bit16(h, 5) << 7)
            | (bit16(h, 2) << 6)
            | (bit16(h, 9) << 5)
            | (bit16(h, 7) << 4)
            | (bit16(h, 10) << 3)
            | (bit16(h, 13) << 2)
            | (bit16(h, 12) << 1)
            | bit16(h, 15)
    }

    fn igs003_prot_step(&mut self, data: u16, variant: u8) {
        self.igs003_prot_y = (self.igs003_reg & 0x07) as u8;
        self.igs003_prot_z = data as u8;
        let old = self.igs003_prot_hold;
        let mut h = (old << 1) | bit16(old, 15);
        h ^= 0x2BAD;
        match variant {
            0 => {
                // lhb2
                h ^= bit16(old, 12)
                    ^ bit16(old, 8)
                    ^ bit16(old, 3)
                    ^ u16::from(bit(self.igs003_prot_z, u32::from(self.igs003_prot_y)));
                h ^= (u16::from(bit(self.igs003_prot_x, 0)) << 4)
                    ^ (u16::from(bit(self.igs003_prot_x, 1)) << 6)
                    ^ (u16::from(bit(self.igs003_prot_x, 2)) << 10)
                    ^ (u16::from(bit(self.igs003_prot_x, 3)) << 12);
            }
            1 => {
                // vbowl
                h ^= bit16(old, 10)
                    ^ bit16(old, 8)
                    ^ bit16(old, 5)
                    ^ u16::from(bit(self.igs003_prot_z, u32::from(self.igs003_prot_y)));
                h ^= (u16::from(bit(self.igs003_prot_x, 0)) << 4)
                    ^ (u16::from(bit(self.igs003_prot_x, 1)) << 6)
                    ^ (u16::from(bit(self.igs003_prot_x, 2)) << 10)
                    ^ (u16::from(bit(self.igs003_prot_x, 3)) << 12);
            }
            _ => {
                // vbowlhk
                h ^= bit16(old, 7)
                    ^ bit16(old, 6)
                    ^ bit16(old, 5)
                    ^ u16::from(bit(self.igs003_prot_z, u32::from(self.igs003_prot_y)));
                h ^= (u16::from(bit(self.igs003_prot_x, 0)) << 3)
                    ^ (u16::from(bit(self.igs003_prot_x, 1)) << 8)
                    ^ (u16::from(bit(self.igs003_prot_x, 2)) << 10)
                    ^ (u16::from(bit(self.igs003_prot_x, 3)) << 14);
            }
        }
        self.igs003_prot_hold = h;
    }

    fn igs003_prot_write_common(&mut self, data: u16, variant: u8) {
        match self.igs003_reg {
            0x40 => {
                self.igs003_prot_h2 = self.igs003_prot_h1;
                self.igs003_prot_h1 = data as u8;
            }
            0x41..=0x47 => {}
            0x48 => {
                let mut x = 0u8;
                if (self.igs003_prot_h2 & 0x0A) != 0x0A {
                    x |= 0x08;
                }
                if (self.igs003_prot_h2 & 0x90) != 0x90 {
                    x |= 0x04;
                }
                if (self.igs003_prot_h1 & 0x06) != 0x06 {
                    x |= 0x02;
                }
                if (self.igs003_prot_h1 & 0x90) != 0x90 {
                    x |= 0x01;
                }
                self.igs003_prot_x = x;
            }
            0x50 => {
                self.igs003_prot_hold = 0;
            }
            0x80..=0x87 => {
                self.igs003_prot_step(data, variant);
            }
            _ => {}
        }
    }

    fn update_vbowl_trackball(&mut self, input: &FrameInput) {
        if !self.profile.has_trackball {
            return;
        }
        let sens = f32::from(self.config.analog_sensitivity_pct.clamp(25, 300)) / 100.0;
        let rx = f32::from(input.axes[0][2]) / 32767.0 * 12.0;
        let ry = -f32::from(input.axes[0][3]) / 32767.0 * 12.0;
        self.trackball_accum_x += (input.pointer.dx * 120.0 + rx) * sens;
        self.trackball_accum_y += (input.pointer.dy * 120.0 + ry) * sens;

        let step_x = self.trackball_accum_x.trunc() as i32;
        let step_y = self.trackball_accum_y.trunc() as i32;
        self.trackball_accum_x -= step_x as f32;
        self.trackball_accum_y -= step_y as f32;

        let x = self.trackball_count[0].wrapping_add(step_x as u8);
        let y = self.trackball_count[1].wrapping_add(step_y as u8);

        self.vbowl_trackball[0] = self.vbowl_trackball[1];
        // Trackball is rotated 45 degrees ("Natural" orientation default in MAME).
        let dx = x.wrapping_sub(self.trackball_count[0]);
        let dy = y.wrapping_sub(self.trackball_count[1]);
        let ax = (self.vbowl_trackball[1] as u8).wrapping_add(dx).wrapping_add(dy);
        let ay = ((self.vbowl_trackball[1] >> 8) as u8).wrapping_add(dy).wrapping_sub(dx);
        self.vbowl_trackball[1] = (u16::from(ay) << 8) | u16::from(ax);
        self.trackball_count = [x, y];
    }

    fn step_hopper(&mut self) {
        if !self.profile.has_hopper {
            return;
        }
        if self.hopper_motor {
            self.hopper_counter = self.hopper_counter.wrapping_add(1);
            if self.hopper_counter >= 3 {
                self.hopper_counter = 0;
                self.hopper_line = !self.hopper_line;
            }
        } else {
            self.hopper_counter = 0;
            self.hopper_line = false;
        }
    }

    fn raise_irq(&mut self, level: u8) {
        if (1..=7).contains(&level) {
            self.pending_irqs |= 1 << level;
            self.cpu.invalidate_irq_cache();
        }
    }

    fn highest_pending_irq(&self) -> u8 {
        for lvl in (1..=7u8).rev() {
            if (self.pending_irqs & (1 << lvl)) != 0 {
                return lvl;
            }
        }
        0
    }
}

struct Igs011Bus<'a> {
    drv: &'a mut Igs011Driver,
    input: &'a FrameInput,
    render_audio: bool,
}

impl Igs011Bus<'_> {
    #[inline]
    fn read_rom_u16(&self, addr: u32) -> u16 {
        let idx = (addr & !1) as usize;
        if idx + 1 < self.drv.main_rom.len() {
            u16::from_be_bytes([self.drv.main_rom[idx], self.drv.main_rom[idx + 1]])
        } else {
            0xFFFF
        }
    }

    fn read_priority_ram_u16(&self, base: u32, addr: u32) -> u16 {
        let idx = (((addr - base) >> 1) & 0x7FF) as usize;
        self.drv.igs011.priority_ram[idx]
    }

    fn write_priority_ram_u16(&mut self, base: u32, addr: u32, val: u16, mask: u16) {
        let idx = (((addr - base) >> 1) & 0x7FF) as usize;
        let slot = &mut self.drv.igs011.priority_ram[idx];
        *slot = (*slot & !mask) | (val & mask);
    }

    fn read_palette_lo(&self, base: u32, addr: u32) -> u8 {
        let idx = (((addr - base) >> 1) & 0x7FF) as usize;
        self.drv.palette_lo[idx]
    }

    fn write_palette_lo(&mut self, base: u32, addr: u32, val: u8) {
        let idx = (((addr - base) >> 1) & 0x7FF) as usize;
        self.drv.palette_lo[idx] = val;
        self.drv.update_palette_entry(idx);
    }

    fn read_palette_hi(&self, base: u32, addr: u32) -> u8 {
        let idx = (((addr - base) >> 1) & 0x7FF) as usize;
        self.drv.palette_hi[idx]
    }

    fn write_palette_hi(&mut self, base: u32, addr: u32, val: u8) {
        let idx = (((addr - base) >> 1) & 0x7FF) as usize;
        self.drv.palette_hi[idx] = val;
        self.drv.update_palette_entry(idx);
    }

    fn read_igs003(&self) -> u16 {
        let reg = self.drv.igs003_reg;
        match self.drv.profile.map {
            BoardMap::Drgnwrld | BoardMap::DrgnwrldIgs012 | BoardMap::Tygn => match reg {
                0x00 => self.drv.read_in_port(0, self.input),
                0x01 => self.drv.read_in_port(1, self.input),
                0x02 => self.drv.read_in_port(2, self.input),
                _ => Igs011Driver::igs003_id_rom(reg).unwrap_or(0),
            },
            BoardMap::Lhb2 | BoardMap::Lhb3 | BoardMap::Nkishusp => match reg {
                0x01 => self.drv.read_key_matrix(self.input),
                0x03 => self.drv.igs003_prot_hold_read(),
                _ => Igs011Driver::igs003_id_rom(reg).unwrap_or(0),
            },
            BoardMap::Wlcc => match reg {
                0x00 => self.drv.read_in_port(0, self.input),
                _ => Igs011Driver::igs003_id_rom(reg).unwrap_or(0),
            },
            BoardMap::Xymg => match reg {
                0x00 => self.drv.read_coin_port(self.input),
                0x02 => self.drv.read_key_matrix(self.input),
                _ => Igs011Driver::igs003_id_rom(reg).unwrap_or(0),
            },
            BoardMap::Vbowl | BoardMap::Vbowlhk => match reg {
                0x00 => self.drv.read_in_port(0, self.input),
                0x01 => self.drv.read_in_port(1, self.input),
                0x03 => self.drv.igs003_prot_hold_read(),
                _ => Igs011Driver::igs003_id_rom(reg).unwrap_or(0),
            },
            BoardMap::Lhb | BoardMap::Xymga => 0,
        }
    }

    fn write_igs003(&mut self, data: u16, mask: u16, at: u64) {
        let reg = self.drv.igs003_reg;
        let lo_access = (mask & 0x00FF) != 0;
        match self.drv.profile.map {
            BoardMap::Drgnwrld | BoardMap::DrgnwrldIgs012 => {
                // Reg 0x00 bit 1 = coin counter; other regs unused
            }
            BoardMap::Lhb2 | BoardMap::Lhb3 | BoardMap::Nkishusp | BoardMap::Tygn => match reg {
                0x00 => {
                    self.drv.input_sel = (self.drv.input_sel & !mask) | (data & mask);
                    if lo_access {
                        self.drv.hopper_motor = (data & 0x80) != 0;
                    }
                }
                0x02 => {
                    if lo_access {
                        self.drv.igs011.blitter_pen_hi = (data as u8) & 0x07;
                        self.drv.sync_oki_to(at, self.render_audio);
                        self.drv.oki_bank = ((data >> 3) & 1) as u8;
                    }
                }
                _ => self.drv.igs003_prot_write_common(data, 0),
            },
            BoardMap::Wlcc => {
                if reg == 0x02 && lo_access {
                    self.drv.sync_oki_to(at, self.render_audio);
                    self.drv.oki_bank = ((data >> 4) & 1) as u8;
                    self.drv.hopper_motor = (data & 0x20) != 0;
                }
            }
            BoardMap::Xymg => {
                if reg == 0x01 {
                    self.drv.input_sel = (self.drv.input_sel & !mask) | (data & mask);
                    if lo_access {
                        self.drv.hopper_motor = (data & 0x80) != 0;
                    }
                }
            }
            BoardMap::Vbowl => {
                self.drv.igs003_prot_write_common(data, 1);
            }
            BoardMap::Vbowlhk => {
                self.drv.igs003_prot_write_common(data, 2);
            }
            BoardMap::Lhb | BoardMap::Xymga => {}
        }
    }

    fn read_word_mapped(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0xFF_FFFE;

        // 1. Dynamic IGS011 protection read window (overrides ROM when active).
        if self.drv.igs011.prot_active() && a == self.drv.igs011.prot_addr + 8 {
            return self.drv.igs011.prot_r();
        }

        let map = self.drv.profile.map;

        // 2. Fixed ROM-space protection read handlers (only read ranges; writes fall through to ROM).
        if a < 0x08_0000 {
            if self.drv.profile.has_igs012 && (a & 0xFE_3F80) == 0x00_1600 {
                let off = a & 0x7F;
                if (0x10..=0x1F).contains(&off) || (0x60..=0x6F).contains(&off) {
                    return self.drv.igs012.read();
                }
            }
            match map {
                BoardMap::DrgnwrldIgs012 | BoardMap::Vbowl | BoardMap::Vbowlhk
                    if (0x00_D4C0..=0x00_D4FF).contains(&a) =>
                {
                    return self.drv.read_prot2();
                }
                BoardMap::Lhb | BoardMap::Xymg | BoardMap::Xymga
                    if (0x01_0600..=0x01_07FF).contains(&a) =>
                {
                    return self.drv.read_prot2();
                }
                BoardMap::Lhb2 if (0x02_0400..=0x02_05FF).contains(&a) => {
                    return self.drv.read_prot2();
                }
                BoardMap::Lhb3 | BoardMap::Tygn if (0x02_1400..=0x02_15FF).contains(&a) => {
                    return self.drv.read_prot2();
                }
                BoardMap::Nkishusp if (0x02_3400..=0x02_35FF).contains(&a) => {
                    return self.drv.read_prot2();
                }
                _ => {}
            }
            return self.read_rom_u16(a);
        }

        // 3. Common main RAM (`0x100000..=0x103FFF`).
        if (0x10_0000..=0x10_3FFF).contains(&a) {
            let off = (a - 0x10_0000) as usize;
            return u16::from_be_bytes([self.drv.main_ram[off], self.drv.main_ram[off + 1]]);
        }

        // 4. Extra RAM (`0x1F0000..=0x1F3FFF` on `xymg`/`xymga`).
        if matches!(map, BoardMap::Xymg | BoardMap::Xymga) && (0x1F_0000..=0x1F_3FFF).contains(&a) {
            let off = (a - 0x1F_0000) as usize;
            return u16::from_be_bytes([self.drv.extra_ram[off], self.drv.extra_ram[off + 1]]);
        }

        // 5. Board-specific I/O and video memory map.
        match map {
            BoardMap::Drgnwrld | BoardMap::DrgnwrldIgs012 => match a {
                0x20_0000..=0x20_0FFF => self.read_priority_ram_u16(0x20_0000, a),
                0x40_0000..=0x40_0FFF => u16::from(self.read_palette_lo(0x40_0000, a)),
                0x40_1000..=0x40_1FFF => u16::from(self.read_palette_hi(0x40_1000, a)),
                0x50_0000 => self.drv.read_coin_port(self.input),
                0x60_0000 => {
                    self.drv.sync_oki_to(at, self.render_audio);
                    u16::from(self.drv.oki.read_status())
                }
                0x80_0002 => self.read_igs003(),
                0xA8_8000 => self.drv.read_dips(3, self.input),
                _ => 0,
            },
            BoardMap::Lhb => match a {
                0x20_0000..=0x20_0FFF => self.read_priority_ram_u16(0x20_0000, a),
                0x30_0000..=0x3F_FFFF => u16::from(self.drv.igs011.layers_r((a - 0x30_0000) >> 1)),
                0x40_0000..=0x40_0FFF => u16::from(self.read_palette_lo(0x40_0000, a)),
                0x40_1000..=0x40_1FFF => u16::from(self.read_palette_hi(0x40_1000, a)),
                0x60_0000 => {
                    self.drv.sync_oki_to(at, self.render_audio);
                    u16::from(self.drv.oki.read_status())
                }
                0x70_0000 => self.drv.read_coin_port(self.input),
                0x70_0002 => self.drv.input_sel,
                0x70_0004 => self.drv.read_key_matrix(self.input),
                0x88_8000 => self.drv.read_dips(5, self.input),
                _ => 0,
            },
            BoardMap::Xymg => match a {
                0x20_0000..=0x20_0FFF => self.read_priority_ram_u16(0x20_0000, a),
                0x30_0000..=0x3F_FFFF => u16::from(self.drv.igs011.layers_r((a - 0x30_0000) >> 1)),
                0x40_0000..=0x40_0FFF => u16::from(self.read_palette_lo(0x40_0000, a)),
                0x40_1000..=0x40_1FFF => u16::from(self.read_palette_hi(0x40_1000, a)),
                0x60_0000 => {
                    self.drv.sync_oki_to(at, self.render_audio);
                    u16::from(self.drv.oki.read_status())
                }
                0x70_0002 => self.read_igs003(),
                0x88_8000 => self.drv.read_dips(3, self.input),
                _ => 0,
            },
            BoardMap::Xymga => match a {
                0x20_0000..=0x20_0FFF => self.read_priority_ram_u16(0x20_0000, a),
                0x30_0000..=0x3F_FFFF => u16::from(self.drv.igs011.layers_r((a - 0x30_0000) >> 1)),
                0x40_0000..=0x40_0FFF => u16::from(self.read_palette_lo(0x40_0000, a)),
                0x40_1000..=0x40_1FFF => u16::from(self.read_palette_hi(0x40_1000, a)),
                0x60_0000 => {
                    self.drv.sync_oki_to(at, self.render_audio);
                    u16::from(self.drv.oki.read_status())
                }
                0x70_0000 => self.drv.read_coin_port(self.input),
                0x70_0002 => self.drv.input_sel,
                0x70_0004 => self.drv.read_key_matrix(self.input),
                0x88_8000 => self.drv.read_dips(3, self.input),
                _ => 0,
            },
            BoardMap::Wlcc => match a {
                0x20_0000..=0x20_0FFF => self.read_priority_ram_u16(0x20_0000, a),
                0x30_0000..=0x3F_FFFF => u16::from(self.drv.igs011.layers_r((a - 0x30_0000) >> 1)),
                0x40_0000..=0x40_0FFF => u16::from(self.read_palette_lo(0x40_0000, a)),
                0x40_1000..=0x40_1FFF => u16::from(self.read_palette_hi(0x40_1000, a)),
                0x51_8800..=0x51_89FF => {
                    self.drv.prot2 = 0;
                    0
                }
                0x51_9000..=0x51_95FF => self.drv.read_prot2(),
                0x52_0000 => self.drv.read_coin_port(self.input),
                0x60_0000 => {
                    self.drv.sync_oki_to(at, self.render_audio);
                    u16::from(self.drv.oki.read_status())
                }
                0x80_0002 => self.read_igs003(),
                0xA8_8000 => self.drv.read_dips(4, self.input),
                _ => 0,
            },
            BoardMap::Lhb2 | BoardMap::Lhb3 | BoardMap::Nkishusp | BoardMap::Tygn => match a {
                0x20_0000 => {
                    self.drv.sync_oki_to(at, self.render_audio);
                    u16::from(self.drv.oki.read_status())
                }
                0x20_8000 => 0,
                0x20_8002 => self.read_igs003(),
                0x20_C000..=0x20_CFFF => self.read_priority_ram_u16(0x20_C000, a),
                0x21_0000..=0x21_0FFF => u16::from(self.read_palette_lo(0x21_0000, a)),
                0x21_1000..=0x21_1FFF => u16::from(self.read_palette_hi(0x21_1000, a)),
                0x21_4000 => self.drv.read_coin_port(self.input),
                0x30_0000..=0x3F_FFFF => u16::from(self.drv.igs011.layers_r((a - 0x30_0000) >> 1)),
                0xA8_8000 => self.drv.read_dips(3, self.input),
                _ => 0,
            },
            BoardMap::Vbowl | BoardMap::Vbowlhk => match a {
                0x20_0000..=0x20_0FFF => self.read_priority_ram_u16(0x20_0000, a),
                0x30_0000..=0x3F_FFFF => u16::from(self.drv.igs011.layers_r((a - 0x30_0000) >> 1)),
                0x40_0000..=0x40_0FFF => u16::from(self.read_palette_lo(0x40_0000, a)),
                0x40_1000..=0x40_1FFF => u16::from(self.read_palette_hi(0x40_1000, a)),
                0x50_F600..=0x50_F7FF => self.drv.read_vbowl_prot2(),
                0x52_0000 => self.drv.read_coin_port(self.input),
                0x60_0000 => {
                    self.drv.sync_ics_to(at, self.render_audio);
                    u16::from(self.drv.ics2115.read(0))
                }
                0x60_0002 => {
                    self.drv.sync_ics_to(at, self.render_audio);
                    u16::from(self.drv.ics2115.read(1))
                }
                0x60_0004 => {
                    self.drv.sync_ics_to(at, self.render_audio);
                    self.drv.ics2115.reg_read()
                }
                0x70_0000 => self.drv.vbowl_trackball[0],
                0x70_0002 => self.drv.vbowl_trackball[1],
                0x80_0002 => self.read_igs003(),
                0xA8_0000 | 0xA9_0000 | 0xA9_8000 => 0xFFFF,
                0xA8_8000 => self.drv.read_dips(4, self.input),
                _ => 0,
            },
        }
    }

    fn write_masked(&mut self, addr: u32, data: u16, mask: u16, at: u64) {
        let a = addr & 0xFF_FFFE;
        let hi_access = (mask & 0xFF00) != 0;
        let lo_access = (mask & 0x00FF) != 0;
        let hi_byte = (data >> 8) as u8;
        let lo_byte = (data & 0xFF) as u8;

        // 1. Dynamic IGS011 protection write window (umask16(0xff00): high byte / even addresses).
        if self.drv.igs011.prot_active() {
            let pbase = self.drv.igs011.prot_addr;
            if (pbase..pbase + 8).contains(&a) {
                if hi_access {
                    self.drv.igs011.prot_w(a - pbase, hi_byte);
                }
                return;
            }
        }

        let map = self.drv.profile.map;

        // 2. ROM-space protection writes.
        if a < 0x08_0000 {
            if self.drv.profile.has_igs012 && (a & 0xFE_3F80) == 0x00_1600 {
                let off = a & 0x7F;
                if hi_access {
                    self.drv.igs012.write(off, hi_byte);
                }
                if lo_access {
                    self.drv.igs012.write(off, lo_byte);
                }
                return;
            }
            match map {
                BoardMap::DrgnwrldIgs012 | BoardMap::Vbowl | BoardMap::Vbowlhk => match a {
                    0x00_D400..=0x00_D43F => {
                        self.drv.prot2 = self.drv.prot2.wrapping_sub(1);
                        return;
                    }
                    0x00_D440..=0x00_D47F => {
                        self.drv.drgnwrld_prot_swap_w();
                        return;
                    }
                    0x00_D480..=0x00_D4BF => {
                        self.drv.prot2 = 0;
                        return;
                    }
                    _ => {}
                },
                BoardMap::Lhb | BoardMap::Xymg | BoardMap::Xymga => match a {
                    0x01_0000 => {
                        if hi_access {
                            self.drv.sync_oki_to(at, self.render_audio);
                            self.drv.oki_bank = (hi_byte >> 1) & 1;
                        }
                        return;
                    }
                    0x01_0200..=0x01_03FF => {
                        self.drv.prot2 = self.drv.prot2.wrapping_add(1);
                        return;
                    }
                    0x01_0400..=0x01_05FF => {
                        self.drv.lhb_prot_swap_w();
                        return;
                    }
                    _ => {}
                },
                BoardMap::Lhb2 => match a {
                    0x02_0000..=0x02_01FF => {
                        self.drv.prot2 = self.drv.prot2.wrapping_add(1);
                        return;
                    }
                    0x02_0200..=0x02_03FF => {
                        self.drv.lhb_prot_swap_w();
                        return;
                    }
                    0x02_0600..=0x02_07FF => {
                        self.drv.prot2 = 0;
                        return;
                    }
                    _ => {}
                },
                BoardMap::Lhb3 | BoardMap::Tygn => match a {
                    0x02_1000..=0x02_11FF => {
                        self.drv.prot2 = self.drv.prot2.wrapping_add(1);
                        return;
                    }
                    0x02_1200..=0x02_13FF => {
                        self.drv.lhb_prot_swap_w();
                        return;
                    }
                    0x02_1600..=0x02_17FF => {
                        self.drv.prot2 = 0;
                        return;
                    }
                    _ => {}
                },
                BoardMap::Nkishusp => match a {
                    0x02_3000..=0x02_31FF => {
                        self.drv.prot2 = self.drv.prot2.wrapping_add(1);
                        return;
                    }
                    0x02_3200..=0x02_33FF => {
                        self.drv.lhb_prot_swap_w();
                        return;
                    }
                    0x02_3600..=0x02_37FF => {
                        self.drv.prot2 = 0;
                        return;
                    }
                    _ => {}
                },
                _ => {}
            }
            return;
        }

        // 3. Common main RAM (`0x100000..=0x103FFF`).
        if (0x10_0000..=0x10_3FFF).contains(&a) {
            let off = (a - 0x10_0000) as usize;
            if hi_access {
                self.drv.main_ram[off] = hi_byte;
            }
            if lo_access {
                self.drv.main_ram[off + 1] = lo_byte;
            }
            return;
        }

        // 4. Extra RAM (`0x1F0000..=0x1F3FFF` on `xymg`/`xymga`).
        if matches!(map, BoardMap::Xymg | BoardMap::Xymga) && (0x1F_0000..=0x1F_3FFF).contains(&a) {
            let off = (a - 0x1F_0000) as usize;
            if hi_access {
                self.drv.extra_ram[off] = hi_byte;
            }
            if lo_access {
                self.drv.extra_ram[off + 1] = lo_byte;
            }
            return;
        }

        // 5. Board-specific I/O and video writes.
        match map {
            BoardMap::Drgnwrld | BoardMap::DrgnwrldIgs012 => match a {
                0x20_0000..=0x20_0FFF => self.write_priority_ram_u16(0x20_0000, a, data, mask),
                0x40_0000..=0x40_0FFF if lo_access => self.write_palette_lo(0x40_0000, a, lo_byte),
                0x40_1000..=0x40_1FFF if lo_access => self.write_palette_hi(0x40_1000, a, lo_byte),
                0x60_0000 if lo_access => {
                    self.drv.sync_oki_to(at, self.render_audio);
                    let bank = usize::from(self.drv.oki_bank & 1);
                    let rom_len = self.drv.oki_rom.len();
                    let (start, end) = if rom_len >= 0x8_0000 {
                        (bank * 0x4_0000, (bank + 1) * 0x4_0000)
                    } else {
                        (0, rom_len)
                    };
                    self.drv.oki.write(lo_byte, &self.drv.oki_rom[start..end]);
                }
                0x70_0000 if lo_access => {
                    self.drv.sync_ym3812_to(at, self.render_audio);
                    self.drv.ym3812.write_port(0, lo_byte);
                }
                0x70_0002 if lo_access => {
                    self.drv.sync_ym3812_to(at, self.render_audio);
                    self.drv.ym3812.write_port(1, lo_byte);
                }
                0x80_0000 => {
                    self.drv.igs003_reg = (self.drv.igs003_reg & !mask) | (data & mask);
                }
                0x80_0002 => self.write_igs003(data, mask, at),
                0x90_2000..=0x90_2FFF if map == BoardMap::DrgnwrldIgs012 => {
                    self.drv.igs012.reset();
                }
                0xA2_0000 => {
                    self.drv.igs011.priority = (self.drv.igs011.priority & !mask) | (data & mask);
                }
                0xA4_0000 => {
                    self.drv.dips_sel = (self.drv.dips_sel & !mask) | (data & mask);
                }
                0xA5_0000 => self.drv.igs011.prot_addr_w(data),
                0xA5_8000..=0xA5_CFFF => {
                    self.drv.igs011.write_blitter_reg(a - 0xA5_8000, data, mask)
                }
                _ => {}
            },
            BoardMap::Lhb => match a {
                0x20_0000..=0x20_0FFF => self.write_priority_ram_u16(0x20_0000, a, data, mask),
                0x30_0000..=0x3F_FFFF if lo_access => {
                    self.drv.igs011.layers_w((a - 0x30_0000) >> 1, lo_byte);
                }
                0x40_0000..=0x40_0FFF if lo_access => self.write_palette_lo(0x40_0000, a, lo_byte),
                0x40_1000..=0x40_1FFF if lo_access => self.write_palette_hi(0x40_1000, a, lo_byte),
                0x60_0000 if lo_access => {
                    self.drv.sync_oki_to(at, self.render_audio);
                    let bank = usize::from(self.drv.oki_bank & 1);
                    let rom_len = self.drv.oki_rom.len();
                    let (start, end) = if rom_len >= 0x8_0000 {
                        (bank * 0x4_0000, (bank + 1) * 0x4_0000)
                    } else {
                        (0, rom_len)
                    };
                    self.drv.oki.write(lo_byte, &self.drv.oki_rom[start..end]);
                }
                0x70_0002 => {
                    self.drv.input_sel = (self.drv.input_sel & !mask) | (data & mask);
                    if lo_access {
                        self.drv.hopper_motor = (lo_byte & 0x80) != 0;
                    }
                }
                0x82_0000 => {
                    self.drv.igs011.priority = (self.drv.igs011.priority & !mask) | (data & mask);
                }
                0x83_8000 => {
                    self.drv.lhb_irq_enable = (self.drv.lhb_irq_enable & !mask) | (data & mask);
                }
                0x84_0000 => {
                    self.drv.dips_sel = (self.drv.dips_sel & !mask) | (data & mask);
                }
                0x85_0000 => self.drv.igs011.prot_addr_w(data),
                0x85_8000..=0x85_CFFF => {
                    self.drv.igs011.write_blitter_reg(a - 0x85_8000, data, mask)
                }
                _ => {}
            },
            BoardMap::Xymg | BoardMap::Xymga => match a {
                0x20_0000..=0x20_0FFF => self.write_priority_ram_u16(0x20_0000, a, data, mask),
                0x30_0000..=0x3F_FFFF if lo_access => {
                    self.drv.igs011.layers_w((a - 0x30_0000) >> 1, lo_byte);
                }
                0x40_0000..=0x40_0FFF if lo_access => self.write_palette_lo(0x40_0000, a, lo_byte),
                0x40_1000..=0x40_1FFF if lo_access => self.write_palette_hi(0x40_1000, a, lo_byte),
                0x60_0000 if lo_access => {
                    self.drv.sync_oki_to(at, self.render_audio);
                    let bank = usize::from(self.drv.oki_bank & 1);
                    let rom_len = self.drv.oki_rom.len();
                    let (start, end) = if rom_len >= 0x8_0000 {
                        (bank * 0x4_0000, (bank + 1) * 0x4_0000)
                    } else {
                        (0, rom_len)
                    };
                    self.drv.oki.write(lo_byte, &self.drv.oki_rom[start..end]);
                }
                0x70_0000 if map == BoardMap::Xymg => {
                    self.drv.igs003_reg = (self.drv.igs003_reg & !mask) | (data & mask);
                }
                0x70_0002 if map == BoardMap::Xymg => self.write_igs003(data, mask, at),
                0x70_0002 if map == BoardMap::Xymga => {
                    self.drv.input_sel = (self.drv.input_sel & !mask) | (data & mask);
                    if lo_access {
                        self.drv.hopper_motor = (lo_byte & 0x80) != 0;
                    }
                }
                0x82_0000 => {
                    self.drv.igs011.priority = (self.drv.igs011.priority & !mask) | (data & mask);
                }
                0x84_0000 => {
                    self.drv.dips_sel = (self.drv.dips_sel & !mask) | (data & mask);
                }
                0x85_0000 => self.drv.igs011.prot_addr_w(data),
                0x85_8000..=0x85_CFFF => {
                    self.drv.igs011.write_blitter_reg(a - 0x85_8000, data, mask)
                }
                _ => {}
            },
            BoardMap::Wlcc => match a {
                0x20_0000..=0x20_0FFF => self.write_priority_ram_u16(0x20_0000, a, data, mask),
                0x30_0000..=0x3F_FFFF if lo_access => {
                    self.drv.igs011.layers_w((a - 0x30_0000) >> 1, lo_byte);
                }
                0x40_0000..=0x40_0FFF if lo_access => self.write_palette_lo(0x40_0000, a, lo_byte),
                0x40_1000..=0x40_1FFF if lo_access => self.write_palette_hi(0x40_1000, a, lo_byte),
                0x51_8000..=0x51_81FF => {
                    self.drv.prot2 = self.drv.prot2.wrapping_add(1);
                }
                0x51_8200..=0x51_83FF => self.drv.wlcc_prot_swap_w(),
                0x60_0000 if lo_access => {
                    self.drv.sync_oki_to(at, self.render_audio);
                    let bank = usize::from(self.drv.oki_bank & 1);
                    let rom_len = self.drv.oki_rom.len();
                    let (start, end) = if rom_len >= 0x8_0000 {
                        (bank * 0x4_0000, (bank + 1) * 0x4_0000)
                    } else {
                        (0, rom_len)
                    };
                    self.drv.oki.write(lo_byte, &self.drv.oki_rom[start..end]);
                }
                0x80_0000 => {
                    self.drv.igs003_reg = (self.drv.igs003_reg & !mask) | (data & mask);
                }
                0x80_0002 => self.write_igs003(data, mask, at),
                0xA2_0000 => {
                    self.drv.igs011.priority = (self.drv.igs011.priority & !mask) | (data & mask);
                }
                0xA4_0000 => {
                    self.drv.dips_sel = (self.drv.dips_sel & !mask) | (data & mask);
                }
                0xA5_0000 => self.drv.igs011.prot_addr_w(data),
                0xA5_8000..=0xA5_CFFF => {
                    self.drv.igs011.write_blitter_reg(a - 0xA5_8000, data, mask)
                }
                _ => {}
            },
            BoardMap::Lhb2 | BoardMap::Lhb3 | BoardMap::Nkishusp | BoardMap::Tygn => match a {
                0x20_0000 if lo_access => {
                    self.drv.sync_oki_to(at, self.render_audio);
                    let bank = usize::from(self.drv.oki_bank & 1);
                    let rom_len = self.drv.oki_rom.len();
                    let (start, end) = if rom_len >= 0x8_0000 {
                        (bank * 0x4_0000, (bank + 1) * 0x4_0000)
                    } else {
                        (0, rom_len)
                    };
                    self.drv.oki.write(lo_byte, &self.drv.oki_rom[start..end]);
                }
                0x20_4000 if lo_access => {
                    let tick = Igs011Driver::opll_tick_for_cycle(at);
                    self.drv.ym2413.write_address(lo_byte, tick);
                }
                0x20_4002 if lo_access => {
                    let tick = Igs011Driver::opll_tick_for_cycle(at);
                    self.drv.ym2413.write_data(lo_byte, tick);
                }
                0x20_8000 => {
                    self.drv.igs003_reg = (self.drv.igs003_reg & !mask) | (data & mask);
                }
                0x20_8002 => self.write_igs003(data, mask, at),
                0x20_C000..=0x20_CFFF => self.write_priority_ram_u16(0x20_C000, a, data, mask),
                0x21_0000..=0x21_0FFF if lo_access => self.write_palette_lo(0x21_0000, a, lo_byte),
                0x21_1000..=0x21_1FFF if lo_access => self.write_palette_hi(0x21_1000, a, lo_byte),
                0x30_0000..=0x3F_FFFF if lo_access => {
                    self.drv.igs011.layers_w((a - 0x30_0000) >> 1, lo_byte);
                }
                0xA2_0000 => {
                    self.drv.igs011.priority = (self.drv.igs011.priority & !mask) | (data & mask);
                }
                0xA3_8000 if map != BoardMap::Lhb2 => {
                    self.drv.lhb_irq_enable = (self.drv.lhb_irq_enable & !mask) | (data & mask);
                }
                0xA4_0000 => {
                    self.drv.dips_sel = (self.drv.dips_sel & !mask) | (data & mask);
                }
                0xA5_0000 => self.drv.igs011.prot_addr_w(data),
                0xA5_8000..=0xA5_CFFF => {
                    self.drv.igs011.write_blitter_reg(a - 0xA5_8000, data, mask)
                }
                _ => {}
            },
            BoardMap::Vbowl | BoardMap::Vbowlhk => match a {
                0x20_0000..=0x20_0FFF => self.write_priority_ram_u16(0x20_0000, a, data, mask),
                0x30_0000..=0x3F_FFFF if lo_access => {
                    self.drv.igs011.layers_w((a - 0x30_0000) >> 1, lo_byte);
                }
                0x40_0000..=0x40_0FFF if lo_access => self.write_palette_lo(0x40_0000, a, lo_byte),
                0x40_1000..=0x40_1FFF if lo_access => self.write_palette_hi(0x40_1000, a, lo_byte),
                0x50_F000..=0x50_F1FF => {
                    self.drv.prot2 = self.drv.prot2.wrapping_sub(1);
                }
                0x50_F200..=0x50_F3FF => self.drv.vbowl_prot_swap_w(),
                0x50_F400..=0x50_F5FF => {
                    self.drv.prot2 = 0;
                }
                0x60_0000 if lo_access => {
                    self.drv.sync_ics_to(at, self.render_audio);
                    self.drv.ics2115.write(0, lo_byte);
                }
                0x60_0002 if lo_access => {
                    self.drv.sync_ics_to(at, self.render_audio);
                    self.drv.ics2115.write(1, lo_byte);
                }
                0x60_0004 => {
                    self.drv.sync_ics_to(at, self.render_audio);
                    self.drv.ics2115.reg_write(data, mask);
                }
                0x70_0000 => {
                    self.drv.vbowl_trackball[0] =
                        (self.drv.vbowl_trackball[0] & !mask) | (data & mask);
                }
                0x70_0002 => {
                    self.drv.vbowl_trackball[1] =
                        (self.drv.vbowl_trackball[1] & !mask) | (data & mask);
                }
                0x70_0004 if lo_access => {
                    self.drv.igs011.blitter_pen_hi = lo_byte & 0x07;
                }
                0x80_0000 => {
                    self.drv.igs003_reg = (self.drv.igs003_reg & !mask) | (data & mask);
                }
                0x80_0002 => self.write_igs003(data, mask, at),
                0x90_2000..=0x90_2FFF => self.drv.igs012.reset(),
                0xA0_0000 | 0xA0_8000 | 0xA1_0000 | 0xA1_8000 => {}
                0xA2_0000 => {
                    self.drv.igs011.priority = (self.drv.igs011.priority & !mask) | (data & mask);
                }
                0xA4_0000 => {
                    self.drv.dips_sel = (self.drv.dips_sel & !mask) | (data & mask);
                }
                0xA4_8000 => self.drv.igs011.prot_addr_w(data),
                0xA5_8000..=0xA5_CFFF => {
                    self.drv.igs011.write_blitter_reg(a - 0xA5_8000, data, mask)
                }
                _ => {}
            },
        }
    }
}

impl M68kBus for Igs011Bus<'_> {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        // Fast path for plain ROM and work RAM byte reads.
        if (0x10_0000..=0x10_3FFF).contains(&a) {
            return self.drv.main_ram[(a - 0x10_0000) as usize];
        }
        // Special-case ICS2115 16-bit data port byte reads to avoid double-clearing IRQV.
        if matches!(self.drv.profile.map, BoardMap::Vbowl | BoardMap::Vbowlhk)
            && (0x60_0004..=0x60_0005).contains(&a)
        {
            self.drv.sync_ics_to(at, self.render_audio);
            return if (a & 1) == 0 { self.drv.ics2115.read(3) } else { self.drv.ics2115.read(2) };
        }
        let word = self.read_word_mapped(a, at);
        if (a & 1) == 0 { (word >> 8) as u8 } else { (word & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0xFF_FFFE;
        if (0x10_0000..=0x10_3FFF).contains(&a) {
            let off = (a - 0x10_0000) as usize;
            return u16::from_be_bytes([self.drv.main_ram[off], self.drv.main_ram[off + 1]]);
        }
        self.read_word_mapped(a, at)
    }

    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        let a = addr & 0xFF_FFFF;
        if (0x10_0000..=0x10_3FFF).contains(&a) {
            self.drv.main_ram[(a - 0x10_0000) as usize] = val;
            return;
        }
        if (a & 1) == 0 {
            self.write_masked(a, u16::from(val) << 8, 0xFF00, at);
        } else {
            self.write_masked(a & !1, u16::from(val), 0x00FF, at);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        let a = addr & 0xFF_FFFE;
        if (0x10_0000..=0x10_3FFF).contains(&a) {
            let off = (a - 0x10_0000) as usize;
            let [hi, lo] = val.to_be_bytes();
            self.drv.main_ram[off] = hi;
            self.drv.main_ram[off + 1] = lo;
            return;
        }
        self.write_masked(a, val, 0xFFFF, at);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        self.drv.highest_pending_irq()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.drv.pending_irqs != 0 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if (1..=7).contains(&level) {
            self.drv.pending_irqs &= !(1 << level);
        }
        None
    }

    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        let a = addr & 0xFF_FFFE;
        a == 0x83_8000 || a == 0xA3_8000
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0xFF_FFFE;
        if (0x10_0000..=0x10_3FFF).contains(&a) {
            return true;
        }
        if matches!(self.drv.profile.map, BoardMap::Xymg | BoardMap::Xymga)
            && (0x1F_0000..=0x1F_3FFF).contains(&a)
        {
            return true;
        }
        false
    }
}

impl ArcadeDriver for Igs011Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let sound_str = match self.profile.sound {
            SoundConfig::OkiOnly => "OKIM6295",
            SoundConfig::OkiYm3812 => "OKIM6295 + YM3812",
            SoundConfig::OkiYm2413 => "OKIM6295 + YM2413",
            SoundConfig::Ics2115 => "ICS2115 WaveFront",
        };
        if self.profile.has_igs012 {
            format!("68000 @ 7.33 MHz, IGS011, IGS012, {sound_str}")
        } else {
            format!("68000 @ 7.33 MHz, IGS011, {sound_str}")
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.oki_buf.clear();
        self.ym3812_buf.clear();
        self.ics_buf.clear();
        self.step_hopper();

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let num = CPU_CLOCK_HZ * speed_pct + self.frame_cycle_rem;
        let frame_cycles = num / 6_000;
        self.frame_cycle_rem = num % 6_000;

        let frame_start = self.cpu.cycles();
        let frame_end = frame_start + frame_cycles;
        let vblank_cycle = frame_start + (frame_cycles * SCREEN_VVIS) / SCREEN_VTOTAL;

        // Build sorted list of timed events in this frame (1..=4 timer ticks + 1 VBlank).
        let ticks = usize::from(self.profile.timer_ticks_per_frame.max(1));
        let mut events: [(u64, u8); 6] = [(u64::MAX, 0); 6];
        let mut count = 0usize;
        for t in 1..=ticks {
            let cyc = frame_start + (frame_cycles * (t as u64)) / (ticks as u64);
            events[count] = (cyc, 1); // 1 = timer IRQ
            count += 1;
        }
        events[count] = (vblank_cycle, 2); // 2 = VBlank
        count += 1;
        events[..count].sort_unstable_by_key(|&(cyc, kind)| (cyc, kind));

        for &(target, kind) in &events[..count] {
            if self.cpu.cycles() < target {
                let mut bus = Igs011Bus { drv: self, input, render_audio };
                let mut cpu = std::mem::take(&mut bus.drv.cpu);
                cpu.run(&mut bus, target);
                bus.drv.cpu = cpu;
            }
            if kind == 1 {
                if !self.profile.irq_gated_by_lhb_enable || self.lhb_irq_enable != 0 {
                    self.raise_irq(self.profile.timer_irq_level);
                }
            } else {
                self.update_vbowl_trackball(input);
                if !self.profile.irq_gated_by_lhb_enable || self.lhb_irq_enable != 0 {
                    self.raise_irq(6);
                }
            }
        }

        if self.cpu.cycles() < frame_end {
            let mut bus = Igs011Bus { drv: self, input, render_audio };
            let mut cpu = std::mem::take(&mut bus.drv.cpu);
            cpu.run(&mut bus, frame_end);
            bus.drv.cpu = cpu;
        }

        let end_cycle = self.cpu.cycles();
        self.sync_oki_to(end_cycle, render_audio);
        self.sync_ym3812_to(end_cycle, render_audio);
        self.sync_ics_to(end_cycle, render_audio);
        if self.profile.sound == SoundConfig::OkiYm2413 {
            let tick = Self::opll_tick_for_cycle(end_cycle);
            self.ym2413.run_to(tick);
        }

        if render_video {
            self.igs011.render_frame(&self.palette_rgba, &mut self.framebuffer);
        }

        if render_audio {
            self.mixer.begin_frame(AUDIO_FRAMES_PER_VIDEO_FRAME);
            match self.profile.sound {
                SoundConfig::OkiOnly => {
                    self.mixer.mix_resampled_mono(&self.oki_buf, route(1.0, MSM6295));
                }
                SoundConfig::OkiYm3812 => {
                    self.mixer.mix_resampled_mono(&self.oki_buf, route(0.95, MSM6295));
                    self.mixer.mix_resampled_mono(&self.ym3812_buf, route(1.9, OPL));
                }
                SoundConfig::OkiYm2413 => {
                    self.mixer.mix_resampled_mono(&self.oki_buf, route(0.95, MSM6295));
                    self.mixer.mix_resampled_mono(self.ym2413.samples(), route(1.9, YM2413));
                }
                SoundConfig::Ics2115 => {
                    self.mixer.mix_resampled_stereo(&self.ics_buf, route(0.375, ICS2115));
                }
            }
            self.mixer.finish_frame(false);
        }

        if self.profile.sound == SoundConfig::OkiYm2413 {
            self.ym2413.clear();
        }
    }

    fn reset(&mut self) {
        // Preserve NVRAM across reset; clear volatile RAM.
        if self.profile.extra_ram_is_nvram {
            self.main_ram.fill(0);
        } else {
            self.extra_ram.fill(0);
        }
        self.igs011.reset();
        self.igs012.reset();
        self.palette_lo.fill(0);
        self.palette_hi.fill(0);
        self.rebuild_palette_cache();
        self.framebuffer.fill(0);

        self.dips_sel = 0;
        self.prot2 = 0;
        self.igs003_reg = 0;
        self.igs003_prot_hold = 0;
        self.igs003_prot_x = 0;
        self.igs003_prot_y = 0;
        self.igs003_prot_z = 0;
        self.igs003_prot_h1 = 0;
        self.igs003_prot_h2 = 0;
        self.input_sel = 0;
        self.lhb_irq_enable = 0;
        self.oki_bank = 0;

        self.hopper_motor = false;
        self.hopper_counter = 0;
        self.hopper_line = false;

        self.vbowl_trackball = [0; 2];
        self.trackball_count = [0; 2];
        self.trackball_accum_x = 0.0;
        self.trackball_accum_y = 0.0;

        self.pending_irqs = 0;
        self.frame_cycle_rem = 0;

        self.oki.reset();
        self.oki_last_cycle = 0;
        self.oki_cycle_rem = 0;
        self.oki_buf.clear();

        self.ym3812.reset();
        self.ym3812_last_cycle = 0;
        self.ym3812_clock_rem = 0;
        self.ym3812_buf.clear();

        self.ym2413 = Opll::new(&YM2413_PATCHES);

        self.ics2115.reset();
        self.ics_last_cycle = 0;
        self.ics_clock_rem = 0;
        self.ics_buf.clear();

        self.mixer.reset();

        let idle_input = FrameInput::default();
        let mut cpu = M68kCpu::new();
        {
            let mut bus = Igs011Bus { drv: self, input: &idle_input, render_audio: false };
            cpu.reset(&mut bus);
        }
        self.cpu = cpu;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: &self.framebuffer }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"I011", 1, |io, _| {
            self.cpu.state(io);
            io.bytes(&mut self.main_ram);
            io.bytes(&mut self.extra_ram);
            self.igs011.state(io);
            self.igs012.state(io);
            io.bytes(&mut self.palette_lo);
            io.bytes(&mut self.palette_hi);

            self.dips_sel.state(io);
            self.prot2.state(io);
            self.igs003_reg.state(io);
            self.igs003_prot_hold.state(io);
            self.igs003_prot_x.state(io);
            self.igs003_prot_y.state(io);
            self.igs003_prot_z.state(io);
            self.igs003_prot_h1.state(io);
            self.igs003_prot_h2.state(io);
            self.input_sel.state(io);
            self.lhb_irq_enable.state(io);
            self.oki_bank.state(io);

            self.hopper_motor.state(io);
            self.hopper_counter.state(io);
            self.hopper_line.state(io);

            self.vbowl_trackball.state(io);
            self.trackball_count.state(io);
            let mut ax_bits = self.trackball_accum_x.to_bits();
            let mut ay_bits = self.trackball_accum_y.to_bits();
            ax_bits.state(io);
            ay_bits.state(io);
            if io.loading() {
                self.trackball_accum_x = f32::from_bits(ax_bits);
                self.trackball_accum_y = f32::from_bits(ay_bits);
            }

            self.pending_irqs.state(io);
            self.frame_cycle_rem.state(io);

            self.oki.state(io);
            self.oki_last_cycle.state(io);
            self.oki_cycle_rem.state(io);

            self.ym3812.state(io);
            self.ym3812_last_cycle.state(io);
            let mut ym_rem_lo = self.ym3812_clock_rem as u64;
            let mut ym_rem_hi = (self.ym3812_clock_rem >> 64) as u64;
            ym_rem_lo.state(io);
            ym_rem_hi.state(io);
            if io.loading() {
                self.ym3812_clock_rem = (u128::from(ym_rem_hi) << 64) | u128::from(ym_rem_lo);
            }

            self.ym2413.state(io);

            self.ics2115.state(io);
            self.ics_last_cycle.state(io);
            let mut ics_rem_lo = self.ics_clock_rem as u64;
            let mut ics_rem_hi = (self.ics_clock_rem >> 64) as u64;
            ics_rem_lo.state(io);
            ics_rem_hi.state(io);
            if io.loading() {
                self.ics_clock_rem = (u128::from(ics_rem_hi) << 64) | u128::from(ics_rem_lo);
            }

            self.mixer.state(io);
            self.config.free_play.state(io);
            self.config.difficulty.state(io);
            self.config.cpu_speed_percent.state(io);
            self.config.analog_sensitivity_pct.state(io);

            if io.loading() {
                self.rebuild_palette_cache();
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        if self.profile.extra_ram_is_nvram { Some(&self.extra_ram) } else { Some(&self.main_ram) }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let dst =
            if self.profile.extra_ram_is_nvram { &mut self.extra_ram } else { &mut self.main_ram };
        let len = dst.len().min(data.len());
        dst[..len].copy_from_slice(&data[..len]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main_ram)
    }
}

/// Instantiates an IGS011 arcade board driver for the validated ROM set.
///
/// # Errors
/// Returns an error if `rom_set.desc.shortname` is not a supported IGS011 set
/// or if any required ROM region (`"maincpu"`, `"igs011"`, `"oki"` / `"ics"`)
/// is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let profile = profile_for_set(rom_set.desc.shortname)
        .ok_or_else(|| format!("unsupported IGS011 ROM set '{}'", rom_set.desc.shortname))?;

    // Main 68000 ROM: handle overdumped 1 MiB `ROM_CONTINUE(0, 0x80000)` (`wlcc`).
    let raw_main = rom_set.require_region("maincpu")?;
    let mut main_rom = if raw_main.len() >= 0x10_0000 {
        raw_main[0x8_0000..0x10_0000].to_vec()
    } else {
        raw_main.to_vec()
    };
    decrypt_main_rom(&mut main_rom, profile.decrypt);
    apply_rom_patches(&mut main_rom, profile.patch);

    // IGS011 blitter graphics ROMs (`igs011` + optional 5th-bit `igs011:gfx_hi`).
    let mut gfx_rom = rom_set.require_region("igs011")?.to_vec();
    let mut gfx_hi_rom = rom_set.region("igs011:gfx_hi").map_or_else(Vec::new, <[u8]>::to_vec);
    prepare_gfx_roms(&mut gfx_rom, &mut gfx_hi_rom, profile.gfx_prep);

    // Audio ROMs: OKIM6295 (slice overdumped 1 MiB `ROM_CONTINUE` to 512 KiB) or ICS2115 (mirror 1 MiB x4).
    let (oki_rom, ics_rom) = match profile.sound {
        SoundConfig::Ics2115 => {
            let raw_ics = rom_set.require_region("ics")?;
            let mut ics = vec![0u8; 0x40_0000];
            let base_len = raw_ics.len().min(0x10_0000);
            for mirror in 0..4 {
                let dst = mirror * 0x10_0000;
                ics[dst..dst + base_len].copy_from_slice(&raw_ics[..base_len]);
            }
            (Vec::new(), ics)
        }
        _ => {
            let raw_oki = rom_set.require_region("oki")?;
            let oki = if raw_oki.len() >= 0x10_0000 {
                raw_oki[0x8_0000..0x10_0000].to_vec()
            } else {
                raw_oki.to_vec()
            };
            (oki, Vec::new())
        }
    };

    Ok(Box::new(Igs011Driver::new(
        rom_set.desc,
        profile,
        *config,
        LoadedIgs011Roms { main_rom, gfx_rom, gfx_hi_rom, oki_rom, ics_rom },
    )))
}

// ============================================================================
// Static ROM Manifests (All 24 Sets: 5 Parents, 19 Clones)
// ============================================================================

const fn rom_entry(
    name: &'static str,
    size: usize,
    crc32: u32,
    offset: usize,
    flags: RomFlags,
) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags }
}

const fn rom_region(
    name: &'static str,
    total_size: usize,
    fill_byte: u8,
    entries: &'static [RomEntry],
) -> RomRegionDesc {
    RomRegionDesc { name, total_size, fill_byte, entries }
}

static DRGNWRLD_PLDS: &[RomEntry] = &[
    rom_entry("ccdu15.u15", 0x2E5, 0xA15F_CE69, 0x0, RomFlags::NONE),
    rom_entry("ccdu45.u45", 0x2E5, 0xA15F_CE69, 0x0, RomFlags::NONE),
];

// ---- 1. Dragon World family (9 sets: drgnwrld + 8 clones) ----

static REGIONS_DRGNWRLD: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("chinadr-v0400.u3", 0x8_0000, 0xA6DA_A2B8, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region(
        "igs011",
        0x40_0000,
        0,
        &[rom_entry("igs-d0301.u39", 0x40_0000, 0x78AB_45D9, 0x0, RomFlags::NONE)],
    ),
    rom_region(
        "oki",
        0x4_0000,
        0,
        &[rom_entry("igs-s0302.u43", 0x4_0000, 0xFDE6_3CE1, 0x0, RomFlags::NONE)],
    ),
];

static ROM_DRGNWRLD: RomSetDesc = RomSetDesc {
    shortname: "drgnwrld",
    parent: None,
    bios: None,
    description: "Dragon World (World, V040O)",
    year: "1997",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DRGNWRLD,
};

static REGIONS_DRGNWRLDV40K: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("v-040k.u3", 0x8_0000, 0x3974_04EF, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region(
        "igs011",
        0x40_0000,
        0,
        &[rom_entry("igs-d0301.u39", 0x40_0000, 0x78AB_45D9, 0x0, RomFlags::NONE)],
    ),
    rom_region(
        "oki",
        0x4_0000,
        0,
        &[rom_entry("igs-s0302.u43", 0x4_0000, 0xFDE6_3CE1, 0x0, RomFlags::NONE)],
    ),
    rom_region("plds", 0x4_0000, 0, DRGNWRLD_PLDS),
];

static ROM_DRGNWRLDV40K: RomSetDesc = RomSetDesc {
    shortname: "drgnwrldv40k",
    parent: Some("drgnwrld"),
    bios: None,
    description: "Dongbang Jiju (Korea, V040K)",
    year: "1995",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DRGNWRLDV40K,
};

static REGIONS_DRGNWRLDV30: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("chinadr-v0300.u3", 0x8_0000, 0x5AC2_43E5, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region(
        "igs011",
        0x40_0000,
        0,
        &[rom_entry("igs-d0301.u39", 0x40_0000, 0x78AB_45D9, 0x0, RomFlags::NONE)],
    ),
    rom_region(
        "oki",
        0x4_0000,
        0,
        &[rom_entry("igs-s0302.u43", 0x4_0000, 0xFDE6_3CE1, 0x0, RomFlags::NONE)],
    ),
];

static ROM_DRGNWRLDV30: RomSetDesc = RomSetDesc {
    shortname: "drgnwrldv30",
    parent: Some("drgnwrld"),
    bios: None,
    description: "Dragon World (World, V030O)",
    year: "1995",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DRGNWRLDV30,
};

static REGIONS_DRGNWRLDV21: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("china-dr-v-0210.u3", 0x8_0000, 0x60C2_B018, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region(
        "igs011",
        0x40_0000,
        0,
        &[rom_entry("igs-d0301.u39", 0x40_0000, 0x78AB_45D9, 0x0, RomFlags::NONE)],
    ),
    rom_region(
        "oki",
        0x4_0000,
        0,
        &[rom_entry("china-dr-sp.u43", 0x4_0000, 0xFDE6_3CE1, 0x0, RomFlags::NONE)],
    ),
];

static ROM_DRGNWRLDV21: RomSetDesc = RomSetDesc {
    shortname: "drgnwrldv21",
    parent: Some("drgnwrld"),
    bios: None,
    description: "Dragon World (World, V021O)",
    year: "1995",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DRGNWRLDV21,
};

static REGIONS_DRGNWRLDV21J: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("v-021j", 0x8_0000, 0x2F87_F6E4, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region(
        "igs011",
        0x42_0000,
        0,
        &[
            rom_entry("igs-d0301.u39", 0x40_0000, 0x78AB_45D9, 0x0, RomFlags::NONE),
            rom_entry("cg", 0x2_0000, 0x2DDA_0BE3, 0x40_0000, RomFlags::NONE),
        ],
    ),
    rom_region(
        "oki",
        0x4_0000,
        0,
        &[rom_entry("igs-s0302.u43", 0x4_0000, 0xFDE6_3CE1, 0x0, RomFlags::NONE)],
    ),
];

static ROM_DRGNWRLDV21J: RomSetDesc = RomSetDesc {
    shortname: "drgnwrldv21j",
    parent: Some("drgnwrld"),
    bios: None,
    description: "Chuugokuryuu (Japan, V021J)",
    year: "1995",
    manufacturer: "IGS / Alta",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DRGNWRLDV21J,
};

static REGIONS_DRGNWRLDV20J: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("china_jp.v20", 0x8_0000, 0x9E01_8D1A, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region(
        "igs011",
        0x42_0000,
        0,
        &[
            rom_entry("igs-d0301.u39", 0x40_0000, 0x78AB_45D9, 0x0, RomFlags::NONE),
            rom_entry("china.u44", 0x2_0000, 0x1054_9746, 0x40_0000, RomFlags::NONE),
        ],
    ),
    rom_region(
        "oki",
        0x4_0000,
        0,
        &[rom_entry("igs-s0302.u43", 0x4_0000, 0xFDE6_3CE1, 0x0, RomFlags::NONE)],
    ),
];

static ROM_DRGNWRLDV20J: RomSetDesc = RomSetDesc {
    shortname: "drgnwrldv20j",
    parent: Some("drgnwrld"),
    bios: None,
    description: "Chuugokuryuu (Japan, V020J)",
    year: "1995",
    manufacturer: "IGS / Alta",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DRGNWRLDV20J,
};

static REGIONS_DRGNWRLDV11H: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("c_drgn_hk.u3", 0x8_0000, 0x1820_37CE, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region(
        "igs011",
        0x40_0000,
        0,
        &[rom_entry("igs-d0301.u39", 0x40_0000, 0x78AB_45D9, 0x0, RomFlags::NONE)],
    ),
    rom_region(
        "oki",
        0x4_0000,
        0,
        &[rom_entry("igs-s0302.u43", 0x4_0000, 0xFDE6_3CE1, 0x0, RomFlags::NONE)],
    ),
];

static ROM_DRGNWRLDV11H: RomSetDesc = RomSetDesc {
    shortname: "drgnwrldv11h",
    parent: Some("drgnwrld"),
    bios: None,
    description: "Dung Fong Zi Zyu (Hong Kong, V011H, set 1)",
    year: "1995",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DRGNWRLDV11H,
};

static REGIONS_DRGNWRLDV11HA: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("u3", 0x8_0000, 0xB681_13C4, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region(
        "igs011",
        0x40_0000,
        0,
        &[rom_entry("igs-d0301.u39", 0x40_0000, 0x78AB_45D9, 0x0, RomFlags::NONE)],
    ),
    rom_region(
        "oki",
        0x4_0000,
        0,
        &[rom_entry("china-dr-sp.u43", 0x4_0000, 0xFDE6_3CE1, 0x0, RomFlags::NONE)],
    ),
];

static ROM_DRGNWRLDV11HA: RomSetDesc = RomSetDesc {
    shortname: "drgnwrldv11ha",
    parent: Some("drgnwrld"),
    bios: None,
    description: "Dung Fong Zi Zyu (Hong Kong, V011H, set 2)",
    year: "1995",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DRGNWRLDV11HA,
};

static REGIONS_DRGNWRLDV10C: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("igs-d0303.u3", 0x8_0000, 0x3B3C_29BB, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region(
        "igs011",
        0x40_0000,
        0,
        &[rom_entry("igs-d0301.u39", 0x40_0000, 0x78AB_45D9, 0x0, RomFlags::NONE)],
    ),
    rom_region(
        "oki",
        0x4_0000,
        0,
        &[rom_entry("igs-s0302.u43", 0x4_0000, 0xFDE6_3CE1, 0x0, RomFlags::NONE)],
    ),
    rom_region("plds", 0x4_0000, 0, DRGNWRLD_PLDS),
];

static ROM_DRGNWRLDV10C: RomSetDesc = RomSetDesc {
    shortname: "drgnwrldv10c",
    parent: Some("drgnwrld"),
    bios: None,
    description: "Zhongguo Long (China, V010C)",
    year: "1995",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DRGNWRLDV10C,
};

// ---- 2. Long Hu Bang family (4 sets: lhb + 3 clones) ----

static REGIONS_LHB: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("v305j-409", 0x8_0000, 0x701D_E8EF, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region(
        "igs011",
        0x20_0000,
        0,
        &[rom_entry("m0201-ig.160", 0x20_0000, 0xEC54_452C, 0x0, RomFlags::NONE)],
    ),
    rom_region(
        "oki",
        0x10_0000,
        0,
        &[rom_entry("m0202.snd", 0x10_0000, 0x2209_49AA, 0x0, RomFlags::NONE)],
    ),
];

static ROM_LHB: RomSetDesc = RomSetDesc {
    shortname: "lhb",
    parent: None,
    bios: None,
    description: "Long Hu Bang (China, V035C)",
    year: "1995",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 1,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_LHB,
};

static REGIONS_LHBV33C: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("maj_v-033c.u30", 0x8_0000, 0x02A0_B716, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region(
        "igs011",
        0x20_0000,
        0,
        &[rom_entry("igs_m0201.u15", 0x20_0000, 0xEC54_452C, 0x0, RomFlags::NONE)],
    ),
    rom_region(
        "oki",
        0x8_0000,
        0,
        &[rom_entry("igs_m0202.u39", 0x8_0000, 0x106A_C5F7, 0x0, RomFlags::NONE)],
    ),
];

static ROM_LHBV33C: RomSetDesc = RomSetDesc {
    shortname: "lhbv33c",
    parent: Some("lhb"),
    bios: None,
    description: "Long Hu Bang (China, V033C)",
    year: "1995",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 1,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_LHBV33C,
};

static REGIONS_DBC: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("maj-h_v027h.u30", 0x8_0000, 0x5D5C_CD5B, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region(
        "igs011",
        0x28_0000,
        0,
        &[
            rom_entry("igs_m0201.u15", 0x20_0000, 0xEC54_452C, 0x0, RomFlags::NONE),
            rom_entry("maj-h_cg.u8", 0x8_0000, 0xEE45_CC46, 0x20_0000, RomFlags::NONE),
        ],
    ),
    rom_region(
        "oki",
        0x8_0000,
        0,
        &[rom_entry("igs_m0202.u39", 0x8_0000, 0x106A_C5F7, 0x0, RomFlags::NONE)],
    ),
];

static ROM_DBC: RomSetDesc = RomSetDesc {
    shortname: "dbc",
    parent: Some("lhb"),
    bios: None,
    description: "Daai Baan Sing (Hong Kong, V027H)",
    year: "1995",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 1,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DBC,
};

static REGIONS_RYUKOBOU: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("maj_v030j.u30", 0x8_0000, 0x186F_2B4E, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region(
        "igs011",
        0x28_0000,
        0,
        &[
            rom_entry("igs_m0201.u15", 0x20_0000, 0xEC54_452C, 0x0, RomFlags::NONE),
            rom_entry("maj-j_cg.u8", 0x8_0000, 0x3C8D_E5D1, 0x20_0000, RomFlags::NONE),
        ],
    ),
    rom_region(
        "oki",
        0x8_0000,
        0,
        &[rom_entry("maj-j_sp.u39", 0x8_0000, 0x82F6_70F3, 0x0, RomFlags::NONE)],
    ),
];

static ROM_RYUKOBOU: RomSetDesc = RomSetDesc {
    shortname: "ryukobou",
    parent: Some("lhb"),
    bios: None,
    description: "Mahjong Ryukobou (Japan, V030J)",
    year: "1995",
    manufacturer: "IGS / Alta",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 1,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_RYUKOBOU,
};

// ---- 3. Lung Fu Bong II family (5 sets: lhb2 + 4 clones) ----

static REGIONS_LHB2: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("maj2v185h.u29", 0x8_0000, 0x2572_D59A, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region(
        "igs011",
        0x20_0000,
        0,
        &[rom_entry("igsm0501.u7", 0x20_0000, 0x1C95_2BD6, 0x0, RomFlags::NONE)],
    ),
    rom_region(
        "igs011:gfx_hi",
        0x8_0000,
        0,
        &[rom_entry("igsm0502.u4", 0x8_0000, 0x5D73_AE99, 0x0, RomFlags::NONE)],
    ),
    rom_region(
        "oki",
        0x8_0000,
        0,
        &[rom_entry("igss0503.u38", 0x8_0000, 0xC960_9C9C, 0x0, RomFlags::NONE)],
    ),
];

static ROM_LHB2: RomSetDesc = RomSetDesc {
    shortname: "lhb2",
    parent: None,
    bios: None,
    description: "Lung Fu Bong II (Hong Kong, V185H)",
    year: "1996",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 1,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_LHB2,
};

static REGIONS_LHB2CPGS: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("v127c.u29", 0x8_0000, 0xD602_5580, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region(
        "igs011",
        0x20_0000,
        0,
        &[rom_entry("igsm0501.u7", 0x20_0000, 0x1C95_2BD6, 0x0, RomFlags::NONE)],
    ),
    rom_region(
        "igs011:gfx_hi",
        0x8_0000,
        0,
        &[rom_entry("igsm0502.u4", 0x8_0000, 0x5D73_AE99, 0x0, RomFlags::NONE)],
    ),
    rom_region(
        "oki",
        0x8_0000,
        0,
        &[rom_entry("igss0503.u38", 0x8_0000, 0xC960_9C9C, 0x0, RomFlags::NONE)],
    ),
];

static ROM_LHB2CPGS: RomSetDesc = RomSetDesc {
    shortname: "lhb2cpgs",
    parent: Some("lhb2"),
    bios: None,
    description: "Long Hu Bang II: Cuo Pai Gaoshou (China, V127C)",
    year: "1996",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 1,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_LHB2CPGS,
};

static REGIONS_TYGN: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("27c4096.u13", 0x8_0000, 0x25B1_DE1E, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region(
        "igs011",
        0x80_0000,
        0xFF,
        &[rom_entry("m0501.u7", 0x20_0000, 0x1C95_2BD6, 0x0, RomFlags::NONE)],
    ),
    rom_region(
        "igs011:gfx_hi",
        0x20_0000,
        0xFF,
        &[rom_entry("m0502.u3", 0x8_0000, 0x5D73_AE99, 0x0, RomFlags::NONE)],
    ),
    rom_region(
        "oki",
        0x8_0000,
        0,
        &[rom_entry("s0502.u42", 0x8_0000, 0xC960_9C9C, 0x0, RomFlags::NONE)],
    ),
];

static ROM_TYGN: RomSetDesc = RomSetDesc {
    shortname: "tygn",
    parent: Some("lhb2"),
    bios: None,
    description: "Te Yi Gong Neng (China, V632C)",
    year: "1996",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 1,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_TYGN,
};

static REGIONS_LHB3: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("rom.u29", 0x8_0000, 0xC598_5452, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region(
        "igs011",
        0x20_0000,
        0,
        &[rom_entry("rom.u7", 0x20_0000, 0x1C95_2BD6, 0x0, RomFlags::NONE)],
    ),
    rom_region(
        "igs011:gfx_hi",
        0x8_0000,
        0,
        &[rom_entry("rom.u6", 0x8_0000, 0x5D73_AE99, 0x0, RomFlags::NONE)],
    ),
    rom_region(
        "oki",
        0x8_0000,
        0,
        &[rom_entry("rom.u38", 0x8_0000, 0xC960_9C9C, 0x0, RomFlags::NONE)],
    ),
];

static ROM_LHB3: RomSetDesc = RomSetDesc {
    shortname: "lhb3",
    parent: Some("lhb2"),
    bios: None,
    description: "Long Hu Bang III: Cuo Pai Gaoshou (China, V242C)",
    year: "1996",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 1,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_LHB3,
};

static REGIONS_NKISHUSP: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("v250j.u29", 0x8_0000, 0x500C_B919, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region(
        "igs011",
        0x80_0000,
        0xFF,
        &[
            rom_entry("m0501.u7", 0x20_0000, 0x1C95_2BD6, 0x0, RomFlags::NONE),
            rom_entry("cg.u4", 0x8_0000, 0xFE60_F485, 0x40_0000, RomFlags::NONE),
        ],
    ),
    rom_region(
        "igs011:gfx_hi",
        0x20_0000,
        0xFF,
        &[rom_entry("m0502.u6", 0x8_0000, 0x5D73_AE99, 0x0, RomFlags::NONE)],
    ),
    rom_region(
        "oki",
        0x8_0000,
        0,
        &[rom_entry("sp.u38", 0x8_0000, 0xD80E_28E2, 0x0, RomFlags::NONE)],
    ),
];

static ROM_NKISHUSP: RomSetDesc = RomSetDesc {
    shortname: "nkishusp",
    parent: Some("lhb2"),
    bios: None,
    description: "Mahjong Nenrikishu SP (Japan, V250J)",
    year: "1998",
    manufacturer: "IGS / Alta",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 1,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_NKISHUSP,
};

// ---- 4. Xingyun Manguan family (3 sets: xymg + 2 clones) ----

static REGIONS_XYMG: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("u30-ebac.rom", 0x8_0000, 0x7D27_2B6F, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region(
        "igs011",
        0x28_0000,
        0,
        &[
            rom_entry("m0201-ig.160", 0x20_0000, 0xEC54_452C, 0x0, RomFlags::NONE),
            rom_entry("ygxy-u8.rom", 0x8_0000, 0x56A2_706F, 0x20_0000, RomFlags::NONE),
        ],
    ),
    rom_region(
        "oki",
        0x10_0000,
        0,
        &[rom_entry("m0202.snd", 0x10_0000, 0x2209_49AA, 0x0, RomFlags::NONE)],
    ),
];

static ROM_XYMG: RomSetDesc = RomSetDesc {
    shortname: "xymg",
    parent: None,
    bios: None,
    description: "Xingyun Manguan (China, V651C, set 1)",
    year: "1996",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 1,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_XYMG,
};

static REGIONS_XYMGA: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("rom.u30", 0x8_0000, 0xECC8_71FB, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region(
        "igs011",
        0x28_0000,
        0,
        &[
            rom_entry("rom.u15", 0x20_0000, 0xEC54_452C, 0x0, RomFlags::NONE),
            rom_entry("igs_0203.u8", 0x8_0000, 0x56A2_706F, 0x20_0000, RomFlags::NONE),
        ],
    ),
    rom_region(
        "oki",
        0x8_0000,
        0,
        &[rom_entry("igs_s0202.u39", 0x8_0000, 0x106A_C5F7, 0x0, RomFlags::NONE)],
    ),
];

static ROM_XYMGA: RomSetDesc = RomSetDesc {
    shortname: "xymga",
    parent: Some("xymg"),
    bios: None,
    description: "Xingyun Manguan (China, V651C, set 2)",
    year: "1996",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 1,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_XYMGA,
};

static REGIONS_WLCC: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x10_0000,
        0,
        &[rom_entry("wlcc4096.rom", 0x10_0000, 0x3B16_729F, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region(
        "igs011",
        0x28_0000,
        0,
        &[
            rom_entry("m0201-ig.160", 0x20_0000, 0xEC54_452C, 0x0, RomFlags::NONE),
            rom_entry("wlcc.gfx", 0x8_0000, 0x1F7A_D299, 0x20_0000, RomFlags::NONE),
        ],
    ),
    rom_region(
        "oki",
        0x10_0000,
        0,
        &[rom_entry("040-c3c2.snd", 0x10_0000, 0x2209_49AA, 0x0, RomFlags::NONE)],
    ),
];

static ROM_WLCC: RomSetDesc = RomSetDesc {
    shortname: "wlcc",
    parent: Some("xymg"),
    bios: None,
    description: "Wanli Changcheng (China, V638C)",
    year: "1996",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 1,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_WLCC,
};

// ---- 5. Virtua Bowling family (3 sets: vbowl + 2 clones) ----

static VBOWL_GFX_ENTRIES: &[RomEntry] =
    &[rom_entry("vrbowlng.u69", 0x40_0000, 0xB0D3_39E8, 0x0, RomFlags::NONE)];

static VBOWL_GFX_HI_ENTRIES: &[RomEntry] =
    &[rom_entry("vrbowlng.u68", 0x10_0000, 0xB0CE_27E7, 0x0, RomFlags::NONE)];

static VBOWL_ICS_ENTRIES: &[RomEntry] = &[
    rom_entry("vrbowlng.u67", 0x8_0000, 0x5300_0936, 0x0, RomFlags::NONE),
    rom_entry("vrbowlng.u66", 0x8_0000, 0xF62C_F8ED, 0x8_0000, RomFlags::NONE),
];

static REGIONS_VBOWL: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry(
            "bowlingv101xcm.u45",
            0x8_0000,
            0xAB8E_3F1F,
            0x0,
            RomFlags::SWAP_16.with(RomFlags::BAD_DUMP),
        )],
    ),
    rom_region("igs011", 0x80_0000, 0, VBOWL_GFX_ENTRIES),
    rom_region("igs011:gfx_hi", 0x10_0000, 0, VBOWL_GFX_HI_ENTRIES),
    rom_region("ics", 0x40_0000, 0, VBOWL_ICS_ENTRIES),
];

static ROM_VBOWL: RomSetDesc = RomSetDesc {
    shortname: "vbowl",
    parent: None,
    bios: None,
    description: "Virtua Bowling (World, V101XCM)",
    year: "1996",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: false,
    regions: REGIONS_VBOWL,
};

static REGIONS_VBOWLJ: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("vrbowlng.u45", 0x8_0000, 0x091C_19C1, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region("igs011", 0x80_0000, 0, VBOWL_GFX_ENTRIES),
    rom_region("igs011:gfx_hi", 0x10_0000, 0, VBOWL_GFX_HI_ENTRIES),
    rom_region("ics", 0x40_0000, 0, VBOWL_ICS_ENTRIES),
];

static ROM_VBOWLJ: RomSetDesc = RomSetDesc {
    shortname: "vbowlj",
    parent: Some("vbowl"),
    bios: None,
    description: "Virtua Bowling (Japan, V100JCM)",
    year: "1996",
    manufacturer: "IGS / Alta",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: false,
    regions: REGIONS_VBOWLJ,
};

static REGIONS_VBOWLHK: &[RomRegionDesc] = &[
    rom_region(
        "maincpu",
        0x8_0000,
        0,
        &[rom_entry("bowlingv101hjs.u45", 0x8_0000, 0x92FB_FA72, 0x0, RomFlags::SWAP_16)],
    ),
    rom_region("igs011", 0x80_0000, 0, VBOWL_GFX_ENTRIES),
    rom_region("igs011:gfx_hi", 0x10_0000, 0, VBOWL_GFX_HI_ENTRIES),
    rom_region("ics", 0x40_0000, 0, VBOWL_ICS_ENTRIES),
];

static ROM_VBOWLHK: RomSetDesc = RomSetDesc {
    shortname: "vbowlhk",
    parent: Some("vbowl"),
    bios: None,
    description: "Virtua Bowling (Hong Kong, V101HJS)",
    year: "1996",
    manufacturer: "IGS / Tai Tin Amusement",
    driver_id: DRIVER_ID,
    screen: SCREEN_IGS011,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_VBOWLHK,
};

/// All 24 static ROM set descriptors for the IGS011 arcade board family
/// (5 parents: `drgnwrld`, `lhb`, `lhb2`, `xymg`, `vbowl`, plus 19 clones).
pub static ROM_SETS: &[&RomSetDesc] = &[
    &ROM_DRGNWRLD,
    &ROM_DRGNWRLDV40K,
    &ROM_DRGNWRLDV30,
    &ROM_DRGNWRLDV21,
    &ROM_DRGNWRLDV21J,
    &ROM_DRGNWRLDV20J,
    &ROM_DRGNWRLDV11H,
    &ROM_DRGNWRLDV11HA,
    &ROM_DRGNWRLDV10C,
    &ROM_LHB,
    &ROM_LHBV33C,
    &ROM_DBC,
    &ROM_RYUKOBOU,
    &ROM_LHB2,
    &ROM_LHB2CPGS,
    &ROM_TYGN,
    &ROM_LHB3,
    &ROM_XYMG,
    &ROM_XYMGA,
    &ROM_WLCC,
    &ROM_VBOWL,
    &ROM_VBOWLJ,
    &ROM_VBOWLHK,
    &ROM_NKISHUSP,
];

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn catalog_integrity_all_24_sets() {
        assert_eq!(ROM_SETS.len(), 24);
        let mut names = HashSet::new();
        let mut parents = HashSet::new();
        let mut clone_count = 0usize;

        for &set in ROM_SETS {
            assert!(names.insert(set.shortname), "duplicate shortname: {}", set.shortname);
            assert_eq!(set.driver_id, DRIVER_ID);
            assert_eq!(set.screen, SCREEN_IGS011);
            assert!(
                profile_for_set(set.shortname).is_some(),
                "missing GameProfile for {}",
                set.shortname
            );
            if set.parent.is_none() {
                parents.insert(set.shortname);
            } else {
                clone_count += 1;
            }
            for reg in set.regions {
                assert!(reg.total_size > 0, "empty region {} in {}", reg.name, set.shortname);
                for entry in reg.entries {
                    assert!(
                        entry.offset + entry.size <= reg.total_size,
                        "ROM {} overflows region {} in {}",
                        entry.name,
                        reg.name,
                        set.shortname
                    );
                }
            }
        }

        assert_eq!(parents.len(), 5);
        assert_eq!(clone_count, 19);
        for expected_parent in ["drgnwrld", "lhb", "lhb2", "xymg", "vbowl"] {
            assert!(parents.contains(expected_parent), "missing parent {expected_parent}");
        }
        for &set in ROM_SETS {
            if let Some(p) = set.parent {
                assert!(
                    parents.contains(p),
                    "clone {} references unknown parent {}",
                    set.shortname,
                    p
                );
            }
        }
    }

    #[test]
    fn igs011_blitter_and_priority_rendering() {
        // Build small 8bpp GFX ROM with pixels [0x05, 0xFF (trans), 0x0A, 0x0B].
        let gfx = vec![0x05u8, 0xFF, 0x0A, 0x0B];
        let mut chip = Igs011Chip::new(gfx, Vec::new());

        // Configure depth = 0 (4x 8bpp layers), clear layer 0 with 0xFF.
        chip.write_blitter_reg(0x4000, 0x0000, 0xFFFF);
        chip.write_blitter_reg(0x0000, 0, 0xFFFF); // x = 0
        chip.write_blitter_reg(0x0800, 0, 0xFFFF); // y = 0
        chip.write_blitter_reg(0x1000, 3, 0xFFFF); // w = 4
        chip.write_blitter_reg(0x1800, 0, 0xFFFF); // h = 1
        chip.write_blitter_reg(0x3800, 0xFF, 0xFFFF); // clear pen = 0xFF
        // clear (bit 4) + blit (bit 10) on layer 0
        chip.write_blitter_reg(0x3000, (1 << 10) | (1 << 4), 0xFFFF);
        assert_eq!(&chip.layer_ram[0][0..4], &[0xFF, 0xFF, 0xFF, 0xFF]);

        // Blit 4 pixels transparently (bit 3 = 1) onto layer 0 at (0, 0).
        chip.write_blitter_reg(0x2000, 0, 0xFFFF);
        chip.write_blitter_reg(0x2800, 0, 0xFFFF);
        chip.write_blitter_reg(0x3000, (1 << 10) | (1 << 3), 0xFFFF);
        assert_eq!(&chip.layer_ram[0][0..4], &[0x05, 0xFF, 0x0A, 0x0B]);

        // Test direct CPU interleaved layer RAM mapping.
        chip.layers_w(0x00000, 0x11); // buffer 0, offset 0
        chip.layers_w(0x00001, 0x22); // buffer 1, offset 0
        chip.layers_w(0x40000, 0x33); // buffer 2, offset 0
        chip.layers_w(0x40001, 0x44); // buffer 3, offset 0
        assert_eq!(chip.layers_r(0x00000), 0x11);
        assert_eq!(chip.layers_r(0x00001), 0x22);
        assert_eq!(chip.layers_r(0x40000), 0x33);
        assert_eq!(chip.layers_r(0x40001), 0x44);

        // Priority compositing: pick layer 1 when opaque, else layer 0.
        for (pri_idx, slot) in chip.priority_ram.iter_mut().enumerate().take(256) {
            *slot = if (pri_idx & 0x02) == 0 { 1 } else { 0 };
        }
        let mut pal = Box::new([[0, 0, 0, 0xFF]; 2048]);
        // Layer 1, pen 0x22 -> bright red.
        pal[(1 << 8) | 0x22] = xbgr555_to_rgba(0x001F);
        let mut fb = vec![0u8; SCREEN_W * SCREEN_H * 4];
        chip.render_frame(&pal, &mut fb);
        assert_eq!(&fb[0..4], &[0xFF, 0x00, 0x00, 0xFF]);
    }

    #[test]
    fn igs011_dynamic_protection_remapping() {
        let mut chip = Igs011Chip::new(Vec::new(), Vec::new());
        assert!(!chip.prot_active());

        // Write 0x0000 -> mapped at 0x8340.
        chip.prot_addr_w(0x0000);
        assert!(chip.prot_active());
        assert_eq!(chip.prot_addr, 0x8340);
        // Initial prot = 0 -> b5 = !(0&0) = 1, b2 = 0^0 = 0 -> 0x20.
        assert_eq!(chip.prot_r(), 0x20);

        // INC (offset 2, data 0xFF) -> prot = 1 -> b5 = 1, b2 = 1 -> 0x24.
        chip.prot_w(2, 0xFF);
        assert_eq!(chip.prot_r(), 0x24);

        // SWAP (offset 6, data 0x55) + COPY (offset 0, data 0x33).
        chip.prot_w(2, 0xFF); // prot = 2 (0b0010)
        chip.prot_w(6, 0x55); // swap = (1<<3)|(0<<2)|(0<<1)|0 = 8
        chip.prot_w(0, 0x33); // prot = 8 (0b1000)
        assert_eq!(chip.prot, 8);
        assert_eq!(chip.prot_r(), 0x24); // !(0&0)<<5 | (0^1)<<2 = 0x24

        // Move window to new address and verify prot resets to 0.
        chip.prot_addr_w(0x15E3);
        assert_eq!(chip.prot_addr, (0x15E3 << 4) ^ 0x8340);
        assert_eq!(chip.prot, 0);
    }

    #[test]
    fn igs012_protection_state_machine() {
        let mut chip = Igs012Chip::default();
        assert_eq!(chip.read(), 0x02); // prot=0: b1=1, b0=0

        // Mode 0: INC (offset 0x30, 0xFF) -> prot = 1
        chip.write(0x30, 0xFF);
        assert_eq!(chip.prot, 1);
        assert_eq!(chip.read(), 0x03); // b1=1, b0=1

        // Mode 0: SWAP (0x00, 0x55) -> prot_swap = !(0|0)<<3 | (0&0)<<2 | (0^1)<<1 | (!0) = 0b1011
        chip.write(0x00, 0x55);
        assert_eq!(chip.prot_swap, 0x0B);

        // Mode 0: COPY (0x50, 0x33) -> prot = 0x0B
        chip.write(0x50, 0x33);
        assert_eq!(chip.prot, 0x0B);

        // Toggle to Mode 1 (0x70, 0xCC)
        chip.write(0x70, 0xCC);
        assert_eq!(chip.prot_mode, 1);

        // Mode 1: INC at 0x20 with 0xFA -> prot = 0x0C
        chip.write(0x20, 0xFA);
        assert_eq!(chip.prot, 0x0C);

        // Mode 1: DEC at 0x50 with 0x5A -> prot = 0x0B
        chip.write(0x50, 0x5A);
        assert_eq!(chip.prot, 0x0B);

        // Mode 1: SWAP (0x00, 0xA5) + COPY (0x40, 0x22)
        chip.write(0x00, 0xA5);
        chip.write(0x40, 0x22);
        assert_eq!(chip.prot, chip.prot_swap);

        // Reset restores 0 and mode 0.
        chip.reset();
        assert_eq!(chip.prot, 0);
        assert_eq!(chip.prot_swap, 0);
        assert_eq!(chip.prot_mode, 0);
    }

    #[test]
    fn gfx_decrypt_and_vbowl_unpack_behavior() {
        // drgnwrld_gfx_decrypt swaps address bits 12 and 14 (an involution).
        let mut gfx = vec![0u8; 0x1_0000];
        for (i, b) in gfx.iter_mut().enumerate() {
            *b = (i.wrapping_mul(17) ^ (i >> 8)) as u8;
        }
        let original = gfx.clone();
        prepare_gfx_roms(&mut gfx, &mut [], GfxPrepKind::DrgnwrldDecrypt);
        assert_ne!(gfx, original);
        prepare_gfx_roms(&mut gfx, &mut [], GfxPrepKind::DrgnwrldDecrypt);
        assert_eq!(gfx, original);

        // vbowl unpacks 4bpp nibbles to bytes and inverts gfx_hi.
        let mut vgfx = vec![0u8; 0x80_0000];
        vgfx[0] = 0xAB;
        vgfx[1] = 0xCD;
        let mut vhi = vec![0xAAu8, 0x55];
        prepare_gfx_roms(&mut vgfx, &mut vhi, GfxPrepKind::VbowlUnpackAndInvertHi);
        assert_eq!(&vgfx[0..4], &[0x0B, 0x0A, 0x0D, 0x0C]);
        assert_eq!(&vhi, &[0x55, 0xAA]);
    }

    #[test]
    fn synthetic_driver_step_nvram_and_savestate_roundtrip() {
        // Minimal 68000 ROM: SSP = 0x103F00, PC = 0x000100, loop `bra.s $0100` (0x60FE)
        // and write 0x1234 to NVRAM $100000 first.
        let mut rom = vec![0u8; 0x8_0000];
        // Vector 0: SSP = 0x0010_3F00
        rom[0..4].copy_from_slice(&0x0010_3F00u32.to_be_bytes());
        // Vector 1: PC = 0x0000_0100
        rom[4..8].copy_from_slice(&0x0000_0100u32.to_be_bytes());
        // Autovectors 27..=30 -> 0x0000_0200 (`rte` = 0x4E73)
        for v in 24..32usize {
            rom[v * 4..v * 4 + 4].copy_from_slice(&0x0000_0200u32.to_be_bytes());
        }
        write_be_u16(&mut rom, 0x200 / 2, 0x4E73); // RTE
        // Code at 0x0100: move.w #$1234, ($100000).l ; bra.s -2
        write_be_u16(&mut rom, 0x100 / 2, 0x33FC);
        write_be_u16(&mut rom, 0x102 / 2, 0x1234);
        write_be_u16(&mut rom, 0x104 / 2, 0x0010);
        write_be_u16(&mut rom, 0x106 / 2, 0x0000);
        write_be_u16(&mut rom, 0x108 / 2, 0x60FE);

        let profile = profile_for_set("drgnwrld").unwrap();
        let mut drv = Igs011Driver::new(
            &ROM_DRGNWRLD,
            profile,
            DriverConfig::default(),
            LoadedIgs011Roms {
                main_rom: rom.clone(),
                gfx_rom: vec![0u8; 0x1000],
                gfx_hi_rom: Vec::new(),
                oki_rom: vec![0u8; 0x4_0000],
                ics_rom: Vec::new(),
            },
        );

        let input = FrameInput::default();
        drv.step_frame(&input, true, true);
        assert_eq!(drv.video_frame().width, 512);
        assert_eq!(drv.video_frame().height, 240);
        assert_eq!(drv.video_frame().rgba.len(), 512 * 240 * 4);
        assert_eq!(drv.audio_samples().len(), AUDIO_FRAMES_PER_VIDEO_FRAME * 2);
        assert_eq!(&drv.nvram().unwrap()[0..2], &[0x12, 0x34]);

        // Save state, run another frame, reload state, and verify deterministic match.
        let mut save_io = StateIo::save();
        drv.state(&mut save_io);
        assert!(save_io.failed().is_none());
        let blob = save_io.into_bytes();

        drv.step_frame(&input, true, true);
        let expected_cycles = drv.cpu.cycles();
        let expected_fb = drv.video_frame().rgba.to_vec();

        let mut load_io = StateIo::load(blob);
        drv.state(&mut load_io);
        assert!(load_io.failed().is_none());

        drv.step_frame(&input, true, true);
        assert_eq!(drv.cpu.cycles(), expected_cycles);
        assert_eq!(drv.video_frame().rgba, expected_fb.as_slice());

        // Also test vbowl ICS2115 driver instantiation and frame stepping.
        let vbowl_prof = profile_for_set("vbowl").unwrap();
        let mut vdrv = Igs011Driver::new(
            &ROM_VBOWL,
            vbowl_prof,
            DriverConfig::default(),
            LoadedIgs011Roms {
                main_rom: rom,
                gfx_rom: vec![0u8; 0x1000],
                gfx_hi_rom: vec![0u8; 0x200],
                oki_rom: Vec::new(),
                ics_rom: vec![0u8; 0x10_0000],
            },
        );
        vdrv.step_frame(&input, true, true);
        assert_eq!(vdrv.audio_samples().len(), AUDIO_FRAMES_PER_VIDEO_FRAME * 2);
        assert!(vdrv.hardware_summary().contains("ICS2115"));
    }

    #[test]
    fn igs003_and_prot2_logic() {
        assert_eq!(Igs011Driver::igs003_id_rom(0x20), Some(0x49));
        assert_eq!(Igs011Driver::igs003_id_rom(0x21), Some(0x47));
        assert_eq!(Igs011Driver::igs003_id_rom(0x22), Some(0x53));

        let lhb2_prof = profile_for_set("lhb2").unwrap();
        let mut drv = Igs011Driver::new(
            &ROM_LHB2,
            lhb2_prof,
            DriverConfig::default(),
            LoadedIgs011Roms {
                main_rom: vec![0u8; 0x8_0000],
                gfx_rom: vec![0u8; 0x1000],
                gfx_hi_rom: vec![0u8; 0x400],
                oki_rom: vec![0u8; 0x8_0000],
                ics_rom: Vec::new(),
            },
        );
        drv.igs003_reg = 0x50;
        drv.igs003_prot_write_common(0, 0);
        assert_eq!(drv.igs003_prot_hold, 0);
        drv.igs003_reg = 0x40;
        drv.igs003_prot_write_common(0x00, 0);
        drv.igs003_prot_write_common(0x00, 0);
        drv.igs003_reg = 0x48;
        drv.igs003_prot_write_common(0, 0);
        assert_eq!(drv.igs003_prot_x, 0x0F);
        drv.igs003_reg = 0x80;
        drv.igs003_prot_write_common(0x01, 0);
        assert_ne!(drv.igs003_prot_hold, 0);
        let _ = drv.igs003_prot_hold_read();

        drv.prot2 = 0;
        assert_eq!(drv.read_prot2(), 0x08); // lhb2_prot_r: b3 = !0 | !0 | 0 = 1 -> 1<<3
        drv.lhb_prot_swap_w();
        assert_eq!(drv.prot2, 0x04);
    }
}
