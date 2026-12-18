//! Midway X-Unit (`midxunit`) arcade board driver: Revolution X.
//!
//! Hardware summary (from audited MAME `mame0289`: `src/mame/williams/midxunit.cpp`,
//! `src/mame/williams/midtunit_v.cpp`, `src/mame/williams/midwayic.cpp`,
//! `src/mame/shared/dcs.cpp`, `src/devices/machine/adc0844.cpp`, all `BSD-3-Clause`):
//! - Main CPU: TI TMS34020 @ 40 MHz (`Model::Tms34020`), `INT1` = DMA2 done, `INT2` = DCS UART RX.
//! - Video: Midway X-Unit DMA2 blitter + 1 MiB local VRAM + 32768-entry xRGB555 palette,
//!   `400 x 254` visible @ `54.7068 Hz` (`8 MHz / (506 * 289)`).
//! - Sound: Midway DCS (`Dcs2kUart`, ADSP-2105 @ 10 MHz) bridged via SCC2691 UART with
//!   self-test loopback mode (`0x66`).
//! - Security: Microchip PIC16C57 (`419_revolution-x_u444.u444`) via [`MidwaySerialPic`].
//! - Controls: 3-player optical light guns via ADC0848 (`AN0..AN5`) + Start/Coin/Trigger/Bomb,
//!   mapped to pointer + analog sticks + triggers/face buttons on modern gamepads.
//! - NVRAM: 8 KiB battery-backed CMOS RAM (`0xA044_0000..=0xA047_FFFF`).

#![forbid(unsafe_code)]

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_tms34010::{Bus as TmsBus, Tms34010};

use super::dcs::{DCS_CLOCK_HZ, DcsBoard, DcsVariant};
use super::dma2::{
    Dma2Variant, MidwayDma2, tms_begin_scanline, tms_display_params, tms_end_scanline,
};
use super::midway_pic::{MidwaySerialPic, PicWiring};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Midway X-Unit hardware.
pub const DRIVER_ID: &str = "midxunit";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Midway X-Unit";

const SCREEN_W: u32 = 400;
const SCREEN_H: u32 = 254;
const VIS_MIN_X: usize = 101;
const VIS_MIN_Y: u16 = 20;
const VIS_MAX_Y: u16 = 274;
const TOTAL_LINES: u16 = 289;
const REFRESH_HZ: f64 = 8_000_000.0 / (506.0 * 289.0); // 54.70684 Hz

const TMS_CLOCK_HZ: u32 = 40_000_000;
const TMS_STATE_HZ: u32 = TMS_CLOCK_HZ / 4; // TMS34020 divides master clock by 4
const TMS_CYCLES_PER_LINE: u32 = ((TMS_STATE_HZ as f64) / (REFRESH_HZ * TOTAL_LINES as f64)) as u32;
const DCS_CYCLES_PER_LINE: u32 = ((DCS_CLOCK_HZ as f64) / (REFRESH_HZ * TOTAL_LINES as f64)) as u32;
const PIC_CLOCK_HZ: u64 = 625_000 / 4; // Fosc / 4 instruction cycles
const PIC_CYCLES_PER_LINE: u64 = ((PIC_CLOCK_HZ as f64) / (REFRESH_HZ * TOTAL_LINES as f64)) as u64;

const DRAM_WORDS: usize = 0x10_0000; // 2 MiB (0x2000_0000..=0x20FF_FFFF bits)
const CMOS_BYTES: usize = 0x2000; // 8 KiB

const MIDXUNIT_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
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
// ROM Set Manifests (1 Parent + 2 Clones = 3 Sets)
// ---------------------------------------------------------------------------

static REVX_MAIN: [RomEntry; 4] = [
    rom("revx_l2.0_u51.u51", 0x00000, 0x80000, 0x2C99_6003, RomFlags::SKIP_3),
    rom("revx_l2.0_u52.u52", 0x00001, 0x80000, 0xF1D4_D6FB, RomFlags::SKIP_3),
    rom("revx_l2.0_u53.u53", 0x00002, 0x80000, 0x59CA_7084, RomFlags::SKIP_3),
    rom("revx_l2.0_u54.u54", 0x00003, 0x80000, 0x4F57_7DD9, RomFlags::SKIP_3),
];

static REVX1_MAIN: [RomEntry; 4] = [
    rom("l1_revolution_x_game_rom_u51.u51", 0x00000, 0x80000, 0x9960_AC7C, RomFlags::SKIP_3),
    rom("l1_revolution_x_game_rom_u52.u52", 0x00001, 0x80000, 0xFBF5_5510, RomFlags::SKIP_3),
    rom("l1_revolution_x_game_rom_u53.u53", 0x00002, 0x80000, 0xA045_B265, RomFlags::SKIP_3),
    rom("l1_revolution_x_game_rom_u54.u54", 0x00003, 0x80000, 0x2447_1269, RomFlags::SKIP_3),
];

static REVXP5_MAIN: [RomEntry; 4] = [
    rom("p5_revolution_x_game_rom_u51.u51", 0x00000, 0x80000, 0xF387_7EEE, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u52.u52", 0x00001, 0x80000, 0x199A_54D8, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u53.u53", 0x00002, 0x80000, 0xFCFC_F72A, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u54.u54", 0x00003, 0x80000, 0xFD68_4C31, RomFlags::SKIP_3),
];

static REVX_DCS: [RomEntry; 8] = [
    rom("l1_revolution_x_sound_rom_u2.u2", 0x000000, 0x80000, 0xD2ED_9F5E, RomFlags::SKIP_1),
    rom("l1_revolution_x_sound_rom_u3.u3", 0x200000, 0x80000, 0xAF8F_253B, RomFlags::SKIP_1),
    rom("l1_revolution_x_sound_rom_u4.u4", 0x400000, 0x80000, 0x3CCC_E59C, RomFlags::SKIP_1),
    rom("l1_revolution_x_sound_rom_u5.u5", 0x600000, 0x80000, 0xA043_8006, RomFlags::SKIP_1),
    rom("l1_revolution_x_sound_rom_u6.u6", 0x800000, 0x80000, 0xB7B3_4F60, RomFlags::SKIP_1),
    rom("l1_revolution_x_sound_rom_u7.u7", 0xA00000, 0x80000, 0x6795_FD88, RomFlags::SKIP_1),
    rom("l1_revolution_x_sound_rom_u8.u8", 0xC00000, 0x80000, 0x793A_7EB5, RomFlags::SKIP_1),
    rom("l1_revolution_x_sound_rom_u9.u9", 0xE00000, 0x80000, 0x14DD_BEA1, RomFlags::SKIP_1),
];

static REVXP5_DCS: [RomEntry; 8] = [
    rom("p5_revolution_x_sound_rom_u2.u2", 0x000000, 0x80000, 0x4ED9_E803, RomFlags::SKIP_1),
    rom("l1_revolution_x_sound_rom_u3.u3", 0x200000, 0x80000, 0xAF8F_253B, RomFlags::SKIP_1),
    rom("l1_revolution_x_sound_rom_u4.u4", 0x400000, 0x80000, 0x3CCC_E59C, RomFlags::SKIP_1),
    rom("l1_revolution_x_sound_rom_u5.u5", 0x600000, 0x80000, 0xA043_8006, RomFlags::SKIP_1),
    rom("l1_revolution_x_sound_rom_u6.u6", 0x800000, 0x80000, 0xB7B3_4F60, RomFlags::SKIP_1),
    rom("l1_revolution_x_sound_rom_u7.u7", 0xA00000, 0x80000, 0x6795_FD88, RomFlags::SKIP_1),
    rom("l1_revolution_x_sound_rom_u8.u8", 0xC00000, 0x80000, 0x793A_7EB5, RomFlags::SKIP_1),
    rom("l1_revolution_x_sound_rom_u9.u9", 0xE00000, 0x80000, 0x14DD_BEA1, RomFlags::SKIP_1),
];

static REVX_PIC: [RomEntry; 1] =
    [rom("419_revolution-x_u444.u444", 0x0000, 0x2000, 0x7DF5_7330, RomFlags::NONE)];

static REVX_VIDEO: [RomEntry; 32] = [
    rom("p5_revolution_x_game_rom_u120.u120", 0x0000000, 0x80000, 0x523A_F1F0, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u121.u121", 0x0000001, 0x80000, 0x7820_1D93, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u122.u122", 0x0000002, 0x80000, 0x2CF3_6144, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u123.u123", 0x0000003, 0x80000, 0x6912_E1FB, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u110.u110", 0x0200000, 0x80000, 0xE3F7_F0AF, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u111.u111", 0x0200001, 0x80000, 0x49FE_1A69, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u112.u112", 0x0200002, 0x80000, 0x7E3B_A175, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u113.u113", 0x0200003, 0x80000, 0xC081_7583, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u101.u101", 0x0400000, 0x80000, 0x5A08_272A, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u102.u102", 0x0400001, 0x80000, 0x11D5_67D2, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u103.u103", 0x0400002, 0x80000, 0xD338_E63B, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u104.u104", 0x0400003, 0x80000, 0xF7B7_01EE, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u91.u91", 0x0600000, 0x80000, 0x52A6_3713, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u92.u92", 0x0600001, 0x80000, 0xFAE3_621B, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u93.u93", 0x0600002, 0x80000, 0x7065_CF95, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u94.u94", 0x0600003, 0x80000, 0x600D_5B98, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u81.u81", 0x0800000, 0x80000, 0x729E_ACB1, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u82.u82", 0x0800001, 0x80000, 0x19AC_B904, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u83.u83", 0x0800002, 0x80000, 0x0E22_3456, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u84.u84", 0x0800003, 0x80000, 0xD3DE_0192, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u71.u71", 0x0A00000, 0x80000, 0x2B29_FDDB, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u72.u72", 0x0A00001, 0x80000, 0x2680_281B, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u73.u73", 0x0A00002, 0x80000, 0x420B_DE4D, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u74.u74", 0x0A00003, 0x80000, 0x2662_7410, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u63.u63", 0x0C00000, 0x80000, 0x3066_E3F3, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u64.u64", 0x0C00001, 0x80000, 0xC33F_5309, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u65.u65", 0x0C00002, 0x80000, 0x6EEE_3E71, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u66.u66", 0x0C00003, 0x80000, 0xB43D_6FFF, RomFlags::SKIP_3),
    rom("revx_l2.0_u51.u51", 0x0E00000, 0x80000, 0x2C99_6003, RomFlags::SKIP_3),
    rom("revx_l2.0_u52.u52", 0x0E00001, 0x80000, 0xF1D4_D6FB, RomFlags::SKIP_3),
    rom("revx_l2.0_u53.u53", 0x0E00002, 0x80000, 0x59CA_7084, RomFlags::SKIP_3),
    rom("revx_l2.0_u54.u54", 0x0E00003, 0x80000, 0x4F57_7DD9, RomFlags::SKIP_3),
];

static REVX1_VIDEO: [RomEntry; 32] = [
    rom("p5_revolution_x_game_rom_u120.u120", 0x0000000, 0x80000, 0x523A_F1F0, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u121.u121", 0x0000001, 0x80000, 0x7820_1D93, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u122.u122", 0x0000002, 0x80000, 0x2CF3_6144, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u123.u123", 0x0000003, 0x80000, 0x6912_E1FB, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u110.u110", 0x0200000, 0x80000, 0xE3F7_F0AF, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u111.u111", 0x0200001, 0x80000, 0x49FE_1A69, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u112.u112", 0x0200002, 0x80000, 0x7E3B_A175, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u113.u113", 0x0200003, 0x80000, 0xC081_7583, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u101.u101", 0x0400000, 0x80000, 0x5A08_272A, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u102.u102", 0x0400001, 0x80000, 0x11D5_67D2, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u103.u103", 0x0400002, 0x80000, 0xD338_E63B, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u104.u104", 0x0400003, 0x80000, 0xF7B7_01EE, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u91.u91", 0x0600000, 0x80000, 0x52A6_3713, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u92.u92", 0x0600001, 0x80000, 0xFAE3_621B, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u93.u93", 0x0600002, 0x80000, 0x7065_CF95, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u94.u94", 0x0600003, 0x80000, 0x600D_5B98, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u81.u81", 0x0800000, 0x80000, 0x729E_ACB1, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u82.u82", 0x0800001, 0x80000, 0x19AC_B904, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u83.u83", 0x0800002, 0x80000, 0x0E22_3456, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u84.u84", 0x0800003, 0x80000, 0xD3DE_0192, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u71.u71", 0x0A00000, 0x80000, 0x2B29_FDDB, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u72.u72", 0x0A00001, 0x80000, 0x2680_281B, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u73.u73", 0x0A00002, 0x80000, 0x420B_DE4D, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u74.u74", 0x0A00003, 0x80000, 0x2662_7410, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u63.u63", 0x0C00000, 0x80000, 0x3066_E3F3, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u64.u64", 0x0C00001, 0x80000, 0xC33F_5309, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u65.u65", 0x0C00002, 0x80000, 0x6EEE_3E71, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u66.u66", 0x0C00003, 0x80000, 0xB43D_6FFF, RomFlags::SKIP_3),
    rom("l1_revolution_x_game_rom_u51.u51", 0x0E00000, 0x80000, 0x9960_AC7C, RomFlags::SKIP_3),
    rom("l1_revolution_x_game_rom_u52.u52", 0x0E00001, 0x80000, 0xFBF5_5510, RomFlags::SKIP_3),
    rom("l1_revolution_x_game_rom_u53.u53", 0x0E00002, 0x80000, 0xA045_B265, RomFlags::SKIP_3),
    rom("l1_revolution_x_game_rom_u54.u54", 0x0E00003, 0x80000, 0x2447_1269, RomFlags::SKIP_3),
];

static REVXP5_VIDEO: [RomEntry; 32] = [
    rom("p5_revolution_x_game_rom_u120.u120", 0x0000000, 0x80000, 0x523A_F1F0, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u121.u121", 0x0000001, 0x80000, 0x7820_1D93, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u122.u122", 0x0000002, 0x80000, 0x2CF3_6144, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u123.u123", 0x0000003, 0x80000, 0x6912_E1FB, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u110.u110", 0x0200000, 0x80000, 0xE3F7_F0AF, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u111.u111", 0x0200001, 0x80000, 0x49FE_1A69, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u112.u112", 0x0200002, 0x80000, 0x7E3B_A175, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u113.u113", 0x0200003, 0x80000, 0xC081_7583, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u101.u101", 0x0400000, 0x80000, 0x5A08_272A, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u102.u102", 0x0400001, 0x80000, 0x11D5_67D2, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u103.u103", 0x0400002, 0x80000, 0xD338_E63B, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u104.u104", 0x0400003, 0x80000, 0xF7B7_01EE, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u91.u91", 0x0600000, 0x80000, 0x52A6_3713, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u92.u92", 0x0600001, 0x80000, 0xFAE3_621B, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u93.u93", 0x0600002, 0x80000, 0x7065_CF95, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u94.u94", 0x0600003, 0x80000, 0x600D_5B98, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u81.u81", 0x0800000, 0x80000, 0x729E_ACB1, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u82.u82", 0x0800001, 0x80000, 0x19AC_B904, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u83.u83", 0x0800002, 0x80000, 0x0E22_3456, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u84.u84", 0x0800003, 0x80000, 0xD3DE_0192, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u71.u71", 0x0A00000, 0x80000, 0x2B29_FDDB, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u72.u72", 0x0A00001, 0x80000, 0x2680_281B, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u73.u73", 0x0A00002, 0x80000, 0x420B_DE4D, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u74.u74", 0x0A00003, 0x80000, 0x2662_7410, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u63.u63", 0x0C00000, 0x80000, 0x3066_E3F3, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u64.u64", 0x0C00001, 0x80000, 0xC33F_5309, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u65.u65", 0x0C00002, 0x80000, 0x6EEE_3E71, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u66.u66", 0x0C00003, 0x80000, 0xB43D_6FFF, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u51.u51", 0x0E00000, 0x80000, 0xF387_7EEE, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u52.u52", 0x0E00001, 0x80000, 0x199A_54D8, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u53.u53", 0x0E00002, 0x80000, 0xFCFC_F72A, RomFlags::SKIP_3),
    rom("p5_revolution_x_game_rom_u54.u54", 0x0E00003, 0x80000, 0xFD68_4C31, RomFlags::SKIP_3),
];

static REVX_PLDS: [RomEntry; 3] = [
    rom("a-17722.u1", 0x000, 0x117, 0x054D_E7A3, RomFlags::NONE),
    rom("a-17721.u955", 0x200, 0x117, 0x033F_E902, RomFlags::NONE),
    rom("snd-gal16v8a.u17", 0x400, 0x117, 0, RomFlags::NO_DUMP),
];

static REVX_REGIONS: [RomRegionDesc; 5] = [
    RomRegionDesc { name: "maincpu", total_size: 0x20_0000, fill_byte: 0, entries: &REVX_MAIN },
    RomRegionDesc { name: "dcs", total_size: 0x100_0000, fill_byte: 0xFF, entries: &REVX_DCS },
    RomRegionDesc { name: "pic", total_size: 0x2000, fill_byte: 0, entries: &REVX_PIC },
    RomRegionDesc { name: "video", total_size: 0x100_0000, fill_byte: 0, entries: &REVX_VIDEO },
    RomRegionDesc { name: "plds", total_size: 0x600, fill_byte: 0, entries: &REVX_PLDS },
];

static REVX1_REGIONS: [RomRegionDesc; 5] = [
    RomRegionDesc { name: "maincpu", total_size: 0x20_0000, fill_byte: 0, entries: &REVX1_MAIN },
    RomRegionDesc { name: "dcs", total_size: 0x100_0000, fill_byte: 0xFF, entries: &REVX_DCS },
    RomRegionDesc { name: "pic", total_size: 0x2000, fill_byte: 0, entries: &REVX_PIC },
    RomRegionDesc { name: "video", total_size: 0x100_0000, fill_byte: 0, entries: &REVX1_VIDEO },
    RomRegionDesc { name: "plds", total_size: 0x600, fill_byte: 0, entries: &REVX_PLDS },
];

static REVXP5_REGIONS: [RomRegionDesc; 5] = [
    RomRegionDesc { name: "maincpu", total_size: 0x20_0000, fill_byte: 0, entries: &REVXP5_MAIN },
    RomRegionDesc { name: "dcs", total_size: 0x100_0000, fill_byte: 0xFF, entries: &REVXP5_DCS },
    RomRegionDesc { name: "pic", total_size: 0x2000, fill_byte: 0, entries: &REVX_PIC },
    RomRegionDesc { name: "video", total_size: 0x100_0000, fill_byte: 0, entries: &REVXP5_VIDEO },
    RomRegionDesc { name: "plds", total_size: 0x600, fill_byte: 0, entries: &REVX_PLDS },
];

static REVX_SET: RomSetDesc = RomSetDesc {
    shortname: "revx",
    parent: None,
    bios: None,
    description: "Revolution X (revision 2.0 9/8/94)",
    manufacturer: "Midway",
    year: "1994",
    driver_id: DRIVER_ID,
    screen: MIDXUNIT_SCREEN,
    players: 3,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: &REVX_REGIONS,
};

static REVX1_SET: RomSetDesc = RomSetDesc {
    shortname: "revx1",
    parent: Some("revx"),
    bios: None,
    description: "Revolution X (revision 1.0 6/16/94)",
    manufacturer: "Midway",
    year: "1994",
    driver_id: DRIVER_ID,
    screen: MIDXUNIT_SCREEN,
    players: 3,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: &REVX1_REGIONS,
};

static REVXP5_SET: RomSetDesc = RomSetDesc {
    shortname: "revxp5",
    parent: Some("revx"),
    bios: None,
    description: "Revolution X (prototype, revision 5.0 5/23/94)",
    manufacturer: "Midway",
    year: "1994",
    driver_id: DRIVER_ID,
    screen: MIDXUNIT_SCREEN,
    players: 3,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: &REVXP5_REGIONS,
};

/// All registered Midway X-Unit ROM sets (1 parent + 2 clones = 3 sets).
pub static ROM_SETS: &[&RomSetDesc] = &[&REVX_SET, &REVX1_SET, &REVXP5_SET];

// ---------------------------------------------------------------------------
// Hardware State & Bus
// ---------------------------------------------------------------------------

/// ADC0848 8-channel 8-bit A/D converter for 3-player optical light-gun coordinates.
#[derive(Clone, Debug)]
struct Adc0848 {
    channel: u8,
    result: u8,
    intr: bool,
    conv_cycles: i32,
}

impl Default for Adc0848 {
    fn default() -> Self {
        Self { channel: 0x0F, result: 0xFF, intr: false, conv_cycles: 0 }
    }
}

impl Adc0848 {
    fn reset(&mut self) {
        self.channel = 0x0F;
        self.result = 0xFF;
        self.intr = false;
        self.conv_cycles = 0;
    }

    fn write(&mut self, data: u8) {
        self.intr = false;
        self.channel = data & 0x1F;
        // 40 usec at 10 MHz TMS34020 state clock = 400 cycles.
        self.conv_cycles = 400;
    }

    fn read(&mut self) -> u8 {
        self.intr = false;
        self.result
    }

    fn step_cycles(&mut self, cycles: u32, ch: &[u8; 8]) {
        if self.conv_cycles > 0 {
            self.conv_cycles -= cycles as i32;
            if self.conv_cycles <= 0 {
                self.conv_cycles = 0;
                self.result = match self.channel {
                    0x00 | 0x10 => {
                        (0xFF - (i32::from(ch[1]) - i32::from(ch[0]))).clamp(0, 255) as u8
                    }
                    0x01 | 0x11 => {
                        (0xFF - (i32::from(ch[0]) - i32::from(ch[1]))).clamp(0, 255) as u8
                    }
                    0x02 | 0x12 => {
                        (0xFF - (i32::from(ch[3]) - i32::from(ch[2]))).clamp(0, 255) as u8
                    }
                    0x03 | 0x13 => {
                        (0xFF - (i32::from(ch[2]) - i32::from(ch[3]))).clamp(0, 255) as u8
                    }
                    0x04 | 0x14 => {
                        (0xFF - (i32::from(ch[5]) - i32::from(ch[4]))).clamp(0, 255) as u8
                    }
                    0x05 | 0x15 => {
                        (0xFF - (i32::from(ch[4]) - i32::from(ch[5]))).clamp(0, 255) as u8
                    }
                    0x06 | 0x16 => {
                        (0xFF - (i32::from(ch[7]) - i32::from(ch[6]))).clamp(0, 255) as u8
                    }
                    0x07 | 0x17 => {
                        (0xFF - (i32::from(ch[6]) - i32::from(ch[7]))).clamp(0, 255) as u8
                    }
                    0x08..=0x0F => ch[usize::from(self.channel - 0x08)],
                    0x18..=0x1E => {
                        let c = ch[usize::from(self.channel - 0x18)];
                        (0xFF - (i32::from(ch[7]) - i32::from(c))).clamp(0, 255) as u8
                    }
                    _ => 0x00,
                };
                self.intr = true;
            }
        }
    }
}

impl Stateful for Adc0848 {
    fn state(&mut self, io: &mut StateIo) {
        self.channel.state(io);
        self.result.state(io);
        self.intr.state(io);
        self.conv_cycles.state(io);
    }
}

/// Midway X-Unit hardware bus state.
struct XUnitHw {
    main_rom: Vec<u8>,
    gfx_rom: Vec<u8>,
    dram: Vec<u16>,
    cmos: Vec<u8>,
    video: MidwayDma2,
    dcs: DcsBoard,
    pic: MidwaySerialPic,
    adc: Adc0848,
    iodata: [u16; 8],
    uart: [u8; 8],
    in0: u16,
    in1: u16,
    in2: u16,
    dsw: u16,
    adc_ch: [u8; 8],
    gun_pos: [[f32; 2]; 3],
    dcs_irq_dirty: bool,
    dma_irq_dirty: bool,
    dcs_line_rem: u32,
    dcs_collect_audio: bool,
}

impl XUnitHw {
    fn read_uart(&mut self, reg: usize) -> u8 {
        match reg & 7 {
            0 => 0x13,
            1 => {
                if self.uart[1] == 0x66 {
                    5
                } else {
                    let temp = self.dcs.control_r();
                    let b2 = ((temp & 0x0800) >> 9) as u8;
                    let b0 = ((!temp & 0x0400) >> 10) as u8;
                    b2 | b0
                }
            }
            3 => {
                if self.uart[1] == 0x66 {
                    self.uart[3]
                } else {
                    let v = (self.dcs.data_r() & 0xFF) as u8;
                    self.dcs_irq_dirty = true;
                    v
                }
            }
            5 => {
                if self.uart[1] == 0x66 {
                    5
                } else {
                    let temp = self.dcs.control_r();
                    let b0 = ((temp & 0x0800) >> 11) as u8;
                    let b2 = ((!temp & 0x0400) >> 8) as u8;
                    b2 | b0
                }
            }
            r => self.uart[r],
        }
    }

    fn write_uart(&mut self, reg: usize, data: u8) {
        match reg & 7 {
            3 => {
                if self.uart[1] == 0x66 {
                    self.uart[3] = data;
                } else {
                    if self.dcs.is_input_full() && self.dcs_line_rem > 0 {
                        let used = self.dcs.run_until_input_acked(
                            self.dcs_line_rem.min(128),
                            self.dcs_collect_audio,
                        );
                        self.dcs_line_rem -= used;
                    }
                    self.dcs.data_w(u16::from(data));
                }
            }
            5 => {
                let _ = self.dcs.data_r();
                self.dcs_irq_dirty = true;
            }
            r => {
                self.uart[r] = data;
                if r == 1 {
                    self.dcs_irq_dirty = true;
                }
            }
        }
    }

    #[inline]
    fn dcs_irq_asserted(&self) -> bool {
        self.uart[1] != 0x66 && self.dcs.output_full_irq()
    }

    #[cold]
    #[inline(never)]
    fn read_u16_slow(&mut self, addr: u32) -> u16 {
        match addr {
            0x0080_0000..=0x00BF_FFFF => {
                self.video.read_vram_color(((addr - 0x0080_0000) >> 4) as usize)
            }
            0x6040_0000..=0x6040_001F => {
                if (addr & 0x10) == 0 {
                    let pic_st = u16::from(self.pic.status_r());
                    (pic_st << 1) | u16::from(self.adc.intr)
                } else {
                    0
                }
            }
            0x60C0_0000..=0x60C0_001F => {
                if (addr & 0x10) == 0 {
                    self.in0
                } else {
                    0xFFFF
                }
            }
            0x60C0_0020..=0x60C0_003F => {
                if (addr & 0x10) == 0 {
                    self.in1
                } else {
                    0xFFFF
                }
            }
            0x60C0_0040..=0x60C0_005F => {
                if (addr & 0x10) == 0 {
                    self.in2
                } else {
                    0xFFFF
                }
            }
            0x60C0_0060..=0x60C0_007F => {
                if (addr & 0x10) == 0 {
                    self.dsw
                } else {
                    0xFFFF
                }
            }
            0x60C0_00E0..=0x60C0_00FF => {
                if (addr & 0x10) == 0 {
                    u16::from(self.pic.read())
                } else {
                    0
                }
            }
            0x8080_0000..=0x8080_001F => {
                if (addr & 0x10) == 0 {
                    u16::from(self.adc.read())
                } else {
                    0
                }
            }
            0x80C0_0000..=0x80C0_00FF => {
                if (addr & 0x10) == 0 {
                    u16::from(self.read_uart(((addr - 0x80C0_0000) >> 5) as usize))
                } else {
                    0
                }
            }
            0xA044_0000..=0xA047_FFFF => {
                if (addr & 0x10) == 0 {
                    let idx = ((addr - 0xA044_0000) >> 5) as usize;
                    u16::from(self.cmos[idx & (CMOS_BYTES - 1)])
                } else {
                    0
                }
            }
            0xA080_0000..=0xA08F_FFFF => {
                let word_off = ((addr - 0xA080_0000) >> 4) as usize;
                self.video.read_palette(word_off >> 1)
            }
            0xC080_0000..=0xC080_00FF | 0xC0C0_0000..=0xC0C0_00FF => {
                self.video.read_dma(((addr >> 4) & 0x0F) as usize)
            }
            0xF800_0000..=0xFEFF_FFFF => {
                self.video.read_gfxrom(&self.gfx_rom, ((addr - 0xF800_0000) >> 4) as usize)
            }
            _ => 0,
        }
    }
}

impl TmsBus for XUnitHw {
    #[inline(always)]
    fn read_u16(&mut self, addr: u32) -> u16 {
        if addr >= 0xFF00_0000 {
            let off = ((addr - 0xFF00_0000) >> 3) as usize;
            return if off + 1 < self.main_rom.len() {
                u16::from_le_bytes([self.main_rom[off], self.main_rom[off + 1]])
            } else {
                0
            };
        }
        if (0x2000_0000..=0x20FF_FFFF).contains(&addr) {
            return self.dram[((addr - 0x2000_0000) >> 4) as usize & (DRAM_WORDS - 1)];
        }
        if addr <= 0x003F_FFFF {
            return self.video.read_vram_data((addr >> 4) as usize);
        }
        self.read_u16_slow(addr)
    }

    #[inline]
    fn write_u16(&mut self, addr: u32, val: u16) {
        match addr {
            0x0000_0000..=0x003F_FFFF => self.video.write_vram_data((addr >> 4) as usize, val),
            0x0080_0000..=0x00BF_FFFF => {
                self.video.write_vram_color(((addr - 0x0080_0000) >> 4) as usize, val)
            }
            0x2000_0000..=0x20FF_FFFF => {
                self.dram[((addr - 0x2000_0000) >> 4) as usize & (DRAM_WORDS - 1)] = val;
            }
            0x4080_0000..=0x4FFF_FFFF => {
                let word_off = ((addr - 0x4080_0000) >> 4) as usize;
                let offs = word_off / 0x4_0000;
                if offs == 1 {
                    self.dcs.reset_w((!val & 2) != 0);
                }
            }
            0x6040_0000..=0x6040_001F => {
                if (addr & 0x10) == 0 {
                    self.pic.write_clock((val & 0xFF) as u8);
                }
            }
            0x60C0_0080..=0x60C0_00DF => {
                let idx = ((((addr - 0x60C0_0080) >> 4) / 2) & 7) as usize;
                self.iodata[idx] = val;
            }
            0x60C0_00E0..=0x60C0_00FF => {
                if (addr & 0x10) == 0 {
                    self.pic.write_command((val & 0x0F) as u8);
                }
            }
            0x8080_0000..=0x8080_001F => {
                if (addr & 0x10) == 0 {
                    self.adc.write((val & 0xFF) as u8);
                }
            }
            0x80C0_0000..=0x80C0_00FF => {
                if (addr & 0x10) == 0 {
                    self.write_uart(((addr - 0x80C0_0000) >> 5) as usize, (val & 0xFF) as u8);
                }
            }
            0xA044_0000..=0xA047_FFFF => {
                if (addr & 0x10) == 0 {
                    let idx = ((addr - 0xA044_0000) >> 5) as usize;
                    self.cmos[idx & (CMOS_BYTES - 1)] = (val & 0xFF) as u8;
                }
            }
            0xA080_0000..=0xA08F_FFFF => {
                let word_off = ((addr - 0xA080_0000) >> 4) as usize;
                if (word_off & 1) == 0 {
                    self.video.write_palette(word_off >> 1, val);
                }
            }
            0xC080_0000..=0xC080_00FF | 0xC0C0_0000..=0xC0C0_00FF => {
                let cleared =
                    self.video.write_dma(((addr >> 4) & 0x0F) as usize, val, &self.gfx_rom);
                if cleared {
                    self.dma_irq_dirty = true;
                }
            }
            _ => {}
        }
    }

    #[inline]
    fn shiftreg_read(&mut self, addr: u32) -> bool {
        if addr < 0x00C0_0000 {
            self.video.to_shiftreg(addr);
            true
        } else {
            false
        }
    }

    #[inline]
    fn shiftreg_write(&mut self, addr: u32) -> bool {
        if addr < 0x00C0_0000 {
            self.video.from_shiftreg(addr);
            true
        } else {
            false
        }
    }
}

/// Midway X-Unit arcade driver (Revolution X).
pub struct MidXUnitDriver {
    rom_set: &'static RomSetDesc,
    cpu: Tms34010,
    hw: XUnitHw,
    fb: Framebuffer,
    mixer: AudioMixer,
    config: DriverConfig,
    audio_phase: f64,
}

impl MidXUnitDriver {
    fn update_inputs(&mut self, input: &FrameInput) {
        let sens = (f32::from(self.config.analog_sensitivity_pct).clamp(25.0, 300.0)) / 100.0;
        let speed = 0.025 * sens;

        // Player 1 light-gun: pointer priority when on_screen, else sticks/D-pad.
        if input.pointer.on_screen {
            self.hw.gun_pos[0][0] = input.pointer.x.clamp(0.0, 1.0);
            self.hw.gun_pos[0][1] = input.pointer.y.clamp(0.0, 1.0);
        } else {
            step_gun_from_pad(&mut self.hw.gun_pos[0], input.pads[0], input.axes[0], speed);
        }
        step_gun_from_pad(&mut self.hw.gun_pos[1], input.pads[1], input.axes[1], speed);
        step_gun_from_pad(&mut self.hw.gun_pos[2], input.pads[2], input.axes[2], speed);

        // RevX X channels are reversed (0xFF = left, 0x00 = right); Y is 0x00 top..0xFF bottom.
        for p in 0..3 {
            let x = ((1.0 - self.hw.gun_pos[p][0]) * 255.0).round().clamp(0.0, 255.0) as u8;
            let y = (self.hw.gun_pos[p][1] * 255.0).round().clamp(0.0, 255.0) as u8;
            self.hw.adc_ch[p * 2] = x;
            self.hw.adc_ch[p * 2 + 1] = y;
        }
        self.hw.adc_ch[6] = 0xFF;
        self.hw.adc_ch[7] = 0xFF;

        // IN0: P1 & P2 trigger (BTN1/R2/pointer.left) and bomb (BTN2/L2/pointer.right).
        let p1_b1 =
            input.pads[0].has(ArcadePad::BTN1) || input.triggers[0][1] >= 64 || input.pointer.left;
        let p1_b2 =
            input.pads[0].has(ArcadePad::BTN2) || input.triggers[0][0] >= 64 || input.pointer.right;
        let p2_b1 = input.pads[1].has(ArcadePad::BTN1) || input.triggers[1][1] >= 64;
        let p2_b2 = input.pads[1].has(ArcadePad::BTN2) || input.triggers[1][0] >= 64;
        let p3_b1 = input.pads[2].has(ArcadePad::BTN1) || input.triggers[2][1] >= 64;
        let p3_b2 = input.pads[2].has(ArcadePad::BTN2) || input.triggers[2][0] >= 64;

        let mut in0 = 0xFFFFu16;
        if p1_b1 {
            in0 &= !0x0010;
        }
        if p1_b2 {
            in0 &= !0x0020;
        }
        if p2_b1 {
            in0 &= !0x1000;
        }
        if p2_b2 {
            in0 &= !0x2000;
        }
        self.hw.in0 = in0;

        let mut in1 = 0xFFFFu16;
        if p3_b1 {
            in1 &= !0x0010;
        }
        if p3_b2 {
            in1 &= !0x0020;
        }
        self.hw.in1 = in1;

        // IN2: Coins, Starts, Service, Test.
        let mut in2 = 0xFFFFu16;
        if input.pads[0].has(ArcadePad::COIN) {
            in2 &= !0x0001;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            in2 &= !0x0002;
        }
        if input.pads[0].has(ArcadePad::START) {
            in2 &= !0x0004;
        }
        if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            in2 &= !0x0010;
        }
        if input.pads[1].has(ArcadePad::START) {
            in2 &= !0x0020;
        }
        if input.pads[0].has(ArcadePad::SERVICE) {
            in2 &= !0x0040;
        }
        if input.pads[2].has(ArcadePad::COIN) {
            in2 &= !0x0080;
        }
        if input.pads[2].has(ArcadePad::START) {
            in2 &= !0x0200;
        }
        self.hw.in2 = in2;

        // DSW defaults: Normal display, DIP coinage, USA1, 1/1 credits, USA, 3P, RevX cabinet.
        let mut dsw: u16 = 0xF7BE;
        if self.config.free_play {
            dsw &= !0x001C;
        }
        if input.service_active {
            dsw &= !0x8000;
        }
        self.hw.dsw = dsw;
    }
}

fn step_gun_from_pad(pos: &mut [f32; 2], pad: ArcadePad, axes: [i16; 4], speed: f32) {
    let mut dx = 0.0f32;
    let mut dy = 0.0f32;
    let lx = f32::from(axes[0]) / 32767.0;
    let ly = f32::from(axes[1]) / 32767.0;
    let rx = f32::from(axes[2]) / 32767.0;
    let ry = f32::from(axes[3]) / 32767.0;
    if lx.abs() > 0.15 {
        dx += lx;
    }
    if ly.abs() > 0.15 {
        dy -= ly; // +Y axis is up; screen Y increases downward
    }
    if rx.abs() > 0.15 {
        dx += rx;
    }
    if ry.abs() > 0.15 {
        dy -= ry;
    }
    if pad.has(ArcadePad::LEFT) {
        dx -= 1.0;
    }
    if pad.has(ArcadePad::RIGHT) {
        dx += 1.0;
    }
    if pad.has(ArcadePad::UP) {
        dy -= 1.0;
    }
    if pad.has(ArcadePad::DOWN) {
        dy += 1.0;
    }
    pos[0] = (pos[0] + dx.clamp(-1.0, 1.0) * speed).clamp(0.0, 1.0);
    pos[1] = (pos[1] + dy.clamp(-1.0, 1.0) * speed).clamp(0.0, 1.0);
}

/// Constructs a Midway X-Unit driver from a loaded ROM set.
///
/// # Errors
/// Returns an error if the required `"maincpu"` region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = rom_set
        .region("maincpu")
        .ok_or_else(|| "midxunit: missing maincpu region".to_string())?
        .to_vec();
    let dcs_rom = rom_set.region("dcs").map_or_else(Vec::new, <[u8]>::to_vec);
    let gfx_rom = rom_set.region("video").map_or_else(Vec::new, <[u8]>::to_vec);

    let mut dcs = DcsBoard::new(DcsVariant::Dcs2kUart, dcs_rom);
    dcs.reset_w(false);
    dcs.reset_w(true);

    let pic = match rom_set.region("pic") {
        Some(bytes) if bytes.iter().any(|&b| b != 0) => {
            MidwaySerialPic::new_emulated(bytes, PicWiring::XUnit)
        }
        _ => MidwaySerialPic::new_serial_sim(419, 1994),
    };

    let hw = XUnitHw {
        main_rom,
        gfx_rom,
        dram: vec![0; DRAM_WORDS],
        cmos: vec![0; CMOS_BYTES],
        video: MidwayDma2::new(Dma2Variant::XUnit, true, TMS_STATE_HZ),
        dcs,
        pic,
        adc: Adc0848::default(),
        iodata: [0; 8],
        uart: [0; 8],
        in0: 0xFFFF,
        in1: 0xFFFF,
        in2: 0xFFFF,
        dsw: 0xF7BE,
        adc_ch: [0x80; 8],
        gun_pos: [[0.5, 0.5]; 3],
        dcs_irq_dirty: false,
        dma_irq_dirty: false,
        dcs_line_rem: 0,
        dcs_collect_audio: false,
    };

    let mut drv = MidXUnitDriver {
        rom_set: rom_set.desc,
        cpu: Tms34010::tms34020(),
        hw,
        fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        config: *config,
        audio_phase: 0.0,
    };
    drv.reset();
    Ok(Box::new(drv))
}

impl ArcadeDriver for MidXUnitDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        "Midway X-Unit: TMS34020 @ 40 MHz, DMA2, DCS ADSP-2105, PIC16C57, 3P Light-Gun".to_string()
    }

    fn reset(&mut self) {
        self.hw.dram.fill(0);
        self.hw.video.reset();
        self.hw.dcs.reset_w(false);
        self.hw.dcs.reset_w(true);
        self.hw.pic.reset();
        self.hw.adc.reset();
        self.hw.iodata = [0; 8];
        self.hw.uart = [0; 8];
        self.hw.gun_pos = [[0.5, 0.5]; 3];
        self.hw.dcs_irq_dirty = false;
        self.hw.dma_irq_dirty = false;
        self.cpu.reset(&mut self.hw);
        self.mixer.reset();
        self.audio_phase = 0.0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let speed_pct = self.config.cpu_speed_percent.clamp(25, 400);
        let tms_per_line = (u64::from(TMS_CYCLES_PER_LINE) * u64::from(speed_pct) / 100) as u32;

        let exact_samples = f64::from(self.mixer.sample_rate()) / REFRESH_HZ + self.audio_phase;
        let stereo_frames = exact_samples.floor() as usize;
        self.audio_phase = exact_samples - (stereo_frames as f64);

        self.hw.dcs.begin_frame();
        for vcount in 0..TOTAL_LINES {
            tms_begin_scanline(&mut self.cpu, vcount);

            if render_video && (VIS_MIN_Y..VIS_MAX_Y).contains(&vcount) {
                let params = tms_display_params(&self.cpu, 1);
                let dst_y = usize::from(vcount - VIS_MIN_Y);
                let row_off = dst_y * (SCREEN_W as usize) * 4;
                let row = &mut self.fb.rgba_mut()[row_off..row_off + (SCREEN_W as usize) * 4];
                self.hw.video.render_scanline(row, &params, VIS_MIN_X, SCREEN_W as usize);
            }

            tms_end_scanline(&mut self.cpu, vcount);

            // Execute TMS34020 for one scanline, checking DMA/ADC/DCS interrupts.
            self.hw.dcs_line_rem = DCS_CYCLES_PER_LINE;
            self.hw.dcs_collect_audio = render_audio;
            let tms_total = tms_per_line.max(1);
            let mut tms_done = 0u32;
            let mut rem = tms_per_line as i32;
            while rem > 0 {
                let chunk = rem.min(if self.hw.dcs.is_input_full() { 8 } else { 64 }) as u32;
                let used = self.cpu.run(&mut self.hw, chunk);
                rem -= used as i32;
                tms_done = tms_done.saturating_add(used);

                if self.hw.video.step_cycles(used) || self.hw.dma_irq_dirty {
                    self.hw.dma_irq_dirty = false;
                    self.cpu.set_irq1(self.hw.video.dma_irq());
                }
                self.hw.adc.step_cycles(used, &self.hw.adc_ch);

                let target_done = ((u64::from(tms_done.min(tms_total))
                    * u64::from(DCS_CYCLES_PER_LINE))
                    / u64::from(tms_total)) as u32;
                let already_done = DCS_CYCLES_PER_LINE - self.hw.dcs_line_rem;
                let delta = target_done.saturating_sub(already_done).min(self.hw.dcs_line_rem);
                if delta > 0 {
                    self.hw.dcs.run_cycles(delta, render_audio);
                    self.hw.dcs_line_rem -= delta;
                }
                if self.hw.dcs_irq_dirty || self.hw.dcs.output_full_irq() {
                    self.hw.dcs_irq_dirty = false;
                    self.cpu.set_irq2(self.hw.dcs_irq_asserted());
                }
            }

            // Step PIC16C57 and finish remaining DCS audio DSP cycles.
            self.hw.pic.step_cycles(PIC_CYCLES_PER_LINE);
            if self.hw.dcs_line_rem > 0 {
                self.hw.dcs.run_cycles(self.hw.dcs_line_rem, render_audio);
                self.hw.dcs_line_rem = 0;
            }
            self.cpu.set_irq2(self.hw.dcs_irq_asserted());
        }

        if render_audio {
            self.mixer.begin_frame(stereo_frames);
            self.hw.dcs.mix_into(&mut self.mixer, 256);
            self.mixer.finish_frame(false);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: SCREEN_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        360
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.hw.cmos)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let len = data.len().min(self.hw.cmos.len());
        self.hw.cmos[..len].copy_from_slice(&data[..len]);
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.hw.dram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MXUN", 1, |io, _v| {
            self.cpu.state(io);
            self.hw.dram.state(io);
            self.hw.cmos.state(io);
            self.hw.video.state(io);
            self.hw.dcs.state(io);
            self.hw.pic.state(io);
            self.hw.adc.state(io);
            self.hw.iodata.state(io);
            self.hw.uart.state(io);
            for p in &mut self.hw.gun_pos {
                p[0].state(io);
                p[1].state(io);
            }
            self.mixer.state(io);
            self.audio_phase.state(io);
            if io.loading() {
                self.hw.dram.resize(DRAM_WORDS, 0);
                self.hw.cmos.resize(CMOS_BYTES, 0);
            }
        });
    }
}
