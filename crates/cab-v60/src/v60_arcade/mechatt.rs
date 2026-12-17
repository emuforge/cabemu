//! SNK Mechanized Attack (`snk_mechatt`) arcade board driver.
//!
//! Hardware summary (from audited MAME `mame0289`: `src/mame/snk/mechatt.cpp`,
//! `src/mame/snk/snk_bbusters_spr.cpp`, both `BSD-3-Clause`):
//! - Main CPU: Motorola 68000 @ 12 MHz, VBlank on IPL 4.
//! - Sound CPU: Zilog Z80 @ 4 MHz, NMI on main latch write, `/INT` from YM2608.
//! - Audio: Yamaha YM2608 (OPNA) @ 8 MHz with 128 KiB ADPCM-B ROM (`forge-ym2608`, zero `ym2608.zip`).
//! - Video: `256 x 224` @ 60 Hz (`visarea 0..256, 16..240`), 1024-entry `RGBx_444` palette,
//!   8x8 text overlay, two `256 x 32` column-major 16x16 playfields, and VBlank double-buffered
//!   SNK scaling sprite chip with external 64 KiB scale-table ROM.
//! - Controls: Modern gamepad + pointer light-gun adaptation (Mouse/Pointer + Left/Right Stick
//!   + D-pad cursor, `R2`/`BTN1`/`pointer.left` = Fire, `L2`/`BTN2`/`pointer.right` = Grenade).

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};
use forge_ym2608::Ym2608;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{
    ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame, frame, m68k, z80,
};

/// Board driver identifier for SNK Mechanized Attack hardware.
pub const DRIVER_ID: &str = "snk_mechatt";

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VIS_Y0: i32 = 16;

const M68K_CLOCK_HZ: u64 = 12_000_000;
const REFRESH_HZ: u64 = 60;
const M68K_CYCLES_PER_FRAME: u64 = M68K_CLOCK_HZ / REFRESH_HZ; // 200_000
const M68K_CYCLES_PER_SLICE: u64 = 2_000;
const M68K_CYCLES_PER_YM_SAMPLE: u64 = 216; // 12 MHz / (8 MHz / 144) = 216 exact
const SAMPLES_PER_FRAME: usize = (DEFAULT_SAMPLE_RATE / REFRESH_HZ as u32) as usize; // 735

const STATE_TAG: [u8; 4] = *b"MATT";
const STATE_VERSION: u32 = 1;

// ---------------------------------------------------------------------------
// ROM manifests (audited MAME mame0289 src/mame/snk/mechatt.cpp)
// ---------------------------------------------------------------------------

const MECHATT_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: 60.0,
    orientation: Orientation::Horizontal,
};

const MA_AUDIO: &[RomEntry] = &[RomEntry {
    name: "ma_3.e13",
    size: 0x10000,
    crc32: 0xc06cc8e1,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];
const MA_TX: &[RomEntry] = &[RomEntry {
    name: "ma_1.l2",
    size: 0x10000,
    crc32: 0x24766917,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];
const MA_SPR_MASK: &[RomEntry] = &[
    RomEntry {
        name: "mao89p13.bin",
        size: 0x80000,
        crc32: 0x8bcb16cf,
        offset: 0x000000,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "ma189p15.bin",
        size: 0x80000,
        crc32: 0xb84d9658,
        offset: 0x080000,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "ma289p17.bin",
        size: 0x80000,
        crc32: 0x6cbe08ac,
        offset: 0x100000,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "ma389m15.bin",
        size: 0x80000,
        crc32: 0x34d4585e,
        offset: 0x180000,
        flags: RomFlags::SWAP_16,
    },
];
const MA_SPR_EPROM: &[RomEntry] = &[
    RomEntry {
        name: "s_9.a1",
        size: 0x20000,
        crc32: 0x6e8e194c,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "s_1.b1",
        size: 0x20000,
        crc32: 0xfd9161ed,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "s_10.a2",
        size: 0x20000,
        crc32: 0xfad6a1ab,
        offset: 0x040001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "s_2.b2",
        size: 0x20000,
        crc32: 0x549056f0,
        offset: 0x040000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "s_11.a3",
        size: 0x20000,
        crc32: 0x3887a382,
        offset: 0x080001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "s_3.b3",
        size: 0x20000,
        crc32: 0xcb99f565,
        offset: 0x080000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "s_12.a4",
        size: 0x20000,
        crc32: 0x63417b49,
        offset: 0x0c0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "s_4.b4",
        size: 0x20000,
        crc32: 0xd739d48a,
        offset: 0x0c0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "s_13.a5",
        size: 0x20000,
        crc32: 0xeccd47b6,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "s_5.b5",
        size: 0x20000,
        crc32: 0xe15244da,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "s_14.a6",
        size: 0x20000,
        crc32: 0xbbbf0461,
        offset: 0x140001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "s_6.b6",
        size: 0x20000,
        crc32: 0x4ee89f75,
        offset: 0x140000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "s_15.a7",
        size: 0x20000,
        crc32: 0xcde29bad,
        offset: 0x180001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "s_7.b7",
        size: 0x20000,
        crc32: 0x065ed221,
        offset: 0x180000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "s_16.a8",
        size: 0x20000,
        crc32: 0x70f28040,
        offset: 0x1c0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "s_8.b8",
        size: 0x20000,
        crc32: 0xa6f8574f,
        offset: 0x1c0000,
        flags: RomFlags::SKIP_1,
    },
];
const MA_BG1_MASK: &[RomEntry] = &[RomEntry {
    name: "mab189a2.bin",
    size: 0x80000,
    crc32: 0xe1c8b4d0,
    offset: 0x000000,
    flags: RomFlags::NONE,
}];
const MA_BG1_EPROM: &[RomEntry] = &[
    RomEntry {
        name: "s_21.b3",
        size: 0x20000,
        crc32: 0x701a0072,
        offset: 0x000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s_22.b4",
        size: 0x20000,
        crc32: 0x34e6225c,
        offset: 0x020000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s_23.b5",
        size: 0x20000,
        crc32: 0x9a7399d3,
        offset: 0x040000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s_24.b6",
        size: 0x20000,
        crc32: 0xf097459d,
        offset: 0x060000,
        flags: RomFlags::NONE,
    },
];
const MA_BG2_MASK: &[RomEntry] = &[RomEntry {
    name: "mab289c2.bin",
    size: 0x80000,
    crc32: 0x14f97ceb,
    offset: 0x000000,
    flags: RomFlags::NONE,
}];
const MA_BG2_EPROM: &[RomEntry] = &[
    RomEntry {
        name: "s_17.a3",
        size: 0x20000,
        crc32: 0xcc47c4a3,
        offset: 0x000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s_18.a4",
        size: 0x20000,
        crc32: 0xa04377e8,
        offset: 0x020000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s_19.a5",
        size: 0x20000,
        crc32: 0xb07f5289,
        offset: 0x040000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s_20.a6",
        size: 0x20000,
        crc32: 0xa9bb4fa9,
        offset: 0x060000,
        flags: RomFlags::NONE,
    },
];
const MA_YMSND: &[RomEntry] = &[RomEntry {
    name: "ma_2.d10",
    size: 0x20000,
    crc32: 0xea4cc30d,
    offset: 0x000000,
    flags: RomFlags::NONE,
}];
const MA_SCALE: &[RomEntry] = &[
    RomEntry {
        name: "ma_8.f10",
        size: 0x10000,
        crc32: 0x61f3de03,
        offset: 0x000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ma_9.f12",
        size: 0x10000,
        crc32: 0x61f3de03,
        offset: 0x000000,
        flags: RomFlags::OPTIONAL,
    },
];

static REGIONS_MECHATT: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0,
        entries: &[
            RomEntry {
                name: "ma5-e.n12",
                size: 0x20000,
                crc32: 0x9bbb852a,
                offset: 0x000000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ma4.l12",
                size: 0x20000,
                crc32: 0x0d414918,
                offset: 0x000001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ma7.n13",
                size: 0x20000,
                crc32: 0x61d85e1b,
                offset: 0x040000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ma6-f.l13",
                size: 0x20000,
                crc32: 0x4055fe8d,
                offset: 0x040001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: MA_AUDIO },
    RomRegionDesc { name: "tx_tiles", total_size: 0x20000, fill_byte: 0, entries: MA_TX },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0, entries: MA_SPR_MASK },
    RomRegionDesc { name: "bg1_tiles", total_size: 0x80000, fill_byte: 0, entries: MA_BG1_MASK },
    RomRegionDesc { name: "bg2_tiles", total_size: 0x80000, fill_byte: 0, entries: MA_BG2_MASK },
    RomRegionDesc { name: "ymsnd", total_size: 0x20000, fill_byte: 0, entries: MA_YMSND },
    RomRegionDesc {
        name: "sprites:scale_table",
        total_size: 0x20000,
        fill_byte: 0,
        entries: MA_SCALE,
    },
];

static REGIONS_MECHATTJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0,
        entries: &[
            RomEntry {
                name: "ma5j.n12",
                size: 0x20000,
                crc32: 0xe6bb5952,
                offset: 0x000000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ma4j.l12",
                size: 0x20000,
                crc32: 0xc78baa62,
                offset: 0x000001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ma7j.n13",
                size: 0x20000,
                crc32: 0x12a68fc2,
                offset: 0x040000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ma6j.l13",
                size: 0x20000,
                crc32: 0x332b2f54,
                offset: 0x040001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: MA_AUDIO },
    RomRegionDesc { name: "tx_tiles", total_size: 0x20000, fill_byte: 0, entries: MA_TX },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0, entries: MA_SPR_EPROM },
    RomRegionDesc { name: "bg1_tiles", total_size: 0x80000, fill_byte: 0, entries: MA_BG1_EPROM },
    RomRegionDesc { name: "bg2_tiles", total_size: 0x80000, fill_byte: 0, entries: MA_BG2_EPROM },
    RomRegionDesc { name: "ymsnd", total_size: 0x20000, fill_byte: 0, entries: MA_YMSND },
    RomRegionDesc {
        name: "sprites:scale_table",
        total_size: 0x20000,
        fill_byte: 0,
        entries: MA_SCALE,
    },
];

static REGIONS_MECHATTU: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0,
        entries: &[
            RomEntry {
                name: "ma5u.n12",
                size: 0x20000,
                crc32: 0x485ea606,
                offset: 0x000000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ma4u.l12",
                size: 0x20000,
                crc32: 0x09fa31ec,
                offset: 0x000001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ma7u.n13",
                size: 0x20000,
                crc32: 0xf45b2c70,
                offset: 0x040000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ma6u.l13",
                size: 0x20000,
                crc32: 0xd5d68ce6,
                offset: 0x040001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: MA_AUDIO },
    RomRegionDesc { name: "tx_tiles", total_size: 0x20000, fill_byte: 0, entries: MA_TX },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0, entries: MA_SPR_MASK },
    RomRegionDesc { name: "bg1_tiles", total_size: 0x80000, fill_byte: 0, entries: MA_BG1_MASK },
    RomRegionDesc { name: "bg2_tiles", total_size: 0x80000, fill_byte: 0, entries: MA_BG2_MASK },
    RomRegionDesc { name: "ymsnd", total_size: 0x20000, fill_byte: 0, entries: MA_YMSND },
    RomRegionDesc {
        name: "sprites:scale_table",
        total_size: 0x20000,
        fill_byte: 0,
        entries: MA_SCALE,
    },
];

static REGIONS_MECHATTU1: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0,
        entries: &[
            RomEntry {
                name: "ma_ver1_5u.n12",
                size: 0x20000,
                crc32: 0xdcd2e971,
                offset: 0x000000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ma_ver1_4u.l12",
                size: 0x20000,
                crc32: 0x69c8a85b,
                offset: 0x000001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ma7u.n13",
                size: 0x20000,
                crc32: 0xf45b2c70,
                offset: 0x040000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ma6u.l13",
                size: 0x20000,
                crc32: 0xd5d68ce6,
                offset: 0x040001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: MA_AUDIO },
    RomRegionDesc { name: "tx_tiles", total_size: 0x20000, fill_byte: 0, entries: MA_TX },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0, entries: MA_SPR_EPROM },
    RomRegionDesc { name: "bg1_tiles", total_size: 0x80000, fill_byte: 0, entries: MA_BG1_EPROM },
    RomRegionDesc { name: "bg2_tiles", total_size: 0x80000, fill_byte: 0, entries: MA_BG2_EPROM },
    RomRegionDesc { name: "ymsnd", total_size: 0x20000, fill_byte: 0, entries: MA_YMSND },
    RomRegionDesc {
        name: "sprites:scale_table",
        total_size: 0x20000,
        fill_byte: 0,
        entries: MA_SCALE,
    },
];

/// Static ROM set descriptors for SNK Mechanized Attack (`snk_mechatt`).
pub static ROM_SETS: &[&RomSetDesc] = &[
    &RomSetDesc {
        shortname: "mechatt",
        parent: None,
        bios: None,
        description: "Mechanized Attack (World)",
        year: "1989",
        manufacturer: "SNK",
        driver_id: DRIVER_ID,
        screen: MECHATT_SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: true,
        uses_analog: true,
        regions: REGIONS_MECHATT,
    },
    &RomSetDesc {
        shortname: "mechattj",
        parent: Some("mechatt"),
        bios: None,
        description: "Mechanized Attack (Japan)",
        year: "1989",
        manufacturer: "SNK",
        driver_id: DRIVER_ID,
        screen: MECHATT_SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: true,
        uses_analog: true,
        regions: REGIONS_MECHATTJ,
    },
    &RomSetDesc {
        shortname: "mechattu",
        parent: Some("mechatt"),
        bios: None,
        description: "Mechanized Attack (US)",
        year: "1989",
        manufacturer: "SNK",
        driver_id: DRIVER_ID,
        screen: MECHATT_SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: true,
        uses_analog: true,
        regions: REGIONS_MECHATTU,
    },
    &RomSetDesc {
        shortname: "mechattu1",
        parent: Some("mechatt"),
        bios: None,
        description: "Mechanized Attack (US, Version 1, Single Player)",
        year: "1989",
        manufacturer: "SNK",
        driver_id: DRIVER_ID,
        screen: MECHATT_SCREEN,
        players: 1,
        buttons: 2,
        uses_pointer: true,
        uses_analog: true,
        regions: REGIONS_MECHATTU1,
    },
];

// ---------------------------------------------------------------------------
// Graphics decoding (matching snk/mechatt.cpp and snk/snk_bbusters_spr.cpp)
// ---------------------------------------------------------------------------

fn decode_tx_tiles(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 32;
    let mut out = vec![0u8; tiles * 64];
    for (i, &b) in rom[..tiles * 32].iter().enumerate() {
        out[i * 2] = (b >> 4) & 0x0F;
        out[i * 2 + 1] = b & 0x0F;
    }
    out
}

fn decode_bg_tiles(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 128;
    let mut out = vec![0u8; tiles * 256];
    for t in 0..tiles {
        let sbase = t * 128;
        let dbase = t * 256;
        for y in 0..16 {
            let lsrc = sbase + y * 4;
            let rsrc = sbase + 64 + y * 4;
            let rdst = dbase + y * 16;
            for bx in 0..4 {
                let bl = rom[lsrc + bx];
                out[rdst + bx * 2] = (bl >> 4) & 0x0F;
                out[rdst + bx * 2 + 1] = bl & 0x0F;
                let br = rom[rsrc + bx];
                out[rdst + 8 + bx * 2] = (br >> 4) & 0x0F;
                out[rdst + 8 + bx * 2 + 1] = br & 0x0F;
            }
        }
    }
    out
}

fn decode_sprite_tiles(rom: &[u8]) -> Vec<u8> {
    const PLANE_OFFSETS: [usize; 4] = [0, 4, 8, 12];
    const X_OFFSETS: [usize; 16] =
        [0, 1, 2, 3, 16, 17, 18, 19, 256, 257, 258, 259, 272, 273, 274, 275];
    const Y_OFFSETS: [usize; 16] =
        [0, 32, 64, 96, 128, 160, 192, 224, 512, 544, 576, 608, 640, 672, 704, 736];
    let tiles = rom.len() / 128;
    let mut out = vec![0u8; tiles * 256];
    for t in 0..tiles {
        let bit_base = t * 1024;
        let dbase = t * 256;
        for (y, &yo) in Y_OFFSETS.iter().enumerate() {
            let rdst = dbase + y * 16;
            for (x, &xo) in X_OFFSETS.iter().enumerate() {
                let px_base = bit_base + yo + xo;
                let mut pen = 0u8;
                for &po in &PLANE_OFFSETS {
                    let pos = px_base + po;
                    let bit = (rom[pos >> 3] >> (7 - (pos & 7))) & 1;
                    pen = (pen << 1) | bit;
                }
                out[rdst + x] = pen;
            }
        }
    }
    out
}

#[inline]
fn rgbx444_to_rgba(raw: u16) -> [u8; 4] {
    let r = ((raw >> 12) & 0x0F) as u8;
    let g = ((raw >> 8) & 0x0F) as u8;
    let b = ((raw >> 4) & 0x0F) as u8;
    [(r << 4) | r, (g << 4) | g, (b << 4) | b, 0xFF]
}

// ---------------------------------------------------------------------------
// Hardware state
// ---------------------------------------------------------------------------

struct MechattState {
    rom_set: &'static RomSetDesc,
    is_us: bool,
    is_single_player: bool,
    config: DriverConfig,

    // ROMs
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    adpcm_ram: Vec<u8>,
    tx_tiles: Vec<u8>,
    bg1_tiles: Vec<u8>,
    bg2_tiles: Vec<u8>,
    spr_tiles: Vec<u8>,
    scale_table: Vec<u8>,

    // Main RAM & Video RAM
    work_ram: Vec<u8>,       // 0x070000..=0x07FFFF (64 KiB)
    tx_vram: Vec<u16>,       // 0x090000..=0x090FFF (2048 words)
    spriteram: Vec<u16>,     // 0x0A0000..=0x0A0FFF (2048 words)
    spriteram_buf: Vec<u16>, // VBlank double-buffered copy
    pf_vram: [Vec<u16>; 2],  // 0x0B0000..=0x0B3FFF, 0x0C0000..=0x0C3FFF (8192 words each)
    pf_scroll: [[u16; 2]; 2],
    pal_ram: Vec<u16>, // 0x0D0000..=0x0D07FF (1024 words)
    pal_rgba: Vec<[u8; 4]>,
    sprite_buf: Vec<u16>, // Persistent 512 x 256 sprite scratch buffer

    // Controls & IO
    gun_x: [f32; 2],
    gun_y: [f32; 2],
    gun_recoil: u8,
    coin_counters: u8,
    irq4_pending: bool,

    // Sound subsystem
    z80_ram: Vec<u8>, // 0xF000..=0xF7FF (2 KiB)
    latch_main_to_snd: u8,
    latch_snd_to_main: u8,
    z80_nmi_pending: bool,
    ym2608: Ym2608,
    ym_cycle_rem: u64,
    ym_stereo_buf: Vec<i16>,
    render_audio: bool,

    input: FrameInput,
    frame_count: u64,
}

impl MechattState {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Self {
        let short = rom_set.desc.shortname;
        let is_us = short == "mechattu" || short == "mechattu1";
        let is_single_player = short == "mechattu1";
        let main_rom = rom_set.region("maincpu").unwrap_or(&[]).to_vec();
        let audio_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
        let ym_src = rom_set.region("ymsnd").unwrap_or(&[]);
        let adpcm_ram = if ym_src.is_empty() { vec![0; 0x20000] } else { ym_src.to_vec() };
        let tx_tiles = decode_tx_tiles(rom_set.region("tx_tiles").unwrap_or(&[]));
        let bg1_tiles = decode_bg_tiles(rom_set.region("bg1_tiles").unwrap_or(&[]));
        let bg2_tiles = decode_bg_tiles(rom_set.region("bg2_tiles").unwrap_or(&[]));
        let spr_tiles = decode_sprite_tiles(rom_set.region("sprites").unwrap_or(&[]));
        let scale_src = rom_set.region("sprites:scale_table").unwrap_or(&[]);
        let scale_table =
            if scale_src.len() >= 0x10000 { scale_src.to_vec() } else { vec![0; 0x20000] };

        let mut st = Self {
            rom_set: rom_set.desc,
            is_us,
            is_single_player,
            config: *config,
            main_rom,
            audio_rom,
            adpcm_ram,
            tx_tiles,
            bg1_tiles,
            bg2_tiles,
            spr_tiles,
            scale_table,
            work_ram: vec![0; 0x10000],
            tx_vram: vec![0; 0x800],
            spriteram: vec![0; 0x800],
            spriteram_buf: vec![0; 0x800],
            pf_vram: [vec![0; 0x2000], vec![0; 0x2000]],
            pf_scroll: [[0; 2]; 2],
            pal_ram: vec![0; 0x400],
            pal_rgba: vec![[0, 0, 0, 0xFF]; 1024],
            sprite_buf: vec![0xFFFF; 512 * 256],
            gun_x: [128.0; 2],
            gun_y: [120.0; 2],
            gun_recoil: 0,
            coin_counters: 0,
            irq4_pending: false,
            z80_ram: vec![0; 0x800],
            latch_main_to_snd: 0,
            latch_snd_to_main: 0,
            z80_nmi_pending: false,
            ym2608: Ym2608::new(),
            ym_cycle_rem: 0,
            ym_stereo_buf: Vec::with_capacity(2048),
            render_audio: true,
            input: FrameInput::default(),
            frame_count: 0,
        };
        st.rebuild_palette();
        st
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.tx_vram.fill(0);
        self.spriteram.fill(0);
        self.spriteram_buf.fill(0);
        self.pf_vram[0].fill(0);
        self.pf_vram[1].fill(0);
        self.pf_scroll = [[0; 2]; 2];
        self.pal_ram.fill(0);
        self.gun_x = [128.0; 2];
        self.gun_y = [120.0; 2];
        self.gun_recoil = 0;
        self.coin_counters = 0;
        self.irq4_pending = false;
        self.z80_ram.fill(0);
        self.latch_main_to_snd = 0;
        self.latch_snd_to_main = 0;
        self.z80_nmi_pending = false;
        self.ym2608.reset();
        self.ym_cycle_rem = 0;
        self.frame_count = 0;
        self.rebuild_palette();
    }

    fn rebuild_palette(&mut self) {
        for (i, &w) in self.pal_ram.iter().enumerate() {
            self.pal_rgba[i] = rgbx444_to_rgba(w);
        }
    }

    fn update_guns(&mut self) {
        let sens = f32::from(self.config.analog_sensitivity_pct.clamp(25, 300)) / 100.0;
        let speed = 3.5 * sens;
        // Player 1: mouse/pointer overrides when on-screen; otherwise stick/D-pad moves cursor.
        if self.input.pointer.on_screen {
            self.gun_x[0] = (self.input.pointer.x.clamp(0.0, 1.0)) * 255.0;
            self.gun_y[0] = (self.input.pointer.y.clamp(0.0, 1.0)) * 239.0;
        }
        for p in 0..2 {
            if p == 0 && self.input.pointer.on_screen {
                continue;
            }
            let pad = self.input.pads[p];
            let ax = self.input.axes[p];
            // Combine Left Stick and Right Stick (+Y = up -> decreases screen Y).
            let mut dx = 0.0f32;
            let mut dy = 0.0f32;
            if ax[0].abs() > 4096 {
                dx += f32::from(ax[0]) / 32767.0;
            } else if ax[2].abs() > 4096 {
                dx += f32::from(ax[2]) / 32767.0;
            }
            if ax[1].abs() > 4096 {
                dy -= f32::from(ax[1]) / 32767.0;
            } else if ax[3].abs() > 4096 {
                dy -= f32::from(ax[3]) / 32767.0;
            }
            if pad.has(ArcadePad::LEFT) {
                dx = -1.0;
            } else if pad.has(ArcadePad::RIGHT) {
                dx = 1.0;
            }
            if pad.has(ArcadePad::UP) {
                dy = -1.0;
            } else if pad.has(ArcadePad::DOWN) {
                dy = 1.0;
            }
            self.gun_x[p] = (self.gun_x[p] + dx * speed).clamp(0.0, 255.0);
            self.gun_y[p] = (self.gun_y[p] + dy * speed).clamp(0.0, 239.0);
        }
    }

    fn read_gun(&self, player: usize) -> u16 {
        if player == 1 && self.is_single_player {
            return 0xFFFF;
        }
        let x = ((self.gun_x[player].round() as i32) + 0x18).clamp(0, 0xFF) as u16;
        let y = (self.gun_y[player].round() as i32).clamp(0, 0xEF) as u16;
        x | (y << 8)
    }

    fn read_in0(&self) -> u16 {
        let p0 = self.input.pads[0];
        let p1 = self.input.pads[1];
        let mut v = 0xFFFFu16;
        if p0.has(ArcadePad::COIN) {
            v &= !0x0001;
        }
        if !self.is_single_player && p1.has(ArcadePad::COIN) {
            v &= !0x0002;
        }
        if p0.has(ArcadePad::SERVICE) {
            v &= !0x0004;
        }
        if p0.has(ArcadePad::START) {
            v &= !0x0100;
        }
        if p0.has(ArcadePad::BTN1) || self.input.triggers[0][1] > 32 || self.input.pointer.left {
            v &= !0x0200;
        }
        if p0.has(ArcadePad::BTN2) || self.input.triggers[0][0] > 32 || self.input.pointer.right {
            v &= !0x0400;
        }
        if !self.is_single_player {
            if p1.has(ArcadePad::START) {
                v &= !0x1000;
            }
            if p1.has(ArcadePad::BTN1) || self.input.triggers[1][1] > 32 {
                v &= !0x2000;
            }
            if p1.has(ArcadePad::BTN2) || self.input.triggers[1][0] > 32 {
                v &= !0x4000;
            }
        }
        v
    }

    fn read_dsw(&self) -> u16 {
        let mut dsw: u16 = 0xFFFF;
        if self.config.free_play && self.is_us {
            dsw &= !0x0030;
        }
        let diff = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x0200,
            Difficulty::Hard => 0x0100,
            Difficulty::Hardest => 0x0000,
            Difficulty::Default | Difficulty::Normal => 0x0300,
        };
        dsw = (dsw & !0x0300) | diff;
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            dsw &= !0x8000;
        }
        dsw ^ (u16::from(self.input.dip_a) | (u16::from(self.input.dip_b) << 8))
    }

    fn advance_audio_m68k_cycles(&mut self, m68k_cycles: u64) {
        self.ym_cycle_rem += m68k_cycles;
        while self.ym_cycle_rem >= M68K_CYCLES_PER_YM_SAMPLE {
            self.ym_cycle_rem -= M68K_CYCLES_PER_YM_SAMPLE;
            let (l, r) = self.ym2608.step_sample(&mut self.adpcm_ram);
            if self.render_audio {
                self.ym_stereo_buf.push(l);
                self.ym_stereo_buf.push(r);
            }
        }
    }

    fn draw_sprites_to_buf(&mut self) {
        self.sprite_buf.fill(0xFFFF);
        let num_tiles = self.spr_tiles.len() / 256;
        if num_tiles == 0 || self.scale_table.len() < 0x10000 {
            return;
        }
        let tile_mask = if num_tiles.is_power_of_two() { Some(num_tiles - 1) } else { None };

        for offs in (0..self.spriteram_buf.len()).step_by(4) {
            let colour_word = self.spriteram_buf[offs];
            let sprite_word = self.spriteram_buf[offs + 1];
            if (colour_word == 0x00F7 || colour_word == 0xFFFF || colour_word == 0x43F9)
                && (sprite_word == 0x3FFF || sprite_word == 0xFFFF || sprite_word == 0x0001)
            {
                continue;
            }
            let mut y = i32::from(self.spriteram_buf[offs + 3] as i16);
            let x_raw = i32::from(self.spriteram_buf[offs + 2]);
            let x = if (x_raw & 0x200) != 0 { -(0x100 - (x_raw & 0xFF)) } else { x_raw };
            if !(-256..=320).contains(&y) {
                y &= 0x1FF;
            }

            let block = ((colour_word >> 8) & 3) as usize;
            let fy = (colour_word & 0x0400) != 0;
            let fx = (colour_word & 0x0800) != 0;
            let color = (colour_word >> 12) & 0x0F;
            let sprite = usize::from(sprite_word & 0x3FFF);
            let pen_base = color * 16;

            let (size, base_ptr, mut line_count) = match block {
                0 => {
                    let s = usize::from(colour_word & 0x07);
                    (16usize, 0x387F + 0x80 * s, 16 - s)
                }
                1 => {
                    let s = usize::from(colour_word & 0x0F);
                    (32usize, 0x707F + 0x80 * s, 32 - s)
                }
                2 => {
                    let s = usize::from(colour_word & 0x1F);
                    (64usize, 0xA07F + 0x80 * s, 64 - s)
                }
                _ => {
                    let s = usize::from(colour_word & 0x3F);
                    (128usize, 0xC07F + 0x80 * s, 128 - s)
                }
            };
            if line_count == 0 {
                continue;
            }
            let xinc = ((line_count as u32) << 16) / (size as u32);
            let ex = line_count as i32;
            let mut dy = y;
            let mut tbl_ptr = base_ptr;

            while line_count > 0 {
                if (16..240).contains(&dy) {
                    let mut srcline = usize::from(self.scale_table[tbl_ptr & 0xFFFF]);
                    if !fy {
                        srcline = size.saturating_sub(srcline + 1);
                    }
                    let dst_row =
                        &mut self.sprite_buf[(dy as usize) * 512..((dy as usize) + 1) * 512];
                    let mut x_index: i32 = if fx { (ex - 1) << 16 } else { 0 };

                    for sx in 0..size {
                        let mut code_add = 0usize;
                        if block >= 1 {
                            if (srcline & 0x10) != 0 {
                                code_add += 2;
                            }
                            if (sx & 0x10) != 0 {
                                code_add += 1;
                            }
                        }
                        if block >= 2 {
                            if (srcline & 0x20) != 0 {
                                code_add += 8;
                            }
                            if (sx & 0x20) != 0 {
                                code_add += 4;
                            }
                        }
                        if block >= 3 {
                            if (srcline & 0x40) != 0 {
                                code_add += 32;
                            }
                            if (sx & 0x40) != 0 {
                                code_add += 16;
                            }
                        }
                        let raw_t = sprite + code_add;
                        let tid = match tile_mask {
                            Some(m) => raw_t & m,
                            None => raw_t % num_tiles,
                        };
                        let pixel = self.spr_tiles[tid * 256 + (srcline & 15) * 16 + (sx & 15)];
                        if pixel != 15 {
                            let dx = (x + (x_index >> 16)) & 0x1FF;
                            dst_row[dx as usize] = pen_base + u16::from(pixel);
                        }
                        if fx {
                            x_index = x_index.wrapping_sub(xinc as i32);
                        } else {
                            x_index = x_index.wrapping_add(xinc as i32);
                        }
                    }
                }
                dy += 1;
                tbl_ptr = tbl_ptr.wrapping_sub(1);
                line_count -= 1;
            }
        }
    }

    fn render_pf(&self, fb: &mut Framebuffer, layer: usize, opaque: bool) {
        let tiles = if layer == 0 { &self.bg1_tiles } else { &self.bg2_tiles };
        let num_tiles = tiles.len() / 256;
        if num_tiles == 0 {
            return;
        }
        let tile_mask = if num_tiles.is_power_of_two() { Some(num_tiles - 1) } else { None };
        let pal_offset = if layer == 0 { 512usize } else { 768usize };
        let scrollx = i32::from(self.pf_scroll[layer][0]);
        let scrolly = i32::from(self.pf_scroll[layer][1]);
        let vram = &self.pf_vram[layer];
        let w = SCREEN_W as usize;
        let h = SCREEN_H as usize;
        let pixels = fb.rgba_mut().as_chunks_mut::<4>().0;

        for sy in 0..h {
            let map_y = ((sy as i32 + VIS_Y0 + scrolly) & 511) as usize;
            let ty = map_y >> 4;
            let fy = map_y & 15;
            let dst_row = &mut pixels[sy * w..(sy + 1) * w];

            let mut sx = 0usize;
            while sx < w {
                let map_x = ((sx as i32 + scrollx) & 4095) as usize;
                let tx = map_x >> 4;
                let fx = map_x & 15;
                let run = (16 - fx).min(w - sx);

                // Column-major: 256 columns x 32 rows -> index = tx * 32 + ty.
                let word = vram[(tx << 5) | ty];
                let raw_code = usize::from(word & 0x0FFF);
                let code = match tile_mask {
                    Some(m) => raw_code & m,
                    None => raw_code % num_tiles,
                };
                let color_base = pal_offset + usize::from(word >> 12) * 16;
                let pal = &self.pal_rgba[color_base..color_base + 16];
                let tile_row = &tiles[code * 256 + fy * 16..code * 256 + fy * 16 + 16];

                if opaque {
                    for k in 0..run {
                        dst_row[sx + k] = pal[usize::from(tile_row[fx + k])];
                    }
                } else {
                    for k in 0..run {
                        let pen = usize::from(tile_row[fx + k]);
                        if pen != 15 {
                            dst_row[sx + k] = pal[pen];
                        }
                    }
                }
                sx += run;
            }
        }
    }

    fn mix_sprites(&self, fb: &mut Framebuffer, match_high_pri: bool) {
        let w = SCREEN_W as usize;
        let h = SCREEN_H as usize;
        let pixels = fb.rgba_mut().as_chunks_mut::<4>().0;
        for sy in 0..h {
            let src_row = &self.sprite_buf[(sy + VIS_Y0 as usize) * 512..];
            let dst_row = &mut pixels[sy * w..(sy + 1) * w];
            for sx in 0..w {
                let s = src_row[sx];
                if (s & 0x0F) != 0x0F {
                    let is_c0 = (s & 0xC0) == 0xC0;
                    if is_c0 == match_high_pri {
                        let pal_idx = (usize::from(s) + 256) & 0x3FF;
                        dst_row[sx] = self.pal_rgba[pal_idx];
                    }
                }
            }
        }
    }

    fn render_tx(&self, fb: &mut Framebuffer) {
        let num_tiles = self.tx_tiles.len() / 64;
        if num_tiles == 0 {
            return;
        }
        let tile_mask = if num_tiles.is_power_of_two() { Some(num_tiles - 1) } else { None };
        let w = SCREEN_W as usize;
        let h = SCREEN_H as usize;
        let pixels = fb.rgba_mut().as_chunks_mut::<4>().0;

        for sy in 0..h {
            let vy = sy + VIS_Y0 as usize;
            let ty = (vy >> 3) & 31;
            let fy = vy & 7;
            let row_base = ty * 32;
            let dst_row = &mut pixels[sy * w..(sy + 1) * w];
            for tx in 0..32 {
                let word = self.tx_vram[row_base + tx];
                let raw_code = usize::from(word & 0x0FFF);
                let code = match tile_mask {
                    Some(m) => raw_code & m,
                    None => raw_code % num_tiles,
                };
                let color_base = usize::from(word >> 12) * 16;
                let pal = &self.pal_rgba[color_base..color_base + 16];
                let tile_row = &self.tx_tiles[code * 64 + fy * 8..code * 64 + fy * 8 + 8];
                let sx = tx * 8;
                for k in 0..8 {
                    let pen = usize::from(tile_row[k]);
                    if pen != 15 {
                        dst_row[sx + k] = pal[pen];
                    }
                }
            }
        }
    }

    fn render_frame(&mut self, fb: &mut Framebuffer) {
        self.draw_sprites_to_buf();
        self.render_pf(fb, 1, true);
        self.mix_sprites(fb, true);
        self.render_pf(fb, 0, false);
        self.mix_sprites(fb, false);
        self.render_tx(fb);
    }
}

struct MainM68kBus<'a>(&'a mut MechattState);

impl M68kBus for MainM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        if a < 0x070000 {
            return self.0.main_rom.get(a as usize).copied().unwrap_or(0xFF);
        }
        if (0x070000..=0x07FFFF).contains(&a) {
            return self.0.work_ram[(a - 0x070000) as usize];
        }
        match a {
            0x090000..=0x090FFF => {
                let w = self.0.tx_vram[((a - 0x090000) >> 1) as usize];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0A0000..=0x0A0FFF => {
                let w = self.0.spriteram[((a - 0x0A0000) >> 1) as usize];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0B0000..=0x0B3FFF => {
                let w = self.0.pf_vram[0][((a - 0x0B0000) >> 1) as usize];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0C0000..=0x0C3FFF => {
                let w = self.0.pf_vram[1][((a - 0x0C0000) >> 1) as usize];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0D0000..=0x0D07FF => {
                let w = self.0.pal_ram[((a - 0x0D0000) >> 1) as usize];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0E0000..=0x0E0001 => {
                let w = self.0.read_in0();
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0E0002..=0x0E0003 => {
                let w = self.0.read_dsw();
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0E0004..=0x0E0007 => {
                let w = self.0.read_gun(usize::from((a - 0x0E0004) >= 2));
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0E8001 => self.0.latch_snd_to_main,
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if a < 0x070000 {
            let i = a as usize;
            if i + 1 < self.0.main_rom.len() {
                return u16::from_be_bytes([self.0.main_rom[i], self.0.main_rom[i + 1]]);
            }
            return 0xFFFF;
        }
        if (0x070000..=0x07FFFE).contains(&a) {
            let i = (a - 0x070000) as usize;
            return u16::from_be_bytes([self.0.work_ram[i], self.0.work_ram[i + 1]]);
        }
        match a {
            0x090000..=0x090FFE => self.0.tx_vram[((a - 0x090000) >> 1) as usize],
            0x0A0000..=0x0A0FFE => self.0.spriteram[((a - 0x0A0000) >> 1) as usize],
            0x0B0000..=0x0B3FFE => self.0.pf_vram[0][((a - 0x0B0000) >> 1) as usize],
            0x0C0000..=0x0C3FFE => self.0.pf_vram[1][((a - 0x0C0000) >> 1) as usize],
            0x0D0000..=0x0D07FE => self.0.pal_ram[((a - 0x0D0000) >> 1) as usize],
            0x0E0000 => self.0.read_in0(),
            0x0E0002 => self.0.read_dsw(),
            0x0E0004 => self.0.read_gun(0),
            0x0E0006 => self.0.read_gun(1),
            _ => {
                let hi = self.read_byte(a, at);
                let lo = self.read_byte(a + 1, at);
                u16::from_be_bytes([hi, lo])
            }
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x00FF_FFFF;
        if (0x070000..=0x07FFFF).contains(&a) {
            self.0.work_ram[(a - 0x070000) as usize] = val;
            return;
        }
        let write_word_byte = |slot: &mut u16, is_lo: bool, v: u8| {
            if is_lo {
                *slot = (*slot & 0xFF00) | u16::from(v);
            } else {
                *slot = (*slot & 0x00FF) | (u16::from(v) << 8);
            }
        };
        match a {
            0x090000..=0x090FFF => write_word_byte(
                &mut self.0.tx_vram[((a - 0x090000) >> 1) as usize],
                (a & 1) != 0,
                val,
            ),
            0x0A0000..=0x0A0FFF => write_word_byte(
                &mut self.0.spriteram[((a - 0x0A0000) >> 1) as usize],
                (a & 1) != 0,
                val,
            ),
            0x0B0000..=0x0B3FFF => write_word_byte(
                &mut self.0.pf_vram[0][((a - 0x0B0000) >> 1) as usize],
                (a & 1) != 0,
                val,
            ),
            0x0B8000..=0x0B8003 => write_word_byte(
                &mut self.0.pf_scroll[0][((a - 0x0B8000) >> 1) as usize],
                (a & 1) != 0,
                val,
            ),
            0x0C0000..=0x0C3FFF => write_word_byte(
                &mut self.0.pf_vram[1][((a - 0x0C0000) >> 1) as usize],
                (a & 1) != 0,
                val,
            ),
            0x0C8000..=0x0C8003 => write_word_byte(
                &mut self.0.pf_scroll[1][((a - 0x0C8000) >> 1) as usize],
                (a & 1) != 0,
                val,
            ),
            0x0D0000..=0x0D07FF => {
                let idx = ((a - 0x0D0000) >> 1) as usize;
                write_word_byte(&mut self.0.pal_ram[idx], (a & 1) != 0, val);
                self.0.pal_rgba[idx] = rgbx444_to_rgba(self.0.pal_ram[idx]);
            }
            0x0E4000..=0x0E4001 => self.0.coin_counters = val & 3,
            0x0E4002..=0x0E4003 => self.0.gun_recoil = val & 3,
            0x0E8001 => {
                self.0.latch_main_to_snd = val;
                self.0.z80_nmi_pending = true;
            }
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0x00FF_FFFE;
        if (0x070000..=0x07FFFE).contains(&a) {
            let i = (a - 0x070000) as usize;
            let [hi, lo] = val.to_be_bytes();
            self.0.work_ram[i] = hi;
            self.0.work_ram[i + 1] = lo;
            return;
        }
        match a {
            0x090000..=0x090FFE => self.0.tx_vram[((a - 0x090000) >> 1) as usize] = val,
            0x0A0000..=0x0A0FFE => self.0.spriteram[((a - 0x0A0000) >> 1) as usize] = val,
            0x0B0000..=0x0B3FFE => self.0.pf_vram[0][((a - 0x0B0000) >> 1) as usize] = val,
            0x0B8000..=0x0B8002 => self.0.pf_scroll[0][((a - 0x0B8000) >> 1) as usize] = val,
            0x0C0000..=0x0C3FFE => self.0.pf_vram[1][((a - 0x0C0000) >> 1) as usize] = val,
            0x0C8000..=0x0C8002 => self.0.pf_scroll[1][((a - 0x0C8000) >> 1) as usize] = val,
            0x0D0000..=0x0D07FE => {
                let idx = ((a - 0x0D0000) >> 1) as usize;
                self.0.pal_ram[idx] = val;
                self.0.pal_rgba[idx] = rgbx444_to_rgba(val);
            }
            0x0E4000 => self.0.coin_counters = (val & 3) as u8,
            0x0E4002 => self.0.gun_recoil = (val & 3) as u8,
            0x0E8000 => {
                self.0.latch_main_to_snd = val as u8;
                self.0.z80_nmi_pending = true;
            }
            _ => {}
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.irq4_pending { 4 } else { 0 }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 4 {
            self.0.irq4_pending = false;
        }
        None
    }
}

struct SoundZ80Bus<'a>(&'a mut MechattState);

impl Z80Bus for SoundZ80Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0xEFFF => self.0.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0xF000..=0xF7FF => self.0.z80_ram[usize::from(addr - 0xF000)],
            0xF800 => self.0.latch_main_to_snd,
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xF000..=0xF7FF => self.0.z80_ram[usize::from(addr - 0xF000)] = val,
            0xF800 => self.0.latch_snd_to_main = val,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x00..=0x03 => self.0.ym2608.read_with_ram((port & 3) as u8, &self.0.adpcm_ram),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        if (port & 0xFF) <= 0x03 {
            self.0.ym2608.write_with_ram((port & 3) as u8, val, &mut self.0.adpcm_ram);
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.ym2608.irq()
    }
}

/// SNK Mechanized Attack arcade driver.
pub struct MechattDriver {
    main_cpu: M68kCpu,
    sound_cpu: Z80Cpu,
    z80_cycle_rem: u64,
    state: MechattState,
    fb: Framebuffer,
    mixer: AudioMixer,
}

/// Constructs a [`MechattDriver`] for SNK Mechanized Attack ROM sets.
///
/// # Errors
/// Returns an error if the ROM set has no `"maincpu"` region.
pub fn create(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    if rom_set.region("maincpu").is_none() {
        return Err(format!("'{}' missing 'maincpu' region", rom_set.desc.shortname));
    }
    let mut state = MechattState::new(rom_set, config);
    let mut main_cpu = M68kCpu::new();
    {
        let mut bus = MainM68kBus(&mut state);
        m68k::reset(&mut main_cpu, &mut bus);
    }
    Ok(Box::new(MechattDriver {
        main_cpu,
        sound_cpu: z80::power_on(),
        z80_cycle_rem: 0,
        state,
        fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    }))
}

impl ArcadeDriver for MechattDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.state.rom_set
    }

    fn hardware_summary(&self) -> String {
        "M68000 (12 MHz) + Z80 (4 MHz) + YM2608 (OPNA) + SNK Scaling Sprites".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.update_guns();
        self.state.render_audio = render_audio;
        self.state.ym_stereo_buf.clear();

        let (start, end) = frame::bounds(self.main_cpu.cycles(), M68K_CYCLES_PER_FRAME);
        if start >= 0 {
            self.state.spriteram_buf.copy_from_slice(&self.state.spriteram);
            self.state.irq4_pending = true;
            self.main_cpu.invalidate_irq_cache();
        }

        while self.main_cpu.cycles() < end {
            let target = (self.main_cpu.cycles() + M68K_CYCLES_PER_SLICE).min(end);
            let before = self.main_cpu.cycles();
            {
                let mut bus = MainM68kBus(&mut self.state);
                while self.main_cpu.cycles() < target {
                    self.main_cpu.step(&mut bus);
                }
            }
            let ran = self.main_cpu.cycles() - before;

            // Z80 @ 4 MHz = exactly M68k (12 MHz) / 3.
            let z_num = ran + self.z80_cycle_rem;
            let z_budget = z_num / 3;
            self.z80_cycle_rem = z_num % 3;
            if z_budget > 0 {
                let z_target = self.sound_cpu.cycles() + z_budget;
                if self.state.z80_nmi_pending {
                    self.state.z80_nmi_pending = false;
                    self.sound_cpu.nmi();
                }
                let mut sbus = SoundZ80Bus(&mut self.state);
                while self.sound_cpu.cycles() < z_target {
                    self.sound_cpu.step(&mut sbus);
                }
            }

            self.state.advance_audio_m68k_cycles(ran);
        }

        if render_video {
            self.state.render_frame(&mut self.fb);
        }

        self.mixer.begin_frame(SAMPLES_PER_FRAME);
        if render_audio && !self.state.ym_stereo_buf.is_empty() {
            self.mixer.mix_resampled_stereo(&self.state.ym_stereo_buf, 256);
        }
        self.mixer.finish_frame(false);
        self.state.frame_count = self.state.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.state.reset();
        self.main_cpu = M68kCpu::new();
        {
            let mut bus = MainM68kBus(&mut self.state);
            m68k::reset(&mut self.main_cpu, &mut bus);
        }
        self.sound_cpu = z80::power_on();
        self.z80_cycle_rem = 0;
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: SCREEN_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.config = *config;
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(STATE_TAG, STATE_VERSION, |io, _v| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            self.z80_cycle_rem.state(io);
            self.state.work_ram.state(io);
            self.state.tx_vram.state(io);
            self.state.spriteram.state(io);
            self.state.spriteram_buf.state(io);
            self.state.pf_vram[0].state(io);
            self.state.pf_vram[1].state(io);
            self.state.pf_scroll.state(io);
            self.state.pal_ram.state(io);
            self.state.gun_x.state(io);
            self.state.gun_y.state(io);
            self.state.gun_recoil.state(io);
            self.state.coin_counters.state(io);
            self.state.irq4_pending.state(io);
            self.state.z80_ram.state(io);
            self.state.latch_main_to_snd.state(io);
            self.state.latch_snd_to_main.state(io);
            self.state.z80_nmi_pending.state(io);
            self.state.ym2608.state(io);
            self.state.ym_cycle_rem.state(io);
            self.state.frame_count.state(io);
            self.mixer.state(io);
        });
        if io.loading() {
            self.state.rebuild_palette();
        }
    }
}
