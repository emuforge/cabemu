//! IGS Lord of Gun / Alien Challenge (`lordgun`) arcade board family driver.
//!
//! Hardware summary (from audited MAME `mame0289`: `src/mame/igs/lordgun.cpp`,
//! `src/mame/igs/lordgun.h`, `src/mame/igs/lordgun_v.cpp`,
//! `src/devices/machine/i8255.cpp`, `src/devices/machine/eeprom.cpp`, all `BSD-3-Clause`):
//! - Main CPU: Motorola 68000 @ 10 MHz (`20 MHz / 2`), VBlank on IPL 4 (`HOLD_LINE`).
//! - Sound CPU: Zilog Z80 @ 5 MHz (`20 MHz / 4`), NMI on main soundlatch write,
//!   dual 8-bit sound latches (`soundlatch1` / `soundlatch2`).
//! - Audio (`lordgun` / `lordgunu`): Yamaha YM3812 (OPL2) @ 3.579545 MHz (IRQ to Z80 `/INT`)
//!   + 1x OKI MSM6295 @ 1 MHz (Pin 7 high, 2x 256 KiB banks via `okibank_w`).
//! - Audio (`aliencha` / `alienchac`): Yamaha YMF278B (OPL4) @ 33.8688 MHz (OPL3 FM +
//!   24-channel wavetable PCM reading the 2 MiB `yrw801-m` ROM, IRQ to Z80 `/INT`)
//!   + 2x OKI MSM6295 @ 1 MHz (Pin 7 high).
//! - I/O: Dual Intel 8255A PPIs, 93C46 16-bit serial EEPROM, custom IGS protection
//!   device, dual calibrated optical light guns (`lordgun` / `lordgunu`), or
//!   multiplexed 3-bank DIP switches and 6-button fighting controls (`aliencha` / `alienchac`).
//! - Video: `448 x 224` @ 60 Hz (`visarea 0..448, 0..224`), 2048-entry `xBGR_444` palette,
//!   4 scrolling 6bpp tilemaps (`8x8`, `16x16` with line scroll, `32x32`, `8x8`),
//!   256 multi-tile `16x16` 6bpp sprites, 64 KiB priority lookup RAM, and whitescreen flash.

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::cps1::eeprom::Eeprom93c46;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for IGS Lord of Gun / Alien Challenge hardware.
pub const DRIVER_ID: &str = "lordgun";

/// Human-readable hardware family name registered in `cab-drivers`.
pub const FAMILY_NAME: &str = "IGS Lord of Gun / Alien Challenge";

const SCREEN_W: u32 = 448;
const SCREEN_H: u32 = 224;
const REFRESH_HZ: u64 = 60;

const M68K_CLOCK_HZ: u64 = 10_000_000; // 20 MHz / 2
const Z80_CLOCK_HZ: u64 = 5_000_000; // 20 MHz / 4
const M68K_CYCLES_PER_FRAME: u64 = M68K_CLOCK_HZ / REFRESH_HZ; // 166_666
const Z80_CYCLES_PER_FRAME: u64 = Z80_CLOCK_HZ / REFRESH_HZ; // 83_333
const SLICES_PER_FRAME: u64 = 100;
const SAMPLES_PER_FRAME: usize = (DEFAULT_SAMPLE_RATE / REFRESH_HZ as u32) as usize; // 735

// Exact rational sample rates relative to 5 MHz Z80 T-states:
// - YM3812: (3_579_545 / 72) / 5_000_000 = 715_909 / 72_000_000
const YM3812_NUM: u64 = 715_909;
const YM3812_DEN: u64 = 72_000_000;
// - YMF278B (OPL4): (33_868_800 / 768) / 5_000_000 = 44_100 / 5_000_000 = 441 / 50_000
const YMF278B_NUM: u64 = 441;
const YMF278B_DEN: u64 = 50_000;
// - OKIM6295 @ 1 MHz Pin 7 High: (1_000_000 / 132) / 5_000_000 = 1 / 660
const OKI_Z80_DIV: u64 = 660;

const TRANS_PEN: u16 = 0x003F;

const LORDGUN_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: 60.0,
    orientation: Orientation::Horizontal,
};

const fn rom(
    name: &'static str,
    offset: usize,
    size: usize,
    crc32: u32,
    flags: RomFlags,
) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags }
}

// ---------------------------------------------------------------------------
// ROM Set Manifests (2 Parents + 2 Clones = 4 Sets)
// ---------------------------------------------------------------------------

static LORDGUN_MAINCPU: [RomEntry; 2] = [
    rom("lord_gun_u144-ch.u144", 0x00000, 0x80000, 0xEA54_EE18, RomFlags::SKIP_1),
    rom("lord_gun_u122-ch.u122", 0x00001, 0x80000, 0x969A_0348, RomFlags::SKIP_1),
];

static LORDGUN_SOUNDCPU: [RomEntry; 1] =
    [rom("lord_gun_160.u160", 0x00000, 0x10000, 0xD59B_5E28, RomFlags::NONE)];

static LORDGUN_TILES0: [RomEntry; 3] = [
    rom("igs_t001.u8", 0x000000, 0x100000, 0x36DD_96F3, RomFlags::NONE),
    rom("igs_t002.u18", 0x100000, 0x100000, 0x816A_7665, RomFlags::NONE),
    rom("igs_t003.u19", 0x200000, 0x100000, 0xCBFE_E543, RomFlags::NONE),
];

static LORDGUN_TILES1: [RomEntry; 3] = [
    rom("igs_b001.u1", 0x000000, 0x200000, 0x3096_DE1C, RomFlags::NONE),
    rom("igs_b002.u2", 0x200000, 0x200000, 0x2234_531E, RomFlags::NONE),
    rom("igs_b003.u9", 0x400000, 0x200000, 0x6CBF_21AC, RomFlags::NONE),
];

static LORDGUN_SPRITES: [RomEntry; 15] = [
    rom("igs_a001.u22", 0x000000, 0x200000, 0x400A_BE33, RomFlags::NONE),
    rom("lord_gun_u24.u24", 0x200000, 0x080000, 0x454A_5B11, RomFlags::SKIP_1),
    rom("lord_gun_u23.u23", 0x200001, 0x080000, 0xA0D7_AADA, RomFlags::SKIP_1),
    rom("lord_gun_u7.u7", 0x300000, 0x080000, 0x95EF_3894, RomFlags::SKIP_1),
    rom("lord_gun_u14.u14", 0x300001, 0x080000, 0xDC8A_77A1, RomFlags::SKIP_1),
    rom("igs_a002.u21", 0x400000, 0x200000, 0xA481_0E38, RomFlags::NONE),
    rom("lord_gun_u5.u5", 0x600000, 0x080000, 0x63AA_10C3, RomFlags::SKIP_1),
    rom("lord_gun_u13.u13", 0x600001, 0x080000, 0x478E_248C, RomFlags::SKIP_1),
    rom("lord_gun_u4.u4", 0x700000, 0x080000, 0xD203_C24E, RomFlags::SKIP_1),
    rom("lord_gun_u11.u11", 0x700001, 0x080000, 0x7227_7DCD, RomFlags::SKIP_1),
    rom("igs_a003.u20", 0x800000, 0x200000, 0x649E_48D9, RomFlags::NONE),
    rom("lord_gun_u12.u12", 0xA00000, 0x080000, 0xA2A5_5D65, RomFlags::SKIP_1),
    rom("lord_gun_u6.u6", 0xA00001, 0x080000, 0xFE64_9605, RomFlags::SKIP_1),
    rom("lord_gun_u10.u10", 0xB00000, 0x080000, 0xEEA3_9E5E, RomFlags::SKIP_1),
    rom("lord_gun_u3.u3", 0xB00001, 0x080000, 0x2337_82F8, RomFlags::SKIP_1),
];

static LORDGUN_OKI1: [RomEntry; 1] =
    [rom("lord_gun_u161-3.u161", 0x00000, 0x80000, 0xB4E0_FA07, RomFlags::NONE)];

// MAME declares ROMREGION_LE | ROMREGION_16BIT; SWAP_16 converts little-endian 16-bit words
// into Eeprom93c46's internal big-endian 16-bit cell order.
static LORDGUN_EEPROM: [RomEntry; 1] =
    [rom("eeprom", 0x00, 0x80, 0x0DAD_0E43, RomFlags::SWAP_16.with(RomFlags::OPTIONAL))];

static LORDGUN_REGIONS: [RomRegionDesc; 7] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0,
        entries: &LORDGUN_MAINCPU,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x010000,
        fill_byte: 0,
        entries: &LORDGUN_SOUNDCPU,
    },
    RomRegionDesc { name: "tiles0", total_size: 0x300000, fill_byte: 0, entries: &LORDGUN_TILES0 },
    RomRegionDesc { name: "tiles1", total_size: 0x600000, fill_byte: 0, entries: &LORDGUN_TILES1 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0xC00000,
        fill_byte: 0,
        entries: &LORDGUN_SPRITES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x080000, fill_byte: 0, entries: &LORDGUN_OKI1 },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x000080,
        fill_byte: 0xFF,
        entries: &LORDGUN_EEPROM,
    },
];

static LORDGUN_SET: RomSetDesc = RomSetDesc {
    shortname: "lordgun",
    parent: None,
    bios: None,
    description: "Lord of Gun (World)",
    year: "1994",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: LORDGUN_SCREEN,
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: &LORDGUN_REGIONS,
};

static LORDGUNU_MAINCPU: [RomEntry; 2] = [
    rom("lord_gun_u10.u10", 0x00000, 0x80000, 0xACDA_77EF, RomFlags::SKIP_1),
    rom("lord_gun_u4.u4", 0x00001, 0x80000, 0xA1A6_1254, RomFlags::SKIP_1),
];

static LORDGUNU_SOUNDCPU: [RomEntry; 1] =
    [rom("lord_gun_u90.u90", 0x00000, 0x10000, 0xD59B_5E28, RomFlags::NONE)];

static LORDGUNU_TILES0: [RomEntry; 3] = [
    rom("igs_t001.u108", 0x000000, 0x100000, 0x36DD_96F3, RomFlags::NONE),
    rom("igs_t002.u114", 0x100000, 0x100000, 0x816A_7665, RomFlags::NONE),
    rom("igs_t003.u119", 0x200000, 0x100000, 0xCBFE_E543, RomFlags::NONE),
];

static LORDGUNU_TILES1: [RomEntry; 3] = [
    rom("igs_b001.u82", 0x000000, 0x200000, 0x3096_DE1C, RomFlags::NONE),
    rom("igs_b002.u91", 0x200000, 0x200000, 0x2234_531E, RomFlags::NONE),
    rom("igs_b003.u97", 0x400000, 0x200000, 0x6CBF_21AC, RomFlags::NONE),
];

static LORDGUNU_SPRITES: [RomEntry; 6] = [
    rom("igs_a001.u14", 0x000000, 0x200000, 0x400A_BE33, RomFlags::NONE),
    rom("igs_a004.u13", 0x200000, 0x200000, 0x5268_7264, RomFlags::NONE),
    rom("igs_a002.u9", 0x400000, 0x200000, 0xA481_0E38, RomFlags::NONE),
    rom("igs_a005.u8", 0x600000, 0x200000, 0xE32E_79E3, RomFlags::NONE),
    rom("igs_a003.u3", 0x800000, 0x200000, 0x649E_48D9, RomFlags::NONE),
    rom("igs_a006.u2", 0xA00000, 0x200000, 0x3928_8EB6, RomFlags::NONE),
];

static LORDGUNU_OKI1: [RomEntry; 1] =
    [rom("lord_gun_u100.u100", 0x00000, 0x80000, 0xB4E0_FA07, RomFlags::NONE)];

static LORDGUNU_REGIONS: [RomRegionDesc; 7] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0,
        entries: &LORDGUNU_MAINCPU,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x010000,
        fill_byte: 0,
        entries: &LORDGUNU_SOUNDCPU,
    },
    RomRegionDesc { name: "tiles0", total_size: 0x300000, fill_byte: 0, entries: &LORDGUNU_TILES0 },
    RomRegionDesc { name: "tiles1", total_size: 0x600000, fill_byte: 0, entries: &LORDGUNU_TILES1 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0xC00000,
        fill_byte: 0,
        entries: &LORDGUNU_SPRITES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x080000, fill_byte: 0, entries: &LORDGUNU_OKI1 },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x000080,
        fill_byte: 0xFF,
        entries: &LORDGUN_EEPROM,
    },
];

static LORDGUNU_SET: RomSetDesc = RomSetDesc {
    shortname: "lordgunu",
    parent: Some("lordgun"),
    bios: None,
    description: "Lord of Gun (USA)",
    year: "1994",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: LORDGUN_SCREEN,
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: &LORDGUNU_REGIONS,
};

static ALIENCHA_MAINCPU: [RomEntry; 1] =
    [rom("igsc0102.u81", 0x000000, 0x200000, 0xE343_2BE3, RomFlags::NONE)];

static ALIENCHA_SOUNDCPU: [RomEntry; 1] =
    [rom("hfh_s.u86", 0x00000, 0x10000, 0x5728_A9ED, RomFlags::NONE)];

static ALIENCHA_TILES0: [RomEntry; 3] = [
    rom("igst0101.u9", 0x000000, 0x100000, 0x2CE1_2D7B, RomFlags::NONE),
    rom("igst0102.u10", 0x100000, 0x100000, 0x542A_76A0, RomFlags::NONE),
    rom("igst0103.u11", 0x200000, 0x100000, 0xADF5_698A, RomFlags::NONE),
];

static ALIENCHA_TILES1: [RomEntry; 3] = [
    rom("igsb0101.u8", 0x000000, 0x200000, 0x5C99_5F7E, RomFlags::NONE),
    rom("igsb0102.u7", 0x200000, 0x200000, 0xA2AE_9BAF, RomFlags::NONE),
    rom("igsb0103.u6", 0x400000, 0x200000, 0x11B9_27AF, RomFlags::NONE),
];

static ALIENCHA_SPRITES: [RomEntry; 3] = [
    rom("igsa0101.u3", 0x000000, 0x400000, 0x374D_07C4, RomFlags::NONE),
    rom("igsa0102.u2", 0x400000, 0x400000, 0xDBEE_E7AC, RomFlags::NONE),
    rom("igsa0103.u1", 0x800000, 0x400000, 0xE5F1_9041, RomFlags::NONE),
];

static ALIENCHA_OKI1: [RomEntry; 1] =
    [rom("hfh_g.u65", 0x00000, 0x40000, 0xEC46_9B57, RomFlags::NONE)];

static ALIENCHA_OKI2: [RomEntry; 1] =
    [rom("hfh_g.u66", 0x00000, 0x40000, 0x7CFC_D98E, RomFlags::NONE)];

static ALIENCHA_YMF: [RomEntry; 1] =
    [rom("yrw801-m", 0x000000, 0x200000, 0x2A9D_8D43, RomFlags::NONE)];

static ALIENCHA_REGIONS: [RomRegionDesc; 8] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &ALIENCHA_MAINCPU,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x010000,
        fill_byte: 0,
        entries: &ALIENCHA_SOUNDCPU,
    },
    RomRegionDesc { name: "tiles0", total_size: 0x300000, fill_byte: 0, entries: &ALIENCHA_TILES0 },
    RomRegionDesc { name: "tiles1", total_size: 0x600000, fill_byte: 0, entries: &ALIENCHA_TILES1 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0xC00000,
        fill_byte: 0,
        entries: &ALIENCHA_SPRITES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x040000, fill_byte: 0, entries: &ALIENCHA_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x040000, fill_byte: 0, entries: &ALIENCHA_OKI2 },
    RomRegionDesc { name: "ymf", total_size: 0x200000, fill_byte: 0, entries: &ALIENCHA_YMF },
];

static ALIENCHA_SET: RomSetDesc = RomSetDesc {
    shortname: "aliencha",
    parent: None,
    bios: None,
    description: "Alien Challenge (World)",
    year: "1994",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: LORDGUN_SCREEN,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: &ALIENCHA_REGIONS,
};

static ALIENCHAC_MAINCPU: [RomEntry; 3] = [
    rom("hfh_p.u80", 0x000000, 0x080000, 0x5175_EBDC, RomFlags::SKIP_1),
    rom("hfh_p.u79", 0x000001, 0x080000, 0x42AD_978C, RomFlags::SKIP_1),
    rom("igsc0101.u81", 0x100000, 0x200000, 0x704C_48CF, RomFlags::NONE),
];

static ALIENCHAC_SOUNDCPU: [RomEntry; 1] =
    [rom("alien_u-86.u86", 0x00000, 0x10000, 0x5728_A9ED, RomFlags::NONE)];

static ALIENCHAC_OKI1: [RomEntry; 1] =
    [rom("alien_u65.u65", 0x00000, 0x40000, 0xEC46_9B57, RomFlags::NONE)];

static ALIENCHAC_OKI2: [RomEntry; 1] =
    [rom("alien_u66.u66", 0x00000, 0x40000, 0x7CFC_D98E, RomFlags::NONE)];

static ALIENCHAC_REGIONS: [RomRegionDesc; 8] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x300000,
        fill_byte: 0,
        entries: &ALIENCHAC_MAINCPU,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x010000,
        fill_byte: 0,
        entries: &ALIENCHAC_SOUNDCPU,
    },
    RomRegionDesc { name: "tiles0", total_size: 0x300000, fill_byte: 0, entries: &ALIENCHA_TILES0 },
    RomRegionDesc { name: "tiles1", total_size: 0x600000, fill_byte: 0, entries: &ALIENCHA_TILES1 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0xC00000,
        fill_byte: 0,
        entries: &ALIENCHA_SPRITES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x040000, fill_byte: 0, entries: &ALIENCHAC_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x040000, fill_byte: 0, entries: &ALIENCHAC_OKI2 },
    RomRegionDesc { name: "ymf", total_size: 0x200000, fill_byte: 0, entries: &ALIENCHA_YMF },
];

static ALIENCHAC_SET: RomSetDesc = RomSetDesc {
    shortname: "alienchac",
    parent: Some("aliencha"),
    bios: None,
    description: "Alien Challenge (China)",
    year: "1994",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: LORDGUN_SCREEN,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: &ALIENCHAC_REGIONS,
};

/// All static ROM set manifests for the IGS Lord of Gun / Alien Challenge family.
pub static ROM_SETS: &[&RomSetDesc] = &[&LORDGUN_SET, &LORDGUNU_SET, &ALIENCHA_SET, &ALIENCHAC_SET];

// ---------------------------------------------------------------------------
// Hardware Variant, Light-Gun Calibration, and ROM Decryption
// ---------------------------------------------------------------------------

/// Hardware board sub-type within the Lord of Gun / Alien Challenge family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoardKind {
    /// Lord of Gun (`lordgun`, `lordgunu`): encrypted 68k ROM, YM3812 + 1x banked OKI6295, dual light guns.
    LordGun,
    /// Alien Challenge (`aliencha`, `alienchac`): unencrypted 68k ROM, YMF278B + 2x OKI6295, multiplexed DIPs.
    AlienChallenge,
}

impl BoardKind {
    fn from_shortname(name: &str) -> Self {
        match name {
            "aliencha" | "alienchac" => Self::AlienChallenge,
            _ => Self::LordGun,
        }
    }
}

/// Decrypts the Lord of Gun 68000 program ROM in-place (`init_lordgun` in `lordgun.cpp`).
///
/// Big-endian 16-bit word `i` has bit 4 of its low byte flipped when
/// `(i & 0x0120) == 0x0100 || (i & 0x0A00) == 0x0800`.
fn decrypt_lordgun_rom(rom: &mut [u8]) {
    let words = rom.len() / 2;
    for i in 0..words {
        if (i & 0x0120) == 0x0100 || (i & 0x0A00) == 0x0800 {
            rom[i * 2 + 1] ^= 0x10;
        }
    }
}

/// Hardware light-gun X counter calibration lookup table (`lordgun_v.cpp`, 414 entries).
///
/// Maps `hw_x - 0x3C` to screen pixel X (`0..448`), with index 0 (`-100`) off-screen.
const LORDGUN_GUN_X_TABLE: [i32; 414] = [
    -100, 0x001, 0x001, 0x002, 0x002, 0x003, 0x003, 0x004, 0x005, 0x006, 0x007, 0x008, 0x009,
    0x00A, 0x00B, 0x00C, 0x00D, 0x00E, 0x00F, 0x010, 0x011, 0x012, 0x013, 0x014, 0x015, 0x016,
    0x017, 0x018, 0x019, 0x01A, 0x01B, 0x01C, 0x01D, 0x01E, 0x01F, 0x020, 0x021, 0x022, 0x023,
    0x024, 0x025, 0x026, 0x027, 0x028, 0x029, 0x02A, 0x02B, 0x02C, 0x02D, 0x02E, 0x02F, 0x030,
    0x031, 0x032, 0x033, 0x034, 0x035, 0x036, 0x037, 0x038, 0x039, 0x03A, 0x03B, 0x03C, 0x03D,
    0x03E, 0x03F, 0x040, 0x041, 0x043, 0x044, 0x045, 0x046, 0x047, 0x048, 0x049, 0x04A, 0x04B,
    0x04C, 0x04E, 0x04F, 0x050, 0x051, 0x052, 0x053, 0x054, 0x055, 0x056, 0x057, 0x059, 0x05A,
    0x05B, 0x05C, 0x05D, 0x05E, 0x05F, 0x060, 0x061, 0x05A, 0x063, 0x065, 0x066, 0x067, 0x068,
    0x069, 0x06A, 0x06B, 0x06C, 0x06D, 0x06E, 0x06F, 0x071, 0x072, 0x074, 0x075, 0x077, 0x078,
    0x07A, 0x07B, 0x07D, 0x07E, 0x080, 0x081, 0x083, 0x085, 0x087, 0x089, 0x08B, 0x08D, 0x08E,
    0x08F, 0x090, 0x092, 0x093, 0x095, 0x097, 0x098, 0x099, 0x09A, 0x09B, 0x09C, 0x09D, 0x09E,
    0x0A0, 0x0A1, 0x0A2, 0x0A3, 0x0A4, 0x0A5, 0x0A6, 0x0A7, 0x0A8, 0x0A9, 0x0AA, 0x0AC, 0x0AD,
    0x0AE, 0x0AF, 0x0B0, 0x0B1, 0x0B2, 0x0B3, 0x0B4, 0x0B5, 0x0B6, 0x0B8, 0x0B9, 0x0BA, 0x0BB,
    0x0BC, 0x0BD, 0x0BE, 0x0BF, 0x0C0, 0x0C1, 0x0C2, 0x0C4, 0x0C5, 0x0C6, 0x0C7, 0x0C8, 0x0C9,
    0x0CA, 0x0CB, 0x0CC, 0x0CD, 0x0CF, 0x0D0, 0x0D1, 0x0D2, 0x0D3, 0x0D4, 0x0D5, 0x0D6, 0x0D7,
    0x0D8, 0x0D9, 0x0DB, 0x0DC, 0x0DD, 0x0DE, 0x0DF, 0x0E0, 0x0E1, 0x0E2, 0x0E3, 0x0E4, 0x0E5,
    0x0E7, 0x0E8, 0x0E9, 0x0EA, 0x0EB, 0x0EC, 0x0ED, 0x0EE, 0x0EF, 0x0F0, 0x0F1, 0x0F3, 0x0F4,
    0x0F5, 0x0F6, 0x0F7, 0x0F8, 0x0F9, 0x0FA, 0x0FB, 0x0FC, 0x0FE, 0x0FF, 0x100, 0x101, 0x102,
    0x103, 0x104, 0x105, 0x106, 0x107, 0x108, 0x10A, 0x10B, 0x10C, 0x10D, 0x10E, 0x10F, 0x110,
    0x111, 0x112, 0x113, 0x114, 0x116, 0x117, 0x118, 0x119, 0x11A, 0x11B, 0x11C, 0x11D, 0x11E,
    0x11F, 0x120, 0x122, 0x123, 0x124, 0x125, 0x126, 0x127, 0x128, 0x129, 0x12A, 0x12B, 0x12C,
    0x12E, 0x12F, 0x130, 0x131, 0x132, 0x133, 0x134, 0x135, 0x136, 0x137, 0x139, 0x13A, 0x13B,
    0x13C, 0x13D, 0x13E, 0x13F, 0x140, 0x141, 0x142, 0x143, 0x145, 0x146, 0x147, 0x148, 0x149,
    0x14A, 0x14B, 0x14C, 0x14D, 0x14E, 0x14F, 0x151, 0x152, 0x153, 0x154, 0x155, 0x156, 0x157,
    0x158, 0x159, 0x15A, 0x15B, 0x15D, 0x15E, 0x15F, 0x160, 0x161, 0x162, 0x163, 0x164, 0x165,
    0x166, 0x167, 0x169, 0x16A, 0x16B, 0x16C, 0x16D, 0x16E, 0x16F, 0x170, 0x171, 0x172, 0x174,
    0x175, 0x176, 0x177, 0x178, 0x179, 0x17A, 0x17B, 0x17C, 0x17D, 0x17E, 0x17F, 0x180, 0x181,
    0x182, 0x183, 0x184, 0x185, 0x186, 0x187, 0x188, 0x189, 0x18A, 0x18B, 0x18C, 0x18D, 0x18E,
    0x18F, 0x190, 0x191, 0x192, 0x193, 0x194, 0x195, 0x196, 0x197, 0x198, 0x199, 0x19A, 0x19B,
    0x19C, 0x19D, 0x19E, 0x19F, 0x1A0, 0x1A1, 0x1A2, 0x1A3, 0x1A4, 0x1A5, 0x1A6, 0x1A7, 0x1A8,
    0x1A9, 0x1AA, 0x1AB, 0x1AC, 0x1AD, 0x1AE, 0x1AF, 0x1B0, 0x1B1, 0x1B2, 0x1B3, 0x1B4, 0x1B5,
    0x1B6, 0x1B7, 0x1B8, 0x1B9, 0x1BA, 0x1BB, 0x1BC, 0x1BD, 0x1BE, 0x1BF, 0x1BF,
];

const GUN_X_MIN: u16 = 0x3C;
const GUN_X_MAX: u16 = 0x1D8;

/// Latched hardware optical light-gun state for one player (`lordgun_v.cpp`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct GunLatch {
    scr_x: i32,
    scr_y: i32,
    hw_x: u16,
    hw_y: u16,
}

impl GunLatch {
    /// Converts a raw hardware counter `(raw_x, raw_y)` to screen coordinates via
    /// [`LORDGUN_GUN_X_TABLE`] (`calc_gun_scr` in `lordgun_v.cpp`).
    fn calc_gun_scr(&mut self, raw_x: u16, raw_y: u16) {
        let rel = i32::from(raw_x) - i32::from(GUN_X_MIN);
        let idx =
            if rel < 0 || (rel as usize) >= LORDGUN_GUN_X_TABLE.len() { 0 } else { rel as usize };
        self.scr_x = LORDGUN_GUN_X_TABLE[idx];
        self.scr_y = i32::from(raw_y);
    }

    /// Latches hardware gun registers, zeroing both when off-screen (`update_gun` in `lordgun_v.cpp`).
    fn update_gun(&mut self, raw_x: u16, raw_y: u16, offscreen: bool) {
        if offscreen {
            self.hw_x = 0;
            self.hw_y = 0;
            self.scr_x = -100;
            self.scr_y = 0;
            return;
        }
        self.hw_x = raw_x;
        self.hw_y = raw_y;
        self.calc_gun_scr(raw_x, raw_y);
        if !(0..SCREEN_W as i32).contains(&self.scr_x)
            || !(0..SCREEN_H as i32).contains(&self.scr_y)
        {
            self.hw_x = 0;
            self.hw_y = 0;
        }
    }
}

impl Stateful for GunLatch {
    fn state(&mut self, io: &mut StateIo) {
        self.scr_x.state(io);
        self.scr_y.state(io);
        self.hw_x.state(io);
        self.hw_y.state(io);
    }
}

/// Maps normalized screen aim `(norm_x, norm_y)` in `[0.0, 1.0]` to calibrated Lord of Gun
/// hardware counter values `(hw_x, hw_y)` by inverting [`LORDGUN_GUN_X_TABLE`].
fn aim_norm_to_gun_hw(norm_x: f32, norm_y: f32) -> (u16, u16) {
    let target_x = (norm_x.clamp(0.0, 1.0) * (SCREEN_W - 1) as f32).round() as i32;
    let target_y = (norm_y.clamp(0.0, 1.0) * (SCREEN_H - 1) as f32).round() as i32;

    // Invert LORDGUN_GUN_X_TABLE[1..=0x19C] so the game's own ROM calibration table lands
    // directly on target_x across the full 448-pixel visible width.
    let max_idx = usize::from(GUN_X_MAX - GUN_X_MIN).min(LORDGUN_GUN_X_TABLE.len() - 1);
    let mut best_idx = 1usize;
    let mut best_err = i32::MAX;
    for (idx, &scr_x) in LORDGUN_GUN_X_TABLE.iter().enumerate().take(max_idx + 1).skip(1) {
        let err = (scr_x - target_x).abs();
        if err < best_err {
            best_err = err;
            best_idx = idx;
            if err == 0 {
                break;
            }
        }
    }
    let hw_x = GUN_X_MIN + best_idx as u16;
    let hw_y = target_y.clamp(0, (SCREEN_H - 1) as i32) as u16;
    (hw_x, hw_y)
}

// ---------------------------------------------------------------------------
// Intel 8255A PPI (Mode 0 + BSR)
// ---------------------------------------------------------------------------

/// Intel 8255A Programmable Peripheral Interface (Mode 0 + Port C BSR).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ppi8255 {
    ctrl: u8,
    out_a: u8,
    out_b: u8,
    out_c: u8,
}

impl Default for Ppi8255 {
    fn default() -> Self {
        Self::new()
    }
}

impl Ppi8255 {
    const fn new() -> Self {
        Self { ctrl: 0x9B, out_a: 0, out_b: 0, out_c: 0 }
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    fn effective_c_out(&self) -> u8 {
        let lo = if (self.ctrl & 0x01) == 0 { self.out_c & 0x0F } else { 0x0F };
        let hi = if (self.ctrl & 0x08) == 0 { self.out_c & 0xF0 } else { 0xF0 };
        hi | lo
    }

    fn read<FA, FB, FC>(&self, reg: usize, mut in_a: FA, mut in_b: FB, mut in_c: FC) -> u8
    where
        FA: FnMut() -> u8,
        FB: FnMut() -> u8,
        FC: FnMut() -> u8,
    {
        match reg & 3 {
            0 => {
                if (self.ctrl & 0x10) != 0 {
                    in_a()
                } else {
                    self.out_a
                }
            }
            1 => {
                if (self.ctrl & 0x02) != 0 {
                    in_b()
                } else {
                    self.out_b
                }
            }
            2 => {
                let ext = in_c();
                let lo = if (self.ctrl & 0x01) != 0 { ext & 0x0F } else { self.out_c & 0x0F };
                let hi = if (self.ctrl & 0x08) != 0 { ext & 0xF0 } else { self.out_c & 0xF0 };
                hi | lo
            }
            _ => self.ctrl,
        }
    }

    fn write<FA, FB, FC>(&mut self, reg: usize, val: u8, mut cb_a: FA, mut cb_b: FB, mut cb_c: FC)
    where
        FA: FnMut(u8),
        FB: FnMut(u8),
        FC: FnMut(u8),
    {
        match reg & 3 {
            0 => {
                self.out_a = val;
                if (self.ctrl & 0x10) == 0 {
                    cb_a(val);
                }
            }
            1 => {
                self.out_b = val;
                if (self.ctrl & 0x02) == 0 {
                    cb_b(val);
                }
            }
            2 => {
                self.out_c = val;
                if (self.ctrl & 0x09) != 0x09 {
                    cb_c(self.effective_c_out());
                }
            }
            _ => {
                if (val & 0x80) == 0 {
                    // Port C Bit Set/Reset (BSR)
                    let bit = (val >> 1) & 7;
                    if (val & 1) != 0 {
                        self.out_c |= 1 << bit;
                    } else {
                        self.out_c &= !(1 << bit);
                    }
                    if (self.ctrl & 0x09) != 0x09 {
                        cb_c(self.effective_c_out());
                    }
                } else {
                    self.ctrl = val;
                    self.out_a = 0;
                    self.out_b = 0;
                    self.out_c = 0;
                    if (self.ctrl & 0x10) == 0 {
                        cb_a(0);
                    }
                    if (self.ctrl & 0x02) == 0 {
                        cb_b(0);
                    }
                    if (self.ctrl & 0x09) != 0x09 {
                        cb_c(self.effective_c_out());
                    }
                }
            }
        }
    }
}

impl Stateful for Ppi8255 {
    fn state(&mut self, io: &mut StateIo) {
        self.ctrl.state(io);
        self.out_a.state(io);
        self.out_b.state(io);
        self.out_c.state(io);
    }
}

// ---------------------------------------------------------------------------
// Yamaha YMF278B (OPL4) Synthesizer (OPL3 FM via forge-opl + 24-ch Wavetable PCM)
// Clean-room implementation from the public Yamaha YMF278B Application Manual.
// ---------------------------------------------------------------------------

/// 3 dB step mix attenuation multipliers (`0..=6` = `0..-18 dB`, `7` = mute) in Q8 (`256 = 1.0`).
const OPL4_MIX_LEVEL: [i32; 8] = [256, 181, 128, 91, 64, 45, 32, 0];

/// Datasheet LFO frequency increments in 16.16 phase units per 44.1 kHz sample
/// (`0.168, 2.019, 3.196, 4.206, 5.215, 5.888, 6.224, 7.066 Hz`).
const OPL4_LFO_STEP: [u32; 8] =
    [16_384, 196_790, 311_484, 409_918, 508_255, 573_852, 606_598, 688_662];

/// Datasheet vibrato depth in fractional pitch units (approx `0, 3.4, 5.1, 6.8, 10.1, 20.2, 40.2, 79.3` cents).
const OPL4_VIB_DEPTH: [i32; 8] = [0, 2, 3, 4, 6, 12, 24, 48];

/// Datasheet tremolo (AM) depth in 10-bit attenuation units (`0.09375 dB` per unit).
const OPL4_AM_DEPTH: [u16; 8] = [0, 19, 31, 39, 47, 63, 79, 127];

/// Standard Yamaha EG attenuation increment pattern (`13` rows x `8` steps).
const OPL4_EG_INC: [[u8; 8]; 13] = [
    [0, 1, 0, 1, 0, 1, 0, 1],
    [0, 1, 0, 1, 1, 1, 0, 1],
    [0, 1, 1, 1, 0, 1, 1, 1],
    [0, 1, 1, 1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1, 1, 1, 1],
    [1, 1, 1, 2, 1, 1, 1, 2],
    [1, 2, 1, 2, 1, 2, 1, 2],
    [1, 2, 2, 2, 1, 2, 2, 2],
    [2, 2, 2, 2, 2, 2, 2, 2],
    [2, 2, 2, 4, 2, 2, 2, 4],
    [2, 4, 2, 4, 2, 4, 2, 4],
    [2, 4, 4, 4, 2, 4, 4, 4],
    [4, 4, 4, 4, 4, 4, 4, 4],
];

const WT_ENV_OFF: u8 = 0;
const WT_ENV_ATTACK: u8 = 1;
const WT_ENV_DECAY1: u8 = 2;
const WT_ENV_DECAY2: u8 = 3;
const WT_ENV_RELEASE: u8 = 4;

/// Builds a 1024-entry Q12 (`0..=4096`) linear gain lookup table for 10-bit attenuation
/// (`0.09375 dB` per step, i.e., `2^(-att / 64.0)`).
fn build_att_table() -> [i32; 1024] {
    let mut table = [0i32; 1024];
    for (att, slot) in table.iter_mut().enumerate() {
        if att >= 1020 {
            *slot = 0;
        } else {
            let gain = 2.0f64.powf(-(att as f64) / 64.0);
            *slot = (gain * 4096.0).round() as i32;
        }
    }
    table
}

/// One of the 24 YMF278B (OPL4) wavetable PCM channels.
#[derive(Clone, Debug)]
struct Ymf278bChannel {
    wave_num: u16,
    header_dirty: bool,
    bits: u8,
    start_addr: u32,
    loop_addr: u32,
    end_addr: u32,
    fnum: u16,
    oct: i8,
    pseudo_reverb: bool,
    tl: u8,
    cur_tl: u16, // Q4 smoothed TL (0..=2032)
    key_on: bool,
    damp: bool,
    pan: u8,
    lfo_freq: u8,
    vib: u8,
    am: u8,
    ar: u8,
    d1r: u8,
    dl: u8,
    d2r: u8,
    rc: u8,
    rr: u8,
    // Runtime playback state
    active: bool,
    pos: u32,
    frac: u32, // 16-bit fractional sample offset (0..65536)
    env_state: u8,
    env_vol: u16, // 0 = loudest, 1023 = silent
    lfo_phase: u32,
}

impl Default for Ymf278bChannel {
    fn default() -> Self {
        Self::new()
    }
}

impl Ymf278bChannel {
    const fn new() -> Self {
        Self {
            wave_num: 0,
            header_dirty: false,
            bits: 0,
            start_addr: 0,
            loop_addr: 0,
            end_addr: 0,
            fnum: 0,
            oct: 0,
            pseudo_reverb: false,
            tl: 0x7F,
            cur_tl: 0x7F << 4,
            key_on: false,
            damp: false,
            pan: 0,
            lfo_freq: 0,
            vib: 0,
            am: 0,
            ar: 0,
            d1r: 0,
            dl: 0,
            d2r: 0,
            rc: 15,
            rr: 15,
            active: false,
            pos: 0,
            frac: 0,
            env_state: WT_ENV_OFF,
            env_vol: 1023,
            lfo_phase: 0,
        }
    }

    fn load_header(&mut self, rom: &[u8], wave_tbl_hdr: u8) {
        self.header_dirty = false;
        let hdr_addr = if self.wave_num < 384 || wave_tbl_hdr == 0 {
            usize::from(self.wave_num) * 12
        } else {
            usize::from(wave_tbl_hdr) * 0x8_0000 + usize::from(self.wave_num - 384) * 12
        };
        let Some(h) = rom.get(hdr_addr..hdr_addr + 12) else {
            return;
        };
        self.bits = (h[0] >> 6) & 0x03;
        self.start_addr = (u32::from(h[0] & 0x3F) << 16) | (u32::from(h[1]) << 8) | u32::from(h[2]);
        self.loop_addr = u32::from(u16::from_be_bytes([h[3], h[4]]));
        self.end_addr = u32::from(u16::from_be_bytes([h[5], h[6]]) ^ 0xFFFF);
        self.lfo_freq = (h[7] >> 3) & 0x07;
        self.vib = h[7] & 0x07;
        self.ar = (h[8] >> 4) & 0x0F;
        self.d1r = h[8] & 0x0F;
        self.dl = (h[9] >> 4) & 0x0F;
        self.d2r = h[9] & 0x0F;
        self.rc = (h[10] >> 4) & 0x0F;
        self.rr = h[10] & 0x0F;
        self.am = h[11] & 0x07;
    }

    fn read_sample(&self, rom: &[u8], sample_idx: u32) -> i32 {
        if rom.is_empty() {
            return 0;
        }
        let mask = rom.len() - 1;
        let read_byte = |addr: usize| -> u8 {
            if rom.len().is_power_of_two() { rom[addr & mask] } else { rom[addr % rom.len()] }
        };
        let base = self.start_addr as usize;
        match self.bits {
            0 => {
                // 8-bit signed linear PCM
                let b = read_byte(base + sample_idx as usize);
                i32::from((u16::from(b) << 8) as i16)
            }
            1 => {
                // 12-bit signed linear PCM: 2 samples packed in 3 bytes.
                // Byte 0 = even[11:4], Byte 1 = odd[3:0] (hi) | even[3:0] (lo), Byte 2 = odd[11:4].
                let pair_off = base + ((sample_idx as usize) >> 1) * 3;
                let b1 = read_byte(pair_off + 1);
                let s16 = if (sample_idx & 1) == 0 {
                    let b0 = read_byte(pair_off);
                    ((u16::from(b0) << 8) | (u16::from(b1 & 0x0F) << 4)) as i16
                } else {
                    let b2 = read_byte(pair_off + 2);
                    ((u16::from(b2) << 8) | u16::from(b1 & 0xF0)) as i16
                };
                i32::from(s16)
            }
            2 => {
                // 16-bit big-endian signed linear PCM
                let off = base + (sample_idx as usize) * 2;
                let hi = read_byte(off);
                let lo = read_byte(off + 1);
                i32::from(i16::from_be_bytes([hi, lo]))
            }
            _ => 0,
        }
    }

    fn step_envelope(&mut self, eg_clock: u32) {
        if self.env_state == WT_ENV_OFF {
            return;
        }
        if self.env_state == WT_ENV_DECAY1 {
            let dl_target = if self.dl == 15 { 1023 } else { u16::from(self.dl) << 5 };
            if self.env_vol >= dl_target {
                self.env_state = WT_ENV_DECAY2;
            }
        }
        let eff_rate: u8 = if self.damp {
            48
        } else if self.pseudo_reverb
            && self.env_vol >= 0x180
            && matches!(self.env_state, WT_ENV_DECAY2 | WT_ENV_RELEASE)
        {
            20
        } else {
            let base = match self.env_state {
                WT_ENV_ATTACK => self.ar,
                WT_ENV_DECAY1 => self.d1r,
                WT_ENV_DECAY2 => self.d2r,
                WT_ENV_RELEASE => self.rr,
                _ => 0,
            };
            if base == 0 {
                return;
            }
            let krs = if self.rc == 15 {
                0
            } else {
                ((i32::from(self.oct) + i32::from(self.rc)) * 2 + i32::from((self.fnum >> 9) & 1))
                    .clamp(0, 15) as u8
            };
            (base * 4 + krs).min(63)
        };

        let hi = eff_rate >> 2;
        let lo = eff_rate & 3;
        let shift = u32::from(12u8.saturating_sub(hi));
        if (eg_clock & ((1u32 << shift) - 1)) != 0 {
            return;
        }
        let step_idx = ((eg_clock >> shift) & 7) as usize;
        let row = match hi {
            0..=12 => usize::from(lo),
            13 => usize::from(4 + lo),
            14 => usize::from(8 + lo),
            _ => 12,
        };
        let delta = u16::from(OPL4_EG_INC[row][step_idx]);

        match self.env_state {
            WT_ENV_ATTACK => {
                if eff_rate >= 60 {
                    self.env_vol = 0;
                } else if delta > 0 {
                    let step = ((u32::from(self.env_vol) * u32::from(delta)) >> 4) + 1;
                    self.env_vol = self.env_vol.saturating_sub(step as u16);
                }
                if self.env_vol == 0 {
                    self.env_state = WT_ENV_DECAY1;
                }
            }
            WT_ENV_DECAY1 => {
                let dl_target = if self.dl == 15 { 1023 } else { u16::from(self.dl) << 5 };
                self.env_vol = self.env_vol.saturating_add(delta).min(1023);
                if self.env_vol >= dl_target {
                    self.env_state = WT_ENV_DECAY2;
                }
            }
            WT_ENV_DECAY2 | WT_ENV_RELEASE => {
                self.env_vol = self.env_vol.saturating_add(delta).min(1023);
                if self.env_vol >= 1023 {
                    self.env_state = WT_ENV_OFF;
                    self.active = false;
                }
            }
            _ => {}
        }
    }

    fn step_sample(&mut self, rom: &[u8], eg_clock: u32, att_table: &[i32; 1024]) -> (i32, i32) {
        if !self.active || self.env_state == WT_ENV_OFF {
            return (0, 0);
        }

        // Smooth TL interpolation toward target when LD = 0.
        let target_tl = u16::from(self.tl) << 4;
        if self.cur_tl < target_tl {
            self.cur_tl = (self.cur_tl + 2).min(target_tl);
        } else if self.cur_tl > target_tl {
            self.cur_tl = self.cur_tl.saturating_sub(2).max(target_tl);
        }

        // LFO triangle wave (-128..=+127 for VIB, 0..=255 for AM).
        self.lfo_phase = self.lfo_phase.wrapping_add(OPL4_LFO_STEP[usize::from(self.lfo_freq & 7)]);
        let lfo_top = ((self.lfo_phase >> 23) & 0x1FF) as i32;
        let tri_u = if lfo_top < 256 { lfo_top } else { 511 - lfo_top }; // 0..=255
        let tri_s = tri_u - 128; // -128..=+127

        // Interpolated PCM sample.
        let s0 = self.read_sample(rom, self.pos);
        let next_pos = if self.pos >= self.end_addr { self.loop_addr } else { self.pos + 1 };
        let s1 = self.read_sample(rom, next_pos);
        let sample = s0 + (((s1 - s0) * (self.frac as i32)) >> 16);

        // Advance phase: step = (1024 + fnum) * 2^(oct + 6) in Q16.
        let shift = i32::from(self.oct) + 6;
        let base_step = if shift >= 0 {
            (1024u32 + u32::from(self.fnum)) << (shift as u32)
        } else {
            (1024u32 + u32::from(self.fnum)) >> ((-shift) as u32)
        };
        let vib_mod = if self.vib > 0 {
            let depth = OPL4_VIB_DEPTH[usize::from(self.vib & 7)];
            ((i64::from(base_step) * i64::from(tri_s) * i64::from(depth)) >> 19) as i32
        } else {
            0
        };
        let step = (base_step as i64 + i64::from(vib_mod)).max(1) as u32;
        let next_frac = self.frac + step;
        let advance = next_frac >> 16;
        self.frac = next_frac & 0xFFFF;
        if advance > 0 {
            self.pos = self.pos.saturating_add(advance);
            if self.pos > self.end_addr {
                let loop_len = self.end_addr.saturating_sub(self.loop_addr).saturating_add(1);
                if loop_len > 0 {
                    self.pos = self.loop_addr + ((self.pos - self.loop_addr) % loop_len);
                } else {
                    self.pos = self.loop_addr;
                }
            }
        }

        // Step EG.
        self.step_envelope(eg_clock);

        // Combine envelope, TL, AM, and panpot attenuation.
        if self.pan == 8 {
            return (0, 0);
        }
        let am_att = if self.am > 0 {
            ((u32::from(OPL4_AM_DEPTH[usize::from(self.am & 7)]) * (tri_u as u32)) >> 8) as u16
        } else {
            0
        };
        let tl_att = (self.cur_tl >> 4) * 4;
        let base_att = self.env_vol.saturating_add(tl_att).saturating_add(am_att);
        let (att_l, att_r) = match self.pan {
            0 => (base_att, base_att),
            1..=7 => (base_att.saturating_add(u16::from(self.pan) << 5), base_att),
            9..=15 => (base_att, base_att.saturating_add(u16::from(16 - self.pan) << 5)),
            _ => (1023, 1023),
        };
        let gain_l = att_table[usize::from(att_l.min(1023))];
        let gain_r = att_table[usize::from(att_r.min(1023))];
        // Scale down by 4x per channel so 24 active channels sum with clean headroom.
        let out_l = (sample * gain_l) >> 14;
        let out_r = (sample * gain_r) >> 14;
        (out_l, out_r)
    }
}

impl Stateful for Ymf278bChannel {
    fn state(&mut self, io: &mut StateIo) {
        self.wave_num.state(io);
        self.header_dirty.state(io);
        self.bits.state(io);
        self.start_addr.state(io);
        self.loop_addr.state(io);
        self.end_addr.state(io);
        self.fnum.state(io);
        self.oct.state(io);
        self.pseudo_reverb.state(io);
        self.tl.state(io);
        self.cur_tl.state(io);
        self.key_on.state(io);
        self.damp.state(io);
        self.pan.state(io);
        self.lfo_freq.state(io);
        self.vib.state(io);
        self.am.state(io);
        self.ar.state(io);
        self.d1r.state(io);
        self.dl.state(io);
        self.d2r.state(io);
        self.rc.state(io);
        self.rr.state(io);
        self.active.state(io);
        self.pos.state(io);
        self.frac.state(io);
        self.env_state.state(io);
        self.env_vol.state(io);
        self.lfo_phase.state(io);
    }
}

/// Yamaha YMF278B (OPL4) combining OPL3 FM (`forge-opl`) and 24-channel wavetable PCM.
#[derive(Clone)]
struct Ymf278b {
    opl: Opl,
    new2: bool,
    wt_addr: u8,
    wave_tbl_hdr: u8,
    mem_mode: u8,
    mem_addr: u32,
    fm_mix_l: u8,
    fm_mix_r: u8,
    pcm_mix_l: u8,
    pcm_mix_r: u8,
    eg_clock: u32,
    channels: [Ymf278bChannel; 24],
    att_table: Box<[i32; 1024]>,
}

impl Ymf278b {
    fn new() -> Self {
        Self {
            opl: Opl::ymf262(),
            new2: false,
            wt_addr: 0,
            wave_tbl_hdr: 0,
            mem_mode: 0,
            mem_addr: 0,
            fm_mix_l: 0,
            fm_mix_r: 0,
            pcm_mix_l: 0,
            pcm_mix_r: 0,
            eg_clock: 0,
            channels: std::array::from_fn(|_| Ymf278bChannel::new()),
            att_table: Box::new(build_att_table()),
        }
    }

    fn reset(&mut self) {
        self.opl.reset();
        self.new2 = false;
        self.wt_addr = 0;
        self.wave_tbl_hdr = 0;
        self.mem_mode = 0;
        self.mem_addr = 0;
        self.fm_mix_l = 0;
        self.fm_mix_r = 0;
        self.pcm_mix_l = 0;
        self.pcm_mix_r = 0;
        self.eg_clock = 0;
        for ch in &mut self.channels {
            *ch = Ymf278bChannel::new();
        }
    }

    #[inline]
    fn irq(&self) -> bool {
        self.opl.irq()
    }

    fn read_port(&mut self, port: u8, rom: &[u8]) -> u8 {
        match port {
            0 => self.opl.read_status(),
            5 => self.read_wt_reg(self.wt_addr, rom),
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, val: u8, rom: &[u8]) {
        match port {
            0..=3 => {
                if port == 3 && self.opl.addr1 == 0x05 {
                    self.new2 = (val & 0x02) != 0;
                }
                self.opl.write_port(port, val);
            }
            4 => self.wt_addr = val,
            5 if self.new2 => {
                self.write_wt_reg(self.wt_addr, val, rom);
            }
            _ => {}
        }
    }

    fn read_wt_reg(&mut self, reg: u8, rom: &[u8]) -> u8 {
        match reg {
            0x02 => 0x20 | ((self.wave_tbl_hdr & 7) << 2) | (self.mem_mode & 3),
            0x06 => {
                let addr = (self.mem_addr as usize) & 0x3F_FFFF;
                self.mem_addr = (self.mem_addr + 1) & 0x3F_FFFF;
                rom.get(addr).copied().unwrap_or(0xFF)
            }
            0xF8 => (self.fm_mix_l & 7) | ((self.fm_mix_r & 7) << 3),
            0xF9 => (self.pcm_mix_l & 7) | ((self.pcm_mix_r & 7) << 3),
            _ => 0xFF,
        }
    }

    fn write_wt_reg(&mut self, reg: u8, val: u8, rom: &[u8]) {
        match reg {
            0x02 => {
                self.wave_tbl_hdr = (val >> 2) & 0x07;
                self.mem_mode = val & 0x03;
            }
            0x03 => self.mem_addr = (self.mem_addr & 0x00_FFFF) | (u32::from(val & 0x3F) << 16),
            0x04 => self.mem_addr = (self.mem_addr & 0x3F_00FF) | (u32::from(val) << 8),
            0x05 => self.mem_addr = (self.mem_addr & 0x3F_FF00) | u32::from(val),
            0x06 => {
                // External ROM is read-only on aliencha, advance address counter.
                self.mem_addr = (self.mem_addr + 1) & 0x3F_FFFF;
            }
            0x08..=0x1F => {
                let ch = &mut self.channels[usize::from(reg - 0x08)];
                ch.wave_num = (ch.wave_num & 0x100) | u16::from(val);
                ch.load_header(rom, self.wave_tbl_hdr);
            }
            0x20..=0x37 => {
                let ch = &mut self.channels[usize::from(reg - 0x20)];
                ch.fnum = (ch.fnum & 0x380) | u16::from((val >> 1) & 0x7F);
                let new_hi = u16::from(val & 1) << 8;
                if (ch.wave_num & 0x100) != new_hi {
                    ch.wave_num = (ch.wave_num & 0x0FF) | new_hi;
                    ch.header_dirty = true;
                }
            }
            0x38..=0x4F => {
                let ch = &mut self.channels[usize::from(reg - 0x38)];
                let raw_oct = (val >> 4) & 0x0F;
                ch.oct = if raw_oct >= 8 { raw_oct as i8 - 16 } else { raw_oct as i8 };
                ch.pseudo_reverb = (val & 0x08) != 0;
                ch.fnum = (ch.fnum & 0x07F) | (u16::from(val & 0x07) << 7);
            }
            0x50..=0x67 => {
                let ch = &mut self.channels[usize::from(reg - 0x50)];
                ch.tl = (val >> 1) & 0x7F;
                if (val & 0x01) != 0 {
                    ch.cur_tl = u16::from(ch.tl) << 4;
                }
            }
            0x68..=0x7F => {
                let ch = &mut self.channels[usize::from(reg - 0x68)];
                let new_key_on = (val & 0x80) != 0;
                ch.damp = (val & 0x40) != 0;
                if (val & 0x20) != 0 {
                    ch.lfo_phase = 0;
                }
                ch.pan = val & 0x0F;
                if new_key_on && !ch.key_on {
                    if ch.header_dirty {
                        ch.load_header(rom, self.wave_tbl_hdr);
                    }
                    ch.active = true;
                    ch.pos = 0;
                    ch.frac = 0;
                    if ch.ar >= 15 {
                        ch.env_vol = 0;
                        ch.env_state = WT_ENV_DECAY1;
                    } else {
                        ch.env_vol = 1023;
                        ch.env_state = WT_ENV_ATTACK;
                    }
                } else if !new_key_on && ch.key_on && ch.env_state != WT_ENV_OFF {
                    ch.env_state = WT_ENV_RELEASE;
                }
                ch.key_on = new_key_on;
            }
            0x80..=0x97 => {
                let ch = &mut self.channels[usize::from(reg - 0x80)];
                ch.lfo_freq = (val >> 3) & 0x07;
                ch.vib = val & 0x07;
            }
            0x98..=0xAF => {
                let ch = &mut self.channels[usize::from(reg - 0x98)];
                ch.ar = (val >> 4) & 0x0F;
                ch.d1r = val & 0x0F;
            }
            0xB0..=0xC7 => {
                let ch = &mut self.channels[usize::from(reg - 0xB0)];
                ch.dl = (val >> 4) & 0x0F;
                ch.d2r = val & 0x0F;
            }
            0xC8..=0xDF => {
                let ch = &mut self.channels[usize::from(reg - 0xC8)];
                ch.rc = (val >> 4) & 0x0F;
                ch.rr = val & 0x0F;
            }
            0xE0..=0xF7 => {
                let ch = &mut self.channels[usize::from(reg - 0xE0)];
                ch.am = val & 0x07;
            }
            0xF8 => {
                self.fm_mix_l = val & 0x07;
                self.fm_mix_r = (val >> 3) & 0x07;
            }
            0xF9 => {
                self.pcm_mix_l = val & 0x07;
                self.pcm_mix_r = (val >> 3) & 0x07;
            }
            _ => {}
        }
    }

    fn step_sample(&mut self, rom: &[u8]) -> (i16, i16) {
        let (fm_l, fm_r) = self.opl.step_sample_stereo();
        self.eg_clock = self.eg_clock.wrapping_add(1);

        let mut pcm_l = 0i32;
        let mut pcm_r = 0i32;
        if self.new2 {
            let eg_clock = self.eg_clock;
            let att = &*self.att_table;
            for ch in &mut self.channels {
                let (cl, cr) = ch.step_sample(rom, eg_clock, att);
                pcm_l += cl;
                pcm_r += cr;
            }
        }

        let fm_gl = OPL4_MIX_LEVEL[usize::from(self.fm_mix_l & 7)];
        let fm_gr = OPL4_MIX_LEVEL[usize::from(self.fm_mix_r & 7)];
        let pcm_gl = OPL4_MIX_LEVEL[usize::from(self.pcm_mix_l & 7)];
        let pcm_gr = OPL4_MIX_LEVEL[usize::from(self.pcm_mix_r & 7)];

        let mix_l = ((i32::from(fm_l) * fm_gl) >> 8) + ((pcm_l * pcm_gl) >> 8);
        let mix_r = ((i32::from(fm_r) * fm_gr) >> 8) + ((pcm_r * pcm_gr) >> 8);
        (mix_l.clamp(-32768, 32767) as i16, mix_r.clamp(-32768, 32767) as i16)
    }

    fn step_timers_only(&mut self, samples: u32) {
        self.opl.step_timers_only(samples);
    }
}

impl Stateful for Ymf278b {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"OPL4", 1, |io, _| {
            self.opl.state(io);
            self.new2.state(io);
            self.wt_addr.state(io);
            self.wave_tbl_hdr.state(io);
            self.mem_mode.state(io);
            self.mem_addr.state(io);
            self.fm_mix_l.state(io);
            self.fm_mix_r.state(io);
            self.pcm_mix_l.state(io);
            self.pcm_mix_r.state(io);
            self.eg_clock.state(io);
            for ch in &mut self.channels {
                ch.state(io);
            }
        });
    }
}

// ---------------------------------------------------------------------------
// 6bpp Graphics Decoders (`lordgun_8x8x6_layout`, `16x16x6`, `32x32x6`)
// ---------------------------------------------------------------------------

/// Decodes `lordgun_8x8x6_layout` (3-way split 6bpp, 2 bytes per row per third) into chunky 8x8 tiles.
fn decode_tiles_8x8x6(rom: &[u8]) -> Vec<u8> {
    let third = rom.len() / 3;
    let tiles = third / 16;
    if tiles == 0 {
        return Vec::new();
    }
    let rom0 = &rom[0..third];
    let rom1 = &rom[third..third * 2];
    let rom2 = &rom[third * 2..third * 3];
    let mut out = vec![0u8; tiles * 64];
    for t in 0..tiles {
        let src = t * 16;
        let dst = t * 64;
        for y in 0..8 {
            let row = src + y * 2;
            let p0 = rom0[row];
            let p1 = rom0[row + 1];
            let p2 = rom1[row];
            let p3 = rom1[row + 1];
            let p4 = rom2[row];
            let p5 = rom2[row + 1];
            let dst_row = dst + y * 8;
            for x in 0..8 {
                let shift = 7 - x;
                let pen = ((p0 >> shift) & 1)
                    | (((p1 >> shift) & 1) << 1)
                    | (((p2 >> shift) & 1) << 2)
                    | (((p3 >> shift) & 1) << 3)
                    | (((p4 >> shift) & 1) << 4)
                    | (((p5 >> shift) & 1) << 5);
                out[dst_row + x] = pen;
            }
        }
    }
    out
}

/// Decodes `lordgun_16x16x6_layout` (two 8x16 strips per third, 64 bytes per tile per third).
fn decode_tiles_16x16x6(rom: &[u8]) -> Vec<u8> {
    let third = rom.len() / 3;
    let tiles = third / 64;
    if tiles == 0 {
        return Vec::new();
    }
    let rom0 = &rom[0..third];
    let rom1 = &rom[third..third * 2];
    let rom2 = &rom[third * 2..third * 3];
    let mut out = vec![0u8; tiles * 256];
    for t in 0..tiles {
        let src = t * 64;
        let dst = t * 256;
        for strip in 0..2 {
            let strip_src = src + strip * 32;
            let x_base = strip * 8;
            for y in 0..16 {
                let row = strip_src + y * 2;
                let p0 = rom0[row];
                let p1 = rom0[row + 1];
                let p2 = rom1[row];
                let p3 = rom1[row + 1];
                let p4 = rom2[row];
                let p5 = rom2[row + 1];
                let dst_row = dst + y * 16 + x_base;
                for x in 0..8 {
                    let shift = 7 - x;
                    let pen = ((p0 >> shift) & 1)
                        | (((p1 >> shift) & 1) << 1)
                        | (((p2 >> shift) & 1) << 2)
                        | (((p3 >> shift) & 1) << 3)
                        | (((p4 >> shift) & 1) << 4)
                        | (((p5 >> shift) & 1) << 5);
                    out[dst_row + x] = pen;
                }
            }
        }
    }
    out
}

/// Decodes `lordgun_32x32x6_layout` (four 8x32 strips per third, 256 bytes per tile per third).
fn decode_tiles_32x32x6(rom: &[u8]) -> Vec<u8> {
    let third = rom.len() / 3;
    let tiles = third / 256;
    if tiles == 0 {
        return Vec::new();
    }
    let rom0 = &rom[0..third];
    let rom1 = &rom[third..third * 2];
    let rom2 = &rom[third * 2..third * 3];
    let mut out = vec![0u8; tiles * 1024];
    for t in 0..tiles {
        let src = t * 256;
        let dst = t * 1024;
        for strip in 0..4 {
            let strip_src = src + strip * 64;
            let x_base = strip * 8;
            for y in 0..32 {
                let row = strip_src + y * 2;
                let p0 = rom0[row];
                let p1 = rom0[row + 1];
                let p2 = rom1[row];
                let p3 = rom1[row + 1];
                let p4 = rom2[row];
                let p5 = rom2[row + 1];
                let dst_row = dst + y * 32 + x_base;
                for x in 0..8 {
                    let shift = 7 - x;
                    let pen = ((p0 >> shift) & 1)
                        | (((p1 >> shift) & 1) << 1)
                        | (((p2 >> shift) & 1) << 2)
                        | (((p3 >> shift) & 1) << 3)
                        | (((p4 >> shift) & 1) << 4)
                        | (((p5 >> shift) & 1) << 5);
                    out[dst_row + x] = pen;
                }
            }
        }
    }
    out
}

/// Tile transparency classification precomputed once from immutable ROM data.
const TILE_ALL_TRANS: u8 = 0;
const TILE_MIXED: u8 = 1;
const TILE_ALL_OPAQUE: u8 = 2;

/// Priority-RAM low 3-bit value to composited layer index (`0..=4`).
const PRI2LAYER: [u8; 8] = [0, 0, 0, 4, 3, 0, 1, 2];

/// Classifies each decoded chunky tile as all-transparent (`0x3F`), all-opaque, or mixed.
fn classify_tiles(tiles: &[u8], tile_pixels: usize) -> Vec<u8> {
    let num_tiles = tiles.len() / tile_pixels;
    let mut flags = Vec::with_capacity(num_tiles);
    for chunk in tiles.chunks_exact(tile_pixels) {
        let mut has_opaque = false;
        let mut has_trans = false;
        for &pen in chunk {
            if pen == 0x3F {
                has_trans = true;
            } else {
                has_opaque = true;
            }
            if has_opaque && has_trans {
                break;
            }
        }
        let flag = if !has_opaque {
            TILE_ALL_TRANS
        } else if !has_trans {
            TILE_ALL_OPAQUE
        } else {
            TILE_MIXED
        };
        flags.push(flag);
    }
    flags
}

/// Converts a 16-bit `xBGR_444` palette entry (`0x0BGR`) to RGBA8888.
#[inline]
const fn xbgr444_to_rgba(word: u16) -> [u8; 4] {
    let r4 = (word & 0x0F) as u8;
    let g4 = ((word >> 4) & 0x0F) as u8;
    let b4 = ((word >> 8) & 0x0F) as u8;
    [(r4 << 4) | r4, (g4 << 4) | g4, (b4 << 4) | b4, 0xFF]
}

/// Returns the active 256 KiB OKIM6295 ROM bank slice (banked on Lord of Gun, direct on Alien Challenge).
#[inline]
fn oki1_bank_slice(kind: BoardKind, rom: &[u8], bank: u8) -> &[u8] {
    if kind == BoardKind::LordGun {
        let start = usize::from(bank & 1) * 0x40000;
        if start < rom.len() {
            let end = (start + 0x40000).min(rom.len());
            return &rom[start..end];
        }
    }
    rom
}

// ---------------------------------------------------------------------------
// Internal Board State
// ---------------------------------------------------------------------------

struct LordgunState {
    rom_set: &'static RomSetDesc,
    kind: BoardKind,
    config: DriverConfig,

    // Immutable ROM / decoded graphics data.
    main_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    oki1_rom: Vec<u8>,
    oki2_rom: Vec<u8>,
    ymf_rom: Vec<u8>,
    tiles0_8x8: Vec<u8>,
    tiles0_8x8_flags: Vec<u8>,
    tiles1_16x16: Vec<u8>,
    tiles1_16x16_flags: Vec<u8>,
    tiles1_32x32: Vec<u8>,
    tiles1_32x32_flags: Vec<u8>,
    sprites_16x16: Vec<u8>,
    sprites_16x16_flags: Vec<u8>,

    // Main 68000 RAM & video RAM.
    work_ram: Vec<u8>,      // 0x200000..=0x20FFFF (64 KiB)
    priority_ram: Vec<u16>, // 0x210000..=0x21FFFF (32K words)
    pri_lut: Vec<u8>,       // Cached PRI2LAYER[priority_ram[i] & 7] (32 KiB)
    vram0: Vec<u16>,        // 0x300000..=0x30FFFF (32K words, 256x64 8x8 tiles)
    vram1: Vec<u16>,        // 0x310000..=0x313FFF (8K words, 128x32 16x16 tiles)
    vram2: Vec<u16>,        // 0x314000..=0x314FFF (2K words, 64x16 32x32 tiles)
    extra_ram: Vec<u8>,     // 0x315000..=0x317FFF (12 KiB)
    vram3: Vec<u16>,        // 0x318000..=0x319FFF (4K words, 64x32 8x8 tiles)
    scrollram: Vec<u16>,    // 0x31C000..=0x31C7FF (1K words)
    spriteram: Vec<u16>,    // 0x400000..=0x4007FF (1K words = 256 sprites)
    palette_ram: Vec<u16>,  // 0x500000..=0x500FFF (2048 words)
    palette_rgba: Vec<[u8; 4]>,
    scroll_x: [u16; 4],
    scroll_y: [u16; 4],
    priority_reg: u16,
    whitescreen: bool,

    // Protection, PPI8255, EEPROM, and Light Guns.
    protection_data: u16,
    ppi0: Ppi8255,
    ppi1: Ppi8255,
    eeprom: Eeprom93c46,
    coin_counters: u8,
    dip_sel: u8,
    old_eeprom_latch: u8,
    gun_norm_x: [f32; 2],
    gun_norm_y: [f32; 2],
    guns: [GunLatch; 2],

    // Interrupts and Sound subsystem.
    irq4_pending: bool,
    z80_ram: Vec<u8>, // 0xF000..=0xFFFF (4 KiB)
    soundlatch: [u8; 2],
    z80_nmi_pending: bool,
    ym3812: Opl,
    ymf278b: Ymf278b,
    oki1: Oki6295,
    oki2: Oki6295,
    oki1_bank: u8,
    last_z80_audio_cycle: u64,
    opl_acc: u64,
    oki_acc: u64,
    ym3812_buf: Vec<i16>,
    ymf_stereo_buf: Vec<i16>,
    oki1_buf: Vec<i16>,
    oki2_buf: Vec<i16>,
    render_audio: bool,

    // Active frame snapshot & counter.
    input: FrameInput,
    frame_count: u64,
}

impl LordgunState {
    fn new(rom_set: &LoadedRomSet, config: DriverConfig) -> Result<Self, String> {
        let kind = BoardKind::from_shortname(rom_set.desc.shortname);
        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        if kind == BoardKind::LordGun {
            decrypt_lordgun_rom(&mut main_rom);
        }
        let sound_rom = rom_set.require_region("soundcpu")?.to_vec();
        let tiles0_raw = rom_set.require_region("tiles0")?;
        let tiles1_raw = rom_set.require_region("tiles1")?;
        let sprites_raw = rom_set.require_region("sprites")?;
        let oki1_rom = rom_set.require_region("oki1")?.to_vec();
        let oki2_rom = match kind {
            BoardKind::AlienChallenge => rom_set.require_region("oki2")?.to_vec(),
            BoardKind::LordGun => Vec::new(),
        };
        let ymf_rom = match kind {
            BoardKind::AlienChallenge => rom_set.require_region("ymf")?.to_vec(),
            BoardKind::LordGun => Vec::new(),
        };

        let mut eeprom = Eeprom93c46::new(true);
        if let Some(default_ee) = rom_set.region("eeprom") {
            eeprom.load(default_ee);
        }

        let tiles0_8x8 = decode_tiles_8x8x6(tiles0_raw);
        let tiles0_8x8_flags = classify_tiles(&tiles0_8x8, 64);
        let tiles1_16x16 = decode_tiles_16x16x6(tiles1_raw);
        let tiles1_16x16_flags = classify_tiles(&tiles1_16x16, 256);
        let tiles1_32x32 = decode_tiles_32x32x6(tiles1_raw);
        let tiles1_32x32_flags = classify_tiles(&tiles1_32x32, 1024);
        let sprites_16x16 = decode_tiles_16x16x6(sprites_raw);
        let sprites_16x16_flags = classify_tiles(&sprites_16x16, 256);

        Ok(Self {
            rom_set: rom_set.desc,
            kind,
            config,
            main_rom,
            sound_rom,
            oki1_rom,
            oki2_rom,
            ymf_rom,
            tiles0_8x8,
            tiles0_8x8_flags,
            tiles1_16x16,
            tiles1_16x16_flags,
            tiles1_32x32,
            tiles1_32x32_flags,
            sprites_16x16,
            sprites_16x16_flags,
            work_ram: vec![0; 0x10000],
            priority_ram: vec![0; 0x8000],
            pri_lut: vec![0; 0x8000],
            vram0: vec![0; 0x8000],
            vram1: vec![0; 0x2000],
            vram2: vec![0; 0x0800],
            extra_ram: vec![0; 0x3000],
            vram3: vec![0; 0x1000],
            scrollram: vec![0; 0x0400],
            spriteram: vec![0; 0x0400],
            palette_ram: vec![0; 0x0800],
            palette_rgba: vec![[0, 0, 0, 0xFF]; 0x0800],
            scroll_x: [0; 4],
            scroll_y: [0; 4],
            priority_reg: 0,
            whitescreen: false,
            protection_data: 0,
            ppi0: Ppi8255::new(),
            ppi1: Ppi8255::new(),
            eeprom,
            coin_counters: 0,
            dip_sel: 0,
            old_eeprom_latch: 0,
            gun_norm_x: [0.5; 2],
            gun_norm_y: [0.5; 2],
            guns: [GunLatch::default(); 2],
            irq4_pending: false,
            z80_ram: vec![0; 0x1000],
            soundlatch: [0; 2],
            z80_nmi_pending: false,
            ym3812: Opl::ym3812(),
            ymf278b: Ymf278b::new(),
            oki1: Oki6295::new(true),
            oki2: Oki6295::new(true),
            oki1_bank: 0,
            last_z80_audio_cycle: 0,
            opl_acc: 0,
            oki_acc: 0,
            ym3812_buf: Vec::with_capacity(1024),
            ymf_stereo_buf: Vec::with_capacity(2048),
            oki1_buf: Vec::with_capacity(256),
            oki2_buf: Vec::with_capacity(256),
            render_audio: false,
            input: FrameInput::default(),
            frame_count: 0,
        })
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.priority_ram.fill(0);
        self.pri_lut.fill(0);
        self.vram0.fill(0);
        self.vram1.fill(0);
        self.vram2.fill(0);
        self.extra_ram.fill(0);
        self.vram3.fill(0);
        self.scrollram.fill(0);
        self.spriteram.fill(0);
        self.palette_ram.fill(0);
        self.rebuild_palette();
        self.scroll_x = [0; 4];
        self.scroll_y = [0; 4];
        self.priority_reg = 0;
        self.whitescreen = false;
        self.protection_data = 0;
        self.ppi0.reset();
        self.ppi1.reset();
        self.eeprom.reset_bus();
        self.coin_counters = 0;
        self.dip_sel = 0;
        self.old_eeprom_latch = 0;
        self.gun_norm_x = [0.5; 2];
        self.gun_norm_y = [0.5; 2];
        self.guns = [GunLatch::default(); 2];
        self.irq4_pending = false;
        self.z80_ram.fill(0);
        self.soundlatch = [0; 2];
        self.z80_nmi_pending = false;
        self.ym3812.reset();
        self.ymf278b.reset();
        self.oki1.reset();
        self.oki2.reset();
        self.oki1_bank = 0;
        self.last_z80_audio_cycle = 0;
        self.opl_acc = 0;
        self.oki_acc = 0;
        self.ym3812_buf.clear();
        self.ymf_stereo_buf.clear();
        self.oki1_buf.clear();
        self.oki2_buf.clear();
        self.frame_count = 0;
    }

    fn rebuild_palette(&mut self) {
        for (i, &w) in self.palette_ram.iter().enumerate() {
            self.palette_rgba[i] = xbgr444_to_rgba(w);
        }
    }

    fn rebuild_pri_lut(&mut self) {
        for (dst, &w) in self.pri_lut.iter_mut().zip(self.priority_ram.iter()) {
            *dst = PRI2LAYER[usize::from(w & 7)];
        }
    }

    fn write_palette_word(&mut self, index: usize, word: u16) {
        if let Some(slot) = self.palette_ram.get_mut(index) {
            *slot = word;
            self.palette_rgba[index] = xbgr444_to_rgba(word);
        }
    }

    /// Updates P1 and P2 normalized gun cursors from mouse/pointer, dual analog sticks, and D-pad.
    fn update_gun_cursors(&mut self) {
        if self.kind != BoardKind::LordGun {
            return;
        }
        let sens = f32::from(self.config.analog_sensitivity_pct.clamp(25, 300)) / 100.0;
        let stick_speed = 0.025 * sens;
        let dpad_speed = 0.020 * sens;

        for p in 0..2 {
            if p == 0 && self.input.pointer.on_screen {
                self.gun_norm_x[0] = self.input.pointer.x.clamp(0.0, 1.0);
                self.gun_norm_y[0] = self.input.pointer.y.clamp(0.0, 1.0);
            } else {
                let ax = self.input.axes[p];
                let lx = i32::from(ax[0]);
                let ly = i32::from(ax[1]);
                let rx = i32::from(ax[2]);
                let ry = i32::from(ax[3]);
                let l_mag = lx.abs().max(ly.abs());
                let r_mag = rx.abs().max(ry.abs());
                let (sx, sy, mag) = if r_mag > l_mag { (rx, ry, r_mag) } else { (lx, ly, l_mag) };

                if mag > 4096 {
                    // Smooth cursor integration: +X = right, +Y = up (mapped toward screen top 0.0).
                    let dx = (sx as f32 / 32767.0) * stick_speed;
                    let dy = -(sy as f32 / 32767.0) * stick_speed;
                    self.gun_norm_x[p] = (self.gun_norm_x[p] + dx).clamp(0.0, 1.0);
                    self.gun_norm_y[p] = (self.gun_norm_y[p] + dy).clamp(0.0, 1.0);
                } else {
                    let pad = self.input.pads[p];
                    if pad.has(ArcadePad::LEFT) {
                        self.gun_norm_x[p] = (self.gun_norm_x[p] - dpad_speed).clamp(0.0, 1.0);
                    }
                    if pad.has(ArcadePad::RIGHT) {
                        self.gun_norm_x[p] = (self.gun_norm_x[p] + dpad_speed).clamp(0.0, 1.0);
                    }
                    if pad.has(ArcadePad::UP) {
                        self.gun_norm_y[p] = (self.gun_norm_y[p] - dpad_speed).clamp(0.0, 1.0);
                    }
                    if pad.has(ArcadePad::DOWN) {
                        self.gun_norm_y[p] = (self.gun_norm_y[p] + dpad_speed).clamp(0.0, 1.0);
                    }
                }
            }
        }
    }

    fn gun_reload_held(&self, p: usize) -> bool {
        let pad = self.input.pads[p];
        let l2 = self.input.triggers[p][0] > 32;
        pad.has(ArcadePad::BTN2) || l2 || (p == 0 && self.input.pointer.right)
    }

    fn gun_trigger_held(&self, p: usize) -> bool {
        let pad = self.input.pads[p];
        let r2 = self.input.triggers[p][1] > 32;
        pad.has(ArcadePad::BTN1)
            || r2
            || (p == 0 && self.input.pointer.left)
            || self.gun_reload_held(p)
    }

    fn latch_gun(&mut self, i: usize) {
        let offscreen = self.gun_reload_held(i)
            || (i == 0 && self.input.pointer.left && !self.input.pointer.on_screen);
        let (raw_x, raw_y) = aim_norm_to_gun_hw(self.gun_norm_x[i], self.gun_norm_y[i]);
        self.guns[i].update_gun(raw_x, raw_y, offscreen);
    }

    // -----------------------------------------------------------------------
    // Protection Devices (`lordgun.cpp`)
    // -----------------------------------------------------------------------

    fn lordgun_protection_w(&mut self, offset: u32) {
        match offset & 0x60 {
            0x00 => {
                self.protection_data = self.protection_data.wrapping_add(1) & 0x1F;
            }
            0x60 => {
                self.protection_data = 0;
            }
            _ => {}
        }
    }

    fn lordgun_protection_r(&mut self, offset: u32) -> u16 {
        match offset & 0x60 {
            0x20 => {
                let x = self.protection_data as u8;
                let mut next = 0u16;
                next |= u16::from((x | (x >> 1)) & 1) << 4;
                next |= u16::from(((!x) >> 2) & 1) << 3;
                next |= u16::from((((!x) >> 4) | x) & 1) << 2;
                next |= u16::from((x >> 3) & 1) << 1;
                next |= u16::from(((!x) | (x >> 2)) & 1);
                self.protection_data = next;
                0
            }
            0x40 => {
                let d = self.protection_data;
                if (d & 0x11) == 0x01 || (d & 0x06) == 0x02 || (d & 0x09) == 0x08 {
                    0x10
                } else {
                    0
                }
            }
            _ => 0,
        }
    }

    fn aliencha_protection_w(&mut self, offset: u32) {
        if (offset & 0x60) == 0x60 {
            self.protection_data = 0;
        }
    }

    fn aliencha_protection_r(&mut self, offset: u32) -> u16 {
        match offset & 0x60 {
            0x00 => {
                self.protection_data = self.protection_data.wrapping_sub(1) & 0x1F;
                0
            }
            0x20 => {
                let x = self.protection_data as u8;
                let mut next = 0u16;
                next |= u16::from(((x >> 3) ^ (x >> 2)) & 1) << 4;
                next |= u16::from(((x >> 2) ^ (x >> 1)) & 1) << 3;
                next |= u16::from(((x >> 1) ^ x) & 1) << 2;
                next |= u16::from(((x >> 4) ^ x) & 1) << 1;
                next |= u16::from(((x >> 4) ^ (x >> 3)) & 1);
                self.protection_data = next;
                0
            }
            0x40 => {
                let d = self.protection_data;
                if (d & 0x11) == 0x00 || (d & 0x06) != 0x06 || (d & 0x18) == 0x00 {
                    0x20
                } else {
                    0
                }
            }
            _ => 0,
        }
    }

    // -----------------------------------------------------------------------
    // Input Ports, Multiplexed DIPs, and EEPROM Callbacks
    // -----------------------------------------------------------------------

    fn lordgun_dip_port(&self) -> u8 {
        // Low 4 bits: SW1:1..4 (default 0x0F = Stage Select Off, IGS Guns, Exciting, 2 Coin Slots).
        let sw_low = if self.input.dip_a != 0 {
            self.input.dip_a & 0x0F
        } else if self.config.dip_a != 0 {
            self.config.dip_a & 0x0F
        } else {
            0x0F
        };
        let mut v = 0x70 | sw_low;
        if self.gun_trigger_held(0) {
            v &= !0x10;
        }
        if self.gun_trigger_held(1) {
            v &= !0x20;
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            v &= !0x40;
        }
        if self.eeprom.output() {
            v |= 0x80;
        }
        v
    }

    fn lordgun_service_port(&self) -> u8 {
        let mut v = 0xFFu8;
        if self.input.pads[0].has(ArcadePad::SERVICE) || self.input.pads[1].has(ArcadePad::SERVICE)
        {
            v &= !0x10;
        }
        v
    }

    fn lordgun_start_port(&self, p: usize) -> u8 {
        let mut v = 0xFFu8;
        if self.input.pads[p].has(ArcadePad::START) {
            v &= !0x01;
        }
        v
    }

    fn lordgun_coin_port(&self) -> u8 {
        let mut v = 0xFFu8;
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x02;
        }
        v
    }

    fn aliencha_dip1(&self) -> u8 {
        if self.input.dip_a != 0 {
            self.input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            0xFF
        }
    }

    fn aliencha_dip2(&self) -> u8 {
        let mut d = if self.input.dip_b != 0 {
            self.input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            0xFE // Normal difficulty (0x02), Service off, Normal round time, Demo sounds on, Free Play off
        };
        if self.config.difficulty != Difficulty::Default {
            let bits = match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x03,
                Difficulty::Normal => 0x02,
                Difficulty::Hard => 0x01,
                Difficulty::Hardest => 0x00,
                Difficulty::Default => d & 0x03,
            };
            d = (d & !0x03) | bits;
        }
        if self.config.free_play {
            d &= !0x20;
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            d &= !0x04;
        }
        d
    }

    fn aliencha_dip3(&self) -> u8 {
        0xFF // 6 buttons, 5 vs rounds
    }

    fn aliencha_dip_r(&self) -> u8 {
        let mut result = 0xFFu8;
        if (self.dip_sel & 0x40) == 0 {
            result &= self.aliencha_dip1();
        }
        if (self.dip_sel & 0x20) == 0 {
            result &= self.aliencha_dip3();
        }
        if (self.dip_sel & 0x10) == 0 {
            result &= self.aliencha_dip2();
        }
        result
    }

    fn aliencha_service_port(&self) -> u8 {
        let mut v = 0xFEu8;
        if self.eeprom.output() {
            v |= 0x01;
        }
        if self.input.pads[0].has(ArcadePad::SERVICE) || self.input.pads[1].has(ArcadePad::SERVICE)
        {
            v &= !0x02;
        }
        v
    }

    fn aliencha_player_port(&self, p: usize) -> u8 {
        let pad = self.input.pads[p];
        let ax = self.input.axes[p];
        let mut v = 0xFFu8;
        if pad.has(ArcadePad::START) {
            v &= !0x01;
        }
        if pad.has(ArcadePad::UP) || ax[1] > 8192 {
            v &= !0x02;
        }
        if pad.has(ArcadePad::DOWN) || ax[1] < -8192 {
            v &= !0x04;
        }
        if pad.has(ArcadePad::LEFT) || ax[0] < -8192 {
            v &= !0x08;
        }
        if pad.has(ArcadePad::RIGHT) || ax[0] > 8192 {
            v &= !0x10;
        }
        if pad.has(ArcadePad::BTN1) {
            v &= !0x20;
        }
        if pad.has(ArcadePad::BTN2) {
            v &= !0x40;
        }
        if pad.has(ArcadePad::BTN3) {
            v &= !0x80;
        }
        v
    }

    fn aliencha_coin_port(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if p1.has(ArcadePad::BTN4) {
            v &= !0x04;
        }
        if p1.has(ArcadePad::BTN5) || self.input.triggers[0][0] > 64 {
            v &= !0x08;
        }
        if p1.has(ArcadePad::BTN6) || self.input.triggers[0][1] > 64 {
            v &= !0x10;
        }
        if p2.has(ArcadePad::BTN4) {
            v &= !0x20;
        }
        if p2.has(ArcadePad::BTN5) || self.input.triggers[1][0] > 64 {
            v &= !0x40;
        }
        if p2.has(ArcadePad::BTN6) || self.input.triggers[1][1] > 64 {
            v &= !0x80;
        }
        v
    }

    fn lordgun_eeprom_w(&mut self, data: u8) {
        self.coin_counters = (self.coin_counters & !0x01) | (data & 0x01);
        for i in 0..2 {
            let bit = 0x04 << i;
            if (data & bit) != 0 && (self.old_eeprom_latch & bit) == 0 {
                self.latch_gun(i);
            }
        }
        let cs = (data & 0x10) != 0;
        let clk = (data & 0x20) != 0;
        let di = (data & 0x40) != 0;
        self.eeprom.wire(cs, clk, di);
        self.whitescreen = (data & 0x80) != 0;
        self.old_eeprom_latch = data;
    }

    fn aliencha_eeprom_w(&mut self, data: u8) {
        self.whitescreen = (data & 0x02) == 0;
        self.coin_counters = (data >> 3) & 0x03;
        let cs = (data & 0x20) != 0;
        let clk = (data & 0x40) != 0;
        let di = (data & 0x80) != 0;
        self.eeprom.wire(cs, clk, di);
    }

    fn read_ppi0(&self, reg: usize) -> u8 {
        match self.kind {
            BoardKind::LordGun => self.ppi0.read(
                reg,
                || self.lordgun_dip_port(),
                || 0xFF,
                || self.lordgun_service_port(),
            ),
            BoardKind::AlienChallenge => self.ppi0.read(
                reg,
                || self.aliencha_dip_r(),
                || 0xFF,
                || self.aliencha_service_port(),
            ),
        }
    }

    fn write_ppi0(&mut self, reg: usize, data: u8) {
        let mut ppi = self.ppi0;
        let mut pb_written: Option<u8> = None;
        let mut pc_written: Option<u8> = None;
        ppi.write(reg, data, |_| {}, |v| pb_written = Some(v), |v| pc_written = Some(v));
        self.ppi0 = ppi;
        if let Some(v) = pb_written {
            match self.kind {
                BoardKind::LordGun => self.lordgun_eeprom_w(v),
                BoardKind::AlienChallenge => self.aliencha_eeprom_w(v),
            }
        }
        if let Some(v) = pc_written
            && self.kind == BoardKind::AlienChallenge
        {
            self.dip_sel = v;
        }
    }

    fn read_ppi1(&self, reg: usize) -> u8 {
        match self.kind {
            BoardKind::LordGun => self.ppi1.read(
                reg,
                || self.lordgun_start_port(0),
                || self.lordgun_start_port(1),
                || self.lordgun_coin_port(),
            ),
            BoardKind::AlienChallenge => self.ppi1.read(
                reg,
                || self.aliencha_player_port(0),
                || self.aliencha_player_port(1),
                || self.aliencha_coin_port(),
            ),
        }
    }

    fn write_ppi1(&mut self, reg: usize, data: u8) {
        self.ppi1.write(reg, data, |_| {}, |_| {}, |_| {});
    }

    // -----------------------------------------------------------------------
    // Main 68000 Memory Bus
    // -----------------------------------------------------------------------

    fn read_m68k_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x00_0000..=0x0F_FFFE => {
                let idx = a as usize;
                let hi = self.main_rom.get(idx).copied().unwrap_or(0);
                let lo = self.main_rom.get(idx + 1).copied().unwrap_or(0);
                u16::from_be_bytes([hi, lo])
            }
            0x10_0000..=0x1F_FFFE if self.kind == BoardKind::AlienChallenge => {
                let idx = a as usize;
                let hi = self.main_rom.get(idx).copied().unwrap_or(0);
                let lo = self.main_rom.get(idx + 1).copied().unwrap_or(0);
                u16::from_be_bytes([hi, lo])
            }
            0x20_0000..=0x20_FFFE => {
                let idx = (a - 0x20_0000) as usize;
                u16::from_be_bytes([self.work_ram[idx], self.work_ram[idx + 1]])
            }
            0x21_0000..=0x21_FFFE => self.priority_ram[((a - 0x21_0000) >> 1) as usize],
            0x30_0000..=0x30_FFFE => self.vram0[((a - 0x30_0000) >> 1) as usize],
            0x31_0000..=0x31_3FFE => self.vram1[((a - 0x31_0000) >> 1) as usize],
            0x31_4000..=0x31_4FFE => self.vram2[((a - 0x31_4000) >> 1) as usize],
            0x31_5000..=0x31_7FFE => {
                let idx = (a - 0x31_5000) as usize;
                u16::from_be_bytes([self.extra_ram[idx], self.extra_ram[idx + 1]])
            }
            0x31_8000..=0x31_9FFE => self.vram3[((a - 0x31_8000) >> 1) as usize],
            0x31_C000..=0x31_C7FE => self.scrollram[((a - 0x31_C000) >> 1) as usize],
            0x40_0000..=0x40_07FE => self.spriteram[((a - 0x40_0000) >> 1) as usize],
            0x50_0000..=0x50_0FFE => self.palette_ram[((a - 0x50_0000) >> 1) as usize],
            0x50_3800 if self.kind == BoardKind::LordGun => self.guns[0].hw_x,
            0x50_3A00 if self.kind == BoardKind::LordGun => self.guns[1].hw_x,
            0x50_3C00 if self.kind == BoardKind::LordGun => self.guns[0].hw_y,
            0x50_3E00 if self.kind == BoardKind::LordGun => self.guns[1].hw_y,
            0x50_6000..=0x50_6006 => {
                let reg = ((a - 0x50_6000) >> 1) as usize;
                0xFF00 | u16::from(self.read_ppi0(reg))
            }
            0x50_8000..=0x50_8006 => {
                let reg = ((a - 0x50_8000) >> 1) as usize;
                0xFF00 | u16::from(self.read_ppi1(reg))
            }
            0x50_A900..=0x50_A9FE if self.kind == BoardKind::LordGun => {
                self.lordgun_protection_r((a - 0x50_A900) >> 1)
            }
            0x50_B900..=0x50_B9FE if self.kind == BoardKind::AlienChallenge => {
                self.aliencha_protection_r((a - 0x50_B900) >> 1)
            }
            _ => 0xFFFF,
        }
    }

    fn write_m68k_word(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x20_0000..=0x20_FFFE => {
                let idx = (a - 0x20_0000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.work_ram[idx] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.work_ram[idx + 1] = data as u8;
                }
            }
            0x21_0000..=0x21_FFFE => {
                let idx = ((a - 0x21_0000) >> 1) as usize;
                let val = (self.priority_ram[idx] & !mask) | (data & mask);
                self.priority_ram[idx] = val;
                self.pri_lut[idx] = PRI2LAYER[usize::from(val & 7)];
            }
            0x30_0000..=0x30_FFFE => {
                let idx = ((a - 0x30_0000) >> 1) as usize;
                self.vram0[idx] = (self.vram0[idx] & !mask) | (data & mask);
            }
            0x31_0000..=0x31_3FFE => {
                let idx = ((a - 0x31_0000) >> 1) as usize;
                self.vram1[idx] = (self.vram1[idx] & !mask) | (data & mask);
            }
            0x31_4000..=0x31_4FFE => {
                let idx = ((a - 0x31_4000) >> 1) as usize;
                self.vram2[idx] = (self.vram2[idx] & !mask) | (data & mask);
            }
            0x31_5000..=0x31_7FFE => {
                let idx = (a - 0x31_5000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.extra_ram[idx] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.extra_ram[idx + 1] = data as u8;
                }
            }
            0x31_8000..=0x31_9FFE => {
                let idx = ((a - 0x31_8000) >> 1) as usize;
                self.vram3[idx] = (self.vram3[idx] & !mask) | (data & mask);
            }
            0x31_C000..=0x31_C7FE => {
                let idx = ((a - 0x31_C000) >> 1) as usize;
                self.scrollram[idx] = (self.scrollram[idx] & !mask) | (data & mask);
            }
            0x40_0000..=0x40_07FE => {
                let idx = ((a - 0x40_0000) >> 1) as usize;
                self.spriteram[idx] = (self.spriteram[idx] & !mask) | (data & mask);
            }
            0x50_0000..=0x50_0FFE => {
                let idx = ((a - 0x50_0000) >> 1) as usize;
                let merged = (self.palette_ram[idx] & !mask) | (data & mask);
                self.write_palette_word(idx, merged);
            }
            0x50_2000 => self.scroll_x[0] = (self.scroll_x[0] & !mask) | (data & mask),
            0x50_2200 => self.scroll_x[1] = (self.scroll_x[1] & !mask) | (data & mask),
            0x50_2400 => self.scroll_x[2] = (self.scroll_x[2] & !mask) | (data & mask),
            0x50_2600 => self.scroll_x[3] = (self.scroll_x[3] & !mask) | (data & mask),
            0x50_2800 => self.scroll_y[0] = (self.scroll_y[0] & !mask) | (data & mask),
            0x50_2A00 => self.scroll_y[1] = (self.scroll_y[1] & !mask) | (data & mask),
            0x50_2C00 => self.scroll_y[2] = (self.scroll_y[2] & !mask) | (data & mask),
            0x50_2E00 => self.scroll_y[3] = (self.scroll_y[3] & !mask) | (data & mask),
            0x50_3000 => self.priority_reg = (self.priority_reg & !mask) | (data & mask),
            0x50_4000 => {
                if (mask & 0x00FF) != 0 {
                    self.soundlatch[0] = (data & 0xFF) as u8;
                }
                if (mask & 0xFF00) != 0 {
                    self.soundlatch[1] = (data >> 8) as u8;
                }
                self.z80_nmi_pending = true;
            }
            0x50_6000..=0x50_6006 if (mask & 0x00FF) != 0 => {
                let reg = ((a - 0x50_6000) >> 1) as usize;
                self.write_ppi0(reg, (data & 0xFF) as u8);
            }
            0x50_8000..=0x50_8006 if (mask & 0x00FF) != 0 => {
                let reg = ((a - 0x50_8000) >> 1) as usize;
                self.write_ppi1(reg, (data & 0xFF) as u8);
            }
            0x50_A900..=0x50_A9FE if self.kind == BoardKind::LordGun => {
                self.lordgun_protection_w((a - 0x50_A900) >> 1);
            }
            0x50_B900..=0x50_B9FE if self.kind == BoardKind::AlienChallenge => {
                self.aliencha_protection_w((a - 0x50_B900) >> 1);
            }
            _ => {}
        }
    }

    // -----------------------------------------------------------------------
    // Sound Chip Catch-Up & OKI ROM Banking
    // -----------------------------------------------------------------------

    fn catch_up_audio(&mut self, z80_at: u64) {
        if z80_at <= self.last_z80_audio_cycle {
            return;
        }
        let delta = z80_at - self.last_z80_audio_cycle;
        self.last_z80_audio_cycle = z80_at;

        match self.kind {
            BoardKind::LordGun => {
                self.opl_acc += delta * YM3812_NUM;
                let samples = (self.opl_acc / YM3812_DEN) as u32;
                self.opl_acc %= YM3812_DEN;
                if samples > 0 {
                    if self.render_audio {
                        for _ in 0..samples {
                            self.ym3812_buf.push(self.ym3812.step_sample());
                        }
                    } else {
                        self.ym3812.step_timers_only(samples);
                    }
                }

                self.oki_acc += delta;
                let oki_samples = (self.oki_acc / OKI_Z80_DIV) as u32;
                self.oki_acc %= OKI_Z80_DIV;
                if oki_samples > 0 {
                    let bank = oki1_bank_slice(self.kind, &self.oki1_rom, self.oki1_bank);
                    for _ in 0..oki_samples {
                        let s = self.oki1.step_sample(bank);
                        if self.render_audio {
                            self.oki1_buf.push(s);
                        }
                    }
                }
            }
            BoardKind::AlienChallenge => {
                self.opl_acc += delta * YMF278B_NUM;
                let samples = (self.opl_acc / YMF278B_DEN) as u32;
                self.opl_acc %= YMF278B_DEN;
                if samples > 0 {
                    if self.render_audio {
                        for _ in 0..samples {
                            let (l, r) = self.ymf278b.step_sample(&self.ymf_rom);
                            self.ymf_stereo_buf.push(l);
                            self.ymf_stereo_buf.push(r);
                        }
                    } else {
                        self.ymf278b.step_timers_only(samples);
                    }
                }

                self.oki_acc += delta;
                let oki_samples = (self.oki_acc / OKI_Z80_DIV) as u32;
                self.oki_acc %= OKI_Z80_DIV;
                if oki_samples > 0 {
                    for _ in 0..oki_samples {
                        let s1 = self.oki1.step_sample(&self.oki1_rom);
                        let s2 = self.oki2.step_sample(&self.oki2_rom);
                        if self.render_audio {
                            self.oki1_buf.push(s1);
                            self.oki2_buf.push(s2);
                        }
                    }
                }
            }
        }
    }

    fn sound_irq(&self) -> bool {
        match self.kind {
            BoardKind::LordGun => self.ym3812.irq(),
            BoardKind::AlienChallenge => self.ymf278b.irq(),
        }
    }

    fn next_sound_irq_cycle(&self, at: u64) -> u64 {
        if self.sound_irq() {
            return at;
        }
        let step = match self.kind {
            BoardKind::LordGun => (YM3812_DEN - self.opl_acc).div_ceil(YM3812_NUM).max(1),
            BoardKind::AlienChallenge => (YMF278B_DEN - self.opl_acc).div_ceil(YMF278B_NUM).max(1),
        };
        at.saturating_add(step)
    }
}

// ---------------------------------------------------------------------------
// CPU Bus Adapters
// ---------------------------------------------------------------------------

struct LordgunM68kBus<'a>(&'a mut LordgunState);

impl M68kBus for LordgunM68kBus<'_> {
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
        if self.0.irq4_pending { 4 } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.irq4_pending { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 4 {
            self.0.irq4_pending = false;
        }
        None
    }

    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }
}

struct LordgunZ80Bus<'a>(&'a mut LordgunState);

impl Z80Bus for LordgunZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0xEFFF => self.0.sound_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xF000..=0xFFFF => self.0.z80_ram[usize::from(address - 0xF000)],
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if address >= 0xF000 {
            self.0.z80_ram[usize::from(address - 0xF000)] = value;
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match self.0.kind {
            BoardKind::LordGun => match port {
                0x1000..=0x1001 => {
                    self.0.catch_up_audio(at);
                    self.0.ym3812.read_port((port & 1) as u8)
                }
                0x2000 => {
                    self.0.catch_up_audio(at);
                    self.0.oki1.read_status()
                }
                0x3000 => self.0.soundlatch[1],
                0x4000 => self.0.soundlatch[0],
                _ => 0xFF, // 0x5000 is nopr
            },
            BoardKind::AlienChallenge => match port {
                0x3000 => self.0.soundlatch[1],
                0x4000 => self.0.soundlatch[0],
                0x7000..=0x7005 => {
                    self.0.catch_up_audio(at);
                    let p = (port - 0x7000) as u8;
                    self.0.ymf278b.read_port(p, &self.0.ymf_rom)
                }
                0x7400 => {
                    self.0.catch_up_audio(at);
                    self.0.oki1.read_status()
                }
                0x7800 => {
                    self.0.catch_up_audio(at);
                    self.0.oki2.read_status()
                }
                _ => 0xFF,
            },
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match self.0.kind {
            BoardKind::LordGun => match port {
                0x1000..=0x1001 => {
                    self.0.catch_up_audio(at);
                    self.0.ym3812.write_port((port & 1) as u8, value);
                }
                0x2000 => {
                    self.0.catch_up_audio(at);
                    let bank = oki1_bank_slice(self.0.kind, &self.0.oki1_rom, self.0.oki1_bank);
                    self.0.oki1.write(value, bank);
                }
                0x6000 => {
                    self.0.catch_up_audio(at);
                    self.0.oki1_bank = (value >> 1) & 1;
                }
                _ => {}
            },
            BoardKind::AlienChallenge => match port {
                0x5000 => {} // Writes 0x03 then 0x07 at end of NMI (ignored)
                0x7000..=0x7005 => {
                    self.0.catch_up_audio(at);
                    let p = (port - 0x7000) as u8;
                    self.0.ymf278b.write_port(p, value, &self.0.ymf_rom);
                }
                0x7400 => {
                    self.0.catch_up_audio(at);
                    self.0.oki1.write(value, &self.0.oki1_rom);
                }
                0x7800 => {
                    self.0.catch_up_audio(at);
                    self.0.oki2.write(value, &self.0.oki2_rom);
                }
                _ => {}
            },
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.0.catch_up_audio(at);
        self.0.sound_irq()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.0.next_sound_irq_cycle(at)
    }

    fn nmi(&mut self, _at: u64) -> bool {
        let pending = self.0.z80_nmi_pending;
        self.0.z80_nmi_pending = false;
        pending
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.z80_nmi_pending { at } else { u64::MAX }
    }
}

// ---------------------------------------------------------------------------
// Video Rendering (`lordgun_v.cpp`)
// ---------------------------------------------------------------------------

struct TilemapView<'a> {
    vram: &'a [u16],
    tiles: &'a [u8],
    tile_flags: &'a [u8],
    color_base: u16,
    scroll_x: u16,
    scroll_y: u16,
    rowscroll: Option<&'a [u16]>,
}

/// Renders one scanline of a scrolling tilemap layer into `dst_line`, packing
/// `(pri << 11) | (color_group << 6) | pen` for opaque pixels and `TRANS_PEN` for pen `0x3F`.
#[inline(always)]
fn render_tilemap_row<const TILE_SIZE: usize, const COLS: usize, const ROWS: usize>(
    tm: &TilemapView<'_>,
    y: usize,
    dst_line: &mut [u16; SCREEN_W as usize],
) {
    let tile_pixels = TILE_SIZE * TILE_SIZE;
    let num_tiles = tm.tiles.len() / tile_pixels;
    if num_tiles == 0 {
        dst_line.fill(TRANS_PEN);
        return;
    }
    let num_tiles_pow2 = num_tiles.is_power_of_two();
    let tile_count_mask = num_tiles - 1;
    let map_w_mask = COLS * TILE_SIZE - 1;
    let map_h_mask = ROWS * TILE_SIZE - 1;
    let tile_shift = TILE_SIZE.trailing_zeros();
    let tile_mask = TILE_SIZE - 1;

    let map_y = (y + usize::from(tm.scroll_y)) & map_h_mask;
    let tile_row = map_y >> tile_shift;
    let py_raw = map_y & tile_mask;
    let row_sx = match tm.rowscroll {
        Some(rs) => tm.scroll_x.wrapping_add(rs[map_y * 2 + 1]),
        None => tm.scroll_x,
    };
    let row_vram = tile_row * COLS;

    let mut x = 0usize;
    let mut map_x = usize::from(row_sx) & map_w_mask;
    while x < SCREEN_W as usize {
        let tile_col = map_x >> tile_shift;
        let px_raw = map_x & tile_mask;
        let span = (TILE_SIZE - px_raw).min(SCREEN_W as usize - x);

        let tile_index = row_vram + tile_col;
        let attr = tm.vram[tile_index * 2];
        let raw_code = usize::from(tm.vram[tile_index * 2 + 1]);
        let code = if num_tiles_pow2 {
            raw_code & tile_count_mask
        } else if raw_code < num_tiles {
            raw_code
        } else {
            raw_code % num_tiles
        };

        let dst_span = &mut dst_line[x..x + span];
        let flag = tm.tile_flags[code];
        if flag == TILE_ALL_TRANS {
            dst_span.fill(TRANS_PEN);
        } else {
            // TILE_FLIPXY(attr >> 14): bit 15 = Flip X, bit 14 = Flip Y.
            let flip_x = (attr & 0x8000) != 0;
            let flip_y = (attr & 0x4000) != 0;
            let py = if flip_y { tile_mask - py_raw } else { py_raw };
            let color = ((attr & 0x0030) >> 4) + tm.color_base;
            let pri = (attr & 0x0E00) >> 9;
            let attr_hi = (pri << 11) | (color << 6);

            let row_start = code * tile_pixels + py * TILE_SIZE;
            if !flip_x {
                let src_span = &tm.tiles[row_start + px_raw..row_start + px_raw + span];
                if flag == TILE_ALL_OPAQUE {
                    for (d, &pen) in dst_span.iter_mut().zip(src_span) {
                        *d = attr_hi | u16::from(pen);
                    }
                } else {
                    for (d, &pen) in dst_span.iter_mut().zip(src_span) {
                        *d = if pen != 0x3F { attr_hi | u16::from(pen) } else { TRANS_PEN };
                    }
                }
            } else {
                let end = TILE_SIZE - px_raw;
                let start = end - span;
                let src_span = &tm.tiles[row_start + start..row_start + end];
                if flag == TILE_ALL_OPAQUE {
                    for (d, &pen) in dst_span.iter_mut().zip(src_span.iter().rev()) {
                        *d = attr_hi | u16::from(pen);
                    }
                } else {
                    for (d, &pen) in dst_span.iter_mut().zip(src_span.iter().rev()) {
                        *d = if pen != 0x3F { attr_hi | u16::from(pen) } else { TRANS_PEN };
                    }
                }
            }
        }

        x += span;
        map_x = (map_x + span) & map_w_mask;
    }
}

/// Renders up to 256 multi-tile 16x16 sprites into `dst` (`draw_sprites` in `lordgun_v.cpp`).
fn render_sprites(spriteram: &[u16], tiles: &[u8], tile_flags: &[u8], dst: &mut [u16]) {
    dst.fill(TRANS_PEN);
    let num_tiles = tiles.len() / 256;
    if num_tiles == 0 {
        return;
    }
    let num_tiles_pow2 = num_tiles.is_power_of_two();
    let tile_count_mask = num_tiles - 1;
    let screen_w = SCREEN_W as i32;
    let screen_h = SCREEN_H as i32;
    let stride = SCREEN_W as usize;

    for entry in spriteram.as_chunks::<4>().0 {
        let raw_sy = entry[0];
        let attr = entry[1];
        let mut code = u32::from(entry[2]);
        let raw_sx = entry[3];

        // Bit 8 marks end of sprite list.
        if (attr & 0x0100) != 0 {
            break;
        }

        let nx = i32::from(attr & 0x000F) + 1;
        let ny = i32::from((raw_sy >> 12) & 0x000F) + 1;

        let sx = i32::from((raw_sx as i16).wrapping_sub(0x18));
        let mut sy = i32::from(raw_sy & 0x0FFF);
        if (sy & 0x0800) != 0 {
            sy -= 0x1000;
        }

        // Skip sprites completely outside the visible screen.
        if sx + nx * 16 <= 0 || sx >= screen_w || sy + ny * 16 <= 0 || sy >= screen_h {
            continue;
        }

        let flip_x = (attr & 0x8000) != 0;
        let flip_y = (attr & 0x4000) != 0;
        let pri = (attr & 0x0E00) >> 9;
        let color = (attr & 0x00F0) >> 4;

        let (x0, x1, dx) = if flip_x { (nx - 1, -1, -1) } else { (0, nx, 1) };
        let (y0, y1, dy) = if flip_y { (ny - 1, -1, -1) } else { (0, ny, 1) };
        let packed_hi = (pri << 11) | (color << 6);

        let mut ty = y0;
        while ty != y1 {
            let draw_y = sy + ty * 16;
            if draw_y + 16 <= 0 || draw_y >= screen_h {
                code = code.wrapping_add(1);
                ty += dy;
                continue;
            }
            let py_start = (-draw_y).max(0) as usize;
            let py_end = (screen_h - draw_y).min(16) as usize;

            let mut tx = x0;
            while tx != x1 {
                let draw_x = sx + tx * 16;
                if draw_x + 16 > 0 && draw_x < screen_w {
                    let raw_code = code as usize;
                    let tile_idx = if num_tiles_pow2 {
                        raw_code & tile_count_mask
                    } else if raw_code < num_tiles {
                        raw_code
                    } else {
                        raw_code % num_tiles
                    };
                    let flag = tile_flags[tile_idx];
                    if flag != TILE_ALL_TRANS {
                        let px_start = (-draw_x).max(0) as usize;
                        let px_end = (screen_w - draw_x).min(16) as usize;
                        let span = px_end - px_start;
                        let dst_x0 = (draw_x + px_start as i32) as usize;
                        let tile_base = tile_idx * 256;

                        for py in py_start..py_end {
                            let screen_y = (draw_y + py as i32) as usize;
                            let dst_off = screen_y * stride + dst_x0;
                            let dst_span = &mut dst[dst_off..dst_off + span];
                            let src_y = if flip_y { 15 - py } else { py };
                            let src_row = tile_base + src_y * 16;

                            if !flip_x {
                                let src_span = &tiles[src_row + px_start..src_row + px_end];
                                if flag == TILE_ALL_OPAQUE {
                                    for (d, &pen) in dst_span.iter_mut().zip(src_span) {
                                        *d = packed_hi | u16::from(pen);
                                    }
                                } else {
                                    for (d, &pen) in dst_span.iter_mut().zip(src_span) {
                                        if pen != 0x3F {
                                            *d = packed_hi | u16::from(pen);
                                        }
                                    }
                                }
                            } else {
                                let end = 16 - px_start;
                                let start = end - span;
                                let src_span = &tiles[src_row + start..src_row + end];
                                if flag == TILE_ALL_OPAQUE {
                                    for (d, &pen) in dst_span.iter_mut().zip(src_span.iter().rev())
                                    {
                                        *d = packed_hi | u16::from(pen);
                                    }
                                } else {
                                    for (d, &pen) in dst_span.iter_mut().zip(src_span.iter().rev())
                                    {
                                        if pen != 0x3F {
                                            *d = packed_hi | u16::from(pen);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                code = code.wrapping_add(0x10);
                tx += dx;
            }
            code = code.wrapping_add(1).wrapping_sub(0x10 * nx as u32);
            ty += dy;
        }
    }
}

// ---------------------------------------------------------------------------
// ArcadeDriver Board Implementation
// ---------------------------------------------------------------------------

/// Complete IGS Lord of Gun / Alien Challenge arcade board driver.
pub struct LordgunBoard {
    main_cpu: M68kCpu,
    audio_cpu: Z80Cpu,
    state: LordgunState,
    fb: Framebuffer,
    sprite_buf: Vec<u16>,
    mixer: AudioMixer,
}

impl LordgunBoard {
    /// Creates a new Lord of Gun / Alien Challenge board from a validated ROM set.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing from `rom_set`.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let state = LordgunState::new(rom_set, *config)?;
        let pixels = (SCREEN_W * SCREEN_H) as usize;
        let mut board = Self {
            main_cpu: M68kCpu::new(),
            audio_cpu: crate::z80::power_on(),
            state,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            sprite_buf: vec![TRANS_PEN; pixels],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        board.reset();
        Ok(board)
    }

    fn render_frame(&mut self) {
        if self.state.whitescreen {
            self.fb.clear([0xFF, 0xFF, 0xFF, 0xFF]);
            return;
        }

        // Layer 4: Sprites (16x16).
        render_sprites(
            &self.state.spriteram,
            &self.state.sprites_16x16,
            &self.state.sprites_16x16_flags,
            &mut self.sprite_buf,
        );

        // Layer 0: 8x8, 256x64, color_base = 0x10 + 4 * ((0 + 1) & 3) = 0x14.
        let tm0 = TilemapView {
            vram: &self.state.vram0,
            tiles: &self.state.tiles0_8x8,
            tile_flags: &self.state.tiles0_8x8_flags,
            color_base: 0x14,
            scroll_x: self.state.scroll_x[0],
            scroll_y: self.state.scroll_y[0],
            rowscroll: None,
        };
        // Layer 1: 16x16, 128x32, color_base = 0x18, with per-line rowscroll.
        let tm1 = TilemapView {
            vram: &self.state.vram1,
            tiles: &self.state.tiles1_16x16,
            tile_flags: &self.state.tiles1_16x16_flags,
            color_base: 0x18,
            scroll_x: self.state.scroll_x[1],
            scroll_y: self.state.scroll_y[1],
            rowscroll: Some(&self.state.scrollram),
        };
        // Layer 2: 32x32, 64x16, color_base = 0x1C.
        let tm2 = TilemapView {
            vram: &self.state.vram2,
            tiles: &self.state.tiles1_32x32,
            tile_flags: &self.state.tiles1_32x32_flags,
            color_base: 0x1C,
            scroll_x: self.state.scroll_x[2],
            scroll_y: self.state.scroll_y[2],
            rowscroll: None,
        };
        // Layer 3: 8x8, 64x32, color_base = 0x10.
        let tm3 = TilemapView {
            vram: &self.state.vram3,
            tiles: &self.state.tiles0_8x8,
            tile_flags: &self.state.tiles0_8x8_flags,
            color_base: 0x10,
            scroll_x: self.state.scroll_x[3],
            scroll_y: self.state.scroll_y[3],
            rowscroll: None,
        };

        // Render tilemaps and composite scanline-by-scanline to keep all 4 tilemap rows in L1 cache.
        let mut l0 = [TRANS_PEN; SCREEN_W as usize];
        let mut l1 = [TRANS_PEN; SCREEN_W as usize];
        let mut l2 = [TRANS_PEN; SCREEN_W as usize];
        let mut l3 = [TRANS_PEN; SCREEN_W as usize];

        let pri_lut: &[u8; 0x8000] = self.state.pri_lut.as_slice().try_into().unwrap();
        let pal: &[[u8; 4]; 0x0800] = self.state.palette_rgba.as_slice().try_into().unwrap();
        let sprite_buf = &self.sprite_buf;
        let rgba_pixels = self.fb.rgba_mut().as_chunks_mut::<4>().0;
        let row_w = SCREEN_W as usize;

        for y in 0..SCREEN_H as usize {
            render_tilemap_row::<8, 0x100, 0x40>(&tm0, y, &mut l0);
            render_tilemap_row::<16, 0x80, 0x20>(&tm1, y, &mut l1);
            render_tilemap_row::<32, 0x40, 0x10>(&tm2, y, &mut l2);
            render_tilemap_row::<8, 0x40, 0x20>(&tm3, y, &mut l3);

            let row_start = y * row_w;
            let l4 = &sprite_buf[row_start..row_start + row_w];
            let out_row = &mut rgba_pixels[row_start..row_start + row_w];

            for (x, dst_px) in out_row.iter_mut().enumerate() {
                let p0 = l0[x];
                let p1 = l1[x];
                let p2 = l2[x];
                let p3 = l3[x];
                let p4 = l4[x];

                let pri_addr = (usize::from(p0 == TRANS_PEN)
                    | (usize::from(p1 == TRANS_PEN) << 1)
                    | (usize::from(p2 == TRANS_PEN) << 2)
                    | (usize::from(p4 == TRANS_PEN) << 3)
                    | (usize::from(p3 == TRANS_PEN) << 4)
                    | (usize::from(p1 >> 11) << 5)
                    | (usize::from(p4 >> 11) << 8)
                    | (usize::from(p0 >> 11) << 11)
                    | (usize::from(p3 >> 11) << 14))
                    & 0x7FFF;

                let pen = match pri_lut[pri_addr] {
                    1 => p1,
                    2 => p2,
                    3 => p3,
                    4 => p4,
                    _ => p0,
                };
                *dst_px = pal[usize::from(pen & 0x7FF)];
            }
        }
    }
}

impl ArcadeDriver for LordgunBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.state.rom_set
    }

    fn hardware_summary(&self) -> String {
        match self.state.kind {
            BoardKind::LordGun => format!(
                "IGS Lord of Gun ({}): M68000 @ 10 MHz, Z80 @ 5 MHz, YM3812 + OKI6295, Dual Lightguns, 448x224 @ 60 Hz",
                self.state.rom_set.shortname
            ),
            BoardKind::AlienChallenge => format!(
                "IGS Alien Challenge ({}): M68000 @ 10 MHz, Z80 @ 5 MHz, YMF278B OPL4 + 2x OKI6295, 448x224 @ 60 Hz",
                self.state.rom_set.shortname
            ),
        }
    }

    fn reset(&mut self) {
        self.state.reset();
        {
            let mut bus = LordgunM68kBus(&mut self.state);
            self.main_cpu.reset(&mut bus);
        }
        self.audio_cpu.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio = render_audio;
        self.state.update_gun_cursors();
        self.state.ym3812_buf.clear();
        self.state.ymf_stereo_buf.clear();
        self.state.oki1_buf.clear();
        self.state.oki2_buf.clear();

        let speed_pct = u64::from(self.state.config.cpu_speed_percent.clamp(50, 400));
        let frame_m68k = (M68K_CYCLES_PER_FRAME * speed_pct) / 100;
        let m68k_start = self.main_cpu.cycles();
        let z80_start = self.audio_cpu.cycles();

        for s in 0..SLICES_PER_FRAME {
            let m68k_target = m68k_start + ((s + 1) * frame_m68k) / SLICES_PER_FRAME;
            let z80_target = z80_start + ((s + 1) * Z80_CYCLES_PER_FRAME) / SLICES_PER_FRAME;

            {
                let mut bus = LordgunM68kBus(&mut self.state);
                self.main_cpu.run(&mut bus, m68k_target);
            }
            {
                let mut bus = LordgunZ80Bus(&mut self.state);
                self.audio_cpu.run(&mut bus, z80_target);
            }
            self.state.catch_up_audio(self.audio_cpu.cycles());
        }

        // VBlank: assert 68000 IPL 4 (`irq4_line_hold`).
        self.state.irq4_pending = true;
        self.main_cpu.invalidate_irq_cache();

        if render_video {
            self.render_frame();
        }
        if render_audio {
            self.mixer.begin_frame(SAMPLES_PER_FRAME);
            match self.state.kind {
                BoardKind::LordGun => {
                    self.mixer.mix_resampled_mono(&self.state.ym3812_buf, 180);
                    self.mixer.mix_resampled_mono(&self.state.oki1_buf, 180);
                }
                BoardKind::AlienChallenge => {
                    self.mixer.mix_resampled_stereo(&self.state.ymf_stereo_buf, 160);
                    self.mixer.mix_resampled_mono(&self.state.oki1_buf, 128);
                    self.mixer.mix_resampled_mono(&self.state.oki2_buf, 128);
                }
            }
            let _ = self.mixer.finish_frame(false);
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
        90
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.state.eeprom.data)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.state.eeprom.load(data);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"LGUN", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.state.work_ram.state(io);
            self.state.priority_ram.state(io);
            self.state.vram0.state(io);
            self.state.vram1.state(io);
            self.state.vram2.state(io);
            self.state.extra_ram.state(io);
            self.state.vram3.state(io);
            self.state.scrollram.state(io);
            self.state.spriteram.state(io);
            self.state.palette_ram.state(io);
            self.state.scroll_x.state(io);
            self.state.scroll_y.state(io);
            self.state.priority_reg.state(io);
            self.state.whitescreen.state(io);
            self.state.protection_data.state(io);
            self.state.ppi0.state(io);
            self.state.ppi1.state(io);
            self.state.eeprom.state(io);
            self.state.coin_counters.state(io);
            self.state.dip_sel.state(io);
            self.state.old_eeprom_latch.state(io);
            self.state.gun_norm_x.state(io);
            self.state.gun_norm_y.state(io);
            self.state.guns[0].state(io);
            self.state.guns[1].state(io);
            self.state.irq4_pending.state(io);
            self.state.z80_ram.state(io);
            self.state.soundlatch.state(io);
            self.state.z80_nmi_pending.state(io);
            self.state.ym3812.state(io);
            self.state.ymf278b.state(io);
            self.state.oki1.state(io);
            self.state.oki2.state(io);
            self.state.oki1_bank.state(io);
            self.state.last_z80_audio_cycle.state(io);
            self.state.opl_acc.state(io);
            self.state.oki_acc.state(io);
            self.state.frame_count.state(io);
            self.mixer.state(io);
            if io.loading() {
                self.state.rebuild_palette();
                self.state.rebuild_pri_lut();
            }
        });
    }
}

/// Constructs an IGS Lord of Gun / Alien Challenge board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(LordgunBoard::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use cab_rom::{EmptyRomSource, build_stored_zip, load_rom_set};

    use super::*;

    fn build_synthetic_lordgun_set(desc: &'static RomSetDesc) -> LoadedRomSet {
        let mut files: Vec<(&'static str, Vec<u8>)> = Vec::new();
        for reg in desc.regions {
            for entry in reg.entries {
                if entry.flags.contains(RomFlags::OPTIONAL) {
                    continue;
                }
                let mut data = vec![0u8; entry.size];
                if reg.name == "maincpu" && entry.offset <= 1 {
                    // Minimal valid M68k reset vector: SSP = 0x00208000, PC = 0x00000100, BRA.S *
                    if entry.flags.contains(RomFlags::SKIP_1) {
                        if entry.offset == 0 {
                            data[0] = 0x00;
                            data[1] = 0x80;
                            data[2] = 0x00;
                            data[3] = 0x01;
                            data[0x80] = 0x60; // BRA.S -2 high byte
                        } else {
                            data[0] = 0x20;
                            data[1] = 0x00;
                            data[2] = 0x00;
                            data[3] = 0x00;
                            data[0x80] = 0xFE; // BRA.S -2 low byte
                        }
                    } else {
                        data[0..4].copy_from_slice(&0x0020_8000u32.to_be_bytes());
                        data[4..8].copy_from_slice(&0x0000_0100u32.to_be_bytes());
                        data[0x100] = 0x60;
                        data[0x101] = 0xFE;
                    }
                } else if reg.name == "soundcpu" && data.len() >= 2 {
                    data[0] = 0x18; // JR -2
                    data[1] = 0xFE;
                }
                files.push((entry.name, data));
            }
        }
        let refs: Vec<(&str, &[u8])> = files.iter().map(|(n, d)| (*n, d.as_slice())).collect();
        let zip = build_stored_zip(&refs);
        load_rom_set(desc, &zip, &EmptyRomSource).expect("synthetic ROM set should load")
    }

    #[test]
    fn catalog_declares_two_parents_and_two_clones_with_exact_metadata() {
        assert_eq!(ROM_SETS.len(), 4);
        let parents: Vec<&str> =
            ROM_SETS.iter().filter(|s| s.parent.is_none()).map(|s| s.shortname).collect();
        let clones: Vec<(&str, &str)> =
            ROM_SETS.iter().filter_map(|s| s.parent.map(|p| (s.shortname, p))).collect();
        assert_eq!(parents, vec!["lordgun", "aliencha"]);
        assert_eq!(clones, vec![("lordgunu", "lordgun"), ("alienchac", "aliencha")]);

        for desc in ROM_SETS {
            assert_eq!(desc.driver_id, DRIVER_ID);
            assert_eq!(desc.screen.width, 448);
            assert_eq!(desc.screen.height, 224);
            assert_eq!(desc.screen.orientation, Orientation::Horizontal);
            let is_gun = matches!(desc.shortname, "lordgun" | "lordgunu");
            assert_eq!(desc.uses_pointer, is_gun);
            assert_eq!(desc.uses_analog, is_gun);
            assert_eq!(desc.buttons, if is_gun { 1 } else { 6 });
        }
    }

    #[test]
    fn lightgun_calibration_maps_aim_across_screen_and_zeros_offscreen_shots() {
        assert_eq!(LORDGUN_GUN_X_TABLE.len(), 414);
        let mut gun = GunLatch::default();

        // Left, center, and right screen edges map inside visarea 0..448 x 0..224.
        for &(nx, ny, expected_x, expected_y) in &[
            (0.0f32, 0.0f32, 1i32, 0i32),
            (0.5f32, 0.5f32, 224i32, 112i32),
            (1.0f32, 1.0f32, 447i32, 223i32),
        ] {
            let (raw_x, raw_y) = aim_norm_to_gun_hw(nx, ny);
            gun.update_gun(raw_x, raw_y, false);
            assert!(gun.hw_x >= GUN_X_MIN && gun.hw_x <= GUN_X_MAX);
            assert!((gun.scr_x - expected_x).abs() <= 1, "nx={nx} scr_x={}", gun.scr_x);
            assert_eq!(gun.scr_y, expected_y);
        }

        // Explicit offscreen reload shot zeros hw_x and hw_y.
        gun.update_gun(0x100, 100, true);
        assert_eq!((gun.hw_x, gun.hw_y), (0, 0));

        // Out-of-bounds raw_x (index 0 => -100) also zeros hw_x and hw_y.
        gun.update_gun(GUN_X_MIN, 100, false);
        assert_eq!((gun.hw_x, gun.hw_y), (0, 0));
    }

    #[test]
    fn lordgun_and_aliencha_protection_state_machines_match_hardware_equations() {
        // Test Lord of Gun protection: reset, increment, bitswap, condition check.
        let loaded_lg = build_synthetic_lordgun_set(&LORDGUN_SET);
        let mut st_lg = LordgunState::new(&loaded_lg, DriverConfig::default()).unwrap();
        st_lg.lordgun_protection_w(0x60);
        assert_eq!(st_lg.protection_data, 0);
        // x = 0: (0&0x11)==0, (0&0x06)==0, (0&0x09)==0 -> returns 0
        assert_eq!(st_lg.lordgun_protection_r(0x40), 0);
        // Increment to 1: (1 & 0x11) == 0x01 -> returns 0x10
        st_lg.lordgun_protection_w(0x00);
        assert_eq!(st_lg.protection_data, 1);
        assert_eq!(st_lg.lordgun_protection_r(0x40), 0x10);
        // Bitswap on x = 0b00001:
        // bit4 = (1|0)=1, bit3 = (~0)=1, bit2 = (~0|1)=1, bit1 = 0, bit0 = (~1|0)=0 -> 0b11100 = 0x1C
        assert_eq!(st_lg.lordgun_protection_r(0x20), 0);
        assert_eq!(st_lg.protection_data, 0x1C);
        // x = 0x1C: (0x1C & 0x09) == 0x08 -> returns 0x10
        assert_eq!(st_lg.lordgun_protection_r(0x40), 0x10);

        // Test Alien Challenge protection: reset, decrement, bitswap, condition check.
        let loaded_ac = build_synthetic_lordgun_set(&ALIENCHA_SET);
        let mut st_ac = LordgunState::new(&loaded_ac, DriverConfig::default()).unwrap();
        st_ac.aliencha_protection_w(0x60);
        assert_eq!(st_ac.protection_data, 0);
        assert_eq!(st_ac.aliencha_protection_r(0x40), 0x20);
        // Decrement wraps 0 -> 0x1F; bitswap on 0x1F yields 0 (all adjacent XORs = 0).
        assert_eq!(st_ac.aliencha_protection_r(0x00), 0);
        assert_eq!(st_ac.protection_data, 0x1F);
        // x = 0x1F: (0x1F&0x11)!=0, (0x1F&0x06)==0x06, (0x1F&0x18)!=0 -> returns 0
        assert_eq!(st_ac.aliencha_protection_r(0x40), 0);
        assert_eq!(st_ac.aliencha_protection_r(0x20), 0);
        assert_eq!(st_ac.protection_data, 0);
        assert_eq!(st_ac.aliencha_protection_r(0x40), 0x20);
    }

    #[test]
    fn lordgun_rom_decryption_flips_bit4_of_low_byte_at_exact_word_masks() {
        let mut rom = vec![0u8; 0x2000];
        decrypt_lordgun_rom(&mut rom);
        // Word 0x0100 matches (i & 0x0120) == 0x0100 -> low byte flipped.
        assert_eq!(rom[0x0100 * 2], 0x00);
        assert_eq!(rom[0x0100 * 2 + 1], 0x10);
        // Word 0x0120 does not match -> untouched.
        assert_eq!(rom[0x0120 * 2 + 1], 0x00);
        // Word 0x0800 matches (i & 0x0A00) == 0x0800 -> low byte flipped.
        assert_eq!(rom[0x0800 * 2 + 1], 0x10);
        // Word 0x0A00 does not match -> untouched.
        assert_eq!(rom[0x0A00 * 2 + 1], 0x00);
    }

    #[test]
    fn ymf278b_wavetable_channel_decodes_8bit_and_12bit_pcm_headers() {
        // Synthetic wavetable ROM: wave 0 header at offset 0 (8-bit PCM at 0x100, end=3).
        let mut rom = vec![0u8; 0x200];
        rom[0] = 0x00; // 8-bit, start high 0
        rom[1] = 0x01; // start mid 0x01
        rom[2] = 0x00; // start low 0x00 => 0x0100
        rom[3] = 0x00;
        rom[4] = 0x00; // loop = 0
        rom[5] = 0xFF;
        rom[6] = 0xFC; // end = !0xFFFC = 3
        rom[8] = 0xF0; // AR = 15 (instant attack), D1R = 0
        rom[10] = 0xFF; // RC = 15, RR = 15
        rom[0x100] = 0x40;
        rom[0x101] = 0x60;
        rom[0x102] = 0x40;
        rom[0x103] = 0x20;

        let mut ymf = Ymf278b::new();
        // Enable OPL3 + OPL4 (NEW | NEW2 = 0x03) on FM bank 1 reg 0x05.
        ymf.write_port(2, 0x05, &rom);
        ymf.write_port(3, 0x03, &rom);
        // Select wave 0, TL = 0 (direct), key-on channel 0 at center pan.
        ymf.write_port(4, 0x08, &rom);
        ymf.write_port(5, 0x00, &rom);
        ymf.write_port(4, 0x50, &rom);
        ymf.write_port(5, 0x01, &rom);
        ymf.write_port(4, 0x68, &rom);
        ymf.write_port(5, 0x80, &rom);

        let (l, r) = ymf.step_sample(&rom);
        assert!(l > 0 && r > 0, "expected positive 8-bit wavetable output, got ({l}, {r})");

        // Wave 1 header at offset 12: 12-bit packed PCM at 0x180 (2 samples in 3 bytes).
        rom[12] = 0x40; // bits = 1 (12-bit), start high 0
        rom[13] = 0x01;
        rom[14] = 0x80; // start = 0x180
        rom[17] = 0xFF;
        rom[18] = 0xFE; // end = 1
        rom[20] = 0xF0; // AR = 15
        rom[22] = 0xFF; // RC = 15, RR = 15
        rom[0x180] = 0x50; // even[11:4]
        rom[0x181] = 0xA3; // odd[3:0] = 0xA, even[3:0] = 0x3
        rom[0x182] = 0xC0; // odd[11:4] (negative)
        ymf.write_port(4, 0x09, &rom);
        ymf.write_port(5, 0x01, &rom);
        assert_eq!(ymf.channels[1].read_sample(&rom, 0), 0x5030);
        assert_eq!(ymf.channels[1].read_sample(&rom, 1), i32::from(0xC0A0u16 as i16));
    }

    #[test]
    fn savestate_roundtrip_preserves_lordgun_and_aliencha_board_state() {
        for desc in [&LORDGUN_SET, &ALIENCHA_SET] {
            let loaded = build_synthetic_lordgun_set(desc);
            let mut board = LordgunBoard::new(&loaded, &DriverConfig::default()).unwrap();

            let mut inp = FrameInput::default();
            inp.axes[0] = [16384, 16384, 0, 0];
            board.step_frame(&inp, true, true);
            board.step_frame(&inp, true, true);

            let mut save_io = StateIo::save();
            board.state(&mut save_io);
            let blob = save_io.into_bytes();

            let mut restored = LordgunBoard::new(&loaded, &DriverConfig::default()).unwrap();
            let mut load_io = StateIo::load(blob);
            restored.state(&mut load_io);
            assert!(load_io.failed().is_none(), "savestate load failed for {}", desc.shortname);

            // Step both boards one more frame and verify bit-exact video & audio determinism.
            board.step_frame(&inp, true, true);
            restored.step_frame(&inp, true, true);
            assert_eq!(board.video_frame().rgba, restored.video_frame().rgba);
            assert_eq!(board.audio_samples(), restored.audio_samples());
        }
    }
}
