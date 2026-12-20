//! SemiCom 68020 (`dreamwld`) arcade board driver: Baryon, Cute Fighter,
//! Rolling Crush, Gaia - The Last Choice of Earth, and Dream World.
//!
//! Hardware facts derived from audited MAME `mame0289` (`src/mame/misc/dreamwld.cpp`,
//! BSD-3-Clause, copyright David Haywood):
//! - Main CPU: Motorola MC68EC020 @ 16 MHz (`32 MHz / 2`), VBlank IRQ 4.
//! - Protection MCU: Atmel AT89C52 / P87C52 @ 16 MHz executing the internal `mcu` ROM
//!   over the Port 1 / Port 2 handshake (`0xC00020` trigger, `0xC00030` data latch).
//! - Audio: 1x or 2x OKI MSM6295 @ 1 MHz (`PIN7_LOW`, 6060.6 Hz), with 64 KiB upper
//!   window (`0x30000..=0x3FFFF`) switchable across 4 banks.
//! - Video: 308x224 @ 57.793 Hz (`ROT270` on `baryon`/`baryona`, `ROT0` on others);
//!   two 16x16x4 tilemaps (64x64 or 128x32) with per-line/per-tile rowscroll,
//!   1-frame buffered 16x16x4 sprites via `spritelut` tile redirect ROM, and
//!   4096-entry `xRGB_555` palette.

use cab_board::frame;
use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::levels::{MSM6295, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68020::{self as m020, Model};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};

use crate::m68020_arcade::shared::{
    pal5_to_8, read_be16, read_be32, read_u8_from_u16, read_u8_from_u32, read_u16_from_u16,
    read_u16_from_u32, read_u32_from_u32, write_u8_to_u16, write_u8_to_u32, write_u16_to_u16,
    write_u16_to_u32, write_u32_to_u32,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

const MAIN_CLOCK_HZ: u64 = 16_000_000;
const FRAME_HZ_NUM: u64 = 57_793;
const FRAME_HZ_DEN: u64 = 1_000;
const OKI_CLOCK_HZ: u64 = 1_000_000;
const OKI_DIVIDER: u64 = 165; // PIN7_LOW
const SCREEN_W: u32 = 308;
const SCREEN_H: u32 = 224;
const AUDIO_FRAMES_PER_VIDEO_FRAME: usize = ((DEFAULT_SAMPLE_RATE as u64) * 1000 / 57_793) as usize;

const fn rom_entry(
    name: &'static str,
    size: usize,
    crc32: u32,
    offset: usize,
    flags: RomFlags,
) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags }
}

// ---- Baryon ----
static BARYON_MAIN: [RomEntry; 4] = [
    rom_entry("4_semicom", 0x040000, 0x6c1c_dad0, 0x000000, RomFlags::SKIP_3),
    rom_entry("5_semicom", 0x040000, 0x1591_7c9d, 0x000001, RomFlags::SKIP_3),
    rom_entry("2_semicom", 0x040000, 0x42b1_4a6c, 0x000002, RomFlags::SKIP_3),
    rom_entry("3_semicom", 0x040000, 0x0ae6_d86e, 0x000003, RomFlags::SKIP_3),
];
static BARYON_MCU: [RomEntry; 1] = [rom_entry(
    "mcu.bin",
    0x002000,
    0x1ee7_896c,
    0x000000,
    RomFlags::BAD_DUMP.with(RomFlags::OPTIONAL),
)];
static BARYON_OKI1: [RomEntry; 1] =
    [rom_entry("1_semicom", 0x080000, 0xe034_9074, 0x000000, RomFlags::NONE)];
static BARYON_GFX1: [RomEntry; 2] = [
    rom_entry("10_semicom", 0x200000, 0x28bf_828f, 0x000000, RomFlags::NONE),
    rom_entry("11_semicom", 0x200000, 0xd0ff_1bc6, 0x200000, RomFlags::NONE),
];
static BARYON_GFX2: [RomEntry; 1] =
    [rom_entry("8_semicom", 0x200000, 0x6840_12e6, 0x000000, RomFlags::NONE)];
static BARYON_LUT: [RomEntry; 2] = [
    rom_entry("6_semicom", 0x020000, 0xfdbb_08b0, 0x000000, RomFlags::SKIP_1),
    rom_entry("7_semicom", 0x020000, 0xc9d2_0480, 0x000001, RomFlags::SKIP_1),
];
static BARYON_REGIONS: [RomRegionDesc; 6] = [
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0, entries: &BARYON_MAIN },
    RomRegionDesc { name: "mcu", total_size: 0x002000, fill_byte: 0, entries: &BARYON_MCU },
    RomRegionDesc { name: "oki1", total_size: 0x080000, fill_byte: 0, entries: &BARYON_OKI1 },
    RomRegionDesc { name: "gfx1", total_size: 0x400000, fill_byte: 0, entries: &BARYON_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x200000, fill_byte: 0, entries: &BARYON_GFX2 },
    RomRegionDesc { name: "spritelut", total_size: 0x040000, fill_byte: 0, entries: &BARYON_LUT },
];

static BARYONA_MAIN: [RomEntry; 4] = [
    rom_entry("4.bin", 0x040000, 0x59e0_df20, 0x000000, RomFlags::SKIP_3),
    rom_entry("6.bin", 0x040000, 0xabcc_bb3d, 0x000001, RomFlags::SKIP_3),
    rom_entry("3.bin", 0x040000, 0x046d_4231, 0x000002, RomFlags::SKIP_3),
    rom_entry("5.bin", 0x040000, 0x63d5_e7cb, 0x000003, RomFlags::SKIP_3),
];
static BARYONA_OKI1: [RomEntry; 1] =
    [rom_entry("1.bin", 0x080000, 0xe034_9074, 0x000000, RomFlags::NONE)];
static BARYONA_GFX1: [RomEntry; 2] = [
    rom_entry("9.bin", 0x200000, 0x28bf_828f, 0x000000, RomFlags::NONE),
    rom_entry("11.bin", 0x200000, 0xd0ff_1bc6, 0x200000, RomFlags::NONE),
];
static BARYONA_GFX2: [RomEntry; 1] =
    [rom_entry("2.bin", 0x200000, 0x6840_12e6, 0x000000, RomFlags::NONE)];
static BARYONA_LUT: [RomEntry; 2] = [
    rom_entry("8.bin", 0x020000, 0xfdbb_08b0, 0x000000, RomFlags::SKIP_1),
    rom_entry("10.bin", 0x020000, 0xc9d2_0480, 0x000001, RomFlags::SKIP_1),
];
static BARYONA_REGIONS: [RomRegionDesc; 6] = [
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0, entries: &BARYONA_MAIN },
    RomRegionDesc { name: "mcu", total_size: 0x002000, fill_byte: 0, entries: &BARYON_MCU },
    RomRegionDesc { name: "oki1", total_size: 0x080000, fill_byte: 0, entries: &BARYONA_OKI1 },
    RomRegionDesc { name: "gfx1", total_size: 0x400000, fill_byte: 0, entries: &BARYONA_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x200000, fill_byte: 0, entries: &BARYONA_GFX2 },
    RomRegionDesc { name: "spritelut", total_size: 0x040000, fill_byte: 0, entries: &BARYONA_LUT },
];

// ---- Cute Fighter ----
static CUTE_MAIN: [RomEntry; 4] = [
    rom_entry("5_semicom", 0x080000, 0xc14f_d5dc, 0x000000, RomFlags::SKIP_3),
    rom_entry("6_semicom", 0x080000, 0x4744_0088, 0x000001, RomFlags::SKIP_3),
    rom_entry("3_semicom", 0x080000, 0xe7e7_a866, 0x000002, RomFlags::SKIP_3),
    rom_entry("4_semicom", 0x080000, 0x476a_3bf5, 0x000003, RomFlags::SKIP_3),
];
static CUTE_MCU: [RomEntry; 1] = [rom_entry(
    "mcu.bin",
    0x002000,
    0x7d9a_cd7d,
    0x000000,
    RomFlags::BAD_DUMP.with(RomFlags::OPTIONAL),
)];
static CUTE_OKI1: [RomEntry; 1] =
    [rom_entry("2_semicom", 0x080000, 0x694d_daf9, 0x000000, RomFlags::NONE)];
static CUTE_OKI2: [RomEntry; 1] =
    [rom_entry("1_semicom", 0x080000, 0xfa3b_6890, 0x000000, RomFlags::NONE)];
static CUTE_GFX1: [RomEntry; 4] = [
    rom_entry("10_semicom", 0x200000, 0x62bf_1e6e, 0x000000, RomFlags::NONE),
    rom_entry("11_semicom", 0x200000, 0x796f_23a7, 0x200000, RomFlags::NONE),
    rom_entry("13_semicom", 0x200000, 0x2422_2b3c, 0x400000, RomFlags::NONE),
    rom_entry("14_semicom", 0x200000, 0x385b_69d7, 0x600000, RomFlags::NONE),
];
static CUTE_GFX2: [RomEntry; 1] =
    [rom_entry("12_semicom", 0x200000, 0x45d2_9c22, 0x000000, RomFlags::NONE)];
static CUTE_LUT: [RomEntry; 2] = [
    rom_entry("7_semicom", 0x020000, 0x3945_4102, 0x000000, RomFlags::SKIP_1),
    rom_entry("8_semicom", 0x020000, 0xfccb_1b13, 0x000001, RomFlags::SKIP_1),
];
static CUTE_REGIONS: [RomRegionDesc; 7] = [
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0, entries: &CUTE_MAIN },
    RomRegionDesc { name: "mcu", total_size: 0x002000, fill_byte: 0, entries: &CUTE_MCU },
    RomRegionDesc { name: "oki1", total_size: 0x080000, fill_byte: 0, entries: &CUTE_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x080000, fill_byte: 0, entries: &CUTE_OKI2 },
    RomRegionDesc { name: "gfx1", total_size: 0x800000, fill_byte: 0, entries: &CUTE_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x200000, fill_byte: 0, entries: &CUTE_GFX2 },
    RomRegionDesc { name: "spritelut", total_size: 0x040000, fill_byte: 0, entries: &CUTE_LUT },
];

// ---- Rolling Crush ----
static ROL_MAIN: [RomEntry; 4] = [
    rom_entry("mx27c2000_4.bin", 0x040000, 0xc47f_0540, 0x000000, RomFlags::SKIP_3),
    rom_entry("mx27c2000_3.bin", 0x040000, 0x7af5_9294, 0x000001, RomFlags::SKIP_3),
    rom_entry("mx27c2000_2.bin", 0x040000, 0x5eb2_4adb, 0x000002, RomFlags::SKIP_3),
    rom_entry("mx27c2000_1.bin", 0x040000, 0xa37e_15b2, 0x000003, RomFlags::SKIP_3),
];
static ROL_MCU: [RomEntry; 1] = [rom_entry(
    "mcu.bin",
    0x002000,
    0x9185_e237,
    0x000000,
    RomFlags::BAD_DUMP.with(RomFlags::OPTIONAL),
)];
static ROL_OKI1: [RomEntry; 1] =
    [rom_entry("mx27c4000_5.bin", 0x080000, 0x7afa_6adb, 0x000000, RomFlags::NONE)];
static ROL_GFX1: [RomEntry; 1] =
    [rom_entry("m27c160.8.bin", 0x200000, 0xa509_bc36, 0x000000, RomFlags::NONE)];
static ROL_GFX2: [RomEntry; 1] =
    [rom_entry("m27c160.10.bin", 0x200000, 0x739b_0cb0, 0x000000, RomFlags::NONE)];
static ROL_LUT: [RomEntry; 2] = [
    rom_entry("tms27c010_7.bin", 0x020000, 0x4cb8_4384, 0x000000, RomFlags::SKIP_1),
    rom_entry("tms27c010_6.bin", 0x020000, 0x0c9d_197a, 0x000001, RomFlags::SKIP_1),
];
static ROL_REGIONS: [RomRegionDesc; 6] = [
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0, entries: &ROL_MAIN },
    RomRegionDesc { name: "mcu", total_size: 0x002000, fill_byte: 0, entries: &ROL_MCU },
    RomRegionDesc { name: "oki1", total_size: 0x080000, fill_byte: 0, entries: &ROL_OKI1 },
    RomRegionDesc { name: "gfx1", total_size: 0x400000, fill_byte: 0, entries: &ROL_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x200000, fill_byte: 0, entries: &ROL_GFX2 },
    RomRegionDesc { name: "spritelut", total_size: 0x040000, fill_byte: 0, entries: &ROL_LUT },
];

static ROLA_MAIN: [RomEntry; 4] = [
    rom_entry("4", 0x040000, 0xb6af_bc05, 0x000000, RomFlags::SKIP_3),
    rom_entry("3", 0x040000, 0xecb2_f9da, 0x000001, RomFlags::SKIP_3),
    rom_entry("2", 0x040000, 0x7b29_1ba9, 0x000002, RomFlags::SKIP_3),
    rom_entry("1", 0x040000, 0xef23_ccf3, 0x000003, RomFlags::SKIP_3),
];
static ROLA_OKI1: [RomEntry; 1] = [rom_entry("5", 0x080000, 0x7afa_6adb, 0x000000, RomFlags::NONE)];
static ROLA_GFX1: [RomEntry; 1] = [rom_entry("8", 0x200000, 0x0144_6191, 0x000000, RomFlags::NONE)];
static ROLA_GFX2: [RomEntry; 1] =
    [rom_entry("10", 0x200000, 0x8cb7_5392, 0x000000, RomFlags::NONE)];
static ROLA_LUT: [RomEntry; 2] = [
    rom_entry("7", 0x020000, 0x23d6_41e4, 0x000000, RomFlags::SKIP_1),
    rom_entry("6", 0x020000, 0x5934_dac9, 0x000001, RomFlags::SKIP_1),
];
static ROLA_REGIONS: [RomRegionDesc; 6] = [
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0, entries: &ROLA_MAIN },
    RomRegionDesc { name: "mcu", total_size: 0x002000, fill_byte: 0, entries: &ROL_MCU },
    RomRegionDesc { name: "oki1", total_size: 0x080000, fill_byte: 0, entries: &ROLA_OKI1 },
    RomRegionDesc { name: "gfx1", total_size: 0x400000, fill_byte: 0, entries: &ROLA_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x200000, fill_byte: 0, entries: &ROLA_GFX2 },
    RomRegionDesc { name: "spritelut", total_size: 0x040000, fill_byte: 0, entries: &ROLA_LUT },
];

// ---- Gaia ----
static GAIA_MAIN: [RomEntry; 4] = [
    rom_entry("4", 0x040000, 0x10cc_2dee, 0x000000, RomFlags::SKIP_3),
    rom_entry("5", 0x040000, 0xc55f_6f11, 0x000001, RomFlags::SKIP_3),
    rom_entry("2", 0x040000, 0x549e_594a, 0x000002, RomFlags::SKIP_3),
    rom_entry("3", 0x040000, 0xa8e8_45d8, 0x000003, RomFlags::SKIP_3),
];
static GAIA_MCU: [RomEntry; 1] = [rom_entry(
    "mcu.bin",
    0x002000,
    0xfb3d_b92b,
    0x000000,
    RomFlags::BAD_DUMP.with(RomFlags::OPTIONAL),
)];
static GAIA_OKI1: [RomEntry; 1] = [rom_entry("1", 0x080000, 0x2dba_d410, 0x000000, RomFlags::NONE)];
static GAIA_GFX1: [RomEntry; 3] = [
    rom_entry("10", 0x200000, 0x5822_ef93, 0x000000, RomFlags::NONE),
    rom_entry("11", 0x200000, 0xf4f5_770d, 0x200000, RomFlags::NONE),
    rom_entry("12", 0x200000, 0xa1f0_4571, 0x400000, RomFlags::NONE),
];
static GAIA_GFX2: [RomEntry; 1] = [rom_entry("8", 0x200000, 0x32d1_6985, 0x000000, RomFlags::NONE)];
static GAIA_LUT: [RomEntry; 2] = [
    rom_entry("6", 0x020000, 0x5c82_feed, 0x000000, RomFlags::SKIP_1),
    rom_entry("7", 0x020000, 0x9d7f_04ae, 0x000001, RomFlags::SKIP_1),
];
static GAIA_REGIONS: [RomRegionDesc; 6] = [
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0, entries: &GAIA_MAIN },
    RomRegionDesc { name: "mcu", total_size: 0x002000, fill_byte: 0, entries: &GAIA_MCU },
    RomRegionDesc { name: "oki1", total_size: 0x080000, fill_byte: 0, entries: &GAIA_OKI1 },
    RomRegionDesc { name: "gfx1", total_size: 0x800000, fill_byte: 0, entries: &GAIA_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x200000, fill_byte: 0, entries: &GAIA_GFX2 },
    RomRegionDesc { name: "spritelut", total_size: 0x040000, fill_byte: 0, entries: &GAIA_LUT },
];

// ---- Dream World ----
static DREAM_MAIN: [RomEntry; 4] = [
    rom_entry("3.bin", 0x040000, 0xe8f7_ae78, 0x000000, RomFlags::SKIP_3),
    rom_entry("4.bin", 0x040000, 0x3ef5_d51b, 0x000001, RomFlags::SKIP_3),
    rom_entry("1.bin", 0x040000, 0x35c9_4ee5, 0x000002, RomFlags::SKIP_3),
    rom_entry("2.bin", 0x040000, 0x5409_e7fc, 0x000003, RomFlags::SKIP_3),
];
static DREAM_MCU: [RomEntry; 1] =
    [rom_entry("87c51rap.bin", 0x002000, 0x987b_bfe8, 0x000000, RomFlags::OPTIONAL)];
static DREAM_OKI1: [RomEntry; 1] =
    [rom_entry("5.bin", 0x080000, 0x9689_570a, 0x000000, RomFlags::NONE)];
static DREAM_OKI2: [RomEntry; 1] =
    [rom_entry("6.bin", 0x080000, 0xc8b9_1f30, 0x000000, RomFlags::NONE)];
static DREAM_GFX1: [RomEntry; 1] =
    [rom_entry("9.bin", 0x200000, 0xfa84_e3af, 0x000000, RomFlags::NONE)];
static DREAM_GFX2: [RomEntry; 1] =
    [rom_entry("10.bin", 0x200000, 0x3553_e4f5, 0x000000, RomFlags::NONE)];
static DREAM_LUT: [RomEntry; 2] = [
    rom_entry("8.bin", 0x020000, 0x8d57_0df6, 0x000000, RomFlags::SKIP_1),
    rom_entry("7.bin", 0x020000, 0xa68b_f35f, 0x000001, RomFlags::SKIP_1),
];
static DREAM_REGIONS: [RomRegionDesc; 7] = [
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0, entries: &DREAM_MAIN },
    RomRegionDesc { name: "mcu", total_size: 0x002000, fill_byte: 0, entries: &DREAM_MCU },
    RomRegionDesc { name: "oki1", total_size: 0x080000, fill_byte: 0, entries: &DREAM_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x080000, fill_byte: 0, entries: &DREAM_OKI2 },
    RomRegionDesc { name: "gfx1", total_size: 0x400000, fill_byte: 0, entries: &DREAM_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x200000, fill_byte: 0, entries: &DREAM_GFX2 },
    RomRegionDesc { name: "spritelut", total_size: 0x040000, fill_byte: 0, entries: &DREAM_LUT },
];

const SCREEN_HORIZ: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: 57.793,
    orientation: Orientation::Horizontal,
};
const SCREEN_VERT: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: 57.793,
    orientation: Orientation::Rotate270,
};

/// Static ROM set descriptors for the `dreamwld` family (5 parents, 2 clones).
pub static ROM_SETS: [RomSetDesc; 7] = [
    RomSetDesc {
        shortname: "baryon",
        parent: None,
        bios: None,
        description: "Baryon - Future Assault (set 1)",
        year: "1997",
        manufacturer: "SemiCom / Tirano",
        driver_id: "dreamwld",
        screen: SCREEN_VERT,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &BARYON_REGIONS,
    },
    RomSetDesc {
        shortname: "baryona",
        parent: Some("baryon"),
        bios: None,
        description: "Baryon - Future Assault (set 2)",
        year: "1997",
        manufacturer: "SemiCom / Tirano",
        driver_id: "dreamwld",
        screen: SCREEN_VERT,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &BARYONA_REGIONS,
    },
    RomSetDesc {
        shortname: "cutefght",
        parent: None,
        bios: None,
        description: "Cute Fighter",
        year: "1998",
        manufacturer: "SemiCom",
        driver_id: "dreamwld",
        screen: SCREEN_HORIZ,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &CUTE_REGIONS,
    },
    RomSetDesc {
        shortname: "rolcrush",
        parent: None,
        bios: None,
        description: "Rolling Crush (version 1.07.E - 1999/02/11, Trust license)",
        year: "1999",
        manufacturer: "SemiCom / Exit (Trust license)",
        driver_id: "dreamwld",
        screen: SCREEN_HORIZ,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &ROL_REGIONS,
    },
    RomSetDesc {
        shortname: "rolcrusha",
        parent: Some("rolcrush"),
        bios: None,
        description: "Rolling Crush (version 1.03.E - 1999/01/29)",
        year: "1999",
        manufacturer: "SemiCom / Exit",
        driver_id: "dreamwld",
        screen: SCREEN_HORIZ,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &ROLA_REGIONS,
    },
    RomSetDesc {
        shortname: "gaialast",
        parent: None,
        bios: None,
        description: "Gaia - The Last Choice of Earth",
        year: "1999",
        manufacturer: "SemiCom / XESS",
        driver_id: "dreamwld",
        screen: SCREEN_HORIZ,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &GAIA_REGIONS,
    },
    RomSetDesc {
        shortname: "dreamwld",
        parent: None,
        bios: None,
        description: "Dream World",
        year: "2000",
        manufacturer: "SemiCom",
        driver_id: "dreamwld",
        screen: SCREEN_HORIZ,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &DREAM_REGIONS,
    },
];

/// Compact AT89C52 / 8051 core for executing SemiCom's internal protection MCU ROM.
#[derive(Clone, Debug)]
struct MiniMcs51 {
    pc: u16,
    sp: u8,
    a: u8,
    b: u8,
    psw: u8,
    dptr: u16,
    p0: u8,
    p1: u8,
    /// Internal 8051 P2 output latch (used by read-modify-write ops such as SETB/CLR).
    p2_latch: u8,
    /// External P2 pin state (`m_port2_data` in MAME; cleared by 68020 handshake, read by JB/JNB).
    p2_ext: u8,
    p3: u8,
    iram: [u8; 256],
    prot_latch: u8,
}

impl MiniMcs51 {
    fn new() -> Self {
        let mut s = Self {
            pc: 0,
            sp: 7,
            a: 0,
            b: 0,
            psw: 0,
            dptr: 0,
            p0: 0xFF,
            p1: 0xFF,
            p2_latch: 0xFF,
            p2_ext: 0,
            p3: 0xFF,
            iram: [0; 256],
            prot_latch: 0,
        };
        s.reset();
        s
    }

    fn reset(&mut self) {
        self.pc = 0;
        self.sp = 7;
        self.a = 0;
        self.b = 0;
        self.psw = 0;
        self.dptr = 0;
        self.p0 = 0xFF;
        self.p1 = 0xFF;
        self.p2_latch = 0xFF;
        self.p2_ext = 0;
        self.p3 = 0xFF;
        self.iram.fill(0);
        self.prot_latch = 0;
    }

    #[inline]
    fn reg_bank(&self) -> usize {
        usize::from(self.psw & 0x18)
    }

    fn read_sfr(&self, addr: u8) -> u8 {
        match addr {
            0x80 => self.p0,
            0x81 => self.sp,
            0x82 => self.dptr as u8,
            0x83 => (self.dptr >> 8) as u8,
            0x90 => self.p1,
            0xA0 => self.p2_ext,
            0xB0 => self.p3,
            0xD0 => self.psw,
            0xE0 => self.a,
            0xF0 => self.b,
            _ => 0xFF,
        }
    }

    /// Reads an SFR for read-modify-write instructions (returns internal port latch for P2).
    fn read_sfr_rmw(&self, addr: u8) -> u8 {
        if addr == 0xA0 { self.p2_latch } else { self.read_sfr(addr) }
    }

    fn write_sfr(&mut self, addr: u8, val: u8) {
        match addr {
            0x80 => self.p0 = val,
            0x81 => self.sp = val,
            0x82 => self.dptr = (self.dptr & 0xFF00) | u16::from(val),
            0x83 => self.dptr = (self.dptr & 0x00FF) | (u16::from(val) << 8),
            0x90 => self.p1 = val,
            0xA0 => {
                self.p2_latch = val;
                // Rising edge on P2.1 latches P1 into prot_latch (per MAME prot_p2_w).
                if (self.p2_ext & 0x02) == 0 && (val & 0x02) != 0 {
                    self.prot_latch = self.p1;
                }
                self.p2_ext = val;
            }
            0xB0 => self.p3 = val,
            0xD0 => self.psw = val,
            0xE0 => self.a = val,
            0xF0 => self.b = val,
            _ => {}
        }
    }

    #[inline]
    fn read_direct(&self, addr: u8) -> u8 {
        if addr < 0x80 { self.iram[usize::from(addr)] } else { self.read_sfr(addr) }
    }

    #[inline]
    fn read_direct_rmw(&self, addr: u8) -> u8 {
        if addr < 0x80 { self.iram[usize::from(addr)] } else { self.read_sfr_rmw(addr) }
    }

    #[inline]
    fn write_direct(&mut self, addr: u8, val: u8) {
        if addr < 0x80 {
            self.iram[usize::from(addr)] = val;
        } else {
            self.write_sfr(addr, val);
        }
    }

    fn read_bit(&self, bit_addr: u8) -> bool {
        let byte_addr = if bit_addr < 0x80 { 0x20 + (bit_addr >> 3) } else { bit_addr & 0xF8 };
        let bit = bit_addr & 7;
        ((self.read_direct(byte_addr) >> bit) & 1) != 0
    }

    fn read_bit_rmw(&self, bit_addr: u8) -> bool {
        let byte_addr = if bit_addr < 0x80 { 0x20 + (bit_addr >> 3) } else { bit_addr & 0xF8 };
        let bit = bit_addr & 7;
        ((self.read_direct_rmw(byte_addr) >> bit) & 1) != 0
    }

    fn write_bit(&mut self, bit_addr: u8, val: bool) {
        let byte_addr = if bit_addr < 0x80 { 0x20 + (bit_addr >> 3) } else { bit_addr & 0xF8 };
        let bit = bit_addr & 7;
        let mut cur = self.read_direct_rmw(byte_addr);
        if val {
            cur |= 1 << bit;
        } else {
            cur &= !(1 << bit);
        }
        self.write_direct(byte_addr, cur);
    }

    #[inline]
    fn fetch(&mut self, rom: &[u8]) -> u8 {
        let b = rom.get(usize::from(self.pc)).copied().unwrap_or(0);
        self.pc = self.pc.wrapping_add(1);
        b
    }

    #[inline]
    fn set_carry(&mut self, c: bool) {
        self.psw = (self.psw & !0x80) | if c { 0x80 } else { 0 };
    }

    #[inline]
    fn carry(&self) -> u8 {
        (self.psw >> 7) & 1
    }

    /// Runs up to `steps` instructions on the 8051 MCU.
    fn run_steps(&mut self, rom: &[u8], steps: u32) {
        if rom.is_empty() {
            return;
        }
        for _ in 0..steps {
            let op = self.fetch(rom);
            match op {
                0x00 => {} // NOP
                0x02 => {
                    let hi = self.fetch(rom);
                    let lo = self.fetch(rom);
                    self.pc = u16::from_be_bytes([hi, lo]);
                }
                0x03 => self.a = self.a.rotate_right(1),
                0x04 => self.a = self.a.wrapping_add(1),
                0x05 => {
                    let a = self.fetch(rom);
                    let v = self.read_direct_rmw(a).wrapping_add(1);
                    self.write_direct(a, v);
                }
                0x06..=0x07 => {
                    let p = usize::from(self.iram[self.reg_bank() + usize::from(op & 1)]);
                    self.iram[p] = self.iram[p].wrapping_add(1);
                }
                0x08..=0x0F => {
                    let r = self.reg_bank() + usize::from(op & 7);
                    self.iram[r] = self.iram[r].wrapping_add(1);
                }
                0x10 => {
                    let bit = self.fetch(rom);
                    let rel = self.fetch(rom) as i8;
                    if self.read_bit_rmw(bit) {
                        self.write_bit(bit, false);
                        self.pc = self.pc.wrapping_add_signed(i16::from(rel));
                    }
                }
                0x12 => {
                    let hi = self.fetch(rom);
                    let lo = self.fetch(rom);
                    self.sp = self.sp.wrapping_add(1);
                    self.iram[usize::from(self.sp)] = self.pc as u8;
                    self.sp = self.sp.wrapping_add(1);
                    self.iram[usize::from(self.sp)] = (self.pc >> 8) as u8;
                    self.pc = u16::from_be_bytes([hi, lo]);
                }
                0x13 => {
                    let c = self.carry();
                    self.set_carry((self.a & 1) != 0);
                    self.a = (self.a >> 1) | (c << 7);
                }
                0x14 => self.a = self.a.wrapping_sub(1),
                0x15 => {
                    let a = self.fetch(rom);
                    let v = self.read_direct_rmw(a).wrapping_sub(1);
                    self.write_direct(a, v);
                }
                0x16..=0x17 => {
                    let p = usize::from(self.iram[self.reg_bank() + usize::from(op & 1)]);
                    self.iram[p] = self.iram[p].wrapping_sub(1);
                }
                0x18..=0x1F => {
                    let r = self.reg_bank() + usize::from(op & 7);
                    self.iram[r] = self.iram[r].wrapping_sub(1);
                }
                0x20 => {
                    let bit = self.fetch(rom);
                    let rel = self.fetch(rom) as i8;
                    if self.read_bit(bit) {
                        self.pc = self.pc.wrapping_add_signed(i16::from(rel));
                    }
                }
                0x22 | 0x32 => {
                    let hi = self.iram[usize::from(self.sp)];
                    self.sp = self.sp.wrapping_sub(1);
                    let lo = self.iram[usize::from(self.sp)];
                    self.sp = self.sp.wrapping_sub(1);
                    self.pc = u16::from_be_bytes([hi, lo]);
                }
                0x23 => self.a = self.a.rotate_left(1),
                0x24..=0x2F => {
                    let v = match op {
                        0x24 => self.fetch(rom),
                        0x25 => {
                            let a = self.fetch(rom);
                            self.read_direct(a)
                        }
                        0x26..=0x27 => {
                            self.iram[usize::from(self.iram[self.reg_bank() + usize::from(op & 1)])]
                        }
                        _ => self.iram[self.reg_bank() + usize::from(op & 7)],
                    };
                    let (r, c) = self.a.overflowing_add(v);
                    self.a = r;
                    self.set_carry(c);
                }
                0x30 => {
                    let bit = self.fetch(rom);
                    let rel = self.fetch(rom) as i8;
                    if !self.read_bit(bit) {
                        self.pc = self.pc.wrapping_add_signed(i16::from(rel));
                    }
                }
                0x33 => {
                    let c = self.carry();
                    self.set_carry((self.a & 0x80) != 0);
                    self.a = (self.a << 1) | c;
                }
                0x34..=0x3F => {
                    let v = match op {
                        0x34 => self.fetch(rom),
                        0x35 => {
                            let a = self.fetch(rom);
                            self.read_direct(a)
                        }
                        0x36..=0x37 => {
                            self.iram[usize::from(self.iram[self.reg_bank() + usize::from(op & 1)])]
                        }
                        _ => self.iram[self.reg_bank() + usize::from(op & 7)],
                    };
                    let sum = u16::from(self.a) + u16::from(v) + u16::from(self.carry());
                    self.a = sum as u8;
                    self.set_carry(sum > 0xFF);
                }
                0x40 => {
                    let rel = self.fetch(rom) as i8;
                    if (self.psw & 0x80) != 0 {
                        self.pc = self.pc.wrapping_add_signed(i16::from(rel));
                    }
                }
                0x42 => {
                    let a = self.fetch(rom);
                    let v = self.read_direct_rmw(a) | self.a;
                    self.write_direct(a, v);
                }
                0x43 => {
                    let a = self.fetch(rom);
                    let imm = self.fetch(rom);
                    let v = self.read_direct_rmw(a) | imm;
                    self.write_direct(a, v);
                }
                0x44..=0x4F => {
                    let v = match op {
                        0x44 => self.fetch(rom),
                        0x45 => {
                            let a = self.fetch(rom);
                            self.read_direct(a)
                        }
                        0x46..=0x47 => {
                            self.iram[usize::from(self.iram[self.reg_bank() + usize::from(op & 1)])]
                        }
                        _ => self.iram[self.reg_bank() + usize::from(op & 7)],
                    };
                    self.a |= v;
                }
                0x50 => {
                    let rel = self.fetch(rom) as i8;
                    if (self.psw & 0x80) == 0 {
                        self.pc = self.pc.wrapping_add_signed(i16::from(rel));
                    }
                }
                0x52 => {
                    let a = self.fetch(rom);
                    let v = self.read_direct_rmw(a) & self.a;
                    self.write_direct(a, v);
                }
                0x53 => {
                    let a = self.fetch(rom);
                    let imm = self.fetch(rom);
                    let v = self.read_direct_rmw(a) & imm;
                    self.write_direct(a, v);
                }
                0x54..=0x5F => {
                    let v = match op {
                        0x54 => self.fetch(rom),
                        0x55 => {
                            let a = self.fetch(rom);
                            self.read_direct(a)
                        }
                        0x56..=0x57 => {
                            self.iram[usize::from(self.iram[self.reg_bank() + usize::from(op & 1)])]
                        }
                        _ => self.iram[self.reg_bank() + usize::from(op & 7)],
                    };
                    self.a &= v;
                }
                0x60 => {
                    let rel = self.fetch(rom) as i8;
                    if self.a == 0 {
                        self.pc = self.pc.wrapping_add_signed(i16::from(rel));
                    }
                }
                0x62 => {
                    let a = self.fetch(rom);
                    let v = self.read_direct_rmw(a) ^ self.a;
                    self.write_direct(a, v);
                }
                0x63 => {
                    let a = self.fetch(rom);
                    let imm = self.fetch(rom);
                    let v = self.read_direct_rmw(a) ^ imm;
                    self.write_direct(a, v);
                }
                0x64..=0x6F => {
                    let v = match op {
                        0x64 => self.fetch(rom),
                        0x65 => {
                            let a = self.fetch(rom);
                            self.read_direct(a)
                        }
                        0x66..=0x67 => {
                            self.iram[usize::from(self.iram[self.reg_bank() + usize::from(op & 1)])]
                        }
                        _ => self.iram[self.reg_bank() + usize::from(op & 7)],
                    };
                    self.a ^= v;
                }
                0x70 => {
                    let rel = self.fetch(rom) as i8;
                    if self.a != 0 {
                        self.pc = self.pc.wrapping_add_signed(i16::from(rel));
                    }
                }
                0x73 => self.pc = self.dptr.wrapping_add(u16::from(self.a)),
                0x74 => self.a = self.fetch(rom),
                0x75 => {
                    let a = self.fetch(rom);
                    let imm = self.fetch(rom);
                    self.write_direct(a, imm);
                }
                0x76..=0x77 => {
                    let imm = self.fetch(rom);
                    let p = usize::from(self.iram[self.reg_bank() + usize::from(op & 1)]);
                    self.iram[p] = imm;
                }
                0x78..=0x7F => {
                    let imm = self.fetch(rom);
                    let r = self.reg_bank() + usize::from(op & 7);
                    self.iram[r] = imm;
                }
                0x80 => {
                    let rel = self.fetch(rom) as i8;
                    self.pc = self.pc.wrapping_add_signed(i16::from(rel));
                }
                0x83 => {
                    let idx = usize::from(self.pc.wrapping_add(u16::from(self.a)));
                    self.a = rom.get(idx).copied().unwrap_or(0);
                }
                0x85 => {
                    let src = self.fetch(rom);
                    let dst = self.fetch(rom);
                    let v = self.read_direct(src);
                    self.write_direct(dst, v);
                }
                0x86..=0x87 => {
                    let dst = self.fetch(rom);
                    let p = usize::from(self.iram[self.reg_bank() + usize::from(op & 1)]);
                    self.write_direct(dst, self.iram[p]);
                }
                0x88..=0x8F => {
                    let dst = self.fetch(rom);
                    let r = self.reg_bank() + usize::from(op & 7);
                    self.write_direct(dst, self.iram[r]);
                }
                0x90 => {
                    let hi = self.fetch(rom);
                    let lo = self.fetch(rom);
                    self.dptr = u16::from_be_bytes([hi, lo]);
                }
                0x92 => {
                    let bit = self.fetch(rom);
                    let c = self.carry() != 0;
                    self.write_bit(bit, c);
                }
                0x93 => {
                    let idx = usize::from(self.dptr.wrapping_add(u16::from(self.a)));
                    self.a = rom.get(idx).copied().unwrap_or(0);
                }
                0x94..=0x9F => {
                    let v = match op {
                        0x94 => self.fetch(rom),
                        0x95 => {
                            let a = self.fetch(rom);
                            self.read_direct(a)
                        }
                        0x96..=0x97 => {
                            self.iram[usize::from(self.iram[self.reg_bank() + usize::from(op & 1)])]
                        }
                        _ => self.iram[self.reg_bank() + usize::from(op & 7)],
                    };
                    let sub = u16::from(v) + u16::from(self.carry());
                    let c = u16::from(self.a) < sub;
                    self.a = self.a.wrapping_sub(sub as u8);
                    self.set_carry(c);
                }
                0xA2 => {
                    let bit = self.fetch(rom);
                    let v = self.read_bit(bit);
                    self.set_carry(v);
                }
                0xA3 => self.dptr = self.dptr.wrapping_add(1),
                0xA6..=0xA7 => {
                    let src = self.fetch(rom);
                    let p = usize::from(self.iram[self.reg_bank() + usize::from(op & 1)]);
                    self.iram[p] = self.read_direct(src);
                }
                0xA8..=0xAF => {
                    let src = self.fetch(rom);
                    let r = self.reg_bank() + usize::from(op & 7);
                    self.iram[r] = self.read_direct(src);
                }
                0xB2 => {
                    let bit = self.fetch(rom);
                    let v = !self.read_bit_rmw(bit);
                    self.write_bit(bit, v);
                }
                0xB3 => self.psw ^= 0x80,
                0xB4 => {
                    let imm = self.fetch(rom);
                    let rel = self.fetch(rom) as i8;
                    self.set_carry(self.a < imm);
                    if self.a != imm {
                        self.pc = self.pc.wrapping_add_signed(i16::from(rel));
                    }
                }
                0xB5 => {
                    let a = self.fetch(rom);
                    let rel = self.fetch(rom) as i8;
                    let v = self.read_direct(a);
                    self.set_carry(self.a < v);
                    if self.a != v {
                        self.pc = self.pc.wrapping_add_signed(i16::from(rel));
                    }
                }
                0xB6..=0xB7 => {
                    let imm = self.fetch(rom);
                    let rel = self.fetch(rom) as i8;
                    let p = usize::from(self.iram[self.reg_bank() + usize::from(op & 1)]);
                    let v = self.iram[p];
                    self.set_carry(v < imm);
                    if v != imm {
                        self.pc = self.pc.wrapping_add_signed(i16::from(rel));
                    }
                }
                0xB8..=0xBF => {
                    let imm = self.fetch(rom);
                    let rel = self.fetch(rom) as i8;
                    let v = self.iram[self.reg_bank() + usize::from(op & 7)];
                    self.set_carry(v < imm);
                    if v != imm {
                        self.pc = self.pc.wrapping_add_signed(i16::from(rel));
                    }
                }
                0xC0 => {
                    let a = self.fetch(rom);
                    let v = self.read_direct(a);
                    self.sp = self.sp.wrapping_add(1);
                    self.iram[usize::from(self.sp)] = v;
                }
                0xC2 => {
                    let bit = self.fetch(rom);
                    self.write_bit(bit, false);
                }
                0xC3 => self.psw &= !0x80,
                0xC4 => self.a = self.a.rotate_left(4),
                0xC5 => {
                    let a = self.fetch(rom);
                    let v = self.read_direct_rmw(a);
                    self.write_direct(a, self.a);
                    self.a = v;
                }
                0xC6..=0xC7 => {
                    let p = usize::from(self.iram[self.reg_bank() + usize::from(op & 1)]);
                    std::mem::swap(&mut self.a, &mut self.iram[p]);
                }
                0xC8..=0xCF => {
                    let r = self.reg_bank() + usize::from(op & 7);
                    std::mem::swap(&mut self.a, &mut self.iram[r]);
                }
                0xD0 => {
                    let a = self.fetch(rom);
                    let v = self.iram[usize::from(self.sp)];
                    self.sp = self.sp.wrapping_sub(1);
                    self.write_direct(a, v);
                }
                0xD2 => {
                    let bit = self.fetch(rom);
                    self.write_bit(bit, true);
                }
                0xD3 => self.psw |= 0x80,
                0xD5 => {
                    let a = self.fetch(rom);
                    let rel = self.fetch(rom) as i8;
                    let v = self.read_direct_rmw(a).wrapping_sub(1);
                    self.write_direct(a, v);
                    if v != 0 {
                        self.pc = self.pc.wrapping_add_signed(i16::from(rel));
                    }
                }
                0xD8..=0xDF => {
                    let rel = self.fetch(rom) as i8;
                    let r = self.reg_bank() + usize::from(op & 7);
                    self.iram[r] = self.iram[r].wrapping_sub(1);
                    if self.iram[r] != 0 {
                        self.pc = self.pc.wrapping_add_signed(i16::from(rel));
                    }
                }
                0xE4 => self.a = 0,
                0xE5 => {
                    let a = self.fetch(rom);
                    self.a = self.read_direct(a);
                }
                0xE6..=0xE7 => {
                    let p = usize::from(self.iram[self.reg_bank() + usize::from(op & 1)]);
                    self.a = self.iram[p];
                }
                0xE8..=0xEF => {
                    let r = self.reg_bank() + usize::from(op & 7);
                    self.a = self.iram[r];
                }
                0xF4 => self.a = !self.a,
                0xF5 => {
                    let a = self.fetch(rom);
                    self.write_direct(a, self.a);
                }
                0xF6..=0xF7 => {
                    let p = usize::from(self.iram[self.reg_bank() + usize::from(op & 1)]);
                    self.iram[p] = self.a;
                }
                0xF8..=0xFF => {
                    let r = self.reg_bank() + usize::from(op & 7);
                    self.iram[r] = self.a;
                }
                _ if (op & 0x1F) == 0x01 => {
                    let lo = self.fetch(rom);
                    let page = self.pc & 0xF800;
                    self.pc = page | (u16::from(op & 0xE0) << 3) | u16::from(lo);
                }
                _ if (op & 0x1F) == 0x11 => {
                    let lo = self.fetch(rom);
                    self.sp = self.sp.wrapping_add(1);
                    self.iram[usize::from(self.sp)] = self.pc as u8;
                    self.sp = self.sp.wrapping_add(1);
                    self.iram[usize::from(self.sp)] = (self.pc >> 8) as u8;
                    let page = self.pc & 0xF800;
                    self.pc = page | (u16::from(op & 0xE0) << 3) | u16::from(lo);
                }
                _ => {}
            }
        }
    }
}

impl Stateful for MiniMcs51 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"M851", 2, |io, _| {
            self.pc.state(io);
            self.sp.state(io);
            self.a.state(io);
            self.b.state(io);
            self.psw.state(io);
            self.dptr.state(io);
            self.p0.state(io);
            self.p1.state(io);
            self.p2_latch.state(io);
            self.p2_ext.state(io);
            self.p3.state(io);
            io.bytes(&mut self.iram);
            self.prot_latch.state(io);
        });
    }
}

struct OkiBanked {
    chip: Oki6295,
    raw_rom: Vec<u8>,
    active_rom: Vec<u8>,
    bank: u8,
    present: bool,
}

impl OkiBanked {
    fn new(raw_rom: Vec<u8>, present: bool) -> Self {
        let mut s = Self {
            chip: Oki6295::new(false),
            raw_rom,
            active_rom: vec![0; 0x40000],
            bank: 0,
            present,
        };
        s.rebuild_view();
        s
    }

    fn reset(&mut self) {
        self.chip.reset();
        self.bank = 0;
        self.rebuild_view();
    }

    fn set_bank(&mut self, bank: u8) {
        let b = bank & 3;
        if b != self.bank {
            self.bank = b;
            self.rebuild_view();
        }
    }

    fn rebuild_view(&mut self) {
        self.active_rom.fill(0);
        if self.raw_rom.is_empty() {
            return;
        }
        let fixed_n = 0x30000.min(self.raw_rom.len());
        self.active_rom[..fixed_n].copy_from_slice(&self.raw_rom[..fixed_n]);
        let bank_off = 0x30000 + usize::from(self.bank) * 0x10000;
        if bank_off < self.raw_rom.len() {
            let n = 0x10000.min(self.raw_rom.len() - bank_off);
            self.active_rom[0x30000..0x30000 + n]
                .copy_from_slice(&self.raw_rom[bank_off..bank_off + n]);
        }
    }
}

struct DreamBus {
    main_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    workram: Vec<u32>,
    spriteram: Vec<u32>,
    vram: [Vec<u16>; 2],
    lineram: Vec<u16>,
    vregs: Vec<u32>,
    pal_raw: Vec<u16>,
    palette: Vec<[u8; 4]>,
    oki: [OkiBanked; 2],
    mcu: MiniMcs51,
    inputs_word: u32,
    dsw_word: u16,
    vblank_irq: bool,
}

impl DreamBus {
    fn new(
        main_rom: Vec<u8>,
        mcu_rom: Vec<u8>,
        oki1_rom: Vec<u8>,
        oki2_rom: Vec<u8>,
        dual_oki: bool,
    ) -> Self {
        Self {
            main_rom,
            mcu_rom,
            workram: vec![0; 0x20000 / 4],
            spriteram: vec![0; 0x2000 / 4],
            vram: [vec![0; 0x2000 / 2], vec![0; 0x2000 / 2]],
            lineram: vec![0; 0x400 / 2],
            vregs: vec![0; 0x1C00 / 4],
            pal_raw: vec![0; 0x1000],
            palette: vec![[0, 0, 0, 0xFF]; 0x1000],
            oki: [OkiBanked::new(oki1_rom, true), OkiBanked::new(oki2_rom, dual_oki)],
            mcu: MiniMcs51::new(),
            inputs_word: 0xFFFF_FFFF,
            dsw_word: 0xFFFF,
            vblank_irq: false,
        }
    }

    fn reset(&mut self) {
        self.workram.fill(0);
        self.spriteram.fill(0);
        self.vram[0].fill(0);
        self.vram[1].fill(0);
        self.lineram.fill(0);
        self.vregs.fill(0);
        self.pal_raw.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.oki[0].reset();
        self.oki[1].reset();
        self.mcu.reset();
        self.vblank_irq = false;
    }

    #[inline]
    fn rebuild_pal(&mut self, idx: usize) {
        let w = self.pal_raw[idx];
        let r = pal5_to_8(((w >> 10) & 0x1F) as u8);
        let g = pal5_to_8(((w >> 5) & 0x1F) as u8);
        let b = pal5_to_8((w & 0x1F) as u8);
        self.palette[idx] = [r, g, b, 0xFF];
    }

    fn rebuild_all_pal(&mut self) {
        for i in 0..self.pal_raw.len() {
            self.rebuild_pal(i);
        }
    }

    fn prot_trigger(&mut self) {
        self.mcu.p2_ext &= 0xFB;
        // MAME spins main CPU for 50 us (~66 8051 machine cycles at 16 MHz / 12).
        self.mcu.run_steps(&self.mcu_rom, 128);
    }

    fn prot_read(&mut self) -> u32 {
        let out = u32::from(self.mcu.prot_latch) << 24;
        self.mcu.p2_ext &= 0xF7;
        // MAME spins main CPU for 50 us so MCU can advance to the next byte.
        self.mcu.run_steps(&self.mcu_rom, 128);
        out
    }
}

impl m020::Bus for DreamBus {
    #[inline]
    fn read_u8(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr as usize;
        match addr {
            0x00_0000..=0x1F_FFFF => self.main_rom.get(a).copied().unwrap_or(0),
            0x40_0000..=0x40_1FFF => read_u8_from_u32(&self.spriteram, a - 0x40_0000),
            0x60_0000..=0x60_1FFF => read_u8_from_u16(&self.pal_raw, a - 0x60_0000),
            0x80_0000..=0x80_1FFF => read_u8_from_u16(&self.vram[0], a - 0x80_0000),
            0x80_2000..=0x80_3FFF => read_u8_from_u16(&self.vram[1], a - 0x80_2000),
            0x80_4000..=0x80_43FF => read_u8_from_u16(&self.lineram, a - 0x80_4000),
            0x80_4400..=0x80_5FFF => read_u8_from_u32(&self.vregs, a - 0x80_4400),
            0xC0_0000..=0xC0_0003 => (self.inputs_word >> ((3 - (addr & 3)) * 8)) as u8,
            0xC0_0004..=0xC0_0007 => {
                if (addr & 1) == 0 {
                    (self.dsw_word >> 8) as u8
                } else {
                    self.dsw_word as u8
                }
            }
            0xC0_0018 => self.oki[0].chip.read_status(),
            0xC0_0028 if self.oki[1].present => self.oki[1].chip.read_status(),
            0xC0_0030..=0xC0_0033 => {
                let w = self.prot_read();
                (w >> ((3 - (addr & 3)) * 8)) as u8
            }
            0xFE_0000..=0xFF_FFFF => read_u8_from_u32(&self.workram, a - 0xFE_0000),
            _ => 0,
        }
    }

    #[inline]
    fn read_u16(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr as usize;
        match addr {
            0x00_0000..=0x1F_FFFE => read_be16(&self.main_rom, a),
            0xFE_0000..=0xFF_FFFE => read_u16_from_u32(&self.workram, a - 0xFE_0000),
            0x40_0000..=0x40_1FFE => read_u16_from_u32(&self.spriteram, a - 0x40_0000),
            0x60_0000..=0x60_1FFE => read_u16_from_u16(&self.pal_raw, a - 0x60_0000),
            0x80_0000..=0x80_1FFE => read_u16_from_u16(&self.vram[0], a - 0x80_0000),
            0x80_2000..=0x80_3FFE => read_u16_from_u16(&self.vram[1], a - 0x80_2000),
            0x80_4000..=0x80_43FE => read_u16_from_u16(&self.lineram, a - 0x80_4000),
            0xC0_0004 | 0xC0_0006 => self.dsw_word,
            0xC0_0030 => (self.prot_read() >> 16) as u16,
            0xC0_0032 => self.prot_read() as u16,
            _ => {
                u16::from_be_bytes([self.read_u8(addr, at), self.read_u8(addr.wrapping_add(1), at)])
            }
        }
    }

    #[inline]
    fn read_u32(&mut self, addr: u32, at: u64) -> u32 {
        let a = addr as usize;
        match addr {
            0x00_0000..=0x1F_FFFC => read_be32(&self.main_rom, a),
            0xFE_0000..=0xFF_FFFC => read_u32_from_u32(&self.workram, a - 0xFE_0000),
            0x40_0000..=0x40_1FFC => read_u32_from_u32(&self.spriteram, a - 0x40_0000),
            0x80_4400..=0x80_5FFC => read_u32_from_u32(&self.vregs, a - 0x80_4400),
            0xC0_0000 => self.inputs_word,
            0xC0_0004 => (u32::from(self.dsw_word) << 16) | u32::from(self.dsw_word),
            0xC0_0030 => self.prot_read(),
            _ => {
                (u32::from(self.read_u16(addr, at)) << 16)
                    | u32::from(self.read_u16(addr.wrapping_add(2), at))
            }
        }
    }

    #[inline]
    fn fetch_u16(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr as usize;
        if a + 1 < self.main_rom.len() {
            read_be16(&self.main_rom, a)
        } else {
            self.read_u16(addr, at)
        }
    }

    #[inline]
    fn fetch_u32(&mut self, addr: u32, at: u64) -> u32 {
        let a = addr as usize;
        if a + 3 < self.main_rom.len() {
            read_be32(&self.main_rom, a)
        } else {
            self.read_u32(addr, at)
        }
    }

    #[inline]
    fn write_u8(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr as usize;
        match addr {
            0x40_0000..=0x40_1FFF => write_u8_to_u32(&mut self.spriteram, a - 0x40_0000, val),
            0x60_0000..=0x60_1FFF => {
                let off = a - 0x60_0000;
                write_u8_to_u16(&mut self.pal_raw, off, val);
                self.rebuild_pal(off >> 1);
            }
            0x80_0000..=0x80_1FFF => write_u8_to_u16(&mut self.vram[0], a - 0x80_0000, val),
            0x80_2000..=0x80_3FFF => write_u8_to_u16(&mut self.vram[1], a - 0x80_2000, val),
            0x80_4000..=0x80_43FF => write_u8_to_u16(&mut self.lineram, a - 0x80_4000, val),
            0x80_4400..=0x80_5FFF => write_u8_to_u32(&mut self.vregs, a - 0x80_4400, val),
            0xC0_000F => self.oki[0].set_bank(val),
            0xC0_0018 => {
                let rom = &self.oki[0].active_rom;
                self.oki[0].chip.write(val, rom);
            }
            0xC0_0020..=0xC0_0023 => self.prot_trigger(),
            0xC0_0028 if self.oki[1].present => {
                let rom = &self.oki[1].active_rom;
                self.oki[1].chip.write(val, rom);
            }
            0xC0_002F if self.oki[1].present => self.oki[1].set_bank(val),
            0xFE_0000..=0xFF_FFFF => write_u8_to_u32(&mut self.workram, a - 0xFE_0000, val),
            _ => {}
        }
    }

    #[inline]
    fn write_u16(&mut self, addr: u32, val: u16, at: u64) {
        let a = addr as usize;
        match addr {
            0xFE_0000..=0xFF_FFFE => write_u16_to_u32(&mut self.workram, a - 0xFE_0000, val),
            0x40_0000..=0x40_1FFE => write_u16_to_u32(&mut self.spriteram, a - 0x40_0000, val),
            0x60_0000..=0x60_1FFE if (addr & 1) == 0 => {
                let idx = (a - 0x60_0000) >> 1;
                self.pal_raw[idx] = val;
                self.rebuild_pal(idx);
            }
            0x80_0000..=0x80_1FFE => write_u16_to_u16(&mut self.vram[0], a - 0x80_0000, val),
            0x80_2000..=0x80_3FFE => write_u16_to_u16(&mut self.vram[1], a - 0x80_2000, val),
            0x80_4000..=0x80_43FE => write_u16_to_u16(&mut self.lineram, a - 0x80_4000, val),
            0xC0_0020 | 0xC0_0022 => self.prot_trigger(),
            _ => {
                self.write_u8(addr, (val >> 8) as u8, at);
                self.write_u8(addr.wrapping_add(1), val as u8, at);
            }
        }
    }

    #[inline]
    fn write_u32(&mut self, addr: u32, val: u32, at: u64) {
        let a = addr as usize;
        match addr {
            0xFE_0000..=0xFF_FFFC => write_u32_to_u32(&mut self.workram, a - 0xFE_0000, val),
            0x40_0000..=0x40_1FFC => write_u32_to_u32(&mut self.spriteram, a - 0x40_0000, val),
            0x80_4400..=0x80_5FFC => write_u32_to_u32(&mut self.vregs, a - 0x80_4400, val),
            0xC0_0020 | 0xC0_0022 => self.prot_trigger(),
            _ => {
                self.write_u16(addr, (val >> 16) as u16, at);
                self.write_u16(addr.wrapping_add(2), val as u16, at);
            }
        }
    }

    #[inline]
    fn ipl(&mut self, _at: u64) -> u8 {
        if self.vblank_irq { 4 } else { 0 }
    }

    #[inline]
    fn next_interrupt(&mut self, _at: u64) -> u64 {
        // The level changes only between runs (with `invalidate_irq_cache`) and on acknowledge; a
        // masked level is looked at again when `SR` changes.
        u64::MAX
    }

    #[inline]
    fn acknowledge_irq(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 4 {
            self.vblank_irq = false;
        }
        None
    }

    #[inline]
    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }

    /// The program ROM and the work RAM (MAME `dreamwld.cpp` `dreamwld_map`).
    fn read_is_pure(&self, addr: u32) -> bool {
        matches!(addr, 0x00_0000..=0x1F_FFFF | 0xFE_0000..=0xFF_FFFF)
    }

    fn write_is_plain(&self, addr: u32) -> bool {
        matches!(addr, 0xFE_0000..=0xFF_FFFF)
    }
}

/// SemiCom 68020 (`dreamwld`) arcade board driver.
pub struct DreamwldDriver {
    desc: &'static RomSetDesc,
    cpu: m020::Cpu,
    bus: DreamBus,
    gfx1_rom: Vec<u8>,
    gfx2_rom: Vec<u8>,
    spritelut: Vec<u16>,
    spritebuf: [Vec<u32>; 2],
    fb: Framebuffer,
    mixer: AudioMixer,
    raw_audio: Vec<i16>,
    free_play: bool,
    dip_a: u8,
    dip_b: u8,
    cpu_speed_pct: u32,
    oki_frac: u64,
}

impl DreamwldDriver {
    /// Creates a new `dreamwld` driver instance from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let mcu_rom = rom_set.region("mcu").unwrap_or(&[]).to_vec();
        let oki1_rom = rom_set.region("oki1").unwrap_or(&[]).to_vec();
        let oki2_rom = rom_set.region("oki2").unwrap_or(&[]).to_vec();
        let dual_oki = matches!(rom_set.desc.shortname, "cutefght" | "dreamwld");
        let gfx1_rom = rom_set.region("gfx1").unwrap_or(&[]).to_vec();
        let gfx2_rom = rom_set.region("gfx2").unwrap_or(&[]).to_vec();
        let lut_bytes = rom_set.region("spritelut").unwrap_or(&[]);
        // MAME `spritelut` is a default little-endian ROM_REGION read via `as_u16()`.
        let spritelut: Vec<u16> =
            lut_bytes.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();

        let mut drv = Self {
            desc: rom_set.desc,
            cpu: m020::Cpu::new(Model::Mc68ec020),
            bus: DreamBus::new(main_rom, mcu_rom, oki1_rom, oki2_rom, dual_oki),
            gfx1_rom,
            gfx2_rom,
            spritelut,
            spritebuf: [vec![0; 0x2000 / 4], vec![0; 0x2000 / 4]],
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            raw_audio: Vec::with_capacity(512),
            free_play: config.free_play,
            dip_a: config.dip_a,
            dip_b: config.dip_b,
            cpu_speed_pct: config.cpu_speed_percent.clamp(25, 400),
            oki_frac: 0,
        };
        drv.reset();
        Ok(drv)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut w = 0xFFFF_FFFFu32;
        if p1.has(ArcadePad::COIN) {
            w &= !0x0000_0001;
        }
        if p2.has(ArcadePad::COIN) {
            w &= !0x0000_0002;
        }
        if p2.has(ArcadePad::START) {
            w &= !0x0001_0000;
        }
        if p2.has(ArcadePad::BTN3) {
            w &= !0x0002_0000;
        }
        if p2.has(ArcadePad::BTN2) {
            w &= !0x0004_0000;
        }
        if p2.has(ArcadePad::BTN1) {
            w &= !0x0008_0000;
        }
        if p2.has(ArcadePad::LEFT) {
            w &= !0x0010_0000;
        }
        if p2.has(ArcadePad::RIGHT) {
            w &= !0x0020_0000;
        }
        if p2.has(ArcadePad::DOWN) {
            w &= !0x0040_0000;
        }
        if p2.has(ArcadePad::UP) {
            w &= !0x0080_0000;
        }
        if p1.has(ArcadePad::START) {
            w &= !0x0100_0000;
        }
        if p1.has(ArcadePad::BTN3) {
            w &= !0x0200_0000;
        }
        if p1.has(ArcadePad::BTN2) {
            w &= !0x0400_0000;
        }
        if p1.has(ArcadePad::BTN1) {
            w &= !0x0800_0000;
        }
        if p1.has(ArcadePad::LEFT) {
            w &= !0x1000_0000;
        }
        if p1.has(ArcadePad::RIGHT) {
            w &= !0x2000_0000;
        }
        if p1.has(ArcadePad::DOWN) {
            w &= !0x4000_0000;
        }
        if p1.has(ArcadePad::UP) {
            w &= !0x8000_0000;
        }
        self.bus.inputs_word = w;

        let mut dsw_lo = if self.dip_a != 0 { !self.dip_a } else { 0xFF };
        if self.free_play {
            dsw_lo &= !0x80;
        }
        let mut dsw_hi = if self.dip_b != 0 { !self.dip_b } else { 0xFE };
        if p1.has(ArcadePad::TEST) || input.service_active {
            dsw_hi &= !0x80;
        }
        self.bus.dsw_word = (u16::from(dsw_hi) << 8) | u16::from(dsw_lo);
    }

    fn render_tilemap(&mut self, layer: usize, opaque: bool) {
        if self.gfx2_rom.is_empty() {
            return;
        }
        let tile_count = self.gfx2_rom.len() >> 7;
        if tile_count == 0 {
            return;
        }
        let scrolly = self.bus.vregs[layer * 2].wrapping_add(32) as usize;
        let scrollx_base =
            self.bus.vregs[layer * 2 + 1].wrapping_add(if layer == 1 { 2 } else { 0 }) as usize;
        let ctrl = self.bus.vregs[4 + layer];
        let tilebank = (((ctrl >> 6) & 1) as usize) << 13;
        let wide_mode = (ctrl & 0x0400) != 0;
        let map_w_tiles = if wide_mode { 128usize } else { 64usize };
        let map_h_tiles = if wide_mode { 32usize } else { 64usize };
        let x_mask = (map_w_tiles << 4) - 1;
        let y_mask = (map_h_tiles << 4) - 1;
        let row_shift = if wide_mode { 7 } else { 6 };
        let linescroll = (ctrl & 0x0300) != 0;
        let tile_rowscroll = ((ctrl & 0x0200) >> 7) as usize;
        let line_off = layer * 0x100;
        let vram = &self.bus.vram[layer];
        let pal = &self.bus.palette;
        let pal_layer_base = 0x800 + layer * 0x400;

        let w = SCREEN_W as usize;
        let h = SCREEN_H as usize;
        let rgba = self.fb.rgba_mut();

        for y in 0..h {
            let line_add = if linescroll {
                usize::from(self.bus.lineram[line_off + (((y + 32) & 0xFF) >> tile_rowscroll)])
            } else {
                0
            };
            let sy = (y + scrolly) & y_mask;
            let ty = sy >> 4;
            let py = sy & 15;
            let row_base = ty << row_shift;
            let dst_row = &mut rgba[y * w * 4..(y + 1) * w * 4];
            let mut x = 0usize;
            while x < w {
                let sx = (x + scrollx_base + line_add) & x_mask;
                let tx = sx >> 4;
                let px0 = sx & 15;
                let span = (16 - px0).min(w - x);
                let entry = vram[(row_base + tx) & 0xFFF];
                let code = ((usize::from(entry) & 0x1FFF) | tilebank) % tile_count;
                let col = usize::from(entry >> 13);
                let pal_base = pal_layer_base + col * 16;
                let tile_row = (code << 7) + (py << 3);
                let dst_slice = &mut dst_row[x * 4..(x + span) * 4];
                for (dx, dst_px) in dst_slice.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    let px = px0 + dx;
                    let b = self.gfx2_rom[tile_row + (px >> 1)];
                    let pen = if (px & 1) == 0 { b >> 4 } else { b & 0x0F };
                    if opaque || pen != 0 {
                        *dst_px = pal[(pal_base + usize::from(pen)) & 0xFFF];
                    }
                }
                x += span;
            }
        }
    }

    fn render_sprites(&mut self) {
        if self.gfx1_rom.is_empty() || self.spritelut.is_empty() {
            return;
        }
        let tile_count = self.gfx1_rom.len() >> 7;
        if tile_count == 0 {
            return;
        }
        let lut_len = self.spritelut.len();
        let w = SCREEN_W as i32;
        let h = SCREEN_H as i32;
        let pal = &self.bus.palette;
        let rgba = self.fb.rgba_mut();
        let spr = &self.spritebuf[0];

        for i in (0..(0x1000 / 4)).step_by(2) {
            let s0 = spr[i];
            let s1 = spr[i + 1];
            let mut xpos = ((s0 & 0x1FF) as i32 + 4) & 0x1FF;
            let mut ypos = ((s0 >> 16) & 0x1FF) as i32;
            let xsize = ((s0 >> 9) & 7) as i32;
            let ysize = ((s0 >> 25) & 7) as i32;
            let mut tileno = (s1 & 0x0001_FFFF) as usize;
            let col = ((s1 >> 24) & 0x3F) as usize;
            let xflip = (s1 & 0x4000_0000) != 0;
            let yflip = (s1 & 0x8000_0000) != 0;

            let xinc = if xflip { -16 } else { 16 };
            let yinc = if yflip { -16 } else { 16 };
            if xflip {
                xpos += 16 * xsize;
            }
            if yflip {
                ypos += 16 * ysize;
            }
            xpos -= 16;

            let pal_base = col * 16;
            for yct in 0..=ysize {
                let mut sy = (ypos + yct * yinc) & 0x1FF;
                if sy >= 0x1F0 {
                    sy -= 0x200;
                }
                for xct in 0..=xsize {
                    let code = usize::from(self.spritelut[tileno % lut_len]) % tile_count;
                    tileno += 1;
                    let mut sx = (xpos + xct * xinc) & 0x1FF;
                    if sx >= 0x1F0 {
                        sx -= 0x200;
                    }
                    if sx >= w || sx + 16 <= 0 || sy >= h || sy + 16 <= 0 {
                        continue;
                    }
                    let y0 = (-sy).max(0) as usize;
                    let y1 = (h - sy).min(16) as usize;
                    let x0 = (-sx).max(0) as usize;
                    let x1 = (w - sx).min(16) as usize;
                    let tile_base = code << 7;
                    for ty in y0..y1 {
                        let py = if yflip { 15 - ty } else { ty };
                        let src_row = tile_base + (py << 3);
                        let dst_row = ((sy + ty as i32) as usize) * (w as usize);
                        for tx in x0..x1 {
                            let px = if xflip { 15 - tx } else { tx };
                            let b = self.gfx1_rom[src_row + (px >> 1)];
                            let pen = if (px & 1) == 0 { b >> 4 } else { b & 0x0F };
                            if pen != 0 {
                                let o = (dst_row + (sx + tx as i32) as usize) * 4;
                                rgba[o..o + 4]
                                    .copy_from_slice(&pal[(pal_base + usize::from(pen)) & 0xFFF]);
                            }
                        }
                    }
                }
            }
        }
    }

    fn render_frame(&mut self) {
        self.render_tilemap(0, true);
        self.render_tilemap(1, false);
        self.render_sprites();
    }

    fn step_audio(&mut self, main_cycles: u64, render_audio: bool) {
        let num = main_cycles * OKI_CLOCK_HZ + self.oki_frac;
        let denom = MAIN_CLOCK_HZ * OKI_DIVIDER;
        let samples = (num / denom) as usize;
        self.oki_frac = num % denom;

        if render_audio {
            self.raw_audio.clear();
            for _ in 0..samples {
                let mut s =
                    i32::from(self.bus.oki[0].chip.step_sample(&self.bus.oki[0].active_rom));
                if self.bus.oki[1].present {
                    s += i32::from(self.bus.oki[1].chip.step_sample(&self.bus.oki[1].active_rom));
                }
                self.raw_audio.push(s.clamp(-32768, 32767) as i16);
            }
            self.mixer.begin_frame(AUDIO_FRAMES_PER_VIDEO_FRAME);
            self.mixer.mix_resampled_mono(&self.raw_audio, route(1.0, MSM6295));
            self.mixer.finish_frame(false);
        } else {
            for _ in 0..samples {
                let _ = self.bus.oki[0].chip.step_sample(&self.bus.oki[0].active_rom);
                if self.bus.oki[1].present {
                    let _ = self.bus.oki[1].chip.step_sample(&self.bus.oki[1].active_rom);
                }
            }
        }
    }
}

impl ArcadeDriver for DreamwldDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let okis = if self.bus.oki[1].present { "2x OKI6295" } else { "1x OKI6295" };
        format!("MC68EC020 @ 16 MHz, AT89C52 MCU, {okis} @ 1 MHz, 308x224 @ 57.79 Hz")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let eff_clock = (MAIN_CLOCK_HZ * u64::from(self.cpu_speed_pct)) / 100;
        let (start, end) =
            frame::bounds_rate(self.cpu.cycles(), eff_clock, FRAME_HZ_NUM, FRAME_HZ_DEN);
        if start >= 0 {
            self.bus.vblank_irq = true;
            self.cpu.invalidate_irq_cache();
            let [buf0, buf1] = &mut self.spritebuf;
            buf1.copy_from_slice(buf0);
            buf0.copy_from_slice(&self.bus.spriteram);
        }
        let start_cyc = self.cpu.cycles();
        // Run the AT89C52 protection MCU alongside the 68EC020 (~12,000 instructions/frame at 16 MHz / 12).
        self.bus.mcu.run_steps(&self.bus.mcu_rom, 12_000);
        self.cpu.run(&mut self.bus, end);
        let ran = self.cpu.cycles().saturating_sub(start_cyc);
        self.step_audio(ran.max(1), render_audio);
        if render_video {
            self.render_frame();
        }
    }

    fn reset(&mut self) {
        self.bus.reset();
        self.cpu.reset(&mut self.bus);
        self.spritebuf[0].fill(0);
        self.spritebuf[1].fill(0);
        self.mixer.reset();
        self.oki_frac = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: SCREEN_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.free_play = config.free_play;
        self.dip_a = config.dip_a;
        self.dip_b = config.dip_b;
        self.cpu_speed_pct = config.cpu_speed_percent.clamp(25, 400);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DRMW", 1, |io, _| {
            self.cpu.state(io);
            self.bus.workram.state(io);
            self.bus.spriteram.state(io);
            self.bus.vram[0].state(io);
            self.bus.vram[1].state(io);
            self.bus.lineram.state(io);
            self.bus.vregs.state(io);
            self.bus.pal_raw.state(io);
            self.bus.oki[0].chip.state(io);
            self.bus.oki[0].bank.state(io);
            self.bus.oki[1].chip.state(io);
            self.bus.oki[1].bank.state(io);
            self.bus.mcu.state(io);
            self.bus.vblank_irq.state(io);
            self.spritebuf[0].state(io);
            self.spritebuf[1].state(io);
            self.oki_frac.state(io);
            if io.loading() {
                self.bus.rebuild_all_pal();
                self.bus.oki[0].rebuild_view();
                self.bus.oki[1].rebuild_view();
            }
        });
    }
}
