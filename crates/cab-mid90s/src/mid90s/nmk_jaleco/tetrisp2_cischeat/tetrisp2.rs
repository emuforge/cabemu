//! Jaleco Tetris Plus 2 (`tetrisp2`) 68000 arcade board driver.
//!
//! Supports all 17 pure-2D ROM sets from audited MAME `mame0289`
//! (`src/mame/jaleco/tetrisp2.cpp`, `tetrisp2.h`, `tetrisp2_v.cpp`, `BSD-3-Clause`):
//! - `tetrisp2`, `tetrisp2a`, `tetrisp2j`, `tetrisp2ja` (12 MHz 68000 + YMZ280B)
//! - `nndmseal` and 5 clones (12 MHz 68000 + banked OKI6295, 384x240 X-flipped)
//! - `rockn`, `rockna`, `rockn2`, `rockn3`, `rockn4` (12 MHz 68000 + banked YMZ280B, ROT270)
//! - `rocknms`, `rocknms10` (dual 12 MHz 68000 + dual screens + banked YMZ280B)
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ymz280b::{Ymz280b, Ymz280bMemory};

use crate::mid90s::nmk_jaleco::tetrisp2_cischeat::tetrisp2_roms::{TetrisP2Variant, variant_for};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, Region, VideoFrame};

const M68K_CLOCK_HZ: u64 = 12_000_000;
const OKI_CLOCK_HZ: u32 = 2_000_000;
const OKI_SAMPLE_RATE: f64 = OKI_CLOCK_HZ as f64 / 132.0;

const SCANLINES_320: u32 = 263;
const VBLANK_LINE_320: u32 = 224;
const SCANLINES_NNDM: u32 = 262;
const VBLANK_LINE_NNDM: u32 = 240;

const ROCKN2_BANKTABLE: [[u8; 3]; 9] = [
    [0, 1, 2],
    [3, 4, 5],
    [6, 7, 8],
    [9, 10, 11],
    [12, 13, 14],
    [15, 16, 17],
    [18, 19, 20],
    [0, 0, 0],
    [0, 5, 14],
];

/// Converts a 5-bit color channel (`0..=31`) to 8-bit (`0..=255`).
#[inline]
const fn pal5bit(v: u16) -> u8 {
    let c = (v & 0x1F) as u8;
    (c << 3) | (c >> 2)
}

/// Decodes a `tetrisp2` 8bpp sprite ROM into linear 256x256 pixel pages.
///
/// Each 256x256 page (`0x10000` bytes) is stored in ROM as 32 columns of 32
/// 8x8x8 tiles (column-major: each 32 consecutive 64-byte tiles form an 8x256 column).
fn decode_sprite_pages(raw: &[u8]) -> Vec<u8> {
    let page_bytes = 256 * 256;
    let num_pages = raw.len() / page_bytes;
    if num_pages == 0 {
        return Vec::new();
    }
    let mut out = vec![0u8; num_pages * page_bytes];
    for page in 0..num_pages {
        let src_page = &raw[page * page_bytes..(page + 1) * page_bytes];
        let dst_page = &mut out[page * page_bytes..(page + 1) * page_bytes];
        for row in 0..32usize {
            for col in 0..32usize {
                let tile_idx = row * 32 + col;
                let tile_off = tile_idx * 64;
                for ly in 0..8usize {
                    let dst_off = (row * 8 + ly) * 256 + col * 8;
                    let src_off = tile_off + ly * 8;
                    dst_page[dst_off..dst_off + 8].copy_from_slice(&src_page[src_off..src_off + 8]);
                }
            }
        }
    }
    out
}

/// Banked external sample ROM view for YMZ280B across `tetrisp2` and `rockn*`.
struct BankedYmzRom<'a> {
    rom: &'a [u8],
    mode: YmzBankMode,
    banks: [u8; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum YmzBankMode {
    Flat,
    Rockn1,
    Rockn2,
}

impl Ymz280bMemory for BankedYmzRom<'_> {
    #[inline]
    fn read_byte(&self, addr: u32) -> u8 {
        if self.rom.is_empty() {
            return 0xFF;
        }
        let a = (addr & 0x00FF_FFFF) as usize;
        let phys = match self.mode {
            YmzBankMode::Flat => {
                if a < self.rom.len() {
                    a
                } else {
                    a % self.rom.len()
                }
            }
            YmzBankMode::Rockn1 => {
                if a < 0x40_0000 {
                    a
                } else {
                    0x40_0000 + usize::from(self.banks[0]) * 0xC0_0000 + (a - 0x40_0000)
                }
            }
            YmzBankMode::Rockn2 => {
                if a < 0x40_0000 {
                    a
                } else if a < 0x80_0000 {
                    0x40_0000 + usize::from(self.banks[0]) * 0x40_0000 + (a - 0x40_0000)
                } else if a < 0xC0_0000 {
                    0x40_0000 + usize::from(self.banks[1]) * 0x40_0000 + (a - 0x80_0000)
                } else {
                    0x40_0000 + usize::from(self.banks[2]) * 0x40_0000 + (a - 0xC0_0000)
                }
            }
        };
        self.rom.get(phys).copied().unwrap_or(0xFF)
    }
}

/// Complete per-screen video RAM and register state (shared by primary and `rocknms` sub PCB).
struct VideoUnit {
    spriteram: Vec<u16>,
    spare_spriteram: Vec<u16>,
    priority: Vec<u8>,
    paletteram: Vec<u16>,
    palette_rgba: Vec<[u8; 4]>,
    vram_fg: Vec<u16>,
    vram_bg: Vec<u16>,
    vram_extra: Vec<u16>,
    line_ram: Vec<u16>,
    vram_rot: Vec<u16>,
    scroll_fg: [u16; 6],
    scroll_bg: [u16; 6],
    rotregs: [u16; 24],
    sysctrl: [u16; 16],
    flip_screen: bool,
    rot_ofsx: i32,
    rot_ofsy: i32,
    irq_pending: u8,
    irq_mask: u8,
}

impl VideoUnit {
    fn new() -> Self {
        Self {
            spriteram: vec![0; 0x2000],
            spare_spriteram: vec![0; 0x2000],
            priority: vec![0; 0x40000],
            paletteram: vec![0; 0x10000],
            palette_rgba: vec![[0, 0, 0, 0xFF]; 0x8000],
            vram_fg: vec![0; 0x2000],
            vram_bg: vec![0; 0x2000],
            vram_extra: vec![0; 0x1000],
            line_ram: vec![0; 0x8000],
            vram_rot: vec![0; 0x8000],
            scroll_fg: [0; 6],
            scroll_bg: [0; 6],
            rotregs: [0; 24],
            sysctrl: [0; 16],
            flip_screen: false,
            rot_ofsx: 0x400,
            rot_ofsy: 0x400,
            irq_pending: 0,
            irq_mask: 0xFF,
        }
    }

    fn reset(&mut self) {
        self.spriteram.fill(0);
        self.spare_spriteram.fill(0);
        self.priority.fill(0);
        self.paletteram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.vram_fg.fill(0);
        self.vram_bg.fill(0);
        self.vram_extra.fill(0);
        self.line_ram.fill(0);
        self.vram_rot.fill(0);
        self.scroll_fg = [0; 6];
        self.scroll_bg = [0; 6];
        self.rotregs = [0; 24];
        self.sysctrl = [0; 16];
        self.flip_screen = false;
        self.rot_ofsx = 0x400;
        self.rot_ofsy = 0x400;
        self.irq_pending = 0;
        self.irq_mask = 0xFF;
    }

    #[inline]
    fn write_palette_word(&mut self, word_off: usize, val: u16) {
        if word_off >= self.paletteram.len() {
            return;
        }
        self.paletteram[word_off] = val;
        if (word_off & 1) == 0 {
            let pen = word_off >> 1;
            if pen < self.palette_rgba.len() {
                let r = pal5bit(val >> 1);
                let g = pal5bit(val >> 6);
                let b = pal5bit(val >> 11);
                self.palette_rgba[pen] = [r, g, b, 0xFF];
            }
        }
    }

    #[inline]
    fn write_palette_byte(&mut self, byte_off: usize, val: u8) {
        let word_off = byte_off >> 1;
        if word_off >= self.paletteram.len() {
            return;
        }
        let cur = self.paletteram[word_off];
        let next = if (byte_off & 1) == 0 {
            (cur & 0x00FF) | (u16::from(val) << 8)
        } else {
            (cur & 0xFF00) | u16::from(val)
        };
        self.write_palette_word(word_off, next);
    }

    fn rebuild_palette(&mut self) {
        for pen in 0..self.palette_rgba.len() {
            let val = self.paletteram[pen * 2];
            self.palette_rgba[pen] =
                [pal5bit(val >> 1), pal5bit(val >> 6), pal5bit(val >> 11), 0xFF];
        }
    }

    fn write_sysctrl_word(&mut self, reg: usize, val: u16) {
        if reg < self.sysctrl.len() {
            self.sysctrl[reg] = val;
        }
        // Standard Jaleco sysctrl register layout:
        // reg 0: control flags (bit 0 = flip screen)
        // reg 1/2/3/etc.: IRQ ack/enable writes clear pending IRQ lines.
        match reg {
            0 => {
                self.flip_screen = (val & 0x01) != 0;
                self.rot_ofsx = if self.flip_screen { 0x053F } else { 0x0400 };
                self.rot_ofsy = if self.flip_screen { 0x04DF } else { 0x0400 };
            }
            // IRQ acknowledge registers
            2 => self.irq_pending &= !(1 << 1),
            3 => self.irq_pending &= !(1 << 2),
            4 => self.irq_pending &= !(1 << 4),
            5 => self.irq_pending &= !((val as u8) & 0x1E),
            _ => {}
        }
    }

    #[inline]
    fn current_ipl(&self) -> u8 {
        let active = self.irq_pending & self.irq_mask;
        if (active & (1 << 4)) != 0 {
            4
        } else if (active & (1 << 2)) != 0 {
            2
        } else if (active & (1 << 1)) != 0 {
            1
        } else {
            0
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        state_u16_slice(&mut self.spriteram, io);
        state_u16_slice(&mut self.spare_spriteram, io);
        io.bytes(&mut self.priority);
        state_u16_slice(&mut self.paletteram, io);
        state_u16_slice(&mut self.vram_fg, io);
        state_u16_slice(&mut self.vram_bg, io);
        state_u16_slice(&mut self.vram_extra, io);
        state_u16_slice(&mut self.line_ram, io);
        state_u16_slice(&mut self.vram_rot, io);
        state_u16_slice(&mut self.scroll_fg, io);
        state_u16_slice(&mut self.scroll_bg, io);
        state_u16_slice(&mut self.rotregs, io);
        state_u16_slice(&mut self.sysctrl, io);
        self.flip_screen.state(io);
        self.rot_ofsx.state(io);
        self.rot_ofsy.state(io);
        self.irq_pending.state(io);
        self.irq_mask.state(io);
        if io.loading() {
            self.rebuild_palette();
        }
    }
}

/// Shared mutable board state accessed by the 68000 bus(es).
struct TetrisP2State {
    variant: TetrisP2Variant,
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    work_ram: Vec<u8>,
    sub_work_ram: Vec<u8>,
    nvram: Vec<u16>,
    sub_nvram: Vec<u16>,

    main_vid: VideoUnit,
    sub_vid: VideoUnit,

    // Sound hardware
    ymz: Ymz280b,
    ymz_rom: Vec<u8>,
    ymz_mode: YmzBankMode,
    ymz_banks: [u8; 3],
    oki: Oki6295,
    oki_rom: Vec<u8>,
    oki_window: Vec<u8>,
    oki_bank_lo: u8,
    oki_bank_hi: u8,

    // Rock'n registers & dual-CPU comm
    rockn_protectdata: u16,
    rockn_adpcmbank: u16,
    rockn_soundvolume: u16,
    main2sub: u16,
    sub2main: u16,

    // Inputs & DIPs
    input: FrameInput,
    dsw: u16,
    config: DriverConfig,
    prng_state: u32,
}

impl TetrisP2State {
    fn next_rand(&mut self) -> u16 {
        self.prng_state = self.prng_state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.prng_state >> 16) as u16
    }

    fn update_oki_window(&mut self) {
        if self.oki_rom.is_empty() {
            return;
        }
        let len = self.oki_rom.len();
        let lo_base = (usize::from(self.oki_bank_lo) * 0x80000) % len;
        let hi_base =
            ((usize::from(self.oki_bank_lo) * 4 + usize::from(self.oki_bank_hi)) * 0x20000) % len;
        for i in 0..0x20000usize {
            self.oki_window[i] = self.oki_rom[(lo_base + i) % len];
            self.oki_window[0x20000 + i] = self.oki_rom[(hi_base + i) % len];
        }
    }

    fn compute_dsw(&self) -> u16 {
        match self.variant {
            TetrisP2Variant::TetrisP2World | TetrisP2Variant::TetrisP2Japan => {
                // Default from MAME: 1C_1C, Free Play OFF, Service OFF, Normal diff,
                // Vs 3 rounds, Language (English=0x0000 World / Japanese=0x0800 Japan),
                // FBI OFF, Voice ON, Demo Sounds ON, Flip OFF.
                let mut d = if self.variant == TetrisP2Variant::TetrisP2Japan {
                    0xFFFFu16
                } else {
                    0xF7FFu16
                };
                if self.config.free_play && self.variant == TetrisP2Variant::TetrisP2World {
                    d &= !0x0040;
                }
                if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
                    d &= !0x0080;
                }
                match self.config.difficulty {
                    Difficulty::Easiest | Difficulty::Easy => {
                        d &= !0x0300;
                    }
                    Difficulty::Hard => {
                        d = (d & !0x0300) | 0x0100;
                    }
                    Difficulty::Hardest => {
                        d = (d & !0x0300) | 0x0200;
                    }
                    Difficulty::Default | Difficulty::Normal => {}
                }
                if self.variant == TetrisP2Variant::TetrisP2World {
                    match self.config.region {
                        Region::Japan => d |= 0x0800,
                        Region::World | Region::Usa | Region::Europe => d &= !0x0800,
                        Region::Auto => {}
                    }
                }
                d
            }
            TetrisP2Variant::NndmSeal => {
                let mut d = 0xFFFFu16;
                if self.config.free_play {
                    d &= !0x0F00;
                }
                if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
                    d &= !0x8000;
                }
                d
            }
            TetrisP2Variant::Rockn1
            | TetrisP2Variant::Rockn2
            | TetrisP2Variant::Rockn3
            | TetrisP2Variant::RocknMs => 0xFFFFu16,
        }
    }

    fn read_players_port(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        match self.variant {
            TetrisP2Variant::TetrisP2World | TetrisP2Variant::TetrisP2Japan => {
                let mut v = 0xFFFFu16;
                if p1.has(ArcadePad::UP) {
                    v &= !0x0001;
                }
                if p1.has(ArcadePad::DOWN) {
                    v &= !0x0002;
                }
                if p1.has(ArcadePad::LEFT) {
                    v &= !0x0004;
                }
                if p1.has(ArcadePad::RIGHT) {
                    v &= !0x0008;
                }
                if p1.has(ArcadePad::BTN1) {
                    v &= !0x0010;
                }
                if p1.has(ArcadePad::BTN2) {
                    v &= !0x0020;
                }
                if p1.has(ArcadePad::BTN3) {
                    v &= !0x0040;
                }
                if p2.has(ArcadePad::UP) {
                    v &= !0x0100;
                }
                if p2.has(ArcadePad::DOWN) {
                    v &= !0x0200;
                }
                if p2.has(ArcadePad::LEFT) {
                    v &= !0x0400;
                }
                if p2.has(ArcadePad::RIGHT) {
                    v &= !0x0800;
                }
                if p2.has(ArcadePad::BTN1) {
                    v &= !0x1000;
                }
                if p2.has(ArcadePad::BTN2) {
                    v &= !0x2000;
                }
                if p2.has(ArcadePad::BTN3) {
                    v &= !0x4000;
                }
                v
            }
            TetrisP2Variant::NndmSeal => {
                let mut v = 0xFFFFu16;
                if p1.has(ArcadePad::BTN3) || p1.has(ArcadePad::START) {
                    v &= !0x0010;
                }
                if p1.has(ArcadePad::BTN4) {
                    v &= !0x0020;
                }
                if p1.has(ArcadePad::BTN1) || p1.has(ArcadePad::LEFT) {
                    v &= !0x0040;
                }
                if p1.has(ArcadePad::BTN2) || p1.has(ArcadePad::RIGHT) {
                    v &= !0x0080;
                }
                v
            }
            TetrisP2Variant::Rockn1 | TetrisP2Variant::Rockn2 | TetrisP2Variant::Rockn3 => {
                // Note: BTN1 and BTN2 are IP_ACTIVE_HIGH on Rock'n!
                let mut v = 0xFFCFu16;
                if p1.has(ArcadePad::LEFT) {
                    v &= !0x0004;
                }
                if p1.has(ArcadePad::DOWN) {
                    v &= !0x0008;
                }
                if p1.has(ArcadePad::BTN1) {
                    v |= 0x0010;
                }
                if p1.has(ArcadePad::BTN2) {
                    v |= 0x0020;
                }
                if p1.has(ArcadePad::RIGHT) {
                    v &= !0x0040;
                }
                if p1.has(ArcadePad::UP) {
                    v &= !0x0080;
                }
                v
            }
            TetrisP2Variant::RocknMs => {
                let mut v = 0xCFCCu16 | (self.sub2main & 0x0003);
                if p1.has(ArcadePad::LEFT) {
                    v &= !0x0004;
                }
                if p1.has(ArcadePad::DOWN) {
                    v &= !0x0008;
                }
                if p1.has(ArcadePad::BTN1) {
                    v |= 0x0010;
                }
                if p1.has(ArcadePad::BTN2) {
                    v |= 0x0020;
                }
                if p1.has(ArcadePad::RIGHT) {
                    v &= !0x0040;
                }
                if p1.has(ArcadePad::UP) {
                    v &= !0x0080;
                }
                if p2.has(ArcadePad::LEFT) {
                    v &= !0x0400;
                }
                if p2.has(ArcadePad::DOWN) {
                    v &= !0x0800;
                }
                if p2.has(ArcadePad::BTN1) {
                    v |= 0x1000;
                }
                if p2.has(ArcadePad::BTN2) {
                    v |= 0x2000;
                }
                if p2.has(ArcadePad::RIGHT) {
                    v &= !0x4000;
                }
                if p2.has(ArcadePad::UP) {
                    v &= !0x8000;
                }
                v
            }
        }
    }

    fn read_system_port(&mut self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        match self.variant {
            TetrisP2Variant::TetrisP2World | TetrisP2Variant::TetrisP2Japan => {
                let mut base = 0xFFFFu16;
                if p1.has(ArcadePad::START) {
                    base &= !0x0004;
                }
                if p2.has(ArcadePad::START) {
                    base &= !0x0008;
                }
                if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                    base &= !0x0020;
                }
                if p1.has(ArcadePad::COIN) {
                    base &= !0x0040;
                }
                if p2.has(ArcadePad::COIN) {
                    base &= !0x0080;
                }
                let r1 = self.next_rand();
                let r2 = self.next_rand();
                (base & 0xFCFF) | (r1 & !0xFCFF) | (1u16 << (8 + (r2 & 1)))
            }
            TetrisP2Variant::NndmSeal => {
                let mut v = 0xFFFFu16;
                if self.input.service_active || p1.has(ArcadePad::TEST) {
                    v &= !0x0010;
                }
                if p1.has(ArcadePad::SERVICE) {
                    v &= !0x0020;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x0040;
                }
                v
            }
            TetrisP2Variant::Rockn1
            | TetrisP2Variant::Rockn2
            | TetrisP2Variant::Rockn3
            | TetrisP2Variant::RocknMs => {
                let mut v = 0xFFFFu16;
                if p1.has(ArcadePad::START) {
                    v &= !0x0004;
                }
                if p2.has(ArcadePad::START) && self.variant == TetrisP2Variant::RocknMs {
                    v &= !0x0008;
                }
                if self.input.service_active || p1.has(ArcadePad::TEST) {
                    v &= !0x0010;
                }
                if p1.has(ArcadePad::SERVICE) {
                    v &= !0x0020;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x0040;
                }
                if p2.has(ArcadePad::COIN) {
                    v &= !0x0080;
                }
                v
            }
        }
    }

    fn read_print_port(&self) -> u16 {
        let mut v = 0xFFFBu16;
        if self.input.pads[0].has(ArcadePad::START) {
            v &= !0x0001;
        }
        if self.input.pads[1].has(ArcadePad::START) {
            v &= !0x0002;
        }
        v
    }

    fn write_rockn_bank(&mut self, data: u16) {
        self.rockn_adpcmbank = data;
        match self.ymz_mode {
            YmzBankMode::Rockn1 => {
                self.ymz_banks[0] = ((data >> 2) & 0x07) as u8;
            }
            YmzBankMode::Rockn2 => {
                let bank = usize::from((data & 0x003F) >> 2);
                let idx = if bank < ROCKN2_BANKTABLE.len() { bank } else { 0 };
                self.ymz_banks = ROCKN2_BANKTABLE[idx];
            }
            YmzBankMode::Flat => {}
        }
    }

    fn vram_at_800000(&self) -> bool {
        matches!(
            self.variant,
            TetrisP2Variant::Rockn2 | TetrisP2Variant::Rockn3 | TetrisP2Variant::RocknMs
        )
    }
}

/// Main 68000 bus adapter.
struct MainBus<'a> {
    st: &'a mut TetrisP2State,
}

impl MainBus<'_> {
    fn read_u16_aligned(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x000000..=0x0FFFFE => read_be_u16(&self.st.main_rom, a as usize),
            0x100000..=0x103FFE => self.st.main_vid.spriteram[((a - 0x100000) >> 1) as usize],
            0x104000..=0x107FFE => self.st.main_vid.spare_spriteram[((a - 0x104000) >> 1) as usize],
            0x108000..=0x10FFFE => read_be_u16(&self.st.work_ram, (a - 0x108000) as usize),
            0x200000..=0x23FFFE => {
                let off = ((a - 0x200000) >> 1) as usize;
                u16::from(self.st.main_vid.priority[off]) | 0xFF00
            }
            0x300000..=0x31FFFE => self.st.main_vid.paletteram[((a - 0x300000) >> 1) as usize],
            0x400000..=0x403FFE if !self.st.vram_at_800000() => {
                self.st.main_vid.vram_fg[((a - 0x400000) >> 1) as usize]
            }
            0x404000..=0x407FFE if !self.st.vram_at_800000() => {
                self.st.main_vid.vram_bg[((a - 0x404000) >> 1) as usize]
            }
            0x408000..=0x409FFE if !self.st.vram_at_800000() => {
                self.st.main_vid.vram_extra[((a - 0x408000) >> 1) as usize]
            }
            0x500000..=0x50FFFE => self.st.main_vid.line_ram[((a - 0x500000) >> 1) as usize],
            0x600000..=0x60FFFE => self.st.main_vid.vram_rot[((a - 0x600000) >> 1) as usize],
            0x650000..=0x651FFE => self.st.main_vid.vram_rot[((a - 0x650000) >> 1) as usize],
            0x800000..=0x803FFE if self.st.vram_at_800000() => {
                self.st.main_vid.vram_fg[((a - 0x800000) >> 1) as usize]
            }
            0x804000..=0x807FFE if self.st.vram_at_800000() => {
                self.st.main_vid.vram_bg[((a - 0x804000) >> 1) as usize]
            }
            0x808000..=0x809FFE if self.st.vram_at_800000() => {
                self.st.main_vid.vram_extra[((a - 0x808000) >> 1) as usize]
            }
            0x800000..=0x800002 if !self.st.vram_at_800000() => {
                if self.st.variant == TetrisP2Variant::NndmSeal {
                    u16::from(self.st.oki.read_status())
                } else {
                    let port = ((a >> 1) & 1) as u8;
                    let mem = BankedYmzRom {
                        rom: &self.st.ymz_rom,
                        mode: self.st.ymz_mode,
                        banks: self.st.ymz_banks,
                    };
                    u16::from(self.st.ymz.read_port(port, &mem))
                }
            }
            0x900000..=0x907FFE => {
                let off = (((a - 0x900000) >> 1) as usize) & 0x1FFF;
                let w = self.st.nvram[off];
                match self.st.variant {
                    TetrisP2Variant::TetrisP2World
                    | TetrisP2Variant::TetrisP2Japan
                    | TetrisP2Variant::NndmSeal => w.swap_bytes(),
                    _ => w,
                }
            }
            0xA30000 => 0xFFFF,
            0xA40000..=0xA40002 => {
                let port = ((a >> 1) & 1) as u8;
                let mem = BankedYmzRom {
                    rom: &self.st.ymz_rom,
                    mode: self.st.ymz_mode,
                    banks: self.st.ymz_banks,
                };
                u16::from(self.st.ymz.read_port(port, &mem))
            }
            0xA44000 => (self.st.rockn_adpcmbank & 0xF0FF) | (self.st.rockn_protectdata << 8),
            0xBA0000..=0xBA001E => self.st.main_vid.sysctrl[((a - 0xBA0000) >> 1) as usize],
            0xBE0000 => 0xFFFF,
            0xBE0002 => self.st.read_players_port(),
            0xBE0004 => self.st.read_system_port(),
            0xBE0006 => self.st.read_print_port(),
            0xBE0008 => self.st.dsw,
            0xBE000A => 0xFFFF,
            _ => 0xFFFF,
        }
    }

    fn write_u16_aligned(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x100000..=0x103FFE => {
                combine_u16(
                    &mut self.st.main_vid.spriteram[((a - 0x100000) >> 1) as usize],
                    val,
                    mask,
                );
            }
            0x104000..=0x107FFE => {
                combine_u16(
                    &mut self.st.main_vid.spare_spriteram[((a - 0x104000) >> 1) as usize],
                    val,
                    mask,
                );
            }
            0x108000..=0x10FFFE => {
                write_be_u16_masked(&mut self.st.work_ram, (a - 0x108000) as usize, val, mask);
            }
            0x200000..=0x23FFFE => {
                let off = ((a - 0x200000) >> 1) as usize;
                self.st.main_vid.priority[off] =
                    if (mask & 0x00FF) != 0 { val as u8 } else { (val >> 8) as u8 };
            }
            0x300000..=0x31FFFE => {
                let off = ((a - 0x300000) >> 1) as usize;
                let cur = self.st.main_vid.paletteram[off];
                let next = (cur & !mask) | (val & mask);
                self.st.main_vid.write_palette_word(off, next);
            }
            0x400000..=0x403FFE if !self.st.vram_at_800000() => {
                let off = ((a - 0x400000) >> 1) as usize;
                self.st.main_vid.vram_fg[off] = if mask == 0xFF00 { val & 0x00FF } else { val };
            }
            0x404000..=0x407FFE if !self.st.vram_at_800000() => {
                combine_u16(
                    &mut self.st.main_vid.vram_bg[((a - 0x404000) >> 1) as usize],
                    val,
                    mask,
                );
            }
            0x408000..=0x409FFE if !self.st.vram_at_800000() => {
                combine_u16(
                    &mut self.st.main_vid.vram_extra[((a - 0x408000) >> 1) as usize],
                    val,
                    mask,
                );
            }
            0x500000..=0x50FFFE => {
                combine_u16(
                    &mut self.st.main_vid.line_ram[((a - 0x500000) >> 1) as usize],
                    val,
                    mask,
                );
            }
            0x600000..=0x60FFFE => {
                combine_u16(
                    &mut self.st.main_vid.vram_rot[((a - 0x600000) >> 1) as usize],
                    val,
                    mask,
                );
            }
            0x650000..=0x651FFE => {
                combine_u16(
                    &mut self.st.main_vid.vram_rot[((a - 0x650000) >> 1) as usize],
                    val,
                    mask,
                );
            }
            0x800000..=0x803FFE if self.st.vram_at_800000() => {
                let off = ((a - 0x800000) >> 1) as usize;
                self.st.main_vid.vram_fg[off] = if mask == 0xFF00 { val & 0x00FF } else { val };
            }
            0x804000..=0x807FFE if self.st.vram_at_800000() => {
                combine_u16(
                    &mut self.st.main_vid.vram_bg[((a - 0x804000) >> 1) as usize],
                    val,
                    mask,
                );
            }
            0x808000..=0x809FFE if self.st.vram_at_800000() => {
                combine_u16(
                    &mut self.st.main_vid.vram_extra[((a - 0x808000) >> 1) as usize],
                    val,
                    mask,
                );
            }
            0x800000..=0x800002 if !self.st.vram_at_800000() => {
                if (mask & 0x00FF) != 0 {
                    if self.st.variant == TetrisP2Variant::NndmSeal {
                        self.st.oki.write(val as u8, &self.st.oki_window);
                    } else {
                        let port = ((a >> 1) & 1) as u8;
                        self.st.ymz.write_port(port, val as u8);
                    }
                }
            }
            0x900000..=0x907FFE => {
                let off = (((a - 0x900000) >> 1) as usize) & 0x1FFF;
                combine_u16(&mut self.st.nvram[off], val, mask);
            }
            0xA00000 if self.st.variant == TetrisP2Variant::RocknMs => {
                if (mask & 0x00FF) != 0 {
                    self.st.main2sub = val ^ 0xFFFF;
                }
            }
            0xA30000 => {
                self.st.rockn_soundvolume = val;
            }
            0xA40000..=0xA40002 => {
                if (mask & 0x00FF) != 0 {
                    let port = ((a >> 1) & 1) as u8;
                    self.st.ymz.write_port(port, val as u8);
                }
            }
            0xA44000 => {
                self.st.write_rockn_bank(val);
            }
            0xB40000..=0xB4000A => {
                combine_u16(
                    &mut self.st.main_vid.scroll_fg[((a - 0xB40000) >> 1) as usize],
                    val,
                    mask,
                );
            }
            0xB40010..=0xB4001A => {
                combine_u16(
                    &mut self.st.main_vid.scroll_bg[((a - 0xB40010) >> 1) as usize],
                    val,
                    mask,
                );
            }
            0xB60000..=0xB6002E => {
                combine_u16(
                    &mut self.st.main_vid.rotregs[((a - 0xB60000) >> 1) as usize],
                    val,
                    mask,
                );
            }
            0xB80000 if self.st.variant == TetrisP2Variant::NndmSeal => {
                if (mask & 0x00FF) != 0 {
                    let b = val as u8;
                    if (b & 0x04) != 0 {
                        self.st.oki_bank_lo = b & 0x03;
                    } else {
                        self.st.oki_bank_hi = b & 0x03;
                    }
                    self.st.update_oki_window();
                }
            }
            0xBA0000..=0xBA001E => {
                let reg = ((a - 0xBA0000) >> 1) as usize;
                let cur = self.st.main_vid.sysctrl[reg];
                let next = (cur & !mask) | (val & mask);
                self.st.main_vid.write_sysctrl_word(reg, next);
            }
            _ => {}
        }
    }
}

impl M68kBus for MainBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.read_u16_aligned(addr);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_u16_aligned(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x00FF_FFFF;
        if (0x300000..=0x31FFFF).contains(&a) {
            self.st.main_vid.write_palette_byte((a - 0x300000) as usize, val);
            return;
        }
        if (addr & 1) == 0 {
            self.write_u16_aligned(addr, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_u16_aligned(addr, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_u16_aligned(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        self.st.main_vid.current_ipl()
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level < 8 {
            self.st.main_vid.irq_pending &= !(1 << level);
        }
        None
    }

    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        (addr & 0x00FF_0000) == 0x00BA_0000
    }
}

/// Sub 68000 bus adapter for `rocknms` dual-board cabinet.
struct SubBus<'a> {
    st: &'a mut TetrisP2State,
}

impl SubBus<'_> {
    fn read_u16_aligned(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x000000..=0x0FFFFE => read_be_u16(&self.st.sub_rom, a as usize),
            0x100000..=0x103FFE => self.st.sub_vid.spriteram[((a - 0x100000) >> 1) as usize],
            0x104000..=0x107FFE => self.st.sub_vid.spare_spriteram[((a - 0x104000) >> 1) as usize],
            0x108000..=0x10FFFE => read_be_u16(&self.st.sub_work_ram, (a - 0x108000) as usize),
            0x200000..=0x23FFFE => {
                let off = ((a - 0x200000) >> 1) as usize;
                u16::from(self.st.sub_vid.priority[off]) | 0xFF00
            }
            0x300000..=0x31FFFE => self.st.sub_vid.paletteram[((a - 0x300000) >> 1) as usize],
            0x600000..=0x60FFFE => self.st.sub_vid.vram_rot[((a - 0x600000) >> 1) as usize],
            0x800000..=0x803FFE => self.st.sub_vid.vram_fg[((a - 0x800000) >> 1) as usize],
            0x804000..=0x807FFE => self.st.sub_vid.vram_bg[((a - 0x804000) >> 1) as usize],
            0x900000..=0x907FFE => self.st.sub_nvram[((a - 0x900000) >> 1) as usize],
            0xBA0000..=0xBA001E => self.st.sub_vid.sysctrl[((a - 0xBA0000) >> 1) as usize],
            0xBE0002 => self.st.main2sub,
            _ => 0xFFFF,
        }
    }

    fn write_u16_aligned(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x100000..=0x103FFE => {
                combine_u16(
                    &mut self.st.sub_vid.spriteram[((a - 0x100000) >> 1) as usize],
                    val,
                    mask,
                );
            }
            0x104000..=0x107FFE => {
                combine_u16(
                    &mut self.st.sub_vid.spare_spriteram[((a - 0x104000) >> 1) as usize],
                    val,
                    mask,
                );
            }
            0x108000..=0x10FFFE => {
                write_be_u16_masked(&mut self.st.sub_work_ram, (a - 0x108000) as usize, val, mask);
            }
            0x200000..=0x23FFFE => {
                let off = ((a - 0x200000) >> 1) as usize;
                self.st.sub_vid.priority[off] =
                    if (mask & 0x00FF) != 0 { val as u8 } else { (val >> 8) as u8 };
            }
            0x300000..=0x31FFFE => {
                let off = ((a - 0x300000) >> 1) as usize;
                let cur = self.st.sub_vid.paletteram[off];
                let next = (cur & !mask) | (val & mask);
                self.st.sub_vid.write_palette_word(off, next);
            }
            0x600000..=0x60FFFE => {
                combine_u16(
                    &mut self.st.sub_vid.vram_rot[((a - 0x600000) >> 1) as usize],
                    val,
                    mask,
                );
            }
            0x800000..=0x803FFE => {
                combine_u16(
                    &mut self.st.sub_vid.vram_fg[((a - 0x800000) >> 1) as usize],
                    val,
                    mask,
                );
            }
            0x804000..=0x807FFE => {
                combine_u16(
                    &mut self.st.sub_vid.vram_bg[((a - 0x804000) >> 1) as usize],
                    val,
                    mask,
                );
            }
            0x900000..=0x907FFE => {
                combine_u16(&mut self.st.sub_nvram[((a - 0x900000) >> 1) as usize], val, mask);
            }
            0xA30000 => self.st.rockn_soundvolume = val,
            0xA40000..=0xA40002 => {
                if (mask & 0x00FF) != 0 {
                    let port = ((a >> 1) & 1) as u8;
                    self.st.ymz.write_port(port, val as u8);
                }
            }
            0xA44000 => self.st.write_rockn_bank(val),
            0xB00000 | 0xBE0002 => {
                if (mask & 0x00FF) != 0 {
                    self.st.sub2main = val ^ 0xFFFF;
                }
            }
            0xB40000..=0xB4000A => {
                combine_u16(
                    &mut self.st.sub_vid.scroll_fg[((a - 0xB40000) >> 1) as usize],
                    val,
                    mask,
                );
            }
            0xB40010..=0xB4001A => {
                combine_u16(
                    &mut self.st.sub_vid.scroll_bg[((a - 0xB40010) >> 1) as usize],
                    val,
                    mask,
                );
            }
            0xB60000..=0xB6002E => {
                combine_u16(
                    &mut self.st.sub_vid.rotregs[((a - 0xB60000) >> 1) as usize],
                    val,
                    mask,
                );
            }
            0xBA0000..=0xBA001E => {
                let reg = ((a - 0xBA0000) >> 1) as usize;
                let cur = self.st.sub_vid.sysctrl[reg];
                let next = (cur & !mask) | (val & mask);
                self.st.sub_vid.write_sysctrl_word(reg, next);
            }
            _ => {}
        }
    }
}

impl M68kBus for SubBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.read_u16_aligned(addr);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_u16_aligned(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x00FF_FFFF;
        if (0x300000..=0x31FFFF).contains(&a) {
            self.st.sub_vid.write_palette_byte((a - 0x300000) as usize, val);
            return;
        }
        if (addr & 1) == 0 {
            self.write_u16_aligned(addr, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_u16_aligned(addr, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_u16_aligned(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        self.st.sub_vid.current_ipl()
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level < 8 {
            self.st.sub_vid.irq_pending &= !(1 << level);
        }
        None
    }

    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        (addr & 0x00FF_0000) == 0x00BA_0000
    }
}

/// Complete Jaleco Tetris Plus 2 arcade board driver.
pub struct TetrisP2Driver {
    desc: &'static RomSetDesc,
    cpu: M68kCpu,
    sub_cpu: Option<M68kCpu>,
    st: TetrisP2State,

    // Decoded graphics ROMs (read-only after init)
    tiles_bg: Vec<u8>,
    tiles_rot: Vec<u8>,
    tiles_fg: Vec<u8>,
    sprite_pages: Vec<u8>,
    sub_tiles_bg: Vec<u8>,
    sub_tiles_rot: Vec<u8>,
    sub_tiles_fg: Vec<u8>,
    sub_sprite_pages: Vec<u8>,

    // Reusable video/audio buffers
    fb: Framebuffer,
    pri_buf: Vec<u8>,
    mixer: AudioMixer,
    ymz_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    audio_phase: f64,
    nvram_bytes: Vec<u8>,
}

impl TetrisP2Driver {
    /// Constructs a new Jaleco Tetris Plus 2 board instance from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions (`maincpu`) are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = variant_for(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let sub_rom = rom_set.region("sub").map(ToOwned::to_owned).unwrap_or_default();
        let tiles_bg = rom_set.region("tiles_bg").map(ToOwned::to_owned).unwrap_or_default();
        let tiles_rot = rom_set.region("tiles_rot").map(ToOwned::to_owned).unwrap_or_default();
        let tiles_fg = rom_set.region("tiles_fg").map(ToOwned::to_owned).unwrap_or_default();
        let sprite_raw = rom_set.region("sprite").unwrap_or(&[]);
        let sprite_pages = decode_sprite_pages(sprite_raw);

        let sub_tiles_bg =
            rom_set.region("sub_tiles_bg").map(ToOwned::to_owned).unwrap_or_default();
        let sub_tiles_rot =
            rom_set.region("sub_tiles_rot").map(ToOwned::to_owned).unwrap_or_default();
        let sub_tiles_fg =
            rom_set.region("sub_tiles_fg").map(ToOwned::to_owned).unwrap_or_default();
        let sub_sprite_pages = decode_sprite_pages(rom_set.region("sub_sprite").unwrap_or(&[]));

        let ymz_rom = rom_set.region("ymz").map(ToOwned::to_owned).unwrap_or_default();
        let oki_rom = rom_set.region("oki").map(ToOwned::to_owned).unwrap_or_default();

        let (ymz_mode, rockn_protectdata, ymz_banks) = match variant {
            TetrisP2Variant::Rockn1 => (YmzBankMode::Rockn1, 1, [0, 0, 0]),
            TetrisP2Variant::Rockn2 => (YmzBankMode::Rockn2, 2, [0, 1, 2]),
            TetrisP2Variant::RocknMs => (YmzBankMode::Rockn1, 3, [0, 0, 0]),
            TetrisP2Variant::Rockn3 => (YmzBankMode::Rockn2, 4, [0, 1, 2]),
            _ => (YmzBankMode::Flat, 0, [0, 0, 0]),
        };

        let oki = Oki6295::new(true);

        let mut st = TetrisP2State {
            variant,
            main_rom,
            sub_rom,
            work_ram: vec![0; 0x8000],
            sub_work_ram: vec![0; 0x8000],
            nvram: vec![0; 0x2000],
            sub_nvram: vec![0; 0x4000],
            main_vid: VideoUnit::new(),
            sub_vid: VideoUnit::new(),
            ymz: Ymz280b::new(),
            ymz_rom,
            ymz_mode,
            ymz_banks,
            oki,
            oki_rom,
            oki_window: vec![0; 0x40000],
            oki_bank_lo: 0,
            oki_bank_hi: 0,
            rockn_protectdata,
            rockn_adpcmbank: 0,
            rockn_soundvolume: 0,
            main2sub: 0,
            sub2main: 0,
            input: FrameInput::default(),
            dsw: 0xFFFF,
            config: *config,
            prng_state: 0x5A3C_96E1,
        };
        st.dsw = st.compute_dsw();
        st.update_oki_window();

        let w = rom_set.desc.screen.width as usize;
        let h = rom_set.desc.screen.height as usize;
        let has_sub = variant == TetrisP2Variant::RocknMs;

        let mut drv = Self {
            desc: rom_set.desc,
            cpu: M68kCpu::new(),
            sub_cpu: if has_sub { Some(M68kCpu::new()) } else { None },
            st,
            tiles_bg,
            tiles_rot,
            tiles_fg,
            sprite_pages,
            sub_tiles_bg,
            sub_tiles_rot,
            sub_tiles_fg,
            sub_sprite_pages,
            fb: Framebuffer::new(w as u32, h as u32),
            pri_buf: vec![0; w * h],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ymz_buf: Vec::with_capacity(2048),
            oki_buf: Vec::with_capacity(1024),
            audio_phase: 0.0,
            nvram_bytes: vec![0; 0x4000],
        };
        drv.reset();
        Ok(drv)
    }

    fn sync_nvram_bytes(&mut self) {
        for (i, &w) in self.st.nvram.iter().enumerate() {
            self.nvram_bytes[i * 2] = (w >> 8) as u8;
            self.nvram_bytes[i * 2 + 1] = w as u8;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_screen_into(
        vid: &VideoUnit,
        tiles_bg: &[u8],
        tiles_rot: &[u8],
        tiles_fg: &[u8],
        sprite_pages: &[u8],
        bg_cols: usize,
        bg_rows: usize,
        bg_x_add: i32,
        rot_sub_ofs: bool,
        flip_x_screen: bool,
        fb: &mut [u8],
        pri_buf: &mut [u8],
        w: usize,
        h: usize,
        y_base: usize,
    ) {
        // Clear destination slice to pen 0 (black) and priority 0.
        let bg_rgba = vid.palette_rgba[0];
        for y in 0..h {
            let row_start = (y_base + y) * w * 4;
            for x in 0..w {
                let p = row_start + x * 4;
                fb[p..p + 4].copy_from_slice(&bg_rgba);
            }
            let p_start = (y_base + y) * w;
            pri_buf[p_start..p_start + w].fill(0);
        }

        let scroll_bg_x = (i32::from(vid.scroll_bg[0])
            .wrapping_add(bg_x_add)
            .wrapping_add(i32::from(vid.scroll_bg[2])))
            & 0xFFFF;
        let scroll_bg_y =
            (i32::from(vid.scroll_bg[3]).wrapping_add(i32::from(vid.scroll_bg[5]))) & 0xFFFF;
        let scroll_fg_x = i32::from(vid.scroll_fg[2]);
        let scroll_fg_y = i32::from(vid.scroll_fg[5]);
        let scroll_rot_x = if rot_sub_ofs {
            i32::from(vid.rotregs[0]) - vid.rot_ofsx
        } else {
            i32::from(vid.rotregs[0]) + 0x400
        };
        let scroll_rot_y = if rot_sub_ofs {
            i32::from(vid.rotregs[2]) - vid.rot_ofsy
        } else {
            i32::from(vid.rotregs[2]) + 0x400
        };

        // Determine tilemap draw order from priority RAM (tetrisp2_v.cpp).
        let mut asc_pri = 0u8;
        let mut scr_pri = 0u8;
        let mut rot_pri = 0u8;
        if vid.priority[0x2B00 / 2] == 0x34 {
            asc_pri += 1;
        } else {
            rot_pri += 1;
        }
        if vid.priority[0x2E00 / 2] == 0x34 {
            asc_pri += 1;
        } else {
            scr_pri += 1;
        }
        if vid.priority[0x3A00 / 2] == 0x0C {
            scr_pri += 1;
        } else {
            rot_pri += 1;
        }

        for order in 0..3u8 {
            if rot_pri == order {
                draw_tilemap_8bpp(
                    &vid.vram_rot,
                    tiles_rot,
                    &vid.palette_rgba,
                    0x2000,
                    16,
                    128,
                    128,
                    scroll_rot_x,
                    scroll_rot_y,
                    vid.flip_screen,
                    1 << 1,
                    fb,
                    pri_buf,
                    w,
                    h,
                    y_base,
                );
            } else if scr_pri == order {
                draw_tilemap_8bpp(
                    &vid.vram_bg,
                    tiles_bg,
                    &vid.palette_rgba,
                    0x1000,
                    16,
                    bg_cols,
                    bg_rows,
                    scroll_bg_x,
                    scroll_bg_y,
                    vid.flip_screen,
                    1 << 0,
                    fb,
                    pri_buf,
                    w,
                    h,
                    y_base,
                );
            } else if asc_pri == order {
                draw_tilemap_8bpp(
                    &vid.vram_fg,
                    tiles_fg,
                    &vid.palette_rgba,
                    0x6000,
                    8,
                    64,
                    64,
                    scroll_fg_x,
                    scroll_fg_y,
                    vid.flip_screen,
                    1 << 2,
                    fb,
                    pri_buf,
                    w,
                    h,
                    y_base,
                );
            }
        }

        draw_tetrisp2_sprites(
            &vid.spriteram,
            &vid.priority,
            sprite_pages,
            &vid.palette_rgba,
            fb,
            pri_buf,
            w,
            h,
            y_base,
        );

        if flip_x_screen {
            for y in 0..h {
                let row = (y_base + y) * w * 4;
                for x in 0..(w / 2) {
                    let a = row + x * 4;
                    let b = row + (w - 1 - x) * 4;
                    for c in 0..4 {
                        fb.swap(a + c, b + c);
                    }
                }
            }
        }
    }

    fn render_video(&mut self) {
        let w = self.fb.width() as usize;
        let rgba = self.fb.rgba_mut();
        match self.st.variant {
            TetrisP2Variant::TetrisP2World | TetrisP2Variant::TetrisP2Japan => {
                Self::render_screen_into(
                    &self.st.main_vid,
                    &self.tiles_bg,
                    &self.tiles_rot,
                    &self.tiles_fg,
                    &self.sprite_pages,
                    64,
                    64,
                    0x0014,
                    true,
                    false,
                    rgba,
                    &mut self.pri_buf,
                    w,
                    224,
                    0,
                );
            }
            TetrisP2Variant::NndmSeal => {
                Self::render_screen_into(
                    &self.st.main_vid,
                    &self.tiles_bg,
                    &self.tiles_rot,
                    &self.tiles_fg,
                    &self.sprite_pages,
                    64,
                    64,
                    0x0014 - 4,
                    true,
                    true,
                    rgba,
                    &mut self.pri_buf,
                    w,
                    240,
                    0,
                );
            }
            TetrisP2Variant::Rockn1 | TetrisP2Variant::Rockn2 | TetrisP2Variant::Rockn3 => {
                Self::render_screen_into(
                    &self.st.main_vid,
                    &self.tiles_bg,
                    &self.tiles_rot,
                    &self.tiles_fg,
                    &self.sprite_pages,
                    256,
                    16,
                    0x0014,
                    true,
                    false,
                    rgba,
                    &mut self.pri_buf,
                    w,
                    224,
                    0,
                );
            }
            TetrisP2Variant::RocknMs => {
                // Top screen (sub video unit, 32x256 BG)
                Self::render_screen_into(
                    &self.st.sub_vid,
                    &self.sub_tiles_bg,
                    &self.sub_tiles_rot,
                    &self.sub_tiles_fg,
                    &self.sub_sprite_pages,
                    32,
                    256,
                    0,
                    false,
                    false,
                    rgba,
                    &mut self.pri_buf,
                    w,
                    224,
                    0,
                );
                // Bottom screen (main video unit, 256x16 BG)
                Self::render_screen_into(
                    &self.st.main_vid,
                    &self.tiles_bg,
                    &self.tiles_rot,
                    &self.tiles_fg,
                    &self.sprite_pages,
                    256,
                    16,
                    0,
                    false,
                    false,
                    rgba,
                    &mut self.pri_buf,
                    w,
                    224,
                    224,
                );
            }
        }
    }

    fn render_audio(&mut self) {
        let out_rate = f64::from(self.mixer.sample_rate());
        let exact = out_rate / self.desc.screen.refresh_hz + self.audio_phase;
        let out_frames = exact.floor() as usize;
        self.audio_phase = exact - out_frames as f64;
        self.mixer.begin_frame(out_frames);

        if self.st.variant == TetrisP2Variant::NndmSeal {
            let oki_frames =
                ((OKI_SAMPLE_RATE / self.desc.screen.refresh_hz).round() as usize).max(1);
            self.oki_buf.clear();
            for _ in 0..oki_frames {
                self.oki_buf.push(self.st.oki.step_sample(&self.st.oki_window));
            }
            self.mixer.mix_resampled_mono(&self.oki_buf, route(1.0, MSM6295));
        } else {
            // YMZ280B at 16.9344 MHz runs at native 44,100 Hz stereo!
            let ymz_frames = out_frames;
            self.ymz_buf.clear();
            let mem = BankedYmzRom {
                rom: &self.st.ymz_rom,
                mode: self.st.ymz_mode,
                banks: self.st.ymz_banks,
            };
            for _ in 0..ymz_frames {
                let (l, r) = self.st.ymz.step_sample_stereo(&mem);
                self.ymz_buf.push(l);
                self.ymz_buf.push(r);
            }
            self.mixer.mix_resampled_stereo(&self.ymz_buf, 256);
        }
        let _ = self.mixer.finish_frame(false);
    }
}

impl ArcadeDriver for TetrisP2Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.st.variant {
            TetrisP2Variant::NndmSeal => {
                "Jaleco Tetris Plus 2 (Nandemo Seal) | 12 MHz 68000 | OKI6295 | 384x240".into()
            }
            TetrisP2Variant::RocknMs => {
                "Jaleco Rock'n MegaSession | Dual 12 MHz 68000 | YMZ280B | Dual 320x224".into()
            }
            TetrisP2Variant::Rockn1 | TetrisP2Variant::Rockn2 | TetrisP2Variant::Rockn3 => {
                "Jaleco Rock'n Tread | 12 MHz 68000 | Banked YMZ280B | 320x224 ROT270".into()
            }
            TetrisP2Variant::TetrisP2World | TetrisP2Variant::TetrisP2Japan => {
                "Jaleco Tetris Plus 2 | 12 MHz 68000 | YMZ280B | 320x224".into()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.st.input = *input;
        self.st.dsw = self.st.compute_dsw();

        let (scanlines, vblank_line) = if self.st.variant == TetrisP2Variant::NndmSeal {
            (SCANLINES_NNDM, VBLANK_LINE_NNDM)
        } else {
            (SCANLINES_320, VBLANK_LINE_320)
        };

        let speed_pct = u64::from(self.st.config.cpu_speed_percent.clamp(25, 400));
        let cycles_per_frame =
            ((M68K_CLOCK_HZ as f64 / self.desc.screen.refresh_hz).round() as u64) * speed_pct / 100;
        let cycles_per_line = (cycles_per_frame / u64::from(scanlines)).max(1);

        for line in 0..scanlines {
            if line == 0 {
                // Field / start-of-frame IRQ1.
                self.st.main_vid.irq_pending |= 1 << 1;
                self.cpu.invalidate_irq_cache();
                if let Some(sub) = self.sub_cpu.as_mut() {
                    self.st.sub_vid.irq_pending |= 1 << 1;
                    sub.invalidate_irq_cache();
                }
            } else if line == 112 {
                // Programmable timer IRQ4.
                self.st.main_vid.irq_pending |= 1 << 4;
                self.cpu.invalidate_irq_cache();
                if let Some(sub) = self.sub_cpu.as_mut() {
                    self.st.sub_vid.irq_pending |= 1 << 4;
                    sub.invalidate_irq_cache();
                }
            } else if line == vblank_line {
                // VBLANK triggers IRQ2 on main (and sub on rocknms).
                self.st.main_vid.irq_pending |= 1 << 2;
                self.cpu.invalidate_irq_cache();
                if let Some(sub) = self.sub_cpu.as_mut() {
                    self.st.sub_vid.irq_pending |= 1 << 2;
                    sub.invalidate_irq_cache();
                }
            }

            let target = self.cpu.cycles().wrapping_add(cycles_per_line);
            {
                let mut bus = MainBus { st: &mut self.st };
                self.cpu.run(&mut bus, target);
            }
            if let Some(sub) = self.sub_cpu.as_mut() {
                let sub_target = sub.cycles().wrapping_add(cycles_per_line);
                let mut bus = SubBus { st: &mut self.st };
                sub.run(&mut bus, sub_target);
            }
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.render_audio();
        }
        self.sync_nvram_bytes();
    }

    fn reset(&mut self) {
        self.st.work_ram.fill(0);
        self.st.sub_work_ram.fill(0);
        self.st.main_vid.reset();
        self.st.sub_vid.reset();
        self.st.ymz.reset();
        self.st.oki.reset();
        self.st.oki.set_pin7(true);
        self.st.oki_bank_lo = 0;
        self.st.oki_bank_hi = 0;
        self.st.update_oki_window();
        self.st.rockn_adpcmbank = 0;
        self.st.rockn_soundvolume = 0;
        self.st.ymz_banks = match self.st.ymz_mode {
            YmzBankMode::Rockn2 => [0, 1, 2],
            _ => [0, 0, 0],
        };
        self.st.main2sub = 0;
        self.st.sub2main = 0;
        self.st.prng_state = 0x5A3C_96E1;
        self.mixer.reset();
        self.audio_phase = 0.0;

        {
            let mut bus = MainBus { st: &mut self.st };
            self.cpu.reset(&mut bus);
        }
        if let Some(sub) = self.sub_cpu.as_mut() {
            let mut bus = SubBus { st: &mut self.st };
            sub.reset(&mut bus);
        }
        self.sync_nvram_bytes();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.st.config = *config;
        self.st.dsw = self.st.compute_dsw();
    }

    fn fast_boot_frames(&self) -> usize {
        60
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        if let Some(sub) = self.sub_cpu.as_mut() {
            sub.state(io);
        }
        io.bytes(&mut self.st.work_ram);
        io.bytes(&mut self.st.sub_work_ram);
        state_u16_slice(&mut self.st.nvram, io);
        state_u16_slice(&mut self.st.sub_nvram, io);
        self.st.main_vid.state(io);
        self.st.sub_vid.state(io);
        self.st.ymz.state(io);
        io.bytes(&mut self.st.ymz_banks);
        self.st.oki.state(io);
        self.st.oki_bank_lo.state(io);
        self.st.oki_bank_hi.state(io);
        self.st.rockn_protectdata.state(io);
        self.st.rockn_adpcmbank.state(io);
        self.st.rockn_soundvolume.state(io);
        self.st.main2sub.state(io);
        self.st.sub2main.state(io);
        self.st.dsw.state(io);
        self.st.prng_state.state(io);
        self.audio_phase.state(io);
        self.mixer.state(io);
        if io.loading() {
            self.st.update_oki_window();
            self.sync_nvram_bytes();
        }
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.nvram_bytes)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let count = (data.len() / 2).min(self.st.nvram.len());
        for i in 0..count {
            self.st.nvram[i] = u16::from_be_bytes([data[i * 2], data[i * 2 + 1]]);
        }
        self.sync_nvram_bytes();
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.st.work_ram)
    }
}

/// Constructs a Jaleco Tetris Plus 2 board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(TetrisP2Driver::new(rom_set, config)?))
}

#[allow(clippy::too_many_arguments)]
fn draw_tilemap_8bpp(
    vram: &[u16],
    tiles: &[u8],
    palette: &[[u8; 4]],
    pal_base: usize,
    tile_size: usize,
    cols: usize,
    rows: usize,
    scroll_x: i32,
    scroll_y: i32,
    flip_screen: bool,
    pri_bit: u8,
    fb: &mut [u8],
    pri_buf: &mut [u8],
    w: usize,
    h: usize,
    y_base: usize,
) {
    if tiles.is_empty() {
        return;
    }
    let tile_bytes = tile_size * tile_size;
    let num_tiles = tiles.len() / tile_bytes;
    if num_tiles == 0 {
        return;
    }
    let map_w = (cols * tile_size) as i32;
    let map_h = (rows * tile_size) as i32;
    let mask_x = map_w - 1;
    let mask_y = map_h - 1;
    let shift = if tile_size == 16 { 4 } else { 3 };
    let px_mask = tile_size - 1;

    for sy in 0..h {
        let map_y = if flip_screen {
            ((h - 1 - sy) as i32 + scroll_y) & mask_y
        } else {
            (sy as i32 + scroll_y) & mask_y
        } as usize;
        let ty = map_y >> shift;
        let ly = map_y & px_mask;
        let vram_row = ty * cols;
        let dst_row = (y_base + sy) * w;

        for sx in 0..w {
            let map_x = if flip_screen {
                ((w - 1 - sx) as i32 + scroll_x) & mask_x
            } else {
                (sx as i32 + scroll_x) & mask_x
            } as usize;
            let tx = map_x >> shift;
            let lx = map_x & px_mask;
            let entry = (vram_row + tx) * 2;
            if entry + 1 >= vram.len() {
                continue;
            }
            let code = usize::from(vram[entry]) % num_tiles;
            let color = usize::from(vram[entry + 1] & 0x0F);
            let pen = tiles[code * tile_bytes + ly * tile_size + lx];
            if pen == 0 {
                continue;
            }
            let pal_idx = (pal_base + color * 256 + usize::from(pen)) & 0x7FFF;
            let dst_idx = (dst_row + sx) * 4;
            fb[dst_idx..dst_idx + 4].copy_from_slice(&palette[pal_idx]);
            pri_buf[dst_row + sx] |= pri_bit;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_tetrisp2_sprites(
    spriteram: &[u16],
    priority_ram: &[u8],
    sprite_pages: &[u8],
    palette: &[[u8; 4]],
    fb: &mut [u8],
    pri_buf: &mut [u8],
    w: usize,
    h: usize,
    y_base: usize,
) {
    let page_bytes = 256 * 256;
    let num_pages = sprite_pages.len() / page_bytes;
    if num_pages == 0 || spriteram.len() < 16 {
        return;
    }

    let limit = spriteram.len().saturating_sub(8);
    let mut off = 0usize;
    while off < limit {
        let w0 = spriteram[off];
        off += 8;

        // Bit 2 = draw enable (0 = disabled).
        if (w0 & 0x0004) == 0 {
            continue;
        }

        let flipx = (w0 & 0x0001) != 0;
        let flipy = (w0 & 0x0002) != 0;
        let pri = usize::from(w0 & 0x00F0);

        let w1 = spriteram[off - 7];
        let w2 = spriteram[off - 6];
        let w3 = spriteram[off - 5];
        let w4 = spriteram[off - 4];
        let w5 = spriteram[off - 3];

        let tx = usize::from(w1 & 0x00FF);
        let ty = usize::from((w1 >> 8) & 0x00FF);
        let code = usize::from(w2 & 0x0FFF) % num_pages;
        let color = usize::from((w2 >> 12) & 0x000F);
        let xsize = usize::from(w3 & 0x00FF) + 1;
        let ysize = usize::from((w3 >> 8) & 0x00FF) + 1;

        let sy = (i32::from(((w4 & 0x03FF) as i16) << 6)) >> 6;
        let sx = (i32::from(((w5 & 0x07FF) as i16) << 5)) >> 5;

        let mut primask = 0u8;
        if priority_ram.len() >= 0x2000 {
            if (priority_ram[(pri | 0x0A00 | 0x1500) >> 1] & 0x38) != 0 {
                primask |= 1 << 0;
            }
            if (priority_ram[(pri | 0x0A00 | 0x1400) >> 1] & 0x38) != 0 {
                primask |= 1 << 1;
            }
            if (priority_ram[(pri | 0x0A00 | 0x1100) >> 1] & 0x38) != 0 {
                primask |= 1 << 2;
            }
            if (priority_ram[(pri | 0x0A00 | 0x1000) >> 1] & 0x38) != 0 {
                primask |= 1 << 3;
            }
            if (priority_ram[(pri | 0x0A00 | 0x0500) >> 1] & 0x38) != 0 {
                primask |= 1 << 4;
            }
            if (priority_ram[(pri | 0x0A00 | 0x0400) >> 1] & 0x38) != 0 {
                primask |= 1 << 5;
            }
            if (priority_ram[(pri | 0x0A00 | 0x0100) >> 1] & 0x38) != 0 {
                primask |= 1 << 6;
            }
            if (priority_ram[(pri | 0x0A00) >> 1] & 0x38) != 0 {
                primask |= 1 << 7;
            }
        }

        let page = &sprite_pages[code * page_bytes..(code + 1) * page_bytes];
        let pal_base = color * 256;

        let y0 = sy.max(0);
        let y1 = (sy + ysize as i32).min(h as i32);
        let x0 = sx.max(0);
        let x1 = (sx + xsize as i32).min(w as i32);
        if x0 >= x1 || y0 >= y1 {
            continue;
        }

        for py in y0..y1 {
            let dy = (py - sy) as usize;
            let src_y = if flipy { (ty + ysize - 1 - dy) & 0xFF } else { (ty + dy) & 0xFF };
            let src_row = src_y * 256;
            let dst_row = (y_base + py as usize) * w;
            for px in x0..x1 {
                let dx = (px - sx) as usize;
                let src_x = if flipx { (tx + xsize - 1 - dx) & 0xFF } else { (tx + dx) & 0xFF };
                let pen = page[src_row + src_x];
                if pen == 0 {
                    continue;
                }
                let p_slot = dst_row + px as usize;
                if (pri_buf[p_slot] & 0x80) != 0 {
                    continue;
                }
                let bg_pri = pri_buf[p_slot] & 0x07;
                pri_buf[p_slot] |= 0x80;
                if (primask & (1 << bg_pri)) != 0 {
                    continue;
                }
                let pal_idx = (pal_base + usize::from(pen)) & 0x7FFF;
                let dst_idx = p_slot * 4;
                fb[dst_idx..dst_idx + 4].copy_from_slice(&palette[pal_idx]);
            }
        }
    }
}

#[inline]
fn read_be_u16(slice: &[u8], off: usize) -> u16 {
    if off + 1 < slice.len() { u16::from_be_bytes([slice[off], slice[off + 1]]) } else { 0xFFFF }
}

#[inline]
fn write_be_u16_masked(slice: &mut [u8], off: usize, val: u16, mask: u16) {
    if off + 1 < slice.len() {
        if (mask & 0xFF00) != 0 {
            slice[off] = (val >> 8) as u8;
        }
        if (mask & 0x00FF) != 0 {
            slice[off + 1] = val as u8;
        }
    }
}

#[inline]
fn combine_u16(dst: &mut u16, val: u16, mask: u16) {
    *dst = (*dst & !mask) | (val & mask);
}

pub(crate) fn state_u16_slice(slice: &mut [u16], io: &mut StateIo) {
    for v in slice.iter_mut() {
        v.state(io);
    }
}
