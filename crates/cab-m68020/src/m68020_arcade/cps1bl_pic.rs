//! Capcom CPS-1 single-board PIC16C57 bootlegs (`cps1bl_pic`) arcade board driver.
//!
//! Covers all 10 audited MAME `mame0289` sets in `src/mame/capcom/cps1bl_pic.cpp`:
//! `dinopic`, `dinopic2`, `dinopic3`, `jurassic99`, `punipic`, `punipic2`, `punipic3`,
//! `slampic`, `slampic2`, and `wofpic`.
//!
//! Hardware facts derived from audited MAME `mame0289`:
//! - `src/mame/capcom/cps1bl_pic.cpp` (BSD-3-Clause, copyright David Haywood)
//! - `src/mame/capcom/fcrash.h` & `fcrash.cpp` (BSD-3-Clause, copyright David Haywood)
//!
//! Reuses `cab_cps1::cps1::{eeprom::Eeprom93c46, rom_layout, video}` for 64-bit planar
//! GFX unpacking, CPS-1 tile decoding, 93C46 8-bit EEPROM, and brightness palette math.

use cab_board::frame;
use cab_cps1::cps1::eeprom::Eeprom93c46;
use cab_cps1::cps1::rom_layout::{ChunkMode, RegionLayout, RegionOp, unpack_region};
use cab_cps1::cps1::video::{
    GFXRAM_WORDS, PALETTE_ENTRIES, SCREEN_HEIGHT, SCREEN_WIDTH, cps_a, decode_cps1_color,
    decode_gfx_chunky,
};
use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000 as m68k;
use forge_oki6295::Oki6295;
use forge_pic16c5x::{self as pic, Variant as PicVariant};
use forge_state::{StateIo, Stateful};

use crate::m68020_arcade::shared::{
    pal4_to_8, read_be16, read_u8_from_u16, write_u8_to_u16, write_u16_to_u16,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

const OKI_CLOCK_HZ: u64 = 1_000_000;
const PIC_INST_RATE_HZ: u64 = 30_000_000 / 8 / 4; // 3.75 MHz / 4 = 937.5 kHz
const AUDIO_FRAMES_PER_VIDEO_FRAME: usize = (DEFAULT_SAMPLE_RATE as usize) / 60;
const VIS_X0: i32 = 64;
const VIS_Y0: i32 = 16;

const fn rom_entry(
    name: &'static str,
    size: usize,
    crc32: u32,
    offset: usize,
    flags: RomFlags,
) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags }
}

// Linear GFX ROMs unpacked at startup via `cab_cps1::cps1::rom_layout`.
static DINOPIC_MAIN: [RomEntry; 4] = [
    rom_entry("3.bin", 0x080000, 0x13df_eb08, 0x000001, RomFlags::SKIP_1),
    rom_entry("5.bin", 0x080000, 0x96df_cbf1, 0x000000, RomFlags::SKIP_1),
    rom_entry("2.bin", 0x080000, 0x0e40_58ba, 0x100001, RomFlags::SKIP_1),
    rom_entry("7.bin", 0x080000, 0x6133_f349, 0x100000, RomFlags::SKIP_1),
];
static DINOPIC_GFX: [RomEntry; 8] = [
    rom_entry("4.bin", 0x080000, 0xf3c2_c98d, 0x000000, RomFlags::NONE),
    rom_entry("8.bin", 0x080000, 0xd574_befc, 0x080000, RomFlags::NONE),
    rom_entry("9.bin", 0x080000, 0x55ef_0adc, 0x100000, RomFlags::NONE),
    rom_entry("6.bin", 0x080000, 0xcc08_05fc, 0x180000, RomFlags::NONE),
    rom_entry("13.bin", 0x080000, 0x1371_f714, 0x200000, RomFlags::NONE),
    rom_entry("12.bin", 0x080000, 0xb284_c4a7, 0x280000, RomFlags::NONE),
    rom_entry("11.bin", 0x080000, 0xb7ad_3394, 0x300000, RomFlags::NONE),
    rom_entry("10.bin", 0x080000, 0x8884_7705, 0x380000, RomFlags::NONE),
];
static DINOPIC_PIC: [RomEntry; 1] = [rom_entry(
    "pic16c57-rp",
    0x002d4c,
    0x5a6d_393c,
    0x000000,
    RomFlags::BAD_DUMP.with(RomFlags::OPTIONAL),
)];
static DINOPIC_OKI: [RomEntry; 1] =
    [rom_entry("1.bin", 0x080000, 0x7d92_1309, 0x000000, RomFlags::NONE)];
static DINOPIC_REGIONS: [RomRegionDesc; 4] = [
    RomRegionDesc { name: "maincpu", total_size: 0x400000, fill_byte: 0, entries: &DINOPIC_MAIN },
    RomRegionDesc { name: "gfx", total_size: 0x400000, fill_byte: 0, entries: &DINOPIC_GFX },
    RomRegionDesc { name: "pic", total_size: 0x002d4c, fill_byte: 0, entries: &DINOPIC_PIC },
    RomRegionDesc { name: "oki", total_size: 0x080000, fill_byte: 0, entries: &DINOPIC_OKI },
];

static DINOPIC2_MAIN: [RomEntry; 4] = [
    rom_entry("27c4000-m12374r-2.bin", 0x080000, 0x13df_eb08, 0x000001, RomFlags::SKIP_1),
    rom_entry("27c4000-m12481.bin", 0x080000, 0x96df_cbf1, 0x000000, RomFlags::SKIP_1),
    rom_entry("27c4000-m12374r-1.bin", 0x080000, 0x0e40_58ba, 0x100001, RomFlags::SKIP_1),
    rom_entry("27c4000-m12374r-3.bin", 0x080000, 0x6133_f349, 0x100000, RomFlags::SKIP_1),
];
static DINOPIC2_GFX: [RomEntry; 8] = [
    rom_entry("27c4000-m12481-4.bin", 0x080000, 0xf3c2_c98d, 0x000000, RomFlags::NONE),
    rom_entry("27c4000-m12481-3.bin", 0x080000, 0xa0e1_f6e0, 0x080000, RomFlags::NONE),
    rom_entry("27c4000-m12481-2.bin", 0x080000, 0x55ef_0adc, 0x100000, RomFlags::NONE),
    rom_entry("27c4000-m12481-1.bin", 0x080000, 0xcc08_05fc, 0x180000, RomFlags::NONE),
    rom_entry("27c4000-m12481-8.bin", 0x080000, 0x1371_f714, 0x200000, RomFlags::NONE),
    rom_entry("27c4000-m12481-7.bin", 0x080000, 0xb284_c4a7, 0x280000, RomFlags::NONE),
    rom_entry("27c4000-m12481-6.bin", 0x080000, 0xb7ad_3394, 0x300000, RomFlags::NONE),
    rom_entry("27c4000-m12481-5.bin", 0x080000, 0x8884_7705, 0x380000, RomFlags::NONE),
];
static DINOPIC2_PIC: [RomEntry; 1] = [rom_entry(
    "pic16c57-xt.hex",
    0x0026cc,
    0xa6a5_eac4,
    0x000000,
    RomFlags::BAD_DUMP.with(RomFlags::OPTIONAL),
)];
static DINOPIC2_OKI: [RomEntry; 1] =
    [rom_entry("27c4000-m12623.bin", 0x080000, 0x7d92_1309, 0x000000, RomFlags::NONE)];
static DINOPIC2_REGIONS: [RomRegionDesc; 4] = [
    RomRegionDesc { name: "maincpu", total_size: 0x400000, fill_byte: 0, entries: &DINOPIC2_MAIN },
    RomRegionDesc { name: "gfx", total_size: 0x400000, fill_byte: 0, entries: &DINOPIC2_GFX },
    RomRegionDesc { name: "pic", total_size: 0x0026cc, fill_byte: 0, entries: &DINOPIC2_PIC },
    RomRegionDesc { name: "oki", total_size: 0x080000, fill_byte: 0, entries: &DINOPIC2_OKI },
];

static DINOPIC3_MAIN: [RomEntry; 2] = [
    rom_entry("tk1-305_27c800.bin", 0x100000, 0xaa46_8337, 0x000000, RomFlags::SWAP_16),
    rom_entry("tk1-204_27c800.bin", 0x100000, 0x0efd_1ddb, 0x100000, RomFlags::SWAP_16),
];
static DINOPIC3_GFX: [RomEntry; 2] = [
    rom_entry("tb416-02_27c160.bin", 0x200000, 0xbfd0_1d21, 0x000000, RomFlags::NONE),
    rom_entry("tb415-01_27c160.bin", 0x200000, 0xef50_8ec5, 0x200000, RomFlags::NONE),
];
static DINOPIC3_PIC: [RomEntry; 1] =
    [rom_entry("pic16c57.bin", 0x001000, 0, 0x000000, RomFlags::NO_DUMP.with(RomFlags::OPTIONAL))];
static DINOPIC3_OKI: [RomEntry; 1] =
    [rom_entry("ti-i_27c040.bin", 0x080000, 0x7d92_1309, 0x000000, RomFlags::NONE)];
static DINOPIC3_REGIONS: [RomRegionDesc; 4] = [
    RomRegionDesc { name: "maincpu", total_size: 0x400000, fill_byte: 0, entries: &DINOPIC3_MAIN },
    RomRegionDesc { name: "gfx", total_size: 0x400000, fill_byte: 0, entries: &DINOPIC3_GFX },
    RomRegionDesc { name: "pic", total_size: 0x001000, fill_byte: 0, entries: &DINOPIC3_PIC },
    RomRegionDesc { name: "oki", total_size: 0x080000, fill_byte: 0, entries: &DINOPIC3_OKI },
];

static JURASSIC_MAIN: [RomEntry; 2] = [
    rom_entry("210204_rom2.bin", 0x100000, 0x3f71_3043, 0x000000, RomFlags::SWAP_16),
    rom_entry("210105a_rom1.bin", 0x100000, 0xe629_4edf, 0x100000, RomFlags::SWAP_16),
];
static JURASSIC_GFX: [RomEntry; 2] = [
    rom_entry("210101a_cda2.bin", 0x200000, 0x3f16_7412, 0x000000, RomFlags::NONE),
    rom_entry("210102_cdb2.bin", 0x200000, 0x8a69_20d8, 0x200000, RomFlags::NONE),
];
static JURASSIC_PIC: [RomEntry; 1] = [rom_entry(
    "em78p447ap.u28",
    0x001000,
    0,
    0x000000,
    RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
)];
static JURASSIC_OKI: [RomEntry; 1] =
    [rom_entry("21003_u27.bin", 0x080000, 0x7d92_1309, 0x000000, RomFlags::NONE)];
static JURASSIC_REGIONS: [RomRegionDesc; 4] = [
    RomRegionDesc { name: "maincpu", total_size: 0x400000, fill_byte: 0, entries: &JURASSIC_MAIN },
    RomRegionDesc { name: "gfx", total_size: 0x400000, fill_byte: 0, entries: &JURASSIC_GFX },
    RomRegionDesc { name: "pic", total_size: 0x001000, fill_byte: 0, entries: &JURASSIC_PIC },
    RomRegionDesc { name: "oki", total_size: 0x080000, fill_byte: 0, entries: &JURASSIC_OKI },
];

static PUNIPIC_MAIN: [RomEntry; 4] = [
    rom_entry("cpu5.bin", 0x080000, 0xc315_1563, 0x000000, RomFlags::SKIP_1),
    rom_entry("cpu3.bin", 0x080000, 0x8c25_93ac, 0x000001, RomFlags::SKIP_1),
    rom_entry("cpu4.bin", 0x080000, 0x665a_5485, 0x100000, RomFlags::SKIP_1),
    rom_entry("cpu2.bin", 0x080000, 0xd7b1_3f39, 0x100001, RomFlags::SKIP_1),
];
static PUNIPIC_GFX: [RomEntry; 8] = [
    rom_entry("gfx9.bin", 0x080000, 0x9b9a_887a, 0x000000, RomFlags::NONE),
    rom_entry("gfx8.bin", 0x080000, 0x2b94_287a, 0x080000, RomFlags::NONE),
    rom_entry("gfx7.bin", 0x080000, 0xe9bd_74f5, 0x100000, RomFlags::NONE),
    rom_entry("gfx6.bin", 0x080000, 0xa5e1_c8a4, 0x180000, RomFlags::NONE),
    rom_entry("gfx13.bin", 0x080000, 0x6d75_a193, 0x200000, RomFlags::NONE),
    rom_entry("gfx12.bin", 0x080000, 0xa3c2_05c1, 0x280000, RomFlags::NONE),
    rom_entry("gfx11.bin", 0x080000, 0x22f2_ec92, 0x300000, RomFlags::NONE),
    rom_entry("gfx10.bin", 0x080000, 0x7639_74c9, 0x380000, RomFlags::NONE),
];
static PUNIPIC_PIC: [RomEntry; 1] =
    [rom_entry("pic16c57.bin", 0x001000, 0x22e1_a720, 0x000000, RomFlags::NONE)];
static PUNIPIC_OKI: [RomEntry; 1] =
    [rom_entry("sound.bin", 0x080000, 0xaeec_9dc6, 0x000000, RomFlags::NONE)];
static PUNIPIC_REGIONS: [RomRegionDesc; 4] = [
    RomRegionDesc { name: "maincpu", total_size: 0x400000, fill_byte: 0, entries: &PUNIPIC_MAIN },
    RomRegionDesc { name: "gfx", total_size: 0x400000, fill_byte: 0, entries: &PUNIPIC_GFX },
    RomRegionDesc { name: "pic", total_size: 0x001000, fill_byte: 0, entries: &PUNIPIC_PIC },
    RomRegionDesc { name: "oki", total_size: 0x080000, fill_byte: 0, entries: &PUNIPIC_OKI },
];

static PUNIPIC2_MAIN: [RomEntry; 4] = [
    rom_entry("prg4.bin", 0x080000, 0xc315_1563, 0x000000, RomFlags::SKIP_1),
    rom_entry("prg3.bin", 0x080000, 0x8c25_93ac, 0x000001, RomFlags::SKIP_1),
    rom_entry("prg2.bin", 0x080000, 0x665a_5485, 0x100000, RomFlags::SKIP_1),
    rom_entry("prg1.bin", 0x080000, 0xd7b1_3f39, 0x100001, RomFlags::SKIP_1),
];
static PUNIPIC2_GFX: [RomEntry; 2] = [
    rom_entry("pu11256.bin", 0x200000, 0x6581_faea, 0x000000, RomFlags::NONE),
    rom_entry("pu13478.bin", 0x200000, 0x6161_3de4, 0x200000, RomFlags::NONE),
];
static PUNIPIC2_USER1: [RomEntry; 1] =
    [rom_entry("93c46.bin", 0x000080, 0x36ab_4e7d, 0x000000, RomFlags::OPTIONAL)];
static PUNIPIC2_REGIONS: [RomRegionDesc; 5] = [
    RomRegionDesc { name: "maincpu", total_size: 0x400000, fill_byte: 0, entries: &PUNIPIC2_MAIN },
    RomRegionDesc { name: "gfx", total_size: 0x400000, fill_byte: 0, entries: &PUNIPIC2_GFX },
    RomRegionDesc { name: "pic", total_size: 0x001000, fill_byte: 0, entries: &PUNIPIC_PIC },
    RomRegionDesc { name: "oki", total_size: 0x080000, fill_byte: 0, entries: &PUNIPIC_OKI },
    RomRegionDesc {
        name: "user1",
        total_size: 0x000080,
        fill_byte: 0xFF,
        entries: &PUNIPIC2_USER1,
    },
];

static PUNIPIC3_MAIN: [RomEntry; 4] = [
    rom_entry("psb5b.rom", 0x080000, 0x58f4_2c05, 0x000000, RomFlags::SKIP_1),
    rom_entry("psb3b.rom", 0x080000, 0x9011_3db4, 0x000001, RomFlags::SKIP_1),
    rom_entry("psb4a.rom", 0x080000, 0x665a_5485, 0x100000, RomFlags::SKIP_1),
    rom_entry("psb2a.rom", 0x080000, 0xd7b1_3f39, 0x100001, RomFlags::SKIP_1),
];
static PUNIPIC3_GFX: [RomEntry; 2] = [
    rom_entry("psb-a.rom", 0x200000, 0x57f0_f5e3, 0x000000, RomFlags::NONE),
    rom_entry("psb-b.rom", 0x200000, 0xd9eb_867e, 0x200000, RomFlags::NONE),
];
static PUNIPIC3_REGIONS: [RomRegionDesc; 2] = [
    RomRegionDesc { name: "maincpu", total_size: 0x400000, fill_byte: 0, entries: &PUNIPIC3_MAIN },
    RomRegionDesc { name: "gfx", total_size: 0x400000, fill_byte: 0, entries: &PUNIPIC3_GFX },
];

static SLAMPIC_MAIN: [RomEntry; 4] = [
    rom_entry("5.bin", 0x080000, 0x7dba_63cd, 0x000000, RomFlags::SKIP_1),
    rom_entry("3.bin", 0x080000, 0xd866_71f3, 0x000001, RomFlags::SKIP_1),
    rom_entry("4.bin", 0x080000, 0xd14d_0e42, 0x100000, RomFlags::SKIP_1),
    rom_entry("2.bin", 0x080000, 0x3806_3cd8, 0x100001, RomFlags::SKIP_1),
];
static SLAMPIC_GFX: [RomEntry; 12] = [
    rom_entry("9.bin", 0x080000, 0xdc14_0351, 0x000000, RomFlags::NONE),
    rom_entry("8.bin", 0x080000, 0x9ae8_8035, 0x080000, RomFlags::NONE),
    rom_entry("7.bin", 0x080000, 0x5321_f759, 0x100000, RomFlags::NONE),
    rom_entry("6.bin", 0x080000, 0xc8eb_5f76, 0x180000, RomFlags::NONE),
    rom_entry("17.bin", 0x080000, 0x2165_2214, 0x200000, RomFlags::NONE),
    rom_entry("16.bin", 0x080000, 0xd49d_2eb0, 0x280000, RomFlags::NONE),
    rom_entry("15.bin", 0x080000, 0x0d98_bfd6, 0x300000, RomFlags::NONE),
    rom_entry("14.bin", 0x080000, 0x8072_84f1, 0x380000, RomFlags::NONE),
    rom_entry("13.bin", 0x080000, 0x2935_79c5, 0x400000, RomFlags::NONE),
    rom_entry("12.bin", 0x080000, 0xc372_7ce7, 0x480000, RomFlags::NONE),
    rom_entry("11.bin", 0x080000, 0x2919_883b, 0x500000, RomFlags::NONE),
    rom_entry("10.bin", 0x080000, 0xf538_e620, 0x580000, RomFlags::NONE),
];
static SLAMPIC_PIC: [RomEntry; 1] = [rom_entry(
    "pic16c57-xt-p.bin",
    0x002000,
    0xaeae_5ccc,
    0x000000,
    RomFlags::BAD_DUMP.with(RomFlags::OPTIONAL),
)];
static SLAMPIC_OKI: [RomEntry; 1] =
    [rom_entry("18.bin", 0x080000, 0x73a0_c11c, 0x000000, RomFlags::NONE)];
static SLAMPIC_AUDIOROM: [RomEntry; 1] = [rom_entry(
    "mb_qa.5k",
    0x020000,
    0xe21a_03c4,
    0x000000,
    RomFlags::BAD_DUMP.with(RomFlags::OPTIONAL),
)];
static SLAMPIC_REGIONS: [RomRegionDesc; 5] = [
    RomRegionDesc { name: "maincpu", total_size: 0x400000, fill_byte: 0, entries: &SLAMPIC_MAIN },
    RomRegionDesc { name: "gfx", total_size: 0x600000, fill_byte: 0, entries: &SLAMPIC_GFX },
    RomRegionDesc { name: "pic", total_size: 0x002000, fill_byte: 0, entries: &SLAMPIC_PIC },
    RomRegionDesc { name: "oki", total_size: 0x080000, fill_byte: 0, entries: &SLAMPIC_OKI },
    RomRegionDesc {
        name: "audiorom_raw",
        total_size: 0x020000,
        fill_byte: 0,
        entries: &SLAMPIC_AUDIOROM,
    },
];

static SLAMPIC2_MAIN: [RomEntry; 4] = [
    rom_entry("4.bin", 0x080000, 0x105c_fefd, 0x000000, RomFlags::SKIP_1),
    rom_entry("2.bin", 0x080000, 0x6026_c95e, 0x000001, RomFlags::SKIP_1),
    rom_entry("3.bin", 0x080000, 0x0eff_a84a, 0x100000, RomFlags::SKIP_1),
    rom_entry("1.bin", 0x080000, 0x8fcb_683a, 0x100001, RomFlags::SKIP_1),
];
static SLAMPIC2_GFX: [RomEntry; 12] = [
    rom_entry("rom7.bin", 0x080000, 0xb566_9ad3, 0x000000, RomFlags::NONE),
    rom_entry("rom8.bin", 0x080000, 0xf07a_6085, 0x080000, RomFlags::NONE),
    rom_entry("rom5.bin", 0x080000, 0x5321_f759, 0x100000, RomFlags::NONE),
    rom_entry("rom6.bin", 0x080000, 0xc8eb_5f76, 0x180000, RomFlags::NONE),
    rom_entry("rom11.bin", 0x080000, 0x2165_2214, 0x200000, RomFlags::NONE),
    rom_entry("rom12.bin", 0x080000, 0xd49d_2eb0, 0x280000, RomFlags::NONE),
    rom_entry("rom9.bin", 0x080000, 0x0d98_bfd6, 0x300000, RomFlags::NONE),
    rom_entry("rom10.bin", 0x080000, 0x8072_84f1, 0x380000, RomFlags::NONE),
    rom_entry("rom15.bin", 0x080000, 0x2935_79c5, 0x400000, RomFlags::NONE),
    rom_entry("rom16.bin", 0x080000, 0xc372_7ce7, 0x480000, RomFlags::NONE),
    rom_entry("rom13.bin", 0x080000, 0x2919_883b, 0x500000, RomFlags::NONE),
    rom_entry("rom14.bin", 0x080000, 0xf538_e620, 0x580000, RomFlags::NONE),
];
static SLAMPIC2_PIC: [RomEntry; 1] = [rom_entry(
    "pic_u33.bin",
    0x001007,
    0x6dba_4094,
    0x000000,
    RomFlags::BAD_DUMP.with(RomFlags::OPTIONAL),
)];
static SLAMPIC2_OKI: [RomEntry; 3] = [
    rom_entry("v1.bin", 0x040000, 0x8962_b469, 0x000000, RomFlags::NONE),
    rom_entry("v2.bin", 0x080000, 0x6687_df38, 0x040000, RomFlags::NONE),
    rom_entry("v3.bin", 0x080000, 0x5782_baee, 0x0c0000, RomFlags::NONE),
];
static SLAMPIC2_REGIONS: [RomRegionDesc; 4] = [
    RomRegionDesc { name: "maincpu", total_size: 0x400000, fill_byte: 0, entries: &SLAMPIC2_MAIN },
    RomRegionDesc { name: "gfx", total_size: 0x600000, fill_byte: 0, entries: &SLAMPIC2_GFX },
    RomRegionDesc { name: "pic", total_size: 0x002000, fill_byte: 0, entries: &SLAMPIC2_PIC },
    RomRegionDesc { name: "oki", total_size: 0x140000, fill_byte: 0, entries: &SLAMPIC2_OKI },
];

static WOFPIC_MAIN: [RomEntry; 4] = [
    rom_entry("1.4m", 0x080000, 0xd2ae_67a8, 0x000001, RomFlags::SKIP_1),
    rom_entry("2.4m", 0x080000, 0x61fd_0a01, 0x000000, RomFlags::SKIP_1),
    rom_entry("3.1m", 0x020000, 0x7393_79be, 0x100001, RomFlags::SKIP_1),
    rom_entry("4.1m", 0x020000, 0xfe5e_ee87, 0x100000, RomFlags::SKIP_1),
];
static WOFPIC_GFX: [RomEntry; 8] = [
    rom_entry("m12073-2", 0x080000, 0xc8dc_aa95, 0x000000, RomFlags::NONE),
    rom_entry("m12223-2", 0x080000, 0x1ab0_000c, 0x080000, RomFlags::NONE),
    rom_entry("m12223-1", 0x080000, 0x8425_ff6b, 0x100000, RomFlags::NONE),
    rom_entry("m12073-1", 0x080000, 0x24ce_197b, 0x180000, RomFlags::NONE),
    rom_entry("m12073-6", 0x080000, 0x9d20_ef9b, 0x200000, RomFlags::NONE),
    rom_entry("m12073-5", 0x080000, 0x90c9_3dd2, 0x280000, RomFlags::NONE),
    rom_entry("m12073-4", 0x080000, 0x219f_d7e2, 0x300000, RomFlags::NONE),
    rom_entry("m12073-3", 0x080000, 0xefc1_7c9a, 0x380000, RomFlags::NONE),
];
static WOFPIC_PIC: [RomEntry; 1] =
    [rom_entry("pic.bin", 0x001000, 0, 0x000000, RomFlags::NO_DUMP.with(RomFlags::OPTIONAL))];
static WOFPIC_OKI: [RomEntry; 1] =
    [rom_entry("ma12073.4mm", 0x080000, 0xac42_1276, 0x000000, RomFlags::NONE)];
static WOFPIC_REGIONS: [RomRegionDesc; 4] = [
    RomRegionDesc { name: "maincpu", total_size: 0x400000, fill_byte: 0, entries: &WOFPIC_MAIN },
    RomRegionDesc { name: "gfx", total_size: 0x400000, fill_byte: 0, entries: &WOFPIC_GFX },
    RomRegionDesc { name: "pic", total_size: 0x001000, fill_byte: 0, entries: &WOFPIC_PIC },
    RomRegionDesc { name: "oki", total_size: 0x080000, fill_byte: 0, entries: &WOFPIC_OKI },
];

const CPS1_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_WIDTH,
    height: SCREEN_HEIGHT,
    refresh_hz: 60.0,
    orientation: Orientation::Horizontal,
};

/// Static ROM set descriptors for the `cps1bl_pic` family (10 cross-crate clones of `cab-cps1`).
pub static ROM_SETS: [RomSetDesc; 10] = [
    RomSetDesc {
        shortname: "dinopic",
        parent: Some("dino"),
        bios: None,
        description: "Cadillacs and Dinosaurs (bootleg with PIC16C57, set 1)",
        year: "1993",
        manufacturer: "bootleg",
        driver_id: "cps1bl_pic",
        screen: CPS1_SCREEN,
        players: 3,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: &DINOPIC_REGIONS,
    },
    RomSetDesc {
        shortname: "dinopic2",
        parent: Some("dino"),
        bios: None,
        description: "Cadillacs and Dinosaurs (bootleg with PIC16C57, set 2)",
        year: "1993",
        manufacturer: "bootleg",
        driver_id: "cps1bl_pic",
        screen: CPS1_SCREEN,
        players: 3,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: &DINOPIC2_REGIONS,
    },
    RomSetDesc {
        shortname: "dinopic3",
        parent: Some("dino"),
        bios: None,
        description: "Cadillacs and Dinosaurs (bootleg with PIC16C57, set 3)",
        year: "1993",
        manufacturer: "bootleg",
        driver_id: "cps1bl_pic",
        screen: CPS1_SCREEN,
        players: 3,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: &DINOPIC3_REGIONS,
    },
    RomSetDesc {
        shortname: "jurassic99",
        parent: Some("dino"),
        bios: None,
        description: "Jurassic 99 (Cadillacs and Dinosaurs bootleg with EM78P447AP)",
        year: "1993",
        manufacturer: "bootleg",
        driver_id: "cps1bl_pic",
        screen: CPS1_SCREEN,
        players: 3,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: &JURASSIC_REGIONS,
    },
    RomSetDesc {
        shortname: "punipic",
        parent: Some("punisher"),
        bios: None,
        description: "The Punisher (bootleg with PIC16C57, set 1)",
        year: "1993",
        manufacturer: "bootleg",
        driver_id: "cps1bl_pic",
        screen: CPS1_SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: &PUNIPIC_REGIONS,
    },
    RomSetDesc {
        shortname: "punipic2",
        parent: Some("punisher"),
        bios: None,
        description: "The Punisher (bootleg with PIC16C57, set 2)",
        year: "1993",
        manufacturer: "bootleg",
        driver_id: "cps1bl_pic",
        screen: CPS1_SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: &PUNIPIC2_REGIONS,
    },
    RomSetDesc {
        shortname: "punipic3",
        parent: Some("punisher"),
        bios: None,
        description: "The Punisher (bootleg with PIC16C57, set 3)",
        year: "1993",
        manufacturer: "bootleg",
        driver_id: "cps1bl_pic",
        screen: CPS1_SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: &PUNIPIC3_REGIONS,
    },
    RomSetDesc {
        shortname: "slampic",
        parent: Some("slammast"),
        bios: None,
        description: "Saturday Night Slam Masters (bootleg with PIC16C57, set 1)",
        year: "1993",
        manufacturer: "bootleg",
        driver_id: "cps1bl_pic",
        screen: CPS1_SCREEN,
        players: 4,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &SLAMPIC_REGIONS,
    },
    RomSetDesc {
        shortname: "slampic2",
        parent: Some("slammast"),
        bios: None,
        description: "Saturday Night Slam Masters (bootleg with PIC16C57, set 2)",
        year: "1993",
        manufacturer: "bootleg",
        driver_id: "cps1bl_pic",
        screen: CPS1_SCREEN,
        players: 4,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &SLAMPIC2_REGIONS,
    },
    RomSetDesc {
        shortname: "wofpic",
        parent: Some("wof"),
        bios: None,
        description: "Warriors of Fate (bootleg with PIC16C57)",
        year: "1992",
        manufacturer: "bootleg",
        driver_id: "cps1bl_pic",
        screen: CPS1_SCREEN,
        players: 3,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: &WOFPIC_REGIONS,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoardKind {
    Dinopic,
    Punipic,
    Slampic,
    Slampic2,
    Wofpic,
}

const fn byte8_op(bank: u32, lane: u32, half: u32) -> RegionOp {
    let dst_bank = bank * 0x200000;
    let src_base = (bank * 4 + lane) * 0x80000;
    RegionOp::Chunk {
        src_off: src_base + half * 0x40000,
        dst_off: dst_bank + lane + half * 4,
        len: 0x40000,
        mode: ChunkMode::Byte64,
    }
}

static OPS_WORD_A: [RegionOp; 8] = [
    RegionOp::Chunk { src_off: 0x000000, dst_off: 0x000000, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x080000, dst_off: 0x200000, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x000004, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x200004, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x200000, dst_off: 0x000002, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x280000, dst_off: 0x200002, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x300000, dst_off: 0x000006, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x380000, dst_off: 0x200006, len: 0x80000, mode: ChunkMode::Word64 },
];

static OPS_WORD_B: [RegionOp; 8] = [
    RegionOp::Chunk { src_off: 0x000000, dst_off: 0x000000, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x080000, dst_off: 0x000004, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x200000, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x200004, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x200000, dst_off: 0x000002, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x280000, dst_off: 0x000006, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x300000, dst_off: 0x200002, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x380000, dst_off: 0x200006, len: 0x80000, mode: ChunkMode::Word64 },
];

static OPS_BYTE8_2BANK: [RegionOp; 16] = [
    byte8_op(0, 0, 0),
    byte8_op(0, 0, 1),
    byte8_op(0, 1, 0),
    byte8_op(0, 1, 1),
    byte8_op(0, 2, 0),
    byte8_op(0, 2, 1),
    byte8_op(0, 3, 0),
    byte8_op(0, 3, 1),
    byte8_op(1, 0, 0),
    byte8_op(1, 0, 1),
    byte8_op(1, 1, 0),
    byte8_op(1, 1, 1),
    byte8_op(1, 2, 0),
    byte8_op(1, 2, 1),
    byte8_op(1, 3, 0),
    byte8_op(1, 3, 1),
];

static OPS_BYTE8_3BANK: [RegionOp; 24] = [
    byte8_op(0, 0, 0),
    byte8_op(0, 0, 1),
    byte8_op(0, 1, 0),
    byte8_op(0, 1, 1),
    byte8_op(0, 2, 0),
    byte8_op(0, 2, 1),
    byte8_op(0, 3, 0),
    byte8_op(0, 3, 1),
    byte8_op(1, 0, 0),
    byte8_op(1, 0, 1),
    byte8_op(1, 1, 0),
    byte8_op(1, 1, 1),
    byte8_op(1, 2, 0),
    byte8_op(1, 2, 1),
    byte8_op(1, 3, 0),
    byte8_op(1, 3, 1),
    byte8_op(2, 0, 0),
    byte8_op(2, 0, 1),
    byte8_op(2, 1, 0),
    byte8_op(2, 1, 1),
    byte8_op(2, 2, 0),
    byte8_op(2, 2, 1),
    byte8_op(2, 3, 0),
    byte8_op(2, 3, 1),
];

fn unpack_cps1bl_gfx(shortname: &str, raw: &[u8]) -> Vec<u8> {
    if raw.is_empty() {
        return Vec::new();
    }
    let (logical_size, ops_static): (u32, &'static [RegionOp]) = match shortname {
        "dinopic3" | "punipic2" => (0x400000, &OPS_WORD_A),
        "jurassic99" | "punipic3" => (0x400000, &OPS_WORD_B),
        "slampic" | "slampic2" => (0x600000, &OPS_BYTE8_3BANK),
        _ => (0x400000, &OPS_BYTE8_2BANK),
    };

    // Unpack via cab_cps1's canonical unpack_region into planar 64-bit layout, then decode to chunky 4bpp.
    let layout = RegionLayout { name: "gfx", logical_size, fill_byte: 0, ops: ops_static };
    let padded;
    let src = if raw.len() < logical_size as usize {
        padded = {
            let mut v = vec![0u8; logical_size as usize];
            v[..raw.len()].copy_from_slice(raw);
            v
        };
        padded.as_slice()
    } else {
        raw
    };
    let planar = unpack_region(&layout, src, |_| None);
    decode_gfx_chunky(&planar)
}

struct PicSoundBus<'a> {
    pic_rom: &'a [u16],
    oki: &'a mut Oki6295,
    oki_raw: &'a [u8],
    oki_view: &'a mut Vec<u8>,
    oki_bank: &'a mut u8,
    soundlatch: &'a mut u8,
    soundlatch_pending: &'a mut bool,
    portb: &'a mut u8,
    portc: &'a mut u8,
}

impl PicSoundBus<'_> {
    fn set_oki_bank(&mut self, bank: u8) {
        let b = bank & 0x0F;
        if b != *self.oki_bank {
            *self.oki_bank = b;
            let src_off = usize::from(b) * 0x8000;
            self.oki_view[0x38000..0x40000].fill(0);
            if src_off < self.oki_raw.len() {
                let n = 0x8000.min(self.oki_raw.len() - src_off);
                self.oki_view[0x38000..0x38000 + n]
                    .copy_from_slice(&self.oki_raw[src_off..src_off + n]);
            }
        }
    }
}

impl pic::Bus for PicSoundBus<'_> {
    fn read_rom(&mut self, addr: u16) -> u16 {
        self.pic_rom.get(usize::from(addr)).copied().unwrap_or(0)
    }

    fn write_port_a(&mut self, value: u8) {
        self.set_oki_bank(value & 0x0F);
    }

    fn read_port_b(&mut self) -> u8 {
        let mut data = 0xFFu8;
        if (*self.portc & 0x10) == 0 {
            data &= *self.soundlatch;
        }
        if (*self.portc & 0x04) == 0 && (*self.portc & 0x01) == 0 {
            data &= self.oki.read_status();
        }
        data
    }

    fn write_port_b(&mut self, value: u8) {
        *self.portb = value;
    }

    fn read_port_c(&mut self) -> u8 {
        if *self.soundlatch_pending { 0x40 } else { 0x00 }
    }

    fn write_port_c(&mut self, value: u8) {
        if (*self.portc & 0x20) != 0 && (value & 0x20) == 0 {
            *self.soundlatch_pending = false;
        }
        if (*self.portc & 0x02) != 0 && (value & 0x02) == 0 && (value & 0x04) == 0 {
            self.oki.write(*self.portb, self.oki_view);
        }
        *self.portc = value;
    }
}

struct MainBus {
    kind: BoardKind,
    main_rom: Vec<u8>,
    audiorom_raw: Vec<u8>,
    main_ram: Vec<u16>,
    work_ram_f0: Vec<u16>,
    qsound_ram: Vec<u16>,
    gfxram: Vec<u16>,
    bootleg_spriteram: Vec<u16>,
    cps_a_regs: [u16; 32],
    cps_b_regs: [u16; 32],
    layer_enable_reg: usize,
    layer_mask_reg: [usize; 4],
    sprite_base: usize,
    eeprom: Eeprom93c46,
    in0: u8,
    in1: u16,
    in2: u16,
    dsw: [u8; 3],
    soundlatch: u8,
    soundlatch_pending: bool,
    vblank_irq: bool,
}

impl MainBus {
    fn new(kind: BoardKind, main_rom: Vec<u8>, audiorom_raw: Vec<u8>, eeprom_init: &[u8]) -> Self {
        let (layer_enable_reg, layer_mask_reg) = match kind {
            BoardKind::Dinopic => (0x0A, [0x0C, 0x0E, 0x00, 0x02]),
            BoardKind::Punipic => (0x12, [0x14, 0x16, 0x08, 0x0A]),
            BoardKind::Slampic => (0x16, [0x00, 0x02, 0x28, 0x2A]),
            BoardKind::Slampic2 => (0x16, [0x00, 0x02, 0x28, 0x2A]),
            BoardKind::Wofpic => (0x26, [0x28, 0x2A, 0x2C, 0x2E]),
        };
        let mut eeprom = Eeprom93c46::new(false);
        if !eeprom_init.is_empty() {
            eeprom.load(eeprom_init);
        }
        Self {
            kind,
            main_rom,
            audiorom_raw,
            main_ram: vec![0; 0x10000 / 2],
            work_ram_f0: vec![0; if kind == BoardKind::Slampic2 { 0x40000 / 2 } else { 0 }],
            qsound_ram: vec![0; 0x2000 / 2],
            gfxram: vec![0; GFXRAM_WORDS],
            bootleg_spriteram: vec![0; 0x4000 / 2],
            cps_a_regs: [0; 32],
            cps_b_regs: [0; 32],
            layer_enable_reg,
            layer_mask_reg,
            sprite_base: 0x1000,
            eeprom,
            in0: 0xFF,
            in1: 0xFFFF,
            in2: 0xFFFF,
            dsw: [0xFF; 3],
            soundlatch: 0,
            soundlatch_pending: false,
            vblank_irq: false,
        }
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.work_ram_f0.fill(0);
        self.qsound_ram.fill(0);
        self.gfxram.fill(0);
        self.bootleg_spriteram.fill(0);
        self.cps_a_regs = [0; 32];
        self.cps_b_regs = [0; 32];
        self.cps_a_regs[cps_a::OBJ_BASE] = 0x9200;
        self.cps_a_regs[cps_a::SCROLL1_BASE] = 0x9000;
        self.cps_a_regs[cps_a::SCROLL2_BASE] = 0x9040;
        self.cps_a_regs[cps_a::SCROLL3_BASE] = 0x9080;
        self.cps_a_regs[cps_a::OTHER_BASE] = 0x9100;
        self.sprite_base = 0x1000;
        self.eeprom.reset_bus();
        self.soundlatch = 0;
        self.soundlatch_pending = false;
        self.vblank_irq = false;
    }

    fn write_bootleg_layer(&mut self, offset: usize, data: u16) {
        match self.kind {
            BoardKind::Dinopic => match offset {
                0 => self.cps_a_regs[cps_a::SCROLL1_Y] = data,
                1 => self.cps_a_regs[cps_a::SCROLL1_X] = data,
                2 => {
                    self.cps_a_regs[cps_a::SCROLL2_Y] = data;
                    self.cps_a_regs[cps_a::ROWSCROLL_OFFS] = data;
                }
                3 => self.cps_a_regs[cps_a::SCROLL2_X] = data,
                4 => self.cps_a_regs[cps_a::SCROLL3_Y] = data,
                5 => self.cps_a_regs[cps_a::SCROLL3_X] = data,
                _ => {}
            },
            BoardKind::Punipic => {
                self.cps_a_regs[cps_a::OTHER_BASE] = 0;
                match offset {
                    0 => self.cps_a_regs[cps_a::SCROLL1_Y] = data,
                    1 => self.cps_a_regs[cps_a::SCROLL1_X] = data,
                    2 => {
                        self.cps_a_regs[cps_a::SCROLL2_Y] = data;
                        self.cps_a_regs[cps_a::ROWSCROLL_OFFS] = data;
                    }
                    3 => self.cps_a_regs[cps_a::SCROLL2_X] = data.wrapping_add(0xFFC0),
                    4 => self.cps_a_regs[cps_a::SCROLL3_Y] = data,
                    5 => self.cps_a_regs[cps_a::SCROLL3_X] = data,
                    6 => match data {
                        0x14 | 0x54 => self.cps_a_regs[cps_a::SCROLL2_BASE] = 0x9100,
                        0x24 | 0x64 => self.cps_a_regs[cps_a::SCROLL2_BASE] = 0x90C0,
                        0x3C | 0x7C => self.cps_a_regs[cps_a::SCROLL2_BASE] = 0x9180,
                        _ => {}
                    },
                    _ => {}
                }
            }
            BoardKind::Slampic => match offset {
                0 => self.cps_a_regs[cps_a::SCROLL1_Y] = data,
                1 => self.cps_a_regs[cps_a::SCROLL1_X] = data,
                2 => {
                    self.cps_a_regs[cps_a::SCROLL2_Y] = data;
                    self.cps_a_regs[cps_a::ROWSCROLL_OFFS] = data;
                }
                3 => self.cps_a_regs[cps_a::SCROLL2_X] = data,
                4 => self.cps_a_regs[cps_a::SCROLL3_Y] = data,
                5 => self.cps_a_regs[cps_a::SCROLL3_X] = data,
                6 => self.cps_a_regs[cps_a::SCROLL2_BASE] = data << 4,
                _ => {}
            },
            BoardKind::Wofpic => match offset {
                0 => self.cps_a_regs[cps_a::SCROLL1_Y] = data,
                1 => self.cps_a_regs[cps_a::SCROLL1_X] = data,
                2 => {
                    self.cps_a_regs[cps_a::SCROLL2_Y] = data;
                    self.cps_a_regs[cps_a::ROWSCROLL_OFFS] = data;
                }
                3 => self.cps_a_regs[cps_a::SCROLL2_X] = data,
                4 => self.cps_a_regs[cps_a::SCROLL3_Y] = data,
                5 => self.cps_a_regs[cps_a::SCROLL3_X] = data,
                6 => {
                    self.cps_b_regs[0x3E / 2] = data;
                    let le = self.layer_enable_reg / 2;
                    let m1 = self.layer_mask_reg[1] / 2;
                    let m2 = self.layer_mask_reg[2] / 2;
                    let m3 = self.layer_mask_reg[3] / 2;
                    match data {
                        0 => {
                            self.cps_b_regs[le] = 0x12CE;
                            self.cps_b_regs[m1] = 0x1F;
                            self.cps_b_regs[m2] = 0x1FF;
                            self.cps_b_regs[m3] = 0x7FFF;
                        }
                        1 => {
                            self.cps_b_regs[le] = 0x138E;
                            self.cps_b_regs[m1] = 0x3F;
                            self.cps_b_regs[m2] = 0x1FF;
                            self.cps_b_regs[m3] = 0x7FFF;
                        }
                        2 => {
                            self.cps_b_regs[le] = 0x12CE;
                            self.cps_b_regs[m2] = 0x780;
                            self.cps_b_regs[m3] = 0;
                        }
                        3 => {
                            self.cps_b_regs[le] = 0x1C8E;
                            self.cps_b_regs[m1] = 0x7FF;
                            self.cps_b_regs[m2] = 0x780;
                            self.cps_b_regs[m3] = 0;
                        }
                        4 => {
                            self.cps_b_regs[le] = 0x12CE;
                            self.cps_b_regs[m2] = 0;
                            self.cps_b_regs[m3] = 0x7FFF;
                        }
                        6 => {
                            self.cps_b_regs[le] = 0x12CE;
                            self.cps_b_regs[m2] = 0x781;
                            self.cps_b_regs[m3] = 0x1F;
                        }
                        8 => {
                            self.cps_b_regs[le] = 0x12CE;
                            self.cps_b_regs[m2] = 0;
                            self.cps_b_regs[m3] = 0x1F;
                        }
                        10 => {
                            self.cps_b_regs[le] = 0x12CE;
                            self.cps_b_regs[m2] = 0x40FF;
                            self.cps_b_regs[m3] = 0x7FFF;
                        }
                        14 => self.cps_b_regs[le] = 0x12CE,
                        15 => {
                            self.cps_b_regs[le] = 0x138E;
                            self.cps_b_regs[m1] = 0x7FFF;
                            self.cps_b_regs[m2] = 0x7FFF;
                            self.cps_b_regs[m3] = 0x7FFF;
                        }
                        _ => {}
                    }
                }
                _ => {}
            },
            BoardKind::Slampic2 => {}
        }
    }

    fn read_dsw(&self, offset: usize) -> u16 {
        let byte = match offset & 3 {
            0 => self.in0,
            1 => self.dsw[0],
            2 => self.dsw[1],
            _ => self.dsw[2],
        };
        // CPS-1 IN0/DSW ports occupy the high byte of the 16-bit bus (even address).
        (u16::from(byte) << 8) | 0x00FF
    }

    fn bus_read_word(&self, addr: u32) -> u16 {
        let a = (addr & 0x00FF_FFFE) as usize;
        match a {
            0x00_0000..=0x3F_FFFE => read_be16(&self.main_rom, a),
            0x80_0000..=0x80_0006 => {
                if self.kind == BoardKind::Slampic2 && a == 0x80_0002 {
                    self.in2
                } else {
                    self.in1
                }
            }
            0x80_0018..=0x80_001E => self.read_dsw((a - 0x80_0018) >> 1),
            0x80_0100..=0x80_013E => {
                let idx = (a - 0x80_0100) >> 1;
                if self.kind == BoardKind::Slampic2 && idx == 0x32 / 2 {
                    0xFFFF
                } else {
                    self.cps_a_regs[idx]
                }
            }
            0x80_0140..=0x80_017E => {
                let off = a - 0x80_0140;
                match (self.kind, off) {
                    (BoardKind::Punipic, 0x0E) => 0x0C00,
                    (BoardKind::Slampic, 0x2E) => 0x0C01,
                    (BoardKind::Wofpic, 0x36) => self.in2,
                    _ => self.cps_b_regs[off >> 1],
                }
            }
            0x90_0000..=0x92_FFFE => self.gfxram[(a - 0x90_0000) >> 1],
            0x93_0000..=0x93_3FFE if self.kind == BoardKind::Slampic2 => {
                self.bootleg_spriteram[(a - 0x93_0000) >> 1]
            }
            0x99_0000..=0x99_3FFE if self.kind != BoardKind::Slampic2 => {
                self.bootleg_spriteram[(a - 0x99_0000) >> 1]
            }
            0xF0_0000..=0xF3_FFFE if self.kind == BoardKind::Slampic2 => {
                self.work_ram_f0[(a - 0xF0_0000) >> 1]
            }
            0xF0_0000..=0xF0_FFFE if self.kind == BoardKind::Slampic => {
                // Slammasters QSound ROM protection check (`qsound_rom_r`).
                let idx = (a - 0xF0_0000) >> 1;
                u16::from(self.audiorom_raw.get(idx).copied().unwrap_or(0))
            }
            0xF1_8000..=0xF1_9FFE => self.qsound_ram[(a - 0xF1_8000) >> 1],
            0xF1_C000 => self.in2,
            0xF1_C006 => u16::from(self.eeprom.output()),
            0xFC_0000..=0xFE_FFFE if self.kind == BoardKind::Slampic2 => {
                self.gfxram[(a - 0xFC_0000) >> 1]
            }
            0xFF_0000..=0xFF_3FFE if self.kind == BoardKind::Slampic2 => {
                self.bootleg_spriteram[(a - 0xFF_0000) >> 1]
            }
            0xFF_0000..=0xFF_FFFE => self.main_ram[(a - 0xFF_0000) >> 1],
            _ => 0xFFFF,
        }
    }

    fn bus_write_word(&mut self, addr: u32, val: u16) {
        let a = (addr & 0x00FF_FFFE) as usize;
        match a {
            0x80_0006 if self.kind != BoardKind::Slampic && self.kind != BoardKind::Slampic2 => {
                self.soundlatch = val as u8;
                self.soundlatch_pending = true;
            }
            0x80_0008 if self.kind == BoardKind::Wofpic => {
                self.cps_a_regs[cps_a::SCROLL3_BASE] = val;
            }
            0x80_0100..=0x80_013E => {
                let idx = (a - 0x80_0100) >> 1;
                self.cps_a_regs[idx] = val;
                if self.kind == BoardKind::Slampic && idx == cps_a::VIDEOCONTROL {
                    self.cps_b_regs[self.layer_enable_reg / 2] = self.main_ram[0x8D72 / 2];
                    self.cps_b_regs[self.layer_mask_reg[1] / 2] = self.main_ram[0x8D74 / 2];
                    self.cps_b_regs[self.layer_mask_reg[2] / 2] = self.main_ram[0x8D76 / 2];
                    self.cps_b_regs[self.layer_mask_reg[3] / 2] = self.main_ram[0x8D78 / 2];
                }
            }
            0x80_0140..=0x80_017E => {
                self.cps_b_regs[(a - 0x80_0140) >> 1] = val;
            }
            0x80_0222 if self.kind == BoardKind::Dinopic => {
                self.cps_a_regs[cps_a::SCROLL3_BASE] = val;
            }
            0x90_0000..=0x92_FFFE => {
                self.gfxram[(a - 0x90_0000) >> 1] = val;
            }
            0x93_0000..=0x93_3FFE if self.kind == BoardKind::Slampic2 => {
                self.bootleg_spriteram[(a - 0x93_0000) >> 1] = val;
            }
            0x98_0000..=0x98_001E => {
                self.write_bootleg_layer((a - 0x98_0000) >> 1, val);
            }
            0x99_0000 if self.kind == BoardKind::Wofpic => {
                self.sprite_base = if val != 0 { 0x3000 } else { 0x1000 };
                self.bootleg_spriteram[0] = val;
            }
            0x99_0000..=0x99_3FFE if self.kind != BoardKind::Slampic2 => {
                self.bootleg_spriteram[(a - 0x99_0000) >> 1] = val;
            }
            0xF0_0000..=0xF3_FFFE if self.kind == BoardKind::Slampic2 => {
                self.work_ram_f0[(a - 0xF0_0000) >> 1] = val;
            }
            0xF1_8000..=0xF1_9FFE => {
                self.qsound_ram[(a - 0xF1_8000) >> 1] = val;
            }
            0xF1_C006 => {
                let di = (val & 0x0001) != 0;
                let clk = (val & 0x0040) != 0;
                let cs = (val & 0x0080) != 0;
                self.eeprom.wire(cs, clk, di);
            }
            0xFC_0000..=0xFE_FFFE if self.kind == BoardKind::Slampic2 => {
                self.gfxram[(a - 0xFC_0000) >> 1] = val;
            }
            0xFF_0000..=0xFF_3FFE if self.kind == BoardKind::Slampic2 => {
                self.bootleg_spriteram[(a - 0xFF_0000) >> 1] = val;
            }
            0xFF_0000..=0xFF_FFFE => {
                self.main_ram[(a - 0xFF_0000) >> 1] = val;
            }
            _ => {}
        }
    }
}

impl m68k::Bus for MainBus {
    #[inline]
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = (addr & 0x00FF_FFFF) as usize;
        if a < self.main_rom.len() {
            return self.main_rom[a];
        }
        if (0xFF_0000..=0xFF_FFFF).contains(&a) && self.kind != BoardKind::Slampic2 {
            return read_u8_from_u16(&self.main_ram, a - 0xFF_0000);
        }
        let w = self.bus_read_word(addr);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    #[inline]
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.bus_read_word(addr)
    }

    #[inline]
    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = (addr & 0x00FF_FFFF) as usize;
        if (0xFF_0000..=0xFF_FFFF).contains(&a) && self.kind != BoardKind::Slampic2 {
            write_u8_to_u16(&mut self.main_ram, a - 0xFF_0000, val);
            return;
        }
        if (0x90_0000..=0x92_FFFF).contains(&a) {
            write_u8_to_u16(&mut self.gfxram, a - 0x90_0000, val);
            return;
        }
        if (0x99_0000..=0x99_3FFF).contains(&a) && self.kind != BoardKind::Slampic2 {
            write_u8_to_u16(&mut self.bootleg_spriteram, a - 0x99_0000, val);
            if a <= 0x99_0001 && self.kind == BoardKind::Wofpic {
                self.sprite_base = if self.bootleg_spriteram[0] != 0 { 0x3000 } else { 0x1000 };
            }
            return;
        }
        let cur = self.bus_read_word(addr);
        let next = if (addr & 1) == 0 {
            (cur & 0x00FF) | (u16::from(val) << 8)
        } else {
            (cur & 0xFF00) | u16::from(val)
        };
        self.bus_write_word(addr, next);
    }

    #[inline]
    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = (addr & 0x00FF_FFFE) as usize;
        if (0xFF_0000..=0xFF_FFFE).contains(&a) && self.kind != BoardKind::Slampic2 {
            write_u16_to_u16(&mut self.main_ram, a - 0xFF_0000, val);
            return;
        }
        self.bus_write_word(addr, val);
    }

    #[inline]
    fn ipl(&mut self, _at: u64) -> u8 {
        if self.vblank_irq { 2 } else { 0 }
    }

    #[inline]
    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 2 {
            self.vblank_irq = false;
        }
        None
    }

    #[inline]
    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }
}

/// Capcom CPS-1 PIC16C57 single-board bootleg (`cps1bl_pic`) driver.
pub struct Cps1blPicDriver {
    desc: &'static RomSetDesc,
    main_clock_hz: u64,
    has_brightness: bool,
    scrollx_offset: [i32; 3],
    sprite_x_offset: i32,
    sprite_end_marker: u16,
    pic_enabled: bool,
    main_cpu: m68k::Cpu,
    bus: MainBus,
    pic_cpu: pic::Cpu,
    pic_rom: Vec<u16>,
    pic_portb: u8,
    pic_portc: u8,
    oki: Oki6295,
    oki_raw: Vec<u8>,
    oki_view: Vec<u8>,
    oki_bank: u8,
    gfx_chunky: Vec<u8>,
    palette: Vec<[u8; 4]>,
    prio_buf: Vec<u8>,
    fb: Framebuffer,
    mixer: AudioMixer,
    raw_audio: Vec<i16>,
    free_play: bool,
    dip_a: u8,
    dip_b: u8,
    cpu_speed_pct: u32,
    pic_frac: u64,
    oki_frac: u64,
}

impl Cps1blPicDriver {
    /// Creates a new `cps1bl_pic` driver instance from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        let shortname = rom_set.desc.shortname;

        // Apply MAME `init_punipic` / `init_punipic3` bootleg ROM patches when full ROM is present.
        if matches!(shortname, "punipic" | "punipic2") && main_rom.len() >= 0x4E00 {
            let patch = |rom: &mut [u8], off: usize, word: u16| {
                let [hi, lo] = word.to_be_bytes();
                rom[off] = hi;
                rom[off + 1] = lo;
            };
            patch(&mut main_rom, 0x05A8, 0x4E71);
            patch(&mut main_rom, 0x4DF0, 0x33ED);
            patch(&mut main_rom, 0x4DF2, 0xDB2E);
            patch(&mut main_rom, 0x4DF4, 0x0080);
            patch(&mut main_rom, 0x4DF6, 0x0152);
            patch(&mut main_rom, 0x4DF8, 0x4E75);
        } else if shortname == "punipic3" && main_rom.len() >= 0x05AA {
            main_rom[0x05A6..0x05AA].copy_from_slice(&[0x4E, 0x71, 0x4E, 0x71]);
        }

        let kind = match shortname {
            "dinopic" | "dinopic2" | "dinopic3" | "jurassic99" => BoardKind::Dinopic,
            "punipic" | "punipic2" | "punipic3" => BoardKind::Punipic,
            "slampic" => BoardKind::Slampic,
            "slampic2" => BoardKind::Slampic2,
            "wofpic" => BoardKind::Wofpic,
            _ => BoardKind::Dinopic,
        };
        let (scrollx_offset, sprite_x_offset, sprite_end_marker, has_brightness, main_clock_hz) =
            match kind {
                BoardKind::Dinopic => ([0x40, 0x40, 0x40], 0, 0x8000, false, 12_000_000),
                BoardKind::Punipic => ([0x46, 0x00, 0x46], 0, 0x8000, false, 12_000_000),
                BoardKind::Slampic => ([0x40, 0x40, 0x40], 2, 0x8000, false, 12_000_000),
                BoardKind::Slampic2 => ([12, 14, 15], 0, 0xFF00, true, 10_000_000),
                BoardKind::Wofpic => ([0x40, 0x40, 0x40], 2, 0x8000, false, 12_000_000),
            };

        let gfx_raw = rom_set.region("gfx").unwrap_or(&[]);
        let gfx_chunky = unpack_cps1bl_gfx(shortname, gfx_raw);
        let audiorom_raw = rom_set.region("audiorom_raw").unwrap_or(&[]).to_vec();
        let eeprom_init = rom_set.region("user1").unwrap_or(&[]);

        let pic_bytes = rom_set.region("pic").unwrap_or(&[]);
        let pic_rom: Vec<u16> =
            pic_bytes.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c) & 0x0FFF).collect();
        let pic_enabled = matches!(shortname, "punipic" | "punipic2") && pic_rom.len() >= 2048;

        let oki_raw = rom_set.region("oki").unwrap_or(&[]).to_vec();
        let mut oki_view = vec![0u8; 0x40000];
        let fixed_n = 0x38000.min(oki_raw.len());
        oki_view[..fixed_n].copy_from_slice(&oki_raw[..fixed_n]);
        if !oki_raw.is_empty() {
            let b_n = 0x8000.min(oki_raw.len());
            oki_view[0x38000..0x38000 + b_n].copy_from_slice(&oki_raw[..b_n]);
        }
        let oki = Oki6295::new(kind != BoardKind::Slampic2);

        let mut drv = Self {
            desc: rom_set.desc,
            main_clock_hz,
            has_brightness,
            scrollx_offset,
            sprite_x_offset,
            sprite_end_marker,
            pic_enabled,
            main_cpu: m68k::Cpu::new(),
            bus: MainBus::new(kind, main_rom, audiorom_raw, eeprom_init),
            pic_cpu: pic::Cpu::new(PicVariant::Pic16c57),
            pic_rom,
            pic_portb: 0xFF,
            pic_portc: 0xFF,
            oki,
            oki_raw,
            oki_view,
            oki_bank: 0,
            gfx_chunky,
            palette: vec![[0, 0, 0, 0xFF]; PALETTE_ENTRIES],
            prio_buf: vec![0; (SCREEN_WIDTH * SCREEN_HEIGHT) as usize],
            fb: Framebuffer::new(SCREEN_WIDTH, SCREEN_HEIGHT),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            raw_audio: Vec::with_capacity(512),
            free_play: config.free_play,
            dip_a: config.dip_a,
            dip_b: config.dip_b,
            cpu_speed_pct: config.cpu_speed_percent.clamp(25, 400),
            pic_frac: 0,
            oki_frac: 0,
        };
        drv.reset();
        Ok(drv)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let p3 = input.pads[2];
        let p4 = input.pads[3];

        let mut in0 = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            in0 &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            in0 &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) || input.service_active {
            in0 &= !0x04;
        }
        if p1.has(ArcadePad::START) {
            in0 &= !0x10;
        }
        if p2.has(ArcadePad::START) {
            in0 &= !0x20;
        }
        if p1.has(ArcadePad::TEST) {
            in0 &= !0x40;
        }
        self.bus.in0 = in0;

        let mut in1 = 0xFFFFu16;
        if p1.has(ArcadePad::RIGHT) {
            in1 &= !0x0001;
        }
        if p1.has(ArcadePad::LEFT) {
            in1 &= !0x0002;
        }
        if p1.has(ArcadePad::DOWN) {
            in1 &= !0x0004;
        }
        if p1.has(ArcadePad::UP) {
            in1 &= !0x0008;
        }
        if p1.has(ArcadePad::BTN1) {
            in1 &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) {
            in1 &= !0x0020;
        }
        if p1.has(ArcadePad::BTN3) {
            in1 &= !0x0040;
        }
        if p2.has(ArcadePad::RIGHT) {
            in1 &= !0x0100;
        }
        if p2.has(ArcadePad::LEFT) {
            in1 &= !0x0200;
        }
        if p2.has(ArcadePad::DOWN) {
            in1 &= !0x0400;
        }
        if p2.has(ArcadePad::UP) {
            in1 &= !0x0800;
        }
        if p2.has(ArcadePad::BTN1) {
            in1 &= !0x1000;
        }
        if p2.has(ArcadePad::BTN2) {
            in1 &= !0x2000;
        }
        if p2.has(ArcadePad::BTN3) {
            in1 &= !0x4000;
        }
        self.bus.in1 = in1;

        let mut in2 = 0xFFFFu16;
        if p3.has(ArcadePad::RIGHT) {
            in2 &= !0x0001;
        }
        if p3.has(ArcadePad::LEFT) {
            in2 &= !0x0002;
        }
        if p3.has(ArcadePad::DOWN) {
            in2 &= !0x0004;
        }
        if p3.has(ArcadePad::UP) {
            in2 &= !0x0008;
        }
        if p3.has(ArcadePad::BTN1) {
            in2 &= !0x0010;
        }
        if p3.has(ArcadePad::BTN2) {
            in2 &= !0x0020;
        }
        if p3.has(ArcadePad::COIN) {
            in2 &= !0x0040;
        }
        if p3.has(ArcadePad::START) {
            in2 &= !0x0080;
        }
        if p4.has(ArcadePad::RIGHT) {
            in2 &= !0x0100;
        }
        if p4.has(ArcadePad::LEFT) {
            in2 &= !0x0200;
        }
        if p4.has(ArcadePad::DOWN) {
            in2 &= !0x0400;
        }
        if p4.has(ArcadePad::UP) {
            in2 &= !0x0800;
        }
        if p4.has(ArcadePad::BTN1) {
            in2 &= !0x1000;
        }
        if p4.has(ArcadePad::BTN2) {
            in2 &= !0x2000;
        }
        if p4.has(ArcadePad::COIN) {
            in2 &= !0x4000;
        }
        if p4.has(ArcadePad::START) {
            in2 &= !0x8000;
        }
        self.bus.in2 = in2;

        let dsw_a = if self.dip_a != 0 { !self.dip_a } else { 0xFF };
        let dsw_b = if self.dip_b != 0 { !self.dip_b } else { 0xFF };
        let mut dsw_c = 0xDFu8; // demo sounds on
        if self.free_play {
            dsw_c &= !0x04;
        }
        self.bus.dsw = [dsw_a, dsw_b, dsw_c];
    }

    fn build_palette(&mut self) {
        // Audited against MAME fcrash.cpp:1681/1708 (`fcrash_build_palette`):
        // bootleg boards copy all 0xC00 entries linearly from `(PALETTE_BASE << 8) & 0x1FFFF`.
        let base_word =
            (((usize::from(self.bus.cps_a_regs[cps_a::PALETTE_BASE])) << 8) & 0x1FFFF) / 2;
        for offset in 0..PALETTE_ENTRIES {
            let word = self.bus.gfxram.get(base_word + offset).copied().unwrap_or(0);
            self.palette[offset] = if self.has_brightness {
                decode_cps1_color(word)
            } else {
                [
                    pal4_to_8(((word >> 8) & 0x0F) as u8),
                    pal4_to_8(((word >> 4) & 0x0F) as u8),
                    pal4_to_8((word & 0x0F) as u8),
                    0xFF,
                ]
            };
        }
    }

    #[inline]
    fn base_word(&self, reg_idx: usize, boundary: usize) -> usize {
        let base = (usize::from(self.bus.cps_a_regs[reg_idx]) * 256) & !(boundary - 1);
        (base & 0x3FFFF) / 2
    }

    #[inline]
    fn draw_sprite_16x16(
        &mut self,
        code: u32,
        col: usize,
        flipx: bool,
        flipy: bool,
        sx: i32,
        sy: i32,
    ) {
        let vx0 = sx - VIS_X0;
        let vy0 = sy - VIS_Y0;
        let w = SCREEN_WIDTH as i32;
        let h = SCREEN_HEIGHT as i32;
        if vx0 >= w || vx0 <= -16 || vy0 >= h || vy0 <= -16 {
            return;
        }
        let tile_base = (code as usize).saturating_mul(128);
        if tile_base + 128 > self.gfx_chunky.len() {
            return;
        }
        let pal_base = col << 4;
        let y0 = (-vy0).max(0) as usize;
        let y1 = (h - vy0).min(16) as usize;
        let x0 = (-vx0).max(0) as usize;
        let x1 = (w - vx0).min(16) as usize;
        let rgba = self.fb.rgba_mut();

        for ty in y0..y1 {
            let py = if flipy { 15 - ty } else { ty };
            let src_row = tile_base + py * 8;
            let dst_row = ((vy0 + ty as i32) as usize) * (w as usize);
            for tx in x0..x1 {
                let px = if flipx { 15 - tx } else { tx };
                let packed = self.gfx_chunky[src_row + (px >> 1)];
                let pen = (packed >> ((px & 1) << 2)) & 0x0F;
                if pen == 0x0F {
                    continue;
                }
                let p_idx = dst_row + (vx0 + tx as i32) as usize;
                if self.prio_buf[p_idx] == 0 {
                    // Mark pixel claimed so later-drawn sprites do not overwrite higher-priority sprites
                    // (matches MAME prio_transpen(..., pmask=2) sprite occlusion).
                    self.prio_buf[p_idx] = 2;
                    let c = self.palette[(pal_base + usize::from(pen)).min(PALETTE_ENTRIES - 1)];
                    let o = p_idx * 4;
                    rgba[o..o + 4].copy_from_slice(&c);
                }
            }
        }
    }

    fn render_sprites(&mut self) {
        if self.gfx_chunky.is_empty() {
            return;
        }
        let num_sprites = (self.gfx_chunky.len() / 128) as u32;
        if self.bus.kind == BoardKind::Slampic2 {
            let obj_base = self.bus.cps_a_regs[cps_a::OBJ_BASE];
            let base = if obj_base == 0x9040 {
                self.bus.sprite_base + 0x800
            } else {
                self.bus.sprite_base
            };
            let mut last = 0usize;
            while last < 0x400 && base + last + 3 < self.bus.bootleg_spriteram.len() {
                if self.bus.bootleg_spriteram[base + last + 3] == self.sprite_end_marker {
                    break;
                }
                last += 4;
            }
            let mut j = 0usize;
            while j < last {
                let xpos = i32::from(self.bus.bootleg_spriteram[base + j]);
                let ypos = i32::from(self.bus.bootleg_spriteram[base + j + 1]);
                let tileno = u32::from(self.bus.bootleg_spriteram[base + j + 2]);
                let colour = self.bus.bootleg_spriteram[base + j + 3];
                let col = usize::from(colour & 0x1F);
                let flipx = (colour & 0x20) != 0;
                let flipy = (colour & 0x40) != 0;
                if (colour & 0xFF00) != 0 {
                    let nx = usize::from((colour >> 8) & 0x0F) + 1;
                    let ny = usize::from((colour >> 12) & 0x0F) + 1;
                    for nys in 0..ny {
                        let sy = (ypos + (nys as i32) * 16) & 0x1FF;
                        let ty = if flipy { ny - 1 - nys } else { nys };
                        for nxs in 0..nx {
                            let sx = (xpos + (nxs as i32) * 16) & 0x1FF;
                            let tx = if flipx { nx - 1 - nxs } else { nxs };
                            let code = (tileno & !0x0F)
                                + ((tileno + tx as u32) & 0x0F)
                                + 0x10 * (ty as u32);
                            if code < num_sprites {
                                self.draw_sprite_16x16(code, col, flipx, flipy, sx, sy);
                            }
                        }
                    }
                } else if tileno < num_sprites {
                    self.draw_sprite_16x16(tileno, col, flipx, flipy, xpos & 0x1FF, ypos & 0x1FF);
                }
                j += 4;
            }
        } else if matches!(self.bus.kind, BoardKind::Dinopic | BoardKind::Wofpic) {
            // `dinopic_state::bootleg_render_sprites`
            let base = self.bus.sprite_base / 2;
            let mut last = 0usize;
            let mut pos = base + 7;
            while pos < base + 0x400 && pos < self.bus.bootleg_spriteram.len() {
                if self.bus.bootleg_spriteram[pos] == self.sprite_end_marker {
                    last = pos.saturating_sub(3);
                    break;
                }
                pos += 4;
            }
            if last >= base {
                let mut rel = (last - base) as i32;
                while rel >= 0 {
                    let idx = base + rel as usize;
                    if idx >= 1 && idx + 2 < self.bus.bootleg_spriteram.len() {
                        let tileno = u32::from(self.bus.bootleg_spriteram[idx] & 0x7FFF);
                        let attr = self.bus.bootleg_spriteram[idx + 1];
                        let xpos = i32::from(self.bus.bootleg_spriteram[idx + 2] & 0x1FF)
                            + self.sprite_x_offset
                            + 49;
                        let ypos =
                            256 - i32::from(self.bus.bootleg_spriteram[idx - 1] & 0x1FF) - 16;
                        let col = usize::from(attr & 0x1F);
                        let flipx = (attr & 0x20) != 0;
                        let flipy = (attr & 0x40) != 0;
                        if tileno < num_sprites {
                            self.draw_sprite_16x16(tileno, col, flipx, flipy, xpos, ypos);
                        }
                    }
                    rel -= 4;
                }
            }
        } else {
            // `fcrash_state::bootleg_render_sprites` (punipic, slampic)
            let base = self.bus.sprite_base / 2;
            let mut last = 0x1FFCi32.saturating_sub(base as i32);
            let mut pos = last;
            while pos >= 0 {
                let idx = base + pos as usize;
                if idx >= 1
                    && idx < self.bus.bootleg_spriteram.len()
                    && self.bus.bootleg_spriteram[idx - 1] == self.sprite_end_marker
                {
                    last = pos;
                }
                pos -= 4;
            }
            if base + (last.max(0) as usize) < self.bus.bootleg_spriteram.len() {
                let mut p = last;
                while p >= 0 {
                    let idx = base + p as usize;
                    if idx >= 1 && idx + 2 < self.bus.bootleg_spriteram.len() {
                        let tileno = u32::from(self.bus.bootleg_spriteram[idx]);
                        let attr = self.bus.bootleg_spriteram[idx + 1];
                        let xpos = i32::from(self.bus.bootleg_spriteram[idx + 2] & 0x1FF)
                            + self.sprite_x_offset
                            + 49;
                        let ypos =
                            256 - i32::from(self.bus.bootleg_spriteram[idx - 1] & 0x1FF) - 16;
                        let col = usize::from(attr & 0x1F);
                        let flipx = (attr & 0x20) != 0;
                        let flipy = (attr & 0x40) != 0;
                        if tileno < num_sprites {
                            self.draw_sprite_16x16(tileno, col, flipx, flipy, xpos, ypos);
                        }
                    }
                    p -= 4;
                }
            }
        }
    }

    fn render_tilemap(&mut self, layer: u8, mark_high_only: bool) {
        if self.gfx_chunky.is_empty() {
            return;
        }
        let (reg_base, tile_px, pal_page, sx_reg, sy_reg, xoff) = match layer {
            1 => (
                cps_a::SCROLL1_BASE,
                8usize,
                0x200usize,
                cps_a::SCROLL1_X,
                cps_a::SCROLL1_Y,
                self.scrollx_offset[0],
            ),
            2 => (
                cps_a::SCROLL2_BASE,
                16usize,
                0x400usize,
                cps_a::SCROLL2_X,
                cps_a::SCROLL2_Y,
                self.scrollx_offset[1],
            ),
            3 => (
                cps_a::SCROLL3_BASE,
                32usize,
                0x600usize,
                cps_a::SCROLL3_X,
                cps_a::SCROLL3_Y,
                self.scrollx_offset[2],
            ),
            _ => return,
        };
        let base_word = self.base_word(reg_base, 0x4000);
        let scrollx = i32::from(self.bus.cps_a_regs[sx_reg]) - xoff;
        let scrolly = i32::from(self.bus.cps_a_regs[sy_reg]);
        let rowscroll_en = layer == 2 && (self.bus.cps_a_regs[cps_a::VIDEOCONTROL] & 1) != 0;
        let other_base = self.base_word(cps_a::OTHER_BASE, 0x0800);
        let other_offs = usize::from(self.bus.cps_a_regs[cps_a::ROWSCROLL_OFFS]);

        let prio_masks = [
            if self.bus.layer_mask_reg[0] != 0 {
                self.bus.cps_b_regs[self.bus.layer_mask_reg[0] / 2]
            } else {
                0
            },
            if self.bus.layer_mask_reg[1] != 0 {
                self.bus.cps_b_regs[self.bus.layer_mask_reg[1] / 2]
            } else {
                0
            },
            if self.bus.layer_mask_reg[2] != 0 {
                self.bus.cps_b_regs[self.bus.layer_mask_reg[2] / 2]
            } else {
                0
            },
            if self.bus.layer_mask_reg[3] != 0 {
                self.bus.cps_b_regs[self.bus.layer_mask_reg[3] / 2]
            } else {
                0
            },
        ];

        let map_mask = (64 * tile_px) - 1;
        let tile_shift = tile_px.trailing_zeros();
        let pix_mask = tile_px - 1;
        // CPS-1 planar GFX strides: 8x8 tiles occupy 64 bytes (8 bytes/row, gfxset selects low/high 4 bytes),
        // 16x16 tiles occupy 128 bytes (8 bytes/row), and 32x32 tiles occupy 512 bytes (16 bytes/row).
        let (tile_bytes, row_bytes) = match layer {
            1 => (64usize, 8usize),
            2 => (128usize, 8usize),
            _ => (512usize, 16usize),
        };
        let w = SCREEN_WIDTH as usize;
        let h = SCREEN_HEIGHT as usize;
        let rgba = self.fb.rgba_mut();

        for vy in 0..h {
            let line_sx = if rowscroll_en {
                let row_delta = i32::from(
                    self.bus
                        .gfxram
                        .get(other_base + (((vy + VIS_Y0 as usize) + other_offs) & 0x3FF))
                        .copied()
                        .unwrap_or(0) as i16,
                );
                scrollx.wrapping_add(row_delta)
            } else {
                scrollx
            };
            let sy = ((vy as i32 + VIS_Y0 + scrolly) as usize) & map_mask;
            let ty = sy >> tile_shift;
            let py_base = sy & pix_mask;
            let dst_row = vy * w;
            let mut vx = 0usize;
            while vx < w {
                let sx = ((vx as i32 + VIS_X0 + line_sx) as usize) & map_mask;
                let tx = sx >> tile_shift;
                let px0 = sx & pix_mask;
                let span = (tile_px - px0).min(w - vx);

                // CPS-1 tilemap scan order (audited against MAME cps1_v.cpp tilemap0/1/2_scan).
                let tile_idx = match layer {
                    1 => ((ty & 0x1F) + ((tx & 0x3F) << 5) + ((ty & 0x20) << 6)) & 0xFFF,
                    2 => ((ty & 0x0F) + ((tx & 0x3F) << 4) + ((ty & 0x30) << 6)) & 0xFFF,
                    _ => ((ty & 0x07) + ((tx & 0x3F) << 3) + ((ty & 0x38) << 6)) & 0xFFF,
                };
                let entry_word = base_word + tile_idx * 2;
                let raw_code = self.bus.gfxram.get(entry_word).copied().unwrap_or(0);
                let code = usize::from(if layer == 3 { raw_code & 0x3FFF } else { raw_code });
                let attr = self.bus.gfxram.get(entry_word + 1).copied().unwrap_or(0);
                let col = usize::from(attr & 0x1F);
                let flipx = (attr & 0x20) != 0;
                let flipy = (attr & 0x40) != 0;
                let group = usize::from((attr >> 7) & 3);
                let hi_mask = prio_masks[group];

                let tile_base = code.saturating_mul(tile_bytes);
                if tile_base + tile_bytes <= self.gfx_chunky.len() {
                    let py = if flipy { pix_mask - py_base } else { py_base };
                    let gfxset_off = if layer == 1 { ((tile_idx >> 5) & 1) * 4 } else { 0 };
                    let src_row = tile_base + py * row_bytes + gfxset_off;
                    let pal_base = pal_page + (col << 4);
                    for dx in 0..span {
                        let px = if flipx { pix_mask - (px0 + dx) } else { px0 + dx };
                        let packed = self.gfx_chunky[src_row + (px >> 1)];
                        let pen = (packed >> ((px & 1) << 2)) & 0x0F;
                        if pen == 0x0F {
                            continue;
                        }
                        let p_idx = dst_row + vx + dx;
                        if mark_high_only {
                            if (hi_mask & (1 << pen)) != 0 {
                                self.prio_buf[p_idx] = 1;
                            }
                        } else {
                            let c = self.palette
                                [(pal_base + usize::from(pen)).min(PALETTE_ENTRIES - 1)];
                            let o = p_idx * 4;
                            rgba[o..o + 4].copy_from_slice(&c);
                        }
                    }
                }
                vx += span;
            }
        }
    }

    fn render_frame(&mut self) {
        self.build_palette();
        let bg = self.palette[0xBFF];
        for px in self.fb.rgba_mut().as_chunks_mut::<4>().0 {
            *px = bg;
        }
        self.prio_buf.fill(0);

        let lc = self.bus.cps_b_regs[self.bus.layer_enable_reg / 2];
        let order = [
            ((lc >> 6) & 3) as u8,
            ((lc >> 8) & 3) as u8,
            ((lc >> 10) & 3) as u8,
            ((lc >> 12) & 3) as u8,
        ];
        for i in 0..4 {
            let layer = order[i];
            if layer == 0 && i > 0 && order[i - 1] != 0 {
                self.render_tilemap(order[i - 1], true);
            }
            if layer == 0 {
                self.render_sprites();
            } else {
                self.render_tilemap(layer, false);
            }
        }
    }

    fn step_sound(&mut self, main_cycles: u64, render_audio: bool) {
        if self.pic_enabled {
            let pnum = main_cycles * PIC_INST_RATE_HZ + self.pic_frac;
            let psteps = pnum / self.main_clock_hz;
            self.pic_frac = pnum % self.main_clock_hz;
            let target = self.pic_cpu.cycles().saturating_add(psteps);
            let mut pbus = PicSoundBus {
                pic_rom: &self.pic_rom,
                oki: &mut self.oki,
                oki_raw: &self.oki_raw,
                oki_view: &mut self.oki_view,
                oki_bank: &mut self.oki_bank,
                soundlatch: &mut self.bus.soundlatch,
                soundlatch_pending: &mut self.bus.soundlatch_pending,
                portb: &mut self.pic_portb,
                portc: &mut self.pic_portc,
            };
            self.pic_cpu.run(&mut pbus, target);
        }

        let oki_div = u64::from(self.oki.clocks_per_sample());
        let onum = main_cycles * OKI_CLOCK_HZ + self.oki_frac;
        let denom = self.main_clock_hz * oki_div;
        let samples = (onum / denom) as usize;
        self.oki_frac = onum % denom;

        if render_audio {
            self.raw_audio.clear();
            for _ in 0..samples {
                self.raw_audio.push(self.oki.step_sample(&self.oki_view));
            }
            self.mixer.begin_frame(AUDIO_FRAMES_PER_VIDEO_FRAME);
            self.mixer.mix_resampled_mono(&self.raw_audio, 256);
            self.mixer.finish_frame(false);
        } else {
            for _ in 0..samples {
                let _ = self.oki.step_sample(&self.oki_view);
            }
        }
    }
}

impl ArcadeDriver for Cps1blPicDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "MC68000 @ {} MHz, PIC16C57 + OKI6295 @ 1 MHz, Bootleg CPS-1 384x224 @ 60 Hz",
            self.main_clock_hz / 1_000_000
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let eff_clock = (self.main_clock_hz * u64::from(self.cpu_speed_pct)) / 100;
        let (start, end) = frame::bounds_rate(self.main_cpu.cycles(), eff_clock, 60, 1);
        if start >= 0 {
            self.bus.vblank_irq = true;
            self.main_cpu.invalidate_irq_cache();
        }
        let start_cyc = self.main_cpu.cycles();
        self.main_cpu.run(&mut self.bus, end);
        let ran = self.main_cpu.cycles().saturating_sub(start_cyc);
        self.step_sound(ran.max(1), render_audio);
        if render_video {
            self.render_frame();
        }
    }

    fn reset(&mut self) {
        self.bus.reset();
        self.main_cpu.reset(&mut self.bus);
        self.pic_cpu.power_on_reset();
        self.pic_portb = 0xFF;
        self.pic_portc = 0xFF;
        self.oki.reset();
        self.oki_bank = 0;
        self.mixer.reset();
        self.pic_frac = 0;
        self.oki_frac = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_WIDTH, height: SCREEN_HEIGHT, rgba: self.fb.rgba() }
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

    fn nvram(&self) -> Option<&[u8]> {
        if self.bus.kind == BoardKind::Slampic2 { None } else { Some(&self.bus.eeprom.data) }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if self.bus.kind != BoardKind::Slampic2 {
            self.bus.eeprom.load(data);
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CPIC", 1, |io, _| {
            self.main_cpu.state(io);
            self.pic_cpu.state(io);
            self.oki.state(io);
            self.bus.main_ram.state(io);
            self.bus.work_ram_f0.state(io);
            self.bus.qsound_ram.state(io);
            self.bus.gfxram.state(io);
            self.bus.bootleg_spriteram.state(io);
            self.bus.cps_a_regs.state(io);
            self.bus.cps_b_regs.state(io);
            self.bus.sprite_base.state(io);
            self.bus.eeprom.state(io);
            self.bus.soundlatch.state(io);
            self.bus.soundlatch_pending.state(io);
            self.bus.vblank_irq.state(io);
            self.pic_portb.state(io);
            self.pic_portc.state(io);
            self.oki_bank.state(io);
            self.pic_frac.state(io);
            self.oki_frac.state(io);
        });
    }
}
