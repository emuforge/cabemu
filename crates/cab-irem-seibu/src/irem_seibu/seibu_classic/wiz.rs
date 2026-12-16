//! Seibu Denshi / Seibu Kaihatsu *Wiz*, *Kung-Fu Taikun*, *Stinger*, and *Scion*
//! arcade board driver.
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/seibu/wiz.cpp` [BSD-3-Clause]):
//! - Main CPU: Zilog Z80 at `3.072 MHz` (`18.432 MHz / 6`), maskable VBlank
//!   NMI, opcode decryption on *Stinger* / *Stinger (prototype?)* / *Finger*,
//!   and protection readback on *Wiz* and *Kung-Fu Taikun (set 2)*.
//! - Sound CPU: Zilog Z80 at `3.072 MHz` (`18.432 MHz / 6`), maskable 240 Hz
//!   periodic NMI, driving 3x AY-3-8910 PSGs (`1.536 MHz`) on *Wiz* /
//!   *Kung-Fu Taikun*, or 2x AY-3-8910 PSGs + discrete shot/explosion circuits
//!   on *Stinger* / *Scion*.
//! - Video: `256x224` (`240x224` on *Scion*) at `60.0 Hz`; dual independently
//!   column-scrollable 32x32 3bpp tilemaps, dual 8-entry 16x16 3bpp sprite
//!   banks, 256-color resistor-weighted RGB PROM palette (`1000/470/220/100`
//!   ohm ladder).

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{bitswap8, blit_tile_clipped, decode_gfx_layout};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier for Seibu *Wiz* / *Stinger* / *Scion* / *Kung-Fu Taikun* hardware.
pub const DRIVER_ID: &str = "seibu_wiz";

/// Driver factory registered in the static `cab-drivers` catalog.
pub const DRIVER_FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Seibu Wiz / Stinger / Scion / Kung-Fu Taikun (2x Z80 + AY-3-8910)",
    create: create_driver,
};

/// Visible framebuffer height (`visarea 16..240`).
const SCREEN_H: u32 = 224;
/// Vertical visible-area start offset in hardware pixels.
const VIS_Y0: i32 = 16;
/// Vertical refresh rate in Hz.
const REFRESH_HZ: f64 = 60.0;
/// Main and sound Z80 clock frequency in Hz (`18.432 MHz / 6`).
const Z80_CLOCK_HZ: u64 = 3_072_000;
/// AY-3-8910 input clock frequency in Hz (`18.432 MHz / 12`).
const AY_CLOCK_HZ: f64 = 1_536_000.0;
/// AY clocks per native audio sample (`1_536_000 / 32 = 48_000 Hz`).
const AY_CLOCKS_PER_SAMPLE: u32 = 32;
/// Native AY / discrete mixing sample rate (`48_000 Hz`).
const NATIVE_AUDIO_HZ: f64 = AY_CLOCK_HZ / (AY_CLOCKS_PER_SAMPLE as f64);
/// Sound Z80 T-states per native audio sample (`64` Z80 cycles = `32` AY clocks).
const SND_CYCLES_PER_SAMPLE: u32 = AY_CLOCKS_PER_SAMPLE * 2;
/// Total scanlines per frame (4 sound NMIs at lines 0, 64, 128, 192; VBlank NMI at line 240).
const TOTAL_SCANLINES: usize = 256;

const SCREEN_STINGER: ScreenSpec = ScreenSpec {
    width: 256,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate90,
};

const SCREEN_SCION: ScreenSpec = ScreenSpec {
    width: 240,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const SCREEN_KUNGFUT: ScreenSpec = ScreenSpec {
    width: 256,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const SCREEN_WIZ: ScreenSpec = ScreenSpec {
    width: 256,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

// ---------------------------------------------------------------------------
// ROM set descriptors (exact MAME mame0289 CRCs, sizes, and offsets)
// ---------------------------------------------------------------------------

// --- Kung-Fu Taikun ---

static KUNGFUT_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "82s129.0",
        size: 0x0100,
        crc32: 0xEB82_3177,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.1",
        size: 0x0100,
        crc32: 0x6EEC_5DD9,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.2",
        size: 0x0100,
        crc32: 0xC31E_B3E6,
        offset: 0x0200,
        flags: RomFlags::NONE,
    },
];

static KUNGFUT_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "p1.bin",
        size: 0x4000,
        crc32: 0xB1E5_6960,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p3.bin",
        size: 0x4000,
        crc32: 0x6FC3_46F8,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p2.bin",
        size: 0x4000,
        crc32: 0x042C_C9C5,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static KUNGFUT_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "1.bin",
    size: 0x2000,
    crc32: 0x6802_8A5D,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static KUNGFUT_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "2.bin",
        size: 0x2000,
        crc32: 0x5C3E_F697,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x2000,
        crc32: 0x905E_81FA,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.bin",
        size: 0x2000,
        crc32: 0x965B_B5D1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static KUNGFUT_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "5.bin",
        size: 0x2000,
        crc32: 0x763B_B61A,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bin",
        size: 0x2000,
        crc32: 0xC964_9FCE,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.bin",
        size: 0x2000,
        crc32: 0x32F0_2C13,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static KUNGFUT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0xC000,
        fill_byte: 0xFF,
        entries: KUNGFUT_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2000,
        fill_byte: 0xFF,
        entries: KUNGFUT_AUDIOCPU,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: KUNGFUT_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x6000, fill_byte: 0x00, entries: KUNGFUT_GFX2 },
    RomRegionDesc { name: "proms", total_size: 0x0300, fill_byte: 0x00, entries: KUNGFUT_PROMS },
];

static KUNGFUTA_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "kungfu.01",
        size: 0x4000,
        crc32: 0x48DA_DA70,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kungfu.02",
        size: 0x4000,
        crc32: 0xC08C_5152,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kungfu.03",
        size: 0x4000,
        crc32: 0x09B8_670C,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static KUNGFUTA_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "kungfu.04",
    size: 0x2000,
    crc32: 0x352B_FF48,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static KUNGFUTA_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "kungfu.08",
        size: 0x2000,
        crc32: 0x60B9_1D2F,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kungfu.09",
        size: 0x2000,
        crc32: 0x121B_A029,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kungfu.10",
        size: 0x2000,
        crc32: 0x146D_F9DE,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static KUNGFUTA_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "kungfu.07",
        size: 0x2000,
        crc32: 0x1DF4_8DE5,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kungfu.06",
        size: 0x2000,
        crc32: 0x1921_D49B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kungfu.05",
        size: 0x2000,
        crc32: 0xFF9A_CED4,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static KUNGFUTA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0xC000,
        fill_byte: 0xFF,
        entries: KUNGFUTA_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2000,
        fill_byte: 0xFF,
        entries: KUNGFUTA_AUDIOCPU,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: KUNGFUTA_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x6000, fill_byte: 0x00, entries: KUNGFUTA_GFX2 },
    RomRegionDesc { name: "proms", total_size: 0x0300, fill_byte: 0x00, entries: KUNGFUT_PROMS },
];

// --- Wiz (gfx2 ROMs are 0x4000 bytes each; rearranged into MAME ROM_CONTINUE order in driver) ---

static WIZ_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "ic23_3-1.bin",
        size: 0x0100,
        crc32: 0x2DD5_2FB2,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic23_3-2.bin",
        size: 0x0100,
        crc32: 0x8C28_80C9,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic23_3-3.bin",
        size: 0x0100,
        crc32: 0xA488_D761,
        offset: 0x0200,
        flags: RomFlags::NONE,
    },
];

static WIZ_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ic57_10.bin",
    size: 0x2000,
    crc32: 0x8A75_75BD,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static WIZ_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "ic07_01.bin",
        size: 0x4000,
        crc32: 0xC05F_2C78,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic05_03.bin",
        size: 0x4000,
        crc32: 0x7978_D879,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic06_02.bin",
        size: 0x4000,
        crc32: 0x9C40_6AD2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static WIZ_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "ic12_04.bin",
        size: 0x2000,
        crc32: 0x8969_ACDD,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic13_05.bin",
        size: 0x2000,
        crc32: 0x2868_E6A5,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic14_06.bin",
        size: 0x2000,
        crc32: 0xB398_E142,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static WIZ_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "ic03_07.bin",
        size: 0x4000,
        crc32: 0x297C_02FC,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic02_08.bin",
        size: 0x4000,
        crc32: 0xEDE7_7D37,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic01_09.bin",
        size: 0x4000,
        crc32: 0x4D86_B041,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static WIZ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0xFF, entries: WIZ_MAINCPU },
    RomRegionDesc { name: "audiocpu", total_size: 0x2000, fill_byte: 0xFF, entries: WIZ_AUDIOCPU },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: WIZ_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0xC000, fill_byte: 0x00, entries: WIZ_GFX2 },
    RomRegionDesc { name: "proms", total_size: 0x0300, fill_byte: 0x00, entries: WIZ_PROMS },
];

static WIZT_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "wiz1.bin",
        size: 0x4000,
        crc32: 0x5A6D_3C60,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic05_03.bin",
        size: 0x4000,
        crc32: 0x7978_D879,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic06_02.bin",
        size: 0x4000,
        crc32: 0x9C40_6AD2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static WIZT_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "wiz4.bin",
        size: 0x2000,
        crc32: 0xE6C6_36B3,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wiz5.bin",
        size: 0x2000,
        crc32: 0x7798_6058,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wiz6.bin",
        size: 0x2000,
        crc32: 0xF697_0B23,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static WIZT_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "wiz7.bin",
        size: 0x4000,
        crc32: 0x601F_2F3F,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wiz8.bin",
        size: 0x4000,
        crc32: 0xF5AB_982D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wiz9.bin",
        size: 0x4000,
        crc32: 0xF6C6_62E2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static WIZT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0xFF, entries: WIZT_MAINCPU },
    RomRegionDesc { name: "audiocpu", total_size: 0x2000, fill_byte: 0xFF, entries: WIZ_AUDIOCPU },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: WIZT_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0xC000, fill_byte: 0x00, entries: WIZT_GFX2 },
    RomRegionDesc { name: "proms", total_size: 0x0300, fill_byte: 0x00, entries: WIZ_PROMS },
];

static WIZTA_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "ic7",
        size: 0x4000,
        crc32: 0xB2EC_49AD,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic5",
        size: 0x4000,
        crc32: 0xF7E8_F792,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic6",
        size: 0x4000,
        crc32: 0x9C40_6AD2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static WIZTA_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ic57",
    size: 0x2000,
    crc32: 0x8A75_75BD,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static WIZTA_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "ic12",
        size: 0x2000,
        crc32: 0xE6C6_36B3,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic13",
        size: 0x2000,
        crc32: 0x7798_6058,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic14",
        size: 0x2000,
        crc32: 0xF697_0B23,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static WIZTA_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "ic3",
        size: 0x4000,
        crc32: 0x601F_2F3F,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic2",
        size: 0x4000,
        crc32: 0xF5AB_982D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic1",
        size: 0x4000,
        crc32: 0xF6C6_62E2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static WIZTA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0xFF, entries: WIZTA_MAINCPU },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2000,
        fill_byte: 0xFF,
        entries: WIZTA_AUDIOCPU,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: WIZTA_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0xC000, fill_byte: 0x00, entries: WIZTA_GFX2 },
    RomRegionDesc { name: "proms", total_size: 0x0300, fill_byte: 0x00, entries: WIZ_PROMS },
];

// --- Stinger / Stinger2 / Finger ---

static STINGER_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "6-9f.bin",
    size: 0x2000,
    crc32: 0x7975_7F0C,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static STINGER_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "7-9e.bin",
        size: 0x2000,
        crc32: 0x7754_89BE,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8-11e.bin",
        size: 0x2000,
        crc32: 0x43C6_1B3F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9-14e.bin",
        size: 0x2000,
        crc32: 0xC9ED_8FC7,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static STINGER_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "stinger.a7",
        size: 0x0100,
        crc32: 0x52C0_6FC2,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "stinger.b7",
        size: 0x0100,
        crc32: 0x9985_E575,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "stinger.a8",
        size: 0x0100,
        crc32: 0x76B5_7629,
        offset: 0x0200,
        flags: RomFlags::NONE,
    },
];

static STINGER_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "1-5j.bin",
        size: 0x2000,
        crc32: 0x1A2C_A600,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2-6j.bin",
        size: 0x2000,
        crc32: 0x957C_D39C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3-8j.bin",
        size: 0x2000,
        crc32: 0x404C_932E,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4-9j.bin",
        size: 0x2000,
        crc32: 0x2D57_0F91,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5-10j.bin",
        size: 0x2000,
        crc32: 0xC841_795C,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static STINGER_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "10-9h.bin",
        size: 0x2000,
        crc32: 0x6FC3_A22D,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11-11h.bin",
        size: 0x2000,
        crc32: 0x3DF1_F57E,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12-14h.bin",
        size: 0x2000,
        crc32: 0x2FBE_1391,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static STINGER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0xC000,
        fill_byte: 0xFF,
        entries: STINGER_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2000,
        fill_byte: 0xFF,
        entries: STINGER_AUDIOCPU,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: STINGER_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x6000, fill_byte: 0x00, entries: STINGER_GFX2 },
    RomRegionDesc { name: "proms", total_size: 0x0300, fill_byte: 0x00, entries: STINGER_PROMS },
];

static STINGER2_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "n1.bin",
        size: 0x2000,
        crc32: 0xF2D2_790C,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n2.bin",
        size: 0x2000,
        crc32: 0x8FD2_D8D8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n3.bin",
        size: 0x2000,
        crc32: 0xF179_4D36,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n4.bin",
        size: 0x2000,
        crc32: 0x230B_A682,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n5.bin",
        size: 0x2000,
        crc32: 0xA03A_01DA,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static STINGER2_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "10.bin",
        size: 0x2000,
        crc32: 0xF672_1930,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.bin",
        size: 0x2000,
        crc32: 0xA440_4E63,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.bin",
        size: 0x2000,
        crc32: 0xB60F_A88C,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static STINGER2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0xC000,
        fill_byte: 0xFF,
        entries: STINGER2_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2000,
        fill_byte: 0xFF,
        entries: STINGER_AUDIOCPU,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: STINGER_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x6000, fill_byte: 0x00, entries: STINGER2_GFX2 },
    RomRegionDesc { name: "proms", total_size: 0x0300, fill_byte: 0x00, entries: STINGER_PROMS },
];

static FINGER_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "1.5j",
        size: 0x2000,
        crc32: 0x4949_AE39,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.7j",
        size: 0x2000,
        crc32: 0x7288_DB11,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.8j",
        size: 0x2000,
        crc32: 0x386C_6207,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.9j",
        size: 0x2000,
        crc32: 0x230B_A682,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.10j",
        size: 0x2000,
        crc32: 0xA03A_01DA,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static FINGER_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "6.9f",
    size: 0x2000,
    crc32: 0x7975_7F0C,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static FINGER_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "7.9e",
        size: 0x2000,
        crc32: 0x7754_89BE,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.11e",
        size: 0x2000,
        crc32: 0x43C6_1B3F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.14e",
        size: 0x2000,
        crc32: 0xC9ED_8FC7,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static FINGER_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "10.9h",
        size: 0x2000,
        crc32: 0xF672_1930,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.11h",
        size: 0x2000,
        crc32: 0xA440_4E63,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.14h",
        size: 0x2000,
        crc32: 0xB60F_A88C,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static FINGER_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "6301.a7",
        size: 0x0100,
        crc32: 0x52C0_6FC2,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6301.b7",
        size: 0x0100,
        crc32: 0x9985_E575,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6301.a8",
        size: 0x0100,
        crc32: 0x76B5_7629,
        offset: 0x0200,
        flags: RomFlags::NONE,
    },
];

static FINGER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0xFF, entries: FINGER_MAINCPU },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2000,
        fill_byte: 0xFF,
        entries: FINGER_AUDIOCPU,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: FINGER_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x6000, fill_byte: 0x00, entries: FINGER_GFX2 },
    RomRegionDesc { name: "proms", total_size: 0x0300, fill_byte: 0x00, entries: FINGER_PROMS },
];

// --- Scion / Scionc ---

static SCION_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "7.10e",
        size: 0x2000,
        crc32: 0x223E_0D2A,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.12e",
        size: 0x2000,
        crc32: 0xD3E3_9B48,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.15e",
        size: 0x2000,
        crc32: 0x6308_61B5,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static SCION_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "10.10h",
        size: 0x2000,
        crc32: 0x0D2A_0D1E,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.12h",
        size: 0x2000,
        crc32: 0xDC6E_F8AB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.15h",
        size: 0x2000,
        crc32: 0xC82C_28BF,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static SCION_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "82s129.7a",
        size: 0x0100,
        crc32: 0x2F89_D9EA,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.7b",
        size: 0x0100,
        crc32: 0xBA15_1E6A,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.8a",
        size: 0x0100,
        crc32: 0xF681_CE59,
        offset: 0x0200,
        flags: RomFlags::NONE,
    },
];

static SCION_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "sc1",
        size: 0x2000,
        crc32: 0x8DCA_D575,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sc2",
        size: 0x2000,
        crc32: 0xF608_E0BA,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sc3",
        size: 0x2000,
        crc32: 0x9152_89B9,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.9j",
        size: 0x2000,
        crc32: 0x0F40_D002,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.10j",
        size: 0x2000,
        crc32: 0xDC49_23B7,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static SCION_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "sc6",
    size: 0x2000,
    crc32: 0x09F5_F9C1,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static SCION_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0xFF, entries: SCION_MAINCPU },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2000,
        fill_byte: 0xFF,
        entries: SCION_AUDIOCPU,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: SCION_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x6000, fill_byte: 0x00, entries: SCION_GFX2 },
    RomRegionDesc { name: "proms", total_size: 0x0300, fill_byte: 0x00, entries: SCION_PROMS },
];

static SCIONC_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "1.5j",
        size: 0x2000,
        crc32: 0x5AAF_571E,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.6j",
        size: 0x2000,
        crc32: 0xD5A6_6AC9,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.8j",
        size: 0x2000,
        crc32: 0x6E61_6F28,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.9j",
        size: 0x2000,
        crc32: 0x0F40_D002,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.10j",
        size: 0x2000,
        crc32: 0xDC49_23B7,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static SCIONC_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "6.9f",
    size: 0x2000,
    crc32: 0xA66A_0CE6,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static SCIONC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0xFF, entries: SCIONC_MAINCPU },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2000,
        fill_byte: 0xFF,
        entries: SCIONC_AUDIOCPU,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: SCION_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x6000, fill_byte: 0x00, entries: SCION_GFX2 },
    RomRegionDesc { name: "proms", total_size: 0x0300, fill_byte: 0x00, entries: SCION_PROMS },
];

// --- Set descriptors ---

static ROM_STINGER: RomSetDesc = RomSetDesc {
    shortname: "stinger",
    parent: None,
    bios: None,
    description: "Stinger",
    year: "1983",
    manufacturer: "Seibu Denshi",
    driver_id: DRIVER_ID,
    screen: SCREEN_STINGER,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: STINGER_REGIONS,
};

static ROM_STINGER2: RomSetDesc = RomSetDesc {
    shortname: "stinger2",
    parent: Some("stinger"),
    bios: None,
    description: "Stinger (prototype?)",
    year: "1983",
    manufacturer: "Seibu Denshi",
    driver_id: DRIVER_ID,
    screen: SCREEN_STINGER,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: STINGER2_REGIONS,
};

static ROM_FINGER: RomSetDesc = RomSetDesc {
    shortname: "finger",
    parent: Some("stinger"),
    bios: None,
    description: "Finger (bootleg of Stinger)",
    year: "1983",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_STINGER,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FINGER_REGIONS,
};

static ROM_SCION: RomSetDesc = RomSetDesc {
    shortname: "scion",
    parent: None,
    bios: None,
    description: "Scion",
    year: "1984",
    manufacturer: "Seibu Denshi",
    driver_id: DRIVER_ID,
    screen: SCREEN_SCION,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCION_REGIONS,
};

static ROM_SCIONC: RomSetDesc = RomSetDesc {
    shortname: "scionc",
    parent: Some("scion"),
    bios: None,
    description: "Scion (Cinematronics)",
    year: "1984",
    manufacturer: "Seibu Denshi (Cinematronics license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_SCION,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCIONC_REGIONS,
};

static ROM_KUNGFUT: RomSetDesc = RomSetDesc {
    shortname: "kungfut",
    parent: None,
    bios: None,
    description: "Kung-Fu Taikun (set 1)",
    year: "1984",
    manufacturer: "Seibu Kaihatsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_KUNGFUT,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: KUNGFUT_REGIONS,
};

static ROM_KUNGFUTA: RomSetDesc = RomSetDesc {
    shortname: "kungfuta",
    parent: Some("kungfut"),
    bios: None,
    description: "Kung-Fu Taikun (set 2)",
    year: "1984",
    manufacturer: "Seibu Kaihatsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_KUNGFUT,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: KUNGFUTA_REGIONS,
};

static ROM_WIZ: RomSetDesc = RomSetDesc {
    shortname: "wiz",
    parent: None,
    bios: None,
    description: "Wiz",
    year: "1985",
    manufacturer: "Seibu Kaihatsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_WIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: WIZ_REGIONS,
};

static ROM_WIZT: RomSetDesc = RomSetDesc {
    shortname: "wizt",
    parent: Some("wiz"),
    bios: None,
    description: "Wiz (Taito, set 1)",
    year: "1985",
    manufacturer: "Seibu Kaihatsu (Taito license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_WIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: WIZT_REGIONS,
};

static ROM_WIZTA: RomSetDesc = RomSetDesc {
    shortname: "wizta",
    parent: Some("wiz"),
    bios: None,
    description: "Wiz (Taito, set 2)",
    year: "1985",
    manufacturer: "Seibu Kaihatsu (Taito license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_WIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: WIZTA_REGIONS,
};

/// All supported *Wiz* / *Kung-Fu Taikun* / *Stinger* / *Scion* ROM sets (4 parents, 6 clones).
pub const ROM_SETS: &[&RomSetDesc] = &[
    &ROM_STINGER,
    &ROM_STINGER2,
    &ROM_FINGER,
    &ROM_SCION,
    &ROM_SCIONC,
    &ROM_KUNGFUT,
    &ROM_KUNGFUTA,
    &ROM_WIZ,
    &ROM_WIZT,
    &ROM_WIZTA,
];

// ---------------------------------------------------------------------------
// Hardware variant, palette, decryption, and graphics decoding
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WizVariant {
    Stinger,
    Stinger2,
    Scion,
    Kungfut,
    Kungfuta,
    Wiz,
}

impl WizVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "stinger" => Self::Stinger,
            "stinger2" | "finger" => Self::Stinger2,
            "scion" | "scionc" => Self::Scion,
            "kungfut" => Self::Kungfut,
            "kungfuta" => Self::Kungfuta,
            _ => Self::Wiz,
        }
    }

    #[inline]
    const fn is_stinger_audio(self) -> bool {
        matches!(self, Self::Stinger | Self::Stinger2 | Self::Scion)
    }

    #[inline]
    const fn has_stinger_encryption(self) -> bool {
        matches!(self, Self::Stinger | Self::Stinger2)
    }

    #[inline]
    const fn vis_x0(self) -> i32 {
        match self {
            Self::Scion => 16,
            _ => 0,
        }
    }
}

fn build_palette(proms: &[u8]) -> [[u8; 4]; 256] {
    // Resistor ladder: { 1000, 470, 220, 100 } ohm into 470 ohm pulldown (normalized to 0..255).
    let g = [1.0 / 1000.0, 1.0 / 470.0, 1.0 / 220.0, 1.0 / 100.0];
    let g_sum: f64 = g.iter().sum();
    let w =
        [255.0 * g[0] / g_sum, 255.0 * g[1] / g_sum, 255.0 * g[2] / g_sum, 255.0 * g[3] / g_sum];
    let combine = |v: u8| -> u8 {
        let val = w[0] * f64::from(v & 1)
            + w[1] * f64::from((v >> 1) & 1)
            + w[2] * f64::from((v >> 2) & 1)
            + w[3] * f64::from((v >> 3) & 1);
        (val + 0.5).clamp(0.0, 255.0) as u8
    };

    let mut pal = [[0u8, 0, 0, 0xFF]; 256];
    for (i, entry) in pal.iter_mut().enumerate() {
        let r = combine(proms.get(i).copied().unwrap_or(0));
        let g = combine(proms.get(i + 0x100).copied().unwrap_or(0));
        let b = combine(proms.get(i + 0x200).copied().unwrap_or(0));
        *entry = [r, g, b, 0xFF];
    }
    pal
}

fn decrypt_stinger_opcodes(rom: &[u8]) -> Vec<u8> {
    const SWAP_XOR_TABLE: [[u8; 4]; 4] =
        [[7, 3, 5, 0xA0], [3, 7, 5, 0x88], [5, 3, 7, 0x80], [5, 7, 3, 0x28]];
    let len = rom.len().min(0xC000);
    let mut out = vec![0xFFu8; len];
    for (a, dst) in out.iter_mut().enumerate() {
        let src = rom[a];
        if (a & 0x2040) != 0 {
            *dst = src;
        } else {
            let row = ((a >> 3) & 1) + (((a >> 5) & 1) << 1);
            let tbl = SWAP_XOR_TABLE[row];
            *dst = bitswap8(src, tbl[0], 6, tbl[1], 4, tbl[2], 2, 1, 0) ^ tbl[3];
        }
    }
    out
}

fn rearrange_wiz_gfx2(raw: &[u8]) -> Vec<u8> {
    if raw.len() < 0xC000 {
        return raw.to_vec();
    }
    // Reorder 3x 0x4000 contiguous ROMs into MAME's ROM_LOAD / ROM_CONTINUE 0x2000-half layout.
    let mut out = vec![0u8; 0xC000];
    out[0x0000..0x2000].copy_from_slice(&raw[0x0000..0x2000]);
    out[0x6000..0x8000].copy_from_slice(&raw[0x2000..0x4000]);
    out[0x2000..0x4000].copy_from_slice(&raw[0x4000..0x6000]);
    out[0x8000..0xA000].copy_from_slice(&raw[0x6000..0x8000]);
    out[0x4000..0x6000].copy_from_slice(&raw[0x8000..0xA000]);
    out[0xA000..0xC000].copy_from_slice(&raw[0xA000..0xC000]);
    out
}

fn decode_char_bank(rom: &[u8], offset: usize) -> Vec<u8> {
    let slice = rom.get(offset..).unwrap_or(&[]);
    decode_gfx_layout(
        slice,
        8,
        8,
        256,
        &[0x4000 * 8, 0x2000 * 8, 0],
        &[0, 1, 2, 3, 4, 5, 6, 7],
        &[0, 8, 16, 24, 32, 40, 48, 56],
        8 * 8,
    )
}

fn decode_sprite_bank(rom: &[u8], offset: usize) -> Vec<u8> {
    let slice = rom.get(offset..).unwrap_or(&[]);
    decode_gfx_layout(
        slice,
        16,
        16,
        256,
        &[0x4000 * 8, 0x2000 * 8, 0],
        &[0, 1, 2, 3, 4, 5, 6, 7, 64, 65, 66, 67, 68, 69, 70, 71],
        &[0, 8, 16, 24, 32, 40, 48, 56, 128, 136, 144, 152, 160, 168, 176, 184],
        32 * 8,
    )
}

// ---------------------------------------------------------------------------
// Stinger / Scion discrete shot and explosion circuits
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct StingerDiscrete {
    dsc0: u8,
    dsc1: u8,
    shot_env: [f32; 2],
    shot_phase: f32,
    boom_env: [f32; 2],
    boom_phase: f32,
    lfsr: u16,
}

impl Default for StingerDiscrete {
    fn default() -> Self {
        Self::new()
    }
}

impl StingerDiscrete {
    fn new() -> Self {
        Self {
            dsc0: 1,
            dsc1: 1,
            shot_env: [0.0; 2],
            shot_phase: 0.0,
            boom_env: [0.0; 2],
            boom_phase: 0.0,
            lfsr: 0,
        }
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    fn trigger_shot(&mut self) {
        let active = usize::from(self.dsc0 & 1);
        self.shot_env[active] = 1.0;
        self.dsc0 ^= 1;
    }

    fn trigger_boom(&mut self) {
        let active = usize::from(self.dsc1 & 1);
        self.boom_env[active] = 1.0;
        self.dsc1 ^= 1;
    }

    fn step_sample(&mut self) -> f32 {
        let dt = 1.0 / (NATIVE_AUDIO_HZ as f32);
        // RC discharge constants from MAME stinger_discrete (tau = 0.20s shot, 0.25s boom).
        let shot_decay = (-dt / 0.20).exp();
        let boom_decay = (-dt / 0.25).exp();

        let mut out = 0.0f32;

        let shot_idx = usize::from((self.dsc0 ^ 1) & 1);
        for env in &mut self.shot_env {
            if *env > 1.0e-4 {
                *env *= shot_decay;
            } else {
                *env = 0.0;
            }
        }
        let shot_mod = self.shot_env[shot_idx];
        if shot_mod > 0.0 {
            let freq = shot_mod * 2000.0;
            self.shot_phase = (self.shot_phase + freq * dt) % 1.0;
            let sq = if self.shot_phase < 0.5 { 1.0 } else { -1.0 };
            out += sq * shot_mod * 0.22;
        }

        let boom_idx = usize::from((self.dsc1 ^ 1) & 1);
        for env in &mut self.boom_env {
            if *env > 1.0e-4 {
                *env *= boom_decay;
            } else {
                *env = 0.0;
            }
        }
        let boom_mod = self.boom_env[boom_idx];
        if boom_mod > 0.0 {
            // 16-bit XNOR LFSR clocked at 1800 Hz (taps 6 and 14).
            self.boom_phase += 1800.0 * dt;
            while self.boom_phase >= 1.0 {
                self.boom_phase -= 1.0;
                let fb = !(((self.lfsr >> 6) ^ (self.lfsr >> 14)) & 1) & 1;
                self.lfsr = (self.lfsr << 1) | fb;
            }
            let noise = if (self.lfsr & 1) != 0 { 1.0 } else { -1.0 };
            out += noise * boom_mod * 0.35;
        }

        out
    }
}

impl Stateful for StingerDiscrete {
    fn state(&mut self, io: &mut StateIo) {
        self.dsc0.state(io);
        self.dsc1.state(io);
        self.shot_env.state(io);
        self.shot_phase.state(io);
        self.boom_env.state(io);
        self.boom_phase.state(io);
        self.lfsr.state(io);
    }
}

// ---------------------------------------------------------------------------
// Sound Z80 bus (2x or 3x AY-3-8910)
// ---------------------------------------------------------------------------

struct WizSoundBus {
    variant: WizVariant,
    rom: Vec<u8>,
    ram: [u8; 0x400],
    ay: [Ym2149; 3],
    ay_addr: [u8; 3],
    soundlatch: u8,
    sound_nmi_mask: u8,
}

impl WizSoundBus {
    fn new(variant: WizVariant, rom: Vec<u8>) -> Self {
        Self {
            variant,
            rom,
            ram: [0; 0x400],
            ay: [Ym2149::ay38910(), Ym2149::ay38910(), Ym2149::ay38910()],
            ay_addr: [0; 3],
            soundlatch: 0,
            sound_nmi_mask: 0,
        }
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        self.ay = [Ym2149::ay38910(), Ym2149::ay38910(), Ym2149::ay38910()];
        self.ay_addr = [0; 3];
        self.soundlatch = 0;
        self.sound_nmi_mask = 0;
    }

    #[inline]
    fn write_ay(&mut self, chip: usize, offset: u16, value: u8) {
        if (offset & 1) == 0 {
            self.ay_addr[chip] = value & 0x0F;
        } else {
            let reg = self.ay_addr[chip];
            self.ay[chip].write(reg, value);
        }
    }
}

impl Z80Bus for WizSoundBus {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let addr = address & 0x7FFF;
        match addr {
            0x0000..=0x1FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x2000..=0x23FF => self.ram[usize::from(addr - 0x2000)],
            0x3000 if self.variant.is_stinger_audio() => self.soundlatch,
            0x5000..=0x7FFF if self.variant.is_stinger_audio() => 0x00,
            0x7000 if !self.variant.is_stinger_audio() => self.soundlatch,
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let addr = address & 0x7FFF;
        match addr {
            0x2000..=0x23FF => self.ram[usize::from(addr - 0x2000)] = value,
            0x3000 if self.variant.is_stinger_audio() => self.sound_nmi_mask = value & 1,
            0x4000..=0x4001 if !self.variant.is_stinger_audio() => self.write_ay(2, addr, value),
            0x5000..=0x5001 => self.write_ay(0, addr, value),
            0x6000..=0x6001 => self.write_ay(1, addr, value),
            0x7000 if !self.variant.is_stinger_audio() => self.sound_nmi_mask = value & 1,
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

impl Stateful for WizSoundBus {
    fn state(&mut self, io: &mut StateIo) {
        self.ram.state(io);
        for chip in &mut self.ay {
            chip.state(io);
        }
        self.ay_addr.state(io);
        self.soundlatch.state(io);
        self.sound_nmi_mask.state(io);
    }
}

// ---------------------------------------------------------------------------
// Main Z80 bus and driver
// ---------------------------------------------------------------------------

struct WizMainBus {
    variant: WizVariant,
    main_rom: Vec<u8>,
    decrypted_opcodes: Option<Vec<u8>>,
    work_ram: [u8; 0x800],
    videoram: [[u8; 0x400]; 2],
    colorram: [[u8; 0x400]; 2],
    attrram: [[u8; 0x40]; 2],
    spriteram: [[u8; 0x20]; 2],
    flipx: u8,
    flipy: u8,
    bgcolor: u8,
    charbank: [u8; 2],
    palbank: [u8; 2],
    main_nmi_mask: u8,
    sprite_bank: u8,
    in0: u8,
    in1: u8,
    dsw0: u8,
    dsw1: u8,
    sound_bus: WizSoundBus,
    discrete: StingerDiscrete,
}

impl WizMainBus {
    fn wiz_protection_r(&self) -> u8 {
        match self.colorram[1][0] {
            0x35 => 0x25,
            0x8F => 0x1F,
            0xA0 => 0x00,
            other => other,
        }
    }

    fn kungfuta_protection_r(&self) -> u8 {
        match self.colorram[1][0] {
            0x3A => 0x0A,
            0x5A => 0xDA,
            0x7A => 0xFA,
            0xAA => 0x0A,
            0xBA => 0x0A,
            0xCA => 0xCA,
            0xFF => 0xFF,
            other => other,
        }
    }
}

impl Z80Bus for WizMainBus {
    fn fetch(&mut self, address: u16, _at: u64) -> u8 {
        if address < 0xC000 {
            if let Some(ref dec) = self.decrypted_opcodes {
                return dec.get(usize::from(address)).copied().unwrap_or(0xFF);
            }
            return self.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF);
        }
        self.read(address, _at)
    }

    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0xBFFF => self.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xC000..=0xC7FF => self.work_ram[usize::from(address - 0xC000)],
            0xD000..=0xD3FF => self.videoram[1][usize::from(address - 0xD000)],
            0xD400 if self.variant == WizVariant::Wiz => self.wiz_protection_r(),
            0xD400 if self.variant == WizVariant::Kungfuta => self.kungfuta_protection_r(),
            0xD400..=0xD7FF => self.colorram[1][usize::from(address - 0xD400)],
            0xD800..=0xD83F => self.attrram[1][usize::from(address - 0xD800)],
            0xD840..=0xD85F => self.spriteram[1][usize::from(address - 0xD840)],
            0xE000..=0xE3FF => self.videoram[0][usize::from(address - 0xE000)],
            0xE400..=0xE7FF => self.colorram[0][usize::from(address - 0xE400)],
            0xE800..=0xE83F => self.attrram[0][usize::from(address - 0xE800)],
            0xE840..=0xE85F => self.spriteram[0][usize::from(address - 0xE840)],
            0xF000 => self.dsw0,
            0xF008 => self.dsw1,
            0xF010 => self.in0,
            0xF018 => self.in1,
            0xF800 => 0xFF, // watchdog read
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xC000..=0xC7FF => self.work_ram[usize::from(address - 0xC000)] = value,
            0xD000..=0xD3FF => self.videoram[1][usize::from(address - 0xD000)] = value,
            0xD400..=0xD7FF => self.colorram[1][usize::from(address - 0xD400)] = value,
            0xD800..=0xD83F => self.attrram[1][usize::from(address - 0xD800)] = value,
            0xD840..=0xD85F => self.spriteram[1][usize::from(address - 0xD840)] = value,
            0xE000..=0xE3FF => self.videoram[0][usize::from(address - 0xE000)] = value,
            0xE400..=0xE7FF => self.colorram[0][usize::from(address - 0xE400)] = value,
            0xE800..=0xE83F => self.attrram[0][usize::from(address - 0xE800)] = value,
            0xE840..=0xE85F => self.spriteram[0][usize::from(address - 0xE840)] = value,
            0xF000 if self.variant == WizVariant::Wiz => self.sprite_bank = value & 1,
            0xF001 => self.main_nmi_mask = value & 1,
            0xF002..=0xF003 => self.palbank[usize::from(address & 1)] = value & 1,
            0xF004..=0xF005 => self.charbank[usize::from(address & 1)] = value & 1,
            0xF006 => self.flipx = value & 1,
            0xF007 => self.flipy = value & 1,
            0xF800 => self.sound_bus.soundlatch = value,
            0xF808 if self.variant.is_stinger_audio() => self.discrete.trigger_boom(),
            0xF80A if self.variant.is_stinger_audio() => self.discrete.trigger_shot(),
            0xF818 => self.bgcolor = value,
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

struct WizDriver {
    desc: &'static RomSetDesc,
    variant: WizVariant,
    main_cpu: Z80Cpu,
    sound_cpu: Z80Cpu,
    bus: WizMainBus,
    gfx_banks: Vec<Vec<u8>>,
    palette: [[u8; 4]; 256],
    fb: Framebuffer,
    mixer: AudioMixer,
    config: DriverConfig,
    main_cycle_rem: f64,
    snd_cycle_rem: f64,
    snd_sample_accum: u32,
    dc_prev_in: f32,
    dc_prev_out: f32,
    audio_buf: Vec<i16>,
    audio_sample_rem: f64,
}

impl WizDriver {
    fn compute_dsw(&self, service_active: bool) -> (u8, u8) {
        match self.variant {
            WizVariant::Stinger => {
                let dsw0 = if self.config.dip_a != 0 { self.config.dip_a } else { 0xEF };
                let mut dsw1 = if self.config.dip_b != 0 { self.config.dip_b } else { 0xAE };
                match self.config.difficulty {
                    Difficulty::Default => {}
                    Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => dsw1 &= !0x40,
                    Difficulty::Hard | Difficulty::Hardest => dsw1 |= 0x40,
                }
                (dsw0, dsw1)
            }
            WizVariant::Stinger2 => {
                let dsw0 = if self.config.dip_a != 0 { self.config.dip_a } else { 0xEF };
                let dsw1 = if self.config.dip_b != 0 { self.config.dip_b } else { 0xA0 };
                (dsw0, dsw1)
            }
            WizVariant::Scion => {
                let mut dsw0 = if self.config.dip_a != 0 { self.config.dip_a } else { 0x05 };
                match self.config.difficulty {
                    Difficulty::Default => {}
                    Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => dsw0 &= !0x02,
                    Difficulty::Hard | Difficulty::Hardest => dsw0 |= 0x02,
                }
                let dsw1 = if self.config.dip_b != 0 { self.config.dip_b } else { 0x00 };
                (dsw0, dsw1)
            }
            WizVariant::Kungfut | WizVariant::Kungfuta => {
                let dsw0 = if self.config.dip_a != 0 { self.config.dip_a } else { 0x20 };
                let mut dsw1 = if self.config.dip_b != 0 { self.config.dip_b } else { 0x0C };
                match self.config.difficulty {
                    Difficulty::Default => {}
                    Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => dsw1 &= !0x01,
                    Difficulty::Hard | Difficulty::Hardest => dsw1 |= 0x01,
                }
                (dsw0, dsw1)
            }
            WizVariant::Wiz => {
                let mut dsw0 = if self.config.dip_a != 0 { self.config.dip_a } else { 0x00 };
                if self.config.free_play {
                    dsw0 |= 0x80;
                }
                let mut dsw1 = if self.config.dip_b != 0 { self.config.dip_b } else { 0x10 };
                match self.config.difficulty {
                    Difficulty::Default => {}
                    Difficulty::Easiest | Difficulty::Easy => dsw1 &= !0x06,
                    Difficulty::Normal => dsw1 = (dsw1 & !0x06) | 0x02,
                    Difficulty::Hard => dsw1 = (dsw1 & !0x06) | 0x04,
                    Difficulty::Hardest => dsw1 |= 0x06,
                }
                if service_active {
                    dsw1 |= 0x80;
                }
                (dsw0, dsw1)
            }
        }
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut in0 = 0u8;
        let mut in1 = 0u8;

        match self.variant {
            WizVariant::Stinger | WizVariant::Stinger2 => {
                if p1.has(ArcadePad::COIN) {
                    in0 |= 0x01;
                }
                if p2.has(ArcadePad::BTN2) {
                    in0 |= 0x02;
                }
                if p1.has(ArcadePad::BTN2) {
                    in0 |= 0x04;
                }
                if p2.has(ArcadePad::START) {
                    in0 |= 0x08;
                }
                if p1.has(ArcadePad::START) {
                    in0 |= 0x10;
                }
                if p2.has(ArcadePad::COIN) {
                    in0 |= 0x20;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 |= 0x40;
                }
                if p2.has(ArcadePad::BTN1) {
                    in0 |= 0x80;
                }

                if p1.has(ArcadePad::RIGHT) {
                    in1 |= 0x01;
                }
                if p1.has(ArcadePad::LEFT) {
                    in1 |= 0x02;
                }
                if p2.has(ArcadePad::LEFT) {
                    in1 |= 0x04;
                }
                if p2.has(ArcadePad::RIGHT) {
                    in1 |= 0x08;
                }
                if p1.has(ArcadePad::UP) {
                    in1 |= 0x10;
                }
                if p1.has(ArcadePad::DOWN) {
                    in1 |= 0x20;
                }
                if p2.has(ArcadePad::UP) {
                    in1 |= 0x40;
                }
                if p2.has(ArcadePad::DOWN) {
                    in1 |= 0x80;
                }
            }
            WizVariant::Scion => {
                if p1.has(ArcadePad::COIN) {
                    in0 |= 0x01;
                }
                if p2.has(ArcadePad::BTN2) {
                    in0 |= 0x02;
                }
                if p1.has(ArcadePad::BTN2) {
                    in0 |= 0x04;
                }
                if p2.has(ArcadePad::START) {
                    in0 |= 0x08;
                }
                if p1.has(ArcadePad::START) {
                    in0 |= 0x10;
                }
                if p2.has(ArcadePad::COIN) {
                    in0 |= 0x20;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 |= 0x40;
                }
                if p2.has(ArcadePad::BTN1) {
                    in0 |= 0x80;
                }

                if p1.has(ArcadePad::RIGHT) {
                    in1 |= 0x01;
                }
                if p1.has(ArcadePad::LEFT) {
                    in1 |= 0x02;
                }
                if p2.has(ArcadePad::RIGHT) {
                    in1 |= 0x04;
                }
                if p2.has(ArcadePad::DOWN) {
                    in1 |= 0x08;
                }
                if p1.has(ArcadePad::UP) {
                    in1 |= 0x10;
                }
                if p1.has(ArcadePad::DOWN) {
                    in1 |= 0x20;
                }
                if p2.has(ArcadePad::LEFT) {
                    in1 |= 0x40;
                }
                if p2.has(ArcadePad::UP) {
                    in1 |= 0x80;
                }
            }
            WizVariant::Kungfut | WizVariant::Kungfuta => {
                if p1.has(ArcadePad::COIN) {
                    in0 |= 0x01;
                }
                if p2.has(ArcadePad::BTN2) {
                    in0 |= 0x02;
                }
                if p1.has(ArcadePad::BTN2) {
                    in0 |= 0x04;
                }
                if p2.has(ArcadePad::START) {
                    in0 |= 0x08;
                }
                if p1.has(ArcadePad::START) {
                    in0 |= 0x10;
                }
                if p2.has(ArcadePad::COIN) {
                    in0 |= 0x20;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 |= 0x40;
                }
                if p2.has(ArcadePad::BTN1) {
                    in0 |= 0x80;
                }

                if p1.has(ArcadePad::RIGHT) {
                    in1 |= 0x01;
                }
                if p1.has(ArcadePad::LEFT) {
                    in1 |= 0x02;
                }
                if p2.has(ArcadePad::RIGHT) {
                    in1 |= 0x04;
                }
                if p1.has(ArcadePad::BTN3) || p2.has(ArcadePad::BTN3) {
                    in1 |= 0x10;
                }
                if p2.has(ArcadePad::LEFT) {
                    in1 |= 0x40;
                }
            }
            WizVariant::Wiz => {
                if p1.has(ArcadePad::COIN) {
                    in0 |= 0x01;
                }
                if p2.has(ArcadePad::BTN1) {
                    in0 |= 0x02;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 |= 0x04;
                }
                if p2.has(ArcadePad::START) {
                    in0 |= 0x08;
                }
                if p1.has(ArcadePad::START) {
                    in0 |= 0x10;
                }
                if p2.has(ArcadePad::COIN) {
                    in0 |= 0x20;
                }
                if p1.has(ArcadePad::BTN2) {
                    in0 |= 0x40;
                }
                if p2.has(ArcadePad::BTN2) {
                    in0 |= 0x80;
                }

                if p1.has(ArcadePad::RIGHT) {
                    in1 |= 0x01;
                }
                if p1.has(ArcadePad::LEFT) {
                    in1 |= 0x02;
                }
                if p1.has(ArcadePad::UP) {
                    in1 |= 0x04;
                }
                if p1.has(ArcadePad::DOWN) {
                    in1 |= 0x08;
                }
                if p2.has(ArcadePad::RIGHT) {
                    in1 |= 0x10;
                }
                if p2.has(ArcadePad::LEFT) {
                    in1 |= 0x20;
                }
                if p2.has(ArcadePad::UP) {
                    in1 |= 0x40;
                }
                if p2.has(ArcadePad::DOWN) {
                    in1 |= 0x80;
                }
            }
        }

        let service = input.service_active || p1.has(ArcadePad::TEST) || p1.has(ArcadePad::SERVICE);
        let (dsw0, dsw1) = self.compute_dsw(service);

        self.bus.in0 = in0;
        self.bus.in1 = in1;
        self.bus.dsw0 = dsw0;
        self.bus.dsw1 = dsw1;
    }

    fn step_sound(&mut self, mut cycles: u32, render_audio: bool) {
        let is_stinger = self.variant.is_stinger_audio();
        while cycles > 0 {
            let slice = cycles.min(SND_CYCLES_PER_SAMPLE);
            cycles -= slice;

            let start = self.sound_cpu.cycles();
            let target = start.saturating_add(u64::from(slice));
            self.sound_cpu.run(&mut self.bus.sound_bus, target);
            let elapsed = self.sound_cpu.cycles().saturating_sub(start) as u32;

            // AY clock is exactly half of sound Z80 clock (1.536 MHz vs 3.072 MHz).
            let total = self.snd_sample_accum + elapsed;
            let samples = total / SND_CYCLES_PER_SAMPLE;
            self.snd_sample_accum = total % SND_CYCLES_PER_SAMPLE;

            for _ in 0..samples {
                let ay_clks = AY_CLOCKS_PER_SAMPLE;
                self.bus.sound_bus.ay[0].clock_many(ay_clks);
                self.bus.sound_bus.ay[1].clock_many(ay_clks);
                if !is_stinger {
                    self.bus.sound_bus.ay[2].clock_many(ay_clks);
                }

                let disc = if is_stinger { self.bus.discrete.step_sample() } else { 0.0 };

                if render_audio {
                    let ay_sum = self.bus.sound_bus.ay[0].output()
                        + self.bus.sound_bus.ay[1].output()
                        + if is_stinger { 0.0 } else { self.bus.sound_bus.ay[2].output() };
                    let filtered = ay_sum - self.dc_prev_in + 0.996 * self.dc_prev_out;
                    self.dc_prev_in = ay_sum;
                    self.dc_prev_out = filtered;

                    let mixed =
                        (filtered * 3200.0 + disc * 12000.0).clamp(-32768.0, 32767.0) as i16;
                    self.audio_buf.push(mixed);
                }
            }
        }
    }

    fn draw_tiles(&mut self, layer: usize, charbank: usize, colortype: bool) {
        let tiles = match self.gfx_banks.get(charbank) {
            Some(t) => t,
            None => return,
        };
        let palbank =
            (usize::from(self.bus.palbank[1]) << 4) | (usize::from(self.bus.palbank[0]) << 3);
        let flipx = self.bus.flipx != 0;
        let flipy = self.bus.flipy != 0;
        let vis_x0 = self.variant.vis_x0();
        let fb_w = self.fb.width() as i32;
        let fb_h = self.fb.height() as i32;

        for offs in (0..0x400usize).rev() {
            let code = usize::from(self.bus.videoram[layer][offs]);
            let sx_raw = offs & 0x1F;
            let sy_raw = offs >> 5;
            let mut color = usize::from(self.bus.attrram[layer][(sx_raw << 1) | 1] & 7);
            if colortype {
                color = if layer != 0 {
                    usize::from(self.bus.colorram[layer][offs] & 7)
                } else {
                    (color & 4) | (code & 3)
                };
            }

            let mut scroll = ((8 * sy_raw + 256
                - usize::from(self.bus.attrram[layer][sx_raw << 1]))
                & 0xFF) as i32;
            if flipy {
                scroll = (248 - scroll) & 0xFF;
            }
            let sx_tile = if flipx { 31 - sx_raw } else { sx_raw } as i32;

            blit_tile_clipped(
                &mut self.fb,
                tiles,
                8,
                8,
                code,
                sx_tile * 8 - vis_x0,
                scroll - VIS_Y0,
                flipx,
                flipy,
                (palbank | color) * 8,
                &self.palette,
                0,
                0,
                0,
                fb_w,
                fb_h,
            );
        }
    }

    fn draw_sprites(&mut self, set: usize, charbank: usize, clip_x0: i32, clip_x1: i32) {
        let sprites = match self.gfx_banks.get(charbank) {
            Some(s) => s,
            None => return,
        };
        let palbank =
            (usize::from(self.bus.palbank[1]) << 4) | (usize::from(self.bus.palbank[0]) << 3);
        let flipx = self.bus.flipx != 0;
        let flipy = self.bus.flipy != 0;
        let vis_x0 = self.variant.vis_x0();
        let fb_h = self.fb.height() as i32;

        for offs in (0..0x20usize).step_by(4).rev() {
            let code = usize::from(self.bus.spriteram[set][offs + 1]);
            let mut sx = i32::from(self.bus.spriteram[set][offs + 3]);
            let mut sy = i32::from(self.bus.spriteram[set][offs]);
            let color = usize::from(self.bus.spriteram[set][offs + 2] & 7);

            if sx == 0 || sy == 0 {
                continue;
            }

            if set == 0 && offs <= 8 {
                sy += if flipy { 1 } else { -1 };
            }

            if flipx {
                sx = 240 - sx;
            }
            if !flipy {
                sy = 240 - sy;
            }

            blit_tile_clipped(
                &mut self.fb,
                sprites,
                16,
                16,
                code,
                sx - vis_x0,
                sy - VIS_Y0,
                flipx,
                flipy,
                (palbank | color) * 8,
                &self.palette,
                0,
                clip_x0,
                0,
                clip_x1,
                fb_h,
            );
        }
    }

    fn render_video(&mut self) {
        let bg_rgba = self.palette[usize::from(self.bus.bgcolor)];
        self.fb.clear(bg_rgba);
        let fb_w = self.fb.width() as i32;

        match self.variant {
            WizVariant::Wiz => {
                let c0 = 2
                    + ((usize::from(self.bus.charbank[0]) << 1)
                        | usize::from(self.bus.charbank[1]));
                let c1 = usize::from(self.bus.charbank[1]);
                self.draw_tiles(0, c0, true);
                self.draw_tiles(1, c1, true);
                let (cx0, cx1) = if self.bus.flipx != 0 { (0, 30 * 8) } else { (2 * 8, 32 * 8) };
                self.draw_sprites(1, 6, cx0, cx1);
                let sb = usize::from(self.bus.sprite_bank & 1);
                self.draw_sprites(0, 7 + sb, cx0, cx1);
            }
            WizVariant::Kungfut | WizVariant::Kungfuta => {
                let c0 = 2 + usize::from(self.bus.charbank[0]);
                let c1 = usize::from(self.bus.charbank[1]);
                self.draw_tiles(0, c0, true);
                self.draw_tiles(1, c1, true);
                self.draw_sprites(1, 4, 0, fb_w);
                self.draw_sprites(0, 5, 0, fb_w);
            }
            WizVariant::Stinger | WizVariant::Stinger2 | WizVariant::Scion => {
                let c0 = 2 + usize::from(self.bus.charbank[0]);
                let c1 = usize::from(self.bus.charbank[1]);
                self.draw_tiles(0, c0, false);
                self.draw_tiles(1, c1, false);
                self.draw_sprites(1, 4, 0, fb_w);
                self.draw_sprites(0, 5, 0, fb_w);
            }
        }
    }
}

impl ArcadeDriver for WizDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.variant.is_stinger_audio() {
            format!(
                "2x Z80 @ 3.072 MHz, 2x AY-3-8910 @ 1.536 MHz + discrete SFX, {}x{} @ 60 Hz",
                self.desc.screen.width, self.desc.screen.height
            )
        } else {
            format!(
                "2x Z80 @ 3.072 MHz, 3x AY-3-8910 @ 1.536 MHz, {}x{} @ 60 Hz",
                self.desc.screen.width, self.desc.screen.height
            )
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.audio_buf.clear();

        let speed_scale = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        // 60 Hz frames start at VBLANK, with `/NMI` when unmasked (`vblank_interrupt`); none at
        // power on. The sound NMI runs at 240 Hz from power on.
        let frame_cycles = (Z80_CLOCK_HZ as f64 * speed_scale / REFRESH_HZ).round() as i64;
        let (start, _) = crate::frame::bounds(self.main_cpu.cycles(), frame_cycles as u64);
        let snd_per_line = (Z80_CLOCK_HZ as f64) / (REFRESH_HZ * TOTAL_SCANLINES as f64);

        for line in 0..TOTAL_SCANLINES {
            if line == 0 && start >= 0 && (self.bus.main_nmi_mask & 1) != 0 {
                self.main_cpu.nmi();
            }
            if (line & 63) == 0
                && (line != 0 || start >= 0)
                && (self.bus.sound_bus.sound_nmi_mask & 1) != 0
            {
                self.sound_cpu.nmi();
            }

            let target = (start + frame_cycles * (line as i64 + 1) / TOTAL_SCANLINES as i64) as u64;
            crate::trace::run_z80(&mut self.main_cpu, &mut self.bus, target);

            self.snd_cycle_rem += snd_per_line;
            let snd_steps = self.snd_cycle_rem as u32;
            self.snd_cycle_rem -= f64::from(snd_steps);
            if snd_steps > 0 {
                self.step_sound(snd_steps, render_audio);
            }
        }

        if render_video {
            self.render_video();
        }

        self.audio_sample_rem += f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ;
        let out_frames = self.audio_sample_rem as usize;
        self.audio_sample_rem -= out_frames as f64;
        self.mixer.begin_frame(out_frames);
        if render_audio && !self.audio_buf.is_empty() {
            self.mixer.mix_resampled_mono(&self.audio_buf, 224);
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.sound_cpu.reset();
        self.bus.work_ram.fill(0);
        for i in 0..2 {
            self.bus.videoram[i].fill(0);
            self.bus.colorram[i].fill(0);
            self.bus.attrram[i].fill(0);
            self.bus.spriteram[i].fill(0);
        }
        self.bus.flipx = 0;
        self.bus.flipy = 0;
        self.bus.bgcolor = 0;
        self.bus.charbank = [0; 2];
        self.bus.palbank = [0; 2];
        self.bus.main_nmi_mask = 0;
        self.bus.sprite_bank = 0;
        self.bus.sound_bus.reset();
        self.bus.discrete.reset();
        self.main_cycle_rem = 0.0;
        self.snd_cycle_rem = 0.0;
        self.snd_sample_accum = 0;
        self.dc_prev_in = 0.0;
        self.dc_prev_out = 0.0;
        self.audio_buf.clear();
        self.audio_sample_rem = 0.0;
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"WIZS", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            self.bus.work_ram.state(io);
            for i in 0..2 {
                self.bus.videoram[i].state(io);
                self.bus.colorram[i].state(io);
                self.bus.attrram[i].state(io);
                self.bus.spriteram[i].state(io);
            }
            self.bus.flipx.state(io);
            self.bus.flipy.state(io);
            self.bus.bgcolor.state(io);
            self.bus.charbank.state(io);
            self.bus.palbank.state(io);
            self.bus.main_nmi_mask.state(io);
            self.bus.sprite_bank.state(io);
            self.bus.in0.state(io);
            self.bus.in1.state(io);
            self.bus.dsw0.state(io);
            self.bus.dsw1.state(io);
            self.bus.sound_bus.state(io);
            self.bus.discrete.state(io);
            self.main_cycle_rem.state(io);
            self.snd_cycle_rem.state(io);
            self.snd_sample_accum.state(io);
            self.dc_prev_in.state(io);
            self.dc_prev_out.state(io);
            self.audio_sample_rem.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.bus.work_ram)
    }
}

fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let variant = WizVariant::from_shortname(rom_set.desc.shortname);
    let main_rom = rom_set.require_region("maincpu")?.to_vec();
    let sound_rom = rom_set.require_region("audiocpu")?.to_vec();
    let gfx1_raw = rom_set.require_region("gfx1")?;
    let gfx2_raw = rom_set.require_region("gfx2")?;
    let proms = rom_set.require_region("proms")?;

    let decrypted_opcodes = if variant.has_stinger_encryption() {
        Some(decrypt_stinger_opcodes(&main_rom))
    } else {
        None
    };

    let gfx_banks = if variant == WizVariant::Wiz {
        let gfx2 = rearrange_wiz_gfx2(gfx2_raw);
        vec![
            decode_char_bank(gfx1_raw, 0x0000),
            decode_char_bank(gfx1_raw, 0x0800),
            decode_char_bank(&gfx2, 0x6000),
            decode_char_bank(&gfx2, 0x0000),
            decode_char_bank(&gfx2, 0x0800),
            decode_char_bank(&gfx2, 0x6800),
            decode_sprite_bank(gfx1_raw, 0x0000),
            decode_sprite_bank(&gfx2, 0x0000),
            decode_sprite_bank(&gfx2, 0x6000),
        ]
    } else {
        vec![
            decode_char_bank(gfx1_raw, 0x0000),
            decode_char_bank(gfx1_raw, 0x0800),
            decode_char_bank(gfx2_raw, 0x0000),
            decode_char_bank(gfx2_raw, 0x0800),
            decode_sprite_bank(gfx1_raw, 0x0000),
            decode_sprite_bank(gfx2_raw, 0x0000),
        ]
    };

    let palette = build_palette(proms);
    let screen_w = rom_set.desc.screen.width;
    let screen_h = rom_set.desc.screen.height;

    let mut driver = WizDriver {
        desc: rom_set.desc,
        variant,
        main_cpu: crate::z80::power_on(),
        sound_cpu: crate::z80::power_on(),
        bus: WizMainBus {
            variant,
            main_rom,
            decrypted_opcodes,
            work_ram: [0; 0x800],
            videoram: [[0; 0x400]; 2],
            colorram: [[0; 0x400]; 2],
            attrram: [[0; 0x40]; 2],
            spriteram: [[0; 0x20]; 2],
            flipx: 0,
            flipy: 0,
            bgcolor: 0,
            charbank: [0; 2],
            palbank: [0; 2],
            main_nmi_mask: 0,
            sprite_bank: 0,
            in0: 0,
            in1: 0,
            dsw0: 0,
            dsw1: 0,
            sound_bus: WizSoundBus::new(variant, sound_rom),
            discrete: StingerDiscrete::new(),
        },
        gfx_banks,
        palette,
        fb: Framebuffer::new(screen_w, screen_h),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        config: *config,
        main_cycle_rem: 0.0,
        snd_cycle_rem: 0.0,
        snd_sample_accum: 0,
        dc_prev_in: 0.0,
        dc_prev_out: 0.0,
        audio_buf: Vec::with_capacity(1024),
        audio_sample_rem: 0.0,
    };
    driver.reset();
    Ok(Box::new(driver))
}
