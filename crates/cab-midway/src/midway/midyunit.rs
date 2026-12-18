//! Williams / Midway Y-Unit and Z-Unit arcade hardware driver (`midyunit`).
//!
//! Hardware model based on MAME `mame0289` `williams/midyunit.h`, `williams/midyunit.cpp`,
//! `williams/midyunit_m.cpp`, and `williams/midyunit_v.cpp` (`BSD-3-Clause`;
//! Alex Pasadyn, Zsolt Vasvari, Ernesto Corvi, Aaron Giles).
//!
//! Covers all 54 audited working non-Yawdim sets:
//! - Z-Unit (8bpp, 512x400, NARC dual-6809 sound): `narc` + 5 clones
//! - Y-Unit 4bpp/6bpp CVSD (410x256): `trog` (+7), `smashtv` (+4), `hiimpact` (+5),
//!   `shimpact` (+4), `strkforc` (+1), `yunittst`
//! - Y-Unit 6bpp ADPCM (410x256): `term2` (+5, flipped X, 2P light-gun),
//!   `mkla4`..`mkla3bl` (12 Y-Unit Mortal Kombat clones), `totcarn` (+2, twin-stick)

#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful, state_enum};
use forge_tms34010::{Bus as TmsBus, Tms34010};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

use super::dma2::{TmsDisplayParams, tms_begin_scanline, tms_display_params, tms_end_scanline};
pub use super::midyunit_manifest::{DRIVER_ID, ROM_SETS};
use super::williams_sound::{SOUND_CPU_HZ, WilliamsSound, WilliamsSoundKind};

/// Z-Unit visible geometry (`512 x 400`).
const ZUNIT_W: u32 = 512;
const ZUNIT_H: u32 = 400;
const ZUNIT_VIS_MIN_X: i32 = 122;
const ZUNIT_VIS_MIN_Y: i32 = 27;
const ZUNIT_TOTAL_LINES: i32 = 433;
const ZUNIT_REFRESH_HZ: f64 = 16_000_000.0 / (674.0 * 433.0);

/// Y-Unit visible geometry (`410 x 256`).
const YUNIT_W: u32 = 410;
const YUNIT_H: u32 = 256;
const YUNIT_VIS_MIN_X: i32 = 90;
const YUNIT_VIS_MIN_Y: i32 = 20;
const YUNIT_TOTAL_LINES: i32 = 289;
const YUNIT_REFRESH_HZ: f64 = 8_000_000.0 / (506.0 * 289.0);

/// Main DRAM size: 128 KiB (`0x1_0000` 16-bit words).
const MAIN_RAM_WORDS: usize = 0x1_0000;

/// CMOS NVRAM size: 32 KiB (`0x4000` 16-bit words, 4 pages of `0x1000` words).
const CMOS_WORDS: usize = 0x4000;

/// Palette RAM size: 8192 16-bit xRGB555 entries.
const PALETTE_WORDS: usize = 0x2000;

/// Local VRAM size: 512 KiB (`262_144` 16-bit pixel/palette words, `512 x 512`).
const VRAM_WORDS: usize = 0x4_0000;

/// Shift register size: 1024 `u16` words (2 scanlines of 512 pixels).
const SHIFTREG_WORDS: usize = 1024;

/// Last bit address of the VRAM window; only VRAM takes part in shift-register transfers.
const VRAM_END_BIT_ADDR: u32 = 0x001F_FFFF;

/// Unpacked GFX ROM buffer size (8 MiB, 1 byte per pixel).
const GFX_ROM_BYTES: usize = 0x80_0000;

/// Terminator 2 per-revision movie-freeze workaround variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Term2Hack {
    None,
    RevLa4,
    RevLa3,
    RevLa2,
    RevLa1,
}

state_enum!(Term2Hack { None, RevLa4, RevLa3, RevLa2, RevLa1 });

/// Per-game board configuration variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum YunitVariant {
    Narc,
    Trog,
    SmashTv,
    HiImpact,
    ShImpact,
    StrkForc,
    SaurnFrnt,
    Term2,
    Mk,
    TotCarn,
    YunitTst,
}

state_enum!(YunitVariant {
    Narc,
    Trog,
    SmashTv,
    HiImpact,
    ShImpact,
    StrkForc,
    SaurnFrnt,
    Term2,
    Mk,
    TotCarn,
    YunitTst
});

/// Per-game protection table matching `midyunit_m.cpp`.
struct ProtectionTable {
    reset_seq: [u16; 3],
    data_seq: &'static [u16],
}

static PROT_TROG: ProtectionTable = ProtectionTable {
    reset_seq: [0x0F00, 0x0F00, 0x0F00],
    data_seq: &[
        0x3000, 0x1000, 0x2000, 0x0000, 0x2000, 0x3000, 0x3000, 0x1000, 0x0000, 0x0000, 0x2000,
        0x3000, 0x1000, 0x1000, 0x2000,
    ],
};

static PROT_HIIMPACT: ProtectionTable = ProtectionTable {
    reset_seq: [0x0B00, 0x0B00, 0x0B00],
    data_seq: &[
        0x2000, 0x4000, 0x4000, 0x0000, 0x6000, 0x6000, 0x2000, 0x4000, 0x2000, 0x4000, 0x2000,
        0x0000, 0x4000, 0x6000, 0x2000,
    ],
};

static PROT_SHIMPACT: ProtectionTable = ProtectionTable {
    reset_seq: [0x0F00, 0x0E00, 0x0D00],
    data_seq: &[
        0x0000, 0x4000, 0x2000, 0x5000, 0x2000, 0x1000, 0x4000, 0x6000, 0x3000, 0x0000, 0x2000,
        0x5000, 0x5000, 0x5000, 0x2000,
    ],
};

static PROT_STRKFORC: ProtectionTable =
    ProtectionTable { reset_seq: [0x1234, 0x0000, 0x0000], data_seq: &[] };

static PROT_MK: ProtectionTable = ProtectionTable {
    reset_seq: [0x0D00, 0x0C00, 0x0900],
    data_seq: &[
        0x4600, 0xF600, 0xA600, 0x0600, 0x2600, 0x9600, 0xC600, 0xE600, 0x8600, 0x7600, 0x8600,
        0x8600, 0x9600, 0xD600, 0x6600, 0xB600, 0xD600, 0xE600, 0xF600, 0x7600, 0xB600, 0xA600,
        0x3600,
    ],
};

static PROT_TERM2: ProtectionTable =
    ProtectionTable { reset_seq: [0x0F00, 0x0F00, 0x0F00], data_seq: &[0x4000, 0xF000, 0xA000] };

static PROT_TOTCARN: ProtectionTable = ProtectionTable {
    reset_seq: [0x0F00, 0x0F00, 0x0F00],
    data_seq: &[
        0x4A00, 0x6A00, 0xDA00, 0x6A00, 0x9A00, 0x4A00, 0x2A00, 0x9A00, 0x1A00, 0x8A00, 0xAA00,
    ],
};

impl YunitVariant {
    fn from_shortname(name: &str) -> Self {
        if name.starts_with("narc") {
            Self::Narc
        } else if name.starts_with("trog") || name == "mazebl" {
            Self::Trog
        } else if name.starts_with("smashtv") {
            Self::SmashTv
        } else if name.starts_with("hiimpact") {
            Self::HiImpact
        } else if name.starts_with("shimpact") {
            Self::ShImpact
        } else if name == "saurnfrnt" {
            Self::SaurnFrnt
        } else if name == "strkforc" {
            Self::StrkForc
        } else if name.starts_with("term2") {
            Self::Term2
        } else if name.starts_with("mk") {
            Self::Mk
        } else if name.starts_with("totcarn") {
            Self::TotCarn
        } else {
            Self::YunitTst
        }
    }

    const fn bpp(self) -> u8 {
        match self {
            Self::Narc => 8,
            Self::Trog | Self::StrkForc | Self::SaurnFrnt => 4,
            Self::SmashTv
            | Self::HiImpact
            | Self::ShImpact
            | Self::Term2
            | Self::Mk
            | Self::TotCarn
            | Self::YunitTst => 6,
        }
    }

    const fn palette_mask(self) -> usize {
        match self.bpp() {
            4 => 0x00FF,
            8 => 0x1FFF,
            _ => 0x0FFF,
        }
    }

    const fn sound_kind(self) -> WilliamsSoundKind {
        match self {
            Self::Narc => WilliamsSoundKind::Narc,
            Self::Term2 | Self::Mk | Self::TotCarn => WilliamsSoundKind::Adpcm,
            _ => WilliamsSoundKind::Cvsd,
        }
    }

    /// Returns `(start, end, init_from_rom0_bank0)` for the sound-CPU hidden RAM overlay.
    const fn hidden_ram(self) -> (u16, u16, bool) {
        match self {
            Self::Narc => (0xCDFF, 0xCE29, false),
            Self::Trog => (0x9EAF, 0x9ED9, true),
            Self::SmashTv => (0x9CF6, 0x9D21, true),
            Self::HiImpact => (0x9B79, 0x9BA3, false),
            Self::ShImpact | Self::YunitTst => (0x9C06, 0x9C15, false),
            Self::StrkForc | Self::SaurnFrnt => (0x9F7D, 0x9FA7, true),
            Self::Term2 => (0xFA8D, 0xFA9C, false),
            Self::Mk => (0xFB9C, 0xFBC6, false),
            Self::TotCarn => (0xFC04, 0xFC2E, false),
        }
    }

    const fn protection(self) -> Option<&'static ProtectionTable> {
        match self {
            Self::Trog => Some(&PROT_TROG),
            Self::HiImpact => Some(&PROT_HIIMPACT),
            Self::ShImpact | Self::YunitTst => Some(&PROT_SHIMPACT),
            Self::StrkForc | Self::SaurnFrnt => Some(&PROT_STRKFORC),
            Self::Mk => Some(&PROT_MK),
            Self::Term2 => Some(&PROT_TERM2),
            Self::TotCarn => Some(&PROT_TOTCARN),
            Self::Narc | Self::SmashTv => None,
        }
    }

    const fn default_dsw(self) -> u16 {
        match self {
            Self::Trog => 0xDFFF,
            Self::ShImpact => 0xFFFE,
            Self::SaurnFrnt => 0x36FF,
            Self::Term2 => 0xDFFB,
            Self::Mk => 0xDFFF,
            Self::TotCarn => 0xFFBF,
            _ => 0xFFFF,
        }
    }
}

fn cpu_clock_hz(shortname: &str, variant: YunitVariant) -> u64 {
    match variant {
        YunitVariant::Narc
        | YunitVariant::StrkForc
        | YunitVariant::SaurnFrnt
        | YunitVariant::TotCarn => 48_000_000,
        YunitVariant::Term2 => 50_000_000,
        YunitVariant::Mk => {
            if matches!(shortname, "mkprot9" | "mkprot8" | "mkprot4") {
                50_000_000
            } else {
                48_000_000
            }
        }
        _ => 40_000_000,
    }
}

fn term2_hack_for(shortname: &str) -> Term2Hack {
    match shortname {
        "term2" => Term2Hack::RevLa4,
        "term2la3" => Term2Hack::RevLa3,
        "term2la2" => Term2Hack::RevLa2,
        "term2la1" | "term2pa2" | "term2lg1" => Term2Hack::RevLa1,
        _ => Term2Hack::None,
    }
}

fn is_turbo_prot_set(shortname: &str) -> bool {
    matches!(shortname, "mkyturbo" | "mkyturboe" | "mknifty" | "mknifty666")
}

/// Unpacks 4bpp, 6bpp, or 8bpp planar GFX ROMs into an 8 MiB 1-byte-per-pixel array,
/// matching MAME `midyunit_base_state::init_gfxrom`.
fn unpack_gfx_rom(raw: &[u8], bpp: u8, rearrange_mkla3bl: bool) -> Vec<u8> {
    let mut src_buf;
    let base: &[u8] = if rearrange_mkla3bl && raw.len() >= 0x60_0000 {
        src_buf = raw.to_vec();
        let copy = raw[..0x40_0000].to_vec();
        for i in 0..0x10_0000 {
            src_buf[i] = copy[0x20_0000 | (i * 2 + 1)];
            src_buf[0x10_0000 + i] = copy[i * 2 + 1];
            src_buf[0x20_0000 + i] = copy[0x20_0000 | (i * 2)];
            src_buf[0x30_0000 + i] = copy[i * 2];
        }
        &src_buf
    } else {
        raw
    };

    let mut out = vec![0u8; GFX_ROM_BYTES];
    let gfx_chunk = GFX_ROM_BYTES / 4; // 0x20_0000
    let get = |idx: usize| -> u8 { base.get(idx).copied().unwrap_or(0) };

    match bpp {
        4 => {
            for i in (0..GFX_ROM_BYTES).step_by(4) {
                let b0 = get(i / 4);
                let b1 = get(gfx_chunk + i / 4);
                out[i] = (b0 & 3) | ((b1 & 3) << 2);
                out[i + 1] = ((b0 >> 2) & 3) | (((b1 >> 2) & 3) << 2);
                out[i + 2] = ((b0 >> 4) & 3) | (((b1 >> 4) & 3) << 2);
                out[i + 3] = ((b0 >> 6) & 3) | (((b1 >> 6) & 3) << 2);
            }
        }
        8 => {
            for i in (0..GFX_ROM_BYTES).step_by(4) {
                let off = i / 4;
                out[i] = get(off);
                out[i + 1] = get(gfx_chunk + off);
                out[i + 2] = get(2 * gfx_chunk + off);
                out[i + 3] = get(3 * gfx_chunk + off);
            }
        }
        _ => {
            // 6bpp
            for i in (0..GFX_ROM_BYTES).step_by(4) {
                let off = i / 4;
                let b0 = get(off);
                let b1 = get(gfx_chunk + off);
                let b2 = get(2 * gfx_chunk + off);
                out[i] = (b0 & 3) | ((b1 & 3) << 2) | ((b2 & 3) << 4);
                out[i + 1] = ((b0 >> 2) & 3) | (((b1 >> 2) & 3) << 2) | (((b2 >> 2) & 3) << 4);
                out[i + 2] = ((b0 >> 4) & 3) | (((b1 >> 4) & 3) << 2) | (((b2 >> 4) & 3) << 4);
                out[i + 3] = ((b0 >> 6) & 3) | (((b1 >> 6) & 3) << 2) | (((b2 >> 6) & 3) << 4);
            }
        }
    }
    out
}

/// Builds the 65536-entry VRAM word -> palette pen lookup table.
fn build_pen_map(bpp: u8) -> Vec<u16> {
    let mut map = vec![0u16; 65_536];
    match bpp {
        4 => {
            for (i, slot) in map.iter_mut().enumerate() {
                *slot = (((i & 0xF000) >> 8) | (i & 0x000F)) as u16;
            }
        }
        8 => {
            for (i, slot) in map.iter_mut().enumerate() {
                *slot = (i & 0x1FFF) as u16;
            }
        }
        _ => {
            for (i, slot) in map.iter_mut().enumerate() {
                *slot = (((i & 0xC000) >> 8) | (i & 0x0F3F)) as u16;
            }
        }
    }
    map
}

#[inline]
const fn xrgb555_to_rgba(word: u16) -> u32 {
    let r5 = ((word >> 10) & 0x1F) as u32;
    let g5 = ((word >> 5) & 0x1F) as u32;
    let b5 = (word & 0x1F) as u32;
    let r = (r5 << 3) | (r5 >> 2);
    let g = (g5 << 3) | (g5 >> 2);
    let b = (b5 << 3) | (b5 >> 2);
    r | (g << 8) | (b << 16) | 0xFF00_0000
}

/// Hardware state for Y-Unit and Z-Unit boards, split from `Tms34010` for clean bus borrowing.
struct YunitHw {
    variant: YunitVariant,
    term2_hack: Term2Hack,
    turbo_prot: bool,
    cpu_hz: u64,
    main_rom: Vec<u16>,
    gfx_rom: Vec<u8>,
    pen_map: Vec<u16>,
    palette_mask: usize,
    main_ram: Vec<u16>,
    cmos_ram: Vec<u16>,
    cmos_bytes: Vec<u8>,
    palette_ram: Vec<u16>,
    /// Colour word of each pen: the last write to any palette word that aliases it under
    /// `palette_mask`, as MAME `midyunit_v.cpp` sets the pen on every write.
    pen_words: Vec<u16>,
    rgba_lut: Vec<u32>,
    vram: Vec<u16>,
    shiftreg: Vec<u16>,
    dma_regs: [u16; 10],
    dma_cycles_left: i64,
    dma_irq: bool,
    cmos_page: usize,
    cmos_w_enable: bool,
    videobank_select: bool,
    autoerase_enable: bool,
    prot_seq: [u16; 3],
    prot_index: usize,
    prot_result: u16,
    turbo_counter: u16,
    last_rom_addr: u32,
    adc_channel: u8,
    gun_pos: [u8; 4],
    ports: [u16; 6],
    sound: WilliamsSound,
}

impl YunitHw {
    fn new(
        variant: YunitVariant,
        shortname: &str,
        main_rom_bytes: &[u8],
        gfx_rom_raw: &[u8],
        sound: WilliamsSound,
    ) -> Self {
        let mut main_rom = vec![0xFFFFu16; 0x8_0000];
        let words = (main_rom_bytes.len() / 2).min(main_rom.len());
        for i in 0..words {
            main_rom[i] = u16::from_le_bytes([main_rom_bytes[i * 2], main_rom_bytes[i * 2 + 1]]);
        }
        let bpp = variant.bpp();
        let gfx_rom = unpack_gfx_rom(gfx_rom_raw, bpp, shortname == "mkla3bl");
        let pen_map = build_pen_map(bpp);
        let mut hw = Self {
            variant,
            term2_hack: term2_hack_for(shortname),
            turbo_prot: is_turbo_prot_set(shortname),
            cpu_hz: cpu_clock_hz(shortname, variant),
            main_rom,
            gfx_rom,
            pen_map,
            palette_mask: variant.palette_mask(),
            main_ram: vec![0; MAIN_RAM_WORDS],
            cmos_ram: vec![0; CMOS_WORDS],
            cmos_bytes: vec![0; CMOS_WORDS * 2],
            palette_ram: vec![0; PALETTE_WORDS],
            pen_words: vec![0; PALETTE_WORDS],
            rgba_lut: vec![0xFF00_0000; PALETTE_WORDS],
            vram: vec![0; VRAM_WORDS],
            shiftreg: vec![0; SHIFTREG_WORDS],
            dma_regs: [0; 10],
            dma_cycles_left: 0,
            dma_irq: false,
            cmos_page: 0,
            cmos_w_enable: false,
            videobank_select: false,
            autoerase_enable: false,
            prot_seq: [0; 3],
            prot_index: 0,
            prot_result: 0,
            turbo_counter: 0x1234,
            last_rom_addr: 0,
            adc_channel: 0,
            gun_pos: [0x80; 4],
            ports: [0xFFFF, 0xFFFF, 0xFFFF, variant.default_dsw(), 0xFFFF, 0xFFFF],
            sound,
        };
        hw.rebuild_rgba_lut();
        hw
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.vram.fill(0);
        self.shiftreg.fill(0);
        self.palette_ram.fill(0);
        self.pen_words.fill(0);
        self.rebuild_rgba_lut();
        self.dma_regs = [0; 10];
        self.dma_cycles_left = 0;
        self.dma_irq = false;
        self.cmos_page = 0;
        self.cmos_w_enable = false;
        self.videobank_select = false;
        self.autoerase_enable = false;
        self.prot_seq = [0; 3];
        self.prot_index = 0;
        self.prot_result = 0;
        self.turbo_counter = 0x1234;
        self.last_rom_addr = 0;
        self.adc_channel = 0;
        self.gun_pos = [0x80; 4];
        self.sound.reset();
        self.sound.reset_write(true);
        self.sound.reset_write(false);
    }

    fn rebuild_rgba_lut(&mut self) {
        self.rgba_lut.fill(0xFF00_0000);
        let count = (self.palette_mask + 1).min(self.pen_words.len());
        for (i, &w) in self.pen_words[..count].iter().enumerate() {
            self.rgba_lut[i] = xrgb555_to_rgba(w);
        }
    }

    fn sync_cmos_bytes(&mut self) {
        for (i, &w) in self.cmos_ram.iter().enumerate() {
            let b = w.to_le_bytes();
            self.cmos_bytes[i * 2] = b[0];
            self.cmos_bytes[i * 2 + 1] = b[1];
        }
    }

    #[inline]
    fn write_palette(&mut self, idx: usize, val: u16) {
        let i = idx & (PALETTE_WORDS - 1);
        self.palette_ram[i] = val;
        self.pen_words[i & self.palette_mask] = val;
        self.rgba_lut[i & self.palette_mask] = xrgb555_to_rgba(val);
    }

    #[inline]
    fn read_vram(&self, word_off: usize) -> u16 {
        let off = (word_off * 2) & (VRAM_WORDS - 2);
        let a = self.vram[off];
        let b = self.vram[off + 1];
        if self.videobank_select { (a & 0x00FF) | (b << 8) } else { (a >> 8) | (b & 0xFF00) }
    }

    #[inline]
    fn write_vram(&mut self, word_off: usize, data: u16) {
        let off = (word_off * 2) & (VRAM_WORDS - 2);
        if self.videobank_select {
            let pal = self.dma_regs[8];
            self.vram[off] = (data & 0x00FF) | (pal << 8);
            self.vram[off + 1] = (data >> 8) | (pal & 0xFF00);
        } else {
            self.vram[off] = (self.vram[off] & 0x00FF) | (data << 8);
            self.vram[off + 1] = (self.vram[off + 1] & 0x00FF) | (data & 0xFF00);
        }
    }

    #[inline]
    fn read_gfxrom(&self, word_off: usize) -> u16 {
        let off = (word_off * 2) & (GFX_ROM_BYTES - 2);
        let lo = u16::from(self.gfx_rom[off]);
        let hi = u16::from(self.gfx_rom[off + 1]);
        if self.palette_mask == 0x00FF {
            lo | (lo << 4) | (hi << 8) | (hi << 12)
        } else {
            lo | (hi << 8)
        }
    }

    fn write_control(&mut self, data: u16) {
        self.cmos_page = usize::from((data >> 6) & 3) * 0x1000;
        self.videobank_select = (data & 0x20) != 0;
        self.autoerase_enable = (data & 0x10) == 0;
    }

    fn write_cmos_enable(&mut self, data: u16) {
        self.cmos_w_enable = (data & 0x0200) == 0;
        let Some(prot) = self.variant.protection() else {
            return;
        };
        let masked = data & 0x0F00;
        self.prot_seq[0] = self.prot_seq[1];
        self.prot_seq[1] = self.prot_seq[2];
        self.prot_seq[2] = masked;

        if prot.reset_seq[0] == 0x1234 {
            // Strike Force special protection: reads DRAM at bit address 0x010A_4390.
            if masked == 0x0500 {
                let word_idx = ((0x010A_4390u32 - 0x0100_0000u32) >> 4) as usize;
                self.prot_result = self.main_ram[word_idx & (MAIN_RAM_WORDS - 1)] << 4;
            }
        } else {
            if self.prot_seq == prot.reset_seq {
                self.prot_index = 0;
            }
            if (self.prot_seq[1] & 0x0800) != 0 && (self.prot_seq[2] & 0x0800) == 0 {
                let idx = self.prot_index;
                self.prot_index = idx.wrapping_add(1);
                self.prot_result = prot.data_seq.get(idx).copied().unwrap_or(0);
            }
        }
    }

    fn write_sound(&mut self, word_off: usize, data: u16) {
        match self.variant {
            YunitVariant::Narc => {
                if word_off == 0 {
                    self.sound.write(data);
                }
            }
            YunitVariant::Term2 => {
                if word_off == 0 {
                    self.adc_channel = ((data >> 12) & 3) as u8;
                }
                self.sound.reset_write((data & 0x0100) == 0);
                self.sound.write(data);
            }
            YunitVariant::Mk | YunitVariant::TotCarn => {
                if word_off == 0 {
                    self.sound.reset_write((data & 0x0100) == 0);
                    self.sound.write(data);
                }
            }
            _ => {
                // CVSD board
                if word_off == 0 {
                    self.sound.reset_write((data & 0x0100) == 0);
                    self.sound.write((data & 0x00FF) | ((data & 0x0200) >> 1));
                }
            }
        }
    }

    fn read_input(&self, idx: usize) -> u16 {
        let idx = idx.min(5);
        match (self.variant, idx) {
            (YunitVariant::Narc, 1) => {
                let strobe = ((self.sound.read() >> 8) & 1) << 10;
                (self.ports[1] & !0x0400) | strobe
            }
            (YunitVariant::Narc, 2) => 0xFF00 | (self.sound.read() & 0x00FF),
            (YunitVariant::Term2, 2) => {
                0xFF00 | u16::from(self.gun_pos[usize::from(self.adc_channel & 3)])
            }
            (YunitVariant::Term2 | YunitVariant::Mk | YunitVariant::TotCarn, 1) => {
                if self.sound.irq_read() { self.ports[1] & !0x4000 } else { self.ports[1] | 0x4000 }
            }
            _ => self.ports[idx],
        }
    }

    fn write_dma(&mut self, reg: usize, val: u16) {
        if reg >= 10 {
            return;
        }
        self.dma_regs[reg] = val;
        if reg != 0 {
            return;
        }
        // Writing DMA_COMMAND always clears IRQ1.
        self.dma_irq = false;
        let command = self.dma_regs[0];
        if (command & 0x8000) == 0 {
            return;
        }

        let mut rowbytes = i32::from(self.dma_regs[1] as i16);
        let mut xpos = i32::from(self.dma_regs[4] as i16);
        let mut ypos = i32::from(self.dma_regs[5] as i16);
        let mut width = i32::from(self.dma_regs[6]);
        let mut height = i32::from(self.dma_regs[7]);
        let pal = self.dma_regs[8] << 8;
        let color = pal | (self.dma_regs[9] & 0x00FF);

        let mut gfxoffset = u32::from(self.dma_regs[2]) | (u32::from(self.dma_regs[3]) << 16);
        let xflip = (command & 0x0010) != 0;
        if xflip {
            gfxoffset = gfxoffset.wrapping_sub(((width - 1) as u32).wrapping_mul(8));
            rowbytes = (rowbytes - width + 3) & !3;
            xpos += width - 1;
        } else {
            rowbytes = (rowbytes + width + 3) & !3;
        }

        if gfxoffset < 0x0200_0000 {
            gfxoffset = gfxoffset.wrapping_add(0x0200_0000);
        }
        let mut bit_off = gfxoffset.wrapping_sub(0x0200_0000);

        // Apply Y clipping.
        if ypos < 0 {
            let skip = -ypos;
            height -= skip;
            bit_off = bit_off.wrapping_add(((skip * rowbytes) << 3) as u32);
            ypos = 0;
        }
        if ypos + height > 512 {
            height = 512 - ypos;
        }

        // Apply X clipping.
        if !xflip {
            if xpos < 0 {
                let skip = -xpos;
                width -= skip;
                bit_off = bit_off.wrapping_add((skip << 3) as u32);
                xpos = 0;
            }
            if xpos + width > 512 {
                width = 512 - xpos;
            }
        } else {
            if xpos >= 512 {
                let skip = xpos - 511;
                width -= skip;
                bit_off = bit_off.wrapping_add((skip << 3) as u32);
                xpos = 511;
            }
            if xpos - width < 0 {
                width = xpos;
            }
        }

        if width > 0 && height > 0 {
            self.dma_draw(command, bit_off >> 3, rowbytes, xpos, ypos, width, height, pal, color);
            let nsec = 41u64 * (width as u64) * (height as u64);
            let state_hz = self.cpu_hz / 8;
            let cyc = ((u128::from(nsec) * u128::from(state_hz)) / 1_000_000_000) as i64;
            self.dma_cycles_left = cyc.max(1);
        } else {
            self.dma_cycles_left = 1;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn dma_draw(
        &mut self,
        command: u16,
        mut byte_off: u32,
        rowbytes: i32,
        xpos: i32,
        ypos: i32,
        width: i32,
        height: i32,
        pal: u16,
        color: u16,
    ) {
        let dx: i32 = if (command & 0x0010) != 0 { -1 } else { 1 };
        let op = command & 0x000F;
        if op == 0 {
            return;
        }
        let gfx = &self.gfx_rom;
        let gfx_len = gfx.len();

        for y in 0..height {
            let ty = ((ypos + y) & 0x1FF) as usize;
            let o = byte_off as usize;
            byte_off = byte_off.wrapping_add(rowbytes as u32);

            if op < 0x0C && o >= 0x0600_0000 {
                continue;
            }
            let row = &mut self.vram[ty * 512..(ty + 1) * 512];
            let mut tx = xpos;

            match op {
                0x01 => {
                    for i in 0..width as usize {
                        let px = gfx.get(o + i).copied().unwrap_or(0);
                        if px == 0 && (0..512).contains(&tx) {
                            row[tx as usize] = pal;
                        }
                        tx += dx;
                    }
                }
                0x02 => {
                    if dx == 1 && tx >= 0 && tx + width <= 512 && o + (width as usize) <= gfx_len {
                        let dst = &mut row[tx as usize..tx as usize + width as usize];
                        let src = &gfx[o..o + width as usize];
                        for (d, &px) in dst.iter_mut().zip(src.iter()) {
                            if px != 0 {
                                *d = pal | u16::from(px);
                            }
                        }
                    } else {
                        for i in 0..width as usize {
                            let px = gfx.get(o + i).copied().unwrap_or(0);
                            if px != 0 && (0..512).contains(&tx) {
                                row[tx as usize] = pal | u16::from(px);
                            }
                            tx += dx;
                        }
                    }
                }
                0x03 => {
                    if dx == 1 && tx >= 0 && tx + width <= 512 && o + (width as usize) <= gfx_len {
                        let dst = &mut row[tx as usize..tx as usize + width as usize];
                        let src = &gfx[o..o + width as usize];
                        for (d, &px) in dst.iter_mut().zip(src.iter()) {
                            *d = pal | u16::from(px);
                        }
                    } else {
                        for i in 0..width as usize {
                            let px = gfx.get(o + i).copied().unwrap_or(0);
                            if (0..512).contains(&tx) {
                                row[tx as usize] = pal | u16::from(px);
                            }
                            tx += dx;
                        }
                    }
                }
                0x04 | 0x05 => {
                    for i in 0..width as usize {
                        let px = gfx.get(o + i).copied().unwrap_or(0);
                        if px == 0 && (0..512).contains(&tx) {
                            row[tx as usize] = color;
                        }
                        tx += dx;
                    }
                }
                0x06 | 0x07 => {
                    for i in 0..width as usize {
                        let px = gfx.get(o + i).copied().unwrap_or(0);
                        if (0..512).contains(&tx) {
                            row[tx as usize] = if px == 0 { color } else { pal | u16::from(px) };
                        }
                        tx += dx;
                    }
                }
                0x08 | 0x0A => {
                    if dx == 1 && tx >= 0 && tx + width <= 512 && o + (width as usize) <= gfx_len {
                        let dst = &mut row[tx as usize..tx as usize + width as usize];
                        let src = &gfx[o..o + width as usize];
                        for (d, &px) in dst.iter_mut().zip(src.iter()) {
                            if px != 0 {
                                *d = color;
                            }
                        }
                    } else {
                        for i in 0..width as usize {
                            let px = gfx.get(o + i).copied().unwrap_or(0);
                            if px != 0 && (0..512).contains(&tx) {
                                row[tx as usize] = color;
                            }
                            tx += dx;
                        }
                    }
                }
                0x09 | 0x0B => {
                    for i in 0..width as usize {
                        let px = gfx.get(o + i).copied().unwrap_or(0);
                        if (0..512).contains(&tx) {
                            row[tx as usize] = if px != 0 { color } else { pal | u16::from(px) };
                        }
                        tx += dx;
                    }
                }
                _ => {
                    // 0x0C..=0x0F: constant color fill.
                    if dx == 1 && tx >= 0 && tx + width <= 512 {
                        row[tx as usize..tx as usize + width as usize].fill(color);
                    } else {
                        for _ in 0..width {
                            if (0..512).contains(&tx) {
                                row[tx as usize] = color;
                            }
                            tx += dx;
                        }
                    }
                }
            }
        }
    }

    fn step_dma_cycles(&mut self, used: u32) -> bool {
        if self.dma_cycles_left > 0 {
            self.dma_cycles_left -= i64::from(used);
            if self.dma_cycles_left <= 0 {
                self.dma_cycles_left = 0;
                self.dma_regs[0] &= !0x8000;
                self.dma_irq = true;
            }
        }
        self.dma_irq
    }

    fn autoerase_line(&mut self, line: i32) {
        if self.autoerase_enable && (0..510).contains(&line) {
            let src_row = (510 + (line & 1)) as usize * 512;
            let dst_row = (line as usize) * 512;
            self.vram.copy_within(src_row..src_row + 512, dst_row);
        }
    }

    fn render_scanline(
        &self,
        dst_rgba: &mut [u8],
        params: &TmsDisplayParams,
        vis_min_x: i32,
        vis_w: usize,
        flip_x: bool,
    ) {
        let (chunks, _) = dst_rgba.as_chunks_mut::<4>();
        let len = chunks.len().min(vis_w);
        let src_base = (usize::from(params.rowaddr) << 9) & 0x3_FE00;
        let src_row = &self.vram[src_base..src_base + 512];
        let start_col = usize::from(params.coladdr) << 1;
        let heblnk = params.heblnk as i32;
        let hsblnk = params.hsblnk as i32;

        for (sx, px) in chunks[..len].iter_mut().enumerate() {
            let screen_x = vis_min_x + if flip_x { (len - 1 - sx) as i32 } else { sx as i32 };
            let rgba = if screen_x >= heblnk && screen_x < hsblnk {
                let col = (start_col + (screen_x - heblnk) as usize) & 0x1FF;
                let pen = usize::from(self.pen_map[usize::from(src_row[col])]);
                self.rgba_lut[pen]
            } else {
                0xFF00_0000
            };
            *px = rgba.to_le_bytes();
        }
    }
}

/// TMS34010 bus adapter for Williams / Midway Y-Unit and Z-Unit hardware.
struct YunitBus<'a>(&'a mut YunitHw);

impl YunitBus<'_> {
    fn check_term2_hack(&self, word_off: usize) -> bool {
        let (target_off, hack_pc) = match self.0.term2_hack {
            Term2Hack::None => return false,
            Term2Hack::RevLa4 => (1usize, 0xFFCE_6520u32),
            Term2Hack::RevLa3 => (0usize, 0xFFCE_5230u32),
            Term2Hack::RevLa2 => (0usize, 0xFFCE_4B80u32),
            Term2Hack::RevLa1 => (0usize, 0xFFCE_33F0u32),
        };
        word_off == target_off
            && self.0.last_rom_addr >= hack_pc
            && self.0.last_rom_addr <= hack_pc + 0x40
    }
}

impl TmsBus for YunitBus<'_> {
    #[inline(always)]
    fn read_u16(&mut self, bit_addr: u32) -> u16 {
        let addr = bit_addr & 0xFFFF_FFF0;
        let hw = &mut *self.0;
        if addr >= 0xFF80_0000 {
            if hw.term2_hack != Term2Hack::None {
                hw.last_rom_addr = addr;
            }
            if hw.turbo_prot && (0xFFFF_F400..=0xFFFF_F40F).contains(&addr) {
                hw.turbo_counter = hw.turbo_counter.wrapping_add(0x1357) ^ 0xA55A;
                return hw.turbo_counter;
            }
            return hw.main_rom[((addr - 0xFF80_0000) >> 4) as usize & 0x7_FFFF];
        }
        if (0x0100_0000..=0x010F_FFFF).contains(&addr) {
            return hw.main_ram[((addr - 0x0100_0000) >> 4) as usize & (MAIN_RAM_WORDS - 1)];
        }
        if addr <= VRAM_END_BIT_ADDR {
            return hw.read_vram((addr >> 4) as usize);
        }
        match addr {
            0x0140_0000..=0x0140_FFFF => {
                let off = ((addr - 0x0140_0000) >> 4) as usize & 0x0FFF;
                hw.cmos_ram[hw.cmos_page + off]
            }
            0x0180_0000..=0x0181_FFFF => {
                hw.palette_ram[((addr - 0x0180_0000) >> 4) as usize & (PALETTE_WORDS - 1)]
            }
            0x01A0_0000..=0x01A0_009F | 0x01A8_0000..=0x01A8_009F => {
                let reg = ((addr & 0xFF) >> 4) as usize;
                hw.dma_regs.get(reg).copied().unwrap_or(0)
            }
            0x01C0_0000..=0x01C0_005F => hw.read_input(((addr - 0x01C0_0000) >> 4) as usize),
            0x01C0_0060..=0x01C0_007F => hw.prot_result,
            0x0200_0000..=0x05FF_FFFF => hw.read_gfxrom(((addr - 0x0200_0000) >> 4) as usize),
            _ => 0xFFFF,
        }
    }

    #[inline]
    fn write_u16(&mut self, bit_addr: u32, val: u16) {
        let addr = bit_addr & 0xFFFF_FFF0;
        match addr {
            0x0000_0000..=VRAM_END_BIT_ADDR => self.0.write_vram((addr >> 4) as usize, val),
            0x0100_0000..=0x010F_FFFF => {
                let word_idx = ((addr - 0x0100_0000) >> 4) as usize & (MAIN_RAM_WORDS - 1);
                if (0x010A_A0E0..=0x010A_A0FF).contains(&addr) {
                    let hack_off = ((addr - 0x010A_A0E0) >> 4) as usize;
                    if self.check_term2_hack(hack_off) {
                        self.0.main_ram[word_idx] = 0;
                        return;
                    }
                }
                self.0.main_ram[word_idx] = val;
            }
            0x0140_0000..=0x0140_FFFF => {
                let off = ((addr - 0x0140_0000) >> 4) as usize & 0x0FFF;
                let idx = self.0.cmos_page + off;
                self.0.cmos_ram[idx] = val;
                let b = val.to_le_bytes();
                self.0.cmos_bytes[idx * 2] = b[0];
                self.0.cmos_bytes[idx * 2 + 1] = b[1];
            }
            0x0180_0000..=0x0181_FFFF => {
                self.0.write_palette(((addr - 0x0180_0000) >> 4) as usize, val);
            }
            0x01A0_0000..=0x01A0_009F | 0x01A8_0000..=0x01A8_009F => {
                let reg = ((addr & 0xFF) >> 4) as usize;
                self.0.write_dma(reg, val);
            }
            0x01C0_0060..=0x01C0_007F => self.0.write_cmos_enable(val),
            0x01E0_0000..=0x01E0_001F => {
                self.0.write_sound(((addr - 0x01E0_0000) >> 4) as usize, val);
            }
            0x01F0_0000..=0x01F0_001F => self.0.write_control(val),
            _ => {}
        }
    }

    fn shiftreg_read(&mut self, bit_addr: u32) -> bool {
        if bit_addr > VRAM_END_BIT_ADDR {
            return false;
        }
        let base = ((bit_addr >> 3) as usize) & (VRAM_WORDS - 1);
        let end = (base + SHIFTREG_WORDS).min(VRAM_WORDS);
        let count = end - base;
        self.0.shiftreg[..count].copy_from_slice(&self.0.vram[base..end]);
        true
    }

    fn shiftreg_write(&mut self, bit_addr: u32) -> bool {
        if bit_addr > VRAM_END_BIT_ADDR {
            return false;
        }
        let base = ((bit_addr >> 3) as usize) & (VRAM_WORDS - 1);
        let end = (base + SHIFTREG_WORDS).min(VRAM_WORDS);
        let count = end - base;
        self.0.vram[base..end].copy_from_slice(&self.0.shiftreg[..count]);
        true
    }
}

/// Williams / Midway Y-Unit and Z-Unit arcade board driver.
pub struct MidYUnitDriver {
    rom_set: &'static RomSetDesc,
    cpu: Tms34010,
    hw: YunitHw,
    fb: Framebuffer,
    mixer: AudioMixer,
    config: DriverConfig,
    audio_phase: f64,
}

/// Expands `mazebl` 256 KiB sound ROM `"1"` from `0x10000..0x50000` into the
/// four 64 KiB reloaded CVSD banks (`0x10000/0x20000` .. `0x70000/0x80000`).
fn expand_mazebl_sound_rom(buf: &mut Vec<u8>) {
    if buf.len() < 0x9_0000 {
        buf.resize(0x9_0000, 0xFF);
    }
    let src = buf[0x1_0000..0x5_0000].to_vec();
    for bank in 0..4 {
        let b = &src[bank * 0x1_0000..(bank + 1) * 0x1_0000];
        let dst_a = 0x1_0000 + bank * 0x2_0000;
        let dst_b = dst_a + 0x1_0000;
        buf[dst_a..dst_a + 0x1_0000].copy_from_slice(b);
        buf[dst_b..dst_b + 0x1_0000].copy_from_slice(b);
    }
}

/// Factory function for creating a [`MidYUnitDriver`] instance.
///
/// # Errors
/// Returns an error if the required `"maindata"` ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = rom_set
        .region("maindata")
        .ok_or_else(|| "midyunit: missing 'maindata' ROM region".to_string())?;
    let gfx_rom = rom_set.region("gfx").unwrap_or(&[]);
    let variant = YunitVariant::from_shortname(rom_set.desc.shortname);

    let mut sound = match variant.sound_kind() {
        WilliamsSoundKind::Narc => {
            let rom0 = rom_set.region("narcsnd_cpu0").map(ToOwned::to_owned).unwrap_or_default();
            let rom1 = rom_set.region("narcsnd_cpu1").map(ToOwned::to_owned).unwrap_or_default();
            WilliamsSound::new(WilliamsSoundKind::Narc, rom0, rom1, Vec::new())
        }
        WilliamsSoundKind::Adpcm => {
            let scpu = rom_set.region("adpcm_cpu").map(ToOwned::to_owned).unwrap_or_default();
            let soki = rom_set.region("adpcm_oki").map(ToOwned::to_owned).unwrap_or_default();
            WilliamsSound::new(WilliamsSoundKind::Adpcm, scpu, Vec::new(), soki)
        }
        WilliamsSoundKind::Cvsd => {
            let mut scpu = rom_set.region("cvsd_cpu").map(ToOwned::to_owned).unwrap_or_default();
            if rom_set.desc.shortname == "mazebl" {
                expand_mazebl_sound_rom(&mut scpu);
            }
            WilliamsSound::new(WilliamsSoundKind::Cvsd, scpu, Vec::new(), Vec::new())
        }
    };
    let (h_start, h_end, h_init_bank0) = variant.hidden_ram();
    sound.set_hidden_ram(h_start, h_end, h_init_bank0);

    let (w, h) =
        if variant == YunitVariant::Narc { (ZUNIT_W, ZUNIT_H) } else { (YUNIT_W, YUNIT_H) };
    let mut drv = MidYUnitDriver {
        rom_set: rom_set.desc,
        cpu: Tms34010::new(),
        hw: YunitHw::new(variant, rom_set.desc.shortname, main_rom, gfx_rom, sound),
        fb: Framebuffer::new(w, h),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        config: *config,
        audio_phase: 0.0,
    };
    drv.reset();
    Ok(Box::new(drv))
}

impl MidYUnitDriver {
    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let p3 = input.pads[2];
        let p4 = input.pads[3];

        let mut in0 = 0xFFFFu16;
        let mut in1 = 0xFFFFu16;
        let mut in2 = 0xFFFFu16;

        // Shared service / coin / start defaults (adjusted per game below).
        if p1.has(ArcadePad::COIN) {
            in1 &= !0x0001;
        }
        if p2.has(ArcadePad::COIN) {
            in1 &= !0x0002;
        }
        if p1.has(ArcadePad::SERVICE) {
            in1 &= !0x0010;
        }
        if p1.has(ArcadePad::TEST) {
            in1 &= !0x0040;
        }

        match self.hw.variant {
            YunitVariant::Narc => {
                // P1/P2 8-way + Crouch(B4), Fire(B1), Jump(B2), Rocket(B3).
                if p1.has(ArcadePad::UP) {
                    in0 &= !0x0001;
                }
                if p1.has(ArcadePad::DOWN) {
                    in0 &= !0x0002;
                }
                if p1.has(ArcadePad::LEFT) {
                    in0 &= !0x0004;
                }
                if p1.has(ArcadePad::RIGHT) {
                    in0 &= !0x0008;
                }
                if p1.has(ArcadePad::BTN4) {
                    in0 &= !0x0010;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 &= !0x0020;
                }
                if p1.has(ArcadePad::BTN2) {
                    in0 &= !0x0040;
                }
                if p1.has(ArcadePad::BTN3) {
                    in0 &= !0x0080;
                }
                if p2.has(ArcadePad::UP) {
                    in0 &= !0x0100;
                }
                if p2.has(ArcadePad::DOWN) {
                    in0 &= !0x0200;
                }
                if p2.has(ArcadePad::LEFT) {
                    in0 &= !0x0400;
                }
                if p2.has(ArcadePad::RIGHT) {
                    in0 &= !0x0800;
                }
                if p2.has(ArcadePad::BTN4) {
                    in0 &= !0x1000;
                }
                if p2.has(ArcadePad::BTN1) {
                    in0 &= !0x2000;
                }
                if p2.has(ArcadePad::BTN2) {
                    in0 &= !0x4000;
                }
                if p2.has(ArcadePad::BTN3) {
                    in0 &= !0x8000;
                }
                // Narc Start1/Start2 are bits 8 and 9 of IN1.
                if p1.has(ArcadePad::START) {
                    in1 &= !0x0100;
                }
                if p2.has(ArcadePad::START) {
                    in1 &= !0x0200;
                }
            }
            YunitVariant::Trog
            | YunitVariant::HiImpact
            | YunitVariant::ShImpact
            | YunitVariant::YunitTst => {
                // 4-player joystick + 1 button.
                if p1.has(ArcadePad::UP) {
                    in0 &= !0x0001;
                }
                if p1.has(ArcadePad::DOWN) {
                    in0 &= !0x0002;
                }
                if p1.has(ArcadePad::LEFT) {
                    in0 &= !0x0004;
                }
                if p1.has(ArcadePad::RIGHT) {
                    in0 &= !0x0008;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 &= !0x0010;
                }
                if p2.has(ArcadePad::UP) {
                    in0 &= !0x0100;
                }
                if p2.has(ArcadePad::DOWN) {
                    in0 &= !0x0200;
                }
                if p2.has(ArcadePad::LEFT) {
                    in0 &= !0x0400;
                }
                if p2.has(ArcadePad::RIGHT) {
                    in0 &= !0x0800;
                }
                if p2.has(ArcadePad::BTN1) {
                    in0 &= !0x1000;
                }

                if p1.has(ArcadePad::START) {
                    in1 &= !0x0004;
                }
                if p2.has(ArcadePad::START) {
                    in1 &= !0x0020;
                }
                if p3.has(ArcadePad::START) {
                    in1 &= !0x0200;
                }
                if p4.has(ArcadePad::START) {
                    in1 &= !0x0400;
                }
                if p3.has(ArcadePad::UP) {
                    in1 &= !0x0800;
                }
                if p3.has(ArcadePad::DOWN) {
                    in1 &= !0x1000;
                }
                if p3.has(ArcadePad::LEFT) {
                    in1 &= !0x2000;
                }
                if p3.has(ArcadePad::RIGHT) {
                    in1 &= !0x4000;
                }
                if p3.has(ArcadePad::BTN1) {
                    in1 &= !0x8000;
                }

                if p4.has(ArcadePad::UP) {
                    in2 &= !0x0001;
                }
                if p4.has(ArcadePad::DOWN) {
                    in2 &= !0x0002;
                }
                if p4.has(ArcadePad::LEFT) {
                    in2 &= !0x0004;
                }
                if p4.has(ArcadePad::RIGHT) {
                    in2 &= !0x0008;
                }
                if p4.has(ArcadePad::BTN1) {
                    in2 &= !0x0010;
                }
                if self.hw.variant == YunitVariant::Trog {
                    if p3.has(ArcadePad::COIN) {
                        in2 &= !0x0020;
                    }
                } else {
                    if p3.has(ArcadePad::COIN) {
                        in1 &= !0x0080;
                    }
                    if p4.has(ArcadePad::COIN) {
                        in2 &= !0x0020;
                    }
                }
            }
            YunitVariant::SmashTv | YunitVariant::TotCarn => {
                // Twin-stick: Move (D-pad / left stick) + Fire (right stick / face buttons).
                // `axes[p]` order is `[left_x, left_y, right_x, right_y]` (right and up > 0).
                let a1 = input.axes[0];
                let a2 = input.axes[1];
                let thresh: i16 = 11_000;
                if p1.has(ArcadePad::UP) || a1[1] > thresh {
                    in0 &= !0x0001;
                }
                if p1.has(ArcadePad::DOWN) || a1[1] < -thresh {
                    in0 &= !0x0002;
                }
                if p1.has(ArcadePad::LEFT) || a1[0] < -thresh {
                    in0 &= !0x0004;
                }
                if p1.has(ArcadePad::RIGHT) || a1[0] > thresh {
                    in0 &= !0x0008;
                }
                if p1.has(ArcadePad::BTN4) || a1[3] > thresh {
                    in0 &= !0x0010;
                }
                if p1.has(ArcadePad::BTN1) || a1[3] < -thresh {
                    in0 &= !0x0020;
                }
                if p1.has(ArcadePad::BTN3) || a1[2] < -thresh {
                    in0 &= !0x0040;
                }
                if p1.has(ArcadePad::BTN2) || a1[2] > thresh {
                    in0 &= !0x0080;
                }

                if p2.has(ArcadePad::UP) || a2[1] > thresh {
                    in0 &= !0x0100;
                }
                if p2.has(ArcadePad::DOWN) || a2[1] < -thresh {
                    in0 &= !0x0200;
                }
                if p2.has(ArcadePad::LEFT) || a2[0] < -thresh {
                    in0 &= !0x0400;
                }
                if p2.has(ArcadePad::RIGHT) || a2[0] > thresh {
                    in0 &= !0x0800;
                }
                if p2.has(ArcadePad::BTN4) || a2[3] > thresh {
                    in0 &= !0x1000;
                }
                if p2.has(ArcadePad::BTN1) || a2[3] < -thresh {
                    in0 &= !0x2000;
                }
                if p2.has(ArcadePad::BTN3) || a2[2] < -thresh {
                    in0 &= !0x4000;
                }
                if p2.has(ArcadePad::BTN2) || a2[2] > thresh {
                    in0 &= !0x8000;
                }

                let p1_bomb = self.hw.variant == YunitVariant::TotCarn && p1.has(ArcadePad::BTN5);
                let p2_bomb = self.hw.variant == YunitVariant::TotCarn && p2.has(ArcadePad::BTN5);
                if p1.has(ArcadePad::START) || p1_bomb {
                    in1 &= !0x0004;
                }
                if p2.has(ArcadePad::START) || p2_bomb {
                    in1 &= !0x0020;
                }
            }
            YunitVariant::StrkForc | YunitVariant::SaurnFrnt => {
                if p1.has(ArcadePad::UP) {
                    in0 &= !0x0001;
                }
                if p1.has(ArcadePad::DOWN) {
                    in0 &= !0x0002;
                }
                if p1.has(ArcadePad::LEFT) {
                    in0 &= !0x0004;
                }
                if p1.has(ArcadePad::RIGHT) {
                    in0 &= !0x0008;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 &= !0x0010;
                } // Fire
                if p1.has(ArcadePad::BTN2) {
                    in0 &= !0x0020;
                } // Weapon
                if p1.has(ArcadePad::BTN3) {
                    in0 &= !0x0040;
                } // Weapon Select
                if p2.has(ArcadePad::UP) {
                    in0 &= !0x0100;
                }
                if p2.has(ArcadePad::DOWN) {
                    in0 &= !0x0200;
                }
                if p2.has(ArcadePad::LEFT) {
                    in0 &= !0x0400;
                }
                if p2.has(ArcadePad::RIGHT) {
                    in0 &= !0x0800;
                }
                if p2.has(ArcadePad::BTN1) {
                    in0 &= !0x1000;
                }
                if p2.has(ArcadePad::BTN2) {
                    in0 &= !0x2000;
                }
                if p2.has(ArcadePad::BTN3) {
                    in0 &= !0x4000;
                }
                if p1.has(ArcadePad::START) {
                    in1 &= !0x0004;
                }
                if p2.has(ArcadePad::START) {
                    in1 &= !0x0020;
                }
            }
            YunitVariant::Term2 => {
                // 2P Light-gun: pointer for P1, analog/D-pad slew fallback for P1 and P2.
                if input.pointer.on_screen {
                    let px = (input.pointer.x.clamp(0.0, 1.0) * 255.0) as u8;
                    let py = (input.pointer.y.clamp(0.0, 1.0) * 255.0) as u8;
                    // X is PORT_REVERSE in MAME due to mirrored cabinet display.
                    self.hw.gun_pos[0] = 255 - px;
                    self.hw.gun_pos[1] = py;
                } else {
                    self.slew_gun(0, p1, input.axes[0]);
                }
                self.slew_gun(1, p2, input.axes[1]);

                let p1_trig =
                    p1.has(ArcadePad::BTN1) || (input.pointer.on_screen && input.pointer.left);
                let p1_bomb =
                    p1.has(ArcadePad::BTN2) || (input.pointer.on_screen && input.pointer.right);
                if p1_trig {
                    in0 &= !0x0010;
                }
                if p1_bomb {
                    in0 &= !0x0020;
                }
                if p2.has(ArcadePad::BTN1) {
                    in0 &= !0x1000;
                }
                if p2.has(ArcadePad::BTN2) {
                    in0 &= !0x2000;
                }
                if p1.has(ArcadePad::START) {
                    in1 &= !0x0004;
                }
                if p2.has(ArcadePad::START) {
                    in1 &= !0x0020;
                }
            }
            YunitVariant::Mk => {
                // 6-button Mortal Kombat layout.
                if p1.has(ArcadePad::UP) {
                    in0 &= !0x0001;
                }
                if p1.has(ArcadePad::DOWN) {
                    in0 &= !0x0002;
                }
                if p1.has(ArcadePad::LEFT) {
                    in0 &= !0x0004;
                }
                if p1.has(ArcadePad::RIGHT) {
                    in0 &= !0x0008;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 &= !0x0010;
                } // High Punch
                if p1.has(ArcadePad::BTN2) {
                    in0 &= !0x0020;
                } // Block
                if p1.has(ArcadePad::BTN3) {
                    in0 &= !0x0040;
                } // High Kick
                if p2.has(ArcadePad::UP) {
                    in0 &= !0x0100;
                }
                if p2.has(ArcadePad::DOWN) {
                    in0 &= !0x0200;
                }
                if p2.has(ArcadePad::LEFT) {
                    in0 &= !0x0400;
                }
                if p2.has(ArcadePad::RIGHT) {
                    in0 &= !0x0800;
                }
                if p2.has(ArcadePad::BTN1) {
                    in0 &= !0x1000;
                }
                if p2.has(ArcadePad::BTN2) {
                    in0 &= !0x2000;
                }
                if p2.has(ArcadePad::BTN3) {
                    in0 &= !0x4000;
                }

                if p1.has(ArcadePad::START) {
                    in1 &= !0x0004;
                }
                if p2.has(ArcadePad::START) {
                    in1 &= !0x0020;
                }
                if p2.has(ArcadePad::BTN4) {
                    in1 &= !0x0200;
                } // P2 Low Punch
                if p2.has(ArcadePad::BTN5) {
                    in1 &= !0x0400;
                } // P2 Low Kick
                if p2.has(ArcadePad::BTN6) {
                    in1 &= !0x0800;
                } // P2 Block 2
                if p1.has(ArcadePad::BTN4) {
                    in1 &= !0x1000;
                } // P1 Low Punch
                if p1.has(ArcadePad::BTN5) {
                    in1 &= !0x2000;
                } // P1 Low Kick
                if p1.has(ArcadePad::BTN6) {
                    in1 &= !0x8000;
                } // P1 Block 2
            }
        }

        self.hw.ports[0] = in0;
        self.hw.ports[1] = in1;
        self.hw.ports[2] = in2;
        self.hw.ports[3] = self.hw.variant.default_dsw();
    }

    fn slew_gun(&mut self, player: usize, pad: ArcadePad, axes: [i16; 4]) {
        let mut dx: i32 = 0;
        let mut dy: i32 = 0;
        if axes[0].unsigned_abs() > 4_800 {
            dx = (i32::from(axes[0]) * 6) / 32_767;
        } else {
            if pad.has(ArcadePad::LEFT) {
                dx -= 4;
            }
            if pad.has(ArcadePad::RIGHT) {
                dx += 4;
            }
        }
        if axes[1].unsigned_abs() > 4_800 {
            // `axes[1]` is positive up, while screen Y increases downward.
            dy = (-i32::from(axes[1]) * 6) / 32_767;
        } else {
            if pad.has(ArcadePad::UP) {
                dy -= 4;
            }
            if pad.has(ArcadePad::DOWN) {
                dy += 4;
            }
        }
        let ix = player * 2;
        let iy = ix + 1;
        // X is reversed on Terminator 2.
        let nx = (i32::from(self.hw.gun_pos[ix]) - dx).clamp(0, 255) as u8;
        let ny = (i32::from(self.hw.gun_pos[iy]) + dy).clamp(0, 255) as u8;
        self.hw.gun_pos[ix] = nx;
        self.hw.gun_pos[iy] = ny;
    }
}

impl ArcadeDriver for MidYUnitDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        match self.hw.variant {
            YunitVariant::Narc => {
                "Williams Z-Unit (TMS34010 @ 48 MHz + 8bpp DMA + Dual-6809 YM2151/CVSD)".to_string()
            }
            YunitVariant::Term2 | YunitVariant::Mk | YunitVariant::TotCarn => {
                "Midway Y-Unit (TMS34010 @ 48-50 MHz + 6bpp DMA + 6809 YM2151/OKI6295)".to_string()
            }
            _ => "Williams/Midway Y-Unit (TMS34010 @ 40-48 MHz + 4/6bpp DMA + 6809 YM2151/CVSD)"
                .to_string(),
        }
    }

    fn reset(&mut self) {
        self.hw.reset();
        let mut bus = YunitBus(&mut self.hw);
        self.cpu.reset(&mut bus);
        self.fb.clear([0, 0, 0, 0xFF]);
        self.audio_phase = 0.0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let is_zunit = self.hw.variant == YunitVariant::Narc;
        let (vis_min_x, vis_min_y, vis_w, vis_h, total_lines, refresh_hz) = if is_zunit {
            (
                ZUNIT_VIS_MIN_X,
                ZUNIT_VIS_MIN_Y,
                ZUNIT_W as usize,
                ZUNIT_H as i32,
                ZUNIT_TOTAL_LINES,
                ZUNIT_REFRESH_HZ,
            )
        } else {
            (
                YUNIT_VIS_MIN_X,
                YUNIT_VIS_MIN_Y,
                YUNIT_W as usize,
                YUNIT_H as i32,
                YUNIT_TOTAL_LINES,
                YUNIT_REFRESH_HZ,
            )
        };
        let vis_max_y = vis_min_y + vis_h;
        let flip_x = self.hw.variant == YunitVariant::Term2;

        let sample_rate = self.mixer.sample_rate();
        let exact_samples = f64::from(sample_rate) / refresh_hz + self.audio_phase;
        let frame_samples = exact_samples.floor() as usize;
        self.audio_phase = exact_samples - (frame_samples as f64);

        if render_audio {
            self.mixer.begin_frame(frame_samples);
        }

        let main_state_hz = (self.hw.cpu_hz / 8) as f64;
        let main_cyc_per_line =
            (main_state_hz / (refresh_hz * f64::from(total_lines))).round() as u32;
        let snd_cyc_per_frame = (SOUND_CPU_HZ as f64 / refresh_hz).round() as u64;

        let mut prev_snd_cyc = 0u64;
        let mut prev_aud_samp = 0usize;
        let mut last_vis_rowaddr: Option<u16> = None;

        for line in 0..total_lines {
            tms_begin_scanline(&mut self.cpu, line as u16);

            let mut bus = YunitBus(&mut self.hw);
            let used = self.cpu.run(&mut bus, main_cyc_per_line);
            let dma_irq = self.hw.step_dma_cycles(used);
            self.cpu.set_irq1(dma_irq);

            if line >= vis_min_y && line < vis_max_y {
                let params = tms_display_params(&self.cpu, 2);
                if render_video {
                    let y = (line - vis_min_y) as usize;
                    let row_off = y * vis_w * 4;
                    let row_dst = &mut self.fb.rgba_mut()[row_off..row_off + vis_w * 4];
                    let eff_min_x = if params.hsblnk > params.heblnk {
                        params.heblnk as i32
                    } else {
                        vis_min_x
                    };
                    self.hw.render_scanline(row_dst, &params, eff_min_x, vis_w, flip_x);
                }
                self.hw.autoerase_line(i32::from(params.rowaddr) - 1);
                if line + 1 == vis_max_y {
                    last_vis_rowaddr = Some(params.rowaddr);
                }
            } else if line == vis_max_y
                && let Some(rowaddr) = last_vis_rowaddr.take()
            {
                self.hw.autoerase_line(i32::from(rowaddr));
            }

            tms_end_scanline(&mut self.cpu, line as u16);

            // Step Williams sound board slice in lockstep.
            let target_snd = (snd_cyc_per_frame * ((line + 1) as u64)) / (total_lines as u64);
            let delta_snd = (target_snd - prev_snd_cyc) as u32;
            prev_snd_cyc = target_snd;

            let target_samp = (frame_samples * ((line + 1) as usize)) / (total_lines as usize);
            let delta_samp = target_samp - prev_aud_samp;
            prev_aud_samp = target_samp;

            self.hw.sound.step_cycles(
                delta_snd,
                sample_rate,
                if render_audio { delta_samp } else { 0 },
            );
        }

        if render_audio {
            self.hw.sound.flush_audio(&mut self.mixer);
            self.mixer.finish_frame(false);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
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
        // Return a deterministic little-endian byte view of CMOS.
        // Note: `cmos_bytes` is kept in sync on save/load; expose slice directly.
        Some(&self.hw.cmos_bytes)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let len = data.len().min(self.hw.cmos_bytes.len());
        self.hw.cmos_bytes[..len].copy_from_slice(&data[..len]);
        for i in 0..(len / 2) {
            self.hw.cmos_ram[i] = u16::from_le_bytes([data[i * 2], data[i * 2 + 1]]);
        }
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.hw.main_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        Stateful::state(self, io);
    }
}

impl Stateful for MidYUnitDriver {
    fn state(&mut self, io: &mut StateIo) {
        // Version 2 adds each pen's colour word, which palette RAM alone does not give when two
        // palette words alias one pen.
        io.section(*b"MYUN", 2, |io, version| {
            self.hw.variant.state(io);
            self.hw.term2_hack.state(io);
            self.cpu.state(io);
            self.hw.main_ram.state(io);
            self.hw.cmos_ram.state(io);
            self.hw.palette_ram.state(io);
            self.hw.vram.state(io);
            self.hw.shiftreg.state(io);
            self.hw.dma_regs.state(io);
            self.hw.dma_cycles_left.state(io);
            self.hw.dma_irq.state(io);
            self.hw.cmos_page.state(io);
            self.hw.cmos_w_enable.state(io);
            self.hw.videobank_select.state(io);
            self.hw.autoerase_enable.state(io);
            self.hw.prot_seq.state(io);
            self.hw.prot_index.state(io);
            self.hw.prot_result.state(io);
            self.hw.turbo_counter.state(io);
            self.hw.last_rom_addr.state(io);
            self.hw.adc_channel.state(io);
            self.hw.gun_pos.state(io);
            self.hw.ports.state(io);
            self.hw.sound.state(io);
            self.mixer.state(io);
            self.audio_phase.state(io);
            if version >= 2 {
                self.hw.pen_words.state(io);
            } else if io.loading() {
                let count = (self.hw.palette_mask + 1).min(PALETTE_WORDS);
                self.hw.pen_words.fill(0);
                self.hw.pen_words[..count].copy_from_slice(&self.hw.palette_ram[..count]);
            }
            if io.loading() {
                self.hw.rebuild_rgba_lut();
                self.hw.sync_cmos_bytes();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use forge_tms34010::dpyctl;

    use super::*;

    fn term2_hw() -> YunitHw {
        let sound = WilliamsSound::new(
            WilliamsSoundKind::Adpcm,
            vec![0; 0x9_0000],
            Vec::new(),
            vec![0; 0x10_0000],
        );
        YunitHw::new(YunitVariant::Term2, "term2", &[], &[], sound)
    }

    #[test]
    fn shift_register_mode_leaves_dram_reads_and_writes_alone() {
        let mut hw = term2_hw();
        let mut cpu = Tms34010::new();
        let mut bus = YunitBus(&mut hw);
        cpu.write_field(&mut bus, 0xC000_0080, 16, u32::from(dpyctl::SRT));
        cpu.write_field(&mut bus, 0x010F_FA70, 32, 0x2020_0030);
        assert_eq!(cpu.read_field(&mut bus, 0x010F_FA70, 32, false), 0x2020_0030);
        assert_eq!(hw.main_ram[0xFFA7], 0x0030);
        assert_eq!(hw.main_ram[0xFFA8], 0x2020);
    }

    fn term2_driver() -> MidYUnitDriver {
        let desc = crate::midway::rom_sets()
            .into_iter()
            .find(|d| d.shortname == "term2")
            .unwrap_or_else(|| panic!("term2 is in the manifest"));
        MidYUnitDriver {
            rom_set: desc,
            cpu: Tms34010::new(),
            hw: term2_hw(),
            fb: Framebuffer::new(YUNIT_W, YUNIT_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            config: DriverConfig::default(),
            audio_phase: 0.0,
        }
    }

    #[test]
    fn the_saved_layout_of_myun_v2_keeps_the_colour_of_aliased_pens() {
        let mut a = term2_driver();
        // The 6bpp palette mask is 0x0FFF: words 0x0005 and 0x1005 both set pen 5.
        a.hw.write_palette(0x0005, 0x001F);
        a.hw.write_palette(0x1005, 0x7C00);
        let mut save = StateIo::save();
        Stateful::state(&mut a, &mut save);
        let bytes = save.into_bytes();

        let mut b = term2_driver();
        let mut load = StateIo::load(bytes);
        Stateful::state(&mut b, &mut load);
        assert_eq!(load.failed(), None);
        assert_eq!(b.hw.rgba_lut[5], xrgb555_to_rgba(0x7C00));
        assert_eq!(b.hw.rgba_lut, a.hw.rgba_lut);

        let mut probe = StateIo::probe();
        Stateful::state(&mut a, &mut probe);
        assert!(probe.shape().starts_with("MYUNv2{"));
    }

    #[test]
    fn shift_register_mode_moves_vram_rows() {
        let mut hw = term2_hw();
        hw.vram[0x200..0x400].fill(0x1234);
        let mut bus = YunitBus(&mut hw);
        assert!(bus.shiftreg_read(0x200 << 3));
        assert!(bus.shiftreg_write(0x800 << 3));
        assert_eq!(hw.vram[0x800], 0x1234);
        assert_eq!(hw.vram[0x9FF], 0x1234);
    }
}
