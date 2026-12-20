//! Art & Magic (`artmagic`) arcade board family driver: Ultimate Tennis, Cheese Chase,
//! and Stone Ball.
//!
//! Hardware summary (from audited MAME `mame0289`: `src/mame/misc/artmagic.h`,
//! `src/mame/misc/artmagic.cpp`, `src/mame/misc/artmagic_v.cpp`,
//! `src/devices/video/tlc34076.cpp`, all `BSD-3-Clause`):
//! - Main CPU: Motorola 68000 @ 12.5 MHz (`25 MHz / 2`), IPL 4 from TMS34010 `HSTCTLL.INTOUT`,
//!   IPL 5 for Ultimate Tennis protection timing hook.
//! - Video / Blitter CPU: TI TMS34010 @ 40 MHz (`5 MHz` state cycles), halted on reset and
//!   bootloaded by the 68000 via the host interface (`0x380000..=0x380007`), driving dual
//!   256 KiB VRAM banks (`vram0` / `vram1`), a TLC34076 6-bit 256-color RAMDAC, and a custom
//!   XOR-encrypted nibble-chained blitter (`320 x 256` @ `49.7646 Hz`).
//! - Sound: OKI MSM6295 @ `1.3333 MHz` (`40 MHz / 30`, Pin 7 Low, 2x 256 KiB banks).
//! - NVRAM: Parallel 28C16 2 KiB EEPROM (`0x240000` / `0x280000`).
//! - Security: Custom serial bit-banged protection coprocessor per game.

#![forbid(unsafe_code)]

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::levels::{MSM6295, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful, state_enum};
use forge_tms34010::{Bus as TmsBus, Tms34010, hstctl, int_bit, io_reg};

use super::dma2::{tms_begin_scanline, tms_display_params, tms_end_scanline};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Art & Magic hardware.
pub const DRIVER_ID: &str = "artmagic";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Art & Magic";

const SCREEN_W: u32 = 320;
const SCREEN_H: u32 = 256;
const TOTAL_LINES: u16 = 313;
const PIXEL_CLOCK_HZ: f64 = 40_000_000.0 / 6.0;
const REFRESH_HZ: f64 = PIXEL_CLOCK_HZ / (428.0 * 313.0); // 49.7646 Hz

const M68K_CLOCK_HZ: u64 = 12_500_000; // 25 MHz / 2
const TMS_STATE_HZ: u64 = 40_000_000 / 8; // 5 MHz state cycles
const M68K_CYCLES_PER_LINE: u64 =
    ((M68K_CLOCK_HZ as f64) / (REFRESH_HZ * TOTAL_LINES as f64)) as u64;
const TMS_CYCLES_PER_LINE: u32 = ((TMS_STATE_HZ as f64) / (REFRESH_HZ * TOTAL_LINES as f64)) as u32;

// OKI M6295 @ 40 MHz / 30, Pin 7 Low (divider 165) -> 8080.808 Hz.
const OKI_RATE_NUM: u64 = 40_000_000;
const OKI_RATE_DEN: u64 = 30 * 165;

const VRAM_BANK_WORDS: usize = 0x2_0000; // 256 KiB per bank
const SHIFTREG_WORDS: usize = 0x200; // 0x400 bytes
const EEPROM_BYTES: usize = 0x800; // 28C16 = 2 KiB

const ARTMAGIC_SCREEN: ScreenSpec = ScreenSpec {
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
// ROM Set Manifests (3 Parents + 3 Clones = 6 Sets)
// ---------------------------------------------------------------------------

static CHEESECH_MAIN: [RomEntry; 2] = [
    rom("u102", 0x00000, 0x40000, 0x1D6E_07C5, RomFlags::SKIP_1),
    rom("u101", 0x00001, 0x40000, 0x30AE_9F95, RomFlags::SKIP_1),
];
static CHEESECH_GFX: [RomEntry; 2] = [
    rom("u134", 0x00000, 0x80000, 0x354B_A4A6, RomFlags::SKIP_1),
    rom("u135", 0x00001, 0x80000, 0x9734_8681, RomFlags::SKIP_1),
];
static CHEESECH_OKI: [RomEntry; 1] = [rom("u151", 0x00000, 0x80000, 0x65D5_EBDB, RomFlags::NONE)];

static ULTENNIS_MAIN: [RomEntry; 2] = [
    rom("a+m001b1093_13b_u102.u102", 0x00000, 0x40000, 0xEC31_385E, RomFlags::SKIP_1),
    rom("a+m001b1093_12b_u101.u101", 0x00001, 0x40000, 0x08A7_F655, RomFlags::SKIP_1),
];
static ULTENNISJ_MAIN: [RomEntry; 2] = [
    rom("a+m001d0194-13c-u102-japan.u102", 0x00000, 0x40000, 0x65CE_E452, RomFlags::SKIP_1),
    rom("a+m001d0194-12c-u101-japan.u101", 0x00001, 0x40000, 0x5F4B_0CA0, RomFlags::SKIP_1),
];
static ULTENNIS_GFX: [RomEntry; 1] =
    [rom("a+m-001-01-a.ic133", 0x000000, 0x200000, 0x29D9_204D, RomFlags::NONE)];
static ULTENNIS_OKI: [RomEntry; 1] =
    [rom("a+m001b1093_14a_u151.u151", 0x00000, 0x40000, 0x4E19_CA89, RomFlags::NONE)];
static ULTENNISJ_OKI: [RomEntry; 1] =
    [rom("a+m001c1293-14a-u151.u151", 0x00000, 0x40000, 0x4E19_CA89, RomFlags::NONE)];

static STONEBAL_MAIN: [RomEntry; 2] = [
    rom("u102", 0x00000, 0x40000, 0x712F_EDA1, RomFlags::SKIP_1),
    rom("u101", 0x00001, 0x40000, 0x4F16_56A9, RomFlags::SKIP_1),
];
static STONEBAL2_MAIN: [RomEntry; 2] = [
    rom("u102.bin", 0x00000, 0x40000, 0xB3C4_F64F, RomFlags::SKIP_1),
    rom("u101.bin", 0x00001, 0x40000, 0xFE37_3F74, RomFlags::SKIP_1),
];
static STONEBAL2O_MAIN: [RomEntry; 2] = [
    rom("sb_o_2p_24-10.u102", 0x00000, 0x40000, 0xAB58_C6B2, RomFlags::SKIP_1),
    rom("sb_e_2p_24-10.u101", 0x00001, 0x40000, 0xEA96_7835, RomFlags::SKIP_1),
];
static STONEBAL_GFX: [RomEntry; 2] = [
    rom("u1600.bin", 0x000000, 0x200000, 0xD2FF_E9FF, RomFlags::NONE),
    rom("u1601.bin", 0x200000, 0x200000, 0xDBE8_93F0, RomFlags::NONE),
];
static STONEBAL_OKI: [RomEntry; 1] =
    [rom("sb_snd_9-9-94.u1801", 0x00000, 0x80000, 0xD98F_7378, RomFlags::NONE)];

static CHEESECH_REGIONS: [RomRegionDesc; 3] = [
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0, entries: &CHEESECH_MAIN },
    RomRegionDesc { name: "gfx", total_size: 0x100000, fill_byte: 0, entries: &CHEESECH_GFX },
    RomRegionDesc { name: "oki", total_size: 0x80000, fill_byte: 0, entries: &CHEESECH_OKI },
];
static ULTENNIS_REGIONS: [RomRegionDesc; 3] = [
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0, entries: &ULTENNIS_MAIN },
    RomRegionDesc { name: "gfx", total_size: 0x200000, fill_byte: 0, entries: &ULTENNIS_GFX },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0, entries: &ULTENNIS_OKI },
];
static ULTENNISJ_REGIONS: [RomRegionDesc; 3] = [
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0, entries: &ULTENNISJ_MAIN },
    RomRegionDesc { name: "gfx", total_size: 0x200000, fill_byte: 0, entries: &ULTENNIS_GFX },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0, entries: &ULTENNISJ_OKI },
];
static STONEBAL_REGIONS: [RomRegionDesc; 3] = [
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0, entries: &STONEBAL_MAIN },
    RomRegionDesc { name: "gfx", total_size: 0x400000, fill_byte: 0, entries: &STONEBAL_GFX },
    RomRegionDesc { name: "oki", total_size: 0x80000, fill_byte: 0, entries: &STONEBAL_OKI },
];
static STONEBAL2_REGIONS: [RomRegionDesc; 3] = [
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0, entries: &STONEBAL2_MAIN },
    RomRegionDesc { name: "gfx", total_size: 0x400000, fill_byte: 0, entries: &STONEBAL_GFX },
    RomRegionDesc { name: "oki", total_size: 0x80000, fill_byte: 0, entries: &STONEBAL_OKI },
];
static STONEBAL2O_REGIONS: [RomRegionDesc; 3] = [
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0, entries: &STONEBAL2O_MAIN },
    RomRegionDesc { name: "gfx", total_size: 0x400000, fill_byte: 0, entries: &STONEBAL_GFX },
    RomRegionDesc { name: "oki", total_size: 0x80000, fill_byte: 0, entries: &STONEBAL_OKI },
];

static ULTENNIS_SET: RomSetDesc = RomSetDesc {
    shortname: "ultennis",
    parent: None,
    bios: None,
    description: "Ultimate Tennis",
    manufacturer: "Art & Magic",
    year: "1993",
    driver_id: DRIVER_ID,
    screen: ARTMAGIC_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &ULTENNIS_REGIONS,
};
static ULTENNISJ_SET: RomSetDesc = RomSetDesc {
    shortname: "ultennisj",
    parent: Some("ultennis"),
    bios: None,
    description: "Ultimate Tennis (v 1.4, Japan)",
    manufacturer: "Art & Magic (Banpresto license)",
    year: "1993",
    driver_id: DRIVER_ID,
    screen: ARTMAGIC_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &ULTENNISJ_REGIONS,
};
static CHEESECH_SET: RomSetDesc = RomSetDesc {
    shortname: "cheesech",
    parent: None,
    bios: None,
    description: "Cheese Chase",
    manufacturer: "Art & Magic",
    year: "1994",
    driver_id: DRIVER_ID,
    screen: ARTMAGIC_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &CHEESECH_REGIONS,
};
static STONEBAL_SET: RomSetDesc = RomSetDesc {
    shortname: "stonebal",
    parent: None,
    bios: None,
    description: "Stone Ball (4 Players, v1-20 13/12/1994)",
    manufacturer: "Art & Magic",
    year: "1994",
    driver_id: DRIVER_ID,
    screen: ARTMAGIC_SCREEN,
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &STONEBAL_REGIONS,
};
static STONEBAL2_SET: RomSetDesc = RomSetDesc {
    shortname: "stonebal2",
    parent: Some("stonebal"),
    bios: None,
    description: "Stone Ball (2 Players, v1-20 7/11/1994)",
    manufacturer: "Art & Magic",
    year: "1994",
    driver_id: DRIVER_ID,
    screen: ARTMAGIC_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &STONEBAL2_REGIONS,
};
static STONEBAL2O_SET: RomSetDesc = RomSetDesc {
    shortname: "stonebal2o",
    parent: Some("stonebal"),
    bios: None,
    description: "Stone Ball (2 Players, v1-20 21/10/1994)",
    manufacturer: "Art & Magic",
    year: "1994",
    driver_id: DRIVER_ID,
    screen: ARTMAGIC_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &STONEBAL2O_REGIONS,
};

/// All registered Art & Magic ROM sets (3 parents + 3 clones = 6 sets).
pub static ROM_SETS: &[&RomSetDesc] =
    &[&ULTENNIS_SET, &ULTENNISJ_SET, &CHEESECH_SET, &STONEBAL_SET, &STONEBAL2_SET, &STONEBAL2O_SET];

// ---------------------------------------------------------------------------
// TLC34076 6-bit RAMDAC
// ---------------------------------------------------------------------------

/// Texas Instruments TLC34076 6-bit 256-color palette RAMDAC (`video/tlc34076.cpp`).
#[derive(Clone, Debug)]
pub struct Tlc34076 {
    local_paletteram: [[u8; 3]; 256],
    rgba: [[u8; 4]; 256],
    regs: [u8; 16],
    palettedata: [u8; 3],
    writeindex: u8,
    readindex: u8,
    dacbits: u8,
}

impl Default for Tlc34076 {
    fn default() -> Self {
        let mut s = Self {
            local_paletteram: [[0; 3]; 256],
            rgba: [[0, 0, 0, 0xFF]; 256],
            regs: [0; 16],
            palettedata: [0; 3],
            writeindex: 0,
            readindex: 0,
            dacbits: 6,
        };
        s.reset();
        s
    }
}

impl Tlc34076 {
    /// Power on.
    pub fn reset(&mut self) {
        self.local_paletteram = [[0; 3]; 256];
        self.rgba = [[0, 0, 0, 0xFF]; 256];
        self.regs = [0; 16];
        self.regs[0x02] = 0xFF; // pixel read mask
        self.regs[0x08] = 0x06; // general control
        self.regs[0x09] = 0x00;
        self.regs[0x0A] = 0x00;
        self.regs[0x0B] = 0x2D; // mux control
        self.regs[0x0C] = 0x00;
        self.regs[0x0D] = 0x00;
        self.regs[0x0E] = 0x00;
        self.palettedata = [0; 3];
        self.writeindex = 0;
        self.readindex = 0;
        self.dacbits = 6;
    }

    #[inline]
    fn expand_channel(v: u8, dacbits: u8) -> u8 {
        if dacbits == 6 {
            let v6 = v & 0x3F;
            (v6 << 2) | (v6 >> 4)
        } else {
            v
        }
    }

    fn rebuild_rgba(&mut self) {
        let mask = self.regs[0x02];
        for i in 0..256 {
            let idx = i & usize::from(mask);
            let [r, g, b] = self.local_paletteram[idx];
            self.rgba[i] = [
                Self::expand_channel(r, self.dacbits),
                Self::expand_channel(g, self.dacbits),
                Self::expand_channel(b, self.dacbits),
                0xFF,
            ];
        }
    }

    /// Reads register `offset`.
    pub fn read(&mut self, offset: usize) -> u8 {
        let reg = offset & 0x0F;
        match reg {
            0x01 => {
                if self.readindex == 0 {
                    let idx = usize::from(self.regs[0x03]);
                    self.palettedata = self.local_paletteram[idx];
                }
                let out = self.palettedata[usize::from(self.readindex)];
                self.readindex += 1;
                if self.readindex == 3 {
                    self.readindex = 0;
                    self.regs[0x03] = self.regs[0x03].wrapping_add(1);
                }
                out
            }
            0x04 => self.regs[0x04],
            _ => self.regs[reg],
        }
    }

    /// Writes register `offset`.
    pub fn write(&mut self, offset: usize, data: u8) {
        let reg = offset & 0x0F;
        let old = self.regs[reg];
        self.regs[reg] = data;
        match reg {
            0x00 => {
                self.writeindex = 0;
            }
            0x01 => {
                self.palettedata[usize::from(self.writeindex)] = data;
                self.writeindex += 1;
                if self.writeindex == 3 {
                    let idx = usize::from(self.regs[0x00]);
                    self.local_paletteram[idx] = self.palettedata;
                    let rgb = [
                        Self::expand_channel(self.palettedata[0], self.dacbits),
                        Self::expand_channel(self.palettedata[1], self.dacbits),
                        Self::expand_channel(self.palettedata[2], self.dacbits),
                        0xFF,
                    ];
                    let mask = self.regs[0x02];
                    if mask == 0xFF {
                        self.rgba[idx] = rgb;
                    } else {
                        self.rebuild_rgba();
                    }
                    self.writeindex = 0;
                    self.regs[0x00] = self.regs[0x00].wrapping_add(1);
                }
            }
            0x02 => {
                if old != data {
                    self.rebuild_rgba();
                }
            }
            0x03 => {
                self.readindex = 0;
            }
            0x08 => {
                let new_bits = if (data & 0x01) != 0 { 8 } else { 6 };
                if new_bits != self.dacbits {
                    self.dacbits = new_bits;
                    self.rebuild_rgba();
                }
            }
            0x0F => {
                // Software reset command.
                self.reset();
            }
            _ => {}
        }
    }

    /// The 256 colours as the read mask and the DAC's width give them.
    #[inline]
    #[must_use]
    pub fn colours(&self) -> &[[u8; 4]; 256] {
        &self.rgba
    }
}

impl Stateful for Tlc34076 {
    fn state(&mut self, io: &mut StateIo) {
        for entry in &mut self.local_paletteram {
            entry.state(io);
        }
        self.regs.state(io);
        self.palettedata.state(io);
        self.writeindex.state(io);
        self.readindex.state(io);
        self.dacbits.state(io);
        if io.loading() {
            self.rebuild_rgba();
        }
    }
}

// ---------------------------------------------------------------------------
// Game Variant & Board State
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ArtMagicGame {
    UltTennis,
    CheeseChase,
    StoneBall,
}

state_enum!(ArtMagicGame { UltTennis, CheeseChase, StoneBall });

/// TMS34010-side bus state (VRAM, TMS RAM, custom blitter, TLC34076 RAMDAC).
struct TmsSide {
    game: ArtMagicGame,
    gfx_words: Vec<u16>,
    vram0: Vec<u16>,
    vram1: Vec<u16>,
    shiftreg: Vec<u16>,
    tms_ram: Vec<u16>,
    tms_ram_base: u32,
    tlc: Tlc34076,
    xor_table: [u16; 16],
    blitter_data: [u16; 8],
    blitter_page: u8,
    tms_irq: bool,
    hstctll: u16,
}

impl TmsSide {
    fn new(game: ArtMagicGame, gfx_bytes: &[u8]) -> Self {
        let mut gfx_words = Vec::with_capacity(gfx_bytes.len() / 2);
        for &[lo, hi] in gfx_bytes.as_chunks::<2>().0 {
            gfx_words.push(u16::from_le_bytes([lo, hi]));
        }
        if gfx_words.is_empty() {
            gfx_words.resize(16, 0);
        }

        let mut xor_table = [0u16; 16];
        match game {
            ArtMagicGame::UltTennis | ArtMagicGame::StoneBall => {
                for (i, slot) in xor_table.iter_mut().enumerate() {
                    let mut v = 0x0462u16;
                    if (i & 1) != 0 {
                        v ^= 0x0011;
                    }
                    if (i & 2) != 0 {
                        v ^= 0x2200;
                    }
                    if (i & 4) != 0 {
                        v ^= 0x4004;
                    }
                    if (i & 8) != 0 {
                        v ^= 0x0880;
                    }
                    *slot = v;
                }
            }
            ArtMagicGame::CheeseChase => {
                for (i, slot) in xor_table.iter_mut().enumerate() {
                    let mut v = 0x0891u16;
                    if (i & 1) != 0 {
                        v ^= 0x1100;
                    }
                    if (i & 2) != 0 {
                        v ^= 0x0022;
                    }
                    if (i & 4) != 0 {
                        v ^= 0x0440;
                    }
                    if (i & 8) != 0 {
                        v ^= 0x8008;
                    }
                    *slot = v;
                }
            }
        }

        let (tms_ram_base, tms_ram_words) = match game {
            ArtMagicGame::StoneBall => (0xFFC0_0000, 0x4_0000), // 512 KiB
            ArtMagicGame::UltTennis | ArtMagicGame::CheeseChase => (0xFFE0_0000, 0x2_0000), // 256 KiB
        };

        Self {
            game,
            gfx_words,
            vram0: vec![0; VRAM_BANK_WORDS],
            vram1: vec![0; VRAM_BANK_WORDS],
            shiftreg: vec![0; SHIFTREG_WORDS],
            tms_ram: vec![0; tms_ram_words],
            tms_ram_base,
            tlc: Tlc34076::default(),
            xor_table,
            blitter_data: [0; 8],
            blitter_page: 0,
            tms_irq: false,
            hstctll: 0,
        }
    }

    fn reset(&mut self) {
        self.vram0.fill(0);
        self.vram1.fill(0);
        self.shiftreg.fill(0);
        self.tms_ram.fill(0);
        self.tlc.reset();
        self.blitter_data = [0; 8];
        self.blitter_page = 0;
        self.tms_irq = false;
        self.hstctll = 0;
    }

    fn execute_blit(&mut self) {
        let is_stoneball = self.game == ArtMagicGame::StoneBall;
        let mask_len = self.gfx_words.len().saturating_sub(1);
        let dest = if (self.blitter_page ^ 1) == 0 { &mut self.vram0 } else { &mut self.vram1 };

        let mut offset =
            ((usize::from(self.blitter_data[1] & 0xFF)) << 16) | usize::from(self.blitter_data[0]);
        let color = (self.blitter_data[1] >> 4) & 0xF0;
        let x = i32::from(self.blitter_data[2] as i16);
        let y = i32::from(self.blitter_data[3] as i16);
        let maskx = (self.blitter_data[6] & 0xFF) as u32;
        let masky = (self.blitter_data[6] >> 8) as u32;
        let w = (usize::from(self.blitter_data[7] & 0xFF) + 1) * 4;
        let h = usize::from(self.blitter_data[7] >> 8) + 1;

        let mut sy = y;
        for i in 0..h {
            if ((i & 1) != 0) || (((masky << ((i / 2) & 7)) & 0x80) == 0) {
                if (0..256).contains(&sy) {
                    let tsy = (sy as usize) * 0x200;
                    let mut sx = x;
                    let mut last: usize = 0;

                    if i == 0 {
                        last ^= usize::from(self.blitter_data[7] & 0x0001);
                        if is_stoneball {
                            last ^= usize::from((self.blitter_data[0] & 0x0020) >> 3);
                        } else {
                            last ^=
                                usize::from((self.blitter_data[0].wrapping_add(1) & 0x0040) >> 4);
                        }
                        last ^= usize::from((self.blitter_data[7] & 0x0400) >> 9);
                        last ^= usize::from((self.blitter_data[0] & 0x2000) >> 10);
                    } else {
                        let val = self.gfx_words[offset & mask_len];
                        last ^= 4;
                        last ^= usize::from((val & 0x0400) >> 8);
                        last ^= usize::from((val & 0x5000) >> 12);
                        last ^= 8;
                        last ^= usize::from((val & 0x0800) >> 8);
                        last ^= usize::from((val & 0xA000) >> 12);
                    }
                    last &= 0x0F;

                    let unencrypted = h == 1 && is_stoneball;
                    let mut j = 0usize;
                    while j < w {
                        let val = self.gfx_words[(offset + j / 4) & mask_len];
                        if sx < 508 {
                            let shift_mask = maskx << ((j / 2) & 7);

                            // Pixel 0
                            last = usize::from(
                                if unencrypted { val } else { val ^ self.xor_table[last] } & 0x0F,
                            );
                            if (shift_mask & 0x80) == 0 {
                                if last != 0 && (0..512).contains(&sx) {
                                    dest[tsy + sx as usize] = color | (last as u16);
                                }
                                sx += 1;
                            }

                            // Pixel 1
                            last = usize::from(
                                (if unencrypted { val } else { val ^ self.xor_table[last] } >> 4)
                                    & 0x0F,
                            );
                            if last != 0 && (0..512).contains(&sx) {
                                dest[tsy + sx as usize] = color | (last as u16);
                            }
                            sx += 1;

                            // Pixel 2
                            last = usize::from(
                                (if unencrypted { val } else { val ^ self.xor_table[last] } >> 8)
                                    & 0x0F,
                            );
                            if (shift_mask & 0x40) == 0 {
                                if last != 0 && (0..512).contains(&sx) {
                                    dest[tsy + sx as usize] = color | (last as u16);
                                }
                                sx += 1;
                            }

                            // Pixel 3
                            last = usize::from(
                                (if unencrypted { val } else { val ^ self.xor_table[last] } >> 12)
                                    & 0x0F,
                            );
                            if last != 0 && (0..512).contains(&sx) {
                                dest[tsy + sx as usize] = color | (last as u16);
                            }
                            sx += 1;
                        }
                        j += 4;
                    }
                }
                sy += 1;
            }
            offset = offset.wrapping_add(w / 4);
        }
    }

    fn render_scanline(
        &self,
        dst_rgba: &mut [u8],
        enabled: bool,
        rowaddr: u16,
        coladdr: u16,
        heblnk: usize,
        hsblnk: usize,
    ) {
        let pixels = dst_rgba.as_chunks_mut::<4>().0;
        let out_w = pixels.len().min(SCREEN_W as usize);
        if !enabled {
            for px in &mut pixels[..out_w] {
                *px = [0, 0, 0, 0xFF];
            }
            return;
        }

        let raw_off = (usize::from(rowaddr) << 12) & 0x7F_F000;
        let vram_bank = if raw_off < 0x20_0000 {
            Some(&self.vram0)
        } else if (0x40_0000..0x60_0000).contains(&raw_off) {
            Some(&self.vram1)
        } else {
            None
        };

        let Some(vram) = vram_bank else {
            for px in &mut pixels[..out_w] {
                *px = [0, 0, 0, 0xFF];
            }
            return;
        };

        let row_word_off = (raw_off & 0x1F_FFFF) >> 4;
        let mut col = (usize::from(coladdr) << 1) & 0x1FF;
        let active_w = hsblnk.saturating_sub(heblnk).min(out_w);

        if row_word_off + 512 <= vram.len() {
            let src = &vram[row_word_off..row_word_off + 512];
            for px in &mut pixels[..active_w] {
                let pen = usize::from(src[col] & 0xFF);
                *px = self.tlc.rgba[pen];
                col = (col + 1) & 0x1FF;
            }
        }
        for px in &mut pixels[active_w..out_w] {
            *px = [0, 0, 0, 0xFF];
        }
    }
}

impl TmsBus for TmsSide {
    #[inline]
    fn read_u16(&mut self, addr: u32) -> u16 {
        match addr {
            0x0000_0000..=0x001F_FFFF => self.vram0[(addr >> 4) as usize & (VRAM_BANK_WORDS - 1)],
            0x0040_0000..=0x005F_FFFF => {
                self.vram1[((addr - 0x0040_0000) >> 4) as usize & (VRAM_BANK_WORDS - 1)]
            }
            0x0080_0000..=0x0080_007F => 0xFFEF | (u16::from(self.blitter_page) << 4),
            0x00C0_0000..=0x00C0_00FF => {
                u16::from(self.tlc.read(((addr - 0x00C0_0000) >> 4) as usize))
            }
            a if a >= self.tms_ram_base => {
                let idx = ((a - self.tms_ram_base) >> 4) as usize;
                self.tms_ram[idx & (self.tms_ram.len() - 1)]
            }
            _ => 0,
        }
    }

    #[inline]
    fn write_u16(&mut self, addr: u32, val: u16) {
        match addr {
            0x0000_0000..=0x001F_FFFF => {
                self.vram0[(addr >> 4) as usize & (VRAM_BANK_WORDS - 1)] = val;
            }
            0x0040_0000..=0x005F_FFFF => {
                self.vram1[((addr - 0x0040_0000) >> 4) as usize & (VRAM_BANK_WORDS - 1)] = val;
            }
            0x0080_0000..=0x0080_007F => {
                let idx = ((addr - 0x0080_0000) >> 4) as usize & 7;
                self.blitter_data[idx] = val;
                if idx == 3 {
                    self.execute_blit();
                } else if idx == 4 {
                    self.blitter_page = ((val >> 1) & 1) as u8;
                }
            }
            0x00C0_0000..=0x00C0_00FF => {
                self.tlc.write(((addr - 0x00C0_0000) >> 4) as usize, (val & 0xFF) as u8);
            }
            a if a >= self.tms_ram_base => {
                let idx = ((a - self.tms_ram_base) >> 4) as usize;
                let mask = self.tms_ram.len() - 1;
                self.tms_ram[idx & mask] = val;
            }
            _ => {}
        }
    }

    fn read_io(&mut self, reg: u16) -> Option<u16> {
        if usize::from(reg) == io_reg::HSTCTLL { Some(self.hstctll) } else { None }
    }

    fn write_io(&mut self, reg: u16, val: u16) {
        if usize::from(reg) == io_reg::HSTCTLL {
            // TI TMS34010 GSP-side HSTCTLL rules:
            // GSP can modify MSGOUT (6..4), set INTOUT (bit 7 = 0x80), and clear INTIN (bit 3 = 0x08).
            let old = self.hstctll;
            let mut new_v = (old & 0xFF8F) | (val & 0x0070);
            new_v |= val & 0x0080;
            new_v &= val | !0x0008;
            self.hstctll = new_v;
            if (old & 0x0080) == 0 && (new_v & 0x0080) != 0 {
                self.tms_irq = true;
            } else if (old & 0x0080) != 0 && (new_v & 0x0080) == 0 {
                self.tms_irq = false;
            }
        }
    }

    fn shiftreg_read(&mut self, addr: u32) -> bool {
        let off = ((addr & 0x001F_FFFF) >> 4) as usize;
        let bank = if addr < 0x0020_0000 {
            Some(&self.vram0)
        } else if (0x0040_0000..0x0060_0000).contains(&addr) {
            Some(&self.vram1)
        } else {
            None
        };
        if let Some(vram) = bank {
            for (i, dst) in self.shiftreg.iter_mut().enumerate() {
                *dst = vram[(off + i) & (VRAM_BANK_WORDS - 1)];
            }
            true
        } else {
            false
        }
    }

    fn shiftreg_write(&mut self, addr: u32) -> bool {
        let off = ((addr & 0x001F_FFFF) >> 4) as usize;
        let bank = if addr < 0x0020_0000 {
            Some(&mut self.vram0)
        } else if (0x0040_0000..0x0060_0000).contains(&addr) {
            Some(&mut self.vram1)
        } else {
            None
        };
        if let Some(vram) = bank {
            for (i, &src) in self.shiftreg.iter().enumerate() {
                vram[(off + i) & (VRAM_BANK_WORDS - 1)] = src;
            }
            true
        } else {
            false
        }
    }
}

/// Serial bit-banged protection coprocessor for Art & Magic games.
#[derive(Clone, Debug)]
struct ArtMagicProt {
    game: ArtMagicGame,
    input: [u8; 16],
    output: [u8; 16],
    input_index: usize,
    output_index: usize,
    bit_index: u8,
    output_bit: u8,
    save: u16,
    rng_seq: u8,
}

impl ArtMagicProt {
    fn new(game: ArtMagicGame) -> Self {
        Self {
            game,
            input: [0; 16],
            output: [0; 16],
            input_index: 0,
            output_index: 0,
            bit_index: 0,
            output_bit: 0,
            save: 0,
            rng_seq: 0x5A,
        }
    }

    fn reset(&mut self) {
        self.input = [0; 16];
        self.output = [0; 16];
        self.input_index = 0;
        self.output_index = 0;
        self.bit_index = 0;
        self.output_bit = 0;
        self.save = 0;
        self.rng_seq = 0x5A;
    }

    fn write_bit(&mut self, bit: u8) {
        let in_i = self.input_index & 0x0F;
        let out_i = self.output_index & 0x0F;
        self.input[in_i] = (self.input[in_i] << 1) | (bit & 1);
        self.output_bit = self.output[out_i] & 1;
        self.output[out_i] >>= 1;

        self.bit_index += 1;
        if self.bit_index == 8 {
            self.input_index = (self.input_index + 1) & 0x0F;
            self.output_index = (self.output_index + 1) & 0x0F;
            self.bit_index = 0;
            self.process();
        }
    }

    fn next_det_byte(&mut self) -> u8 {
        self.rng_seq = self.rng_seq.wrapping_mul(73).wrapping_add(37);
        self.rng_seq
    }

    fn process(&mut self) {
        match self.game {
            ArtMagicGame::UltTennis => match self.input[0] {
                0x00 => {
                    self.input_index = 0;
                    self.output_index = 0;
                    self.output[0] = self.next_det_byte();
                }
                0x01 => {
                    if self.input_index == 9 {
                        let a = u16::from_le_bytes([self.input[1], self.input[2]]);
                        let b = u16::from_le_bytes([self.input[3], self.input[4]]);
                        let c = u16::from_le_bytes([self.input[5], self.input[6]]);
                        let d = u16::from_le_bytes([self.input[7], self.input[8]]);
                        let diff = a.wrapping_sub(b);
                        let prod = if (diff as i16) >= 0 {
                            ((u32::from(diff) * u32::from(c)) >> 16) as u16
                        } else {
                            let neg = diff.wrapping_neg();
                            (((u32::from(neg) * u32::from(c)) >> 16) as u16).wrapping_neg()
                        };
                        let x = prod.wrapping_add(d);
                        let [lo, hi] = x.to_le_bytes();
                        self.output[0] = lo;
                        self.output[1] = hi;
                        self.output_index = 0;
                    } else if self.input_index >= 11 {
                        self.input_index = 0;
                    }
                }
                0x02 => {
                    if self.input_index == 7 {
                        let a = u32::from(u16::from_le_bytes([self.input[1], self.input[2]]));
                        let b = u32::from(u16::from_le_bytes([self.input[3], self.input[4]]));
                        let x = a.wrapping_mul(a).wrapping_mul(b / 2);
                        let bytes = x.to_le_bytes();
                        self.output[..4].copy_from_slice(&bytes);
                        self.output_index = 0;
                    } else if self.input_index >= 11 {
                        self.input_index = 0;
                    }
                }
                0x03 => {
                    if self.input_index == 1 {
                        let [lo, hi] = self.save.to_le_bytes();
                        self.output[0] = lo;
                        self.output[1] = hi;
                        self.output_index = 0;
                    } else if self.input_index >= 3 {
                        self.input_index = 0;
                    }
                }
                0x04 => {
                    if self.input_index == 3 {
                        self.save = u16::from_le_bytes([self.input[1], self.input[2]]);
                        self.input_index = 0;
                        self.output_index = 0;
                    }
                }
                _ => {
                    self.input_index = 0;
                    self.output_index = 0;
                }
            },
            ArtMagicGame::CheeseChase => match self.input[0] {
                0x00 => {
                    self.input_index = 0;
                    self.output_index = 0;
                    self.output[0] = self.next_det_byte();
                }
                0x01 => {
                    if self.input_index == 5 {
                        let a = u16::from_le_bytes([self.input[1], self.input[2]]);
                        let b = u16::from_le_bytes([self.input[3], self.input[4]]);
                        let c: u32 = 0x4000;
                        let d: u16 = 0x00A0;
                        let diff = a.wrapping_sub(b);
                        let prod = if (diff as i16) >= 0 {
                            ((u32::from(diff) * c) >> 16) as u16
                        } else {
                            let neg = diff.wrapping_neg();
                            (((u32::from(neg) * c) >> 16) as u16).wrapping_neg()
                        };
                        let x = prod.wrapping_add(d);
                        let [lo, hi] = x.to_le_bytes();
                        self.output[0] = lo;
                        self.output[1] = hi;
                        self.output_index = 0;
                    } else if self.input_index >= 7 {
                        self.input_index = 0;
                    }
                }
                0x03 => {
                    if self.input_index == 1 {
                        let [lo, hi] = self.save.to_le_bytes();
                        self.output[0] = lo;
                        self.output[1] = hi;
                        self.output_index = 0;
                    } else if self.input_index >= 3 {
                        self.input_index = 0;
                    }
                }
                0x04 => {
                    if self.input_index == 3 {
                        self.save = u16::from_le_bytes([self.input[1], self.input[2]]);
                        self.input_index = 0;
                        self.output_index = 0;
                    }
                }
                _ => {
                    self.input_index = 0;
                    self.output_index = 0;
                }
            },
            ArtMagicGame::StoneBall => match self.input[0] {
                0x01 => {
                    if self.input_index == 9 {
                        let a = u16::from_le_bytes([self.input[1], self.input[2]]);
                        let b = u16::from_le_bytes([self.input[3], self.input[4]]);
                        let c = u16::from_le_bytes([self.input[5], self.input[6]]);
                        let d = u16::from_le_bytes([self.input[7], self.input[8]]);
                        let diff = a.wrapping_sub(b);
                        let prod = if (diff as i16) >= 0 {
                            ((u32::from(diff) * u32::from(d)) >> 16) as u16
                        } else {
                            let neg = diff.wrapping_neg();
                            (((u32::from(neg) * u32::from(d)) >> 16) as u16).wrapping_neg()
                        };
                        let x = prod.wrapping_add(c);
                        let [lo, hi] = x.to_le_bytes();
                        self.output[0] = lo;
                        self.output[1] = hi;
                        self.output_index = 0;
                    } else if self.input_index >= 11 {
                        self.input_index = 0;
                    }
                }
                0x02 => {
                    if self.input_index == 3 {
                        self.output[0] = 0xA5;
                        self.output_index = 0;
                    } else if self.input_index >= 4 {
                        self.input_index = 0;
                    }
                }
                0x03 => {
                    if self.input_index == 1 {
                        let [lo, hi] = self.save.to_le_bytes();
                        self.output[0] = lo;
                        self.output[1] = hi;
                        self.output_index = 0;
                    } else if self.input_index >= 3 {
                        self.input_index = 0;
                    }
                }
                0x04 => {
                    if self.input_index == 3 {
                        self.save = u16::from_le_bytes([self.input[1], self.input[2]]);
                        self.input_index = 0;
                        self.output_index = 0;
                    }
                }
                _ => {
                    self.input_index = 0;
                    self.output_index = 0;
                }
            },
        }
    }
}

impl Stateful for ArtMagicProt {
    fn state(&mut self, io: &mut StateIo) {
        self.game.state(io);
        self.input.state(io);
        self.output.state(io);
        let mut ii = self.input_index as u8;
        let mut oi = self.output_index as u8;
        ii.state(io);
        oi.state(io);
        self.input_index = usize::from(ii);
        self.output_index = usize::from(oi);
        self.bit_index.state(io);
        self.output_bit.state(io);
        self.save.state(io);
        self.rng_seq.state(io);
    }
}

/// Complete Art & Magic board state shared across M68K and TMS34010 buses.
struct ArtMagicHw {
    game: ArtMagicGame,
    main_rom: Vec<u8>,
    main_ram: Vec<u8>,
    eeprom: Vec<u8>,
    oki_rom: Vec<u8>,
    oki_bank: u8,
    oki: Oki6295,
    control: [u16; 2],
    prot: ArtMagicProt,
    tms: Tms34010,
    tms_side: TmsSide,
    hack_irq_until: u64,
    last_fetch_pc: u32,
    ports: [u16; 8], // 300000..30000E
}

impl ArtMagicHw {
    fn write_oki(&mut self, val: u8) {
        let bank_off = usize::from(self.oki_bank & 1) * 0x4_0000;
        let slice = if bank_off < self.oki_rom.len() {
            let end = (bank_off + 0x4_0000).min(self.oki_rom.len());
            &self.oki_rom[bank_off..end]
        } else {
            &self.oki_rom[..]
        };
        self.oki.write(val, slice);
    }

    /// Whether a GSP bit address is one of the TMS34010's on-chip I/O registers.
    const fn is_tms_io(addr: u32) -> bool {
        (addr & !0x1FF) == 0xC000_0000
    }

    /// Authentic TI TMS34010 host-side register read (`0=HSTADRL, 1=HSTADRH, 2=HSTDATA, 3=HSTCTL`).
    fn tms_host_read(&mut self, reg: usize) -> u16 {
        match reg & 3 {
            0 => self.tms.io[io_reg::HSTADRL],
            1 => self.tms.io[io_reg::HSTADRH],
            2 => {
                let addr = ((u32::from(self.tms.io[io_reg::HSTADRH]) << 16)
                    | u32::from(self.tms.io[io_reg::HSTADRL]))
                    & !0xF;
                // The host reaches the GSP's own I/O registers through its address space (MAME
                // `tms34010.cpp` host_r goes through the program space), so HSTCTLL there follows
                // the GSP-side rules.
                let val = if Self::is_tms_io(addr) {
                    self.tms.read_field(&mut self.tms_side, addr, 16, false) as u16
                } else {
                    self.tms_side.read_u16(addr)
                };
                self.tms.io[io_reg::HSTDATA] = val;
                if (self.tms.io[io_reg::HSTCTLH] & hstctl::INCR) != 0 {
                    let next = addr.wrapping_add(0x10);
                    self.tms.io[io_reg::HSTADRL] = next as u16;
                    self.tms.io[io_reg::HSTADRH] = (next >> 16) as u16;
                }
                val
            }
            _ => (self.tms.io[io_reg::HSTCTLH] & 0xFF00) | (self.tms_side.hstctll & 0x00FF),
        }
    }

    /// Authentic TI TMS34010 host-side register write (`0=HSTADRL, 1=HSTADRH, 2=HSTDATA, 3=HSTCTL`).
    fn tms_host_write(&mut self, reg: usize, data: u16, write_hi: bool, write_lo: bool) {
        match reg & 3 {
            0 => self.tms.io[io_reg::HSTADRL] = data,
            1 => self.tms.io[io_reg::HSTADRH] = data,
            2 => {
                let addr = ((u32::from(self.tms.io[io_reg::HSTADRH]) << 16)
                    | u32::from(self.tms.io[io_reg::HSTADRL]))
                    & !0xF;
                self.tms.io[io_reg::HSTDATA] = data;
                if Self::is_tms_io(addr) {
                    self.tms.write_field(&mut self.tms_side, addr, 16, u32::from(data));
                } else {
                    self.tms_side.write_u16(addr, data);
                }
                if (self.tms.io[io_reg::HSTCTLH] & hstctl::INCW) != 0 {
                    let next = addr.wrapping_add(0x10);
                    self.tms.io[io_reg::HSTADRL] = next as u16;
                    self.tms.io[io_reg::HSTADRH] = (next >> 16) as u16;
                }
            }
            _ => {
                if write_hi {
                    let old_hlt = (self.tms.io[io_reg::HSTCTLH] & hstctl::HLT) != 0;
                    let hi = data & 0xFF00;
                    self.tms.io[io_reg::HSTCTLH] = hi;
                    let new_hlt = (hi & hstctl::HLT) != 0;
                    if old_hlt && !new_hlt && self.tms.pc == 0 {
                        let lo = u32::from(self.tms_side.read_u16(0xFFFF_FFE0));
                        let hi_w = u32::from(self.tms_side.read_u16(0xFFFF_FFF0));
                        self.tms.pc = ((hi_w << 16) | lo) & !0xF;
                    }
                    if (hi & hstctl::NMI) != 0 {
                        self.tms.raise_nmi();
                    }
                }
                if write_lo {
                    // TI TMS34010 Host-side HSTCTLL rules:
                    // Host modifies MSGIN (2..0), sets INTIN (bit 3 = 0x08), clears INTOUT (bit 7 = 0x80).
                    let old = self.tms_side.hstctll;
                    let mut new_v = (old & 0xFFF8) | (data & 0x0007);
                    new_v &= data | !0x0080;
                    new_v |= data & 0x0008;
                    self.tms_side.hstctll = new_v;
                    self.tms.io[io_reg::HSTCTLL] = new_v;

                    if (old & 0x0080) != 0 && (new_v & 0x0080) == 0 {
                        self.tms_side.tms_irq = false;
                    }
                    if (old & 0x0008) == 0 && (new_v & 0x0008) != 0 {
                        self.tms.io[io_reg::INTPEND] |= int_bit::HI;
                    } else if (old & 0x0008) != 0 && (new_v & 0x0008) == 0 {
                        self.tms.io[io_reg::INTPEND] &= !int_bit::HI;
                    }
                }
            }
        }
    }

    fn read_port_word(&mut self, idx: usize, at: u64) -> u16 {
        if idx == 0
            && self.game == ArtMagicGame::UltTennis
            && (self.last_fetch_pc == 0x18C2
                || self.last_fetch_pc == 0x18C0
                || self.last_fetch_pc == 0x18E4
                || self.last_fetch_pc == 0x18E2)
        {
            // ~1 usec at 12.5 MHz = 13 M68K cycles.
            self.hack_irq_until = at.saturating_add(13);
        }
        if idx == 5 {
            // 0x30000A: bit 0 = protection serial data, bit 1 = ready (0), bits 15..2 = high.
            0xFFFC | u16::from(self.prot.output_bit & 1)
        } else {
            self.ports[idx & 7]
        }
    }
}

impl M68kBus for ArtMagicHw {
    fn fetch_word(&mut self, addr: u32, at: u64) -> u16 {
        self.last_fetch_pc = addr & 0xFF_FFFF;
        self.read_word(addr, at)
    }

    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        match self.game {
            ArtMagicGame::StoneBall => match a {
                0x00_0000..=0x07_FFFF => self.main_rom.get(a as usize).copied().unwrap_or(0xFF),
                0x20_0000..=0x27_FFFF => self.main_ram[(a - 0x20_0000) as usize],
                0x28_0000..=0x28_0FFF => {
                    if (a & 1) != 0 {
                        self.eeprom[((a - 0x28_0000) >> 1) as usize & (EEPROM_BYTES - 1)]
                    } else {
                        0xFF
                    }
                }
                0x34_0001 => self.oki.read_status(),
                0x30_0000..=0x30_000F => {
                    let w = self.read_port_word(((a - 0x30_0000) >> 1) as usize, at);
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x38_0000..=0x38_0007 => {
                    let w = self.tms_host_read(((a - 0x38_0000) >> 1) as usize);
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                _ => 0xFF,
            },
            ArtMagicGame::UltTennis | ArtMagicGame::CheeseChase => match a {
                0x00_0000..=0x07_FFFF => self.main_rom.get(a as usize).copied().unwrap_or(0xFF),
                0x22_0000..=0x23_FFFF => self.main_ram[(a - 0x22_0000) as usize],
                0x24_0000..=0x24_0FFF => {
                    if (a & 1) != 0 {
                        self.eeprom[((a - 0x24_0000) >> 1) as usize & (EEPROM_BYTES - 1)]
                    } else {
                        0xFF
                    }
                }
                0x36_0001 => self.oki.read_status(),
                0x30_0000..=0x30_000B => {
                    let w = self.read_port_word(((a - 0x30_0000) >> 1) as usize, at);
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x38_0000..=0x38_0007 => {
                    let w = self.tms_host_read(((a - 0x38_0000) >> 1) as usize);
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                _ => 0xFF,
            },
        }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0xFF_FFFE;
        match self.game {
            ArtMagicGame::StoneBall => match a {
                0x00_0000..=0x07_FFFE => {
                    let i = a as usize;
                    if i + 1 < self.main_rom.len() {
                        u16::from_be_bytes([self.main_rom[i], self.main_rom[i + 1]])
                    } else {
                        0xFFFF
                    }
                }
                0x20_0000..=0x27_FFFE => {
                    let i = (a - 0x20_0000) as usize;
                    u16::from_be_bytes([self.main_ram[i], self.main_ram[i + 1]])
                }
                0x28_0000..=0x28_0FFE => {
                    u16::from(self.eeprom[((a - 0x28_0000) >> 1) as usize & (EEPROM_BYTES - 1)])
                }
                0x30_0000..=0x30_000E => self.read_port_word(((a - 0x30_0000) >> 1) as usize, at),
                0x34_0000 => u16::from(self.oki.read_status()),
                0x38_0000..=0x38_0006 => self.tms_host_read(((a - 0x38_0000) >> 1) as usize),
                _ => 0xFFFF,
            },
            ArtMagicGame::UltTennis | ArtMagicGame::CheeseChase => match a {
                0x00_0000..=0x07_FFFE => {
                    let i = a as usize;
                    if i + 1 < self.main_rom.len() {
                        u16::from_be_bytes([self.main_rom[i], self.main_rom[i + 1]])
                    } else {
                        0xFFFF
                    }
                }
                0x22_0000..=0x23_FFFE => {
                    let i = (a - 0x22_0000) as usize;
                    u16::from_be_bytes([self.main_ram[i], self.main_ram[i + 1]])
                }
                0x24_0000..=0x24_0FFE => {
                    u16::from(self.eeprom[((a - 0x24_0000) >> 1) as usize & (EEPROM_BYTES - 1)])
                }
                0x30_0000..=0x30_000A => self.read_port_word(((a - 0x30_0000) >> 1) as usize, at),
                0x36_0000 => u16::from(self.oki.read_status()),
                0x38_0000..=0x38_0006 => self.tms_host_read(((a - 0x38_0000) >> 1) as usize),
                _ => 0xFFFF,
            },
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0xFF_FFFF;
        match self.game {
            ArtMagicGame::StoneBall => match a {
                0x20_0000..=0x27_FFFF => self.main_ram[(a - 0x20_0000) as usize] = val,
                0x28_0000..=0x28_0FFF => {
                    if (a & 1) != 0 {
                        self.eeprom[((a - 0x28_0000) >> 1) as usize & (EEPROM_BYTES - 1)] = val;
                    }
                }
                0x30_0000..=0x30_0003 => {
                    let idx = ((a - 0x30_0000) >> 1) as usize;
                    if (a & 1) == 0 {
                        self.control[idx] = (self.control[idx] & 0x00FF) | (u16::from(val) << 8);
                    } else {
                        self.control[idx] = (self.control[idx] & 0xFF00) | u16::from(val);
                    }
                    if idx == 0 && (self.control[0] & 1) == 0 {
                        self.oki_bank = ((self.control[0] >> 4) & 1) as u8;
                    }
                }
                0x30_0004..=0x30_0007 => {
                    self.prot.write_bit(((a - 0x30_0004) >> 1) as u8 & 1);
                }
                0x34_0001 => self.write_oki(val),
                0x38_0000..=0x38_0007 => {
                    let reg = ((a - 0x38_0000) >> 1) as usize;
                    if (a & 1) == 0 {
                        self.tms_host_write(reg, u16::from(val) << 8, true, false);
                    } else {
                        self.tms_host_write(reg, u16::from(val), false, true);
                    }
                }
                _ => {}
            },
            ArtMagicGame::UltTennis | ArtMagicGame::CheeseChase => match a {
                0x22_0000..=0x23_FFFF => self.main_ram[(a - 0x22_0000) as usize] = val,
                0x24_0000..=0x24_0FFF => {
                    if (a & 1) != 0 {
                        self.eeprom[((a - 0x24_0000) >> 1) as usize & (EEPROM_BYTES - 1)] = val;
                    }
                }
                0x30_0000..=0x30_0003 => {
                    let idx = ((a - 0x30_0000) >> 1) as usize;
                    if (a & 1) == 0 {
                        self.control[idx] = (self.control[idx] & 0x00FF) | (u16::from(val) << 8);
                    } else {
                        self.control[idx] = (self.control[idx] & 0xFF00) | u16::from(val);
                    }
                    if idx == 0 && (self.control[0] & 1) == 0 {
                        self.oki_bank = ((self.control[0] >> 4) & 1) as u8;
                    }
                }
                0x30_0004..=0x30_0007 => {
                    self.prot.write_bit(((a - 0x30_0004) >> 1) as u8 & 1);
                }
                0x36_0001 => self.write_oki(val),
                0x38_0000..=0x38_0007 => {
                    let reg = ((a - 0x38_0000) >> 1) as usize;
                    if (a & 1) == 0 {
                        self.tms_host_write(reg, u16::from(val) << 8, true, false);
                    } else {
                        self.tms_host_write(reg, u16::from(val), false, true);
                    }
                }
                _ => {}
            },
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0xFF_FFFE;
        match self.game {
            ArtMagicGame::StoneBall => match a {
                0x20_0000..=0x27_FFFE => {
                    let i = (a - 0x20_0000) as usize;
                    let [hi, lo] = val.to_be_bytes();
                    self.main_ram[i] = hi;
                    self.main_ram[i + 1] = lo;
                }
                0x28_0000..=0x28_0FFE => {
                    self.eeprom[((a - 0x28_0000) >> 1) as usize & (EEPROM_BYTES - 1)] = val as u8;
                }
                0x30_0000..=0x30_0002 => {
                    let idx = ((a - 0x30_0000) >> 1) as usize;
                    self.control[idx] = val;
                    if idx == 0 && (val & 1) == 0 {
                        self.oki_bank = ((val >> 4) & 1) as u8;
                    }
                }
                0x30_0004..=0x30_0006 => {
                    self.prot.write_bit(((a - 0x30_0004) >> 1) as u8 & 1);
                }
                0x34_0000 => self.write_oki(val as u8),
                0x38_0000..=0x38_0006 => {
                    self.tms_host_write(((a - 0x38_0000) >> 1) as usize, val, true, true);
                }
                _ => {}
            },
            ArtMagicGame::UltTennis | ArtMagicGame::CheeseChase => match a {
                0x22_0000..=0x23_FFFE => {
                    let i = (a - 0x22_0000) as usize;
                    let [hi, lo] = val.to_be_bytes();
                    self.main_ram[i] = hi;
                    self.main_ram[i + 1] = lo;
                }
                0x24_0000..=0x24_0FFE => {
                    self.eeprom[((a - 0x24_0000) >> 1) as usize & (EEPROM_BYTES - 1)] = val as u8;
                }
                0x30_0000..=0x30_0002 => {
                    let idx = ((a - 0x30_0000) >> 1) as usize;
                    self.control[idx] = val;
                    if idx == 0 && (val & 1) == 0 {
                        self.oki_bank = ((val >> 4) & 1) as u8;
                    }
                }
                0x30_0004..=0x30_0006 => {
                    self.prot.write_bit(((a - 0x30_0004) >> 1) as u8 & 1);
                }
                0x36_0000 => self.write_oki(val as u8),
                0x38_0000..=0x38_0006 => {
                    self.tms_host_write(((a - 0x38_0000) >> 1) as usize, val, true, true);
                }
                _ => {}
            },
        }
    }

    fn ipl(&mut self, at: u64) -> u8 {
        if at < self.hack_irq_until {
            5
        } else if self.tms_side.tms_irq {
            4
        } else {
            0
        }
    }
}

/// Art & Magic arcade driver.
pub struct ArtMagicDriver {
    rom_set: &'static RomSetDesc,
    m68k: M68kCpu,
    hw: ArtMagicHw,
    fb: Framebuffer,
    mixer: AudioMixer,
    config: DriverConfig,
    oki_acc: u64,
    oki_buf: Vec<i16>,
    audio_phase: f64,
}

impl ArtMagicDriver {
    fn encode_player(pad: ArcadePad) -> u16 {
        let mut v = 0xFF00u16;
        if pad.has(ArcadePad::UP) {
            v |= 0x0001;
        }
        if pad.has(ArcadePad::DOWN) {
            v |= 0x0002;
        }
        if pad.has(ArcadePad::LEFT) {
            v |= 0x0004;
        }
        if pad.has(ArcadePad::RIGHT) {
            v |= 0x0008;
        }
        if pad.has(ArcadePad::START) {
            v |= 0x0010;
        }
        if pad.has(ArcadePad::BTN1) {
            v |= 0x0020;
        }
        if pad.has(ArcadePad::BTN2) {
            v |= 0x0040;
        }
        if pad.has(ArcadePad::BTN3) {
            v |= 0x0080;
        }
        v
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        self.hw.ports[0] = Self::encode_player(input.pads[0]);
        self.hw.ports[1] = Self::encode_player(input.pads[1]);
        self.hw.ports[6] = Self::encode_player(input.pads[2]);
        self.hw.ports[7] = Self::encode_player(input.pads[3]);

        // Coins (active high in 300008 bits 3..0).
        let mut coins = 0xFFF0u16;
        if input.pads[0].has(ArcadePad::COIN) {
            coins |= 0x0001;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            coins |= 0x0002;
        }
        if input.pads[2].has(ArcadePad::COIN) {
            coins |= 0x0004;
        }
        if input.pads[3].has(ArcadePad::COIN) {
            coins |= 0x0008;
        }
        self.hw.ports[4] = coins;

        let service = input.service_active || input.pads[0].has(ArcadePad::TEST);
        match self.hw.game {
            ArtMagicGame::StoneBall => {
                // 300004 = SWA (bit 0 service, bit 1 free play, 2..7 coinage).
                let mut swa = 0xFFFFu16;
                if service {
                    swa &= !0x0001;
                }
                if self.config.free_play {
                    swa &= !0x0002;
                }
                // 300006 = SWB (bits 1..0 difficulty, bit 2 demo sound on=0, 3..5 time, 6 normal, 7 4P/2P).
                let diff = match self.config.difficulty {
                    Difficulty::Easiest | Difficulty::Easy => 0x0003,
                    Difficulty::Default | Difficulty::Normal => 0x0002,
                    Difficulty::Hard => 0x0001,
                    Difficulty::Hardest => 0x0000,
                };
                let swb = 0xFFF8u16 | diff;
                self.hw.ports[2] = swa;
                self.hw.ports[3] = swb;
            }
            ArtMagicGame::UltTennis => {
                // 300004 = SWB: triangular(1), 4-4(2), 1 set(4), 6 lost pts(8), demo on(0), normal(0x40).
                let diff = match self.config.difficulty {
                    Difficulty::Easiest | Difficulty::Easy => 0x00C0,
                    Difficulty::Default | Difficulty::Normal => 0x0040,
                    Difficulty::Hard => 0x0080,
                    Difficulty::Hardest => 0x0000,
                };
                self.hw.ports[2] = 0xFF0F | diff;
                let mut swa = 0xFFFFu16;
                if self.config.free_play {
                    swa &= !0x0040;
                }
                if service {
                    swa &= !0x0080;
                }
                self.hw.ports[3] = swa;
            }
            ArtMagicGame::CheeseChase => {
                let diff = match self.config.difficulty {
                    Difficulty::Easiest | Difficulty::Easy => 0x00C0,
                    Difficulty::Default | Difficulty::Normal => 0x0040,
                    Difficulty::Hard => 0x0080,
                    Difficulty::Hardest => 0x0000,
                };
                // English(0x04), 4 lives(0x18), demo on(0x00), unused(0x01).
                self.hw.ports[2] = 0xFF1D | diff;
                let mut swa = 0xFFFFu16;
                if self.config.free_play {
                    swa &= !0x0040;
                }
                if service {
                    swa &= !0x0080;
                }
                self.hw.ports[3] = swa;
            }
        }
    }
}

/// Constructs an Art & Magic driver from a loaded ROM set.
///
/// # Errors
/// Returns an error if the required `"maincpu"` region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = rom_set
        .region("maincpu")
        .ok_or_else(|| "artmagic: missing maincpu region".to_string())?
        .to_vec();
    let gfx_bytes = rom_set.region("gfx").map_or_else(Vec::new, <[u8]>::to_vec);
    let oki_rom = rom_set.region("oki").map_or_else(Vec::new, <[u8]>::to_vec);

    let game = match rom_set.desc.shortname {
        "cheesech" => ArtMagicGame::CheeseChase,
        "stonebal" | "stonebal2" | "stonebal2o" => ArtMagicGame::StoneBall,
        _ => ArtMagicGame::UltTennis,
    };

    let main_ram_len = if game == ArtMagicGame::StoneBall { 0x8_0000 } else { 0x2_0000 };

    let hw = ArtMagicHw {
        game,
        main_rom,
        main_ram: vec![0; main_ram_len],
        eeprom: vec![0xFF; EEPROM_BYTES],
        oki_rom,
        oki_bank: 0,
        oki: Oki6295::new(false), // Pin 7 LOW
        control: [0; 2],
        prot: ArtMagicProt::new(game),
        tms: Tms34010::new(),
        tms_side: TmsSide::new(game, &gfx_bytes),
        hack_irq_until: 0,
        last_fetch_pc: 0,
        ports: [0xFFFF; 8],
    };

    let mut drv = ArtMagicDriver {
        rom_set: rom_set.desc,
        m68k: M68kCpu::new(),
        hw,
        fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        config: *config,
        oki_acc: 0,
        oki_buf: Vec::with_capacity(256),
        audio_phase: 0.0,
    };
    drv.reset();
    Ok(Box::new(drv))
}

impl ArcadeDriver for ArtMagicDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        "Art & Magic: MC68000 @ 12.5 MHz, TMS34010 @ 40 MHz, Encrypted Blitter, TLC34076, OKI6295"
            .to_string()
    }

    fn reset(&mut self) {
        self.hw.main_ram.fill(0);
        self.hw.oki_bank = 0;
        self.hw.oki.reset();
        self.hw.control = [0; 2];
        self.hw.prot.reset();
        self.hw.tms_side.reset();
        self.hw.hack_irq_until = 0;
        self.hw.last_fetch_pc = 0;
        // TMS34010 starts HALTED on reset; 68000 uploads its program via host interface.
        self.hw.tms = Tms34010::new();
        self.hw.tms.io[io_reg::HSTCTLH] = hstctl::HLT;
        crate::m68k::reset(&mut self.m68k, &mut self.hw);
        self.mixer.reset();
        self.oki_acc = 0;
        self.oki_buf.clear();
        self.audio_phase = 0.0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let m68k_per_line = (M68K_CYCLES_PER_LINE * speed_pct) / 100;
        let tms_per_line = ((u64::from(TMS_CYCLES_PER_LINE) * speed_pct) / 100) as u32;

        let exact_samples = f64::from(self.mixer.sample_rate()) / REFRESH_HZ + self.audio_phase;
        let stereo_frames = exact_samples.floor() as usize;
        self.audio_phase = exact_samples - (stereo_frames as f64);

        self.oki_buf.clear();

        // Interleave M68K and TMS34010 across scanlines (6 sub-slices per line for tight host sync).
        for vcount in 0..TOTAL_LINES {
            tms_begin_scanline(&mut self.hw.tms, vcount);

            let params = tms_display_params(&self.hw.tms, 1);
            if render_video && vcount >= params.veblnk && vcount < params.vsblnk {
                let dst_y = usize::from(vcount - params.veblnk);
                if dst_y < SCREEN_H as usize {
                    let row_off = dst_y * (SCREEN_W as usize) * 4;
                    let row = &mut self.fb.rgba_mut()[row_off..row_off + (SCREEN_W as usize) * 4];
                    self.hw.tms_side.render_scanline(
                        row,
                        params.enabled,
                        params.rowaddr,
                        params.coladdr,
                        params.heblnk,
                        params.hsblnk,
                    );
                }
            }

            tms_end_scanline(&mut self.hw.tms, vcount);

            let sub_m68k = (m68k_per_line / 4).max(1);
            let sub_tms = (tms_per_line / 4).max(1);
            for _ in 0..4 {
                let target = self.m68k.cycles().saturating_add(sub_m68k);
                self.m68k.run(&mut self.hw, target);
                if !self.hw.tms.is_halted() {
                    let _ = self.hw.tms.run(&mut self.hw.tms_side, sub_tms);
                }
            }

            // Step OKI M6295 proportional to M68K cycles per scanline.
            self.oki_acc += m68k_per_line * OKI_RATE_NUM;
            let oki_den = M68K_CLOCK_HZ * OKI_RATE_DEN;
            if self.oki_acc >= oki_den {
                let bank_off = usize::from(self.hw.oki_bank & 1) * 0x4_0000;
                let end = (bank_off + 0x4_0000).min(self.hw.oki_rom.len());
                let slice = if bank_off < self.hw.oki_rom.len() {
                    &self.hw.oki_rom[bank_off..end]
                } else {
                    &self.hw.oki_rom[..]
                };
                while self.oki_acc >= oki_den {
                    self.oki_acc -= oki_den;
                    let s = self.hw.oki.step_sample(slice);
                    if render_audio {
                        self.oki_buf.push(s);
                    }
                }
            }
        }

        if render_audio {
            self.mixer.begin_frame(stereo_frames);
            let gain = match self.hw.game {
                ArtMagicGame::CheeseChase => 1.0,
                ArtMagicGame::UltTennis => 0.65,
                ArtMagicGame::StoneBall => 0.45,
            };
            if !self.oki_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.oki_buf, route(gain, MSM6295));
            }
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
        120
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.hw.eeprom)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let len = data.len().min(self.hw.eeprom.len());
        self.hw.eeprom[..len].copy_from_slice(&data[..len]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.main_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ARTM", 1, |io, _v| {
            self.m68k.state(io);
            self.hw.tms.state(io);
            self.hw.game.state(io);
            self.hw.main_ram.state(io);
            self.hw.eeprom.state(io);
            self.hw.oki_bank.state(io);
            self.hw.oki.state(io);
            self.hw.control.state(io);
            self.hw.prot.state(io);
            self.hw.hack_irq_until.state(io);
            self.hw.last_fetch_pc.state(io);
            self.hw.tms_side.vram0.state(io);
            self.hw.tms_side.vram1.state(io);
            self.hw.tms_side.shiftreg.state(io);
            self.hw.tms_side.tms_ram.state(io);
            self.hw.tms_side.tlc.state(io);
            self.hw.tms_side.blitter_data.state(io);
            self.hw.tms_side.blitter_page.state(io);
            self.hw.tms_side.tms_irq.state(io);
            self.hw.tms_side.hstctll.state(io);
            self.mixer.state(io);
            self.oki_acc.state(io);
            self.audio_phase.state(io);
            if io.loading() {
                let expected_ram =
                    if self.hw.game == ArtMagicGame::StoneBall { 0x8_0000 } else { 0x2_0000 };
                self.hw.main_ram.resize(expected_ram, 0);
                self.hw.eeprom.resize(EEPROM_BYTES, 0xFF);
                self.hw.tms_side.vram0.resize(VRAM_BANK_WORDS, 0);
                self.hw.tms_side.vram1.resize(VRAM_BANK_WORDS, 0);
                self.hw.tms_side.shiftreg.resize(SHIFTREG_WORDS, 0);
                self.oki_buf.clear();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_data_writes_reach_the_gsp_hstctll_and_set_intout() {
        let game = ArtMagicGame::StoneBall;
        let mut hw = ArtMagicHw {
            game,
            main_rom: Vec::new(),
            main_ram: vec![0; 0x8_0000],
            eeprom: vec![0; EEPROM_BYTES],
            oki_rom: Vec::new(),
            oki_bank: 0,
            oki: Oki6295::new(false),
            control: [0; 2],
            prot: ArtMagicProt::new(game),
            tms: Tms34010::new(),
            tms_side: TmsSide::new(game, &[]),
            hack_irq_until: 0,
            last_fetch_pc: 0,
            ports: [0xFFFF; 8],
        };
        // HSTADR = 0xC00000F0 (HSTCTLL), then HSTDATA = 0x0080 sets INTOUT.
        hw.tms_host_write(0, 0x00F0, true, true);
        hw.tms_host_write(1, 0xC000, true, true);
        hw.tms_host_write(2, 0x0080, true, true);
        assert_ne!(hw.tms_host_read(3) & 0x0080, 0, "host sees INTOUT in HSTCTL");
    }
}
