//! Data East Shoot Out (`shootout`, `shootoutj`, `shootoutb`) arcade board family driver.
//!
//! Hardware overview derived from audited MAME `mame0289` (`src/mame/dataeast/shootout.cpp`,
//! `deco222.cpp`, `BSD-3-Clause`, copyright Ernesto Corvi, Phil Stroffolino, Bryan McPhail):
//! - `shootout` (DE-0219, US): DECO 222 encrypted 6502 @ 2.000 MHz (`12 MHz / 6`), banked
//!   16 KiB window at `$4000..=$7FFF`, MOS 6502 audio CPU @ 1.500 MHz (`12 MHz / 8`),
//!   Yamaha YM2203 (OPN) @ 1.500 MHz (IRQ -> audio CPU), 3 sprite bank bits (`0x700`).
//! - `shootoutj` (DE-0203, Japan): Unencrypted MOS 6502 @ 2.000 MHz with YM2203 mapped directly
//!   on the main CPU (`$2800..=$2801`, Port A = bank select, Port B bit 0 inverted = flip screen,
//!   YM2203 IRQ -> main CPU), no separate sound CPU, 2 sprite bank bits.
//! - `shootoutb` (Korean bootleg): DE-0203 single-CPU layout with DECO 222 opcode encryption.
//! - Video: 256x240 visible (`0..256`, `8..248` of 384x262 @ 59.637 Hz, `ROT180`), 256-entry
//!   3-3-2 resistor PROM palette, 32x32 8x8x2bpp BG tilemap, 32x32 8x8x2bpp FG text layer,
//!   and 128 16x16x3bpp sprites with double-height, flicker, and FG priority masking.

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::levels::{DOUBLE, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Palette};
use forge_6502::{Bus as Bus6502, Cpu as Cpu6502, Variant as Cpu6502Variant};
use forge_deco16::{Bus as Deco16Bus, Config as Deco16Config, Cpu as Deco16Cpu, DecryptorConfig};
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;

use crate::dataeast::shared::{DecoScreen, DecodedGfx};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Data East Shoot Out hardware.
pub const DRIVER_ID: &str = "deco_shootout";

/// Static driver factory registered in `cab-drivers`.
pub const FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Data East Shoot Out",
    create: create_driver,
};

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 240;
const VIS_Y0: i32 = 8;
const TOTAL_SCANLINES: usize = 262;
const VBLANK_START_LINE: usize = 248;
const PIXEL_CLK_HZ: f64 = 6_000_000.0;
const REFRESH_HZ: f64 = PIXEL_CLK_HZ / (384.0 * 262.0); // 59.63740458015267 Hz
const MAIN_HZ: u64 = 2_000_000;
const AUDIO_HZ: u64 = 1_500_000;
const YM_CLK_HZ: u64 = 1_500_000;

const SHOOTOUT_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate180,
};

// ---------------------------------------------------------------------------
// ROM Set Descriptors (3 sets: shootout, shootoutj, shootoutb)
// ---------------------------------------------------------------------------

static SHOOTOUT_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "cu00.b1",
        size: 0x8000,
        crc32: 0x090e_deb6,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cu02.c3",
        size: 0x8000,
        crc32: 0x2a91_3730,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cu01.c1",
        size: 0x4000,
        crc32: 0x8843_c3ae,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static SHOOTOUT_AUDIO: &[RomEntry] = &[RomEntry {
    name: "cu09.j1",
    size: 0x4000,
    crc32: 0xc4cb_d558,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static SHOOTOUT_CHARS: &[RomEntry] = &[RomEntry {
    name: "cu11.h19",
    size: 0x4000,
    crc32: 0xeff0_0460,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static SHOOTOUT_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "cu04.c7",
        size: 0x8000,
        crc32: 0xceea_6b20,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cu03.c5",
        size: 0x8000,
        crc32: 0xb786_bb3e,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cu06.c10",
        size: 0x8000,
        crc32: 0x2ec1_d17f,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cu05.c9",
        size: 0x8000,
        crc32: 0xdd03_8b85,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cu08.c13",
        size: 0x8000,
        crc32: 0x9129_0933,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cu07.c12",
        size: 0x8000,
        crc32: 0x19b6_b94f,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
// cu10.h17 is 0x8000 bytes loaded contiguously and rearranged at init for ROM_CONTINUE.
static SHOOTOUT_TILES: &[RomEntry] = &[RomEntry {
    name: "cu10.h17",
    size: 0x8000,
    crc32: 0x3854_c877,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static SHOOTOUT_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "gb08.k10",
        size: 0x0100,
        crc32: 0x509c_65b6,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gb09.k6",
        size: 0x0100,
        crc32: 0xaa09_0565,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
];
static SHOOTOUT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x14000, fill_byte: 0xFF, entries: SHOOTOUT_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x04000,
        fill_byte: 0xFF,
        entries: SHOOTOUT_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x04000, fill_byte: 0x00, entries: SHOOTOUT_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: SHOOTOUT_SPRITES,
    },
    RomRegionDesc { name: "tiles", total_size: 0x08000, fill_byte: 0x00, entries: SHOOTOUT_TILES },
    RomRegionDesc { name: "proms", total_size: 0x00200, fill_byte: 0x00, entries: SHOOTOUT_PROMS },
];
static SHOOTOUT_DESC: RomSetDesc = RomSetDesc {
    shortname: "shootout",
    parent: None,
    bios: None,
    description: "Shoot Out (US)",
    year: "1985",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SHOOTOUT_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SHOOTOUT_REGIONS,
};

static SHOOTOUTJ_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "cg02.bin",
        size: 0x8000,
        crc32: 0x8fc5_d632,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cg00.bin",
        size: 0x8000,
        crc32: 0xef6c_ed1e,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cg01.bin",
        size: 0x4000,
        crc32: 0x74cf_11ca,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static SHOOTOUTJ_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "cg03.bin",
        size: 0x8000,
        crc32: 0x5252_ec19,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cg04.bin",
        size: 0x8000,
        crc32: 0xdb06_cfe9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cg05.bin",
        size: 0x8000,
        crc32: 0xd634_d6b8,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static SHOOTOUTJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x14000,
        fill_byte: 0xFF,
        entries: SHOOTOUTJ_MAIN,
    },
    RomRegionDesc { name: "chars", total_size: 0x04000, fill_byte: 0x00, entries: SHOOTOUT_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: SHOOTOUTJ_SPRITES,
    },
    RomRegionDesc { name: "tiles", total_size: 0x08000, fill_byte: 0x00, entries: SHOOTOUT_TILES },
    RomRegionDesc { name: "proms", total_size: 0x00200, fill_byte: 0x00, entries: SHOOTOUT_PROMS },
];
static SHOOTOUTJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "shootoutj",
    parent: Some("shootout"),
    bios: None,
    description: "Shoot Out (Japan)",
    year: "1985",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SHOOTOUT_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SHOOTOUTJ_REGIONS,
};

static SHOOTOUTB_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "shootout.006",
        size: 0x8000,
        crc32: 0x2c05_4888,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "shootout.008",
        size: 0x8000,
        crc32: 0x9651_b656,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cg01.bin",
        size: 0x4000,
        crc32: 0x74cf_11ca,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static SHOOTOUTB_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "shootout.005",
        size: 0x8000,
        crc32: 0xe635_7ba3,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "shootout.004",
        size: 0x8000,
        crc32: 0x7f42_2c93,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "shootout.003",
        size: 0x8000,
        crc32: 0xeea9_4535,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static SHOOTOUTB_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "gb08.k10",
        size: 0x0100,
        crc32: 0x509c_65b6,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gb09.k6",
        size: 0x0100,
        crc32: 0xaa09_0565,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "shootclr.003",
        size: 0x0020,
        crc32: 0x6b0c_2942,
        offset: 0x0200,
        flags: RomFlags::OPTIONAL,
    },
];
static SHOOTOUTB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x14000,
        fill_byte: 0xFF,
        entries: SHOOTOUTB_MAIN,
    },
    RomRegionDesc { name: "chars", total_size: 0x04000, fill_byte: 0x00, entries: SHOOTOUT_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: SHOOTOUTB_SPRITES,
    },
    RomRegionDesc { name: "tiles", total_size: 0x08000, fill_byte: 0x00, entries: SHOOTOUT_TILES },
    RomRegionDesc { name: "proms", total_size: 0x00220, fill_byte: 0x00, entries: SHOOTOUTB_PROMS },
];
static SHOOTOUTB_DESC: RomSetDesc = RomSetDesc {
    shortname: "shootoutb",
    parent: Some("shootout"),
    bios: None,
    description: "Shoot Out (Korean Bootleg)",
    year: "1985",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SHOOTOUT_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SHOOTOUTB_REGIONS,
};

/// All static ROM set descriptors for the `shootout` board family.
pub static ROM_SETS: &[&RomSetDesc] = &[&SHOOTOUT_DESC, &SHOOTOUTJ_DESC, &SHOOTOUTB_DESC];

// ---------------------------------------------------------------------------
// Palette & Graphics Decoding Helpers
// ---------------------------------------------------------------------------

fn build_shootout_palette(proms: &[u8]) -> Palette {
    let mut pal = Palette::new(256);
    for i in 0..256usize {
        let p = proms.get(i).copied().unwrap_or(0);
        let r = 0x21 * (p & 1) + 0x47 * ((p >> 1) & 1) + 0x97 * ((p >> 2) & 1);
        let g = 0x21 * ((p >> 3) & 1) + 0x47 * ((p >> 4) & 1) + 0x97 * ((p >> 5) & 1);
        let b = 0x52 * ((p >> 6) & 1) + 0xAD * ((p >> 7) & 1);
        pal.set_rgb(i, r, g, b);
    }
    pal
}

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

/// Rearranges `cu10.h17` (32 KiB) into MAME's `ROM_CONTINUE` tile layout (`[0, 2, 1, 3]` 8 KiB chunks).
fn unpack_shootout_tiles(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; 0x8000];
    if raw.len() < 0x8000 {
        return out;
    }
    out[0x0000..0x2000].copy_from_slice(&raw[0x0000..0x2000]);
    out[0x4000..0x6000].copy_from_slice(&raw[0x2000..0x4000]);
    out[0x2000..0x4000].copy_from_slice(&raw[0x4000..0x6000]);
    out[0x6000..0x8000].copy_from_slice(&raw[0x6000..0x8000]);
    out
}

fn decode_chars(rom: &[u8]) -> DecodedGfx {
    let planes = [0, 4];
    let xoff = [0x2000 * 8, 0x2000 * 8 + 1, 0x2000 * 8 + 2, 0x2000 * 8 + 3, 0, 1, 2, 3];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56];
    decode_gfx_count(rom, 8, 8, 0x400, &planes, &xoff, &yoff, 8 * 8)
}

fn decode_tiles(unpacked: &[u8]) -> DecodedGfx {
    let planes = [0, 4];
    let xoff = [0x4000 * 8, 0x4000 * 8 + 1, 0x4000 * 8 + 2, 0x4000 * 8 + 3, 0, 1, 2, 3];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56];
    decode_gfx_count(unpacked, 8, 8, 0x800, &planes, &xoff, &yoff, 8 * 8)
}

fn decode_sprites(rom: &[u8]) -> DecodedGfx {
    let planes = [0, 0x10000 * 8, 0x20000 * 8];
    let xoff = [128, 129, 130, 131, 132, 133, 134, 135, 0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    decode_gfx_count(rom, 16, 16, 0x800, &planes, &xoff, &yoff, 32 * 8)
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ShootoutVariant {
    /// DE-0219 US board: DECO 222 main + 6502 audio + YM2203 on audio CPU + 3 sprite bank bits.
    UsDualCpu,
    /// DE-0203 Japan board: plain 6502 main + YM2203 on main CPU + 2 sprite bank bits.
    JapanSingleCpu,
    /// Korean bootleg: DE-0203 single-CPU board with DECO 222 opcode encryption.
    KoreanBootleg,
}

struct ShootoutHw {
    desc: &'static RomSetDesc,
    variant: ShootoutVariant,

    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    chars: DecodedGfx,
    tiles: DecodedGfx,
    sprites: DecodedGfx,
    palette: Palette,

    ram_lo: [u8; 0x1000],   // 0x0000..=0x0FFF
    ram_hi: [u8; 0x07FC],   // 0x1004..=0x17FF
    spriteram: [u8; 0x200], // 0x1800..=0x19FF (US) or 0x2000..=0x21FF (JP/KR)
    textram: [u8; 0x800],   // 0x2000..=0x27FF (US) or 0x3000..=0x37FF (JP/KR)
    videoram: [u8; 0x800],  // 0x2800..=0x2FFF (US) or 0x3800..=0x3FFF (JP/KR)
    audio_ram: [u8; 0x800], // 0x0000..=0x07FF (US audio CPU)

    main_bank: u8,
    flip_screen: bool,
    sound_latch: u8,
    audio_nmi: bool,
    main_spin_cycles: u32,
    vblank: bool,
    frame_number: u64,

    ym: Ym2203,
    ym_clk_acc: u64,
    ym_buf: Vec<i16>,
    mixer: AudioMixer,
    audio_frac: u64,

    input: FrameInput,
    dsw1_base: u8,
    dsw2_base: u8,
    cpu_speed_percent: u32,
    screen: DecoScreen,
}

impl ShootoutHw {
    fn has_audio_cpu(&self) -> bool {
        self.variant == ShootoutVariant::UsDualCpu
    }

    fn sprite_bank_bits(&self) -> u32 {
        if self.variant == ShootoutVariant::UsDualCpu { 3 } else { 2 }
    }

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
        if (p1 & ArcadePad::UP) != 0 {
            v &= !0x04;
        }
        if (p1 & ArcadePad::DOWN) != 0 {
            v &= !0x08;
        }
        if (p1 & ArcadePad::BTN1) != 0 {
            v &= !0x10;
        }
        if (p1 & ArcadePad::BTN2) != 0 {
            v &= !0x20;
        }
        if (p1 & ArcadePad::START) != 0 {
            v &= !0x40;
        }
        if (p2 & ArcadePad::START) != 0 {
            v &= !0x80;
        }
        v
    }

    fn read_p2(&self) -> u8 {
        let p2 = pad_with_stick(&self.input, 1);
        let p1_raw = self.input.pads[0].0;
        let p2_raw = self.input.pads[1].0;
        // Bits 0..5 active low; bits 6 (COIN2) and 7 (COIN1) active HIGH!
        let mut v = 0x3Fu8;
        if (p2 & ArcadePad::RIGHT) != 0 {
            v &= !0x01;
        }
        if (p2 & ArcadePad::LEFT) != 0 {
            v &= !0x02;
        }
        if (p2 & ArcadePad::UP) != 0 {
            v &= !0x04;
        }
        if (p2 & ArcadePad::DOWN) != 0 {
            v &= !0x08;
        }
        if (p2 & ArcadePad::BTN1) != 0 {
            v &= !0x10;
        }
        if (p2 & ArcadePad::BTN2) != 0 {
            v &= !0x20;
        }
        if (p2_raw & ArcadePad::COIN) != 0 {
            v |= 0x40;
        }
        if (p1_raw & ArcadePad::COIN) != 0 {
            v |= 0x80;
        }
        v
    }

    fn coin_nmi_active(&self) -> bool {
        self.input.pads[0].has(ArcadePad::COIN) || self.input.pads[1].has(ArcadePad::COIN)
    }

    fn read_dsw1(&self) -> u8 {
        if self.input.dip_a != 0 { self.input.dip_a } else { self.dsw1_base }
    }

    fn read_dsw2(&self) -> u8 {
        let base = if self.input.dip_b != 0 { self.input.dip_b } else { self.dsw2_base };
        // Bit 6 = 0 (active high custom), bit 7 = active-low VBlank.
        let mut v = base & 0x3F;
        if !self.vblank {
            v |= 0x80;
        }
        v
    }

    fn main_read(&self, addr: u16) -> u8 {
        if addr >= 0x8000 {
            return self.main_rom.get(usize::from(addr - 0x8000)).copied().unwrap_or(0xFF);
        }
        if addr >= 0x4000 {
            let off =
                0x8000 + usize::from(self.main_bank & 0x0F) * 0x4000 + usize::from(addr - 0x4000);
            return self.main_rom.get(off).copied().unwrap_or(0xFF);
        }
        match addr {
            0x0000..=0x0FFF => self.ram_lo[usize::from(addr)],
            0x1000 => self.read_dsw1(),
            0x1001 => self.read_p1(),
            0x1002 => self.read_p2(),
            0x1003 => self.read_dsw2(),
            0x1004..=0x17FF => self.ram_hi[usize::from(addr - 0x1004)],
            _ => {
                if self.has_audio_cpu() {
                    match addr {
                        0x1800..=0x19FF => self.spriteram[usize::from(addr - 0x1800)],
                        0x2000..=0x27FF => self.textram[usize::from(addr - 0x2000)],
                        0x2800..=0x2FFF => self.videoram[usize::from(addr - 0x2800)],
                        _ => 0xFF,
                    }
                } else {
                    match addr {
                        0x2000..=0x21FF => self.spriteram[usize::from(addr - 0x2000)],
                        0x2800..=0x2801 => self.ym.read_port((addr & 1) as u8),
                        0x3000..=0x37FF => self.textram[usize::from(addr - 0x3000)],
                        0x3800..=0x3FFF => self.videoram[usize::from(addr - 0x3800)],
                        _ => 0xFF,
                    }
                }
            }
        }
    }

    fn main_write(&mut self, addr: u16, val: u8) {
        if addr >= 0x4000 {
            return;
        }
        match addr {
            0x0000..=0x0FFF => self.ram_lo[usize::from(addr)] = val,
            0x1004..=0x17FF => self.ram_hi[usize::from(addr - 0x1004)] = val,
            _ => {
                if self.has_audio_cpu() {
                    match addr {
                        0x1000 => self.main_bank = val & 0x0F,
                        0x1001 => self.flip_screen = (!val & 0x01) != 0,
                        0x1002 => {} // coin counter
                        0x1003 => {
                            self.sound_latch = val;
                            self.audio_nmi = true;
                            // Allow audio CPU ~200 usec to reply (fixes title screen music).
                            self.main_spin_cycles = 400;
                        }
                        0x1800..=0x19FF => self.spriteram[usize::from(addr - 0x1800)] = val,
                        0x2000..=0x27FF => self.textram[usize::from(addr - 0x2000)] = val,
                        0x2800..=0x2FFF => self.videoram[usize::from(addr - 0x2800)] = val,
                        _ => {}
                    }
                } else {
                    match addr {
                        0x1800 => {} // coin counter
                        0x2000..=0x21FF => self.spriteram[usize::from(addr - 0x2000)] = val,
                        0x2800..=0x2801 => {
                            let port = (addr & 1) as u8;
                            self.ym.write_port(port, val);
                            if port == 1 {
                                match self.ym.addr {
                                    0x0E => self.main_bank = val & 0x0F,
                                    0x0F => self.flip_screen = (!val & 0x01) != 0,
                                    _ => {}
                                }
                            }
                        }
                        0x3000..=0x37FF => self.textram[usize::from(addr - 0x3000)] = val,
                        0x3800..=0x3FFF => self.videoram[usize::from(addr - 0x3800)] = val,
                        _ => {}
                    }
                }
            }
        }
    }

    fn audio_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x07FF => self.audio_ram[usize::from(addr)],
            0x4000..=0x4001 => self.ym.read_port((addr & 1) as u8),
            0xA000 => {
                self.audio_nmi = false;
                self.sound_latch
            }
            0xC000..=0xFFFF => {
                self.audio_rom.get(usize::from(addr - 0xC000)).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn audio_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x07FF => self.audio_ram[usize::from(addr)] = val,
            0x4000..=0x4001 => self.ym.write_port((addr & 1) as u8, val),
            _ => {}
        }
    }

    fn step_ym(&mut self, ym_clks: u64, render_audio: bool) {
        self.ym_clk_acc += ym_clks;
        loop {
            let cps = u64::from(self.ym.clocks_per_sample());
            if self.ym_clk_acc < cps {
                break;
            }
            self.ym_clk_acc -= cps;
            if render_audio {
                self.ym_buf.push(half(
                    self.ym.step_sample_mixed(route(1.0, YM2203_FM), route(1.0, YM2203_SSG)),
                ));
            } else {
                self.ym.step_timers_only(1);
            }
        }
    }

    fn render_frame(&mut self) {
        self.screen.clear([0, 0, 0, 0xFF]);
        let flip = self.flip_screen;

        // 1. Background 32x32 8x8x2bpp tilemap (videoram, palette 0..63, prio 0)
        for sy in 0..SCREEN_H as i32 {
            let crt_y = sy + VIS_Y0;
            let map_y = if flip { 255 - crt_y } else { crt_y } as usize;
            let row = (map_y >> 3) & 0x1F;
            let py = map_y & 7;
            for sx in 0..SCREEN_W as i32 {
                let map_x = if flip { 255 - sx } else { sx } as usize;
                let col = (map_x >> 3) & 0x1F;
                let px = map_x & 7;
                let ti = row * 32 + col;
                let attr = self.videoram[ti + 0x400];
                let code = usize::from(self.videoram[ti]) + 256 * usize::from(attr & 7);
                let color = usize::from(attr >> 4);
                let pen = self.tiles.tile(code)[py * 8 + px];
                let pal_idx = (color << 2) + usize::from(pen);
                self.screen.set_pixel_with_prio(
                    sx as u32,
                    sy as u32,
                    self.palette.get(pal_idx),
                    0,
                    0,
                );
            }
        }

        // 2. Foreground 32x32 8x8x2bpp text layer (textram, palette 128..191, prio 1)
        for sy in 0..SCREEN_H as i32 {
            let crt_y = sy + VIS_Y0;
            let map_y = if flip { 255 - crt_y } else { crt_y } as usize;
            let row = (map_y >> 3) & 0x1F;
            let py = map_y & 7;
            for sx in 0..SCREEN_W as i32 {
                let map_x = if flip { 255 - sx } else { sx } as usize;
                let col = (map_x >> 3) & 0x1F;
                let px = map_x & 7;
                let ti = row * 32 + col;
                let attr = self.textram[ti + 0x400];
                let code = usize::from(self.textram[ti]) + 256 * usize::from(attr & 3);
                let color = usize::from(attr >> 4);
                let pen = self.chars.tile(code)[py * 8 + px];
                if pen != 0 {
                    let pal_idx = 128 + (color << 2) + usize::from(pen);
                    self.screen.set_pixel_with_prio(
                        sx as u32,
                        sy as u32,
                        self.palette.get(pal_idx),
                        1,
                        0,
                    );
                }
            }
        }

        // 3. Sprites (128 entries, backwards from index 127 down to 0)
        let flicker = (self.frame_number & 1) != 0;
        let bank_shift = self.sprite_bank_bits();
        for idx in (0..128usize).rev() {
            let base = idx * 4;
            let attr = self.spriteram[base + 1];
            if (attr & 0x01) == 0 {
                continue;
            }
            if !flicker && (attr & 0x02) != 0 {
                continue;
            }
            let behind_fg = (attr & 0x08) != 0;
            let sx = (240 - i32::from(self.spriteram[base + 2])) & 0xFF;
            let mut sy = (240 - i32::from(self.spriteram[base])) & 0xFF;
            let mut number =
                usize::from(self.spriteram[base + 3]) | ((usize::from(attr) << bank_shift) & 0x700);
            let mut fx = (attr & 0x04) != 0;
            let mut fy = false;
            if flip {
                fx = !fx;
                fy = !fy;
            }
            if (attr & 0x10) != 0 {
                number &= !1;
                sy -= 16;
                let (vx, vy) = if flip { (240 - sx, 240 - sy) } else { (sx, sy) };
                self.blit_sprite(number, fx, fy, vx, vy, behind_fg);
                number += 1;
                sy += 16;
            }
            let (vx, vy) = if flip { (240 - sx, 240 - sy) } else { (sx, sy) };
            self.blit_sprite(number, fx, fy, vx, vy, behind_fg);
        }
    }

    fn blit_sprite(&mut self, code: usize, fx: bool, fy: bool, sx: i32, sy: i32, behind_fg: bool) {
        let tile = self.sprites.tile(code);
        if tile.is_empty() {
            return;
        }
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
                if pen == 0 {
                    continue;
                }
                if behind_fg && self.screen.priority_at(screen_x as u32, screen_y as u32) != 0 {
                    continue;
                }
                self.screen.set_pixel(
                    screen_x as u32,
                    screen_y as u32,
                    self.palette.get(64 + usize::from(pen)),
                );
            }
        }
    }
}

struct MainBus<'a>(&'a mut ShootoutHw);

impl Deco16Bus for MainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.main_read(addr)
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.0.main_write(addr, val);
    }

    fn nmi(&mut self) -> bool {
        self.0.coin_nmi_active()
    }

    fn irq(&mut self) -> bool {
        if self.0.has_audio_cpu() { false } else { self.0.ym.irq() }
    }
}

struct AudioBus<'a>(&'a mut ShootoutHw);

impl Bus6502 for AudioBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.audio_read(addr)
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.0.audio_write(addr, val);
    }

    fn nmi(&mut self) -> bool {
        self.0.audio_nmi
    }

    fn irq(&mut self) -> bool {
        self.0.ym.irq()
    }
}

// ---------------------------------------------------------------------------
// Driver Struct & Trait Implementation
// ---------------------------------------------------------------------------

/// Complete Data East Shoot Out arcade board driver.
pub struct ShootoutDriver {
    main_cpu: Deco16Cpu,
    audio_cpu: Cpu6502,
    hw: ShootoutHw,
}

impl ShootoutDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let variant = match desc.shortname {
            "shootoutj" => ShootoutVariant::JapanSingleCpu,
            "shootoutb" => ShootoutVariant::KoreanBootleg,
            _ => ShootoutVariant::UsDualCpu,
        };

        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.region("audiocpu").map(ToOwned::to_owned).unwrap_or_default();
        let chars_raw = rom_set.require_region("chars")?;
        let sprites_raw = rom_set.require_region("sprites")?;
        let tiles_raw = rom_set.require_region("tiles")?;
        let proms_raw = rom_set.require_region("proms")?;

        let unpacked_tiles = unpack_shootout_tiles(tiles_raw);
        let chars = decode_chars(chars_raw);
        let tiles = decode_tiles(&unpacked_tiles);
        let sprites = decode_sprites(sprites_raw);
        let palette = build_shootout_palette(proms_raw);

        let decryptor = match variant {
            ShootoutVariant::UsDualCpu | ShootoutVariant::KoreanBootleg => {
                DecryptorConfig::deco222()
            }
            ShootoutVariant::JapanSingleCpu => DecryptorConfig::identity(),
        };

        let main_cpu = Deco16Cpu::with_config(Deco16Config::encrypted_6502(decryptor));
        let audio_cpu = Cpu6502::new(Cpu6502Variant::Nmos);

        let hw = ShootoutHw {
            desc,
            variant,
            main_rom,
            audio_rom,
            chars,
            tiles,
            sprites,
            palette,
            ram_lo: [0; 0x1000],
            ram_hi: [0; 0x07FC],
            spriteram: [0; 0x200],
            textram: [0; 0x800],
            videoram: [0; 0x800],
            audio_ram: [0; 0x800],
            main_bank: 0,
            flip_screen: false,
            sound_latch: 0,
            audio_nmi: false,
            main_spin_cycles: 0,
            vblank: false,
            frame_number: 0,
            ym: Ym2203::new(),
            ym_clk_acc: 0,
            ym_buf: Vec::with_capacity(512),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_frac: 0,
            input: FrameInput::default(),
            dsw1_base: 0,
            dsw2_base: 0,
            cpu_speed_percent: config.cpu_speed_percent,
            screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        };

        let mut driver = Self { main_cpu, audio_cpu, hw };
        driver.apply_config(config);
        driver.reset();
        Ok(driver)
    }
}

/// Instantiates a Data East Shoot Out board driver.
///
/// # Errors
/// Returns an error if required ROM regions are missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(ShootoutDriver::new(rom_set, config)?))
}

impl ArcadeDriver for ShootoutDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.hw.desc
    }

    fn hardware_summary(&self) -> String {
        match self.hw.variant {
            ShootoutVariant::UsDualCpu => {
                "DECO 222 @ 2.00 MHz + 6502 @ 1.50 MHz, YM2203, 256x240 ROT180".to_string()
            }
            ShootoutVariant::JapanSingleCpu => {
                "6502 @ 2.00 MHz, YM2203, 256x240 ROT180".to_string()
            }
            ShootoutVariant::KoreanBootleg => {
                "DECO 222 @ 2.00 MHz, YM2203, 256x240 ROT180".to_string()
            }
        }
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.cpu_speed_percent = config.cpu_speed_percent;
        // DSW1 default: 0xBF (1C/1C, demo sounds on, upright, freeze off)
        let dsw1 = 0xBFu8;
        // DSW2 default: 0x3F (3 lives, 20k/70k, easy/normal)
        let diff_bits: u8 = match config.difficulty {
            Difficulty::Easiest | Difficulty::Easy | Difficulty::Default => 0x30,
            Difficulty::Normal => 0x20,
            Difficulty::Hard => 0x10,
            Difficulty::Hardest => 0x00,
        };
        let dsw2 = 0x0F | diff_bits;
        self.hw.dsw1_base = if config.dip_a != 0 { config.dip_a } else { dsw1 };
        self.hw.dsw2_base = if config.dip_b != 0 { config.dip_b } else { dsw2 };
    }

    fn reset(&mut self) {
        self.hw.ram_lo.fill(0);
        self.hw.ram_hi.fill(0);
        self.hw.spriteram.fill(0);
        self.hw.textram.fill(0);
        self.hw.videoram.fill(0);
        self.hw.audio_ram.fill(0);
        self.hw.main_bank = 0;
        self.hw.flip_screen = false;
        self.hw.sound_latch = 0;
        self.hw.audio_nmi = false;
        self.hw.main_spin_cycles = 0;
        self.hw.vblank = false;
        self.hw.frame_number = 0;
        self.hw.ym.reset();
        self.hw.ym_clk_acc = 0;
        self.hw.ym_buf.clear();
        self.hw.mixer.reset();
        self.hw.audio_frac = 0;

        self.main_cpu.reset();
        self.audio_cpu.reset();
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.input = *input;
        self.hw.ym_buf.clear();

        let main_frame_cyc =
            scale_cycles((MAIN_HZ as f64 / REFRESH_HZ).round() as u64, self.hw.cpu_speed_percent);
        let audio_frame_cyc = (AUDIO_HZ as f64 / REFRESH_HZ).round() as u64;
        let ym_frame_clk = (YM_CLK_HZ as f64 / REFRESH_HZ).round() as u64;

        let mut main_done = 0u64;
        let mut audio_done = 0u64;
        let mut ym_done = 0u64;

        for line in 0..TOTAL_SCANLINES {
            self.hw.vblank = !(VIS_Y0 as usize..VBLANK_START_LINE).contains(&line);

            let step_idx = (line + 1) as u64;
            let main_target = (main_frame_cyc * step_idx) / (TOTAL_SCANLINES as u64);
            let audio_target = (audio_frame_cyc * step_idx) / (TOTAL_SCANLINES as u64);
            let ym_target = (ym_frame_clk * step_idx) / (TOTAL_SCANLINES as u64);

            while main_done < main_target {
                if self.hw.main_spin_cycles > 0 {
                    let avail = (main_target - main_done).min(u64::from(self.hw.main_spin_cycles));
                    self.hw.main_spin_cycles -= avail as u32;
                    main_done += avail;
                    break;
                }
                let mut bus = MainBus(&mut self.hw);
                main_done += u64::from(self.main_cpu.step(&mut bus));
            }

            self.hw.step_ym(ym_target - ym_done, render_audio);
            ym_done = ym_target;

            if self.hw.has_audio_cpu() {
                while audio_done < audio_target {
                    let before = self.audio_cpu.cycles();
                    let mut bus = AudioBus(&mut self.hw);
                    self.audio_cpu.step(&mut bus);
                    let delta = self.audio_cpu.cycles().wrapping_sub(before).max(1);
                    audio_done += delta;
                }
            }
        }

        if render_video {
            self.hw.render_frame();
        }
        self.hw.frame_number = self.hw.frame_number.wrapping_add(1);

        let out_frames =
            frame_audio_samples(self.hw.mixer.sample_rate(), REFRESH_HZ, &mut self.hw.audio_frac);
        self.hw.mixer.begin_frame(out_frames);
        if render_audio {
            self.hw.mixer.mix_resampled_mono(&self.hw.ym_buf, DOUBLE);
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
        Some(&mut self.hw.ram_lo)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SHTO", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.hw.ram_lo.state(io);
            self.hw.ram_hi.state(io);
            self.hw.spriteram.state(io);
            self.hw.textram.state(io);
            self.hw.videoram.state(io);
            self.hw.audio_ram.state(io);
            self.hw.main_bank.state(io);
            self.hw.flip_screen.state(io);
            self.hw.sound_latch.state(io);
            self.hw.audio_nmi.state(io);
            self.hw.main_spin_cycles.state(io);
            self.hw.vblank.state(io);
            self.hw.frame_number.state(io);
            self.hw.ym.state(io);
            self.hw.ym_clk_acc.state(io);
            self.hw.mixer.state(io);
            self.hw.audio_frac.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rom_sets_count_and_orientation() {
        assert_eq!(ROM_SETS.len(), 3);
        for desc in ROM_SETS {
            assert_eq!(desc.driver_id, DRIVER_ID);
            assert_eq!(desc.screen.orientation, Orientation::Rotate180);
        }
    }

    #[test]
    fn tile_unpack_swaps_middle_chunks() {
        let mut raw = vec![0u8; 0x8000];
        raw[0x0000] = 0x11;
        raw[0x2000] = 0x22;
        raw[0x4000] = 0x33;
        raw[0x6000] = 0x44;
        let out = unpack_shootout_tiles(&raw);
        assert_eq!(out[0x0000], 0x11);
        assert_eq!(out[0x4000], 0x22);
        assert_eq!(out[0x2000], 0x33);
        assert_eq!(out[0x6000], 0x44);
    }
}
