//! IGS IQ-Block / Grand Tour (`iqblock`) arcade board driver.
//!
//! Hardware summary (derived from audited MAME `mame0289` `src/mame/igs/iqblock.cpp`,
//! `BSD-3-Clause`, copyright Nicola Salmoria and Ernesto Corvi):
//! - CPU: Zilog Z80 @ 6 MHz (`12 MHz / 2`), 16-bit I/O port decoding.
//! - Interrupts: 256 scanlines @ 60 Hz; NMI pulsed every 32 scanlines (`scanline % 32 == 0`),
//!   maskable IRQ asserted every 32 scanlines (`scanline % 32 == 16`, cleared on IACK or port `0x50C0`).
//! - Protection: XOR program ROM decryption (`0x0000..0xF000`) and work RAM write mirror hooks
//!   (`0xFE26` on IQ-Block, `0xFE39` on Grand Tour).
//! - I/O: Intel 8255A PPI (`0x5080..=0x5083`) for P1/P2/Extra inputs and Port C video enable /
//!   coin counter outputs; DIP banks `SW0` (`0x5090`) and `SW1` (`0x50A0`).
//! - Audio: Yamaha YM2413 / UMC UM3567 OPLL @ 3.579545 MHz (`0x50B0..=0x50B1`), native rate
//!   `49,715.9 Hz` resampled to `44,100 Hz` via [`AudioMixer::mix_resampled_mono`].
//! - Video: `512 x 240` @ 60 Hz (`64x32` total raster, `64x30` visible), 1024-entry `xBGR_555`
//!   palette (`0x2000..=0x23FF` low / `0x2800..=0x2BFF` high), opaque `64x8` tilemap of `8x32`
//!   4bpp tiles with 64 per-column Y-scroll registers (`0x6000..=0x603F`), overlaid by a
//!   transparent-pen-0 `64x32` tilemap of `8x8` 6bpp tiles (`0x7000..=0x7FFF`).

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::levels::{YM2413, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_ym2413::Opll;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::capcom::precps_8bit::common::{YM2413_PATCHES, scale_cycles};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver family identifier for IGS IQ-Block / Grand Tour hardware.
pub const DRIVER_ID: &str = "iqblock";

/// Human-readable hardware family name shown in the registry and developer tools.
pub const FAMILY_NAME: &str = "IGS IQ-Block / Grand Tour";

const SCREEN_W: u32 = 512;
const SCREEN_H: u32 = 240;
const TOTAL_SCANLINES: u32 = 256;
const REFRESH_HZ: u64 = 60;
const Z80_CLOCK_HZ: u64 = 6_000_000;
const Z80_CYCLES_PER_FRAME: u64 = Z80_CLOCK_HZ / REFRESH_HZ; // 100_000
const YM2413_CLOCK_HZ: u64 = 3_579_545;
const SAMPLES_PER_FRAME: usize = (DEFAULT_SAMPLE_RATE / REFRESH_HZ as u32) as usize; // 735
const STICK_DEADZONE: i16 = 8_192;

const IQBLOCK_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: 60.0,
    orientation: Orientation::Horizontal,
};

// ---------------------------------------------------------------------------
// Static ROM set manifests (2 parent sets, 0 clones)
// ---------------------------------------------------------------------------

static IQBLOCK_MAINCPU: &[RomEntry] = &[RomEntry {
    name: "u7.v5",
    size: 0x10000,
    crc32: 0x811f_306e,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static IQBLOCK_BGMAPS: &[RomEntry] = &[RomEntry {
    name: "u8.6",
    size: 0x8000,
    crc32: 0x2651_bc27,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static IQBLOCK_BGTILES: &[RomEntry] = &[
    RomEntry {
        name: "u28.1",
        size: 0x20000,
        crc32: 0xec4b_64b4,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u27.2",
        size: 0x20000,
        crc32: 0x74aa_3de3,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u26.3",
        size: 0x20000,
        crc32: 0x2896_331b,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];

static IQBLOCK_FGTILES: &[RomEntry] = &[
    RomEntry {
        name: "u25.4",
        size: 0x4000,
        crc32: 0x8fc2_22af,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u24.5",
        size: 0x4000,
        crc32: 0x6105_0e1e,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static IQBLOCK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0, entries: IQBLOCK_MAINCPU },
    RomRegionDesc { name: "bgmaps", total_size: 0x8000, fill_byte: 0, entries: IQBLOCK_BGMAPS },
    RomRegionDesc { name: "bgtiles", total_size: 0x60000, fill_byte: 0, entries: IQBLOCK_BGTILES },
    RomRegionDesc { name: "fgtiles", total_size: 0x8000, fill_byte: 0, entries: IQBLOCK_FGTILES },
];

static IQBLOCK_ROM: RomSetDesc = RomSetDesc {
    shortname: "iqblock",
    parent: None,
    bios: None,
    description: "IQ-Block (V100U)",
    year: "1993",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: IQBLOCK_SCREEN,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: IQBLOCK_REGIONS,
};

static GRNDTOUR_MAINCPU: &[RomEntry] = &[RomEntry {
    name: "grand7.u7",
    size: 0x10000,
    crc32: 0x95ca_c31e,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static GRNDTOUR_BGMAPS: &[RomEntry] = &[RomEntry {
    name: "grand6.u8",
    size: 0x8000,
    crc32: 0x4c63_4b86,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static GRNDTOUR_BGTILES: &[RomEntry] = &[
    RomEntry {
        name: "grand1.u28",
        size: 0x40000,
        crc32: 0xde85_c664,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "grand2.u27",
        size: 0x40000,
        crc32: 0x8456_204e,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "grand3.u26",
        size: 0x40000,
        crc32: 0x7763_2917,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static GRNDTOUR_FGTILES: &[RomEntry] = &[
    RomEntry {
        name: "grand4.u25",
        size: 0x4000,
        crc32: 0x48d0_9746,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "grand5.u24",
        size: 0x4000,
        crc32: 0xf896_efb2,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static GRNDTOUR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0, entries: GRNDTOUR_MAINCPU },
    RomRegionDesc { name: "bgmaps", total_size: 0x8000, fill_byte: 0, entries: GRNDTOUR_BGMAPS },
    RomRegionDesc { name: "bgtiles", total_size: 0xC0000, fill_byte: 0, entries: GRNDTOUR_BGTILES },
    RomRegionDesc { name: "fgtiles", total_size: 0x8000, fill_byte: 0, entries: GRNDTOUR_FGTILES },
];

static GRNDTOUR_ROM: RomSetDesc = RomSetDesc {
    shortname: "grndtour",
    parent: None,
    bios: None,
    description: "Grand Tour (V100U)",
    year: "1993",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: IQBLOCK_SCREEN,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: GRNDTOUR_REGIONS,
};

/// All static ROM set descriptors supported by the IGS IQ-Block / Grand Tour driver.
pub static ROM_SETS: &[&RomSetDesc] = &[&IQBLOCK_ROM, &GRNDTOUR_ROM];

/// Registry constructor for the IGS IQ-Block / Grand Tour board driver.
///
/// # Errors
/// Returns an error if required ROM regions are missing or empty.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(IqblockBoard::new(rom_set, config)?))
}

// ---------------------------------------------------------------------------
// Hardware variant, decryption, and graphics decoding helpers
// ---------------------------------------------------------------------------

/// Hardware variant distinguishing `iqblock` and `grndtour` decryption, protection,
/// BG tile attribute layout, and DIP switch layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IqblockVariant {
    /// IQ-Block (`video_type = 1`, protection write at `0xFE26`).
    Iqblock,
    /// Grand Tour (`video_type = 0`, protection write at `0xFE39`).
    Grndtour,
}

impl IqblockVariant {
    #[must_use]
    fn from_shortname(name: &str) -> Self {
        match name {
            "grndtour" => Self::Grndtour,
            _ => Self::Iqblock,
        }
    }
}

/// Decrypts the `0x0000..0xF000` Z80 program ROM in-place per `iqblock.cpp`.
fn decrypt_program_rom(rom: &mut [u8], variant: IqblockVariant) {
    let limit = rom.len().min(0xF000);
    for (i, byte) in rom[..limit].iter_mut().enumerate() {
        if (i & 0x0282) != 0x0282 {
            *byte ^= 0x01;
        }
        if (i & 0x0940) == 0x0940 {
            *byte ^= 0x02;
        }
        match variant {
            IqblockVariant::Iqblock => {
                if (i & 0x0090) == 0x0010 {
                    *byte ^= 0x20;
                }
            }
            IqblockVariant::Grndtour => {
                if (i & 0x0060) == 0x0040 {
                    *byte ^= 0x20;
                }
            }
        }
    }
}

/// Expands a 5-bit color channel (`0..=31`) to 8-bit (`0..=255`).
#[inline]
const fn pal5bit(v: u8) -> u8 {
    let c = v & 0x1F;
    (c << 3) | (c >> 2)
}

/// Converts a 16-bit `xBGR_555` palette word into packed RGBA8888.
#[inline]
const fn xbgr555_to_rgba(raw: u16) -> [u8; 4] {
    let r = pal5bit((raw & 0x1F) as u8);
    let g = pal5bit(((raw >> 5) & 0x1F) as u8);
    let b = pal5bit(((raw >> 10) & 0x1F) as u8);
    [r, g, b, 0xFF]
}

/// Decodes 8x8 6bpp planar BG tiles (`tilelayout1`: `RGN_FRAC(1,3)`, planes `{8, 0}` per third).
fn decode_bg_tiles(rom: &[u8]) -> (Vec<u8>, usize) {
    let third = rom.len() / 3;
    let num_tiles = third / 16;
    if num_tiles == 0 {
        return (vec![0u8; 64], 1);
    }
    let mut out = vec![0u8; num_tiles * 64];
    for tile in 0..num_tiles {
        let base0 = tile * 16;
        let base1 = third + base0;
        let base2 = third * 2 + base0;
        let dst_tile = tile * 64;
        for y in 0..8 {
            let row_off = y * 2;
            let p0 = rom[base0 + row_off + 1]; // bit 5 (offset 8)
            let p1 = rom[base0 + row_off]; // bit 4 (offset 0)
            let p2 = rom[base1 + row_off + 1]; // bit 3 (1/3 + 8)
            let p3 = rom[base1 + row_off]; // bit 2 (1/3 + 0)
            let p4 = rom[base2 + row_off + 1]; // bit 1 (2/3 + 8)
            let p5 = rom[base2 + row_off]; // bit 0 (2/3 + 0)
            let dst_row = dst_tile + y * 8;
            for x in 0..8 {
                let shift = 7 - x;
                let pen = (((p0 >> shift) & 1) << 5)
                    | (((p1 >> shift) & 1) << 4)
                    | (((p2 >> shift) & 1) << 3)
                    | (((p3 >> shift) & 1) << 2)
                    | (((p4 >> shift) & 1) << 1)
                    | ((p5 >> shift) & 1);
                out[dst_row + x] = pen;
            }
        }
    }
    (out, num_tiles)
}

/// Decodes 8x32 4bpp planar FG tiles (`tilelayout2`: `RGN_FRAC(1,2)`, planes `{8, 0}` per half).
fn decode_fg_tiles(rom: &[u8]) -> (Vec<u8>, usize) {
    let half = rom.len() / 2;
    let num_tiles = half / 64;
    if num_tiles == 0 {
        return (vec![0u8; 256], 1);
    }
    let mut out = vec![0u8; num_tiles * 256];
    for tile in 0..num_tiles {
        let base0 = tile * 64;
        let base1 = half + base0;
        let dst_tile = tile * 256;
        for y in 0..32 {
            let row_off = y * 2;
            let p0 = rom[base0 + row_off + 1]; // bit 3 (offset 8)
            let p1 = rom[base0 + row_off]; // bit 2 (offset 0)
            let p2 = rom[base1 + row_off + 1]; // bit 1 (1/2 + 8)
            let p3 = rom[base1 + row_off]; // bit 0 (1/2 + 0)
            let dst_row = dst_tile + y * 8;
            for x in 0..8 {
                let shift = 7 - x;
                let pen = (((p0 >> shift) & 1) << 3)
                    | (((p1 >> shift) & 1) << 2)
                    | (((p2 >> shift) & 1) << 1)
                    | ((p3 >> shift) & 1);
                out[dst_row + x] = pen;
            }
        }
    }
    (out, num_tiles)
}

// ---------------------------------------------------------------------------
// Internal machine state and Z80 bus implementation
// ---------------------------------------------------------------------------

struct IqblockState {
    rom_set: &'static RomSetDesc,
    variant: IqblockVariant,
    config: DriverConfig,
    input: FrameInput,

    // Decrypted program ROM (64 KiB, 0x0000..=0xEFFF mapped) and BG map ROM (32 KiB).
    prog_rom: Vec<u8>,
    bgmaps_rom: Vec<u8>,

    // Pre-decoded planar graphics ROMs.
    bg_tiles: Vec<u8>,
    bg_tile_empty: Vec<bool>,
    bg_tile_count: usize,
    fg_tiles: Vec<u8>,
    fg_tile_count: usize,

    // Mutable board RAM and video/palette memory.
    ram: Vec<u8>,                       // 0x1000 bytes (0xF000..=0xFFFF)
    bg_vram: Vec<u8>,                   // 0x1000 bytes (I/O 0x7000..=0x7FFF)
    fg_vram: Vec<u8>,                   // 0x0200 bytes (I/O 0x6800..=0x69FF)
    fg_scroll: [u8; 64],                // I/O 0x6000..=0x603F
    palette_lo: Vec<u8>,                // 0x0400 bytes (I/O 0x2000..=0x23FF)
    palette_hi: Vec<u8>,                // 0x0400 bytes (I/O 0x2800..=0x2BFF)
    palette_rgba: Box<[[u8; 4]; 1024]>, // Cached RGBA8888 palette (1024 entries)

    // Intel 8255A PPI state and video/IRQ latches.
    video_enable: bool,
    ppi_ctrl: u8,
    ppi_port_c_out: u8,
    coin_counter: bool,
    irq_pending: bool,

    // YM2413 (UM3567) sound chip and frame-relative clock tracking.
    opll: Opll,
    ym_clock_ticks: u64,
    ym_clock_rem: u64,
    frame_z80_start: u64,
    frame_z80_cycles: u64,
    frame_ym_start: u64,
    frame_ym_cycles: u64,
}

impl IqblockState {
    fn new(rom_set: &LoadedRomSet, config: DriverConfig) -> Result<Self, String> {
        let variant = IqblockVariant::from_shortname(rom_set.desc.shortname);

        let raw_main = rom_set
            .region("maincpu")
            .ok_or_else(|| "iqblock: missing 'maincpu' ROM region".to_owned())?;
        let mut prog_rom = vec![0u8; 0x10000];
        let copy_len = raw_main.len().min(prog_rom.len());
        prog_rom[..copy_len].copy_from_slice(&raw_main[..copy_len]);
        decrypt_program_rom(&mut prog_rom, variant);

        let raw_bgmaps = rom_set
            .region("bgmaps")
            .ok_or_else(|| "iqblock: missing 'bgmaps' ROM region".to_owned())?;
        let mut bgmaps_rom = vec![0u8; 0x8000];
        let maps_len = raw_bgmaps.len().min(bgmaps_rom.len());
        bgmaps_rom[..maps_len].copy_from_slice(&raw_bgmaps[..maps_len]);

        let raw_bgtiles = rom_set
            .region("bgtiles")
            .ok_or_else(|| "iqblock: missing 'bgtiles' ROM region".to_owned())?;
        let (bg_tiles, bg_tile_count) = decode_bg_tiles(raw_bgtiles);
        let bg_tile_empty =
            bg_tiles.as_chunks::<64>().0.iter().map(|tile| tile.iter().all(|&p| p == 0)).collect();

        let raw_fgtiles = rom_set
            .region("fgtiles")
            .ok_or_else(|| "iqblock: missing 'fgtiles' ROM region".to_owned())?;
        let (fg_tiles, fg_tile_count) = decode_fg_tiles(raw_fgtiles);

        Ok(Self {
            rom_set: rom_set.desc,
            variant,
            config,
            input: FrameInput::default(),
            prog_rom,
            bgmaps_rom,
            bg_tiles,
            bg_tile_empty,
            bg_tile_count,
            fg_tiles,
            fg_tile_count,
            ram: vec![0u8; 0x1000],
            bg_vram: vec![0u8; 0x1000],
            fg_vram: vec![0u8; 0x0200],
            fg_scroll: [0u8; 64],
            palette_lo: vec![0u8; 0x0400],
            palette_hi: vec![0u8; 0x0400],
            palette_rgba: Box::new([[0, 0, 0, 0xFF]; 1024]),
            video_enable: false,
            ppi_ctrl: 0x9B, // 8255A power-on default: all ports configured as input.
            ppi_port_c_out: 0,
            coin_counter: false,
            irq_pending: false,
            opll: Opll::new(&YM2413_PATCHES),
            ym_clock_ticks: 0,
            ym_clock_rem: 0,
            frame_z80_start: 0,
            frame_z80_cycles: Z80_CYCLES_PER_FRAME,
            frame_ym_start: 0,
            frame_ym_cycles: YM2413_CLOCK_HZ / REFRESH_HZ,
        })
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        self.bg_vram.fill(0);
        self.fg_vram.fill(0);
        self.fg_scroll.fill(0);
        self.palette_lo.fill(0);
        self.palette_hi.fill(0);
        self.rebuild_palette();
        self.video_enable = false;
        self.ppi_ctrl = 0x9B;
        self.ppi_port_c_out = 0;
        self.coin_counter = false;
        self.irq_pending = false;
        self.opll = Opll::new(&YM2413_PATCHES);
        self.ym_clock_ticks = 0;
        self.ym_clock_rem = 0;
    }

    #[inline]
    fn update_palette_entry(&mut self, idx: usize) {
        let raw = u16::from(self.palette_lo[idx]) | (u16::from(self.palette_hi[idx]) << 8);
        self.palette_rgba[idx] = xbgr555_to_rgba(raw);
    }

    fn rebuild_palette(&mut self) {
        for idx in 0..1024 {
            self.update_palette_entry(idx);
        }
    }

    /// Converts a Z80 T-state inside the current frame into the monotonic YM2413 master clock.
    #[inline]
    fn ym_cycle_at(&self, z80_at: u64) -> u64 {
        let elapsed = z80_at.saturating_sub(self.frame_z80_start).min(self.frame_z80_cycles);
        let denom = self.frame_z80_cycles.max(1);
        let delta =
            ((u128::from(elapsed) * u128::from(self.frame_ym_cycles)) / u128::from(denom)) as u64;
        self.frame_ym_start.saturating_add(delta)
    }

    /// Reads active-low player joystick/buttons byte (`P1` for `player = 0`, `P2` for `player = 1`).
    fn read_player_port(&self, player: usize) -> u8 {
        let pad = self.input.pads[player];
        let axes = self.input.axes[player];
        let up = pad.has(ArcadePad::UP) || axes[1] > STICK_DEADZONE;
        let down = pad.has(ArcadePad::DOWN) || axes[1] < -STICK_DEADZONE;
        let left = pad.has(ArcadePad::LEFT) || axes[0] < -STICK_DEADZONE;
        let right = pad.has(ArcadePad::RIGHT) || axes[0] > STICK_DEADZONE;

        let mut val = 0xFFu8;
        if pad.has(ArcadePad::COIN) {
            val &= !0x01;
        }
        if pad.has(ArcadePad::START) {
            val &= !0x02;
        }
        if up {
            val &= !0x04;
        }
        if down {
            val &= !0x08;
        }
        if left {
            val &= !0x10;
        }
        if right {
            val &= !0x20;
        }
        if pad.has(ArcadePad::BTN1) {
            val &= !0x40;
        }
        if pad.has(ArcadePad::BTN2) {
            val &= !0x80;
        }
        val
    }

    /// Reads active-low `EXTRA` buttons port (P1/P2 BTN3/BTN4 on bits 0..3).
    fn read_extra_port(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut val = 0xFFu8;
        if p1.has(ArcadePad::BTN3) {
            val &= !0x01;
        }
        if p1.has(ArcadePad::BTN4) {
            val &= !0x02;
        }
        if p2.has(ArcadePad::BTN3) {
            val &= !0x04;
        }
        if p2.has(ArcadePad::BTN4) {
            val &= !0x08;
        }
        val
    }

    /// Evaluates active-low DIP switch bank `SW0` (`0x5090`).
    fn read_sw0(&self) -> u8 {
        let mut dsw = if self.input.dip_a != 0 {
            self.input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            match self.variant {
                // SW0-0&1 = 0x03, Helps = 0x0C (1), Coin A = 0x70 (1C/1C), Unused = 0x80.
                IqblockVariant::Iqblock => 0xFF,
                // Unknown = 0x03, Coinage = 0x1C (1C/1C), Attract Music ON = 0x00,
                // Free Play OFF = 0x40, Gal Images Yes = 0x80.
                IqblockVariant::Grndtour => 0xDF,
            }
        };

        match self.variant {
            IqblockVariant::Iqblock => {
                if self.config.difficulty != Difficulty::Default {
                    let bits = match self.config.difficulty {
                        Difficulty::Default => dsw & 0x03,
                        Difficulty::Easiest | Difficulty::Easy => 0x03,
                        Difficulty::Normal => 0x02,
                        Difficulty::Hard => 0x01,
                        Difficulty::Hardest => 0x00,
                    };
                    dsw = (dsw & !0x03) | bits;
                }
            }
            IqblockVariant::Grndtour => {
                if self.config.free_play {
                    dsw &= !0x40;
                }
            }
        }
        dsw
    }

    /// Evaluates active-low DIP switch bank `SW1` (`0x50A0`).
    fn read_sw1(&self) -> u8 {
        let mut dsw = if self.input.dip_b != 0 {
            self.input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            match self.variant {
                // Demo Sounds ON = 0x00 (bit 0 low), Free Play OFF = 0x02, Unused = 0x7C, Service OFF = 0x80.
                IqblockVariant::Iqblock => 0xFE,
                // Allow P2 OFF = 0x01, Level Test bits = 0x3E, Test Mode OFF = 0xC0.
                IqblockVariant::Grndtour => 0xFF,
            }
        };

        let service = self.input.service_active || self.input.pads[0].has(ArcadePad::TEST);
        match self.variant {
            IqblockVariant::Iqblock => {
                if self.config.free_play {
                    dsw &= !0x02;
                }
                if service {
                    dsw &= !0x80;
                }
            }
            IqblockVariant::Grndtour => {
                if service {
                    // Input Test mode (`0x40` in bits 7..6).
                    dsw = (dsw & !0xC0) | 0x40;
                }
            }
        }
        dsw
    }

    /// Computes effective Port C output byte combining output latch and pulled-up input halves.
    #[inline]
    fn effective_port_c_out(&self) -> u8 {
        let hi = if (self.ppi_ctrl & 0x08) != 0 { 0xF0 } else { self.ppi_port_c_out & 0xF0 };
        let lo = if (self.ppi_ctrl & 0x01) != 0 { 0x0F } else { self.ppi_port_c_out & 0x0F };
        hi | lo
    }

    /// Applies 8255A Port C output callback (`port_c_w` in `iqblock.cpp`).
    fn apply_port_c_out(&mut self) {
        let data = self.effective_port_c_out();
        self.video_enable = (data & 0x20) != 0;
        self.coin_counter = (data & 0x40) != 0;
    }

    /// Reads Intel 8255A PPI registers (`0x5080..=0x5083`).
    fn ppi_read(&self, offset: u16) -> u8 {
        match offset & 3 {
            0 => {
                if (self.ppi_ctrl & 0x10) != 0 {
                    self.read_player_port(0)
                } else {
                    0
                }
            }
            1 => {
                if (self.ppi_ctrl & 0x02) != 0 {
                    self.read_player_port(1)
                } else {
                    0
                }
            }
            2 => {
                let ext = self.read_extra_port();
                let hi = if (self.ppi_ctrl & 0x08) != 0 {
                    ext & 0xF0
                } else {
                    self.ppi_port_c_out & 0xF0
                };
                let lo = if (self.ppi_ctrl & 0x01) != 0 {
                    ext & 0x0F
                } else {
                    self.ppi_port_c_out & 0x0F
                };
                hi | lo
            }
            _ => self.ppi_ctrl,
        }
    }

    /// Writes Intel 8255A PPI registers (`0x5080..=0x5083`), supporting Mode 0 and Port C BSR.
    fn ppi_write(&mut self, offset: u16, value: u8) {
        match offset & 3 {
            0 | 1 => {}
            2 => {
                self.ppi_port_c_out = value;
                self.apply_port_c_out();
            }
            _ => {
                if (value & 0x80) != 0 {
                    self.ppi_ctrl = value;
                    self.ppi_port_c_out = 0;
                    self.apply_port_c_out();
                } else {
                    let bit = (value >> 1) & 0x07;
                    if (value & 0x01) != 0 {
                        self.ppi_port_c_out |= 1u8 << bit;
                    } else {
                        self.ppi_port_c_out &= !(1u8 << bit);
                    }
                    self.apply_port_c_out();
                }
            }
        }
    }
}

struct IqblockBus<'a>(&'a mut IqblockState);

impl Z80Bus for IqblockBus<'_> {
    #[inline]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if address < 0xF000 {
            self.0.prog_rom[usize::from(address)]
        } else {
            self.0.ram[usize::from(address - 0xF000)]
        }
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if address < 0xF000 {
            return;
        }
        match (self.0.variant, address) {
            (IqblockVariant::Iqblock, 0xFE26) => {
                self.0.ram[0xE26] = value;
                self.0.ram[0xE27] = value;
                self.0.ram[0xE1C] = value;
            }
            (IqblockVariant::Grndtour, 0xFE39) => {
                self.0.ram[0xE39] = value;
                self.0.ram[0xE3A] = value;
                self.0.ram[0xE2F] = value;
            }
            _ => {
                self.0.ram[usize::from(address - 0xF000)] = value;
            }
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port {
            0x5080..=0x5083 => self.0.ppi_read(port - 0x5080),
            0x5090 => self.0.read_sw0(),
            0x50A0 => self.0.read_sw1(),
            0x6800..=0x69FF => self.0.fg_vram[usize::from(port - 0x6800)],
            0x7000..=0x7FFF => self.0.bg_vram[usize::from(port - 0x7000)],
            0x8000..=0xFFFF => self.0.bgmaps_rom[usize::from(port - 0x8000)],
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port {
            0x2000..=0x23FF => {
                let idx = usize::from(port - 0x2000);
                self.0.palette_lo[idx] = value;
                self.0.update_palette_entry(idx);
            }
            0x2800..=0x2BFF => {
                let idx = usize::from(port - 0x2800);
                self.0.palette_hi[idx] = value;
                self.0.update_palette_entry(idx);
            }
            0x5080..=0x5083 => {
                self.0.ppi_write(port - 0x5080, value);
            }
            0x50B0 => {
                let ym_at = self.0.ym_cycle_at(at);
                self.0.opll.write_address(value, ym_at);
            }
            0x50B1 => {
                let ym_at = self.0.ym_cycle_at(at);
                self.0.opll.write_data(value, ym_at);
            }
            0x50C0 => {
                self.0.irq_pending = false;
            }
            0x6000..=0x603F => {
                self.0.fg_scroll[usize::from(port - 0x6000)] = value;
            }
            0x6800..=0x69FF => {
                self.0.fg_vram[usize::from(port - 0x6800)] = value;
            }
            0x7000..=0x7FFF => {
                self.0.bg_vram[usize::from(port - 0x7000)] = value;
            }
            _ => {}
        }
        0
    }

    #[inline]
    fn int(&mut self, _at: u64) -> bool {
        self.0.irq_pending
    }

    #[inline]
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.irq_pending { at } else { u64::MAX }
    }

    #[inline]
    fn acknowledge(&mut self, _at: u64) -> u8 {
        // Matches MAME HOLD_LINE behavior: clear IRQ on CPU interrupt acknowledge.
        self.0.irq_pending = false;
        0xFF
    }
}

// ---------------------------------------------------------------------------
// ArcadeDriver implementation
// ---------------------------------------------------------------------------

/// Complete IGS IQ-Block / Grand Tour arcade board driver.
pub struct IqblockBoard {
    cpu: Z80Cpu,
    state: IqblockState,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl IqblockBoard {
    /// Creates a new IQ-Block / Grand Tour board from a validated ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let state = IqblockState::new(rom_set, *config)?;
        let mut board = Self {
            cpu: crate::z80::power_on(),
            state,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        board.reset();
        Ok(board)
    }

    /// Renders the `512 x 240` frame when `video_enable` is active.
    fn render_frame(&mut self) {
        if !self.state.video_enable {
            return;
        }
        let rgba_pixels = self.fb.rgba_mut().as_chunks_mut::<4>().0;
        let w = SCREEN_W as usize;
        let h = SCREEN_H as usize;
        let fg_count = self.state.fg_tile_count;
        let fg_pow2 = fg_count.is_power_of_two();
        let fg_mask = fg_count - 1;
        let bg_count = self.state.bg_tile_count;
        let bg_pow2 = bg_count.is_power_of_two();
        let bg_mask = bg_count - 1;
        let is_iqblock = self.state.variant == IqblockVariant::Iqblock;
        let pal = &*self.state.palette_rgba;
        let fg_tiles = &self.state.fg_tiles;
        let bg_tiles = &self.state.bg_tiles;
        let bg_empty = &self.state.bg_tile_empty;
        let fg_vram = &self.state.fg_vram;
        let fg_scroll = &self.state.fg_scroll;
        let bg_vram = &self.state.bg_vram;

        // Pass 1: Opaque FG tilemap (64x8 tiles of 8x32 4bpp, 64 per-column Y-scroll).
        for y in 0..h {
            let dst_row = y * w;
            for (col, &scroll_y) in fg_scroll.iter().enumerate() {
                let sy = (y + usize::from(scroll_y)) & 0xFF;
                let tile_row = sy >> 5;
                let py = sy & 31;
                let entry = fg_vram[tile_row * 64 + col];
                let raw_code = usize::from(entry & 0x7F);
                let code = if fg_pow2 {
                    raw_code & fg_mask
                } else if raw_code < fg_count {
                    raw_code
                } else {
                    raw_code % fg_count
                };
                let pal_base = if (entry & 0x80) != 0 { 3 * 16 } else { 0 };
                let pal_slice = &pal[pal_base..pal_base + 16];
                let src_row = code * 256 + py * 8;
                let src_span = &fg_tiles[src_row..src_row + 8];
                let dst_span = &mut rgba_pixels[dst_row + col * 8..dst_row + col * 8 + 8];
                for (d, &pen) in dst_span.iter_mut().zip(src_span) {
                    *d = pal_slice[usize::from(pen & 0x0F)];
                }
            }
        }

        // Pass 2: Transparent-pen-0 BG tilemap (64x32 tiles of 8x8 6bpp) drawn on top.
        for tile_row in 0..30 {
            let row_base_y = tile_row * 8;
            for col in 0..64 {
                let tile_idx = tile_row * 64 + col;
                let raw =
                    u16::from(bg_vram[tile_idx]) | (u16::from(bg_vram[tile_idx + 0x800]) << 8);
                let (code, color_code) = if is_iqblock {
                    (usize::from(raw & 0x1FFF), 2 * usize::from(raw >> 13) + 1)
                } else {
                    (usize::from(raw & 0x3FFF), 4 * usize::from(raw >> 14) + 3)
                };
                let tile_num = if bg_pow2 {
                    code & bg_mask
                } else if code < bg_count {
                    code
                } else {
                    code % bg_count
                };
                if bg_empty[tile_num] {
                    continue;
                }
                let pal_base = color_code * 64;
                let pal_slice = &pal[pal_base..pal_base + 64];
                let tile_src = tile_num * 64;
                let col_x = col * 8;
                for py in 0..8 {
                    let src_row = tile_src + py * 8;
                    let src_span = &bg_tiles[src_row..src_row + 8];
                    let dst_off = (row_base_y + py) * w + col_x;
                    let dst_span = &mut rgba_pixels[dst_off..dst_off + 8];
                    for (d, &pen) in dst_span.iter_mut().zip(src_span) {
                        if pen != 0 {
                            *d = pal_slice[usize::from(pen & 0x3F)];
                        }
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for IqblockBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.state.rom_set
    }

    fn hardware_summary(&self) -> String {
        format!(
            "IGS {} ({}): Z80 @ 6 MHz, YM2413 (UM3567) @ 3.58 MHz, 8255A PPI, 512x240 @ 60 Hz",
            match self.state.variant {
                IqblockVariant::Iqblock => "IQ-Block",
                IqblockVariant::Grndtour => "Grand Tour",
            },
            self.state.rom_set.shortname
        )
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.state.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;

        let frame_z80 = scale_cycles(Z80_CYCLES_PER_FRAME, self.state.config.cpu_speed_percent);
        let z80_start = self.cpu.cycles();

        // Exact fractional YM2413 master clocks per 60 Hz frame (3_579_545 / 60 = 59_659 + 5/60).
        let ym_num = YM2413_CLOCK_HZ + self.state.ym_clock_rem;
        let ym_frame_cycles = ym_num / REFRESH_HZ;
        self.state.ym_clock_rem = ym_num % REFRESH_HZ;
        let ym_start = self.state.ym_clock_ticks;
        let ym_end = ym_start.saturating_add(ym_frame_cycles);

        self.state.frame_z80_start = z80_start;
        self.state.frame_z80_cycles = frame_z80;
        self.state.frame_ym_start = ym_start;
        self.state.frame_ym_cycles = ym_frame_cycles;

        for scanline in 0..TOTAL_SCANLINES {
            if (scanline % 32) == 0 {
                self.cpu.nmi();
            } else if (scanline % 32) == 16 {
                self.state.irq_pending = true;
            }
            let target =
                z80_start + (u64::from(scanline + 1) * frame_z80) / u64::from(TOTAL_SCANLINES);
            let mut bus = IqblockBus(&mut self.state);
            self.cpu.run(&mut bus, target);
        }

        self.state.ym_clock_ticks = ym_end;
        self.state.opll.run_to(ym_end);

        if render_audio {
            self.mixer.begin_frame(SAMPLES_PER_FRAME);
            self.mixer.mix_resampled_mono(self.state.opll.samples(), route(1.0, YM2413));
            self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            self.mixer.finish_frame(false);
        }
        self.state.opll.clear();

        if render_video {
            self.render_frame();
        }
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

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"IQBL", 1, |io, _| {
            self.cpu.state(io);
            self.state.opll.state(io);
            self.mixer.state(io);
            io.bytes(&mut self.state.ram);
            io.bytes(&mut self.state.bg_vram);
            io.bytes(&mut self.state.fg_vram);
            io.bytes(&mut self.state.fg_scroll);
            io.bytes(&mut self.state.palette_lo);
            io.bytes(&mut self.state.palette_hi);
            self.state.video_enable.state(io);
            self.state.ppi_ctrl.state(io);
            self.state.ppi_port_c_out.state(io);
            self.state.coin_counter.state(io);
            self.state.irq_pending.state(io);
            self.state.ym_clock_ticks.state(io);
            self.state.ym_clock_rem.state(io);
            if io.loading() {
                self.state.rebuild_palette();
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.ram)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use cab_rom::{EmptyRomSource, build_stored_zip, load_rom_set};

    use super::*;

    fn synthetic_rom_set(
        desc: &'static RomSetDesc,
        main_code: &[u8],
        bg_patch: Option<(usize, u8)>,
        fg_patch: Option<(usize, u8)>,
    ) -> LoadedRomSet {
        let variant = IqblockVariant::from_shortname(desc.shortname);
        let mut main = vec![0u8; 0x10000];
        if !main_code.is_empty() {
            let n = main_code.len().min(main.len());
            main[..n].copy_from_slice(&main_code[..n]);
        }
        // Pre-encrypt with the symmetric XOR so create_driver decrypts back to main_code.
        decrypt_program_rom(&mut main, variant);

        let bgmaps = vec![0u8; 0x8000];
        let mut fg0 = vec![0u8; 0x4000];
        let mut fg1 = vec![0u8; 0x4000];
        if let Some((off, val)) = fg_patch {
            if off < 0x4000 {
                fg0[off] = val;
            } else if off < 0x8000 {
                fg1[off - 0x4000] = val;
            }
        }

        let zip = match variant {
            IqblockVariant::Iqblock => {
                let mut bg0 = vec![0u8; 0x20000];
                let mut bg1 = vec![0u8; 0x20000];
                let mut bg2 = vec![0u8; 0x20000];
                if let Some((off, val)) = bg_patch {
                    if off < 0x20000 {
                        bg0[off] = val;
                    } else if off < 0x40000 {
                        bg1[off - 0x20000] = val;
                    } else if off < 0x60000 {
                        bg2[off - 0x40000] = val;
                    }
                }
                build_stored_zip(&[
                    ("u7.v5", &main),
                    ("u8.6", &bgmaps),
                    ("u28.1", &bg0),
                    ("u27.2", &bg1),
                    ("u26.3", &bg2),
                    ("u25.4", &fg0),
                    ("u24.5", &fg1),
                ])
            }
            IqblockVariant::Grndtour => {
                let mut bg0 = vec![0u8; 0x40000];
                let mut bg1 = vec![0u8; 0x40000];
                let mut bg2 = vec![0u8; 0x40000];
                if let Some((off, val)) = bg_patch {
                    if off < 0x40000 {
                        bg0[off] = val;
                    } else if off < 0x80000 {
                        bg1[off - 0x40000] = val;
                    } else if off < 0xC0000 {
                        bg2[off - 0x80000] = val;
                    }
                }
                build_stored_zip(&[
                    ("grand7.u7", &main),
                    ("grand6.u8", &bgmaps),
                    ("grand1.u28", &bg0),
                    ("grand2.u27", &bg1),
                    ("grand3.u26", &bg2),
                    ("grand4.u25", &fg0),
                    ("grand5.u24", &fg1),
                ])
            }
        };
        load_rom_set(desc, &zip, &EmptyRomSource).expect("synthetic iqblock load")
    }

    #[test]
    fn rom_catalog_has_both_parent_sets_with_valid_metadata() {
        assert_eq!(ROM_SETS.len(), 2);
        let mut names = HashSet::new();
        for &desc in ROM_SETS {
            assert!(names.insert(desc.shortname), "duplicate shortname {}", desc.shortname);
            assert_eq!(desc.driver_id, DRIVER_ID);
            assert!(desc.parent.is_none());
            assert_eq!(desc.screen.width, 512);
            assert_eq!(desc.screen.height, 240);
            assert!((desc.screen.refresh_hz - 60.0).abs() < 1e-6);
            assert_eq!(desc.regions.len(), 4);
            for reg in desc.regions {
                assert!(reg.total_size > 0);
                assert!(!reg.entries.is_empty());
                for entry in reg.entries {
                    assert!(entry.offset + entry.size <= reg.total_size);
                    assert_ne!(entry.crc32, 0);
                }
            }
        }
        assert!(names.contains("iqblock"));
        assert!(names.contains("grndtour"));
    }

    #[test]
    fn program_rom_decryption_matches_address_bit_rules_for_both_games() {
        let mut iq = vec![0u8; 0xF100];
        decrypt_program_rom(&mut iq, IqblockVariant::Iqblock);
        assert_eq!(iq[0x0000], 0x01); // (0 & 0x0282) != 0x0282
        assert_eq!(iq[0x0282], 0x00); // (0x0282 & 0x0282) == 0x0282
        assert_eq!(iq[0x0940], 0x03); // 0x01 ^ 0x02
        assert_eq!(iq[0x0010], 0x21); // 0x01 ^ 0x20
        assert_eq!(iq[0x0090], 0x01); // (0x0090 & 0x0090) != 0x0010
        assert_eq!(iq[0xF000], 0x00); // untouched above 0xF000

        let mut gt = vec![0u8; 0xF100];
        decrypt_program_rom(&mut gt, IqblockVariant::Grndtour);
        assert_eq!(gt[0x0040], 0x21); // (0x0040 & 0x0060) == 0x0040 -> ^0x20 ^0x01
        assert_eq!(gt[0x0060], 0x01); // (0x0060 & 0x0060) != 0x0040
        assert_eq!(gt[0x0940], 0x23); // 0x01 ^ 0x02 ^ 0x20
        assert_eq!(gt[0xF000], 0x00);
    }

    #[test]
    fn protection_writes_mirror_to_expected_work_ram_offsets() {
        let iq_set = synthetic_rom_set(&IQBLOCK_ROM, &[0x76], None, None);
        let mut iq_state = IqblockState::new(&iq_set, DriverConfig::default()).expect("iq state");
        {
            let mut bus = IqblockBus(&mut iq_state);
            bus.write(0xFE26, 0xA5, 0);
        }
        assert_eq!(iq_state.ram[0xE26], 0xA5);
        assert_eq!(iq_state.ram[0xE27], 0xA5);
        assert_eq!(iq_state.ram[0xE1C], 0xA5);

        let gt_set = synthetic_rom_set(&GRNDTOUR_ROM, &[0x76], None, None);
        let mut gt_state = IqblockState::new(&gt_set, DriverConfig::default()).expect("gt state");
        {
            let mut bus = IqblockBus(&mut gt_state);
            bus.write(0xFE39, 0x5A, 0);
        }
        assert_eq!(gt_state.ram[0xE39], 0x5A);
        assert_eq!(gt_state.ram[0xE3A], 0x5A);
        assert_eq!(gt_state.ram[0xE2F], 0x5A);
    }

    #[test]
    fn ppi_mode0_and_bsr_control_video_enable_and_inputs() {
        let set = synthetic_rom_set(&IQBLOCK_ROM, &[0x76], None, None);
        let mut state = IqblockState::new(&set, DriverConfig::default()).expect("state");
        state.input.pads[0] = ArcadePad(ArcadePad::COIN | ArcadePad::BTN1);
        state.input.axes[0] = [20_000, 20_000, 0, 0]; // right + up (+Y = up)

        // Mode set: PA in, PB in, PC_lo in, PC_hi out (`0x93`).
        state.ppi_write(3, 0x93);
        assert!(!state.video_enable);

        // BSR set bit 5 of Port C -> enables video.
        state.ppi_write(3, (5 << 1) | 1);
        assert!(state.video_enable);

        // BSR clear bit 5 -> disables video.
        state.ppi_write(3, 5 << 1);
        assert!(!state.video_enable);

        // Verify P1 active-low input port bits (COIN=bit0, UP=bit2, RIGHT=bit5, BTN1=bit6).
        let p1 = state.ppi_read(0);
        assert_eq!(p1 & 0x01, 0); // COIN pressed
        assert_eq!(p1 & 0x04, 0); // UP via +Y stick
        assert_eq!(p1 & 0x20, 0); // RIGHT via +X stick
        assert_eq!(p1 & 0x40, 0); // BTN1 pressed
        assert_ne!(p1 & 0x02, 0); // START not pressed
    }

    #[test]
    fn tile_decoder_and_layered_renderer_draw_fg_and_transparent_bg() {
        // FG tile 1, pixel (0, 0) -> pen 1 (second half = 0x4000, tile 1 = +64, bit 7 = 0x80).
        // BG tile 2, pixel (0, 0) -> pen 1 (third 2 = 0x40000, tile 2 = +32, bit 7 = 0x80).
        let set = synthetic_rom_set(
            &IQBLOCK_ROM,
            &[0x76],
            Some((0x40000 + 32, 0x80)),
            Some((0x4000 + 64, 0x80)),
        );

        let mut board = IqblockBoard::new(&set, &DriverConfig::default()).expect("board");
        board.state.video_enable = true;

        // Palette entry 1 (FG color 0, pen 1) = pure red (R=31 in xBGR_555 = 0x001F).
        board.state.palette_lo[1] = 0x1F;
        board.state.palette_hi[1] = 0x00;
        board.state.update_palette_entry(1);

        // Palette entry 65 (BG color 1, pen 1: iqblock color = 2*0 + 1 = 1 -> 64 + 1) = pure blue (B=31 = 0x7C00).
        board.state.palette_lo[65] = 0x00;
        board.state.palette_hi[65] = 0x7C;
        board.state.update_palette_entry(65);

        // Place FG tile 1 at (col=0, row=0) and BG tile 2 at (col=1, row=0).
        board.state.fg_vram[0] = 1;
        board.state.bg_vram[1] = 2;
        board.render_frame();

        let rgba = board.video_frame().rgba;
        // Pixel (0, 0) shows FG tile 1 pen 1 (red) because BG tile 0 is pen 0 (transparent).
        assert_eq!(&rgba[0..4], &[255, 0, 0, 255]);
        // Pixel (8, 0) shows BG tile 2 pen 1 (blue) overlaid on FG.
        assert_eq!(&rgba[8 * 4..8 * 4 + 4], &[0, 0, 255, 255]);
    }

    #[test]
    fn savestate_roundtrip_preserves_execution_determinism() {
        // Simple Z80 loop: 0x0000: NOP; JR -3 (0x18, 0xFD), NMI/IRQ return with RETN/RETI.
        let mut code = vec![0x00u8; 0x100];
        code[0x00] = 0x00; // NOP
        code[0x01] = 0x18; // JR -3
        code[0x02] = 0xFD;
        code[0x38] = 0xED; // RETI
        code[0x39] = 0x4D;
        code[0x66] = 0xED; // RETN
        code[0x67] = 0x45;

        let set = synthetic_rom_set(&IQBLOCK_ROM, &code, None, None);
        let mut board_a = IqblockBoard::new(&set, &DriverConfig::default()).expect("board_a");
        let mut board_b = IqblockBoard::new(&set, &DriverConfig::default()).expect("board_b");
        let input = FrameInput::default();

        for _ in 0..3 {
            board_a.step_frame(&input, true, true);
        }

        let mut save_io = StateIo::save();
        board_a.state(&mut save_io);
        let saved = save_io.into_bytes();

        let mut load_io = StateIo::load(saved);
        board_b.state(&mut load_io);
        assert!(load_io.failed().is_none(), "savestate load failed: {:?}", load_io.failed());

        board_a.step_frame(&input, true, true);
        board_b.step_frame(&input, true, true);

        assert_eq!(board_a.cpu.pc, board_b.cpu.pc);
        assert_eq!(board_a.cpu.cycles(), board_b.cpu.cycles());
        assert_eq!(board_a.audio_samples(), board_b.audio_samples());
        assert_eq!(board_a.video_frame().rgba, board_b.video_frame().rgba);
    }
}
