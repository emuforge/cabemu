//! DECO Cassette System (`decocass`) hardware family driver.
//!
//! Covers 56 playable sets (55 DECO Cassette games across Dongle Types 1, 2,
//! 3, 4, 5, and No-Dongle, plus David Widel's ROM multigame `decomult`).
//!
//! All cassette games boot directly through a clean-room DECO Cassette loader
//! HLE that decrypts the cassette image with the game's dongle logic, unpacks
//! its four payload sections (main RAM / char RAM, tile RAM, object RAM, and
//! audio RAM), and installs minimal clean-room 6502 vector trampolines at main
//! `$F000..=$FFFF` and audio `$F800..=$FFFF`. Zero external `decocass.zip` BIOS
//! files are required.
//!
//! Hardware reference: audited MAME `mame0289` `src/mame/dataeast/decocass.cpp`,
//! `decocass_m.cpp`, `decocass_v.cpp`, `decocass_tape.cpp` (`GPL-2.0+`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::Framebuffer;
use forge_6502::{Bus as Bus6502, Cpu as Cpu6502, Variant as Cpu6502Variant};
use forge_deco16::{Bus as Deco16Bus, Config as Deco16Config, Cpu as Deco16Cpu, DecryptorConfig};
use forge_state::{StateIo, Stateful};

use super::decocass_roms;
use super::sound::{DualAySynth, pal2bit, pal3bit};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Driver identifier string for the DECO Cassette System family.
pub const DRIVER_ID: &str = "decocass";

/// Master clock (12 MHz).
const MASTER_CLOCK: u64 = 12_000_000;
/// Pixel clock (`HCLK = MASTER_CLOCK / 2 = 6 MHz`).
const HCLK: u64 = MASTER_CLOCK / 2;
/// AY-3-8910 clock (`HCLK2 = HCLK / 4 = 1.5 MHz`).
const AY_CLOCK: u64 = HCLK / 4;

/// Total horizontal pixels per scanline.
const HTOTAL: u32 = 384;
/// Total vertical scanlines per frame.
const VTOTAL: u32 = 272;
/// Visible width in pixels.
const VIS_W: u32 = 256;
/// Visible height in pixels (`y = 8..248`).
const VIS_H: u32 = 240;
/// First visible scanline.
const VIS_Y_START: u32 = 8;
/// Exclusive end visible scanline.
const VIS_Y_END: u32 = 248;

/// Exact cycles per scanline (`384` pixel clocks divides all three clocks evenly).
const MAIN_CYCLES_PER_LINE: u32 = HTOTAL / 8; // 48 (750 kHz)
const AUDIO_CYCLES_PER_LINE: u32 = HTOTAL / 12; // 32 (500 kHz)
const AY_CYCLES_PER_LINE: u64 = (HTOTAL / 4) as u64; // 96 (1.5 MHz)

/// Exact refresh rate in milli-Hz (`6_000_000_000 / (384 * 272) = 57_445 mHz`).
const REFRESH_HZ_MILLI: u64 = (HCLK * 1_000) / ((HTOTAL as u64) * (VTOTAL as u64));

/// Background tilemap address mapping (`decocass_v.cpp` `tile_offset[32*32]`).
#[rustfmt::skip]
const TILE_OFFSET: [u16; 32 * 32] = [
    0x078,0x079,0x07a,0x07b,0x07c,0x07d,0x07e,0x07f,0x0ff,0x0fe,0x0fd,0x0fc,0x0fb,0x0fa,0x0f9,0x0f8,0x278,0x279,0x27a,0x27b,0x27c,0x27d,0x27e,0x27f,0x2ff,0x2fe,0x2fd,0x2fc,0x2fb,0x2fa,0x2f9,0x2f8,
    0x070,0x071,0x072,0x073,0x074,0x075,0x076,0x077,0x0f7,0x0f6,0x0f5,0x0f4,0x0f3,0x0f2,0x0f1,0x0f0,0x270,0x271,0x272,0x273,0x274,0x275,0x276,0x277,0x2f7,0x2f6,0x2f5,0x2f4,0x2f3,0x2f2,0x2f1,0x2f0,
    0x068,0x069,0x06a,0x06b,0x06c,0x06d,0x06e,0x06f,0x0ef,0x0ee,0x0ed,0x0ec,0x0eb,0x0ea,0x0e9,0x0e8,0x268,0x269,0x26a,0x26b,0x26c,0x26d,0x26e,0x26f,0x2ef,0x2ee,0x2ed,0x2ec,0x2eb,0x2ea,0x2e9,0x2e8,
    0x060,0x061,0x062,0x063,0x064,0x065,0x066,0x067,0x0e7,0x0e6,0x0e5,0x0e4,0x0e3,0x0e2,0x0e1,0x0e0,0x260,0x261,0x262,0x263,0x264,0x265,0x266,0x267,0x2e7,0x2e6,0x2e5,0x2e4,0x2e3,0x2e2,0x2e1,0x2e0,
    0x058,0x059,0x05a,0x05b,0x05c,0x05d,0x05e,0x05f,0x0df,0x0de,0x0dd,0x0dc,0x0db,0x0da,0x0d9,0x0d8,0x258,0x259,0x25a,0x25b,0x25c,0x25d,0x25e,0x25f,0x2df,0x2de,0x2dd,0x2dc,0x2db,0x2da,0x2d9,0x2d8,
    0x050,0x051,0x052,0x053,0x054,0x055,0x056,0x057,0x0d7,0x0d6,0x0d5,0x0d4,0x0d3,0x0d2,0x0d1,0x0d0,0x250,0x251,0x252,0x253,0x254,0x255,0x256,0x257,0x2d7,0x2d6,0x2d5,0x2d4,0x2d3,0x2d2,0x2d1,0x2d0,
    0x048,0x049,0x04a,0x04b,0x04c,0x04d,0x04e,0x04f,0x0cf,0x0ce,0x0cd,0x0cc,0x0cb,0x0ca,0x0c9,0x0c8,0x248,0x249,0x24a,0x24b,0x24c,0x24d,0x24e,0x24f,0x2cf,0x2ce,0x2cd,0x2cc,0x2cb,0x2ca,0x2c9,0x2c8,
    0x040,0x041,0x042,0x043,0x044,0x045,0x046,0x047,0x0c7,0x0c6,0x0c5,0x0c4,0x0c3,0x0c2,0x0c1,0x0c0,0x240,0x241,0x242,0x243,0x244,0x245,0x246,0x247,0x2c7,0x2c6,0x2c5,0x2c4,0x2c3,0x2c2,0x2c1,0x2c0,
    0x038,0x039,0x03a,0x03b,0x03c,0x03d,0x03e,0x03f,0x0bf,0x0be,0x0bd,0x0bc,0x0bb,0x0ba,0x0b9,0x0b8,0x238,0x239,0x23a,0x23b,0x23c,0x23d,0x23e,0x23f,0x2bf,0x2be,0x2bd,0x2bc,0x2bb,0x2ba,0x2b9,0x2b8,
    0x030,0x031,0x032,0x033,0x034,0x035,0x036,0x037,0x0b7,0x0b6,0x0b5,0x0b4,0x0b3,0x0b2,0x0b1,0x0b0,0x230,0x231,0x232,0x233,0x234,0x235,0x236,0x237,0x2b7,0x2b6,0x2b5,0x2b4,0x2b3,0x2b2,0x2b1,0x2b0,
    0x028,0x029,0x02a,0x02b,0x02c,0x02d,0x02e,0x02f,0x0af,0x0ae,0x0ad,0x0ac,0x0ab,0x0aa,0x0a9,0x0a8,0x228,0x229,0x22a,0x22b,0x22c,0x22d,0x22e,0x22f,0x2af,0x2ae,0x2ad,0x2ac,0x2ab,0x2aa,0x2a9,0x2a8,
    0x020,0x021,0x022,0x023,0x024,0x025,0x026,0x027,0x0a7,0x0a6,0x0a5,0x0a4,0x0a3,0x0a2,0x0a1,0x0a0,0x220,0x221,0x222,0x223,0x224,0x225,0x226,0x227,0x2a7,0x2a6,0x2a5,0x2a4,0x2a3,0x2a2,0x2a1,0x2a0,
    0x018,0x019,0x01a,0x01b,0x01c,0x01d,0x01e,0x01f,0x09f,0x09e,0x09d,0x09c,0x09b,0x09a,0x099,0x098,0x218,0x219,0x21a,0x21b,0x21c,0x21d,0x21e,0x21f,0x29f,0x29e,0x29d,0x29c,0x29b,0x29a,0x299,0x298,
    0x010,0x011,0x012,0x013,0x014,0x015,0x016,0x017,0x097,0x096,0x095,0x094,0x093,0x092,0x091,0x090,0x210,0x211,0x212,0x213,0x214,0x215,0x216,0x217,0x297,0x296,0x295,0x294,0x293,0x292,0x291,0x290,
    0x008,0x009,0x00a,0x00b,0x00c,0x00d,0x00e,0x00f,0x08f,0x08e,0x08d,0x08c,0x08b,0x08a,0x089,0x088,0x208,0x209,0x20a,0x20b,0x20c,0x20d,0x20e,0x20f,0x28f,0x28e,0x28d,0x28c,0x28b,0x28a,0x289,0x288,
    0x000,0x001,0x002,0x003,0x004,0x005,0x006,0x007,0x087,0x086,0x085,0x084,0x083,0x082,0x081,0x080,0x200,0x201,0x202,0x203,0x204,0x205,0x206,0x207,0x287,0x286,0x285,0x284,0x283,0x282,0x281,0x280,
    0x178,0x179,0x17a,0x17b,0x17c,0x17d,0x17e,0x17f,0x1ff,0x1fe,0x1fd,0x1fc,0x1fb,0x1fa,0x1f9,0x1f8,0x378,0x379,0x37a,0x37b,0x37c,0x37d,0x37e,0x37f,0x3ff,0x3fe,0x3fd,0x3fc,0x3fb,0x3fa,0x3f9,0x3f8,
    0x170,0x171,0x172,0x173,0x174,0x175,0x176,0x177,0x1f7,0x1f6,0x1f5,0x1f4,0x1f3,0x1f2,0x1f1,0x1f0,0x370,0x371,0x372,0x373,0x374,0x375,0x376,0x377,0x3f7,0x3f6,0x3f5,0x3f4,0x3f3,0x3f2,0x3f1,0x3f0,
    0x168,0x169,0x16a,0x16b,0x16c,0x16d,0x16e,0x16f,0x1ef,0x1ee,0x1ed,0x1ec,0x1eb,0x1ea,0x1e9,0x1e8,0x368,0x369,0x36a,0x36b,0x36c,0x36d,0x36e,0x36f,0x3ef,0x3ee,0x3ed,0x3ec,0x3eb,0x3ea,0x3e9,0x3e8,
    0x160,0x161,0x162,0x163,0x164,0x165,0x166,0x167,0x1e7,0x1e6,0x1e5,0x1e4,0x1e3,0x1e2,0x1e1,0x1e0,0x360,0x361,0x362,0x363,0x364,0x365,0x366,0x367,0x3e7,0x3e6,0x3e5,0x3e4,0x3e3,0x3e2,0x3e1,0x3e0,
    0x158,0x159,0x15a,0x15b,0x15c,0x15d,0x15e,0x15f,0x1df,0x1de,0x1dd,0x1dc,0x1db,0x1da,0x1d9,0x1d8,0x358,0x359,0x35a,0x35b,0x35c,0x35d,0x35e,0x35f,0x3df,0x3de,0x3dd,0x3dc,0x3db,0x3da,0x3d9,0x3d8,
    0x150,0x151,0x152,0x153,0x154,0x155,0x156,0x157,0x1d7,0x1d6,0x1d5,0x1d4,0x1d3,0x1d2,0x1d1,0x1d0,0x350,0x351,0x352,0x353,0x354,0x355,0x356,0x357,0x3d7,0x3d6,0x3d5,0x3d4,0x3d3,0x3d2,0x3d1,0x3d0,
    0x148,0x149,0x14a,0x14b,0x14c,0x14d,0x14e,0x14f,0x1cf,0x1ce,0x1cd,0x1cc,0x1cb,0x1ca,0x1c9,0x1c8,0x348,0x349,0x34a,0x34b,0x34c,0x34d,0x34e,0x34f,0x3cf,0x3ce,0x3cd,0x3cc,0x3cb,0x3ca,0x3c9,0x3c8,
    0x140,0x141,0x142,0x143,0x144,0x145,0x146,0x147,0x1c7,0x1c6,0x1c5,0x1c4,0x1c3,0x1c2,0x1c1,0x1c0,0x340,0x341,0x342,0x343,0x344,0x345,0x346,0x347,0x3c7,0x3c6,0x3c5,0x3c4,0x3c3,0x3c2,0x3c1,0x3c0,
    0x138,0x139,0x13a,0x13b,0x13c,0x13d,0x13e,0x13f,0x1bf,0x1be,0x1bd,0x1bc,0x1bb,0x1ba,0x1b9,0x1b8,0x338,0x339,0x33a,0x33b,0x33c,0x33d,0x33e,0x33f,0x3bf,0x3be,0x3bd,0x3bc,0x3bb,0x3ba,0x3b9,0x3b8,
    0x130,0x131,0x132,0x133,0x134,0x135,0x136,0x137,0x1b7,0x1b6,0x1b5,0x1b4,0x1b3,0x1b2,0x1b1,0x1b0,0x330,0x331,0x332,0x333,0x334,0x335,0x336,0x337,0x3b7,0x3b6,0x3b5,0x3b4,0x3b3,0x3b2,0x3b1,0x3b0,
    0x128,0x129,0x12a,0x12b,0x12c,0x12d,0x12e,0x12f,0x1af,0x1ae,0x1ad,0x1ac,0x1ab,0x1aa,0x1a9,0x1a8,0x328,0x329,0x32a,0x32b,0x32c,0x32d,0x32e,0x32f,0x3af,0x3ae,0x3ad,0x3ac,0x3ab,0x3aa,0x3a9,0x3a8,
    0x120,0x121,0x122,0x123,0x124,0x125,0x126,0x127,0x1a7,0x1a6,0x1a5,0x1a4,0x1a3,0x1a2,0x1a1,0x1a0,0x320,0x321,0x322,0x323,0x324,0x325,0x326,0x327,0x3a7,0x3a6,0x3a5,0x3a4,0x3a3,0x3a2,0x3a1,0x3a0,
    0x118,0x119,0x11a,0x11b,0x11c,0x11d,0x11e,0x11f,0x19f,0x19e,0x19d,0x19c,0x19b,0x19a,0x199,0x198,0x318,0x319,0x31a,0x31b,0x31c,0x31d,0x31e,0x31f,0x39f,0x39e,0x39d,0x39c,0x39b,0x39a,0x399,0x398,
    0x110,0x111,0x112,0x113,0x114,0x115,0x116,0x117,0x197,0x196,0x195,0x194,0x193,0x192,0x191,0x190,0x310,0x311,0x312,0x313,0x314,0x315,0x316,0x317,0x397,0x396,0x395,0x394,0x393,0x392,0x391,0x390,
    0x108,0x109,0x10a,0x10b,0x10c,0x10d,0x10e,0x10f,0x18f,0x18e,0x18d,0x18c,0x18b,0x18a,0x189,0x188,0x308,0x309,0x30a,0x30b,0x30c,0x30d,0x30e,0x30f,0x38f,0x38e,0x38d,0x38c,0x38b,0x38a,0x389,0x388,
    0x100,0x101,0x102,0x103,0x104,0x105,0x106,0x107,0x187,0x186,0x185,0x184,0x183,0x182,0x181,0x180,0x300,0x301,0x302,0x303,0x304,0x305,0x306,0x307,0x387,0x386,0x385,0x384,0x383,0x382,0x381,0x380,
];

/// Type 1 dongle per-bit source selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum T1Bit {
    /// Routed through the 5-bit PROM lookup.
    Prom,
    /// Passed directly from the current byte.
    Direct,
    /// Passed from the latched previous byte.
    Latch,
    /// Passed inverted from the latched previous byte.
    LatchInv,
}

const T1_26_P3_I2: [T1Bit; 8] = [
    T1Bit::Prom,
    T1Bit::Prom,
    T1Bit::LatchInv,
    T1Bit::Direct,
    T1Bit::Prom,
    T1Bit::Prom,
    T1Bit::Latch,
    T1Bit::Prom,
];
const T1_CTISLAND3: [T1Bit; 8] = [
    T1Bit::LatchInv,
    T1Bit::Prom,
    T1Bit::Prom,
    T1Bit::Direct,
    T1Bit::Prom,
    T1Bit::Prom,
    T1Bit::Latch,
    T1Bit::Prom,
];
const T1_PASS_136: [T1Bit; 8] = [
    T1Bit::Prom,
    T1Bit::Direct,
    T1Bit::Prom,
    T1Bit::Direct,
    T1Bit::Prom,
    T1Bit::Prom,
    T1Bit::Direct,
    T1Bit::Prom,
];
const T1_NEBULA: [T1Bit; 8] = [
    T1Bit::Prom,
    T1Bit::Prom,
    T1Bit::Direct,
    T1Bit::Direct,
    T1Bit::Prom,
    T1Bit::Direct,
    T1Bit::Prom,
    T1Bit::Prom,
];
const T1_MANHAT: [T1Bit; 8] = [
    T1Bit::Prom,
    T1Bit::Prom,
    T1Bit::Direct,
    T1Bit::Prom,
    T1Bit::Direct,
    T1Bit::Prom,
    T1Bit::Direct,
    T1Bit::Prom,
];
const T1_27_P3_I2: [T1Bit; 8] = [
    T1Bit::Prom,
    T1Bit::Prom,
    T1Bit::LatchInv,
    T1Bit::Direct,
    T1Bit::Prom,
    T1Bit::Prom,
    T1Bit::Prom,
    T1Bit::Latch,
];
const T1_26_P5_I2: [T1Bit; 8] = [
    T1Bit::Prom,
    T1Bit::Prom,
    T1Bit::LatchInv,
    T1Bit::Prom,
    T1Bit::Prom,
    T1Bit::Direct,
    T1Bit::Latch,
    T1Bit::Prom,
];
const T1_16_P3_I1: [T1Bit; 8] = [
    T1Bit::Prom,
    T1Bit::LatchInv,
    T1Bit::Prom,
    T1Bit::Direct,
    T1Bit::Prom,
    T1Bit::Prom,
    T1Bit::Latch,
    T1Bit::Prom,
];
const T1_MAP1100: [T1Bit; 8] = [
    T1Bit::Prom,
    T1Bit::Prom,
    T1Bit::LatchInv,
    T1Bit::Prom,
    T1Bit::Direct,
    T1Bit::Prom,
    T1Bit::Latch,
    T1Bit::Prom,
];
const T1_MAP1120: [T1Bit; 8] = [
    T1Bit::Prom,
    T1Bit::Prom,
    T1Bit::LatchInv,
    T1Bit::Direct,
    T1Bit::Prom,
    T1Bit::Latch,
    T1Bit::Prom,
    T1Bit::Prom,
];
const T1_CLOCKNCHJ: [T1Bit; 8] = [
    T1Bit::Prom,
    T1Bit::Prom,
    T1Bit::Direct,
    T1Bit::LatchInv,
    T1Bit::Prom,
    T1Bit::Prom,
    T1Bit::Latch,
    T1Bit::Prom,
];

const PERM_ID: [u8; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

/// Type 3 PAL dongle bit-swap mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Type3Swap {
    Swap01,
    Swap12,
    Swap13,
    Swap24,
    Swap25,
    Swap34_0,
    Swap34_7,
    Swap45,
    Swap23_56,
    Swap56,
    Swap67,
}

/// Hardware dongle variant for a DECO Cassette game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DongleKind {
    /// Type 1 DE-0061 / DP-11xx PROM + latch tape decryptor.
    Type1 { map: [T1Bit; 8], perm: [u8; 8] },
    /// Type 2 CS82-007 512-byte runtime PROM dongle (no tape encryption).
    Type2,
    /// Type 3 PAL bit-swap + 4 KiB runtime PROM dongle.
    Type3 { swap: Type3Swap, zeroize_synth: bool },
    /// Type 4 32 KiB sequential EPROM dongle (no tape encryption).
    Type4,
    /// Type 5 fixed-0x55 NOP dongle (`cbdash`).
    Type5,
    /// No dongle (`cflyball`).
    NoDong,
    /// David Widel 1 MiB ROM multigame (`decomult`).
    Widel,
}

/// Per-set hardware configuration flags.
#[derive(Clone, Copy, Debug)]
struct GameConfig {
    dongle: DongleKind,
    /// Uses the DE-0091xx overlay ROM board at `$6000..=$AFFF` (`0xE900`).
    has_overlay_rom: bool,
    /// Uses the DS Telejan mahjong input mux (`0xE413` / `0xE600..=$E6FF`).
    is_mahjong: bool,
    /// Uses dual-joystick input mapping (`ctower`).
    is_dual_stick: bool,
}

fn game_config(shortname: &str) -> GameConfig {
    let mut cfg = GameConfig {
        dongle: DongleKind::NoDong,
        has_overlay_rom: false,
        is_mahjong: false,
        is_dual_stick: false,
    };
    cfg.dongle = match shortname {
        // Type 1
        "ctsttape" => DongleKind::Type1 { map: T1_PASS_136, perm: PERM_ID },
        "chwy" => DongleKind::Type1 { map: T1_27_P3_I2, perm: PERM_ID },
        "cmanhat" => DongleKind::Type1 { map: T1_MANHAT, perm: PERM_ID },
        "cterrani" => DongleKind::Type1 { map: T1_26_P3_I2, perm: PERM_ID },
        "cnebula" => DongleKind::Type1 { map: T1_NEBULA, perm: PERM_ID },
        "castfant" => DongleKind::Type1 { map: T1_16_P3_I1, perm: PERM_ID },
        "ctower" => {
            cfg.is_dual_stick = true;
            DongleKind::Type1 { map: T1_MAP1120, perm: PERM_ID }
        }
        "csuperas" => DongleKind::Type1 { map: T1_26_P3_I2, perm: [0, 1, 2, 3, 5, 4, 6, 7] },
        "cocean1a" | "cocean6b" => DongleKind::Type1 { map: T1_MAP1100, perm: PERM_ID },
        "clocknch" => DongleKind::Type1 { map: T1_26_P3_I2, perm: [0, 1, 3, 2, 4, 5, 6, 7] },
        "clocknchj" => DongleKind::Type1 { map: T1_CLOCKNCHJ, perm: PERM_ID },
        "cfboy0a1" => DongleKind::Type1 { map: T1_MAP1120, perm: PERM_ID },
        "cprogolf" | "cprogolfj" | "cprogolf18" => {
            DongleKind::Type1 { map: T1_26_P3_I2, perm: [1, 0, 2, 3, 4, 5, 6, 7] }
        }
        "cdsteljn" => {
            cfg.is_mahjong = true;
            DongleKind::Type1 { map: T1_27_P3_I2, perm: PERM_ID }
        }
        "cluckypo" => DongleKind::Type1 { map: T1_26_P3_I2, perm: [0, 3, 2, 1, 4, 5, 6, 7] },
        "ctisland" | "ctisland2" => {
            cfg.has_overlay_rom = true;
            DongleKind::Type1 { map: T1_26_P3_I2, perm: [2, 1, 0, 3, 4, 5, 6, 7] }
        }
        "ctisland3" => {
            cfg.has_overlay_rom = true;
            DongleKind::Type1 { map: T1_CTISLAND3, perm: PERM_ID }
        }
        "cexplore" => {
            cfg.has_overlay_rom = true;
            DongleKind::Type1 { map: T1_26_P5_I2, perm: PERM_ID }
        }
        // Type 2
        "cdiscon1" | "csweetht" | "ctornado" | "cmissnx" | "cptennis" | "cptennisj" => {
            DongleKind::Type2
        }
        // Type 3
        "cadanglr" | "cfishing" | "cppicf" | "cppicf2" => {
            DongleKind::Type3 { swap: Type3Swap::Swap01, zeroize_synth: false }
        }
        "cbtime" | "chamburger" => {
            DongleKind::Type3 { swap: Type3Swap::Swap12, zeroize_synth: false }
        }
        "cburnrub" | "cburnrub2" | "cbnj" | "cgraplop2" => {
            DongleKind::Type3 { swap: Type3Swap::Swap67, zeroize_synth: false }
        }
        "cgraplop" => DongleKind::Type3 { swap: Type3Swap::Swap56, zeroize_synth: false },
        "clapapa" | "clapapa2" => {
            DongleKind::Type3 { swap: Type3Swap::Swap34_7, zeroize_synth: false }
        }
        "cskater" => DongleKind::Type3 { swap: Type3Swap::Swap45, zeroize_synth: false },
        "cprobowl" => DongleKind::Type3 { swap: Type3Swap::Swap34_0, zeroize_synth: false },
        "cnightst" | "cnightst2" => {
            DongleKind::Type3 { swap: Type3Swap::Swap13, zeroize_synth: false }
        }
        "cpsoccer" | "cpsoccerj" => {
            DongleKind::Type3 { swap: Type3Swap::Swap24, zeroize_synth: false }
        }
        "csdtenis" => DongleKind::Type3 { swap: Type3Swap::Swap23_56, zeroize_synth: false },
        "czeroize" => DongleKind::Type3 { swap: Type3Swap::Swap23_56, zeroize_synth: true },
        "cfghtice" => DongleKind::Type3 { swap: Type3Swap::Swap25, zeroize_synth: false },
        // Type 4
        "cscrtry" | "cscrtry2" | "coozumou" => DongleKind::Type4,
        // Type 5
        "cbdash" => DongleKind::Type5,
        // No dongle
        "cflyball" => DongleKind::NoDong,
        // Widel multigame
        "decomult" => DongleKind::Widel,
        _ => DongleKind::NoDong,
    };
    cfg
}

/// Decrypt a raw DECO Cassette tape image using the configured dongle logic.
pub(crate) fn decrypt_cassette(raw: &[u8], dongle_rom: &[u8], kind: DongleKind) -> Vec<u8> {
    match kind {
        DongleKind::Type1 { map, perm } => {
            let mut out = vec![0u8; raw.len()];
            let mut latch = 0u8;
            for (idx, &save) in raw.iter().enumerate() {
                let mut prom_addr = 0usize;
                let mut shift = 0u8;
                for i in 0..8 {
                    if map[i] == T1Bit::Prom {
                        prom_addr |= (((save >> perm[i]) & 1) as usize) << shift;
                        shift += 1;
                    }
                }
                let prom_byte = dongle_rom.get(prom_addr).copied().unwrap_or(0);
                let mut data = 0u8;
                let mut pshift = 0u8;
                for i in 0..8 {
                    let bit = match map[i] {
                        T1Bit::Prom => {
                            let b = (prom_byte >> pshift) & 1;
                            pshift += 1;
                            b
                        }
                        T1Bit::LatchInv => 1 - ((latch >> perm[i]) & 1),
                        T1Bit::Latch => (latch >> perm[i]) & 1,
                        T1Bit::Direct => (save >> perm[i]) & 1,
                    };
                    data |= bit << perm[i];
                }
                out[idx] = data;
                latch = save;
            }
            out
        }
        DongleKind::Type3 { swap, .. } => {
            let mut out = vec![0u8; raw.len()];
            let mut d0_latch = 0u8;
            for (idx, &save) in raw.iter().enumerate() {
                let b = |k: u8| (save >> k) & 1;
                let data = match swap {
                    Type3Swap::Swap01 => b(1) | (d0_latch << 1) | (save & 0xFC),
                    Type3Swap::Swap12 => d0_latch | (b(2) << 1) | (b(1) << 2) | (save & 0xF8),
                    Type3Swap::Swap13 => {
                        d0_latch | (b(3) << 1) | (b(2) << 2) | (b(1) << 3) | (save & 0xF0)
                    }
                    Type3Swap::Swap24 => {
                        d0_latch
                            | (b(1) << 1)
                            | (b(4) << 2)
                            | (b(3) << 3)
                            | (b(2) << 4)
                            | (save & 0xE0)
                    }
                    Type3Swap::Swap25 => {
                        d0_latch
                            | (b(1) << 1)
                            | (b(5) << 2)
                            | (b(3) << 3)
                            | (b(4) << 4)
                            | (b(2) << 5)
                            | (save & 0xC0)
                    }
                    Type3Swap::Swap34_0 => {
                        d0_latch
                            | (b(1) << 1)
                            | (b(2) << 2)
                            | (b(4) << 3)
                            | (b(3) << 4)
                            | (save & 0xE0)
                    }
                    Type3Swap::Swap34_7 => {
                        b(7) | (b(1) << 1)
                            | (b(2) << 2)
                            | (b(4) << 3)
                            | (b(3) << 4)
                            | (b(5) << 5)
                            | (b(6) << 6)
                            | (d0_latch << 7)
                    }
                    Type3Swap::Swap45 => {
                        d0_latch | (save & 0x0E) | (b(5) << 4) | (b(4) << 5) | (save & 0xC0)
                    }
                    Type3Swap::Swap23_56 => {
                        d0_latch
                            | (b(1) << 1)
                            | (b(3) << 2)
                            | (b(2) << 3)
                            | (b(4) << 4)
                            | (b(6) << 5)
                            | (b(5) << 6)
                            | (b(7) << 7)
                    }
                    Type3Swap::Swap56 => {
                        d0_latch | (save & 0x1E) | (b(6) << 5) | (b(5) << 6) | (b(7) << 7)
                    }
                    Type3Swap::Swap67 => d0_latch | (save & 0x3E) | (b(7) << 6) | (b(6) << 7),
                };
                out[idx] = data;
                d0_latch = save & 1;
            }
            out
        }
        DongleKind::Type2
        | DongleKind::Type4
        | DongleKind::Type5
        | DongleKind::NoDong
        | DongleKind::Widel => raw.to_vec(),
    }
}

/// Swap bits 5 and 6 to encode a DECO 222 opcode byte.
const fn encode_deco222_op(op: u8) -> u8 {
    (op & 0x9F) | ((op & 0x20) << 1) | ((op & 0x40) >> 1)
}

/// Build the clean-room main CPU `$F000..=$FFFF` vector trampoline.
fn build_main_trampoline() -> [u8; 0x1000] {
    let mut rom = [encode_deco222_op(0xEA); 0x1000];
    // $F000: JMP $0503 (soft-reset target for games that jump to $F000)
    rom[0x0000] = encode_deco222_op(0x4C);
    rom[0x0001] = 0x03;
    rom[0x0002] = 0x05;
    // $FF00: RTI (unused IRQ sink)
    rom[0x0F00] = encode_deco222_op(0x40);
    // 6502 hardware vectors (unencrypted operand reads):
    // NMI   -> $0500
    rom[0x0FFA] = 0x00;
    rom[0x0FFB] = 0x05;
    // RESET -> $0503
    rom[0x0FFC] = 0x03;
    rom[0x0FFD] = 0x05;
    // IRQ   -> $FF00
    rom[0x0FFE] = 0x00;
    rom[0x0FFF] = 0xFF;
    rom
}

/// Build the clean-room audio CPU `$F800..=$FFFF` vector trampoline.
fn build_audio_trampoline() -> [u8; 0x0800] {
    let mut rom = [0xEA; 0x0800];
    // $F800: RTI
    rom[0x0000] = 0x40;
    // NMI   -> $0200
    rom[0x07FA] = 0x00;
    rom[0x07FB] = 0x02;
    // RESET -> $0203
    rom[0x07FC] = 0x03;
    rom[0x07FD] = 0x02;
    // IRQ   -> $0206
    rom[0x07FE] = 0x06;
    rom[0x07FF] = 0x02;
    rom
}

/// Shared hardware state for the DECO Cassette System board.
struct DecocassHw {
    desc: &'static RomSetDesc,
    cfg: GameConfig,
    cassette_decrypted: Vec<u8>,
    dongle_rom: Vec<u8>,
    overlay_rom: Vec<u8>,
    main_rom: [u8; 0x1000],
    audio_rom: [u8; 0x0800],

    // Main RAM & Video RAM.
    main_ram: Vec<u8>,      // 0x0000..=0x5FFF (24 KiB)
    char_ram: Vec<u8>,      // 0x6000..=0xBFFF (24 KiB)
    fg_vram: [u8; 0x400],   // 0xC000..=0xC3FF
    color_ram: [u8; 0x400], // 0xC400..=0xC7FF
    tile_ram: [u8; 0x800],  // 0xD000..=0xD7FF (first 1 KiB shared with bg_vram)
    obj_ram: [u8; 0x400],   // 0xD800..=0xDBFF
    pal_ram: [u8; 0x100],   // 0xE000..=0xE0FF
    indirect_rgb: [[u8; 3]; 32],

    // Audio RAM.
    audio_ram: [u8; 0x1000], // 0x0000..=0x0FFF

    // Video registers.
    watchdog_flip: u8,
    color_missiles: u8,
    color_center_bot: u8,
    mode_set: u8,
    back_h_shift: u8,
    back_vl_shift: u8,
    back_vr_shift: u8,
    part_h_shift: u8,
    part_v_shift: u8,
    center_h_shift_space: u8,
    center_v_shift: u8,
    de0091_bank: u8,

    // Sound / IPC / interrupt registers.
    sound_latch: u8,
    sound_latch2: u8,
    sound_ack: u8,
    decocass_reset: u8,
    audio_nmi_enabled: bool,
    audio_nmi_state: bool,
    audio_irq_pending: bool,
    audio_reset_edge: bool,
    main_nmi_line: bool,
    vblank: bool,

    // Runtime dongle state (Type 2 / 3 / 4 / 5 / Widel).
    type2_xx_latch: bool,
    type2_d2_latch: u8,
    type2_promaddr: u8,
    type3_pal_19: bool,
    type3_ctrs: u16,
    type4_latch: bool,
    type4_ctrs: u16,
    type5_latch: bool,
    widel_latch: bool,
    widel_ctrs: u32,

    // Inputs & DIPs.
    in0: u8,
    in1: u8,
    in2: u8,
    analog: [u8; 4],
    quad_latch: [u8; 4],
    dsw1: u8,
    dsw2: u8,
    prev_coin1: bool,
    prev_coin2: bool,
    mahjong_mux: u8,
    /// The 8041's data out register as `$E500` reads it on boards without a dongle.
    mcu_data_out: u8,
    cpu_speed_percent: u32,

    // Audio synth & framebuffer.
    synth: DualAySynth,
    fb: Framebuffer,
}

impl DecocassHw {
    fn new(rom_set: &LoadedRomSet) -> Result<Self, String> {
        let cfg = game_config(rom_set.desc.shortname);
        let mut dongle_rom = rom_set.region("dongle").map(<[u8]>::to_vec).unwrap_or_default();

        if let DongleKind::Type3 { zeroize_synth: true, .. } = cfg.dongle
            && dongle_rom.len() < 0x1000
        {
            dongle_rom.resize(0x1000, 0);
            dongle_rom[0x08A0] = 0x18;
            dongle_rom[0x08A1] = 0xF7;
        }

        let cassette_decrypted = if let Some(raw) = rom_set.region("cassette") {
            decrypt_cassette(raw, &dongle_rom, cfg.dongle)
        } else {
            Vec::new()
        };

        let overlay_rom = if cfg.has_overlay_rom {
            let mut v = rom_set.region("user3").map(<[u8]>::to_vec).unwrap_or_default();
            if v.len() < 0xA000 {
                v.resize(0xA000, 0);
            }
            v
        } else {
            Vec::new()
        };

        let mut main_rom = build_main_trampoline();
        if cfg.dongle == DongleKind::Widel
            && let Some(m) = rom_set.region("maincpu")
            && m.len() >= 0x10000
        {
            main_rom.copy_from_slice(&m[0xF000..0x10000]);
        }

        let audio_rom = build_audio_trampoline();

        Ok(Self {
            desc: rom_set.desc,
            cfg,
            cassette_decrypted,
            dongle_rom,
            overlay_rom,
            main_rom,
            audio_rom,
            main_ram: vec![0u8; 0x6000],
            char_ram: vec![0u8; 0x6000],
            fg_vram: [0u8; 0x400],
            color_ram: [0u8; 0x400],
            tile_ram: [0u8; 0x800],
            obj_ram: [0u8; 0x400],
            pal_ram: [0u8; 0x100],
            indirect_rgb: [[0u8; 3]; 32],
            audio_ram: [0u8; 0x1000],
            watchdog_flip: 0,
            color_missiles: 0,
            color_center_bot: 0,
            mode_set: 0,
            back_h_shift: 0,
            back_vl_shift: 0,
            back_vr_shift: 0,
            part_h_shift: 0,
            part_v_shift: 0,
            center_h_shift_space: 0,
            center_v_shift: 0,
            de0091_bank: 0,
            sound_latch: 0,
            sound_latch2: 0,
            sound_ack: 0,
            decocass_reset: 0,
            audio_nmi_enabled: false,
            audio_nmi_state: false,
            audio_irq_pending: false,
            audio_reset_edge: false,
            main_nmi_line: false,
            vblank: false,
            type2_xx_latch: false,
            type2_d2_latch: 0,
            type2_promaddr: 0,
            type3_pal_19: false,
            type3_ctrs: 0,
            type4_latch: false,
            type4_ctrs: 0,
            type5_latch: false,
            widel_latch: false,
            widel_ctrs: 0,
            in0: 0,
            in1: 0,
            in2: 0xC0,
            analog: [0x80; 4],
            quad_latch: [0x80; 4],
            dsw1: 0x3F,
            dsw2: 0xFF,
            prev_coin1: false,
            prev_coin2: false,
            mahjong_mux: 0,
            mcu_data_out: 0xFF,
            cpu_speed_percent: 100,
            synth: DualAySynth::new(AY_CLOCK, [0.40, 0.40]),
            fb: Framebuffer::new(VIS_W, VIS_H),
        })
    }

    fn reset_state(&mut self) {
        self.main_ram.fill(0);
        self.char_ram.fill(0);
        self.fg_vram.fill(0);
        self.color_ram.fill(0);
        self.tile_ram.fill(0);
        self.obj_ram.fill(0);
        self.pal_ram.fill(0);
        self.indirect_rgb = [[0u8; 3]; 32];
        self.audio_ram.fill(0);

        self.watchdog_flip = 0;
        self.color_missiles = 0;
        self.color_center_bot = 0;
        self.mode_set = 0;
        self.back_h_shift = 0;
        self.back_vl_shift = 0;
        self.back_vr_shift = 0;
        self.part_h_shift = 0;
        self.part_v_shift = 0;
        self.center_h_shift_space = 0;
        self.center_v_shift = 0;
        self.de0091_bank = 0;

        self.sound_latch = 0;
        self.sound_latch2 = 0;
        self.sound_ack = 0;
        self.decocass_reset = 0;
        self.audio_nmi_enabled = false;
        self.audio_nmi_state = false;
        self.audio_irq_pending = false;
        self.audio_reset_edge = false;
        self.main_nmi_line = false;
        self.vblank = false;

        self.type2_xx_latch = false;
        self.type2_d2_latch = 0;
        self.type2_promaddr = 0;
        self.type3_pal_19 = false;
        self.type3_ctrs = 0;
        self.type4_latch = false;
        self.type4_ctrs = 0;
        self.type5_latch = false;
        self.widel_latch = false;
        self.widel_ctrs = 0;

        self.in0 = 0;
        self.in1 = 0;
        self.in2 = 0xC0;
        self.analog = [0x80; 4];
        self.quad_latch = [0x80; 4];
        self.prev_coin1 = false;
        self.prev_coin2 = false;
        self.mahjong_mux = 0;
        self.mcu_data_out = 0xFF;

        self.synth.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.load_cassette_hle();
    }

    /// Clean-room DECO Cassette loader HLE: unpack the decrypted tape blocks
    /// directly into main RAM, char RAM, tile RAM, object RAM, and audio RAM.
    fn load_cassette_hle(&mut self) {
        if self.cassette_decrypted.len() < 256 {
            self.install_idle_audio_stub();
            return;
        }
        let dec = &self.cassette_decrypted;
        let total_blocks = dec.len() / 256;
        let b0 = &dec[0..256];
        let start = u16::from_le_bytes([b0[0x1E], b0[0x1F]]) as usize;
        let n1 = b0[0x23] as usize;
        let n2 = b0[0x24] as usize;
        let n3 = b0[0x25] as usize;
        let n4 = b0[0x26] as usize;

        let mut blk = 1usize;

        // Section 1: Main RAM ($0500..=$5FFF) spilling contiguously into char RAM ($6000..=$BFFF).
        let mut dst = start;
        for _ in 0..n1 {
            if blk >= total_blocks {
                break;
            }
            let slice = &dec[blk * 256 + 1..(blk + 1) * 256];
            for &byte in slice {
                if dst < 0x6000 {
                    self.main_ram[dst] = byte;
                } else if dst < 0xC000 {
                    self.char_ram[dst - 0x6000] = byte;
                }
                dst += 1;
            }
            blk += 1;
        }

        // Section 2: Tile RAM ($D000..=$D7FF), spilling into object RAM ($D800..=$DBFF)
        // for titles with n2 > 8 and n3 == 0 (e.g., cgraplop, cnightst, cprobowl, cpsoccer).
        let mut off = 0usize;
        for _ in 0..n2 {
            if blk >= total_blocks {
                break;
            }
            let slice = &dec[blk * 256 + 1..(blk + 1) * 256];
            for &byte in slice {
                if off < 0x0800 {
                    self.tile_ram[off] = byte;
                } else if off < 0x0C00 {
                    self.obj_ram[off - 0x0800] = byte;
                }
                off += 1;
            }
            blk += 1;
        }

        // Section 3: Object RAM ($D800..=$DBFF, 1 KiB). Loaded after Section 2 so any
        // extra bytes from a 9-block Section 2 are cleanly overwritten.
        let mut obj_off = 0usize;
        for _ in 0..n3 {
            if blk >= total_blocks {
                break;
            }
            let slice = &dec[blk * 256 + 1..(blk + 1) * 256];
            for &byte in slice {
                if obj_off < 0x0400 {
                    self.obj_ram[obj_off] = byte;
                }
                obj_off += 1;
            }
            blk += 1;
        }

        // Section 4: Audio RAM ($0200..=$0FFF, up to 3584 bytes).
        if n4 == 0 {
            self.install_idle_audio_stub();
        } else {
            let mut aud_off = 0x0200usize;
            for _ in 0..n4 {
                if blk >= total_blocks {
                    break;
                }
                let slice = &dec[blk * 256 + 1..(blk + 1) * 256];
                for &byte in slice {
                    if aud_off < 0x1000 {
                        self.audio_ram[aud_off] = byte;
                    }
                    aud_off += 1;
                }
                blk += 1;
            }
        }
    }

    fn install_idle_audio_stub(&mut self) {
        // $0200: RTI, $0203: JMP $0203, $0206: RTI
        self.audio_ram[0x0200] = 0x40;
        self.audio_ram[0x0203] = 0x4C;
        self.audio_ram[0x0204] = 0x03;
        self.audio_ram[0x0205] = 0x02;
        self.audio_ram[0x0206] = 0x40;
    }

    fn write_paletteram(&mut self, offset: usize, data: u8) {
        self.pal_ram[offset & 0xFF] = data;
        let idx = (offset & 31) ^ 16;
        let inv = !data;
        self.indirect_rgb[idx] =
            [pal3bit(inv & 0x07), pal3bit((inv >> 3) & 0x07), pal2bit((inv >> 6) & 0x03)];
    }

    #[inline]
    fn pen_rgb(&self, pen: u8) -> [u8; 3] {
        let p = (pen & 0x3F) as usize;
        if p < 32 {
            self.indirect_rgb[p]
        } else {
            let i = p - 32;
            let swapped = (i & 0x19) | ((i & 0x04) >> 1) | ((i & 0x02) << 1);
            self.indirect_rgb[swapped]
        }
    }

    fn e5xx_read(&mut self, offset: u8) -> u8 {
        if (offset & 0x02) == 0x02 {
            // 8041 / tape status port (cassette present, no errors).
            return 0x6F;
        }
        match self.cfg.dongle {
            DongleKind::Type2 => {
                if self.type2_xx_latch && (offset & 1) == 1 {
                    let addr =
                        (self.type2_d2_latch as usize) * 256 + (self.type2_promaddr as usize);
                    self.dongle_rom.get(addr).copied().unwrap_or(0xFF)
                } else {
                    0xFF
                }
            }
            DongleKind::Type3 { .. } => {
                if (offset & 1) == 1 && self.type3_pal_19 {
                    let addr = (self.type3_ctrs as usize) & 0x0FFF;
                    let val = self.dongle_rom.get(addr).copied().unwrap_or(0xFF);
                    self.type3_ctrs = (self.type3_ctrs + 1) & 0x0FFF;
                    val
                } else {
                    0xFF
                }
            }
            DongleKind::Type4 => {
                if (offset & 1) == 0 && self.type4_latch {
                    let addr = (self.type4_ctrs as usize) & 0x7FFF;
                    let val = self.dongle_rom.get(addr).copied().unwrap_or(0xFF);
                    self.type4_ctrs = (self.type4_ctrs + 1) & 0x7FFF;
                    val
                } else {
                    0xFF
                }
            }
            DongleKind::Type5 => {
                if (offset & 1) == 0 && self.type5_latch {
                    0x55
                } else {
                    0xFF
                }
            }
            DongleKind::Widel => {
                if (offset & 1) == 1 {
                    if self.widel_latch {
                        self.widel_ctrs = (self.widel_ctrs + 0x100) & 0xF_FFFF;
                    }
                    0x00
                } else if self.widel_latch {
                    let addr = (self.widel_ctrs as usize) & 0xF_FFFF;
                    let val = self.dongle_rom.get(addr).copied().unwrap_or(0xFF);
                    self.widel_ctrs = (self.widel_ctrs + 1) & 0xF_FFFF;
                    val
                } else {
                    0xFF
                }
            }
            DongleKind::NoDong if (offset & 1) == 0 => self.mcu_data_out,
            DongleKind::Type1 { .. } | DongleKind::NoDong => 0xFF,
        }
    }

    fn e5xx_write(&mut self, offset: u8, data: u8) {
        match self.cfg.dongle {
            DongleKind::Type2 => {
                if self.type2_xx_latch && (offset & 1) == 0 {
                    self.type2_promaddr = data;
                    return;
                }
                if (offset & 1) == 1 && (data & 0xF0) == 0xC0 {
                    self.type2_xx_latch = true;
                    self.type2_d2_latch = u8::from((data & 0x04) != 0);
                }
            }
            DongleKind::Type3 { .. } => {
                if (offset & 1) == 1 {
                    if self.type3_pal_19 {
                        self.type3_ctrs = ((data as u16) << 4) & 0x0FFF;
                    } else if (data & 0xF0) == 0xC0 {
                        self.type3_pal_19 = true;
                    }
                }
            }
            DongleKind::Type4 => {
                if (offset & 1) == 1 {
                    if self.type4_latch {
                        self.type4_ctrs =
                            (self.type4_ctrs & 0x00FF) | (((data & 0x7F) as u16) << 8);
                    } else if (data & 0xF0) == 0xC0 {
                        self.type4_latch = true;
                    }
                } else if self.type4_latch {
                    self.type4_ctrs = (self.type4_ctrs & 0xFF00) | (data as u16);
                }
            }
            DongleKind::Type5 => {
                if (offset & 1) == 1 && !self.type5_latch && (data & 0xF0) == 0xC0 {
                    self.type5_latch = true;
                }
            }
            DongleKind::Widel => {
                if (offset & 1) == 1 {
                    if self.widel_latch {
                        self.widel_ctrs = 0;
                    } else if (data & 0xF0) == 0xC0 {
                        self.widel_latch = true;
                    }
                } else if self.widel_latch {
                    self.widel_ctrs = (self.widel_ctrs & 0xF_FF00) | (data as u32);
                }
            }
            // The loader HLE has no 8041 program: a command answers 0 in the data register,
            // which Flying Ball checks for after its load before it starts (else it jumps
            // back to the loader).
            DongleKind::NoDong if (offset & 0x03) == 1 => self.mcu_data_out = 0x00,
            DongleKind::Type1 { .. } | DongleKind::NoDong => {}
        }
    }

    fn input_read(&self, offset: u8) -> u8 {
        if self.cfg.is_mahjong && (offset & 6) == 0 {
            return match self.mahjong_mux {
                1 => self.in0 & 0x7F,
                2 => (self.in0 >> 1) & 0x7F,
                3 => (self.in0 >> 4) & 0x1F,
                _ => 0x00,
            };
        }
        match offset & 7 {
            0 => self.in0,
            1 => self.in1,
            2 => self.in2,
            3..=6 => self.quad_latch[(offset & 7) as usize - 3],
            _ => 0xFF,
        }
    }

    fn main_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x5FFF => self.main_ram[addr as usize],
            0x6000..=0xAFFF => {
                if self.cfg.has_overlay_rom && self.de0091_bank == 1 {
                    self.overlay_rom[(addr - 0x6000) as usize]
                } else if self.cfg.has_overlay_rom && self.de0091_bank == 2 {
                    self.overlay_rom[0x5000 + (addr - 0x6000) as usize]
                } else {
                    self.char_ram[(addr - 0x6000) as usize]
                }
            }
            0xB000..=0xBFFF => self.char_ram[(addr - 0x6000) as usize],
            0xC000..=0xC3FF => self.fg_vram[(addr - 0xC000) as usize],
            0xC400..=0xC7FF => self.color_ram[(addr - 0xC400) as usize],
            0xC800..=0xCBFF => {
                let off = (addr - 0xC800) as usize;
                let swiz = ((off >> 5) & 0x1F) | ((off & 0x1F) << 5);
                self.fg_vram[swiz]
            }
            0xCC00..=0xCFFF => {
                let off = (addr - 0xCC00) as usize;
                let swiz = ((off >> 5) & 0x1F) | ((off & 0x1F) << 5);
                self.color_ram[swiz]
            }
            0xD000..=0xD7FF => self.tile_ram[(addr - 0xD000) as usize],
            0xD800..=0xDBFF => self.obj_ram[(addr - 0xD800) as usize],
            0xE000..=0xE0FF => self.pal_ram[(addr - 0xE000) as usize],
            0xE300 => (self.dsw1 & 0x7F) | if self.vblank { 0x80 } else { 0x00 },
            0xE301 => self.dsw2,
            0xE414 => 0xC0,
            0xE500..=0xE5FF => self.e5xx_read((addr & 0xFF) as u8),
            0xE600..=0xE6FF => self.input_read((addr & 0xFF) as u8),
            0xE700 => self.sound_latch2,
            0xE701 => self.sound_ack,
            0xF000..=0xFFFF => self.main_rom[(addr - 0xF000) as usize],
            _ => 0xFF,
        }
    }

    fn main_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x5FFF => self.main_ram[addr as usize] = val,
            0x6000..=0xBFFF => self.char_ram[(addr - 0x6000) as usize] = val,
            0xC000..=0xC3FF => self.fg_vram[(addr - 0xC000) as usize] = val,
            0xC400..=0xC7FF => self.color_ram[(addr - 0xC400) as usize] = val,
            0xC800..=0xCBFF => {
                let off = (addr - 0xC800) as usize;
                let swiz = ((off >> 5) & 0x1F) | ((off & 0x1F) << 5);
                self.fg_vram[swiz] = val;
            }
            0xCC00..=0xCFFF => {
                let off = (addr - 0xCC00) as usize;
                let swiz = ((off >> 5) & 0x1F) | ((off & 0x1F) << 5);
                self.color_ram[swiz] = val;
            }
            0xD000..=0xD7FF => self.tile_ram[(addr - 0xD000) as usize] = val,
            0xD800..=0xDBFF => self.obj_ram[(addr - 0xD800) as usize] = val,
            0xE000..=0xE0FF => self.write_paletteram((addr - 0xE000) as usize, val),
            0xE300 => {} // Watchdog count
            0xE301 => self.watchdog_flip = val,
            0xE302 => self.color_missiles = val & 0x77,
            0xE400 => {
                let was_reset = (self.decocass_reset & 0x01) != 0;
                let now_reset = (val & 0x01) != 0;
                self.decocass_reset = val;
                if now_reset {
                    self.audio_nmi_enabled = false;
                } else if was_reset {
                    self.audio_reset_edge = true;
                }
            }
            0xE402 => self.mode_set = val,
            0xE403 => self.back_h_shift = val,
            0xE404 => self.back_vl_shift = val,
            0xE405 => self.back_vr_shift = val,
            0xE406 => self.part_h_shift = val,
            0xE407 => self.part_v_shift = val,
            0xE410 => self.color_center_bot = val,
            0xE411 => self.center_h_shift_space = val,
            0xE412 => self.center_v_shift = val,
            0xE413 => {
                if self.cfg.is_mahjong {
                    self.mahjong_mux = (val & 0x0C) >> 2;
                }
            }
            0xE414 => {
                self.sound_latch = val;
                self.sound_ack = (self.sound_ack | 0x80) & !0x40;
                self.audio_irq_pending = true;
            }
            0xE415 | 0xE416 => {
                self.quad_latch = self.analog;
            }
            0xE417 => {
                self.main_nmi_line = false;
            }
            0xE420..=0xE42F => {} // ADC write
            0xE500..=0xE5FF => self.e5xx_write((addr & 0xFF) as u8, val),
            0xE900 if self.cfg.has_overlay_rom => {
                let bank = val & 3;
                if bank != 3 {
                    self.de0091_bank = bank;
                }
            }
            _ => {}
        }
    }

    fn audio_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x0FFF => self.audio_ram[addr as usize],
            0x1000..=0x17FF => {
                self.audio_nmi_enabled = true;
                0xFF
            }
            0x1800..=0x1FFF => {
                self.sound_ack &= !0x40;
                0xFF
            }
            0xA000..=0xAFFF => {
                self.audio_irq_pending = false;
                self.sound_ack &= !0x80;
                self.sound_latch
            }
            0xF800..=0xFFFF => self.audio_rom[(addr - 0xF800) as usize],
            _ => 0xFF,
        }
    }

    fn audio_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x0FFF => self.audio_ram[addr as usize] = val,
            0x1000..=0x17FF => {
                self.audio_nmi_enabled = true;
            }
            0x1800..=0x1FFF => {
                self.sound_ack &= !0x40;
            }
            0x2000..=0x2FFF => self.synth.write_data(0, val),
            0x4000..=0x4FFF => self.synth.write_address(0, val),
            0x6000..=0x6FFF => self.synth.write_data(1, val),
            0x8000..=0x8FFF => self.synth.write_address(1, val),
            0xC000..=0xCFFF => {
                self.sound_latch2 = val;
                self.sound_ack |= 0x40;
            }
            _ => {}
        }
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let pack_stick = |pad: ArcadePad, dual: bool| -> u8 {
            let mut v = 0u8;
            if pad.has(ArcadePad::RIGHT) {
                v |= 0x01;
            }
            if pad.has(ArcadePad::LEFT) {
                v |= 0x02;
            }
            if pad.has(ArcadePad::UP) {
                v |= 0x04;
            }
            if pad.has(ArcadePad::DOWN) {
                v |= 0x08;
            }
            if dual {
                if pad.has(ArcadePad::BTN1) {
                    v |= 0x10;
                }
                if pad.has(ArcadePad::BTN2) {
                    v |= 0x20;
                }
                if pad.has(ArcadePad::BTN3) {
                    v |= 0x40;
                }
                if pad.has(ArcadePad::BTN4) {
                    v |= 0x80;
                }
            } else {
                if pad.has(ArcadePad::BTN1) {
                    v |= 0x10;
                }
                if pad.has(ArcadePad::BTN2) {
                    v |= 0x20;
                }
            }
            v
        };

        self.in0 = pack_stick(p1, self.cfg.is_dual_stick);
        self.in1 = pack_stick(p2, self.cfg.is_dual_stick);

        let coin1 = p1.has(ArcadePad::COIN);
        let coin2 = p2.has(ArcadePad::COIN);
        let start1 = p1.has(ArcadePad::START);
        let start2 = p2.has(ArcadePad::START);

        let mut in2 = 0xC0u8; // COIN1/COIN2 active-LOW
        if start1 {
            in2 |= 0x08;
        }
        if start2 {
            in2 |= 0x10;
        }
        if coin2 {
            in2 &= !0x40;
        }
        if coin1 {
            in2 &= !0x80;
        }
        self.in2 = in2;

        if (coin1 && !self.prev_coin1) || (coin2 && !self.prev_coin2) {
            self.main_nmi_line = true;
        }
        self.prev_coin1 = coin1;
        self.prev_coin2 = coin2;

        let axis = |neg: bool, pos: bool| -> u8 {
            if neg {
                0x20
            } else if pos {
                0xE0
            } else {
                0x80
            }
        };
        self.analog[0] = axis(p1.has(ArcadePad::LEFT), p1.has(ArcadePad::RIGHT));
        self.analog[1] = axis(p1.has(ArcadePad::UP), p1.has(ArcadePad::DOWN));
        self.analog[2] = axis(p2.has(ArcadePad::LEFT), p2.has(ArcadePad::RIGHT));
        self.analog[3] = axis(p2.has(ArcadePad::UP), p2.has(ArcadePad::DOWN));
    }

    #[inline]
    fn sample_bg_tile(&self, tile_index: usize, px: usize, py: usize, flip_y: bool) -> u8 {
        let code = (self.tile_ram[tile_index] >> 4) as usize;
        let ty = if flip_y { 15 - py } else { py };
        let x_group = 3 - (px >> 2);
        let bit_lo = 3 - (px & 3);
        let bit_hi = 7 - (px & 3);
        let base = code * 64 + x_group * 16 + ty;
        let b_hi = self.tile_ram[0x400 + base];
        let b_lo = self.tile_ram[base];
        let p2 = (b_hi >> bit_lo) & 1;
        let p1 = (b_hi >> bit_hi) & 1;
        let p0 = (b_lo >> bit_lo) & 1;
        (p2 << 2) | (p1 << 1) | p0
    }

    fn draw_edge(&self, pen_buf: &mut [u8], which: u8, opaque: bool) {
        let mut scrolly_l = self.back_vl_shift as i32;
        let mut scrolly_r = 256 - self.back_vr_shift as i32;
        if (self.mode_set & 0x04) == 0 {
            scrolly_r += 256;
        } else {
            scrolly_l += 256;
        }
        let scrollx = 256 - self.back_h_shift as i32;
        let (y_min, y_max, scrolly) = if which == 0 {
            (VIS_Y_START as i32, 128i32, scrolly_l)
        } else {
            (128i32, VIS_Y_END as i32, scrolly_r)
        };
        let color_base = (((self.color_center_bot >> 7) & 1) * 4 + 1) * 8;
        let mode_x = self.mode_set & 3;
        let flip_y = which == 1;

        for y in y_min..y_max {
            let srcline = ((y + scrolly) & 0x1FF) as usize;
            let row = srcline >> 4;
            let py = srcline & 15;
            let dst_row = ((y as usize) - (VIS_Y_START as usize)) * (VIS_W as usize);

            for x in 0..256i32 {
                let srccol = match mode_x {
                    0 => ((x + scrollx) & 0xFF) as usize,
                    1 => ((x + scrollx + 0x100) & 0x1FF) as usize,
                    2 => (((x + scrollx) & 0xFF) + 0x100) as usize,
                    _ => ((x + scrollx) & 0x1FF) as usize,
                };
                let col = srccol >> 4;
                let px = srccol & 15;
                let tile_index = TILE_OFFSET[col * 32 + row] as usize;

                let is_empty =
                    if which == 0 { (tile_index & 0x80) != 0 } else { (tile_index & 0x80) == 0 };
                let pen =
                    if is_empty { 0 } else { self.sample_bg_tile(tile_index, px, py, flip_y) };
                let pix = color_base + pen;
                if (pix & 0x03) != 0 || opaque {
                    pen_buf[dst_row + x as usize] = pix;
                }
            }
        }
    }

    fn draw_center(&self, pen_buf: &mut [u8]) {
        let mut color = 0u8;
        if (self.color_center_bot & 0x10) != 0 {
            color |= 4;
        }
        if (self.color_center_bot & 0x20) != 0 {
            color |= 2;
        }
        if (self.color_center_bot & 0x40) != 0 {
            color |= 1;
        }
        if (self.color_center_bot & 0x80) != 0 {
            color = (color & 4) + ((color << 1) & 2) + ((color >> 1) & 1);
        }

        let sy = self.center_v_shift as i32;
        let sx = ((self.center_h_shift_space >> 2) & 0x3C) as i32;
        let mask = (self.color_center_bot & 3) as i32;

        for dy in 0..4i32 {
            let y = sy + dy;
            if y >= VIS_Y_START as i32 && y < VIS_Y_END as i32 && (y & mask) == (sy & mask) {
                let dst_row = ((y as usize) - (VIS_Y_START as usize)) * (VIS_W as usize);
                for x in 0..256i32 {
                    if (x & 16) != 0 || (self.center_h_shift_space & 1) != 0 {
                        let dx = ((sx + x) & 255) as usize;
                        pen_buf[dst_row + dx] = color;
                    }
                }
            }
        }
    }

    fn draw_fg(&self, pen_buf: &mut [u8], flip_screen: bool) {
        let color_base = (self.color_center_bot & 1) * 8;
        for y in VIS_Y_START as usize..VIS_Y_END as usize {
            let src_y = if flip_screen { 255 - y } else { y };
            let row = src_y >> 3;
            let py = src_y & 7;
            let dst_row = (y - VIS_Y_START as usize) * (VIS_W as usize);

            for x in 0..256usize {
                let src_x = if flip_screen { 255 - x } else { x };
                let col = src_x >> 3;
                let px = src_x & 7;
                let tile_index = (31 - col) * 32 + row;
                let code = self.fg_vram[tile_index] as usize
                    + 256 * ((self.color_ram[tile_index] & 3) as usize);
                let byte_off = code * 8 + py;
                let shift = 7 - px;
                let p2 = (self.char_ram[0x4000 + byte_off] >> shift) & 1;
                let p1 = (self.char_ram[0x2000 + byte_off] >> shift) & 1;
                let p0 = (self.char_ram[byte_off] >> shift) & 1;
                let pen = (p2 << 2) | (p1 << 1) | p0;
                if pen != 0 {
                    pen_buf[dst_row + x] = color_base + pen;
                }
            }
        }
    }

    fn draw_sprites(&self, pen_buf: &mut [u8], prio_buf: &mut [u8], flip_screen: bool) {
        let color_base = ((self.color_center_bot >> 1) & 1) * 8;
        let interleave = 0x20usize;
        let mut offs = 28 * interleave;
        for _ in 0..8 {
            let attr = self.fg_vram[offs];
            if (attr & 0x01) != 0 {
                let code = self.fg_vram[offs + interleave] as usize;
                let mut sx = 240i32 - self.fg_vram[offs + 3 * interleave] as i32;
                let mut sy = 240i32 - self.fg_vram[offs + 2 * interleave] as i32;
                let mut flipx = (attr & 0x04) != 0;
                let mut flipy = (attr & 0x02) != 0;
                if flip_screen {
                    sx = 240 - sx;
                    sy = 240 - sy;
                    flipx = !flipx;
                    flipy = !flipy;
                }
                let wrap_dy = if flip_screen { -256 } else { 256 };
                for &base_y in &[sy, sy + wrap_dy] {
                    for py in 0..16i32 {
                        let dy = base_y + py;
                        if dy < VIS_Y_START as i32 || dy >= VIS_Y_END as i32 {
                            continue;
                        }
                        let ty = if flipy { 15 - py } else { py } as usize;
                        let dst_row = ((dy as usize) - (VIS_Y_START as usize)) * (VIS_W as usize);
                        for px in 0..16i32 {
                            let dx = sx + px;
                            if !(0..256).contains(&dx) {
                                continue;
                            }
                            let tx = if flipx { 15 - px } else { px } as usize;
                            let byte_off =
                                if tx < 8 { code * 32 + 16 + ty } else { code * 32 + ty };
                            let shift = 7 - (tx & 7);
                            let p2 = (self.char_ram[0x4000 + byte_off] >> shift) & 1;
                            let p1 = (self.char_ram[0x2000 + byte_off] >> shift) & 1;
                            let p0 = (self.char_ram[byte_off] >> shift) & 1;
                            let pen = (p2 << 2) | (p1 << 1) | p0;
                            if pen != 0 {
                                let idx = dst_row + dx as usize;
                                pen_buf[idx] = color_base + pen;
                                prio_buf[idx] |= 1 << 1;
                            }
                        }
                    }
                }
            }
            offs = offs.saturating_sub(4 * interleave);
        }
    }

    fn draw_missiles(&self, pen_buf: &mut [u8], prio_buf: &mut [u8], flip_screen: bool) {
        let interleave = 0x20usize;
        let col0 = (self.color_missiles & 7) | 8;
        let col1 = ((self.color_missiles >> 4) & 7) | 8;

        for i in 0..8 {
            let offs = i * 4 * interleave;
            let pairs = [
                (
                    255i32 - self.color_ram[offs] as i32,
                    255i32 - self.color_ram[offs + 2 * interleave] as i32,
                    col0,
                    1u8 << 2,
                ),
                (
                    255i32 - self.color_ram[offs + interleave] as i32,
                    255i32 - self.color_ram[offs + 3 * interleave] as i32,
                    col1,
                    1u8 << 3,
                ),
            ];
            for (mut sy, mut sx, col, pbit) in pairs {
                if flip_screen {
                    sx = 240 - sx;
                    sy = 240 - sy;
                }
                sy -= 1;
                if sy >= VIS_Y_START as i32 && sy < VIS_Y_END as i32 {
                    let dst_row = ((sy as usize) - (VIS_Y_START as usize)) * (VIS_W as usize);
                    for step in 0..4 {
                        let dx = sx + step;
                        if (0..256).contains(&dx) {
                            let idx = dst_row + dx as usize;
                            pen_buf[idx] = col;
                            prio_buf[idx] |= pbit;
                        }
                    }
                }
            }
        }
    }

    #[inline]
    fn sample_obj(&self, obj: usize, x: usize, y: usize) -> u8 {
        let byte_idx = obj * 8 + (63 - y) * 16 + (7 - (x >> 3));
        (self.obj_ram[byte_idx] >> (7 - (x & 7))) & 1
    }

    fn draw_special_priority(&self, pen_buf: &mut [u8], prio_buf: &mut [u8]) {
        let crossing = self.mode_set & 3;
        if (crossing == 0 || (self.mode_set & 0x40) != 0) && (self.mode_set & 0x20) == 0 {
            return;
        }
        let c = self.color_center_bot;
        // bitswap<8>(c, 0, 1, 7, 2, 3, 4, 5, 6) & 0x27 | 0x08
        let bs = ((c & 0x01) << 7)
            | ((c & 0x02) << 5)
            | ((c & 0x80) >> 2)
            | ((c & 0x04) << 2)
            | (c & 0x08)
            | ((c & 0x10) >> 2)
            | ((c & 0x20) >> 4)
            | ((c & 0x40) >> 6);
        let color = (bs & 0x27) | 0x08;

        let mut sy = 64i32 - (self.part_v_shift as i32) + 1;
        if sy < 0 {
            sy += 256;
        }
        let sx = (self.part_h_shift as i32) - 128;
        let scroll = self.back_h_shift as i32;
        let obj_enabled = (self.mode_set & 0x80) != 0;
        let cross_on = (self.mode_set & 0x20) != 0;

        for y in VIS_Y_START as i32..VIS_Y_END as i32 {
            let dy = y - sy;
            let dst_row = ((y as usize) - (VIS_Y_START as usize)) * (VIS_W as usize);
            for x in 0..256i32 {
                let dx = x - sx;
                let mut pri2 = match crossing {
                    0 => true,
                    1 => x >= scroll,
                    2 => false,
                    _ => x < scroll,
                };
                if obj_enabled {
                    let hit = if (-64..0).contains(&dy) && (64..128).contains(&dx) {
                        self.sample_obj(0, (dx - 64) as usize, (-1 - dy) as usize) != 0
                    } else if (0..64).contains(&dy) && (64..128).contains(&dx) {
                        self.sample_obj(0, (dx - 64) as usize, dy as usize) != 0
                    } else if (-64..0).contains(&dy) && (0..64).contains(&dx) {
                        self.sample_obj(1, dx as usize, (-1 - dy) as usize) != 0
                    } else if (0..64).contains(&dy) && (0..64).contains(&dx) {
                        self.sample_obj(1, dx as usize, dy as usize) != 0
                    } else {
                        false
                    };
                    if hit {
                        pri2 = true;
                        let idx = dst_row + x as usize;
                        if cross_on && prio_buf[idx] == 0 {
                            pen_buf[idx] = color;
                        }
                    }
                }
                if !pri2 {
                    pen_buf[dst_row + x as usize] |= 0x10;
                }
            }
        }
    }

    fn render_frame(&mut self) {
        let flip_screen = (self.watchdog_flip & 1) != 0 && (self.dsw1 & 0x40) != 0;
        let mut pen_buf = [8u8; (VIS_W * VIS_H) as usize];
        let mut prio_buf = [0u8; (VIS_W * VIS_H) as usize];

        if (self.mode_set & 0x08) != 0 {
            self.draw_edge(&mut pen_buf, 0, true);
            self.draw_edge(&mut pen_buf, 1, true);
        }
        if (self.mode_set & 0x20) != 0 {
            self.draw_center(&mut pen_buf);
        } else {
            self.draw_center(&mut pen_buf);
            if (self.mode_set & 0x08) != 0 {
                self.draw_edge(&mut pen_buf, 0, false);
                self.draw_edge(&mut pen_buf, 1, false);
            }
        }
        self.draw_fg(&mut pen_buf, flip_screen);
        self.draw_sprites(&mut pen_buf, &mut prio_buf, flip_screen);
        self.draw_missiles(&mut pen_buf, &mut prio_buf, flip_screen);
        self.draw_special_priority(&mut pen_buf, &mut prio_buf);

        let mut rgb_lut = [[0u8; 4]; 64];
        for (pen, slot) in rgb_lut.iter_mut().enumerate() {
            let [r, g, b] = self.pen_rgb(pen as u8);
            *slot = [r, g, b, 0xFF];
        }

        let fb = self.fb.rgba_mut();
        for (i, &pen) in pen_buf.iter().enumerate() {
            let dst = i * 4;
            fb[dst..dst + 4].copy_from_slice(&rgb_lut[(pen & 0x3F) as usize]);
        }
    }
}

struct DecocassMainBus<'a>(&'a mut DecocassHw);

impl Deco16Bus for DecocassMainBus<'_> {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        self.0.main_read(addr)
    }
    #[inline]
    fn write(&mut self, addr: u16, value: u8) {
        self.0.main_write(addr, value);
    }
    #[inline]
    fn nmi(&mut self) -> bool {
        self.0.main_nmi_line
    }
}

struct DecocassAudioBus<'a>(&'a mut DecocassHw);

impl Bus6502 for DecocassAudioBus<'_> {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        self.0.audio_read(addr)
    }
    #[inline]
    fn write(&mut self, addr: u16, value: u8) {
        self.0.audio_write(addr, value);
    }
    #[inline]
    fn irq(&mut self) -> bool {
        self.0.audio_irq_pending
    }
    #[inline]
    fn nmi(&mut self) -> bool {
        self.0.audio_nmi_enabled && self.0.audio_nmi_state
    }
}

/// Complete DECO Cassette System board driver.
pub struct DecocassDriver {
    main_cpu: Deco16Cpu,
    audio_cpu: Cpu6502,
    hw: DecocassHw,
}

impl DecocassDriver {
    /// Constructs a new DECO Cassette System driver from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if initialization fails.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let hw = DecocassHw::new(rom_set)?;
        let mut drv = Self {
            main_cpu: Deco16Cpu::with_config(Deco16Config::encrypted_6502(
                DecryptorConfig::deco222(),
            )),
            audio_cpu: Cpu6502::new(Cpu6502Variant::Nmos),
            hw,
        };
        drv.apply_config(config);
        drv.reset();
        Ok(drv)
    }
}

impl ArcadeDriver for DecocassDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.hw.desc
    }

    fn hardware_summary(&self) -> String {
        "DECO 222 @ 750 kHz + 6502 @ 500 kHz + 2x AY-3-8910 (Clean-Room Cassette HLE)".to_string()
    }

    fn reset(&mut self) {
        self.hw.reset_state();
        self.main_cpu.reset();
        self.audio_cpu.reset();
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.update_inputs(input);
        self.hw.synth.begin_frame();

        let main_per_line =
            ((u64::from(MAIN_CYCLES_PER_LINE) * u64::from(self.hw.cpu_speed_percent)) / 100).max(1)
                as u32;

        for line in 0..VTOTAL {
            self.hw.vblank = !(VIS_Y_START..VIS_Y_END).contains(&line);

            // Audio NMI square wave toggles every 8 scanlines (`scanline & 8`).
            if (line & 7) == 0 {
                self.hw.audio_nmi_state = (line & 8) != 0;
            }

            // Step main CPU (48 cycles = 1 scanline at 750 kHz).
            let mut mran = 0u32;
            while mran < main_per_line {
                let mut bus = DecocassMainBus(&mut self.hw);
                mran += self.main_cpu.step(&mut bus).max(1);
            }

            // Handle audio CPU reset edge and step audio CPU (32 cycles at 500 kHz).
            if self.hw.audio_reset_edge {
                self.hw.audio_reset_edge = false;
                self.audio_cpu.reset();
            }
            if (self.hw.decocass_reset & 0x01) == 0 {
                let mut aran = 0u32;
                while aran < AUDIO_CYCLES_PER_LINE {
                    let before = self.audio_cpu.cycles();
                    let mut bus = DecocassAudioBus(&mut self.hw);
                    self.audio_cpu.step(&mut bus);
                    aran += (self.audio_cpu.cycles().wrapping_sub(before)).max(1) as u32;
                }
            }

            // Step dual AY-3-8910 (96 cycles at 1.5 MHz).
            self.hw.synth.advance_ay_clocks(AY_CYCLES_PER_LINE, render_audio);
        }

        self.hw.synth.finish_frame(REFRESH_HZ_MILLI, render_audio);
        if render_video {
            self.hw.render_frame();
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.hw.fb.width(),
            height: self.hw.fb.height(),
            rgba: self.hw.fb.rgba(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.hw.synth.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
        if config.dip_a != 0 {
            self.hw.dsw1 = config.dip_a;
        }
        if config.dip_b != 0 {
            self.hw.dsw2 = config.dip_b;
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DCAS", 2, |io, version| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.hw.synth.state(io);
            self.hw.main_ram.state(io);
            self.hw.char_ram.state(io);
            self.hw.fg_vram.state(io);
            self.hw.color_ram.state(io);
            self.hw.tile_ram.state(io);
            self.hw.obj_ram.state(io);
            self.hw.pal_ram.state(io);
            for rgb in &mut self.hw.indirect_rgb {
                rgb.state(io);
            }
            self.hw.audio_ram.state(io);
            self.hw.watchdog_flip.state(io);
            self.hw.color_missiles.state(io);
            self.hw.color_center_bot.state(io);
            self.hw.mode_set.state(io);
            self.hw.back_h_shift.state(io);
            self.hw.back_vl_shift.state(io);
            self.hw.back_vr_shift.state(io);
            self.hw.part_h_shift.state(io);
            self.hw.part_v_shift.state(io);
            self.hw.center_h_shift_space.state(io);
            self.hw.center_v_shift.state(io);
            self.hw.de0091_bank.state(io);
            self.hw.sound_latch.state(io);
            self.hw.sound_latch2.state(io);
            self.hw.sound_ack.state(io);
            self.hw.decocass_reset.state(io);
            self.hw.audio_nmi_enabled.state(io);
            self.hw.audio_nmi_state.state(io);
            self.hw.audio_irq_pending.state(io);
            self.hw.audio_reset_edge.state(io);
            self.hw.main_nmi_line.state(io);
            self.hw.vblank.state(io);
            self.hw.type2_xx_latch.state(io);
            self.hw.type2_d2_latch.state(io);
            self.hw.type2_promaddr.state(io);
            self.hw.type3_pal_19.state(io);
            self.hw.type3_ctrs.state(io);
            self.hw.type4_latch.state(io);
            self.hw.type4_ctrs.state(io);
            self.hw.type5_latch.state(io);
            self.hw.widel_latch.state(io);
            self.hw.widel_ctrs.state(io);
            self.hw.in0.state(io);
            self.hw.in1.state(io);
            self.hw.in2.state(io);
            self.hw.analog.state(io);
            self.hw.quad_latch.state(io);
            self.hw.dsw1.state(io);
            self.hw.dsw2.state(io);
            self.hw.prev_coin1.state(io);
            self.hw.prev_coin2.state(io);
            self.hw.mahjong_mux.state(io);
            if version >= 2 {
                self.hw.mcu_data_out.state(io);
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.main_ram)
    }
}

/// Constructs a DECO Cassette System board driver instance.
///
/// # Errors
/// Returns an error if initialization fails.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(DecocassDriver::new(rom_set, config)?))
}

/// Returns all ROM set descriptors for the `decocass` board family.
#[must_use]
pub fn rom_sets() -> &'static [&'static RomSetDesc] {
    decocass_roms::ALL_SETS
}
