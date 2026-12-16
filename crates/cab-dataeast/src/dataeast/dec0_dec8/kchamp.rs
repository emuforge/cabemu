//! Data East Karate Champ (`kchamp`, `kchampvs`) arcade board family driver.
//!
//! Covers all 9 sets from audited MAME `mame0289` (`src/mame/dataeast/kchamp.cpp`,
//! `kchamp_v.cpp`, `kchamp.h`, `BSD-3-Clause`):
//! - 1-Player / DAC08 hardware: `kchamp` (parent), `karatedo`, `kchamptec`, `karateda`.
//! - VS / MSM5205 hardware (encrypted Z80 opcodes): `kchampvs` (parent), `kchampvs2`,
//!   `kchampvs3`, `kchampvs4`, `karatevs`.
//!
//! Hardware overview:
//! - Main CPU: Zilog Z80 @ 3.000 MHz (`12 MHz / 4`), with opcode bit-swap decryption on VS sets.
//! - Sound CPU: Zilog Z80 @ 4.000 MHz (1P), 4.434 MHz (`karateda`), or 3.000 MHz (VS).
//! - Sound chips: 2x GI AY-3-8910 PSG plus either DAC08 (1P) or OKI MSM5205 ADPCM (VS).
//! - Video: 256x224 visible (`32x32` 8x8 2bpp background tilemap + 64 16x16 2bpp sprites across
//!   3 sprite ROM banks + 256-entry RGB444 color PROM), `ROT90` vertical monitor.
//! - Controls: Dual 4-way twin sticks per player, mapped to D-pad / Left Analog Stick (left
//!   stick) and Right Analog Stick or face-button diamond (`BTN4`=Up, `BTN1`=Down, `BTN3`=Left,
//!   `BTN2`=Right) for the right stick.

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_msm5205::{BitWidth, Msm5205};
use forge_state::{StateIo, Stateful};
use forge_ym2149::{AY_CLOCKS_PER_STEP, Ym2149};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::dataeast::shared::{DecoScreen, DecodedGfx};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Data East Karate Champ hardware.
pub const DRIVER_ID: &str = "deco_kchamp";

/// Driver factory registered in the static arcade board registry.
pub const FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Data East Karate Champ",
    create: create_driver,
};

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VISIBLE_Y_MIN: i32 = 16;
const VISIBLE_Y_MAX: i32 = 240;
const TOTAL_SCANLINES: u32 = 264;
const VBLANK_SCANLINE: u32 = 240;

const XTAL_12M: u64 = 12_000_000;
const XTAL_8M: u64 = 8_000_000;
const XTAL_8_86M: u64 = 8_867_238;

const MAIN_HZ: u64 = XTAL_12M / 4; // 3_000_000 Hz
const MSM_HZ: u64 = XTAL_12M / 32; // 375_000 Hz
const REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 264.0); // 59.185606 Hz
const REFRESH_HZ_MILLI: u64 = 59_186;
const ANALOG_DEADZONE: i16 = 10_000;

const KCHAMP_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate90,
};

// ---------------------------------------------------------------------------
// ROM set descriptors (9 sets: kchamp + 3 clones, kchampvs + 4 clones)
// ---------------------------------------------------------------------------

static KCHAMP_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "b014.bin",
        size: 0x2000,
        crc32: 0x0000_d1a0,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b015.bin",
        size: 0x2000,
        crc32: 0x03fa_e67e,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b016.bin",
        size: 0x2000,
        crc32: 0x3b6e_1d08,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b017.bin",
        size: 0x2000,
        crc32: 0xc184_8d1a,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b018.bin",
        size: 0x2000,
        crc32: 0xb824_abc7,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b019.bin",
        size: 0x2000,
        crc32: 0x3b48_7a46,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static KCHAMP_AUDIO: &[RomEntry] = &[
    RomEntry {
        name: "b026.bin",
        size: 0x2000,
        crc32: 0x999e_d2c7,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b025.bin",
        size: 0x2000,
        crc32: 0x3317_1e07,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b024.bin",
        size: 0x2000,
        crc32: 0x910b_48b9,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b023.bin",
        size: 0x2000,
        crc32: 0x47f6_6aac,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b022.bin",
        size: 0x2000,
        crc32: 0x5928_e749,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b021.bin",
        size: 0x2000,
        crc32: 0xca17_e3ba,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b020.bin",
        size: 0x2000,
        crc32: 0xada4_f2cd,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
];

static KCHAMP_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "b000.bin",
        size: 0x2000,
        crc32: 0xa4fa_98a1,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b001.bin",
        size: 0x2000,
        crc32: 0xfea0_9f7c,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static KCHAMP_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "b013.bin",
        size: 0x2000,
        crc32: 0xeaad_4168,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b004.bin",
        size: 0x2000,
        crc32: 0x10a4_7e2d,
        offset: 0x02000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b012.bin",
        size: 0x2000,
        crc32: 0xb484_2ea9,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b003.bin",
        size: 0x2000,
        crc32: 0x8cd1_66a5,
        offset: 0x06000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b011.bin",
        size: 0x2000,
        crc32: 0x4cbd_3aa3,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b002.bin",
        size: 0x2000,
        crc32: 0x6be3_42a6,
        offset: 0x0a000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b007.bin",
        size: 0x2000,
        crc32: 0xcb91_d16b,
        offset: 0x0c000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b010.bin",
        size: 0x2000,
        crc32: 0x489c_9c04,
        offset: 0x0e000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b006.bin",
        size: 0x2000,
        crc32: 0x7346_db8a,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b009.bin",
        size: 0x2000,
        crc32: 0xb787_14fc,
        offset: 0x12000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b005.bin",
        size: 0x2000,
        crc32: 0xb255_7102,
        offset: 0x14000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b008.bin",
        size: 0x2000,
        crc32: 0xc85a_ba0e,
        offset: 0x16000,
        flags: RomFlags::NONE,
    },
];

static KCHAMP_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "br27",
        size: 0x0100,
        crc32: 0xf683_c54a,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br26",
        size: 0x0100,
        crc32: 0x3ddb_b6c4,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br25",
        size: 0x0100,
        crc32: 0xba4a_5651,
        offset: 0x0200,
        flags: RomFlags::NONE,
    },
];

static KCHAMP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: KCHAMP_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: KCHAMP_AUDIO },
    RomRegionDesc { name: "gfx1", total_size: 0x08000, fill_byte: 0x00, entries: KCHAMP_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x18000, fill_byte: 0x00, entries: KCHAMP_GFX2 },
    RomRegionDesc { name: "proms", total_size: 0x00300, fill_byte: 0x00, entries: KCHAMP_PROMS },
];

static KCHAMP_DESC: RomSetDesc = RomSetDesc {
    shortname: "kchamp",
    parent: None,
    bios: None,
    description: "Karate Champ (US)",
    year: "1984",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: KCHAMP_SCREEN,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: true,
    regions: KCHAMP_REGIONS,
};

static KARATEDO_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "be14",
        size: 0x2000,
        crc32: 0x44e6_0aa0,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "be15",
        size: 0x2000,
        crc32: 0xa65e_3793,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "be16",
        size: 0x2000,
        crc32: 0x151d_8872,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "be17",
        size: 0x2000,
        crc32: 0x8f39_3b6a,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "be18",
        size: 0x2000,
        crc32: 0xa090_46ad,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "be19",
        size: 0x2000,
        crc32: 0x0cdc_4da9,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static KARATEDO_AUDIO: &[RomEntry] = &[
    RomEntry {
        name: "be26",
        size: 0x2000,
        crc32: 0x999a_b0a3,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "be25",
        size: 0x2000,
        crc32: 0x253b_f0da,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "be24",
        size: 0x2000,
        crc32: 0xe2c1_88af,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "be23",
        size: 0x2000,
        crc32: 0x2526_2de1,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "be22",
        size: 0x2000,
        crc32: 0x3805_5c48,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "be21",
        size: 0x2000,
        crc32: 0x5f0e_fbe7,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "be20",
        size: 0x2000,
        crc32: 0xcbe8_a533,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
];

static KARATEDO_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "be00",
        size: 0x2000,
        crc32: 0xcec0_20f2,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "be01",
        size: 0x2000,
        crc32: 0xcd96_271c,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static KARATEDO_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "be13",
        size: 0x2000,
        crc32: 0xfb35_8707,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "be04",
        size: 0x2000,
        crc32: 0x4837_2bf8,
        offset: 0x02000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b012.bin",
        size: 0x2000,
        crc32: 0xb484_2ea9,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b003.bin",
        size: 0x2000,
        crc32: 0x8cd1_66a5,
        offset: 0x06000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b011.bin",
        size: 0x2000,
        crc32: 0x4cbd_3aa3,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b002.bin",
        size: 0x2000,
        crc32: 0x6be3_42a6,
        offset: 0x0a000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "be07",
        size: 0x2000,
        crc32: 0x40f2_b6fb,
        offset: 0x0c000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "be10",
        size: 0x2000,
        crc32: 0x325c_0a97,
        offset: 0x0e000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b006.bin",
        size: 0x2000,
        crc32: 0x7346_db8a,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b009.bin",
        size: 0x2000,
        crc32: 0xb787_14fc,
        offset: 0x12000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b005.bin",
        size: 0x2000,
        crc32: 0xb255_7102,
        offset: 0x14000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b008.bin",
        size: 0x2000,
        crc32: 0xc85a_ba0e,
        offset: 0x16000,
        flags: RomFlags::NONE,
    },
];

static KARATEDO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: KARATEDO_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KARATEDO_AUDIO,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x08000, fill_byte: 0x00, entries: KARATEDO_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x18000, fill_byte: 0x00, entries: KARATEDO_GFX2 },
    RomRegionDesc { name: "proms", total_size: 0x00300, fill_byte: 0x00, entries: KCHAMP_PROMS },
];

static KARATEDO_DESC: RomSetDesc = RomSetDesc {
    shortname: "karatedo",
    parent: Some("kchamp"),
    bios: None,
    description: "Karate Dou (Japan)",
    year: "1984",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: KCHAMP_SCREEN,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: true,
    regions: KARATEDO_REGIONS,
};

static KCHAMPTEC_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "13.bin",
        size: 0x2000,
        crc32: 0x0000_d1a0,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.bin",
        size: 0x2000,
        crc32: 0x03fa_e67e,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.bin",
        size: 0x2000,
        crc32: 0x3b6e_1d08,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bin",
        size: 0x2000,
        crc32: 0x5303_6ef7,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.bin",
        size: 0x2000,
        crc32: 0xb824_abc7,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.bin",
        size: 0x2000,
        crc32: 0x18cd_5a0c,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static KCHAMPTEC_AUDIO: &[RomEntry] = &[
    RomEntry {
        name: "1.bin",
        size: 0x2000,
        crc32: 0x999e_d2c7,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.bin",
        size: 0x2000,
        crc32: 0x3317_1e07,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x2000,
        crc32: 0xd550_1588,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.bin",
        size: 0x2000,
        crc32: 0x47f6_6aac,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.bin",
        size: 0x2000,
        crc32: 0x5928_e749,
        offset: 0x8000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "6.bin",
        size: 0x2000,
        crc32: 0xca17_e3ba,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.bin",
        size: 0x2000,
        crc32: 0xada4_f2cd,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
];

static KCHAMPTEC_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "27.bin",
        size: 0x2000,
        crc32: 0xa4fa_98a1,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "26.bin",
        size: 0x2000,
        crc32: 0xfea0_9f7c,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static KCHAMPTEC_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "14.bin",
        size: 0x2000,
        crc32: 0xeaad_4168,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "23.bin",
        size: 0x2000,
        crc32: 0x10a4_7e2d,
        offset: 0x02000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.bin",
        size: 0x2000,
        crc32: 0xb484_2ea9,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "24.bin",
        size: 0x2000,
        crc32: 0x8cd1_66a5,
        offset: 0x06000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.bin",
        size: 0x2000,
        crc32: 0x4cbd_3aa3,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "25.bin",
        size: 0x2000,
        crc32: 0x6be3_42a6,
        offset: 0x0a000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "20.bin",
        size: 0x2000,
        crc32: 0xcb91_d16b,
        offset: 0x0c000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "17.bin",
        size: 0x2000,
        crc32: 0x489c_9c04,
        offset: 0x0e000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "21.bin",
        size: 0x2000,
        crc32: 0x7346_db8a,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "18.bin",
        size: 0x2000,
        crc32: 0xb787_14fc,
        offset: 0x12000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "22.bin",
        size: 0x2000,
        crc32: 0xb255_7102,
        offset: 0x14000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "19.bin",
        size: 0x2000,
        crc32: 0xc85a_ba0e,
        offset: 0x16000,
        flags: RomFlags::NONE,
    },
];

static KCHAMPTEC_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "br27.1",
        size: 0x0100,
        crc32: 0xf683_c54a,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br26.2",
        size: 0x0100,
        crc32: 0x3ddb_b6c4,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br25.3",
        size: 0x0100,
        crc32: 0xba4a_5651,
        offset: 0x0200,
        flags: RomFlags::NONE,
    },
];

static KCHAMPTEC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KCHAMPTEC_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KCHAMPTEC_AUDIO,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x08000, fill_byte: 0x00, entries: KCHAMPTEC_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x18000, fill_byte: 0x00, entries: KCHAMPTEC_GFX2 },
    RomRegionDesc { name: "proms", total_size: 0x00300, fill_byte: 0x00, entries: KCHAMPTEC_PROMS },
];

static KCHAMPTEC_DESC: RomSetDesc = RomSetDesc {
    shortname: "kchamptec",
    parent: Some("kchamp"),
    bios: None,
    description: "Karate Champ (Tecfri bootleg)",
    year: "1984",
    manufacturer: "bootleg (Tecfri)",
    driver_id: DRIVER_ID,
    screen: KCHAMP_SCREEN,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: true,
    regions: KCHAMPTEC_REGIONS,
};

static KARATEDA_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "k-14_2764.d1",
        size: 0x2000,
        crc32: 0x44e6_0aa0,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-15_2764.d2",
        size: 0x2000,
        crc32: 0xa65e_3793,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-16_2764.d4",
        size: 0x2000,
        crc32: 0x151d_8872,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-17_2764.d5",
        size: 0x2000,
        crc32: 0x8f39_3b6a,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-18_2764.d6",
        size: 0x2000,
        crc32: 0xa090_46ad,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-19_2764.d7",
        size: 0x2000,
        crc32: 0x0cdc_4da9,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static KARATEDA_AUDIO: &[RomEntry] = &[
    RomEntry {
        name: "k-26_2764.e10",
        size: 0x2000,
        crc32: 0x6452_32ba,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-25_2764.e9",
        size: 0x2000,
        crc32: 0x253b_f0da,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-24_2764.e8",
        size: 0x2000,
        crc32: 0xe2c1_88af,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-23_2764.e6",
        size: 0x2000,
        crc32: 0x2526_2de1,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-22_2764.e5",
        size: 0x2000,
        crc32: 0x3805_5c48,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-21_2764.e4",
        size: 0x2000,
        crc32: 0x5f0e_fbe7,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-20_2764.e2",
        size: 0x2000,
        crc32: 0xcbe8_a533,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
];

static KARATEDA_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "k-0_2764.h3",
        size: 0x2000,
        crc32: 0xcec0_20f2,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-1_2764.h6",
        size: 0x2000,
        crc32: 0xcd96_271c,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static KARATEDA_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "k-13_2764.k15",
        size: 0x2000,
        crc32: 0xfb35_8707,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-4_2764.j15",
        size: 0x2000,
        crc32: 0x4837_2bf8,
        offset: 0x02000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-12_2764.k13",
        size: 0x2000,
        crc32: 0xb484_2ea9,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-3_2764.j13",
        size: 0x2000,
        crc32: 0x8cd1_66a5,
        offset: 0x06000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-11_2764.k12",
        size: 0x2000,
        crc32: 0x4cbd_3aa3,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-2_2764.j12",
        size: 0x2000,
        crc32: 0x6be3_42a6,
        offset: 0x0a000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-7_2764.k4",
        size: 0x2000,
        crc32: 0x40f2_b6fb,
        offset: 0x0c000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-10_2764.k9",
        size: 0x2000,
        crc32: 0x325c_0a97,
        offset: 0x0e000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-6_2764.k2",
        size: 0x2000,
        crc32: 0x7346_db8a,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-9_2764.k8",
        size: 0x2000,
        crc32: 0xb787_14fc,
        offset: 0x12000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-5_2764.k1",
        size: 0x2000,
        crc32: 0xb255_7102,
        offset: 0x14000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-8_2764.k7",
        size: 0x2000,
        crc32: 0xc85a_ba0e,
        offset: 0x16000,
        flags: RomFlags::NONE,
    },
];

static KARATEDA_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "1_dm74s287_82s129.f11",
        size: 0x0100,
        crc32: 0xf05b_da76,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2_dm74s287_82s129.f12",
        size: 0x0100,
        crc32: 0xd26d_6fa9,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3_dm74s287_82s129.f13",
        size: 0x0100,
        crc32: 0x111c_cb15,
        offset: 0x0200,
        flags: RomFlags::NONE,
    },
];

static KARATEDA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: KARATEDA_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KARATEDA_AUDIO,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x08000, fill_byte: 0x00, entries: KARATEDA_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x18000, fill_byte: 0x00, entries: KARATEDA_GFX2 },
    RomRegionDesc { name: "proms", total_size: 0x00300, fill_byte: 0x00, entries: KARATEDA_PROMS },
];

static KARATEDA_DESC: RomSetDesc = RomSetDesc {
    shortname: "karateda",
    parent: Some("kchamp"),
    bios: None,
    description: "Karate Dou (Arfyc bootleg)",
    year: "1984",
    manufacturer: "bootleg (Arfyc)",
    driver_id: DRIVER_ID,
    screen: KCHAMP_SCREEN,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: true,
    regions: KARATEDA_REGIONS,
};

// VS versions: note that the 16 KiB ROM `bs19.d6` / `lt.d6` / `br19.d6` is loaded at
// `0xA000..0xE000` and its upper 8 KiB (`0xC000..0xE000`) is relocated to `0xE000..0x10000`
// during driver construction to match MAME's `ROM_CONTINUE(0x0e000, 0x02000)`.

static KCHAMPVS_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "bs24.d13",
        size: 0x2000,
        crc32: 0x829d_a69b,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs23.d11",
        size: 0x2000,
        crc32: 0x091f_810e,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs22.d10",
        size: 0x2000,
        crc32: 0xd4df_2a52,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs21.d8",
        size: 0x2000,
        crc32: 0x3d4e_f0da,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs20.d7",
        size: 0x2000,
        crc32: 0x623a_467b,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs19.d6",
        size: 0x4000,
        crc32: 0x43e1_96c4,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static KCHAMPVS_AUDIO: &[RomEntry] = &[
    RomEntry {
        name: "bs18.d4",
        size: 0x2000,
        crc32: 0xeaa6_46eb,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs17.d2",
        size: 0x2000,
        crc32: 0xd710_31ad,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs16.d1",
        size: 0x2000,
        crc32: 0x6f81_1c43,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static KCHAMPVS_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "bs12.k1",
        size: 0x2000,
        crc32: 0x4c57_4ecd,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs13.k3",
        size: 0x2000,
        crc32: 0x750b_66af,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs14.k5",
        size: 0x2000,
        crc32: 0x9ad6_227c,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs15.k6",
        size: 0x2000,
        crc32: 0x3b6d_5de5,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];

static KCHAMPVS_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "bs00.a1",
        size: 0x2000,
        crc32: 0x51ed_a56c,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs06.c1",
        size: 0x2000,
        crc32: 0x5932_64cf,
        offset: 0x02000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs01.a3",
        size: 0x2000,
        crc32: 0xb484_2ea9,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs07.c3",
        size: 0x2000,
        crc32: 0x8cd1_66a5,
        offset: 0x06000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs02.a5",
        size: 0x2000,
        crc32: 0x4cbd_3aa3,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs08.c5",
        size: 0x2000,
        crc32: 0x6be3_42a6,
        offset: 0x0a000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs03.a6",
        size: 0x2000,
        crc32: 0x8dcd_271a,
        offset: 0x0c000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs09.c6",
        size: 0x2000,
        crc32: 0x4ee1_dba7,
        offset: 0x0e000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs04.a8",
        size: 0x2000,
        crc32: 0x7346_db8a,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs10.c8",
        size: 0x2000,
        crc32: 0xb787_14fc,
        offset: 0x12000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs05.a10",
        size: 0x2000,
        crc32: 0xb255_7102,
        offset: 0x14000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs11.c10",
        size: 0x2000,
        crc32: 0xc85a_ba0e,
        offset: 0x16000,
        flags: RomFlags::NONE,
    },
];

static KCHAMPVS_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "br27.k10",
        size: 0x0100,
        crc32: 0xf683_c54a,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br26.k9",
        size: 0x0100,
        crc32: 0x3ddb_b6c4,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br25.k8",
        size: 0x0100,
        crc32: 0xba4a_5651,
        offset: 0x0200,
        flags: RomFlags::NONE,
    },
];

static KCHAMPVS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: KCHAMPVS_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KCHAMPVS_AUDIO,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x08000, fill_byte: 0x00, entries: KCHAMPVS_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x18000, fill_byte: 0x00, entries: KCHAMPVS_GFX2 },
    RomRegionDesc { name: "proms", total_size: 0x00300, fill_byte: 0x00, entries: KCHAMPVS_PROMS },
];

static KCHAMPVS_DESC: RomSetDesc = RomSetDesc {
    shortname: "kchampvs",
    parent: None,
    bios: None,
    description: "Karate Champ: Player Vs Player (US, set 1)",
    year: "1984",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: KCHAMP_SCREEN,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: true,
    regions: KCHAMPVS_REGIONS,
};

static KCHAMPVS2_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "lt.d13",
        size: 0x2000,
        crc32: 0xeef4_1aa8,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.d11",
        size: 0x2000,
        crc32: 0x091f_810e,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.d10",
        size: 0x2000,
        crc32: 0xd4df_2a52,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.d8",
        size: 0x2000,
        crc32: 0x3d4e_f0da,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.d7",
        size: 0x2000,
        crc32: 0x623a_467b,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.d6",
        size: 0x4000,
        crc32: 0xc3bc_6e46,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static KCHAMPVS2_AUDIO: &[RomEntry] = &[
    RomEntry {
        name: "lt.d4",
        size: 0x2000,
        crc32: 0xeaa6_46eb,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.d2",
        size: 0x2000,
        crc32: 0xd710_31ad,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.d1",
        size: 0x2000,
        crc32: 0x6f81_1c43,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static KCHAMPVS2_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "lt.k1",
        size: 0x2000,
        crc32: 0x4c57_4ecd,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.k3",
        size: 0x2000,
        crc32: 0x750b_66af,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.k5",
        size: 0x2000,
        crc32: 0x9ad6_227c,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.k6",
        size: 0x2000,
        crc32: 0x3b6d_5de5,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];

static KCHAMPVS2_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "lt.a1",
        size: 0x2000,
        crc32: 0x51ed_a56c,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.c1",
        size: 0x2000,
        crc32: 0x5932_64cf,
        offset: 0x02000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.a3",
        size: 0x2000,
        crc32: 0xb484_2ea9,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.c3",
        size: 0x2000,
        crc32: 0x8cd1_66a5,
        offset: 0x06000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.a5",
        size: 0x2000,
        crc32: 0x4cbd_3aa3,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.c5",
        size: 0x2000,
        crc32: 0x6be3_42a6,
        offset: 0x0a000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.a6",
        size: 0x2000,
        crc32: 0x8dcd_271a,
        offset: 0x0c000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.c6",
        size: 0x2000,
        crc32: 0x4ee1_dba7,
        offset: 0x0e000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.a8",
        size: 0x2000,
        crc32: 0x7346_db8a,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.c8",
        size: 0x2000,
        crc32: 0xb787_14fc,
        offset: 0x12000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.a10",
        size: 0x2000,
        crc32: 0xb255_7102,
        offset: 0x14000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.c10",
        size: 0x2000,
        crc32: 0xc85a_ba0e,
        offset: 0x16000,
        flags: RomFlags::NONE,
    },
];

static KCHAMPVS2_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "lt.k10",
        size: 0x0100,
        crc32: 0xf683_c54a,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.k9",
        size: 0x0100,
        crc32: 0x3ddb_b6c4,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt.k8",
        size: 0x0100,
        crc32: 0xba4a_5651,
        offset: 0x0200,
        flags: RomFlags::NONE,
    },
];

static KCHAMPVS2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KCHAMPVS2_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KCHAMPVS2_AUDIO,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x08000, fill_byte: 0x00, entries: KCHAMPVS2_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x18000, fill_byte: 0x00, entries: KCHAMPVS2_GFX2 },
    RomRegionDesc { name: "proms", total_size: 0x00300, fill_byte: 0x00, entries: KCHAMPVS2_PROMS },
];

static KCHAMPVS2_DESC: RomSetDesc = RomSetDesc {
    shortname: "kchampvs2",
    parent: Some("kchampvs"),
    bios: None,
    description: "Karate Champ: Player Vs Player (US, set 2)",
    year: "1984",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: KCHAMP_SCREEN,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: true,
    regions: KCHAMPVS2_REGIONS,
};

static KCHAMPVS3_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "bs24.d13",
        size: 0x2000,
        crc32: 0x829d_a69b,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs23.d11",
        size: 0x2000,
        crc32: 0x091f_810e,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs22.d10",
        size: 0x2000,
        crc32: 0xd4df_2a52,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs21.d8",
        size: 0x2000,
        crc32: 0x8083_9912,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs20.d7",
        size: 0x2000,
        crc32: 0x623a_467b,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs19.d6",
        size: 0x4000,
        crc32: 0x43e1_96c4,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static KCHAMPVS34_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "bs00.a1",
        size: 0x2000,
        crc32: 0xc46a_8b88,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs06.c1",
        size: 0x2000,
        crc32: 0xcf89_82ff,
        offset: 0x02000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs01.a3",
        size: 0x2000,
        crc32: 0xb484_2ea9,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs07.c3",
        size: 0x2000,
        crc32: 0x8cd1_66a5,
        offset: 0x06000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs02.a5",
        size: 0x2000,
        crc32: 0x4cbd_3aa3,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs08.c5",
        size: 0x2000,
        crc32: 0x6be3_42a6,
        offset: 0x0a000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs03.a6",
        size: 0x2000,
        crc32: 0xbde8_a52b,
        offset: 0x0c000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs09.c6",
        size: 0x2000,
        crc32: 0xe9a5_f945,
        offset: 0x0e000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs04.a8",
        size: 0x2000,
        crc32: 0x7346_db8a,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs10.c8",
        size: 0x2000,
        crc32: 0xb787_14fc,
        offset: 0x12000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs05.a10",
        size: 0x2000,
        crc32: 0xb255_7102,
        offset: 0x14000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs11.c10",
        size: 0x2000,
        crc32: 0xc85a_ba0e,
        offset: 0x16000,
        flags: RomFlags::NONE,
    },
];

static KCHAMPVS3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KCHAMPVS3_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KCHAMPVS_AUDIO,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x08000, fill_byte: 0x00, entries: KCHAMPVS_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x18000, fill_byte: 0x00, entries: KCHAMPVS34_GFX2 },
    RomRegionDesc { name: "proms", total_size: 0x00300, fill_byte: 0x00, entries: KCHAMPVS_PROMS },
];

static KCHAMPVS3_DESC: RomSetDesc = RomSetDesc {
    shortname: "kchampvs3",
    parent: Some("kchampvs"),
    bios: None,
    description: "Karate Champ: Player Vs Player (US, set 3)",
    year: "1984",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: KCHAMP_SCREEN,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: true,
    regions: KCHAMPVS3_REGIONS,
};

static KCHAMPVS4_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: KCHAMPVS_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KCHAMPVS_AUDIO,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x08000, fill_byte: 0x00, entries: KCHAMPVS_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x18000, fill_byte: 0x00, entries: KCHAMPVS34_GFX2 },
    RomRegionDesc { name: "proms", total_size: 0x00300, fill_byte: 0x00, entries: KCHAMPVS_PROMS },
];

static KCHAMPVS4_DESC: RomSetDesc = RomSetDesc {
    shortname: "kchampvs4",
    parent: Some("kchampvs"),
    bios: None,
    description: "Karate Champ: Player Vs Player (US, set 4)",
    year: "1984",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: KCHAMP_SCREEN,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: true,
    regions: KCHAMPVS4_REGIONS,
};

static KARATEVS_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "br24.d13",
        size: 0x2000,
        crc32: 0xea9c_da49,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br23.d11",
        size: 0x2000,
        crc32: 0x4607_4489,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br22.d10",
        size: 0x2000,
        crc32: 0x294f_67ba,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br21.d8",
        size: 0x2000,
        crc32: 0x934e_a874,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br20.d7",
        size: 0x2000,
        crc32: 0x97d7_816a,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br19.d6",
        size: 0x4000,
        crc32: 0xdd22_39d2,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static KARATEVS_AUDIO: &[RomEntry] = &[
    RomEntry {
        name: "br18.d4",
        size: 0x2000,
        crc32: 0x00cc_b8ea,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs17.d2",
        size: 0x2000,
        crc32: 0xd710_31ad,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br16.d1",
        size: 0x2000,
        crc32: 0x2512_d961,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static KARATEVS_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "br12.k1",
        size: 0x2000,
        crc32: 0x9ed6_f00d,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs13.k3",
        size: 0x2000,
        crc32: 0x750b_66af,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br14.k5",
        size: 0x2000,
        crc32: 0xfc39_9229,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs15.k6",
        size: 0x2000,
        crc32: 0x3b6d_5de5,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];

static KARATEVS_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "br00.a1",
        size: 0x2000,
        crc32: 0xc46a_8b88,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br06.c1",
        size: 0x2000,
        crc32: 0xcf89_82ff,
        offset: 0x02000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs01.a3",
        size: 0x2000,
        crc32: 0xb484_2ea9,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs07.c3",
        size: 0x2000,
        crc32: 0x8cd1_66a5,
        offset: 0x06000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs02.a5",
        size: 0x2000,
        crc32: 0x4cbd_3aa3,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs08.c5",
        size: 0x2000,
        crc32: 0x6be3_42a6,
        offset: 0x0a000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br03.a6",
        size: 0x2000,
        crc32: 0xbde8_a52b,
        offset: 0x0c000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br09.c6",
        size: 0x2000,
        crc32: 0xe9a5_f945,
        offset: 0x0e000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs04.a8",
        size: 0x2000,
        crc32: 0x7346_db8a,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs10.c8",
        size: 0x2000,
        crc32: 0xb787_14fc,
        offset: 0x12000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs05.a10",
        size: 0x2000,
        crc32: 0xb255_7102,
        offset: 0x14000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs11.c10",
        size: 0x2000,
        crc32: 0xc85a_ba0e,
        offset: 0x16000,
        flags: RomFlags::NONE,
    },
];

static KARATEVS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: KARATEVS_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KARATEVS_AUDIO,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x08000, fill_byte: 0x00, entries: KARATEVS_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x18000, fill_byte: 0x00, entries: KARATEVS_GFX2 },
    RomRegionDesc { name: "proms", total_size: 0x00300, fill_byte: 0x00, entries: KCHAMPVS_PROMS },
];

static KARATEVS_DESC: RomSetDesc = RomSetDesc {
    shortname: "karatevs",
    parent: Some("kchampvs"),
    bios: None,
    description: "Taisen Karate Dou (Japan)",
    year: "1984",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: KCHAMP_SCREEN,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: true,
    regions: KARATEVS_REGIONS,
};

/// All static ROM set descriptors for the `kchamp` board family (9 sets).
pub static ROM_SETS: &[&RomSetDesc] = &[
    &KCHAMP_DESC,
    &KARATEDO_DESC,
    &KCHAMPTEC_DESC,
    &KARATEDA_DESC,
    &KCHAMPVS_DESC,
    &KCHAMPVS2_DESC,
    &KCHAMPVS3_DESC,
    &KCHAMPVS4_DESC,
    &KARATEVS_DESC,
];

// ---------------------------------------------------------------------------
// Hardware variant & graphics decoding helpers
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoardVariant {
    /// Original 1-Player PCB (unencrypted Z80 + 4 MHz sound Z80 + 2x AY-3-8910 + DAC08).
    OnePlayer,
    /// Arfyc Spanish bootleg (1P layout with 8.867238 MHz sound crystal).
    OnePlayerArfyc,
    /// VS PCB with 4-opcode boot patch + bit-swapped opcode decryption + MSM5205.
    VsPatched,
    /// VS PCB (`kchampvs2`) with full bit-swapped opcode decryption + MSM5205.
    VsFullCrypt,
}

impl BoardVariant {
    const fn is_vs(self) -> bool {
        matches!(self, Self::VsPatched | Self::VsFullCrypt)
    }

    const fn audio_hz(self) -> u64 {
        match self {
            Self::OnePlayer => XTAL_8M / 2,
            Self::OnePlayerArfyc => XTAL_8_86M / 2,
            Self::VsPatched | Self::VsFullCrypt => XTAL_12M / 4,
        }
    }

    const fn ay_hz(self) -> u64 {
        match self {
            Self::OnePlayer => XTAL_8M / 8,
            Self::OnePlayerArfyc => XTAL_8_86M / 8,
            Self::VsPatched | Self::VsFullCrypt => XTAL_12M / 8,
        }
    }

    const fn sound_nmi_xtal(self) -> u64 {
        match self {
            Self::OnePlayer => XTAL_8M,
            Self::OnePlayerArfyc => XTAL_8_86M,
            Self::VsPatched | Self::VsFullCrypt => 0,
        }
    }
}

#[inline]
const fn pal4bit(v: u8) -> u8 {
    let c = v & 0x0F;
    (c << 4) | c
}

fn decode_palette(proms: &[u8]) -> [[u8; 4]; 256] {
    let mut pal = [[0, 0, 0, 0xFF]; 256];
    for (i, entry) in pal.iter_mut().enumerate() {
        let r = proms.get(i).copied().unwrap_or(0);
        let g = proms.get(256 + i).copied().unwrap_or(0);
        let b = proms.get(512 + i).copied().unwrap_or(0);
        *entry = [pal4bit(r), pal4bit(g), pal4bit(b), 0xFF];
    }
    pal
}

/// Decodes 2048 8x8 2bpp background tiles from `gfx1` (plane 1 at `0x4000`, plane 0 at `0x0000`).
fn decode_bg_tiles(gfx1: &[u8]) -> DecodedGfx {
    let planes = [0x4000 * 8, 0];
    let xoff = [0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56];
    DecodedGfx::decode_layout(gfx1, 8, 8, &planes, &xoff, &yoff, 64)
}

/// Decodes 512 16x16 2bpp sprites for one Karate Champ sprite bank starting at byte `base`.
fn decode_sprite_bank(gfx2: &[u8], base: usize) -> DecodedGfx {
    let count = 512usize;
    let mut pixels = vec![0u8; count * 16 * 16];
    for t in 0..count {
        let dst_tile = t * 256;
        let off = t * 16;
        for y in 0..16 {
            let p0_l = gfx2.get(base + off + y).copied().unwrap_or(0);
            let p0_r = gfx2.get(base + 0x2000 + off + y).copied().unwrap_or(0);
            let p1_l = gfx2.get(base + 0xC000 + off + y).copied().unwrap_or(0);
            let p1_r = gfx2.get(base + 0xE000 + off + y).copied().unwrap_or(0);
            let row = dst_tile + y * 16;
            for x in 0..8 {
                let shift = 7 - x;
                let pl = (((p1_l >> shift) & 1) << 1) | ((p0_l >> shift) & 1);
                let pr = (((p1_r >> shift) & 1) << 1) | ((p0_r >> shift) & 1);
                pixels[row + x] = pl;
                pixels[row + 8 + x] = pr;
            }
        }
    }
    DecodedGfx { width: 16, height: 16, count, pixels }
}

/// Evaluates one player's dual 4-way twin-stick input byte (all active-low).
///
/// Bit layout (from MAME `kchamp.cpp`):
/// - bit 0: Left stick RIGHT
/// - bit 1: Left stick LEFT
/// - bit 2: Left stick UP
/// - bit 3: Left stick DOWN
/// - bit 4: Right stick RIGHT
/// - bit 5: Right stick LEFT
/// - bit 6: Right stick UP
/// - bit 7: Right stick DOWN
fn read_twin_stick(input: &FrameInput, player: usize) -> u8 {
    let pad = input.pads[player.min(3)];
    let axes = input.axes[player.min(3)];

    // Left stick: digital D-pad OR left analog stick (4-way dominant axis when pushed past deadzone).
    let mut l_right = pad.has(ArcadePad::RIGHT);
    let mut l_left = pad.has(ArcadePad::LEFT);
    let mut l_up = pad.has(ArcadePad::UP);
    let mut l_down = pad.has(ArcadePad::DOWN);
    let lx = axes[0];
    let ly = axes[1];
    if lx.saturating_abs() > ANALOG_DEADZONE || ly.saturating_abs() > ANALOG_DEADZONE {
        if lx.saturating_abs() >= ly.saturating_abs() {
            if lx > ANALOG_DEADZONE {
                l_right = true;
            } else if lx < -ANALOG_DEADZONE {
                l_left = true;
            }
        } else if ly > ANALOG_DEADZONE {
            l_up = true;
        } else if ly < -ANALOG_DEADZONE {
            l_down = true;
        }
    }
    if l_left && l_right {
        l_left = false;
        l_right = false;
    }
    if l_up && l_down {
        l_up = false;
        l_down = false;
    }

    // Right stick: right analog stick OR face-button diamond
    // (BTN4 = Up, BTN1 = Down, BTN3 = Left, BTN2 = Right).
    let mut r_right = pad.has(ArcadePad::BTN2);
    let mut r_left = pad.has(ArcadePad::BTN3);
    let mut r_up = pad.has(ArcadePad::BTN4);
    let mut r_down = pad.has(ArcadePad::BTN1);
    let rx = axes[2];
    let ry = axes[3];
    if rx.saturating_abs() > ANALOG_DEADZONE || ry.saturating_abs() > ANALOG_DEADZONE {
        if rx.saturating_abs() >= ry.saturating_abs() {
            if rx > ANALOG_DEADZONE {
                r_right = true;
            } else if rx < -ANALOG_DEADZONE {
                r_left = true;
            }
        } else if ry > ANALOG_DEADZONE {
            r_up = true;
        } else if ry < -ANALOG_DEADZONE {
            r_down = true;
        }
    }
    if r_left && r_right {
        r_left = false;
        r_right = false;
    }
    if r_up && r_down {
        r_up = false;
        r_down = false;
    }

    let mut byte = 0xFFu8;
    if l_right {
        byte &= !0x01;
    }
    if l_left {
        byte &= !0x02;
    }
    if l_up {
        byte &= !0x04;
    }
    if l_down {
        byte &= !0x08;
    }
    if r_right {
        byte &= !0x10;
    }
    if r_left {
        byte &= !0x20;
    }
    if r_up {
        byte &= !0x40;
    }
    if r_down {
        byte &= !0x80;
    }
    byte
}

fn read_system_port(input: &FrameInput) -> u8 {
    let mut byte = 0xFFu8;
    if input.pads[0].has(ArcadePad::COIN) {
        byte &= !0x01;
    }
    if input.pads[1].has(ArcadePad::COIN) {
        byte &= !0x02;
    }
    if input.pads[0].has(ArcadePad::START) {
        byte &= !0x04;
    }
    if input.pads[1].has(ArcadePad::START) {
        byte &= !0x08;
    }
    byte
}

fn build_dsw(variant: BoardVariant, config: &DriverConfig) -> u8 {
    if variant.is_vs() {
        // VS default: Coin B 1C/1C (0x03), Coin A 1C/1C (0x0C), Difficulty Hard (0x10),
        // Demo Sounds On (0x00), Free Play Off (0x80) => 0x9F.
        let mut dsw = if config.dip_a != 0 { config.dip_a } else { 0x9F };
        match config.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => dsw = (dsw & !0x30) | 0x30,
            Difficulty::Normal => dsw = (dsw & !0x30) | 0x20,
            Difficulty::Hard => dsw = (dsw & !0x30) | 0x10,
            Difficulty::Hardest => dsw &= !0x30,
        }
        if config.free_play {
            dsw &= !0x80;
        }
        dsw
    } else {
        // 1P default: Coin B 1C/1C (0x03), Coin A 1C/1C (0x0C), Difficulty Normal (0x10),
        // Free Play Off (0x20), Demo Sounds On (0x00), Cabinet Upright (0x00) => 0x3F.
        let mut dsw = if config.dip_a != 0 { config.dip_a } else { 0x3F };
        match config.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => dsw |= 0x10,
            Difficulty::Hard | Difficulty::Hardest => dsw &= !0x10,
        }
        if config.free_play {
            dsw &= !0x20;
        }
        dsw
    }
}

// ---------------------------------------------------------------------------
// Hardware state & CPU bus adapters
// ---------------------------------------------------------------------------

struct KchampHw {
    desc: &'static RomSetDesc,
    variant: BoardVariant,

    // Immutable ROM / decoded tables
    main_rom: Vec<u8>,
    decrypted_opcodes: Vec<u8>,
    audio_rom: Vec<u8>,
    bg_tiles: DecodedGfx,
    sprite_banks: [DecodedGfx; 3],
    palette: [[u8; 4]; 256],

    // RAM
    main_ram_lo: Vec<u8>, // 1P: 0xC000..=0xDFFF (8 KiB); VS: 0xC000..=0xCFFF (4 KiB)
    videoram: Vec<u8>,    // 1 KiB
    colorram: Vec<u8>,    // 1 KiB
    spriteram: Vec<u8>,   // 256 B
    main_ram_hi: Vec<u8>, // 1P: 0xEB00..=0xFFFF (0x1500 B); VS: 0xD900..=0xDFFF (0x700 B)
    audio_ram: Vec<u8>,   // 1P: 0xE000..=0xE2FF (0x300 B); VS: 0x6000..=0xFFFF (0xA000 B)

    // Latches and control lines
    flip_screen: bool,
    nmi_enable: bool,
    sound_nmi_enable: bool,
    sound_reset_held: bool,
    sound_reset_pulse: bool,
    soundlatch: u8,
    sound_irq: bool,

    // Sound chips and sample state
    ay: [Ym2149; 2],
    ay_addr: [u8; 2],
    dac_val: u8,
    msm: Msm5205,
    adpcm_byte: u8,
    msm_play_lo_nibble: bool,
    audio_nmi_pending: bool,

    // Input snapshot & config
    p1_port: u8,
    p2_port: u8,
    sys_port: u8,
    dsw_port: u8,
    cpu_speed_percent: u32,
}

impl KchampHw {
    fn reset(&mut self) {
        self.main_ram_lo.fill(0);
        self.videoram.fill(0);
        self.colorram.fill(0);
        self.spriteram.fill(0);
        self.main_ram_hi.fill(0);
        self.audio_ram.fill(0);

        self.flip_screen = false;
        self.nmi_enable = false;
        self.sound_nmi_enable = false;
        self.sound_reset_held = false;
        self.sound_reset_pulse = false;
        self.soundlatch = 0;
        self.sound_irq = false;

        self.ay = [Ym2149::ay38910(), Ym2149::ay38910()];
        self.ay_addr = [0; 2];
        self.dac_val = 0x80;
        self.msm.reset();
        self.msm.set_bit_width(BitWidth::Bit4);
        self.msm.set_prescaler_code(0); // S96_4B -> /96 = 3906.25 Hz
        self.msm.set_reset(true);
        self.adpcm_byte = 0;
        self.msm_play_lo_nibble = true;
        self.audio_nmi_pending = false;
    }

    fn sound_control_vs_w(&mut self, data: u8) {
        self.msm.set_reset((data & 0x01) == 0);
        self.sound_nmi_enable = (data & 0x02) != 0;
        if !self.sound_nmi_enable {
            self.audio_nmi_pending = false;
        }
    }

    fn update_msm_nibble(&mut self) {
        // LS157 ab_w puts high nibble in A (select=0) and low nibble in B (select=1).
        let nibble = if self.msm_play_lo_nibble {
            self.adpcm_byte & 0x0F
        } else {
            (self.adpcm_byte >> 4) & 0x0F
        };
        self.msm.write_data(nibble);
    }

    fn on_msm_vck(&mut self) {
        self.msm_play_lo_nibble = !self.msm_play_lo_nibble;
        self.update_msm_nibble();
        if self.msm_play_lo_nibble && self.sound_nmi_enable {
            self.audio_nmi_pending = true;
        }
    }

    fn render_screen(&self, screen: &mut DecoScreen) {
        // 1. Background 32x32 8x8 2bpp tilemap (visible y in 16..240 -> fb row 0..224).
        let flip = self.flip_screen;
        for ty in 0..32usize {
            let screen_y_base = if flip { (31 - ty) * 8 } else { ty * 8 };
            if screen_y_base + 8 <= VISIBLE_Y_MIN as usize
                || screen_y_base >= VISIBLE_Y_MAX as usize
            {
                continue;
            }
            for tx in 0..32usize {
                let idx = ty * 32 + tx;
                let vram = usize::from(self.videoram[idx]);
                let cram = usize::from(self.colorram[idx]);
                let code = vram | ((cram & 0x07) << 8);
                let color = (cram >> 3) & 0x1F;
                let pal_base = 128 + color * 4;
                let tile = self.bg_tiles.tile(code);
                if tile.len() < 64 {
                    continue;
                }
                let screen_x_base = if flip { (31 - tx) * 8 } else { tx * 8 };
                for py in 0..8usize {
                    let sy = screen_y_base + if flip { 7 - py } else { py };
                    if sy < VISIBLE_Y_MIN as usize || sy >= VISIBLE_Y_MAX as usize {
                        continue;
                    }
                    let fb_y = (sy - VISIBLE_Y_MIN as usize) as u32;
                    let row = py * 8;
                    for px in 0..8usize {
                        let sx = screen_x_base + if flip { 7 - px } else { px };
                        let pix = usize::from(tile[row + px]);
                        let rgba = self.palette[(pal_base + pix) & 0xFF];
                        screen.set_pixel(sx as u32, fb_y, rgba);
                    }
                }
            }
        }

        // 2. 64 16x16 2bpp sprites (forward scan, matching MAME kchamp_v.cpp).
        let (dx, dy) = if self.variant.is_vs() { (0i32, 0i32) } else { (-8i32, 7i32) };
        for offs in (0..0x100usize).step_by(4) {
            let y_raw = i32::from(self.spriteram[offs]);
            let tile_lo = usize::from(self.spriteram[offs + 1]);
            let attr = self.spriteram[offs + 2];
            let x_raw = i32::from(self.spriteram[offs + 3]);

            let bank = 1 + usize::from((attr & 0x60) >> 5);
            if !(1..=3).contains(&bank) {
                continue;
            }
            let code = tile_lo | (usize::from(attr & 0x10) << 4);
            let color = usize::from(attr & 0x0F);
            let pal_base = color * 4;
            let mut flipx = false;
            let mut flipy = (attr & 0x80) != 0;
            let mut sx = x_raw + dx;
            let mut sy = 240 - y_raw + dy;

            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            let tile = self.sprite_banks[bank - 1].tile(code);
            if tile.len() < 256 {
                continue;
            }
            for py in 0..16i32 {
                let dst_y = sy + py;
                if !(VISIBLE_Y_MIN..VISIBLE_Y_MAX).contains(&dst_y) {
                    continue;
                }
                let src_y = if flipy { 15 - py } else { py } as usize;
                let row = src_y * 16;
                let fb_y = (dst_y - VISIBLE_Y_MIN) as u32;
                for px in 0..16i32 {
                    let dst_x = sx + px;
                    if !(0..SCREEN_W as i32).contains(&dst_x) {
                        continue;
                    }
                    let src_x = if flipx { 15 - px } else { px } as usize;
                    let pix = usize::from(tile[row + src_x]);
                    if pix == 0 {
                        continue;
                    }
                    let rgba = self.palette[(pal_base + pix) & 0xFF];
                    screen.set_pixel(dst_x as u32, fb_y, rgba);
                }
            }
        }
    }
}

struct MainBus<'a>(&'a mut KchampHw);

impl Z80Bus for MainBus<'_> {
    fn fetch(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        if self.0.variant.is_vs() {
            match address {
                0x0000..=0xBFFF | 0xE000..=0xFFFF => self.0.decrypted_opcodes[a],
                _ => self.read(address, _at),
            }
        } else {
            self.read(address, _at)
        }
    }

    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        if self.0.variant.is_vs() {
            match address {
                0x0000..=0xBFFF | 0xE000..=0xFFFF => self.0.main_rom[a],
                0xC000..=0xCFFF => self.0.main_ram_lo[a - 0xC000],
                0xD000..=0xD3FF => self.0.videoram[a - 0xD000],
                0xD400..=0xD7FF => self.0.colorram[a - 0xD400],
                0xD800..=0xD8FF => self.0.spriteram[a - 0xD800],
                0xD900..=0xDFFF => self.0.main_ram_hi[a - 0xD900],
            }
        } else {
            match address {
                0x0000..=0xBFFF => self.0.main_rom[a],
                0xC000..=0xDFFF => self.0.main_ram_lo[a - 0xC000],
                0xE000..=0xE3FF => self.0.videoram[a - 0xE000],
                0xE400..=0xE7FF => self.0.colorram[a - 0xE400],
                0xE800..=0xE9FF => 0xFF,
                0xEA00..=0xEAFF => self.0.spriteram[a - 0xEA00],
                0xEB00..=0xFFFF => self.0.main_ram_hi[a - 0xEB00],
            }
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        if self.0.variant.is_vs() {
            match address {
                0xC000..=0xCFFF => self.0.main_ram_lo[a - 0xC000] = value,
                0xD000..=0xD3FF => self.0.videoram[a - 0xD000] = value,
                0xD400..=0xD7FF => self.0.colorram[a - 0xD400] = value,
                0xD800..=0xD8FF => self.0.spriteram[a - 0xD800] = value,
                0xD900..=0xDFFF => self.0.main_ram_hi[a - 0xD900] = value,
                _ => {}
            }
        } else {
            match address {
                0xC000..=0xDFFF => self.0.main_ram_lo[a - 0xC000] = value,
                0xE000..=0xE3FF => self.0.videoram[a - 0xE000] = value,
                0xE400..=0xE7FF => self.0.colorram[a - 0xE400] = value,
                0xEA00..=0xEAFF => self.0.spriteram[a - 0xEA00] = value,
                0xEB00..=0xFFFF => self.0.main_ram_hi[a - 0xEB00] = value,
                _ => {}
            }
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        if self.0.variant.is_vs() {
            match p {
                0x00 => self.0.p1_port,
                0x40 => self.0.p2_port,
                0x80 => self.0.sys_port,
                0xC0 => self.0.dsw_port,
                _ => 0xFF,
            }
        } else {
            match p {
                0x80 => self.0.dsw_port,
                0x90 => self.0.p1_port,
                0x98 => self.0.p2_port,
                0xA0 => self.0.sys_port,
                0xA8 => {
                    self.0.sound_reset_pulse = true;
                    0x00
                }
                _ => 0xFF,
            }
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        if self.0.variant.is_vs() {
            match p {
                0x00..=0x07 => {
                    let bit = (value & 1) != 0;
                    match p & 7 {
                        0 => self.0.flip_screen = bit,
                        1 => self.0.nmi_enable = bit,
                        2 => {
                            if !bit {
                                self.0.sound_reset_held = true;
                                self.0.ay = [Ym2149::ay38910(), Ym2149::ay38910()];
                                self.0.sound_control_vs_w(0);
                            } else {
                                if self.0.sound_reset_held {
                                    self.0.sound_reset_pulse = true;
                                }
                                self.0.sound_reset_held = false;
                            }
                        }
                        _ => {}
                    }
                }
                0x40 => {
                    self.0.soundlatch = value;
                    self.0.sound_irq = true;
                }
                _ => {}
            }
        } else {
            match p {
                0x80..=0x87 => {
                    let bit = (value & 1) != 0;
                    match p & 7 {
                        0 => self.0.flip_screen = bit,
                        1 => self.0.nmi_enable = bit,
                        _ => {}
                    }
                }
                0xA8 => {
                    self.0.soundlatch = value;
                    self.0.sound_irq = true;
                }
                _ => {}
            }
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }
}

struct AudioBus<'a>(&'a mut KchampHw);

impl Z80Bus for AudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        if self.0.variant.is_vs() {
            match address {
                0x0000..=0x5FFF => self.0.audio_rom[a],
                0x6000..=0xFFFF => self.0.audio_ram[a - 0x6000],
            }
        } else {
            match address {
                0x0000..=0xDFFF => self.0.audio_rom[a],
                0xE000..=0xE2FF => self.0.audio_ram[a - 0xE000],
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        if self.0.variant.is_vs() {
            if address >= 0x6000 {
                self.0.audio_ram[a - 0x6000] = value;
            }
        } else if (0xE000..=0xE2FF).contains(&address) {
            self.0.audio_ram[a - 0xE000] = value;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        if self.0.variant.is_vs() {
            if p == 0x01 {
                self.0.sound_irq = false;
                return self.0.soundlatch;
            }
        } else if p == 0x06 {
            self.0.sound_irq = false;
            return self.0.soundlatch;
        }
        0xFF
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        // Both 1P and VS wire AY1 data/addr to ports 0/1 and AY2 data/addr to ports 2/3.
        match p {
            0x00 => {
                let reg = self.0.ay_addr[0];
                self.0.ay[0].write(reg, value);
            }
            0x01 => self.0.ay_addr[0] = value & 0x0F,
            0x02 => {
                let reg = self.0.ay_addr[1];
                self.0.ay[1].write(reg, value);
            }
            0x03 => self.0.ay_addr[1] = value & 0x0F,
            0x04 => {
                if self.0.variant.is_vs() {
                    self.0.adpcm_byte = value;
                    self.0.update_msm_nibble();
                } else {
                    self.0.dac_val = value;
                }
            }
            0x05 => {
                if self.0.variant.is_vs() {
                    self.0.sound_control_vs_w(value);
                } else {
                    self.0.sound_nmi_enable = (value & 0x80) != 0;
                    if !self.0.sound_nmi_enable {
                        self.0.audio_nmi_pending = false;
                    }
                }
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.sound_irq
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.0.audio_nmi_pending {
            self.0.audio_nmi_pending = false;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.audio_nmi_pending { at } else { u64::MAX }
    }
}

// ---------------------------------------------------------------------------
// Top-level ArcadeDriver implementation
// ---------------------------------------------------------------------------

struct KchampDriver {
    main_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,
    hw: KchampHw,
    screen: DecoScreen,
    mixer: AudioMixer,

    // Fractional timing accumulators (serialized for exact determinism)
    main_cyc_rem: u64,
    audio_cyc_rem: u64,
    ay_clk_rem: u64,
    ay_sub_clks: u8,
    msm_clk_rem: u64,
    nmi_tick_acc: u64,
    frame_sample_rem: u64,

    // DC-blocking high-pass filter for AY + DAC output
    dc_prev_x: f32,
    dc_prev_y: f32,

    // Reusable scratch buffer
    mono_buf: Vec<i16>,
}

impl KchampDriver {
    fn step_audio_sample(&mut self, sample_rate: u64, render_audio: bool) {
        if self.hw.sound_reset_pulse {
            self.hw.sound_reset_pulse = false;
            self.audio_cpu.reset();
        }

        // Advance audio Z80 for one 44.1 kHz sample period.
        let audio_hz = self.hw.variant.audio_hz();
        let num = audio_hz + self.audio_cyc_rem;
        let audio_cycles = num / sample_rate;
        self.audio_cyc_rem = num % sample_rate;

        if !self.hw.sound_reset_held && audio_cycles > 0 {
            let target = self.audio_cpu.cycles() + audio_cycles;
            let mut bus = AudioBus(&mut self.hw);
            self.audio_cpu.run(&mut bus, target);
        }

        // Periodic sound NMI (1P) or MSM5205 VCK clocking (VS).
        if self.hw.variant.is_vs() {
            let mnum = MSM_HZ + self.msm_clk_rem;
            let mclks = (mnum / sample_rate) as u32;
            self.msm_clk_rem = mnum % sample_rate;
            if mclks > 0 {
                let edges = self.hw.msm.step_clocks(mclks);
                for _ in 0..edges {
                    self.hw.on_msm_vck();
                }
            }
        } else {
            // Periodic NMI every 0x10000 ticks of sound crystal (8 MHz -> ~122.07 Hz).
            let xtal = self.hw.variant.sound_nmi_xtal();
            self.nmi_tick_acc += xtal;
            let period = 0x10000u64 * sample_rate;
            if self.nmi_tick_acc >= period {
                self.nmi_tick_acc -= period;
                if self.hw.sound_nmi_enable && !self.hw.sound_reset_held {
                    self.hw.audio_nmi_pending = true;
                }
            }
        }

        // Clock both AY-3-8910 chips for one sample period.
        let ay_num = self.hw.variant.ay_hz() + self.ay_clk_rem;
        let ay_clks = ay_num / sample_rate;
        self.ay_clk_rem = ay_num % sample_rate;

        let total = u64::from(self.ay_sub_clks) + ay_clks;
        let steps = total / u64::from(AY_CLOCKS_PER_STEP);
        self.ay_sub_clks = (total % u64::from(AY_CLOCKS_PER_STEP)) as u8;

        if !render_audio {
            let step_clks = (steps * u64::from(AY_CLOCKS_PER_STEP)) as u32;
            if step_clks > 0 {
                self.hw.ay[0].clock_many(step_clks);
                self.hw.ay[1].clock_many(step_clks);
            }
            return;
        }

        let ay_avg = if steps > 0 {
            let mut acc = 0.0f32;
            let clk = u32::from(AY_CLOCKS_PER_STEP);
            for _ in 0..steps {
                self.hw.ay[0].clock_many(clk);
                self.hw.ay[1].clock_many(clk);
                acc += self.hw.ay[0].output() + self.hw.ay[1].output();
            }
            acc / (steps as f32)
        } else {
            self.hw.ay[0].output() + self.hw.ay[1].output()
        };

        // Mix AY (2x 0.3 gain) + DAC08 (1P) or MSM5205 (VS).
        let raw_ay = ay_avg * 0.30;
        let hp_ay = raw_ay - self.dc_prev_x + 0.995 * self.dc_prev_y;
        self.dc_prev_x = raw_ay;
        self.dc_prev_y = hp_ay;

        let mut mixed = hp_ay * 8_000.0;
        if self.hw.variant.is_vs() {
            mixed += f32::from(self.hw.msm.output()) * 0.45;
        } else {
            let dac_signed = f32::from(self.hw.dac_val) - 128.0;
            mixed += dac_signed * 90.0;
        }
        self.mono_buf.push(mixed.clamp(-32_768.0, 32_767.0) as i16);
    }
}

impl ArcadeDriver for KchampDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.hw.desc
    }

    fn hardware_summary(&self) -> String {
        match self.hw.variant {
            BoardVariant::OnePlayer => {
                "Z80 @ 3.00 MHz + Z80 @ 4.00 MHz, 2x AY-3-8910 + DAC08, 256x224 ROT90".to_owned()
            }
            BoardVariant::OnePlayerArfyc => {
                "Z80 @ 3.00 MHz + Z80 @ 4.43 MHz, 2x AY-3-8910 + DAC08, 256x224 ROT90".to_owned()
            }
            BoardVariant::VsPatched | BoardVariant::VsFullCrypt => {
                "Encrypted Z80 @ 3.00 MHz + Z80 @ 3.00 MHz, 2x AY-3-8910 + MSM5205, 256x224 ROT90"
                    .to_owned()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.p1_port = read_twin_stick(input, 0);
        self.hw.p2_port = read_twin_stick(input, 1);
        self.hw.sys_port = read_system_port(input);
        if input.dip_a != 0 {
            self.hw.dsw_port = input.dip_a;
        }

        let sample_rate = u64::from(DEFAULT_SAMPLE_RATE);
        let rate_milli = sample_rate * 1_000;
        let snum = rate_milli + self.frame_sample_rem;
        let stereo_frames = (snum / REFRESH_HZ_MILLI) as usize;
        self.frame_sample_rem = snum % REFRESH_HZ_MILLI;

        self.mono_buf.clear();
        let main_hz_scaled = MAIN_HZ * u64::from(self.hw.cpu_speed_percent.clamp(25, 400)) / 100;
        let main_denom = REFRESH_HZ_MILLI * u64::from(TOTAL_SCANLINES);

        let mut samples_done = 0usize;
        for line in 0..TOTAL_SCANLINES {
            // 1. Run main Z80 for one scanline.
            let mnum = main_hz_scaled * 1_000 + self.main_cyc_rem;
            let main_cycles = mnum / main_denom;
            self.main_cyc_rem = mnum % main_denom;
            if main_cycles > 0 {
                let target = self.main_cpu.cycles() + main_cycles;
                let mut bus = MainBus(&mut self.hw);
                self.main_cpu.run(&mut bus, target);
            }

            // 2. Fire VBlank NMI on scanline 240 when enabled.
            if line == VBLANK_SCANLINE && self.hw.nmi_enable {
                self.main_cpu.nmi();
            }

            // 3. Interleave audio CPU + sound chips at 44.1 kHz sample granularity.
            let target_samples =
                (((line + 1) as usize) * stereo_frames) / (TOTAL_SCANLINES as usize);
            while samples_done < target_samples {
                self.step_audio_sample(sample_rate, render_audio);
                samples_done += 1;
            }
        }

        if render_video {
            self.hw.render_screen(&mut self.screen);
        }

        if render_audio {
            self.mixer.begin_frame(stereo_frames);
            self.mixer.mix_resampled_mono(&self.mono_buf, 256);
            let _ = self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.hw.reset();
        self.main_cpu.reset();
        self.audio_cpu.reset();
        self.mixer.reset();
        self.main_cyc_rem = 0;
        self.audio_cyc_rem = 0;
        self.ay_clk_rem = 0;
        self.ay_sub_clks = 0;
        self.msm_clk_rem = 0;
        self.nmi_tick_acc = 0;
        self.frame_sample_rem = 0;
        self.dc_prev_x = 0.0;
        self.dc_prev_y = 0.0;
        self.mono_buf.clear();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.dsw_port = build_dsw(self.hw.variant, config);
        self.hw.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
    }

    fn fast_boot_frames(&self) -> usize {
        90
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KCHP", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.hw.main_ram_lo.state(io);
            self.hw.videoram.state(io);
            self.hw.colorram.state(io);
            self.hw.spriteram.state(io);
            self.hw.main_ram_hi.state(io);
            self.hw.audio_ram.state(io);
            self.hw.flip_screen.state(io);
            self.hw.nmi_enable.state(io);
            self.hw.sound_nmi_enable.state(io);
            self.hw.sound_reset_held.state(io);
            self.hw.sound_reset_pulse.state(io);
            self.hw.soundlatch.state(io);
            self.hw.sound_irq.state(io);
            self.hw.ay[0].state(io);
            self.hw.ay[1].state(io);
            self.hw.ay_addr.state(io);
            self.hw.dac_val.state(io);
            self.hw.msm.state(io);
            self.hw.adpcm_byte.state(io);
            self.hw.msm_play_lo_nibble.state(io);
            self.hw.audio_nmi_pending.state(io);
            self.main_cyc_rem.state(io);
            self.audio_cyc_rem.state(io);
            self.ay_clk_rem.state(io);
            self.ay_sub_clks.state(io);
            self.msm_clk_rem.state(io);
            self.nmi_tick_acc.state(io);
            self.frame_sample_rem.state(io);
            self.dc_prev_x.state(io);
            self.dc_prev_y.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.main_ram_lo)
    }
}

/// Creates a Karate Champ (`kchamp` / `kchampvs`) arcade board driver instance.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let variant = match rom_set.desc.shortname {
        "kchamp" | "karatedo" | "kchamptec" => BoardVariant::OnePlayer,
        "karateda" => BoardVariant::OnePlayerArfyc,
        "kchampvs" | "kchampvs3" | "kchampvs4" | "karatevs" => BoardVariant::VsPatched,
        "kchampvs2" => BoardVariant::VsFullCrypt,
        other => return Err(format!("unsupported kchamp set '{other}'")),
    };

    let mut main_rom =
        rom_set.region("maincpu").ok_or_else(|| "missing maincpu ROM region".to_owned())?.to_vec();
    main_rom.resize(0x10000, 0xFF);

    let mut audio_rom = rom_set
        .region("audiocpu")
        .ok_or_else(|| "missing audiocpu ROM region".to_owned())?
        .to_vec();
    audio_rom.resize(0x10000, 0xFF);

    let gfx1 = rom_set.region("gfx1").ok_or_else(|| "missing gfx1 ROM region".to_owned())?;
    let gfx2 = rom_set.region("gfx2").ok_or_else(|| "missing gfx2 ROM region".to_owned())?;
    let proms = rom_set.region("proms").ok_or_else(|| "missing proms ROM region".to_owned())?;

    let mut decrypted_opcodes = vec![0xFFu8; 0x10000];
    if variant.is_vs() {
        // Relocate second 8 KiB of bs19.d6 / lt.d6 / br19.d6 from 0xC000..0xE000 to 0xE000..0x10000.
        let upper = main_rom[0xC000..0xE000].to_vec();
        main_rom[0xE000..0x10000].copy_from_slice(&upper);
        main_rom[0xC000..0xE000].fill(0xFF);

        // Decrypt Z80 opcodes: swap bits 7/5 and 3/1 across the 64 KiB address space.
        for a in 0..0x10000 {
            let b = main_rom[a];
            decrypted_opcodes[a] = (b & 0x55) | ((b & 0x88) >> 2) | ((b & 0x22) << 2);
        }

        if variant == BoardVariant::VsPatched {
            // First 4 executed opcodes are unencrypted, with 2nd jump low address XOR 0xEE.
            decrypted_opcodes[0] = main_rom[0];
            let a1 = usize::from(main_rom[1]) | (usize::from(main_rom[2]) << 8);
            decrypted_opcodes[a1] = main_rom[a1];
            main_rom[(a1 + 1) & 0xFFFF] ^= 0xEE;
            let a2 = usize::from(main_rom[(a1 + 1) & 0xFFFF])
                | (usize::from(main_rom[(a1 + 2) & 0xFFFF]) << 8);
            decrypted_opcodes[a2] = main_rom[a2];
            let a3 = (a2 + 2) & 0xFFFF;
            decrypted_opcodes[a3] = main_rom[a3];
        }
    }

    let bg_tiles = decode_bg_tiles(gfx1);
    let sprite_banks = [
        decode_sprite_bank(gfx2, 0x08000),
        decode_sprite_bank(gfx2, 0x04000),
        decode_sprite_bank(gfx2, 0x00000),
    ];
    let palette = decode_palette(proms);

    let (ram_lo_len, ram_hi_len, audio_ram_len) =
        if variant.is_vs() { (0x1000, 0x0700, 0xA000) } else { (0x2000, 0x1500, 0x0300) };

    let mut hw = KchampHw {
        desc: rom_set.desc,
        variant,
        main_rom,
        decrypted_opcodes,
        audio_rom,
        bg_tiles,
        sprite_banks,
        palette,
        main_ram_lo: vec![0; ram_lo_len],
        videoram: vec![0; 0x0400],
        colorram: vec![0; 0x0400],
        spriteram: vec![0; 0x0100],
        main_ram_hi: vec![0; ram_hi_len],
        audio_ram: vec![0; audio_ram_len],
        flip_screen: false,
        nmi_enable: false,
        sound_nmi_enable: false,
        sound_reset_held: false,
        sound_reset_pulse: false,
        soundlatch: 0,
        sound_irq: false,
        ay: [Ym2149::ay38910(), Ym2149::ay38910()],
        ay_addr: [0; 2],
        dac_val: 0x80,
        msm: Msm5205::new(),
        adpcm_byte: 0,
        msm_play_lo_nibble: true,
        audio_nmi_pending: false,
        p1_port: 0xFF,
        p2_port: 0xFF,
        sys_port: 0xFF,
        dsw_port: build_dsw(variant, config),
        cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
    };
    hw.reset();

    let mut drv = KchampDriver {
        main_cpu: crate::z80::power_on(),
        audio_cpu: crate::z80::power_on(),
        hw,
        screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        main_cyc_rem: 0,
        audio_cyc_rem: 0,
        ay_clk_rem: 0,
        ay_sub_clks: 0,
        msm_clk_rem: 0,
        nmi_tick_acc: 0,
        frame_sample_rem: 0,
        dc_prev_x: 0.0,
        dc_prev_y: 0.0,
        mono_buf: Vec::with_capacity(1024),
    };
    drv.reset();
    Ok(Box::new(drv))
}
