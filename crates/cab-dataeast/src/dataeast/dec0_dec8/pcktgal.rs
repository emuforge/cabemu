//! Data East Pocket Gal / Super Pool III (`pcktgal`, `pcktgalb`, `pcktgalba`, `pcktgal2`,
//! `pcktgal2j`, `spool3`, `spool3i`) arcade board family driver.
//!
//! Hardware overview derived from audited MAME `mame0289` (`src/mame/dataeast/pcktgal.cpp`,
//! `decbac06.cpp`, `decbac06.h`, `deco222.cpp`, `BSD-3-Clause`, copyright Bryan McPhail):
//! - Main CPU: MOS 6502 @ 2.000 MHz, dual 8 KiB ROM bank windows at `$4000..=$5FFF` and
//!   `$6000..=$7FFF`, VBlank NMI.
//! - Audio CPU: DECO 222 encrypted 6502 @ 1.500 MHz (`pcktgal`, `pcktgalb`, `pcktgalba`) or
//!   unencrypted MOS 6502 @ 1.500 MHz (`pcktgal2`, `pcktgal2j`, `spool3`, `spool3i`), 16 KiB
//!   ROM bank at `$4000..=$7FFF`, main-triggered NMI, MSM5205 VCK-driven IRQ (`HOLD_LINE`).
//! - Audio chips: Yamaha YM2203 (OPN) @ 1.500 MHz + Yamaha YM3812 (OPL2) @ 3.000 MHz +
//!   OKI MSM5205 ADPCM @ 384 kHz (`/48` = 8 kHz 4-bit ADPCM), mixed mono via native-rate
//!   resampling.
//! - Video: 256x224 visible (`0..256`, `16..240` of 256x256 @ 60.0 Hz), 512-entry DECO RM-C3
//!   resistor-weighted PROM palette, DECO BAC06 8x8x4bpp playfield (`DecoBac06::draw` on
//!   original PCBs, `DecoBac06::draw_bootleg` on bootlegs), and 128 16x16x2bpp sprites.

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::levels::{DOUBLE, MSM5205, OPL, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Palette};
use forge_6502::{Bus as Bus6502, Cpu as Cpu6502, Variant as Cpu6502Variant};
use forge_deco16::{Bus as Deco16Bus, Config as Deco16Config, Cpu as Deco16Cpu, DecryptorConfig};
use forge_msm5205::{BitWidth, Msm5205};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;

use crate::dataeast::shared::{
    DecoBac06, DecoScreen, DecodedGfx, DrawFlags, init_rmc3_palette_from_prom,
};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Data East Pocket Gal / Super Pool III hardware.
pub const DRIVER_ID: &str = "deco_pcktgal";

/// Static driver factory registered in `cab-drivers`.
pub const FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Data East Pocket Gal / Super Pool III",
    create: create_driver,
};

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VIS_Y0: i32 = 16;
const TOTAL_SCANLINES: usize = 256;
const VBLANK_START_LINE: usize = 240;
const REFRESH_HZ: f64 = 60.0;
const MAIN_HZ: u64 = 2_000_000;
const AUDIO_HZ: u64 = 1_500_000;
const YM1_CLK_HZ: u64 = 1_500_000;
const YM2_CLK_HZ: u64 = 3_000_000;
const MSM_CLK_HZ: u64 = 384_000;
const MSM_DIVIDER: u64 = 48; // S48_4B = 8000 Hz

const PCKTGAL_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

// ---------------------------------------------------------------------------
// ROM Set Descriptors (7 sets)
// ---------------------------------------------------------------------------

static PCKTGAL_MAIN: &[RomEntry] = &[RomEntry {
    name: "eb04.j7",
    size: 0x10000,
    crc32: 0x8215_d60d,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];
static PCKTGAL_AUDIO: &[RomEntry] = &[RomEntry {
    name: "eb03.f2",
    size: 0x10000,
    crc32: 0xcb02_9b02,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];
static PCKTGAL_CHARS: &[RomEntry] = &[
    RomEntry {
        name: "eb01.d11",
        size: 0x10000,
        crc32: 0x6354_2c3d,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eb02.d12",
        size: 0x10000,
        crc32: 0xa9dc_d339,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static PCKTGAL_SPRITES: &[RomEntry] = &[RomEntry {
    name: "eb00.a1",
    size: 0x10000,
    crc32: 0x6c1a_14a8,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];
static PCKTGAL_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "eb05.k14",
        size: 0x0200,
        crc32: 0x3b61_98cb,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eb06.k15",
        size: 0x0200,
        crc32: 0x1fbd_4b59,
        offset: 0x0200,
        flags: RomFlags::NONE,
    },
];
static PCKTGAL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: PCKTGAL_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: PCKTGAL_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: PCKTGAL_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PCKTGAL_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0x00, entries: PCKTGAL_PROMS },
];
static PCKTGAL_DESC: RomSetDesc = RomSetDesc {
    shortname: "pcktgal",
    parent: None,
    bios: None,
    description: "Pocket Gal (Japan)",
    year: "1987",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: PCKTGAL_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PCKTGAL_REGIONS,
};

static PCKTGALB_MAIN: &[RomEntry] = &[RomEntry {
    name: "sexybill.001",
    size: 0x10000,
    crc32: 0x4acb_3e84,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];
static PCKTGALB_CHARS: &[RomEntry] = &[
    RomEntry {
        name: "sexybill.005",
        size: 0x10000,
        crc32: 0x3128_dc7b,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sexybill.006",
        size: 0x10000,
        crc32: 0x0fc9_1eeb,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static PCKTGALB_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "sexybill.003",
        size: 0x08000,
        crc32: 0x5818_2daa,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sexybill.004",
        size: 0x08000,
        crc32: 0x33a6_7af6,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
];
static PCKTGALB_PLDS: &[RomEntry] = &[
    RomEntry {
        name: "pal16l8",
        size: 0x0104,
        crc32: 0xb8d4_b318,
        offset: 0x0000,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "pal16r6",
        size: 0x0104,
        crc32: 0x43aa_d537,
        offset: 0x0200,
        flags: RomFlags::OPTIONAL,
    },
];
static PCKTGALB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: PCKTGALB_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: PCKTGAL_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: PCKTGALB_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PCKTGALB_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0x00, entries: PCKTGAL_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x00400, fill_byte: 0x00, entries: PCKTGALB_PLDS },
];
static PCKTGALB_DESC: RomSetDesc = RomSetDesc {
    shortname: "pcktgalb",
    parent: Some("pcktgal"),
    bios: None,
    description: "Pocket Gal (Yada East bootleg)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: PCKTGAL_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PCKTGALB_REGIONS,
};

static PCKTGALBA_MAIN: &[RomEntry] = &[RomEntry {
    name: "sex_v1.3",
    size: 0x10000,
    crc32: 0xe278_da6b,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];
static PCKTGALBA_AUDIO: &[RomEntry] = &[RomEntry {
    name: "2_sex",
    size: 0x10000,
    crc32: 0xcb02_9b02,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];
static PCKTGALBA_CHARS: &[RomEntry] = &[
    RomEntry {
        name: "5_sex",
        size: 0x10000,
        crc32: 0x3128_dc7b,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6_sex",
        size: 0x10000,
        crc32: 0x0fc9_1eeb,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static PCKTGALBA_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "3_sex",
        size: 0x08000,
        crc32: 0x5818_2daa,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4_sex",
        size: 0x08000,
        crc32: 0x33a6_7af6,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
];
static PCKTGALBA_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "prom1",
        size: 0x0200,
        crc32: 0x3b61_98cb,
        offset: 0x0000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "prom2",
        size: 0x0200,
        crc32: 0x1fbd_4b59,
        offset: 0x0200,
        flags: RomFlags::BAD_DUMP,
    },
];
static PCKTGALBA_Z80: &[RomEntry] = &[RomEntry {
    name: "7_sex.u45",
    size: 0x4000,
    crc32: 0x65b0_b6d0,
    offset: 0x0000,
    flags: RomFlags::OPTIONAL,
}];
static PCKTGALBA_CARD_CHARS: &[RomEntry] = &[
    RomEntry {
        name: "8_sex.u35",
        size: 0x2000,
        crc32: 0x36e4_50e5,
        offset: 0x0000,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "9_sex.u36",
        size: 0x2000,
        crc32: 0xffcc_1198,
        offset: 0x2000,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "10_sex.u37",
        size: 0x2000,
        crc32: 0x73cf_56a0,
        offset: 0x4000,
        flags: RomFlags::OPTIONAL,
    },
];
static PCKTGALBA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: PCKTGALBA_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: PCKTGALBA_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: PCKTGALBA_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PCKTGALBA_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0x00, entries: PCKTGALBA_PROMS },
    RomRegionDesc { name: "z80", total_size: 0x04000, fill_byte: 0xFF, entries: PCKTGALBA_Z80 },
    RomRegionDesc {
        name: "card_chars",
        total_size: 0x06000,
        fill_byte: 0x00,
        entries: PCKTGALBA_CARD_CHARS,
    },
];
static PCKTGALBA_DESC: RomSetDesc = RomSetDesc {
    shortname: "pcktgalba",
    parent: Some("pcktgal"),
    bios: None,
    description: "Pocket Gal / unknown card game",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: PCKTGAL_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PCKTGALBA_REGIONS,
};

static PCKTGAL2_MAIN: &[RomEntry] = &[RomEntry {
    name: "eb04-2.j7",
    size: 0x10000,
    crc32: 0x0c7f_2905,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];
static PCKTGAL2_AUDIO: &[RomEntry] = &[RomEntry {
    name: "eb03-2.f2",
    size: 0x10000,
    crc32: 0x9408_ffb4,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];
static PCKTGAL2_CHARS: &[RomEntry] = &[
    RomEntry {
        name: "eb01-2.rom",
        size: 0x10000,
        crc32: 0xe52b_1f97,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eb02-2.rom",
        size: 0x10000,
        crc32: 0xf30d_965d,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static PCKTGAL2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: PCKTGAL2_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: PCKTGAL2_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: PCKTGAL2_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PCKTGAL_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0x00, entries: PCKTGAL_PROMS },
];
static PCKTGAL2_DESC: RomSetDesc = RomSetDesc {
    shortname: "pcktgal2",
    parent: Some("pcktgal"),
    bios: None,
    description: "Pocket Gal 2 (English)",
    year: "1989",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: PCKTGAL_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PCKTGAL2_REGIONS,
};

static PCKTGAL2J_CHARS: &[RomEntry] = &[
    RomEntry {
        name: "eb01-2.d11",
        size: 0x10000,
        crc32: 0x8f42_ab1a,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eb02-2.d12",
        size: 0x10000,
        crc32: 0xf394_cb35,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static PCKTGAL2J_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: PCKTGAL2_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: PCKTGAL2_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: PCKTGAL2J_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PCKTGAL_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0x00, entries: PCKTGAL_PROMS },
];
static PCKTGAL2J_DESC: RomSetDesc = RomSetDesc {
    shortname: "pcktgal2j",
    parent: Some("pcktgal"),
    bios: None,
    description: "Pocket Gal 2 (Japanese)",
    year: "1989",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: PCKTGAL_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PCKTGAL2J_REGIONS,
};

static SPOOL3_CHARS: &[RomEntry] = &[
    RomEntry {
        name: "deco2.bin",
        size: 0x10000,
        crc32: 0x0a23_f0cf,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "deco3.bin",
        size: 0x10000,
        crc32: 0x55ea_7c45,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static SPOOL3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: PCKTGAL2_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: PCKTGAL2_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: SPOOL3_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PCKTGAL_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0x00, entries: PCKTGAL_PROMS },
];
static SPOOL3_DESC: RomSetDesc = RomSetDesc {
    shortname: "spool3",
    parent: Some("pcktgal"),
    bios: None,
    description: "Super Pool III (English)",
    year: "1989",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: PCKTGAL_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SPOOL3_REGIONS,
};

static SPOOL3I_MAIN: &[RomEntry] = &[RomEntry {
    name: "de1.bin",
    size: 0x10000,
    crc32: 0xa599_80fe,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];
static SPOOL3I_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: SPOOL3I_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: PCKTGAL2_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: SPOOL3_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PCKTGAL_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0x00, entries: PCKTGAL_PROMS },
];
static SPOOL3I_DESC: RomSetDesc = RomSetDesc {
    shortname: "spool3i",
    parent: Some("pcktgal"),
    bios: None,
    description: "Super Pool III (I-Vics)",
    year: "1990",
    manufacturer: "Data East Corporation (I-Vics license)",
    driver_id: DRIVER_ID,
    screen: PCKTGAL_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SPOOL3I_REGIONS,
};

/// All static ROM set descriptors for the `pcktgal` board family.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &PCKTGAL_DESC,
    &PCKTGALB_DESC,
    &PCKTGALBA_DESC,
    &PCKTGAL2_DESC,
    &PCKTGAL2J_DESC,
    &SPOOL3_DESC,
    &SPOOL3I_DESC,
];

// ---------------------------------------------------------------------------
// Graphics Decoding & Helpers
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn decode_gfx_count(
    rom: &[u8],
    width: usize,
    height: usize,
    count: usize,
    plane_offsets: &[usize],
    x_offsets: &[usize],
    y_offsets: &[usize],
    char_inc: usize,
) -> DecodedGfx {
    let planes = plane_offsets.len();
    let tile_pixels = width * height;
    let mut pixels = vec![0u8; count * tile_pixels];
    for tile in 0..count {
        let tile_base = tile * char_inc;
        let dst_base = tile * tile_pixels;
        for (y, &yoff) in y_offsets.iter().take(height).enumerate() {
            let row_dst = dst_base + y * width;
            for (x, &xoff) in x_offsets.iter().take(width).enumerate() {
                let mut pix = 0u8;
                for (p, &poff) in plane_offsets.iter().enumerate() {
                    let bit_pos = tile_base + poff + yoff + xoff;
                    let byte_idx = bit_pos >> 3;
                    if byte_idx < rom.len() {
                        let shift = 7 - (bit_pos & 7);
                        let bit = (rom[byte_idx] >> shift) & 1;
                        pix |= bit << (planes - 1 - p);
                    }
                }
                pixels[row_dst + x] = pix;
            }
        }
    }
    DecodedGfx { width, height, count, pixels }
}

/// Applies `pcktgal_state::init_original` 16-byte half-swapping on every 32-byte block of `chars`.
fn swap_original_chars(chars: &mut [u8]) {
    for chunk in chars.as_chunks_mut::<32>().0 {
        let (lo, hi) = chunk.split_at_mut(16);
        lo.swap_with_slice(hi);
    }
}

fn decode_chars(rom: &[u8], is_bootleg: bool) -> DecodedGfx {
    let planes = if is_bootleg {
        [0x18000 * 8, 0x8000 * 8, 0x10000 * 8, 0]
    } else {
        [0x10000 * 8, 0, 0x18000 * 8, 0x8000 * 8]
    };
    let xoff = [0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56];
    decode_gfx_count(rom, 8, 8, 4096, &planes, &xoff, &yoff, 8 * 8)
}

fn decode_sprites(rom: &[u8], is_bootleg: bool) -> DecodedGfx {
    let planes = [0x8000 * 8, 0];
    let xoff = if is_bootleg {
        [135, 134, 133, 132, 131, 130, 129, 128, 7, 6, 5, 4, 3, 2, 1, 0]
    } else {
        [128, 129, 130, 131, 132, 133, 134, 135, 0, 1, 2, 3, 4, 5, 6, 7]
    };
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    decode_gfx_count(rom, 16, 16, 1024, &planes, &xoff, &yoff, 32 * 8)
}

#[inline]
fn pad_with_stick(input: &FrameInput, player: usize) -> u16 {
    let mut bits = input.pads[player].0;
    let lx = input.axes[player][0];
    let ly = input.axes[player][1];
    const DEADZONE: i16 = 8192;
    if lx < -DEADZONE {
        bits |= ArcadePad::LEFT;
    } else if lx > DEADZONE {
        bits |= ArcadePad::RIGHT;
    }
    if ly > DEADZONE {
        bits |= ArcadePad::UP;
    } else if ly < -DEADZONE {
        bits |= ArcadePad::DOWN;
    }
    bits
}

#[inline]
fn scale_cycles(base: u64, pct: u32) -> u64 {
    ((base * u64::from(pct.clamp(25, 400))) / 100).max(1)
}

#[inline]
fn frame_audio_samples(sample_rate: u32, refresh_hz: f64, frac_num: &mut u64) -> usize {
    let denom = (refresh_hz * 1_000_000.0).round().max(1.0) as u64;
    let total = u64::from(sample_rate) * 1_000_000 + *frac_num;
    let count = total / denom;
    *frac_num = total % denom;
    count as usize
}

// ---------------------------------------------------------------------------
// Hardware State & Bus Adapters
// ---------------------------------------------------------------------------

struct PcktgalHw {
    desc: &'static RomSetDesc,
    is_bootleg: bool,

    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    chars: DecodedGfx,
    sprites: DecodedGfx,
    palette: Palette,

    main_ram: [u8; 0x800],
    spriteram: [u8; 0x200],
    audio_ram: [u8; 0x800],
    tilegen: DecoBac06,

    main_bank0: u8,
    main_bank1: u8,
    sound_bank: u8,
    sound_latch: u8,
    audio_nmi_pulse: bool,
    audio_irq_hold: bool,
    vblank: bool,

    msm: Msm5205,
    msm_next: u16,
    msm_toggle: u8,
    msm_clk_acc: u64,

    ym1: Ym2203,
    ym2: Opl,
    ym1_clk_acc: u64,
    ym2_clk_acc: u64,
    ym1_buf: Vec<i16>,
    ym2_buf: Vec<i16>,
    msm_buf: Vec<i16>,
    mixer: AudioMixer,
    audio_frac: u64,

    input: FrameInput,
    dsw_base: u8,
    cpu_speed_percent: u32,
    screen: DecoScreen,
}

impl PcktgalHw {
    fn read_p1(&self) -> u8 {
        let p1 = pad_with_stick(&self.input, 0);
        let p2 = self.input.pads[1].0;
        let mut v = 0xFFu8;
        if (p1 & ArcadePad::RIGHT) != 0 {
            v &= !0x01;
        }
        if (p1 & ArcadePad::LEFT) != 0 {
            v &= !0x02;
        }
        if (p1 & ArcadePad::DOWN) != 0 {
            v &= !0x04;
        }
        if (p1 & ArcadePad::UP) != 0 {
            v &= !0x08;
        }
        if (p1 & ArcadePad::START) != 0 {
            v &= !0x10;
        }
        if (p2 & ArcadePad::START) != 0 {
            v &= !0x20;
        }
        if (p1 & ArcadePad::BTN2) != 0 {
            v &= !0x40;
        }
        if (p1 & ArcadePad::BTN1) != 0 {
            v &= !0x80;
        }
        v
    }

    fn read_p2(&self) -> u8 {
        let p2 = pad_with_stick(&self.input, 1);
        let p1_raw = self.input.pads[0].0;
        let p2_raw = self.input.pads[1].0;
        let mut v = 0xFFu8;
        if (p2 & ArcadePad::RIGHT) != 0 {
            v &= !0x01;
        }
        if (p2 & ArcadePad::LEFT) != 0 {
            v &= !0x02;
        }
        if (p2 & ArcadePad::DOWN) != 0 {
            v &= !0x04;
        }
        if (p2 & ArcadePad::UP) != 0 {
            v &= !0x08;
        }
        if (p1_raw & ArcadePad::COIN) != 0 {
            v &= !0x10;
        }
        if (p2_raw & ArcadePad::COIN) != 0 {
            v &= !0x20;
        }
        if (p2 & ArcadePad::BTN2) != 0 {
            v &= !0x40;
        }
        if (p2 & ArcadePad::BTN1) != 0 {
            v &= !0x80;
        }
        v
    }

    fn read_dsw(&self) -> u8 {
        if self.input.dip_a != 0 { self.input.dip_a } else { self.dsw_base }
    }

    #[inline]
    fn vram8_r(&self, off: usize) -> u8 {
        let shift = ((!(off as u8) & 1) << 3) as u16;
        ((self.tilegen.vram_r(off >> 1) >> shift) & 0xFF) as u8
    }

    #[inline]
    fn vram8_w(&mut self, off: usize, val: u8) {
        let shift = ((!(off as u8) & 1) << 3) as u16;
        self.tilegen.vram_w(off >> 1, u16::from(val) << shift, 0x00FFu16 << shift);
    }

    #[inline]
    fn scrollreg8_r(&self, off: usize) -> u8 {
        let shift = ((!(off as u8) & 1) << 3) as u16;
        ((self.tilegen.scrollreg_r(off >> 1) >> shift) & 0xFF) as u8
    }

    #[inline]
    fn scrollreg8_w(&mut self, off: usize, val: u8) {
        let shift = if off < 4 { ((!(off as u8) & 1) << 3) as u16 } else { 0 };
        self.tilegen.scrollreg_w(off >> 1, u16::from(val) << shift, 0x00FFu16 << shift);
    }

    fn main_read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x07FF => self.main_ram[usize::from(addr)],
            0x0800..=0x0FFF => self.vram8_r(usize::from(addr - 0x0800)),
            0x1000..=0x11FF => self.spriteram[usize::from(addr - 0x1000)],
            0x1800 => self.read_p1(),
            0x1810..=0x181F => self.scrollreg8_r(usize::from(addr - 0x1810)),
            0x1A00 => self.read_p2(),
            0x1C00 => self.read_dsw(),
            0x4000..=0x5FFF => {
                let off = usize::from(self.main_bank0 & 1) * 0x4000 + usize::from(addr - 0x4000);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x6000..=0x7FFF => {
                let off =
                    0x2000 + usize::from(self.main_bank1 & 1) * 0x4000 + usize::from(addr - 0x6000);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x8000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn main_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x07FF => self.main_ram[usize::from(addr)] = val,
            0x0800..=0x0FFF => self.vram8_w(usize::from(addr - 0x0800), val),
            0x1000..=0x11FF => self.spriteram[usize::from(addr - 0x1000)] = val,
            0x1800..=0x1807 => {
                self.tilegen.ctrlreg_w(usize::from(addr - 0x1800) >> 1, u16::from(val), 0x00FF);
            }
            0x1810..=0x181F => self.scrollreg8_w(usize::from(addr - 0x1810), val),
            0x1A00 => {
                self.sound_latch = val;
                self.audio_nmi_pulse = true;
            }
            0x1C00 => {
                self.main_bank0 = val & 1;
                self.main_bank1 = (val >> 1) & 1;
            }
            _ => {}
        }
    }

    fn audio_read(&mut self, addr: u16) -> u8 {
        if addr == 0xFFFE || addr == 0xFFFF {
            self.audio_irq_hold = false;
        }
        match addr {
            0x0000..=0x07FF => self.audio_ram[usize::from(addr)],
            0x3000 => self.sound_latch,
            0x3400 => 0x00,
            0x4000..=0x7FFF => {
                let off = usize::from(self.sound_bank & 1) * 0x4000 + usize::from(addr - 0x4000);
                self.audio_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x8000..=0xFFFF => self.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn audio_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x07FF => self.audio_ram[usize::from(addr)] = val,
            0x0800..=0x0801 => self.ym1.write_port((addr & 1) as u8, val),
            0x1000..=0x1001 => self.ym2.write_port((addr & 1) as u8, val),
            0x1800 => self.msm_next = u16::from(val),
            0x2000 => {
                self.sound_bank = (val >> 2) & 1;
                self.msm.set_reset(((val >> 1) & 1) != 0);
            }
            _ => {}
        }
    }

    fn step_sound_chips(
        &mut self,
        ym1_clks: u64,
        ym2_clks: u64,
        msm_clks: u64,
        render_audio: bool,
    ) {
        self.ym1_clk_acc += ym1_clks;
        loop {
            let cps = u64::from(self.ym1.clocks_per_sample());
            if self.ym1_clk_acc < cps {
                break;
            }
            self.ym1_clk_acc -= cps;
            if render_audio {
                self.ym1_buf.push(half(
                    self.ym1.step_sample_mixed(route(0.60, YM2203_FM), route(0.60, YM2203_SSG)),
                ));
            } else {
                self.ym1.step_timers_only(1);
            }
        }

        self.ym2_clk_acc += ym2_clks;
        let opl_cps = u64::from(self.ym2.clocks_per_sample());
        while self.ym2_clk_acc >= opl_cps {
            self.ym2_clk_acc -= opl_cps;
            if render_audio {
                self.ym2_buf.push(self.ym2.step_sample());
            } else {
                self.ym2.step_timers_only(1);
            }
        }

        self.msm_clk_acc += msm_clks;
        while self.msm_clk_acc >= MSM_DIVIDER {
            self.msm_clk_acc -= MSM_DIVIDER;
            if !self.msm.reset_pin {
                let nibble = ((self.msm_next >> 4) & 0x0F) as u8;
                self.msm.write_data(nibble);
                self.msm_next = self.msm_next.wrapping_shl(4);
                self.msm_toggle = 1 - self.msm_toggle;
                if self.msm_toggle != 0 {
                    self.audio_irq_hold = true;
                }
                let s = self.msm.step_vck();
                if render_audio {
                    self.msm_buf.push(s);
                }
            } else if render_audio {
                self.msm_buf.push(0);
            }
        }
    }

    fn render_frame(&mut self) {
        self.screen.clear([0, 0, 0, 0xFF]);
        let flip = (self.tilegen.ctrlreg[0] & 0x80) != 0;
        self.tilegen.flip_screen = flip;

        if self.is_bootleg {
            self.tilegen.draw_bootleg(
                &mut self.screen,
                &self.palette,
                &self.chars,
                &self.chars,
                false,
                2,
                256,
                VIS_Y0,
                DrawFlags::OPAQUE,
                0,
                0xFF,
                |_, _, _| {},
            );
        } else {
            self.tilegen.draw(
                &mut self.screen,
                &self.palette,
                &self.chars,
                &self.chars,
                256,
                VIS_Y0,
                DrawFlags::OPAQUE,
                0,
                0xFF,
                |_, _, _| {},
            );
        }

        // Draw 128 16x16x2bpp sprites
        for offs in (0..0x200usize).step_by(4) {
            if self.spriteram[offs] == 0xF8 {
                continue;
            }
            let mut sx = 240 - i32::from(self.spriteram[offs + 2]);
            let mut sy = 240 - i32::from(self.spriteram[offs]);
            let attr = self.spriteram[offs + 1];
            let mut fx = (attr & 0x04) != 0;
            let mut fy = (attr & 0x02) != 0;
            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                fx = !fx;
                fy = !fy;
            }
            let code = usize::from(self.spriteram[offs + 3]) + (usize::from(attr & 1) << 8);
            let color = usize::from((attr & 0x70) >> 4);
            self.blit_sprite(code, color, fx, fy, sx, sy);
        }
    }

    fn blit_sprite(&mut self, code: usize, color: usize, fx: bool, fy: bool, sx: i32, sy: i32) {
        let tile = self.sprites.tile(code);
        if tile.is_empty() {
            return;
        }
        let pal_base = (color & 7) << 2;
        for py in 0..16i32 {
            let screen_y = sy + py - VIS_Y0;
            if !(0..SCREEN_H as i32).contains(&screen_y) {
                continue;
            }
            let src_y = if fy { (15 - py) as usize } else { py as usize };
            let src_row = src_y * 16;
            for px in 0..16i32 {
                let screen_x = sx + px;
                if !(0..SCREEN_W as i32).contains(&screen_x) {
                    continue;
                }
                let src_x = if fx { (15 - px) as usize } else { px as usize };
                let pen = tile[src_row + src_x];
                if pen != 0 {
                    self.screen.set_pixel(
                        screen_x as u32,
                        screen_y as u32,
                        self.palette.get(pal_base + usize::from(pen)),
                    );
                }
            }
        }
    }
}

struct MainBus<'a>(&'a mut PcktgalHw);

impl Bus6502 for MainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.main_read(addr)
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.0.main_write(addr, val);
    }

    fn nmi(&mut self) -> bool {
        self.0.vblank
    }
}

struct AudioBus<'a>(&'a mut PcktgalHw);

impl Deco16Bus for AudioBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.audio_read(addr)
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.0.audio_write(addr, val);
    }

    fn irq(&mut self) -> bool {
        self.0.audio_irq_hold
    }
}

// ---------------------------------------------------------------------------
// Driver Struct & Trait Implementation
// ---------------------------------------------------------------------------

/// Complete Data East Pocket Gal / Super Pool III arcade board driver.
pub struct PcktgalDriver {
    main_cpu: Cpu6502,
    audio_cpu: Deco16Cpu,
    hw: PcktgalHw,
}

impl PcktgalDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let is_bootleg = matches!(desc.shortname, "pcktgalb" | "pcktgalba");
        let audio_encrypted = matches!(desc.shortname, "pcktgal" | "pcktgalb" | "pcktgalba");

        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let mut chars_raw = rom_set.require_region("chars")?.to_vec();
        if !is_bootleg {
            swap_original_chars(&mut chars_raw);
        }
        let sprites_raw = rom_set.require_region("sprites")?;
        let proms_raw = rom_set.require_region("proms")?;

        let chars = decode_chars(&chars_raw, is_bootleg);
        let sprites = decode_sprites(sprites_raw, is_bootleg);

        let mut palette = Palette::new(512);
        init_rmc3_palette_from_prom(&mut palette, proms_raw);

        let mut msm = Msm5205::new();
        msm.set_bit_width(BitWidth::Bit4);
        msm.set_s1_s2(true, false); // /48 = 8000 Hz (S48_4B)

        let decryptor =
            if audio_encrypted { DecryptorConfig::deco222() } else { DecryptorConfig::identity() };

        let hw = PcktgalHw {
            desc,
            is_bootleg,
            main_rom,
            audio_rom,
            chars,
            sprites,
            palette,
            main_ram: [0; 0x800],
            spriteram: [0; 0x200],
            audio_ram: [0; 0x800],
            tilegen: DecoBac06::new(),
            main_bank0: 0,
            main_bank1: 0,
            sound_bank: 0,
            sound_latch: 0,
            audio_nmi_pulse: false,
            audio_irq_hold: false,
            vblank: false,
            msm,
            msm_next: 0,
            msm_toggle: 0,
            msm_clk_acc: 0,
            ym1: Ym2203::new(),
            ym2: Opl::ym3812(),
            ym1_clk_acc: 0,
            ym2_clk_acc: 0,
            ym1_buf: Vec::with_capacity(512),
            ym2_buf: Vec::with_capacity(1024),
            msm_buf: Vec::with_capacity(256),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_frac: 0,
            input: FrameInput::default(),
            dsw_base: 0xBF,
            cpu_speed_percent: config.cpu_speed_percent,
            screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        };

        let mut driver = Self {
            main_cpu: Cpu6502::new(Cpu6502Variant::Nmos),
            audio_cpu: Deco16Cpu::with_config(Deco16Config::encrypted_6502(decryptor)),
            hw,
        };
        driver.apply_config(config);
        driver.reset();
        Ok(driver)
    }
}

/// Instantiates a Data East Pocket Gal / Super Pool III board driver.
///
/// # Errors
/// Returns an error if required ROM regions are missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(PcktgalDriver::new(rom_set, config)?))
}

impl ArcadeDriver for PcktgalDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.hw.desc
    }

    fn hardware_summary(&self) -> String {
        if self.hw.is_bootleg {
            "6502 @ 2.00 MHz + DECO 222 @ 1.50 MHz, YM2203 + YM3812 + MSM5205, 256x224 (bootleg)"
                .to_string()
        } else {
            "6502 @ 2.00 MHz + 6502/DECO 222 @ 1.50 MHz, BAC06, YM2203 + YM3812 + MSM5205, 256x224"
                .to_string()
        }
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.cpu_speed_percent = config.cpu_speed_percent;
        // Default DSW: 0xBF (1C/1C, flip off, 2P allowed, demo sounds on, time 120, 3 lives)
        self.hw.dsw_base = if config.dip_a != 0 { config.dip_a } else { 0xBF };
    }

    fn reset(&mut self) {
        self.hw.main_ram.fill(0);
        self.hw.spriteram.fill(0);
        self.hw.audio_ram.fill(0);
        self.hw.tilegen.reset();
        self.hw.main_bank0 = 0;
        self.hw.main_bank1 = 0;
        self.hw.sound_bank = 0;
        self.hw.sound_latch = 0;
        self.hw.audio_nmi_pulse = false;
        self.hw.audio_irq_hold = false;
        self.hw.vblank = false;
        self.hw.msm.reset();
        self.hw.msm.set_bit_width(BitWidth::Bit4);
        self.hw.msm.set_s1_s2(true, false);
        self.hw.msm_next = 0;
        self.hw.msm_toggle = 0;
        self.hw.msm_clk_acc = 0;
        self.hw.ym1.reset();
        self.hw.ym2.reset();
        self.hw.ym1_clk_acc = 0;
        self.hw.ym2_clk_acc = 0;
        self.hw.ym1_buf.clear();
        self.hw.ym2_buf.clear();
        self.hw.msm_buf.clear();
        self.hw.mixer.reset();
        self.hw.audio_frac = 0;

        self.main_cpu.reset();
        self.audio_cpu.reset();
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.input = *input;
        self.hw.ym1_buf.clear();
        self.hw.ym2_buf.clear();
        self.hw.msm_buf.clear();

        let main_frame_cyc =
            scale_cycles((MAIN_HZ as f64 / REFRESH_HZ).round() as u64, self.hw.cpu_speed_percent);
        let audio_frame_cyc = (AUDIO_HZ as f64 / REFRESH_HZ).round() as u64;
        let ym1_frame_clk = (YM1_CLK_HZ as f64 / REFRESH_HZ).round() as u64;
        let ym2_frame_clk = (YM2_CLK_HZ as f64 / REFRESH_HZ).round() as u64;
        let msm_frame_clk = (MSM_CLK_HZ as f64 / REFRESH_HZ).round() as u64;

        let mut main_done = 0u64;
        let mut audio_done = 0u64;
        let mut ym1_done = 0u64;
        let mut ym2_done = 0u64;
        let mut msm_done = 0u64;

        for line in 0..TOTAL_SCANLINES {
            self.hw.vblank = !(VIS_Y0 as usize..VBLANK_START_LINE).contains(&line);

            let step_idx = (line + 1) as u64;
            let main_target = (main_frame_cyc * step_idx) / (TOTAL_SCANLINES as u64);
            let audio_target = (audio_frame_cyc * step_idx) / (TOTAL_SCANLINES as u64);
            let ym1_target = (ym1_frame_clk * step_idx) / (TOTAL_SCANLINES as u64);
            let ym2_target = (ym2_frame_clk * step_idx) / (TOTAL_SCANLINES as u64);
            let msm_target = (msm_frame_clk * step_idx) / (TOTAL_SCANLINES as u64);

            while main_done < main_target {
                let before = self.main_cpu.cycles();
                let mut bus = MainBus(&mut self.hw);
                self.main_cpu.step(&mut bus);
                let delta = self.main_cpu.cycles().wrapping_sub(before).max(1);
                main_done += delta;
                if self.hw.audio_nmi_pulse {
                    self.hw.audio_nmi_pulse = false;
                    self.audio_cpu.trigger_nmi();
                }
            }

            self.hw.step_sound_chips(
                ym1_target - ym1_done,
                ym2_target - ym2_done,
                msm_target - msm_done,
                render_audio,
            );
            ym1_done = ym1_target;
            ym2_done = ym2_target;
            msm_done = msm_target;

            while audio_done < audio_target {
                let mut bus = AudioBus(&mut self.hw);
                audio_done += u64::from(self.audio_cpu.step(&mut bus));
            }
        }

        if render_video {
            self.hw.render_frame();
        }

        let out_frames =
            frame_audio_samples(self.hw.mixer.sample_rate(), REFRESH_HZ, &mut self.hw.audio_frac);
        self.hw.mixer.begin_frame(out_frames);
        if render_audio {
            self.hw.mixer.mix_resampled_mono(&self.hw.ym1_buf, DOUBLE);
            self.hw.mixer.mix_resampled_mono(&self.hw.ym2_buf, route(1.0, OPL));
            self.hw.mixer.mix_resampled_mono(&self.hw.msm_buf, route(0.70, MSM5205));
        }
        self.hw.mixer.finish_frame(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.hw.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.hw.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.main_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PKGL", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.hw.main_ram.state(io);
            self.hw.spriteram.state(io);
            self.hw.audio_ram.state(io);
            self.hw.tilegen.state(io);
            self.hw.main_bank0.state(io);
            self.hw.main_bank1.state(io);
            self.hw.sound_bank.state(io);
            self.hw.sound_latch.state(io);
            self.hw.audio_nmi_pulse.state(io);
            self.hw.audio_irq_hold.state(io);
            self.hw.vblank.state(io);
            self.hw.msm.state(io);
            self.hw.msm_next.state(io);
            self.hw.msm_toggle.state(io);
            self.hw.msm_clk_acc.state(io);
            self.hw.ym1.state(io);
            self.hw.ym2.state(io);
            self.hw.ym1_clk_acc.state(io);
            self.hw.ym2_clk_acc.state(io);
            self.hw.mixer.state(io);
            self.hw.audio_frac.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rom_sets_count_and_driver_id() {
        assert_eq!(ROM_SETS.len(), 7);
        for desc in ROM_SETS {
            assert_eq!(desc.driver_id, DRIVER_ID);
        }
    }

    #[test]
    fn original_char_swap_swaps_16_byte_halves() {
        let mut buf: Vec<u8> = (0..64u8).collect();
        swap_original_chars(&mut buf);
        assert_eq!(&buf[0..16], &(16..32u8).collect::<Vec<u8>>()[..]);
        assert_eq!(&buf[16..32], &(0..16u8).collect::<Vec<u8>>()[..]);
        assert_eq!(&buf[32..48], &(48..64u8).collect::<Vec<u8>>()[..]);
        assert_eq!(&buf[48..64], &(32..48u8).collect::<Vec<u8>>()[..]);
    }
}
