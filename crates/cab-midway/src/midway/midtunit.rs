//! Midway T-Unit (`midtunit`) arcade board driver.
//!
//! Supported games (5 parents + 24 clones = 29 sets):
//! - Mortal Kombat (T-Unit rev 5.0, rev 4.0, Turbo Ninja)
//! - Mortal Kombat II (rev L3.1 and 10 revisions/hacks)
//! - Judge Dredd (location test prototype)
//! - NBA Jam (rev 3.01 and 4 revisions/prototypes)
//! - NBA Jam Tournament Edition (rev 4.0 and 8 revisions/prototypes)
//!
//! Hardware summary (audited MAME `mame0289`: `src/mame/williams/midtunit.cpp`,
//! `src/mame/williams/midtunit_m.cpp`, `src/mame/williams/midtunit_v.cpp`,
//! `src/mame/shared/williamssound.cpp`, `src/mame/shared/dcs.cpp`, all `BSD-3-Clause`):
//! - Main CPU: TI TMS34010 @ 50 MHz (`6.25 MHz` state cycles), `INT1` = DMA2 done.
//! - Video: Midway T-Unit DMA2 blitter (`400 x 254` @ `54.7068 Hz`, 2 pixels/clock, 1 MiB VRAM,
//!   32768-entry xRGB555 palette; large GFX ROM banking enabled for MK II).
//! - Sound: Williams ADPCM board (MC6809E @ 2 MHz + YM2151 + OKI MSM6295 + DAC + 43-byte hidden
//!   protection RAM) for MK1/NBA Jam/NBA Jam TE/Judge Dredd, OR Midway DCS (`Dcs2k`, ADSP-2105 @
//!   10 MHz) for Mortal Kombat II.
//! - Security: Per-game GAL/PAL protection tables (MK1 LFSR table, MK Turbo deterministic counter,
//!   MK2 shift/const register, NBA Jam / NBA Jam TE 128-entry tables, Judge Dredd 5-table LUT).
//! - NVRAM: 16 KiB battery-backed CMOS RAM (`0x0140_0000..=0x0141_FFFF`).

#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful, state_enum};
use forge_tms34010::{Bus as TmsBus, Tms34010};

use super::dcs::{DCS_CLOCK_HZ, DcsBoard, DcsVariant};
use super::dma2::{
    Dma2Variant, LineTime, MidwayDma2, tms_begin_scanline, tms_display_params, tms_end_scanline,
    tms_run,
};
pub use super::midtunit_manifest::{DRIVER_ID, FAMILY_NAME, ROM_SETS};
use super::midtunit_manifest::{REFRESH_HZ, SCREEN_H, SCREEN_W};
use super::williams_sound::{SOUND_CPU_HZ, WilliamsSound, WilliamsSoundKind};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

const VIS_MIN_X: usize = 100;
const VIS_MIN_Y: u16 = 20;
const VIS_MAX_Y: u16 = 274;
const TOTAL_LINES: u16 = 289;

const TMS_CLOCK_HZ: u32 = 50_000_000;
const TMS_STATE_HZ: u32 = TMS_CLOCK_HZ / 8; // TMS34010 divides master clock by 8
const TMS_PER_LINE: u32 = LineTime::per_line(TMS_STATE_HZ, REFRESH_HZ * TOTAL_LINES as f64);
const DCS_CYCLES_PER_LINE: u32 = ((DCS_CLOCK_HZ as f64) / (REFRESH_HZ * TOTAL_LINES as f64)) as u32;
const ADPCM_CYCLES_PER_LINE: u32 =
    ((SOUND_CPU_HZ as f64) / (REFRESH_HZ * TOTAL_LINES as f64)) as u32;

const DRAM_WORDS: usize = 0x4_0000; // 512 KiB
const CMOS_BYTES: usize = 0x4000; // 16 KiB (0x0140_0000..=0x0141_FFFF bits)

// ---------------------------------------------------------------------------
// Per-game protection lookup tables (audited MAME `midtunit_m.cpp`)
// ---------------------------------------------------------------------------

static MK_PROT_VALUES: [u8; 57] = [
    0x13, 0x27, 0x0F, 0x1F, 0x3E, 0x3D, 0x3B, 0x37, 0x2E, 0x1C, 0x38, 0x31, 0x22, 0x05, 0x0A, 0x15,
    0x2B, 0x16, 0x2D, 0x1A, 0x34, 0x28, 0x10, 0x21, 0x03, 0x06, 0x0C, 0x19, 0x32, 0x24, 0x09, 0x13,
    0x27, 0x0F, 0x1F, 0x3E, 0x3D, 0x3B, 0x37, 0x2E, 0x1C, 0x38, 0x31, 0x22, 0x05, 0x0A, 0x15, 0x2B,
    0x16, 0x2D, 0x1A, 0x34, 0x28, 0x10, 0x21, 0x03, 0xFF,
];

static NBAJAM_PROT_VALUES: [u32; 128] = [
    0x2128_3B3B,
    0x2439_383B,
    0x3128_3B3B,
    0x302B_3938,
    0x3128_3B3B,
    0x302B_3938,
    0x232F_2F2F,
    0x2638_3B3B,
    0x2128_3B3B,
    0x2439_383B,
    0x312A_1224,
    0x302B_1120,
    0x312A_1224,
    0x302B_1120,
    0x232D_283B,
    0x2638_3B3B,
    0x2B3B_3B3B,
    0x2E2E_2E2E,
    0x3938_3B1B,
    0x383B_3B1B,
    0x3B3B_3B1B,
    0x3A3A_3A1A,
    0x2B3B_3B3B,
    0x2E2E_2E2E,
    0x2B39_383B,
    0x2E2E_2E2E,
    0x393A_1A18,
    0x383B_1B1B,
    0x3B3B_1B1B,
    0x3A3A_1A18,
    0x2B39_383B,
    0x2E2E_2E2E,
    0x0120_2B3B,
    0x0431_283B,
    0x1120_2B3B,
    0x1021_283B,
    0x1120_2B3B,
    0x1021_283B,
    0x0327_3B3B,
    0x0630_2B39,
    0x0930_2B39,
    0x0C23_2F2F,
    0x1932_2E06,
    0x1831_2A12,
    0x1932_2E06,
    0x1831_2A12,
    0x0B31_283B,
    0x0E26_383B,
    0x0327_3B3B,
    0x0630_2B39,
    0x1120_2B3B,
    0x1021_283B,
    0x1327_3938,
    0x1224_3938,
    0x0327_3B3B,
    0x0630_2B39,
    0x0B31_283B,
    0x0E26_383B,
    0x1932_2E06,
    0x1831_2A12,
    0x1B33_2F05,
    0x1A30_2B11,
    0x0B31_283B,
    0x0E26_383B,
    0x2128_3B3B,
    0x2439_383B,
    0x3128_3B3B,
    0x302B_3938,
    0x3128_3B3B,
    0x302B_3938,
    0x232F_2F2F,
    0x2638_3B3B,
    0x2128_3B3B,
    0x2439_383B,
    0x312A_1224,
    0x302B_1120,
    0x312A_1224,
    0x302B_1120,
    0x232D_283B,
    0x2638_3B3B,
    0x2B3B_3B3B,
    0x2E2E_2E2E,
    0x3938_3B1B,
    0x383B_3B1B,
    0x3B3B_3B1B,
    0x3A3A_3A1A,
    0x2B3B_3B3B,
    0x2E2E_2E2E,
    0x2B39_383B,
    0x2E2E_2E2E,
    0x393A_1A18,
    0x383B_1B1B,
    0x3B3B_1B1B,
    0x3A3A_1A18,
    0x2B39_383B,
    0x2E2E_2E2E,
    0x0120_2B3B,
    0x0431_283B,
    0x1120_2B3B,
    0x1021_283B,
    0x1120_2B3B,
    0x1021_283B,
    0x0327_3B3B,
    0x0630_2B39,
    0x0930_2B39,
    0x0C23_2F2F,
    0x1932_2E06,
    0x1831_2A12,
    0x1932_2E06,
    0x1831_2A12,
    0x0B31_283B,
    0x0E26_383B,
    0x0327_3B3B,
    0x0630_2B39,
    0x1120_2B3B,
    0x1021_283B,
    0x1327_3938,
    0x1224_3938,
    0x0327_3B3B,
    0x0630_2B39,
    0x0B31_283B,
    0x0E26_383B,
    0x1932_2E06,
    0x1831_2A12,
    0x1B33_2F05,
    0x1A30_2B11,
    0x0B31_283B,
    0x0E26_383B,
];

static NBAJAMTE_PROT_VALUES: [u32; 128] = [
    0x0000_0000,
    0x0408_1020,
    0x0810_2000,
    0x0C18_3122,
    0x1020_0000,
    0x1428_1020,
    0x1831_2204,
    0x1C39_3326,
    0x2000_0001,
    0x2408_1021,
    0x2810_2000,
    0x2C18_3122,
    0x3020_0001,
    0x3428_1021,
    0x3831_2204,
    0x3C39_3326,
    0x0000_0102,
    0x0408_1122,
    0x0810_2102,
    0x0C18_3122,
    0x1020_0000,
    0x1428_1020,
    0x1831_2204,
    0x1C39_3326,
    0x2000_0103,
    0x2408_1123,
    0x2810_2102,
    0x2C18_3122,
    0x3020_0001,
    0x3428_1021,
    0x3831_2204,
    0x3C39_3326,
    0x0001_0204,
    0x0409_1224,
    0x0811_2204,
    0x0C19_3326,
    0x1021_0204,
    0x1429_1224,
    0x1831_2204,
    0x1C39_3326,
    0x2000_0001,
    0x2408_1021,
    0x2810_2000,
    0x2C18_3122,
    0x3020_0001,
    0x3428_1021,
    0x3831_2204,
    0x3C39_3326,
    0x0001_0306,
    0x0409_1326,
    0x0811_2306,
    0x0C19_3326,
    0x1021_0204,
    0x1429_1224,
    0x1831_2204,
    0x1C39_3326,
    0x2000_0103,
    0x2408_1123,
    0x2810_2102,
    0x2C18_3122,
    0x3020_0001,
    0x3428_1021,
    0x3831_2204,
    0x3C39_3326,
    0x0000_0000,
    0x0120_1028,
    0x0221_3018,
    0x0301_2030,
    0x0422_3138,
    0x0502_2110,
    0x0603_0120,
    0x0723_1108,
    0x0804_2231,
    0x0924_3219,
    0x0A25_1229,
    0x0B05_0201,
    0x0C26_1309,
    0x0D06_0321,
    0x0E07_2311,
    0x0F27_3339,
    0x1008_0422,
    0x1128_140A,
    0x1229_343A,
    0x1309_2412,
    0x142A_351A,
    0x150A_2532,
    0x160B_0502,
    0x172B_152A,
    0x180C_2613,
    0x192C_363B,
    0x1A2D_160B,
    0x1B0D_0623,
    0x1C2E_172B,
    0x1D0E_0703,
    0x1E0F_2733,
    0x1F2F_371B,
    0x2010_0804,
    0x2130_182C,
    0x2231_381C,
    0x2311_2834,
    0x2432_393C,
    0x2512_2914,
    0x2613_0924,
    0x2733_190C,
    0x2814_2A35,
    0x2934_3A1D,
    0x2A35_1A2D,
    0x2B15_0A05,
    0x2C36_1B0D,
    0x2D16_0B25,
    0x2E17_2B15,
    0x2F37_3B3D,
    0x3018_0C26,
    0x3138_1C0E,
    0x3239_3C3E,
    0x3319_2C16,
    0x343A_3D1E,
    0x351A_2D36,
    0x361B_0D06,
    0x373B_1D2E,
    0x381C_2E17,
    0x393C_3E3F,
    0x3A3D_1E0F,
    0x3B1D_0E27,
    0x3C3E_1F2F,
    0x3D1E_0F07,
    0x3E1F_2F37,
    0x3F3F_3F1F,
];

static JDREDD_PROT_10740: [u8; 46] = [
    0x14, 0x2A, 0x15, 0x0A, 0x25, 0x32, 0x39, 0x1C, 0x2E, 0x37, 0x3B, 0x1D, 0x2E, 0x37, 0x1B, 0x0D,
    0x26, 0x33, 0x39, 0x3C, 0x1E, 0x2F, 0x37, 0x3B, 0x3D, 0x3E, 0x3F, 0x1F, 0x2F, 0x17, 0x0B, 0x25,
    0x32, 0x19, 0x0C, 0x26, 0x33, 0x19, 0x2C, 0x16, 0x2B, 0x15, 0x0A, 0x05, 0x22, 0x00,
];
static JDREDD_PROT_13240: [u8; 1] = [0x28];
static JDREDD_PROT_76540: [u8; 2] = [0x04, 0x08];
static JDREDD_PROT_77760: [u8; 91] = [
    0x14, 0x2A, 0x14, 0x2A, 0x35, 0x2A, 0x35, 0x1A, 0x35, 0x1A, 0x2D, 0x1A, 0x2D, 0x36, 0x2D, 0x36,
    0x1B, 0x36, 0x1B, 0x36, 0x2C, 0x36, 0x2C, 0x18, 0x2C, 0x18, 0x31, 0x18, 0x31, 0x22, 0x31, 0x22,
    0x04, 0x22, 0x04, 0x08, 0x04, 0x08, 0x10, 0x08, 0x10, 0x20, 0x10, 0x20, 0x00, 0x20, 0x00, 0x00,
    0x00, 0x00, 0x01, 0x00, 0x01, 0x02, 0x01, 0x02, 0x05, 0x02, 0x05, 0x0B, 0x05, 0x0B, 0x16, 0x0B,
    0x16, 0x2C, 0x16, 0x2C, 0x18, 0x2C, 0x18, 0x31, 0x18, 0x31, 0x22, 0x31, 0x22, 0x04, 0x22, 0x04,
    0x08, 0x04, 0x08, 0x10, 0x08, 0x10, 0x20, 0x10, 0x20, 0x00, 0x00,
];
static JDREDD_PROT_80020: [u8; 16] = [
    0x3A, 0x1D, 0x2E, 0x37, 0x00, 0x00, 0x2C, 0x1C, 0x39, 0x33, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

/// Per-game T-Unit board configuration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TunitVariant {
    Mk,
    MkTurbo,
    Mk2,
    Jdredd,
    NbaJam,
    NbaJamTe,
}

state_enum!(TunitVariant { Mk, MkTurbo, Mk2, Jdredd, NbaJam, NbaJamTe });

impl TunitVariant {
    fn from_shortname(name: &str) -> Self {
        if name == "mktturbo" {
            Self::MkTurbo
        } else if name.starts_with("mk2") {
            Self::Mk2
        } else if name == "jdreddp" {
            Self::Jdredd
        } else if name.starts_with("nbajamte") {
            Self::NbaJamTe
        } else if name.starts_with("nbajam") {
            Self::NbaJam
        } else {
            Self::Mk
        }
    }

    const fn uses_dcs(self) -> bool {
        matches!(self, Self::Mk2)
    }

    const fn hidden_ram_start(self) -> Option<u16> {
        match self {
            Self::Mk | Self::MkTurbo => Some(0xFB9C),
            Self::NbaJam => Some(0xFBAA),
            Self::NbaJamTe => Some(0xFBEC),
            Self::Jdredd => Some(0xFBCF),
            Self::Mk2 => None,
        }
    }

    /// Default DIP switch word (`0x0160_0030`) matching MAME defaults.
    const fn default_dsw(self) -> u16 {
        match self {
            Self::Mk | Self::MkTurbo => 0xFE7D,
            Self::Mk2 => 0xFC7D,
            Self::Jdredd => 0x5CFD,
            Self::NbaJam | Self::NbaJamTe => 0x7FFD,
        }
    }
}

/// Active T-Unit sound subsystem (either Williams ADPCM or Midway DCS 2K).
enum TunitSound {
    Adpcm(Box<WilliamsSound>),
    Dcs(Box<DcsBoard>),
}

/// T-Unit board state split from the TMS34010 CPU for clean bus borrows.
struct TunitHw {
    variant: TunitVariant,
    rom: Vec<u16>,
    gfxrom: Vec<u8>,
    dram: Vec<u16>,
    cmos: Vec<u8>,
    cmos_write_enable: bool,
    video: MidwayDma2,
    sound: TunitSound,
    fake_sound_state: u16,
    mk_prot_index: u8,
    mk_turbo_counter: u16,
    mk2_prot_data: u16,
    nbajam_prot_queue: [u16; 5],
    nbajam_prot_index: u8,
    jdredd_prot_table: u8,
    jdredd_prot_index: u8,
    in0: u16,
    in1: u16,
    in2: u16,
    dsw: u16,
    dma_irq_dirty: bool,
    /// Remaining DCS cycles available in the current scanline for inline host-write catchup.
    dcs_line_rem: u32,
    /// Whether the current frame is collecting audio samples.
    dcs_collect_audio: bool,
}

impl TunitHw {
    fn new(variant: TunitVariant, main_rom: &[u8], gfxrom: Vec<u8>, sound: TunitSound) -> Self {
        let mut rom = vec![0xFFFFu16; 0x8_0000];
        for (dst, &[lo, hi]) in rom.iter_mut().zip(main_rom.as_chunks::<2>().0) {
            *dst = u16::from_le_bytes([lo, hi]);
        }
        Self {
            variant,
            rom,
            gfxrom,
            dram: vec![0u16; DRAM_WORDS],
            cmos: vec![0u8; CMOS_BYTES],
            cmos_write_enable: false,
            video: MidwayDma2::new(Dma2Variant::TUnit, variant.uses_dcs(), TMS_STATE_HZ),
            sound,
            fake_sound_state: 0,
            mk_prot_index: 0,
            mk_turbo_counter: 0x1357,
            mk2_prot_data: 0,
            nbajam_prot_queue: [0; 5],
            nbajam_prot_index: 0,
            jdredd_prot_table: 0,
            jdredd_prot_index: 0,
            in0: 0xFFFF,
            in1: 0xFFFF,
            in2: 0xFFFF,
            dsw: variant.default_dsw(),
            dma_irq_dirty: false,
            dcs_line_rem: 0,
            dcs_collect_audio: false,
        }
    }

    fn reset(&mut self) {
        self.dram.fill(0);
        self.cmos_write_enable = false;
        self.video.reset();
        match &mut self.sound {
            TunitSound::Adpcm(s) => {
                s.reset();
                s.reset_write(true);
                s.reset_write(false);
            }
            TunitSound::Dcs(d) => {
                d.reset_w(false);
                d.reset_w(true);
            }
        }
        self.fake_sound_state = 0;
        self.mk_prot_index = 0;
        self.mk_turbo_counter = 0x1357;
        self.mk2_prot_data = 0;
        self.nbajam_prot_queue = [0; 5];
        self.nbajam_prot_index = 0;
        self.jdredd_prot_table = 0;
        self.jdredd_prot_index = 0;
        self.dma_irq_dirty = false;
    }

    #[inline]
    fn read_cmos(&self, word_idx: usize) -> u16 {
        let off = word_idx * 2;
        if off + 1 < self.cmos.len() {
            u16::from_le_bytes([self.cmos[off], self.cmos[off + 1]])
        } else {
            0
        }
    }

    #[inline]
    fn write_cmos(&mut self, word_idx: usize, val: u16) {
        let off = word_idx * 2;
        if off + 1 < self.cmos.len() {
            let bytes = val.to_le_bytes();
            self.cmos[off] = bytes[0];
            self.cmos[off + 1] = bytes[1];
        }
    }

    fn mk_prot_r(&mut self) -> u16 {
        if usize::from(self.mk_prot_index) >= MK_PROT_VALUES.len() {
            self.mk_prot_index = 0;
        }
        let res = u16::from(MK_PROT_VALUES[usize::from(self.mk_prot_index)]) << 9;
        self.mk_prot_index = self.mk_prot_index.wrapping_add(1);
        res
    }

    fn mk_prot_w(&mut self, data: u16) {
        let first_val = ((data >> 9) & 0x3F) as u8;
        if let Some(pos) = MK_PROT_VALUES.iter().position(|&v| v == first_val) {
            self.mk_prot_index = pos as u8;
        } else {
            self.mk_prot_index = 0;
        }
    }

    fn nbajam_prot_r(&mut self) -> u16 {
        let idx = usize::from(self.nbajam_prot_index).min(4);
        let res = self.nbajam_prot_queue[idx];
        if self.nbajam_prot_index < 4 {
            self.nbajam_prot_index += 1;
        }
        res
    }

    fn nbajam_prot_w(&mut self, word_offset: u32, data: u16) {
        let table_index = ((word_offset >> 6) & 0x7F) as usize;
        let protval = if self.variant == TunitVariant::NbaJamTe {
            NBAJAMTE_PROT_VALUES[table_index]
        } else {
            NBAJAM_PROT_VALUES[table_index]
        };
        self.nbajam_prot_queue[0] = data;
        self.nbajam_prot_queue[1] = (((protval >> 24) & 0xFF) as u16) << 9;
        self.nbajam_prot_queue[2] = (((protval >> 16) & 0xFF) as u16) << 9;
        self.nbajam_prot_queue[3] = (((protval >> 8) & 0xFF) as u16) << 9;
        self.nbajam_prot_queue[4] = ((protval & 0xFF) as u16) << 9;
        self.nbajam_prot_index = 0;
    }

    fn jdredd_prot_w(&mut self, word_offset: u32) {
        let tbl = match word_offset {
            0x1074 => 1,
            0x1324 => 2,
            0x7654 => 3,
            0x7776 => 4,
            0x8002 => 5,
            _ => return,
        };
        self.jdredd_prot_table = tbl;
        self.jdredd_prot_index = 0;
    }

    fn jdredd_prot_r(&mut self) -> u16 {
        let slice: &[u8] = match self.jdredd_prot_table {
            1 => &JDREDD_PROT_10740,
            2 => &JDREDD_PROT_13240,
            3 => &JDREDD_PROT_76540,
            4 => &JDREDD_PROT_77760,
            5 => &JDREDD_PROT_80020,
            _ => return 0xFFFF,
        };
        let idx = usize::from(self.jdredd_prot_index);
        if idx < slice.len() {
            self.jdredd_prot_index += 1;
            u16::from(slice[idx]) << 9
        } else {
            0xFFFF
        }
    }

    #[cold]
    #[inline(never)]
    fn read_u16_slow(&mut self, a: u32) -> u16 {
        // Per-game protection read overlays (exact MAME `midtunit_m.cpp` ranges).
        match self.variant {
            TunitVariant::Mk | TunitVariant::MkTurbo => {
                if (0x01B0_0000..=0x01B6_FFF0).contains(&a) {
                    return self.mk_prot_r();
                }
            }
            TunitVariant::Mk2 => match a {
                0x01A1_90E0..=0x01A1_90F0 | 0x01A3_D0C0..=0x01A3_D0F0 => return self.mk2_prot_data,
                0x01A1_91C0..=0x01A1_91D0 => return self.mk2_prot_data >> 1,
                0x01D9_D1E0..=0x01D9_D1F0 | 0x01DE_F920..=0x01DE_F930 => return 2,
                _ => {}
            },
            TunitVariant::NbaJam => {
                if (0x01B1_4020..=0x01B2_5030).contains(&a) {
                    return self.nbajam_prot_r();
                }
            }
            TunitVariant::NbaJamTe => {
                if (0x01B1_5F40..=0x01B3_7F50).contains(&a)
                    || (0x01B9_5F40..=0x01BB_7F50).contains(&a)
                {
                    return self.nbajam_prot_r();
                }
            }
            TunitVariant::Jdredd => {
                if (0x01B0_0000..=0x01BF_FFF0).contains(&a) {
                    return self.jdredd_prot_r();
                }
            }
        }

        match a {
            0x0140_0000..=0x0141_FFF0 => self.read_cmos(((a - 0x0140_0000) >> 4) as usize),
            0x0160_0000 => self.in0,
            0x0160_0010 => self.in1,
            0x0160_0020 => self.in2,
            0x0160_0030 => self.dsw,
            0x0180_0000..=0x0187_FFF0 => self.video.read_palette(((a - 0x0180_0000) >> 4) as usize),
            0x01A8_0000..=0x01A8_00F0 => self.video.read_dma(((a >> 4) & 0x0F) as usize),
            0x01D0_0000..=0x01D0_0010 => match &self.sound {
                TunitSound::Adpcm(_) => {
                    if self.fake_sound_state > 0 {
                        self.fake_sound_state -= 1;
                        0
                    } else {
                        0xFFFF
                    }
                }
                TunitSound::Dcs(dcs) => dcs.control_r() >> 4,
            },
            0x01D0_1020..=0x01D0_1030 => match &mut self.sound {
                TunitSound::Adpcm(_) => 0xFFFF,
                TunitSound::Dcs(dcs) => dcs.data_r() & 0x00FF,
            },
            0x0200_0000..=0x07FF_FFF0 => {
                self.video.read_gfxrom(&self.gfxrom, ((a - 0x0200_0000) >> 4) as usize)
            }
            0x1F80_0000..=0x1FFF_FFF0 => self.rom[((a - 0x1F80_0000) >> 4) as usize],
            _ => 0xFFFF,
        }
    }

    #[cold]
    #[inline(never)]
    fn write_u16_slow(&mut self, a: u32, val: u16) {
        // Per-game protection write overlays (exact MAME `midtunit_m.cpp` ranges).
        match self.variant {
            TunitVariant::Mk | TunitVariant::MkTurbo => {
                if (0x01B0_0000..=0x01B6_FFF0).contains(&a) {
                    self.mk_prot_w(val);
                    return;
                }
            }
            TunitVariant::Mk2 => {
                if (0x00F2_0C60..=0x00F2_0C70).contains(&a)
                    || (0x00F4_2820..=0x00F4_2830).contains(&a)
                {
                    self.mk2_prot_data = val;
                    return;
                }
            }
            TunitVariant::NbaJam => {
                if (0x01B1_4020..=0x01B2_5030).contains(&a) {
                    self.nbajam_prot_w((a - 0x01B1_4020) >> 4, val);
                    return;
                }
            }
            TunitVariant::NbaJamTe => {
                if (0x01B1_5F40..=0x01B3_7F50).contains(&a) {
                    self.nbajam_prot_w((a - 0x01B1_5F40) >> 4, val);
                    return;
                }
                if (0x01B9_5F40..=0x01BB_7F50).contains(&a) {
                    self.nbajam_prot_w((a - 0x01B9_5F40) >> 4, val);
                    return;
                }
            }
            TunitVariant::Jdredd => {
                if (0x01B0_0000..=0x01BF_FFF0).contains(&a) {
                    self.jdredd_prot_w((a - 0x01B0_0000) >> 4);
                    return;
                }
            }
        }

        match a {
            0x0140_0000..=0x0141_FFF0 => {
                self.write_cmos(((a - 0x0140_0000) >> 4) as usize, val);
                self.cmos_write_enable = false;
            }
            0x0148_0000..=0x014F_FFF0 => {
                self.cmos_write_enable = true;
            }
            0x0180_0000..=0x0187_FFF0 => {
                self.video.write_palette(((a - 0x0180_0000) >> 4) as usize, val);
            }
            0x01A8_0000..=0x01A8_00F0 => {
                if self.video.write_dma(((a >> 4) & 0x0F) as usize, val, &self.gfxrom) {
                    self.dma_irq_dirty = true;
                }
            }
            0x01B0_0000..=0x01B0_0010 | 0x01F0_0000..=0x01F0_0010 => {
                self.video.write_control(val);
            }
            0x01D0_1030 => match &mut self.sound {
                TunitSound::Adpcm(adpcm) => {
                    adpcm.reset_write((!val & 0x0100) != 0);
                    adpcm.write(val & 0x00FF);
                    self.fake_sound_state = 128;
                }
                TunitSound::Dcs(dcs) => {
                    if dcs.is_input_full() && self.dcs_line_rem > 0 {
                        let used = dcs.run_until_input_acked(
                            self.dcs_line_rem.min(128),
                            self.dcs_collect_audio,
                        );
                        self.dcs_line_rem -= used;
                    }
                    dcs.reset_w((val & 0x0100) != 0);
                    dcs.data_w(val & 0x00FF);
                }
            },
            _ => {}
        }
    }
}

impl TmsBus for TunitHw {
    #[inline(always)]
    fn read_u16(&mut self, bit_addr: u32) -> u16 {
        let a = bit_addr & !0xF;
        if a >= 0xFF80_0000 {
            if self.variant != TunitVariant::MkTurbo || a != 0xFFFF_F400 {
                return self.rom[((a - 0xFF80_0000) >> 4) as usize];
            }
            self.mk_turbo_counter = self.mk_turbo_counter.wrapping_add(0x5A3D) ^ 0xA5C3;
            return self.mk_turbo_counter;
        }
        if (0x0100_0000..=0x013F_FFF0).contains(&a) {
            return self.dram[((a - 0x0100_0000) >> 4) as usize & (DRAM_WORDS - 1)];
        }
        if a <= 0x003F_FFF0 {
            return self.video.read_vram(((a >> 4) & 0x3_FFFF) as usize);
        }
        self.read_u16_slow(a)
    }

    #[inline(always)]
    fn write_u16(&mut self, bit_addr: u32, val: u16) {
        let a = bit_addr & !0xF;
        if (0x0100_0000..=0x013F_FFF0).contains(&a) {
            self.dram[((a - 0x0100_0000) >> 4) as usize & (DRAM_WORDS - 1)] = val;
            return;
        }
        if a <= 0x003F_FFF0 {
            self.video.write_vram(((a >> 4) & 0x3_FFFF) as usize, val);
            return;
        }
        self.write_u16_slow(a, val);
    }

    #[inline]
    fn shiftreg_read(&mut self, addr: u32) -> bool {
        if addr < 0x0040_0000 {
            self.video.to_shiftreg(addr);
            true
        } else {
            false
        }
    }

    #[inline]
    fn shiftreg_write(&mut self, addr: u32) -> bool {
        if addr < 0x0040_0000 {
            self.video.from_shiftreg(addr);
            true
        } else {
            false
        }
    }
}

#[inline]
fn pack_player_byte(mut port: u16, shift: u32, pad: ArcadePad, btns: [u16; 3]) -> u16 {
    if pad.has(ArcadePad::UP) {
        port &= !(0x01 << shift);
    }
    if pad.has(ArcadePad::DOWN) {
        port &= !(0x02 << shift);
    }
    if pad.has(ArcadePad::LEFT) {
        port &= !(0x04 << shift);
    }
    if pad.has(ArcadePad::RIGHT) {
        port &= !(0x08 << shift);
    }
    if pad.has(btns[0]) {
        port &= !(0x10 << shift);
    }
    if pad.has(btns[1]) {
        port &= !(0x20 << shift);
    }
    if pad.has(btns[2]) {
        port &= !(0x40 << shift);
    }
    port
}

/// Midway T-Unit arcade board driver instance.
pub struct MidTUnitDriver {
    rom_set: &'static RomSetDesc,
    cpu: Tms34010,
    hw: TunitHw,
    fb: Framebuffer,
    mixer: AudioMixer,
    config: DriverConfig,
    audio_phase: f64,
    time: LineTime,
}

/// Factory function for creating a [`MidTUnitDriver`] instance.
///
/// # Errors
/// Returns an error if the required `"maincpu"` ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = rom_set
        .region("maincpu")
        .ok_or_else(|| "midtunit: missing 'maincpu' ROM region".to_string())?;
    let video_rom = rom_set.region("video").map(ToOwned::to_owned).unwrap_or_default();

    let variant = TunitVariant::from_shortname(rom_set.desc.shortname);
    let sound = if variant.uses_dcs() {
        let dcs_rom = rom_set.region("dcs").map(ToOwned::to_owned).unwrap_or_default();
        TunitSound::Dcs(Box::new(DcsBoard::new(DcsVariant::Dcs2k, dcs_rom)))
    } else {
        let scpu = rom_set.region("adpcm_cpu").map(ToOwned::to_owned).unwrap_or_default();
        let soki = rom_set.region("adpcm_oki").map(ToOwned::to_owned).unwrap_or_default();
        let mut adpcm = WilliamsSound::new(WilliamsSoundKind::Adpcm, scpu, Vec::new(), soki);
        if let Some(start) = variant.hidden_ram_start() {
            adpcm.set_hidden_ram(start, start + 42, false);
        }
        TunitSound::Adpcm(Box::new(adpcm))
    };

    let mut drv = MidTUnitDriver {
        rom_set: rom_set.desc,
        cpu: Tms34010::new(),
        hw: TunitHw::new(variant, main_rom, video_rom, sound),
        fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        config: *config,
        audio_phase: 0.0,
        time: LineTime::default(),
    };
    drv.reset();
    Ok(Box::new(drv))
}

impl MidTUnitDriver {
    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let p3 = input.pads[2];
        let p4 = input.pads[3];

        let mut in0 = 0xFFFFu16;
        let mut in1 = 0xFFFFu16;
        let mut in2 = 0xFFFFu16;

        // Shared IN1 coin / start / service bits.
        if p1.has(ArcadePad::COIN) {
            in1 &= !0x0001;
        }
        if p2.has(ArcadePad::COIN) {
            in1 &= !0x0002;
        }
        if p1.has(ArcadePad::START) {
            in1 &= !0x0004;
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            in1 &= !0x0010;
        }
        if p2.has(ArcadePad::START) {
            in1 &= !0x0020;
        }
        if p1.has(ArcadePad::SERVICE) {
            in1 &= !0x0040;
        }
        if p3.has(ArcadePad::COIN) {
            in1 &= !0x0080;
        }
        if p4.has(ArcadePad::COIN) {
            in1 &= !0x0100;
        }

        match self.hw.variant {
            TunitVariant::Mk | TunitVariant::MkTurbo => {
                // MK1 6-button fighting layout: HP, Block, HK on IN0; LP, LK, Block2 on IN1.
                let b123 = [ArcadePad::BTN1, ArcadePad::BTN2, ArcadePad::BTN3];
                in0 = pack_player_byte(in0, 0, p1, b123);
                in0 = pack_player_byte(in0, 8, p2, b123);
                if p2.has(ArcadePad::BTN4) {
                    in1 &= !0x0200;
                }
                if p2.has(ArcadePad::BTN5) {
                    in1 &= !0x0400;
                }
                if p2.has(ArcadePad::BTN6) {
                    in1 &= !0x0800;
                }
                if p1.has(ArcadePad::BTN4) {
                    in1 &= !0x1000;
                }
                if p1.has(ArcadePad::BTN5) {
                    in1 &= !0x2000;
                }
                if p1.has(ArcadePad::BTN6) {
                    in1 &= !0x8000;
                }
            }
            TunitVariant::Mk2 => {
                // MK2 6-button fighting layout: HP, Block, HK on IN0; LP, LK, Block2 on IN2.
                let b123 = [ArcadePad::BTN1, ArcadePad::BTN2, ArcadePad::BTN3];
                in0 = pack_player_byte(in0, 0, p1, b123);
                in0 = pack_player_byte(in0, 8, p2, b123);
                if p1.has(ArcadePad::BTN4) {
                    in2 &= !0x0001;
                }
                if p1.has(ArcadePad::BTN5) {
                    in2 &= !0x0002;
                }
                if p1.has(ArcadePad::BTN6) {
                    in2 &= !0x0004;
                }
                if p2.has(ArcadePad::BTN4) {
                    in2 &= !0x0010;
                }
                if p2.has(ArcadePad::BTN5) {
                    in2 &= !0x0020;
                }
                if p2.has(ArcadePad::BTN6) {
                    in2 &= !0x0040;
                }
            }
            TunitVariant::Jdredd => {
                // 3-player beat-em-up: Jump (BTN2), Punch (BTN3), Kick (BTN1), Crouch (BTN4).
                let jd = [ArcadePad::BTN2, ArcadePad::BTN3, ArcadePad::BTN1];
                in0 = pack_player_byte(in0, 0, p1, jd);
                if p1.has(ArcadePad::BTN4) {
                    in0 &= !0x0080;
                }
                in0 = pack_player_byte(in0, 8, p2, jd);
                if p2.has(ArcadePad::BTN4) {
                    in0 &= !0x8000;
                }
                in2 = pack_player_byte(in2, 0, p3, jd);
                if p3.has(ArcadePad::BTN4) {
                    in2 &= !0x0080;
                }
                if p3.has(ArcadePad::START) {
                    in1 &= !0x0200;
                }
            }
            TunitVariant::NbaJam | TunitVariant::NbaJamTe => {
                // 4-player basketball: Shoot/Block (BTN2), Pass/Steal (BTN3), Turbo (BTN1).
                let nba = [ArcadePad::BTN2, ArcadePad::BTN3, ArcadePad::BTN1];
                in0 = pack_player_byte(in0, 0, p1, nba);
                in0 = pack_player_byte(in0, 8, p2, nba);
                in2 = pack_player_byte(in2, 0, p3, nba);
                in2 = pack_player_byte(in2, 8, p4, nba);
                if p3.has(ArcadePad::START) {
                    in1 &= !0x0200;
                }
                if p4.has(ArcadePad::START) {
                    in1 &= !0x0400;
                }
            }
        }

        self.hw.in0 = in0;
        self.hw.in1 = in1;
        self.hw.in2 = in2;
        self.hw.dsw = self.hw.variant.default_dsw();
    }
}

impl ArcadeDriver for MidTUnitDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        if self.hw.variant.uses_dcs() {
            "Midway T-Unit: TMS34010 @ 50 MHz, DMA2, DCS 2K ADSP-2105".to_string()
        } else {
            "Midway T-Unit: TMS34010 @ 50 MHz, DMA2, Williams ADPCM (6809E + YM2151 + OKI6295)"
                .to_string()
        }
    }

    fn reset(&mut self) {
        self.hw.reset();
        self.cpu.reset(&mut self.hw);
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
        self.audio_phase = 0.0;
        self.time = LineTime::default();
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let speed_pct = self.config.cpu_speed_percent.clamp(25, 400);

        let sample_rate = self.mixer.sample_rate();
        let exact_samples = f64::from(sample_rate) / REFRESH_HZ + self.audio_phase;
        let stereo_frames = exact_samples.floor() as usize;
        self.audio_phase = exact_samples - (stereo_frames as f64);

        if let TunitSound::Dcs(dcs) = &mut self.hw.sound {
            dcs.begin_frame();
        }

        let mut dac_rem = stereo_frames;
        for vcount in 0..TOTAL_LINES {
            tms_begin_scanline(&mut self.cpu, vcount);

            if render_video && (VIS_MIN_Y..VIS_MAX_Y).contains(&vcount) {
                let params = tms_display_params(&self.cpu, 2);
                let dst_y = usize::from(vcount - VIS_MIN_Y);
                let row_off = dst_y * (SCREEN_W as usize) * 4;
                let row = &mut self.fb.rgba_mut()[row_off..row_off + (SCREEN_W as usize) * 4];
                let vis_min_x =
                    if params.hsblnk > params.heblnk { params.heblnk } else { VIS_MIN_X };
                self.hw.video.render_scanline(row, &params, vis_min_x, SCREEN_W as usize);
            }

            tms_end_scanline(&mut self.cpu, vcount);

            self.hw.dcs_line_rem = DCS_CYCLES_PER_LINE;
            self.hw.dcs_collect_audio = render_audio;
            self.time.begin(TMS_PER_LINE, speed_pct);
            let tms_total = self.time.next(u32::MAX).max(1);
            let mut tms_done = 0u32;
            while self.time.next(1) > 0 {
                let dcs_busy =
                    matches!(&self.hw.sound, TunitSound::Dcs(dcs) if dcs.is_input_full());
                let chunk = self.time.next(if dcs_busy { 8 } else { 64 });
                let used = tms_run("maincpu", &mut self.cpu, &mut self.hw, chunk);
                self.time.spend(used);
                tms_done = tms_done.saturating_add(used);

                if self.hw.video.step_cycles(used) || self.hw.dma_irq_dirty {
                    self.hw.dma_irq_dirty = false;
                    self.cpu.set_irq1(self.hw.video.dma_irq());
                }

                if let TunitSound::Dcs(dcs) = &mut self.hw.sound {
                    let target_done = ((u64::from(tms_done.min(tms_total))
                        * u64::from(DCS_CYCLES_PER_LINE))
                        / u64::from(tms_total)) as u32;
                    let already_done = DCS_CYCLES_PER_LINE - self.hw.dcs_line_rem;
                    let delta = target_done.saturating_sub(already_done).min(self.hw.dcs_line_rem);
                    if delta > 0 {
                        dcs.run_cycles(delta, render_audio);
                        self.hw.dcs_line_rem -= delta;
                    }
                }
            }

            match &mut self.hw.sound {
                TunitSound::Adpcm(adpcm) => {
                    let lines_left = usize::from(TOTAL_LINES - vcount);
                    let emit =
                        if render_audio && lines_left > 0 { dac_rem / lines_left } else { 0 };
                    dac_rem = dac_rem.saturating_sub(emit);
                    adpcm.step_cycles(ADPCM_CYCLES_PER_LINE, sample_rate, emit);
                }
                TunitSound::Dcs(dcs) => {
                    if self.hw.dcs_line_rem > 0 {
                        dcs.run_cycles(self.hw.dcs_line_rem, render_audio);
                        self.hw.dcs_line_rem = 0;
                    }
                }
            }
        }

        if render_audio {
            self.mixer.begin_frame(stereo_frames);
            match &mut self.hw.sound {
                TunitSound::Adpcm(adpcm) => adpcm.flush_audio(&mut self.mixer),
                TunitSound::Dcs(dcs) => dcs.mix_into(&mut self.mixer, 256),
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
        300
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
        io.section(*b"MTUN", 2, |io, version| {
            self.hw.variant.state(io);
            self.cpu.state(io);
            self.hw.dram.state(io);
            self.hw.cmos.state(io);
            self.hw.cmos_write_enable.state(io);
            self.hw.video.state(io);
            match &mut self.hw.sound {
                TunitSound::Adpcm(adpcm) => adpcm.state(io),
                TunitSound::Dcs(dcs) => dcs.state(io),
            }
            self.hw.fake_sound_state.state(io);
            self.hw.mk_prot_index.state(io);
            self.hw.mk_turbo_counter.state(io);
            self.hw.mk2_prot_data.state(io);
            self.hw.nbajam_prot_queue.state(io);
            self.hw.nbajam_prot_index.state(io);
            self.hw.jdredd_prot_table.state(io);
            self.hw.jdredd_prot_index.state(io);
            self.mixer.state(io);
            self.audio_phase.state(io);
            if version >= 2 {
                self.time.state(io);
            }
            if io.loading() {
                self.hw.dram.resize(DRAM_WORDS, 0);
                self.hw.cmos.resize(CMOS_BYTES, 0);
                self.hw.dma_irq_dirty = false;
            }
        });
    }
}
