//! Data East B-Wings / Zaviga (`SCU-01` / `DE-0169-0`) arcade board driver.
//!
//! Covers all 5 sets from audited MAME `mame0289` (`src/mame/dataeast/bwing.cpp`,
//! `BSD-3-Clause`):
//! - Parents: `bwings` (B-Wings Japan new Ver.), `zaviga` (Zaviga)
//! - Clones: `bwingso` (B-Wings Japan old Ver.), `bwingsa` (B-Wings Alt Ver.?),
//!   `zavigaj` (Zaviga Japan)
//!
//! Hardware architecture:
//! - Main CPU: Motorola MC6809E @ 1.500 MHz (`24 MHz / 16`)
//! - Sub CPU: Motorola MC6809E @ 1.500 MHz (`24 MHz / 16`), sharing 2 KiB RAM and
//!   bidirectional IRQ/NMI strobes (`MSSTB`, `SMSTB`, `SNMI`) with Main CPU.
//! - Audio CPU: Data East DECO16 @ 1.500 MHz (`24 MHz / 16`) with nibble-swapped 8 KiB
//!   program ROM, 1 kHz maskable NMI, and `SNDREQ` IRQ driving 2x GI AY-3-8912 @ 1.500 MHz
//!   plus an 8-bit DAC08.
//! - Video: DECO CRTC (`256x240` visible within `384x272` @ `57.445 Hz`, `ROT90`), 32x32 8x8
//!   2bpp ROM text layer, two 64x64 16x16 3bpp RAM-tile scrolling layers (`bgmap` and `fgmap`,
//!   tile graphics loaded dynamically into banked 24 KiB `gfxram`), 128 16x16/16x32-stretched
//!   3bpp sprites with layer priority masking, and 64-entry inverted 9-bit RGB (`MB7063`)
//!   palette RAM.

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Palette};
use forge_deco16::{
    Bus as Deco16Bus, Config as Deco16Config, Cpu as Deco16Cpu, CustomOpAction, TrapInfo,
};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu};
use forge_state::{StateIo, Stateful};
use forge_ym2149::{AY_CLOCKS_PER_STEP, Ym2149};

use crate::dataeast::shared::DecoScreen;
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, Region, VideoFrame};

/// Board driver identifier for Data East B-Wings / Zaviga hardware.
pub const DRIVER_ID: &str = "deco_bwing";

/// Static driver factory entry for Data East B-Wings / Zaviga hardware.
pub const FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Data East B-Wings / Zaviga",
    create: create_driver,
};

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 240;
const VIS_Y_MIN: i32 = 8;
const VIS_Y_MAX: i32 = 248;
const TOTAL_LINES: u32 = 272;
const PIXEL_CLOCK_HZ: f64 = 6_000_000.0;
const REFRESH_HZ: f64 = PIXEL_CLOCK_HZ / (384.0 * 272.0);
const REFRESH_HZ_MILLI: u64 = 57_445;
const CYCLES_PER_LINE: u32 = 96; // 24 MHz / 16 = 1.5 MHz; 384 / 4 = 96 cycles/line.
const SLICES_PER_LINE: u32 = 3; // 32 cycles/slice -> ~46.9 kHz inter-CPU sync (>18 kHz quantum).
const CYCLES_PER_SLICE: u32 = CYCLES_PER_LINE / SLICES_PER_LINE;
const SOUND_NMI_PERIOD: u32 = 1_500; // 1.5 MHz / 1000 Hz = 1500 cycles.

const GFX_PMASK_2: u32 = 0xCCCC_CCCC;
const GFX_PMASK_4: u32 = 0xF0F0_F0F0;

const BWING_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate90,
};

// --- B-Wings ROM tables ---

static BWINGS_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "bw_bv-02-.10a",
        size: 0x4000,
        crc32: 0x6074_a86b,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw_bv-01.7a",
        size: 0x4000,
        crc32: 0xb960_c707,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw_bv-00-.4a",
        size: 0x4000,
        crc32: 0x1f83_804c,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
];

static BWINGS_SUB: &[RomEntry] = &[
    RomEntry {
        name: "bw_bv-06-.10d",
        size: 0x2000,
        crc32: 0xeca0_0fcb,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw_bv-05-.9d",
        size: 0x2000,
        crc32: 0x1e39_3300,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw_bv-04-.7d",
        size: 0x2000,
        crc32: 0x6548_c5bb,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static BWINGS_AUDIO: &[RomEntry] = &[RomEntry {
    name: "bw_bv-03.13a",
    size: 0x2000,
    crc32: 0xe8ac_9379,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static BWINGS_CHARS: &[RomEntry] = &[RomEntry {
    name: "bw_bv-10.5c",
    size: 0x1000,
    crc32: 0xedca_6901,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static BWINGS_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "bw_bv-07.1l",
        size: 0x4000,
        crc32: 0x3d5a_b2be,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw_bv-08.1k",
        size: 0x4000,
        crc32: 0x7a58_5f1e,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw_bv-09.1h",
        size: 0x4000,
        crc32: 0xa14c_0b57,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static BWINGS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: BWINGS_MAIN },
    RomRegionDesc { name: "subcpu", total_size: 0x10000, fill_byte: 0xFF, entries: BWINGS_SUB },
    RomRegionDesc { name: "audiocpu", total_size: 0x2000, fill_byte: 0xFF, entries: BWINGS_AUDIO },
    RomRegionDesc { name: "chars", total_size: 0x1000, fill_byte: 0x00, entries: BWINGS_CHARS },
    RomRegionDesc { name: "sprites", total_size: 0xc000, fill_byte: 0x00, entries: BWINGS_SPRITES },
];

static BWINGS_DESC: RomSetDesc = RomSetDesc {
    shortname: "bwings",
    parent: None,
    bios: None,
    description: "B-Wings (Japan new Ver.)",
    year: "1984",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: BWING_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BWINGS_REGIONS,
};

static BWINGSO_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "bw_bv-02.10a",
        size: 0x4000,
        crc32: 0x5ce7_4ab5,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw_bv-01.7a",
        size: 0x4000,
        crc32: 0xb960_c707,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw_bv-00.4a",
        size: 0x4000,
        crc32: 0x926b_ef63,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
];

static BWINGSO_SUB: &[RomEntry] = &[
    RomEntry {
        name: "bw_bv-06.10d",
        size: 0x2000,
        crc32: 0x91a2_1a4c,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw_bv-05.9d",
        size: 0x2000,
        crc32: 0xf283_f39a,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw_bv-04.7d",
        size: 0x2000,
        crc32: 0x29ae_75b6,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static BWINGSO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: BWINGSO_MAIN },
    RomRegionDesc { name: "subcpu", total_size: 0x10000, fill_byte: 0xFF, entries: BWINGSO_SUB },
    RomRegionDesc { name: "audiocpu", total_size: 0x2000, fill_byte: 0xFF, entries: BWINGS_AUDIO },
    RomRegionDesc { name: "chars", total_size: 0x1000, fill_byte: 0x00, entries: BWINGS_CHARS },
    RomRegionDesc { name: "sprites", total_size: 0xc000, fill_byte: 0x00, entries: BWINGS_SPRITES },
];

static BWINGSO_DESC: RomSetDesc = RomSetDesc {
    shortname: "bwingso",
    parent: Some("bwings"),
    bios: None,
    description: "B-Wings (Japan old Ver.)",
    year: "1984",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: BWING_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BWINGSO_REGIONS,
};

static BWINGSA_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "bw_bv-02.10a",
        size: 0x4000,
        crc32: 0x5ce7_4ab5,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bv02.bin",
        size: 0x2000,
        crc32: 0x2f84_654e,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw_bv-01.7a",
        size: 0x4000,
        crc32: 0xb960_c707,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bv00.bin",
        size: 0x4000,
        crc32: 0x0bbc_1222,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
];

static BWINGSA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: BWINGSA_MAIN },
    RomRegionDesc { name: "subcpu", total_size: 0x10000, fill_byte: 0xFF, entries: BWINGSO_SUB },
    RomRegionDesc { name: "audiocpu", total_size: 0x2000, fill_byte: 0xFF, entries: BWINGS_AUDIO },
    RomRegionDesc { name: "chars", total_size: 0x1000, fill_byte: 0x00, entries: BWINGS_CHARS },
    RomRegionDesc { name: "sprites", total_size: 0xc000, fill_byte: 0x00, entries: BWINGS_SPRITES },
];

static BWINGSA_DESC: RomSetDesc = RomSetDesc {
    shortname: "bwingsa",
    parent: Some("bwings"),
    bios: None,
    description: "B-Wings (Alt Ver.?)",
    year: "1984",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: BWING_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BWINGSA_REGIONS,
};

// --- Zaviga ROM tables ---

static ZAVIGA_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "as04.10a",
        size: 0x4000,
        crc32: 0xb79f_5da2,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "as02.7a",
        size: 0x4000,
        crc32: 0x6add_d16a,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "as00.4a",
        size: 0x4000,
        crc32: 0xc6ae_4af0,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
];

static ZAVIGA_SUB: &[RomEntry] = &[
    RomEntry {
        name: "as08.10d",
        size: 0x2000,
        crc32: 0xb618_7b3a,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "as07.9d",
        size: 0x2000,
        crc32: 0xdc11_70e3,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "as06.7d",
        size: 0x2000,
        crc32: 0xba88_8f84,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static ZAVIGA_AUDIO: &[RomEntry] = &[RomEntry {
    name: "as05.13a",
    size: 0x2000,
    crc32: 0xafe9_b0ac,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static ZAVIGA_CHARS: &[RomEntry] = &[RomEntry {
    name: "as14.5c",
    size: 0x1000,
    crc32: 0x6213_2c1d,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static ZAVIGA_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "as11.1l",
        size: 0x4000,
        crc32: 0xaa84_af24,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "as12.1k",
        size: 0x4000,
        crc32: 0x84af_9041,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "as13.1h",
        size: 0x4000,
        crc32: 0x15d0_922b,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static ZAVIGA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: ZAVIGA_MAIN },
    RomRegionDesc { name: "subcpu", total_size: 0x10000, fill_byte: 0xFF, entries: ZAVIGA_SUB },
    RomRegionDesc { name: "audiocpu", total_size: 0x2000, fill_byte: 0xFF, entries: ZAVIGA_AUDIO },
    RomRegionDesc { name: "chars", total_size: 0x1000, fill_byte: 0x00, entries: ZAVIGA_CHARS },
    RomRegionDesc { name: "sprites", total_size: 0xc000, fill_byte: 0x00, entries: ZAVIGA_SPRITES },
];

static ZAVIGA_DESC: RomSetDesc = RomSetDesc {
    shortname: "zaviga",
    parent: None,
    bios: None,
    description: "Zaviga",
    year: "1984",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: BWING_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ZAVIGA_REGIONS,
};

static ZAVIGAJ_SUB: &[RomEntry] = &[
    RomEntry {
        name: "as08.10d",
        size: 0x2000,
        crc32: 0xb618_7b3a,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "as07.9d",
        size: 0x2000,
        crc32: 0xdc11_70e3,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "as06-.7d",
        size: 0x2000,
        crc32: 0xb02d_270c,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static ZAVIGAJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: ZAVIGA_MAIN },
    RomRegionDesc { name: "subcpu", total_size: 0x10000, fill_byte: 0xFF, entries: ZAVIGAJ_SUB },
    RomRegionDesc { name: "audiocpu", total_size: 0x2000, fill_byte: 0xFF, entries: ZAVIGA_AUDIO },
    RomRegionDesc { name: "chars", total_size: 0x1000, fill_byte: 0x00, entries: ZAVIGA_CHARS },
    RomRegionDesc { name: "sprites", total_size: 0xc000, fill_byte: 0x00, entries: ZAVIGA_SPRITES },
];

static ZAVIGAJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "zavigaj",
    parent: Some("zaviga"),
    bios: None,
    description: "Zaviga (Japan)",
    year: "1984",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: BWING_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ZAVIGAJ_REGIONS,
};

/// All 5 static ROM set descriptors for the `deco_bwing` board family.
pub static ROM_SETS: &[&RomSetDesc] =
    &[&BWINGS_DESC, &BWINGSO_DESC, &BWINGSA_DESC, &ZAVIGA_DESC, &ZAVIGAJ_DESC];

/// Expands a 3-bit channel (`0..=7`) to 8-bit (`pal3bit`).
#[inline]
const fn pal3bit(v: u8) -> u8 {
    let n = v & 0x07;
    (n << 5) | (n << 2) | (n >> 1)
}

/// Decodes an inverted 9-bit `MB7063` palette entry (`lo = 0GGG_0RRR`, `hi = 0000_0BBB`).
#[inline]
const fn decode_b3g3r3_inv(lo: u8, hi: u8) -> (u8, u8, u8) {
    let r = pal3bit(!lo & 7);
    let g = pal3bit((!lo >> 4) & 7);
    let b = pal3bit(!hi & 7);
    (r, g, b)
}

/// Decodes B-Wings 8x8 2bpp ROM characters (`charlayout`, 256 tiles from `0x1000` bytes).
///
/// Planes are `[0, RGN_FRAC(1,2)]` with LSB-first bit order (`xoff = [7,6,5,4,3,2,1,0]`).
fn decode_chars(rom: &[u8]) -> Vec<u8> {
    let half = rom.len() / 2;
    let count = half / 8;
    let mut out = vec![0u8; count * 64];
    for t in 0..count {
        for y in 0..8 {
            let p_msb = rom[t * 8 + y];
            let p_lsb = rom[half + t * 8 + y];
            let dst = t * 64 + y * 8;
            for x in 0..8 {
                let b1 = (p_msb >> x) & 1;
                let b0 = (p_lsb >> x) & 1;
                out[dst + x] = (b1 << 1) | b0;
            }
        }
    }
    out
}

/// Decodes a single 16x16 3bpp tile using the shared B-Wings sprite / RAM tile layout.
///
/// Layout: planes `[2*plane_stride, plane_stride, 0]` (MSB..LSB), 16 bytes for left half (`x = 0..8`,
/// LSB-first `bit x`) followed by 16 bytes for right half (`x = 8..16`, LSB-first `bit x - 8`).
fn decode_16x16x3_tile(
    src: &[u8],
    plane_stride: usize,
    base_offset: usize,
    tile: usize,
    dst: &mut [u8],
) {
    let t_off = base_offset + tile * 32;
    for y in 0..16 {
        let p0_l = src[t_off + y];
        let p1_l = src[plane_stride + t_off + y];
        let p2_l = src[2 * plane_stride + t_off + y];
        let p0_r = src[t_off + 16 + y];
        let p1_r = src[plane_stride + t_off + 16 + y];
        let p2_r = src[2 * plane_stride + t_off + 16 + y];
        let row = y * 16;
        for x in 0..8 {
            dst[row + x] = (((p2_l >> x) & 1) << 2) | (((p1_l >> x) & 1) << 1) | ((p0_l >> x) & 1);
            dst[row + 8 + x] =
                (((p2_r >> x) & 1) << 2) | (((p1_r >> x) & 1) << 1) | ((p0_r >> x) & 1);
        }
    }
}

/// Decodes B-Wings 16x16 3bpp ROM sprites (`spritelayout`, 512 tiles from `0xC000` bytes).
fn decode_sprites(rom: &[u8]) -> Vec<u8> {
    let third = rom.len() / 3;
    let count = third / 32;
    let mut out = vec![0u8; count * 256];
    for t in 0..count {
        let dst = &mut out[t * 256..(t + 1) * 256];
        decode_16x16x3_tile(rom, third, 0, t, dst);
    }
    out
}

/// Decrypts the B-Wings / Zaviga DECO16 audio ROM (nibble swap + vector relocation).
///
/// DECO16 stores big-endian vectors at `$FFF0..=$FFF7` (`RESET` at `$FFF0/$FFF1`, `IRQ` at
/// `$FFF2/$FFF3`, `NMI` at `$FFF6/$FFF7`). `forge-deco16` fetches standard 6502 little-endian
/// vectors at `$FFFA..=$FFFF`, so we relocate both the MAME `init_bwing` mirror and the standard
/// 6502 vector table slots.
fn decrypt_audio_rom(raw: &[u8]) -> Vec<u8> {
    let mut rom = vec![0xFFu8; 0x2000];
    let copy_len = raw.len().min(0x2000);
    for (dst, &src) in rom[..copy_len].iter_mut().zip(&raw[..copy_len]) {
        *dst = src.rotate_left(4);
    }

    let reset_hi = rom[0x1FF0];
    let reset_lo = rom[0x1FF1];
    let irq_hi = rom[0x1FF2];
    let irq_lo = rom[0x1FF3];
    let nmi_hi = rom[0x1FF6];
    let nmi_lo = rom[0x1FF7];

    // MAME init_bwing mirror at $FFF4/$FFF5 and standard 6502 vectors at $FFFA..=$FFFF.
    rom[0x1FF4] = nmi_hi;
    rom[0x1FF5] = nmi_lo;
    rom[0x1FFA] = nmi_lo;
    rom[0x1FFB] = nmi_hi;
    rom[0x1FFC] = reset_lo;
    rom[0x1FFD] = reset_hi;
    rom[0x1FFE] = irq_lo;
    rom[0x1FFF] = irq_hi;
    rom
}

/// Tilemap index mapper matching `bwing_state::scan_cols` (`64x64` tiles in `0x1000` bytes).
#[inline]
const fn scan_cols(col: usize, row: usize) -> usize {
    (row & 0x0F) | ((col & 0x0F) << 4) | ((row & 0x30) << 4) | ((col & 0x30) << 6)
}

/// Dual GI AY-3-8912 + 8-bit DAC08 audio synthesizer for B-Wings / Zaviga.
#[derive(Clone, Debug)]
struct BwingAudioSynth {
    ay: [Ym2149; 2],
    addr: [u8; 2],
    dac_value: u8,
    sub_clocks: u8,
    step_acc: f32,
    step_count: u8,
    dc_prev_x: f32,
    dc_prev_y: f32,
    frame_sample_rem: u64,
    mono_buf: Vec<i16>,
    mixer: AudioMixer,
}

impl BwingAudioSynth {
    /// Four 8-clock AY steps at 1.5 MHz = 46,875 Hz native stream before resampling to 44.1 kHz.
    const STEPS_PER_SAMPLE: u8 = 4;

    fn new() -> Self {
        Self {
            ay: [Ym2149::ay38910(), Ym2149::ay38910()],
            addr: [0; 2],
            dac_value: 0x80,
            sub_clocks: 0,
            step_acc: 0.0,
            step_count: 0,
            dc_prev_x: 0.0,
            dc_prev_y: 0.0,
            frame_sample_rem: 0,
            mono_buf: Vec::with_capacity(1024),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        }
    }

    fn reset(&mut self) {
        self.ay = [Ym2149::ay38910(), Ym2149::ay38910()];
        self.addr = [0; 2];
        self.dac_value = 0x80;
        self.sub_clocks = 0;
        self.step_acc = 0.0;
        self.step_count = 0;
        self.dc_prev_x = 0.0;
        self.dc_prev_y = 0.0;
        self.frame_sample_rem = 0;
        self.mono_buf.clear();
        self.mixer.reset();
    }

    fn begin_frame(&mut self) {
        self.mono_buf.clear();
    }

    #[inline]
    fn write_address(&mut self, chip: usize, reg: u8) {
        self.addr[chip & 1] = reg & 0x0F;
    }

    #[inline]
    fn write_data(&mut self, chip: usize, data: u8) {
        let idx = chip & 1;
        let reg = self.addr[idx];
        self.ay[idx].write(reg, data);
    }

    #[inline]
    fn write_dac(&mut self, data: u8) {
        self.dac_value = data;
    }

    fn advance_clocks(&mut self, clocks: u32, render_audio: bool) {
        let total = u32::from(self.sub_clocks) + clocks;
        let step_clks = u32::from(AY_CLOCKS_PER_STEP);
        let steps = total / step_clks;
        self.sub_clocks = (total % step_clks) as u8;
        if steps == 0 {
            return;
        }
        if !render_audio {
            let clk_total = steps * step_clks;
            self.ay[0].clock_many(clk_total);
            self.ay[1].clock_many(clk_total);
            return;
        }

        let dac_contrib = (f32::from(self.dac_value) / 255.0) * 0.30;
        let inv_count = 1.0 / f32::from(Self::STEPS_PER_SAMPLE);
        for _ in 0..steps {
            self.ay[0].clock_many(step_clks);
            self.ay[1].clock_many(step_clks);
            let sample = self.ay[0].output() * 0.50 + self.ay[1].output() * 0.50 + dac_contrib;
            self.step_acc += sample;
            self.step_count += 1;
            if self.step_count >= Self::STEPS_PER_SAMPLE {
                let avg = self.step_acc * inv_count;
                self.step_acc = 0.0;
                self.step_count = 0;
                let hp = avg - self.dc_prev_x + 0.995 * self.dc_prev_y;
                self.dc_prev_x = avg;
                self.dc_prev_y = hp;
                let pcm = (hp * 10_500.0).clamp(-32_768.0, 32_767.0) as i16;
                self.mono_buf.push(pcm);
            }
        }
    }

    fn finish_frame(&mut self, render_audio: bool) {
        let rate_milli = u64::from(DEFAULT_SAMPLE_RATE) * 1_000;
        let num = rate_milli + self.frame_sample_rem;
        let stereo_frames = (num / REFRESH_HZ_MILLI) as usize;
        self.frame_sample_rem = num % REFRESH_HZ_MILLI;

        if !render_audio {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
            return;
        }

        self.mixer.begin_frame(stereo_frames);
        self.mixer.mix_resampled_mono(&self.mono_buf, 256);
        let _ = self.mixer.finish_frame(false);
    }

    #[inline]
    fn samples(&self) -> &[i16] {
        self.mixer.samples()
    }
}

impl Stateful for BwingAudioSynth {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BWSN", 1, |io, _| {
            self.ay[0].state(io);
            self.ay[1].state(io);
            self.addr.state(io);
            self.dac_value.state(io);
            self.sub_clocks.state(io);
            self.step_acc.state(io);
            self.step_count.state(io);
            self.dc_prev_x.state(io);
            self.dc_prev_y.state(io);
            self.frame_sample_rem.state(io);
            self.mixer.state(io);
        });
    }
}

/// Parameters for blitting one sprite in B-Wings / Zaviga.
#[derive(Clone, Copy)]
struct BwingSpriteDraw {
    code: usize,
    color: usize,
    fx: bool,
    fy: bool,
    x: i32,
    y: i32,
    double_height: bool,
    primask: u32,
}

/// Inner board hardware state borrowed by the three CPU bus adapters.
struct BwingHw {
    desc: &'static RomSetDesc,
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    chars: Vec<u8>,
    char_count: usize,
    sprites: Vec<u8>,
    sprite_count: usize,
    fg_tiles: Vec<u8>, // 128 x 16x16 decoded from gfxram[0x0000..]
    bg_tiles: Vec<u8>, // 128 x 16x16 decoded from gfxram[0x1000..]
    palette: Palette,

    shared_ram: [u8; 0x0800],
    main_ram: [u8; 0x0800],
    extra_ram: [u8; 0x0400],
    sub_ram: [u8; 0x0800],
    videoram: [u8; 0x0400],
    spriteram: [u8; 0x0200],
    paletteram: [u8; 0x40],
    paletteram_ext: [u8; 0x40],
    ctrl_ram: [u8; 0x08],
    fgscrollram: Vec<u8>, // 0x1000 bytes
    bgscrollram: Vec<u8>, // 0x1000 bytes
    gfxram: Vec<u8>,      // 0x6000 bytes (3 planes x 0x2000)
    audio_ram: [u8; 0x0200],

    sreg: [u8; 8],
    palatch: u8,
    mapmask: u8,
    sound_nmimask: bool,
    sound_u8f_d: u8,
    sound_latch: u8,

    main_irq: bool,
    main_firq: bool,
    main_nmi: bool,
    sub_irq: bool,
    sub_firq: bool,
    sub_nmi: bool,
    audio_irq: bool,
    audio_nmi: bool,
    prev_coin: bool,
    vblank: bool,
    sound_nmi_acc: u32,

    synth: BwingAudioSynth,
    input: FrameInput,
    dsw0_base: u8,
    dsw1_base: u8,
    cpu_speed_percent: u32,
    screen: DecoScreen,
}

impl BwingHw {
    fn rebuild_palette(&mut self) {
        for i in 0..64 {
            let (r, g, b) = decode_b3g3r3_inv(self.paletteram[i], self.paletteram_ext[i]);
            self.palette.set_rgb(i, r, g, b);
        }
    }

    fn rebuild_ram_tiles(&mut self) {
        for tile in 0..128 {
            let dst_fg = &mut self.fg_tiles[tile * 256..(tile + 1) * 256];
            decode_16x16x3_tile(&self.gfxram, 0x2000, 0x0000, tile, dst_fg);
            let dst_bg = &mut self.bg_tiles[tile * 256..(tile + 1) * 256];
            decode_16x16x3_tile(&self.gfxram, 0x2000, 0x1000, tile, dst_bg);
        }
    }

    fn paletteram_w(&mut self, offset: usize, data: u8) {
        let lo = data & 0x77;
        let hi = self.palatch & 0x07;
        self.paletteram[offset] = lo;
        self.paletteram_ext[offset] = hi;
        let (r, g, b) = decode_b3g3r3_inv(lo, hi);
        self.palette.set_rgb(offset, r, g, b);
    }

    fn scrollreg_w(&mut self, offset: usize, data: u8) {
        self.sreg[offset] = data;
        match offset {
            6 => self.palatch = data,
            7 => self.mapmask = data,
            _ => {}
        }
    }

    fn gfxram_w(&mut self, bank: usize, offset: usize, data: u8) {
        let full = bank * 0x2000 + offset;
        self.gfxram[full] = data;
        let tile = (full & 0x0FFF) / 32;
        if (full & 0x1000) != 0 {
            let dst = &mut self.bg_tiles[tile * 256..(tile + 1) * 256];
            decode_16x16x3_tile(&self.gfxram, 0x2000, 0x1000, tile, dst);
        } else {
            let dst = &mut self.fg_tiles[tile * 256..(tile + 1) * 256];
            decode_16x16x3_tile(&self.gfxram, 0x2000, 0x0000, tile, dst);
        }
    }

    fn main_ctrl_w(&mut self, offset: usize, data: u8) {
        self.ctrl_ram[offset] = data;
        match offset {
            0 => self.sub_irq = true,   // MSSTB
            1 => self.main_irq = false, // IRQACK
            2 => self.main_firq = false,
            3 => self.main_nmi = false, // NMIACK
            5 => {
                if data == 0x80 {
                    self.sub_nmi = true; // SNMI
                } else {
                    self.sound_latch = data;
                    self.audio_irq = true; // SNDREQ (HOLD_LINE)
                }
            }
            _ => {}
        }
    }

    fn sub_ctrl_w(&mut self, offset: usize) {
        match offset {
            0 => self.main_irq = true, // SMSTB
            1 => self.sub_firq = false,
            2 => self.sub_irq = false,
            3 => self.sub_nmi = false,
            _ => {}
        }
    }

    fn read_dsw0(&self) -> u8 {
        let mut v = if self.input.dip_a != 0 { self.input.dip_a } else { self.dsw0_base };
        if self.input.service_active {
            v &= !0x10; // Diagnostics On (active low)
        }
        v
    }

    fn read_dsw1(&self) -> u8 {
        if self.input.dip_b != 0 { self.input.dip_b } else { self.dsw1_base }
    }

    fn read_player(&self, player: usize) -> u8 {
        let p = self.input.pads[player];
        let mut v = 0xFFu8;
        if p.has(ArcadePad::RIGHT) {
            v &= !0x01;
        }
        if p.has(ArcadePad::LEFT) {
            v &= !0x02;
        }
        if p.has(ArcadePad::UP) {
            v &= !0x04;
        }
        if p.has(ArcadePad::DOWN) {
            v &= !0x08;
        }
        if p.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if p.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        v
    }

    fn read_in2(&self) -> u8 {
        let mut v = 0x7Fu8;
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if self.input.pads[0].has(ArcadePad::START) {
            v &= !0x04;
        }
        if self.input.pads[1].has(ArcadePad::START) {
            v &= !0x08;
        }
        if self.input.pads[0].has(ArcadePad::SERVICE) {
            v &= !0x40;
        }
        if self.vblank {
            v |= 0x80;
        }
        v
    }

    fn main_read(&self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x07FF => self.shared_ram[a],
            0x0800..=0x0FFF => self.main_ram[a - 0x0800],
            0x1000..=0x13FF => self.videoram[a - 0x1000],
            0x1400..=0x17FF => self.extra_ram[a - 0x1400],
            0x1800..=0x19FF => self.spriteram[a - 0x1800],
            0x1A00..=0x1A3F => self.paletteram[a - 0x1A00],
            0x1A40..=0x1A7F => self.paletteram_ext[a - 0x1A40],
            0x1B00 => self.read_dsw0(),
            0x1B01 => self.read_dsw1(),
            0x1B02 => self.read_player(0),
            0x1B03 => self.read_player(1),
            0x1B04 => self.read_in2(),
            0x1C00..=0x1C07 => self.ctrl_ram[a - 0x1C00],
            0x2000..=0x3FFF => {
                let off = a - 0x2000;
                match self.mapmask >> 6 {
                    0 => {
                        if off < 0x1000 {
                            self.fgscrollram[off]
                        } else {
                            self.bgscrollram[off - 0x1000]
                        }
                    }
                    1 => self.gfxram[off],
                    2 => self.gfxram[0x2000 + off],
                    _ => self.gfxram[0x4000 + off],
                }
            }
            0x4000..=0xFFFF => self.main_rom[a],
            _ => 0xFF,
        }
    }

    fn main_write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x07FF => self.shared_ram[a] = val,
            0x0800..=0x0FFF => self.main_ram[a - 0x0800] = val,
            0x1000..=0x13FF => self.videoram[a - 0x1000] = val,
            0x1400..=0x17FF => self.extra_ram[a - 0x1400] = val,
            0x1800..=0x19FF => self.spriteram[a - 0x1800] = val,
            0x1A00..=0x1A3F => self.paletteram_w(a - 0x1A00, val),
            0x1B00..=0x1B07 => self.scrollreg_w(a - 0x1B00, val),
            0x1C00..=0x1C07 => self.main_ctrl_w(a - 0x1C00, val),
            0x2000..=0x3FFF => {
                let off = a - 0x2000;
                match self.mapmask >> 6 {
                    0 => {
                        if off < 0x1000 {
                            self.fgscrollram[off] = val;
                        } else {
                            self.bgscrollram[off - 0x1000] = val;
                        }
                    }
                    1 => self.gfxram_w(0, off, val),
                    2 => self.gfxram_w(1, off, val),
                    _ => self.gfxram_w(2, off, val),
                }
            }
            _ => {}
        }
    }

    fn sub_read(&self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x07FF => self.shared_ram[a],
            0x0800..=0x0FFF => self.sub_ram[a - 0x0800],
            0xA000..=0xFFFF => self.sub_rom[a],
            _ => 0xFF,
        }
    }

    fn sub_write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x07FF => self.shared_ram[a] = val,
            0x0800..=0x0FFF => self.sub_ram[a - 0x0800] = val,
            0x1800..=0x1803 => self.sub_ctrl_w(a - 0x1800),
            _ => {}
        }
    }

    fn audio_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x01FF => self.audio_ram[usize::from(addr)],
            0xA000 => self.sound_latch,
            0xE000..=0xFFFF => {
                if addr == 0xFFFE || addr == 0xFFFF {
                    // Auto-clear HOLD_LINE IRQ once the DECO16 services the IRQ vector.
                    self.audio_irq = false;
                }
                self.audio_rom[usize::from(addr - 0xE000)]
            }
            _ => 0xFF,
        }
    }

    fn audio_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x01FF => self.audio_ram[usize::from(addr)] = val,
            0x0200 => self.synth.write_dac(val),
            0x1000 => self.audio_nmi = false,
            0x2000 => self.synth.write_data(0, val),
            0x4000 => self.synth.write_address(0, val),
            0x6000 => self.synth.write_data(1, val),
            0x8000 => self.synth.write_address(1, val),
            0xD000 => self.sound_nmimask = (val & 0x80) != 0,
            _ => {}
        }
    }

    fn draw_sprite(&mut self, spr: BwingSpriteDraw) {
        if self.sprite_count == 0 {
            return;
        }
        let tile_idx = spr.code % self.sprite_count;
        let tile_base = tile_idx * 256;
        let pal_base = 0x20 + (spr.color & 1) * 8;
        let height = if spr.double_height { 32i32 } else { 16i32 };

        for py in 0..height {
            let screen_y = spr.y + py;
            if !(VIS_Y_MIN..VIS_Y_MAX).contains(&screen_y) {
                continue;
            }
            let fb_y = (screen_y - VIS_Y_MIN) as u32;
            let raw_sy = if spr.double_height { py >> 1 } else { py };
            let src_y = if spr.fy { 15 - raw_sy } else { raw_sy } as usize;
            let row = tile_base + src_y * 16;

            for px in 0..16i32 {
                let screen_x = spr.x + px;
                if !(0..256).contains(&screen_x) {
                    continue;
                }
                let src_x = if spr.fx { 15 - px } else { px } as usize;
                let pen = self.sprites[row + src_x];
                if pen == 0 {
                    continue;
                }
                let fb_x = screen_x as u32;
                let cur_pri = self.screen.priority_at(fb_x, fb_y);
                if ((1u32 << cur_pri) & spr.primask) == 0 {
                    let rgba = self.palette.get(pal_base + usize::from(pen));
                    self.screen.set_pixel_with_prio(fb_x, fb_y, rgba, 31, 0x00);
                }
            }
        }
    }

    fn render_frame(&mut self) {
        let cocktail = (self.mapmask & 0x20) != 0;
        let flipx = cocktail;
        let flipy = !cocktail;
        let shiftx: i32 = if cocktail { -8 } else { 8 };

        let bg_fill = self.palette.get(0x30);
        self.screen.clear(bg_fill);

        // 1. Background 64x64 16x16 RAM-tile layer (opaque, sets priority bit 0 = 1).
        if (self.mapmask & 0x01) == 0 {
            let sx = (((i32::from(self.sreg[1]) << 2) & 0x300) + i32::from(self.sreg[2]) + shiftx)
                & 0x3FF;
            let sy = ((i32::from(self.sreg[1]) << 4) & 0x300) + i32::from(self.sreg[3]);

            for fb_y in 0..SCREEN_H {
                let screen_y = fb_y as i32 + VIS_Y_MIN;
                let map_y =
                    if flipy { (255 - screen_y + sy) & 0x3FF } else { (screen_y + sy) & 0x3FF }
                        as usize;
                let row = map_y >> 4;
                let py = map_y & 15;

                for fb_x in 0..SCREEN_W {
                    let screen_x = fb_x as i32;
                    let map_x =
                        if flipx { (255 - screen_x + sx) & 0x3FF } else { (screen_x + sx) & 0x3FF }
                            as usize;
                    let col = map_x >> 4;
                    let px = map_x & 15;
                    let entry = self.bgscrollram[scan_cols(col, row)];
                    let code = usize::from(entry & 0x7F);
                    let color = usize::from((entry >> 7) & 1);
                    let pen = self.bg_tiles[code * 256 + py * 16 + px];
                    let rgba = self.palette.get(0x30 + color * 8 + usize::from(pen));
                    self.screen.set_pixel_with_prio(fb_x, fb_y, rgba, 1, 0xFF);
                }
            }
        }

        // 2. Foreground 64x64 16x16 RAM-tile layer (pen 0 transparent, sets priority bit 1 = 2).
        if (self.mapmask & 0x02) == 0 {
            let sx = (((i32::from(self.sreg[1]) << 6) & 0x300) + i32::from(self.sreg[4]) + shiftx)
                & 0x3FF;
            let sy = ((i32::from(self.sreg[1]) << 8) & 0x300) + i32::from(self.sreg[5]);

            for fb_y in 0..SCREEN_H {
                let screen_y = fb_y as i32 + VIS_Y_MIN;
                let map_y =
                    if flipy { (255 - screen_y + sy) & 0x3FF } else { (screen_y + sy) & 0x3FF }
                        as usize;
                let row = map_y >> 4;
                let py = map_y & 15;

                for fb_x in 0..SCREEN_W {
                    let screen_x = fb_x as i32;
                    let map_x =
                        if flipx { (255 - screen_x + sx) & 0x3FF } else { (screen_x + sx) & 0x3FF }
                            as usize;
                    let col = map_x >> 4;
                    let px = map_x & 15;
                    let entry = self.fgscrollram[scan_cols(col, row)];
                    let code = usize::from(entry & 0x7F);
                    let color = usize::from((entry >> 7) & 1);
                    let pen = self.fg_tiles[code * 256 + py * 16 + px];
                    if pen != 0 {
                        let rgba = self.palette.get(0x10 + color * 8 + usize::from(pen));
                        self.screen.set_pixel_with_prio(fb_x, fb_y, rgba, 2, 0xFF);
                    }
                }
            }
        }

        // 3. Text layer (32x32 of 8x8 2bpp ROM chars, TILEMAP_SCAN_COLS, pen 0 transparent,
        // sets priority bit 2 = 4).
        if self.char_count > 0 {
            for fb_y in 0..SCREEN_H {
                let screen_y = fb_y as i32 + VIS_Y_MIN;
                let map_y = if flipy { 255 - screen_y } else { screen_y } as usize;
                let row = map_y >> 3;
                let py = map_y & 7;

                for fb_x in 0..SCREEN_W {
                    let screen_x = fb_x as i32;
                    let map_x = if flipx { 255 - screen_x } else { screen_x } as usize;
                    let col = map_x >> 3;
                    let px = map_x & 7;
                    let idx = (col << 5) | row;
                    let code = usize::from(self.videoram[idx]) % self.char_count;
                    let pen = self.chars[code * 64 + py * 8 + px];
                    if pen != 0 {
                        let rgba = self.palette.get(usize::from(pen));
                        self.screen.set_pixel_with_prio(fb_x, fb_y, rgba, 4, 0xFF);
                    }
                }
            }
        }

        // 4. Sprites (128 entries, iterated from 0x1FC down to 0x000).
        let mut i = self.spriteram.len();
        while i >= 4 {
            i -= 4;
            let attrib = self.spriteram[i];
            if (attrib & 0x01) == 0 {
                continue;
            }
            let code = usize::from(self.spriteram[i + 1]) + ((usize::from(attrib) << 3) & 0x100);
            let mut y = i32::from(self.spriteram[i + 2]) - ((i32::from(attrib) << 1) & 0x100);
            let mut x = i32::from(self.spriteram[i + 3]) - ((i32::from(attrib) << 2) & 0x100);
            let color = usize::from((attrib >> 3) & 1);
            let primask = GFX_PMASK_4 | if color != 0 { 0 } else { GFX_PMASK_2 };
            let mut fx = (attrib & 0x04) != 0;
            let mut fy = (attrib & 0x02) == 0;

            if cocktail {
                fx = !fx;
                fy = !fy;
                x = 240 - x;
                y = 240 - y;
            }

            self.draw_sprite(BwingSpriteDraw {
                code,
                color,
                fx,
                fy,
                x,
                y,
                double_height: (attrib & 0x10) != 0,
                primask,
            });
        }
    }
}

struct BwingMainBus<'a>(&'a mut BwingHw);

impl M6809Bus for BwingMainBus<'_> {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        self.0.main_read(addr)
    }

    #[inline]
    fn write(&mut self, addr: u16, val: u8) {
        self.0.main_write(addr, val);
    }
}

struct BwingSubBus<'a>(&'a mut BwingHw);

impl M6809Bus for BwingSubBus<'_> {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        self.0.sub_read(addr)
    }

    #[inline]
    fn write(&mut self, addr: u16, val: u8) {
        self.0.sub_write(addr, val);
    }
}

struct BwingAudioBus<'a>(&'a mut BwingHw);

impl Deco16Bus for BwingAudioBus<'_> {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        self.0.audio_read(addr)
    }

    #[inline]
    fn write(&mut self, addr: u16, value: u8) {
        self.0.audio_write(addr, value);
    }

    #[inline]
    fn read_io(&mut self, addr: u16) -> u8 {
        if (addr & 0xFF) == 0 { if self.0.vblank { 0xFF } else { 0x00 } } else { 0xFF }
    }

    #[inline]
    fn write_io(&mut self, addr: u16, value: u8) {
        if (addr & 0xFF) == 0 {
            self.0.sound_u8f_d = value;
        }
    }

    #[inline]
    fn vbl(&mut self, addr: u16, a: u8) -> bool {
        self.write_io(addr & 0xFF, a);
        false
    }

    #[inline]
    fn deco_custom_op(&mut self, info: TrapInfo) -> CustomOpAction {
        match info.opcode {
            0x67 | 0x87 => CustomOpAction::Default,
            0x0B | 0x2B | 0x4B | 0xBB => {
                CustomOpAction::Complete { set_a: None, extra_bytes: 1, extra_cycles: 1 }
            }
            0x3F => CustomOpAction::Complete { set_a: None, extra_bytes: 2, extra_cycles: 2 },
            _ => CustomOpAction::Default,
        }
    }

    #[inline]
    fn nmi(&mut self) -> bool {
        self.0.audio_nmi
    }

    #[inline]
    fn irq(&mut self) -> bool {
        self.0.audio_irq
    }
}

/// Complete Data East B-Wings / Zaviga arcade board driver.
pub struct BwingDriver {
    main_cpu: M6809Cpu,
    sub_cpu: M6809Cpu,
    audio_cpu: Deco16Cpu,
    hw: BwingHw,
}

impl BwingDriver {
    /// Instantiates a new B-Wings / Zaviga board driver from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        if main_rom.len() < 0x10000 {
            main_rom.resize(0x10000, 0xFF);
        }
        let mut sub_rom = rom_set.require_region("subcpu")?.to_vec();
        if sub_rom.len() < 0x10000 {
            sub_rom.resize(0x10000, 0xFF);
        }
        let audio_raw = rom_set.require_region("audiocpu")?;
        let audio_rom = decrypt_audio_rom(audio_raw);

        let chars_raw = rom_set.require_region("chars")?;
        let chars = decode_chars(chars_raw);
        let char_count = chars.len() / 64;

        let sprites_raw = rom_set.require_region("sprites")?;
        let sprites = decode_sprites(sprites_raw);
        let sprite_count = sprites.len() / 256;

        let mut drv = Self {
            main_cpu: M6809Cpu::new(),
            sub_cpu: M6809Cpu::new(),
            audio_cpu: Deco16Cpu::with_config(Deco16Config::deco16()),
            hw: BwingHw {
                desc: rom_set.desc,
                main_rom,
                sub_rom,
                audio_rom,
                chars,
                char_count,
                sprites,
                sprite_count,
                fg_tiles: vec![0; 128 * 256],
                bg_tiles: vec![0; 128 * 256],
                palette: Palette::new(64),
                shared_ram: [0; 0x0800],
                main_ram: [0; 0x0800],
                extra_ram: [0; 0x0400],
                sub_ram: [0; 0x0800],
                videoram: [0; 0x0400],
                spriteram: [0; 0x0200],
                paletteram: [0; 0x40],
                paletteram_ext: [0; 0x40],
                ctrl_ram: [0; 0x08],
                fgscrollram: vec![0; 0x1000],
                bgscrollram: vec![0; 0x1000],
                gfxram: vec![0; 0x6000],
                audio_ram: [0; 0x0200],
                sreg: [0; 8],
                palatch: 0,
                mapmask: 0,
                sound_nmimask: false,
                sound_u8f_d: 0,
                sound_latch: 0,
                main_irq: false,
                main_firq: false,
                main_nmi: false,
                sub_irq: false,
                sub_firq: false,
                sub_nmi: false,
                audio_irq: false,
                audio_nmi: false,
                prev_coin: false,
                vblank: false,
                sound_nmi_acc: 0,
                synth: BwingAudioSynth::new(),
                input: FrameInput::default(),
                dsw0_base: 0xDF, // 1C/1C Coin A & B, Diagnostics Off, Upright, Invincibility/Infinite Off.
                dsw1_base: 0xBF, // 3 Lives, Bonus 20k/40k, Normal Enemies, Freeze Off, Japan/US.
                cpu_speed_percent: 100,
                screen: DecoScreen::new(SCREEN_W, SCREEN_H),
            },
        };
        drv.apply_config(config);
        drv.reset();
        Ok(drv)
    }

    #[inline]
    fn sync_6809_lines(&mut self) {
        self.main_cpu.set_irq(self.hw.main_irq);
        self.main_cpu.set_firq(self.hw.main_firq);
        self.main_cpu.set_nmi(self.hw.main_nmi);
        self.sub_cpu.set_irq(self.hw.sub_irq);
        self.sub_cpu.set_firq(self.hw.sub_firq);
        self.sub_cpu.set_nmi(self.hw.sub_nmi);
    }
}

impl ArcadeDriver for BwingDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.hw.desc
    }

    fn hardware_summary(&self) -> String {
        "2x MC6809E @ 1.50 MHz + DECO16 @ 1.50 MHz + 2x AY-3-8912 + DAC08".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.input = *input;
        let coin_now = input.pads[0].has(ArcadePad::COIN) || input.pads[1].has(ArcadePad::COIN);
        if coin_now != self.hw.prev_coin {
            self.hw.main_nmi = coin_now;
            self.hw.prev_coin = coin_now;
        }
        self.sync_6809_lines();
        self.hw.synth.begin_frame();

        let main_slice = ((u64::from(CYCLES_PER_SLICE) * u64::from(self.hw.cpu_speed_percent))
            / 100)
            .max(1) as u32;

        for line in 0..TOTAL_LINES {
            // VIDEO_UPDATE_BEFORE_VBLANK: render right at scanline 248 before VBlank begins.
            if render_video && line == VIS_Y_MAX as u32 {
                self.hw.render_frame();
            }
            self.hw.vblank = line < VIS_Y_MIN as u32 || line >= VIS_Y_MAX as u32;

            for _ in 0..SLICES_PER_LINE {
                let mut mran = 0u32;
                while mran < main_slice {
                    self.sync_6809_lines();
                    let mut bus = BwingMainBus(&mut self.hw);
                    mran = mran.saturating_add(self.main_cpu.step(&mut bus).max(1));
                }

                let mut sran = 0u32;
                while sran < CYCLES_PER_SLICE {
                    self.sync_6809_lines();
                    let mut bus = BwingSubBus(&mut self.hw);
                    sran = sran.saturating_add(self.sub_cpu.step(&mut bus).max(1));
                }

                let mut aran = 0u32;
                while aran < CYCLES_PER_SLICE {
                    let mut bus = BwingAudioBus(&mut self.hw);
                    let c = self.audio_cpu.step(&mut bus).max(1);
                    aran = aran.saturating_add(c);
                    self.hw.sound_nmi_acc = self.hw.sound_nmi_acc.saturating_add(c);
                    while self.hw.sound_nmi_acc >= SOUND_NMI_PERIOD {
                        self.hw.sound_nmi_acc -= SOUND_NMI_PERIOD;
                        if !self.hw.sound_nmimask {
                            self.hw.audio_nmi = true;
                        }
                    }
                }

                self.hw.synth.advance_clocks(CYCLES_PER_SLICE, render_audio);
            }
        }

        self.hw.synth.finish_frame(render_audio);
    }

    fn reset(&mut self) {
        self.hw.shared_ram.fill(0);
        self.hw.main_ram.fill(0);
        self.hw.extra_ram.fill(0);
        self.hw.sub_ram.fill(0);
        self.hw.videoram.fill(0);
        self.hw.spriteram.fill(0);
        self.hw.paletteram.fill(0);
        self.hw.paletteram_ext.fill(0);
        self.hw.ctrl_ram.fill(0);
        self.hw.fgscrollram.fill(0);
        self.hw.bgscrollram.fill(0);
        self.hw.gfxram.fill(0);
        self.hw.audio_ram.fill(0);
        self.hw.fg_tiles.fill(0);
        self.hw.bg_tiles.fill(0);
        self.hw.rebuild_palette();

        self.hw.sreg = [0; 8];
        self.hw.palatch = 0;
        self.hw.mapmask = 0;
        self.hw.sound_nmimask = false;
        self.hw.sound_u8f_d = 0;
        self.hw.sound_latch = 0;
        self.hw.main_irq = false;
        self.hw.main_firq = false;
        self.hw.main_nmi = false;
        self.hw.sub_irq = false;
        self.hw.sub_firq = false;
        self.hw.sub_nmi = false;
        self.hw.audio_irq = false;
        self.hw.audio_nmi = false;
        self.hw.prev_coin = false;
        self.hw.vblank = false;
        self.hw.sound_nmi_acc = 0;
        self.hw.synth.reset();
        self.hw.screen.clear([0, 0, 0, 0xFF]);

        self.sync_6809_lines();
        {
            let mut bus = BwingMainBus(&mut self.hw);
            self.main_cpu.reset(&mut bus);
        }
        {
            let mut bus = BwingSubBus(&mut self.hw);
            self.sub_cpu.reset(&mut bus);
        }
        self.audio_cpu.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.hw.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.hw.synth.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
        self.hw.dsw0_base = if config.dip_a != 0 { config.dip_a } else { 0xDF };
        let mut dsw1 = if config.dip_b != 0 { config.dip_b } else { 0xBF };
        match config.difficulty {
            Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => dsw1 |= 0x18,
            Difficulty::Hard | Difficulty::Hardest => dsw1 &= !0x18,
            Difficulty::Default => {}
        }
        match config.region {
            Region::Japan => dsw1 |= 0x40,
            Region::World | Region::Usa | Region::Europe => dsw1 &= !0x40,
            Region::Auto => {}
        }
        self.hw.dsw1_base = dsw1;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BWNG", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.audio_cpu.state(io);
            self.hw.shared_ram.state(io);
            self.hw.main_ram.state(io);
            self.hw.extra_ram.state(io);
            self.hw.sub_ram.state(io);
            self.hw.videoram.state(io);
            self.hw.spriteram.state(io);
            self.hw.paletteram.state(io);
            self.hw.paletteram_ext.state(io);
            self.hw.ctrl_ram.state(io);
            self.hw.fgscrollram.state(io);
            self.hw.bgscrollram.state(io);
            self.hw.gfxram.state(io);
            self.hw.audio_ram.state(io);
            self.hw.sreg.state(io);
            self.hw.palatch.state(io);
            self.hw.mapmask.state(io);
            self.hw.sound_nmimask.state(io);
            self.hw.sound_u8f_d.state(io);
            self.hw.sound_latch.state(io);
            self.hw.main_irq.state(io);
            self.hw.main_firq.state(io);
            self.hw.main_nmi.state(io);
            self.hw.sub_irq.state(io);
            self.hw.sub_firq.state(io);
            self.hw.sub_nmi.state(io);
            self.hw.audio_irq.state(io);
            self.hw.audio_nmi.state(io);
            self.hw.prev_coin.state(io);
            self.hw.vblank.state(io);
            self.hw.sound_nmi_acc.state(io);
            self.hw.synth.state(io);
            self.hw.dsw0_base.state(io);
            self.hw.dsw1_base.state(io);
            self.hw.cpu_speed_percent.state(io);
            if io.loading() {
                self.hw.rebuild_palette();
                self.hw.rebuild_ram_tiles();
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.shared_ram)
    }
}

/// Constructs a Data East B-Wings / Zaviga arcade board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(BwingDriver::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cab_rom::{EmptyRomSource, build_stored_zip, load_rom_set};

    static SYNTH_MAIN: &[RomEntry] = &[RomEntry {
        name: "main.bin",
        size: 0xC000,
        crc32: 0,
        offset: 0x4000,
        flags: RomFlags::NONE,
    }];
    static SYNTH_SUB: &[RomEntry] = &[RomEntry {
        name: "sub.bin",
        size: 0x6000,
        crc32: 0,
        offset: 0xA000,
        flags: RomFlags::NONE,
    }];
    static SYNTH_AUDIO: &[RomEntry] = &[RomEntry {
        name: "audio.bin",
        size: 0x2000,
        crc32: 0,
        offset: 0x0000,
        flags: RomFlags::NONE,
    }];
    static SYNTH_CHARS: &[RomEntry] = &[RomEntry {
        name: "chars.bin",
        size: 0x1000,
        crc32: 0,
        offset: 0x0000,
        flags: RomFlags::NONE,
    }];
    static SYNTH_SPRITES: &[RomEntry] = &[RomEntry {
        name: "sprites.bin",
        size: 0xC000,
        crc32: 0,
        offset: 0x0000,
        flags: RomFlags::NONE,
    }];
    static SYNTH_REGIONS: &[RomRegionDesc] = &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x10000,
            fill_byte: 0xFF,
            entries: SYNTH_MAIN,
        },
        RomRegionDesc { name: "subcpu", total_size: 0x10000, fill_byte: 0xFF, entries: SYNTH_SUB },
        RomRegionDesc {
            name: "audiocpu",
            total_size: 0x2000,
            fill_byte: 0xFF,
            entries: SYNTH_AUDIO,
        },
        RomRegionDesc { name: "chars", total_size: 0x1000, fill_byte: 0x00, entries: SYNTH_CHARS },
        RomRegionDesc {
            name: "sprites",
            total_size: 0xC000,
            fill_byte: 0x00,
            entries: SYNTH_SPRITES,
        },
    ];
    static SYNTH_DESC: RomSetDesc = RomSetDesc {
        shortname: "bwings",
        parent: None,
        bios: None,
        description: "Synthetic B-Wings Test",
        year: "1984",
        manufacturer: "Data East Corporation",
        driver_id: DRIVER_ID,
        screen: BWING_SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: SYNTH_REGIONS,
    };

    fn make_synthetic_bwing_rom() -> LoadedRomSet {
        let mut main = vec![0x12u8; 0xC000]; // M6809 NOP
        main[0xBFFE] = 0x40;
        main[0xBFFF] = 0x00;

        let mut sub = vec![0x12u8; 0x6000]; // M6809 NOP
        sub[0x5FFE] = 0xA0;
        sub[0x5FFF] = 0x00;

        // Pre-encrypted audio ROM (nibble-swapped 6502 NOP = 0xEA -> 0xAE).
        let mut audio = vec![0xAEu8; 0x2000];
        // DECO16 big-endian RESET = $E000 -> nibble-swapped 0x0E, 0x00.
        audio[0x1FF0] = 0x0E;
        audio[0x1FF1] = 0x00;
        // DECO16 big-endian IRQ = $E000
        audio[0x1FF2] = 0x0E;
        audio[0x1FF3] = 0x00;
        // DECO16 big-endian NMI = $E000
        audio[0x1FF6] = 0x0E;
        audio[0x1FF7] = 0x00;

        let chars = vec![0u8; 0x1000];
        let sprites = vec![0u8; 0xC000];

        let zip = build_stored_zip(&[
            ("main.bin", &main),
            ("sub.bin", &sub),
            ("audio.bin", &audio),
            ("chars.bin", &chars),
            ("sprites.bin", &sprites),
        ]);
        load_rom_set(&SYNTH_DESC, &zip, &EmptyRomSource).expect("synthetic bwing ROM should load")
    }

    #[test]
    fn bwing_rom_catalog_and_audio_decrypt_match_spec() {
        assert_eq!(ROM_SETS.len(), 5);
        assert_eq!(FACTORY.driver_id, DRIVER_ID);
        let parents: Vec<&str> =
            ROM_SETS.iter().filter(|d| !d.is_clone()).map(|d| d.shortname).collect();
        assert_eq!(parents, vec!["bwings", "zaviga"]);
        assert_eq!(ROM_SETS.iter().filter(|d| d.is_clone()).count(), 3);

        let mut raw = vec![0xAEu8; 0x2000];
        raw[0x1FF0] = 0x0E; // -> 0xE0
        raw[0x1FF1] = 0x12; // -> 0x21
        raw[0x1FF2] = 0x5E; // -> 0xE5
        raw[0x1FF3] = 0x43; // -> 0x34
        raw[0x1FF6] = 0x9E; // -> 0xE9
        raw[0x1FF7] = 0x87; // -> 0x78
        let dec = decrypt_audio_rom(&raw);
        assert_eq!(dec[0], 0xEA);
        assert_eq!(u16::from_le_bytes([dec[0x1FFC], dec[0x1FFD]]), 0xE021);
        assert_eq!(u16::from_le_bytes([dec[0x1FFE], dec[0x1FFF]]), 0xE534);
        assert_eq!(u16::from_le_bytes([dec[0x1FFA], dec[0x1FFB]]), 0xE978);
    }

    #[test]
    fn bwing_palette_banking_and_savestate_roundtrip() {
        let loaded = make_synthetic_bwing_rom();
        let mut drv = BwingDriver::new(&loaded, &DriverConfig::default()).unwrap();

        // Inverted MB7063 palette: lo = 0x70 (R=7, G=0), palatch = 0x00 (B=7) -> magenta.
        drv.hw.main_write(0x1B06, 0x00);
        drv.hw.main_write(0x1A01, 0x70);
        assert_eq!(drv.hw.palette.get(1), [0xFF, 0x00, 0xFF, 0xFF]);

        // Switch VRAM view to bank 1 (gfxram plane 0) and write a tile byte.
        drv.hw.main_write(0x1B07, 0x40);
        drv.hw.main_write(0x2000, 0xFF);
        assert_eq!(drv.hw.gfxram[0], 0xFF);
        assert_eq!(drv.hw.fg_tiles[0], 1);

        // Inter-CPU strobes and sound latch.
        drv.hw.main_write(0x1C00, 0x00);
        assert!(drv.hw.sub_irq);
        drv.hw.sub_write(0x1800, 0x00);
        assert!(drv.hw.main_irq);
        drv.hw.main_write(0x1C05, 0x42);
        assert_eq!(drv.hw.sound_latch, 0x42);
        assert!(drv.hw.audio_irq);

        let input = FrameInput::default();
        drv.step_frame(&input, true, true);
        assert_eq!(drv.video_frame().width, 256);
        assert_eq!(drv.video_frame().height, 240);
        assert!(!drv.audio_samples().is_empty());

        let mut saver = StateIo::save();
        drv.state(&mut saver);
        let bytes = saver.into_bytes();

        let mut restored = BwingDriver::new(&loaded, &DriverConfig::default()).unwrap();
        let mut loader = StateIo::load(bytes);
        restored.state(&mut loader);
        assert!(loader.failed().is_none());
        assert_eq!(restored.hw.palette.get(1), [0xFF, 0x00, 0xFF, 0xFF]);
        assert_eq!(restored.hw.gfxram[0], 0xFF);
        assert_eq!(restored.hw.fg_tiles[0], 1);
        assert_eq!(restored.hw.sound_latch, 0x42);
    }
}
