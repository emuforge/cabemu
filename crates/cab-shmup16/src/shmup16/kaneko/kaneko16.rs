//! Kaneko 16-bit arcade board driver (`kaneko/kaneko16.cpp`).
//!
//! Supports all 37 sets across:
//! - The Berlin Wall / Pack'n Bang Bang (68k + VU002 + VIEW2 + 15bpp encrypted bitmap + 2x YM2149 + OKI6295)
//! - Magical Crystals / Explosive Breaker (68k + VU002 + 2x VIEW2 + 2x YM2149 + OKI6295 + 93C46 EEPROM)
//! - Blaze On / Wing Force (68k + Z80 + YM2151 + optional OKI6295 + VU002 + VIEW2)
//! - Great 1000 Miles Rally 1 & 2 / Blood Warrior / Bonk's Adventure (68k + Toybox MCU HLE + KC002 8bpp + 2x VIEW2 + 2x OKI6295 + CALC1)
//! - Shogun Warriors / B.Rap Boys (68k + CALC3 MCU HLE + VU002 + VIEW2 + 2x OKI6295 + CALC1)

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, YM2151, route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::chips::{
    KanekoCalc3, KanekoHit, KanekoSprite, KanekoSpriteKind, KanekoToybox, KanekoView2, pal5bit,
    state_u16_slice, xgrb555_to_rgba,
};
use super::kaneko_roms::find_meta;
use crate::drive::{Drive, Shifter};
use crate::shmup16::cave::eeprom93c46::Eeprom93c46;
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier for Kaneko 16-bit boards.
pub const DRIVER_ID: &str = "kaneko16";

/// Constructs a Kaneko 16-bit board instance.
///
/// # Errors
/// Returns an error if required ROM regions or metadata are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Kaneko16Board::new(rom_set, config)?))
}

const SHOGWARR_DEFAULT_EEPROM: [u16; 64] = [
    0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x4b41, 0x4e45, 0x4b4f, 0x2f41,
    0x544f, 0x5020, 0x3139, 0x3932, 0x4655, 0x4a49, 0x5941, 0x4d41, 0x2042, 0x5553, 0x5445, 0x5220,
    0x2053, 0x484f, 0x4755, 0x4e20, 0x5741, 0x5252, 0x494f, 0x5253, 0x636f, 0x7079, 0x7269, 0x6768,
    0x7420, 0x4b41, 0x4e45, 0x4b4f, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
    0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0xffff, 0x0000, 0x0000, 0x0000, 0x0000,
    0x0010, 0x0000, 0x0000, 0xffff,
];

const BRAPBOYS_DEFAULT_EEPROM: [u16; 64] = [
    0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0005, 0x0006, 0x2030,
    0x0003, 0x6818, 0x0101, 0x0101, 0x0101, 0x0001, 0x0004, 0x0008, 0x4b41, 0x4e45, 0x4b4f, 0x2020,
    0x4265, 0x2052, 0x6170, 0x2042, 0x6f79, 0x7300, 0x3030, 0x302e, 0x3038, 0x10ff, 0xffff, 0xffff,
    0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff,
    0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff,
    0x0035, 0xffff, 0xffff, 0xffff,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kaneko16Variant {
    Berlwall,
    Bakubrkr,
    Mgcrystl,
    Blazeon,
    Wingforc,
    Gtmr,
    Gtmre,
    Gtmr2,
    Bloodwar,
    Bonkadv,
    Shogwarr,
    Brapboys,
}

impl Kaneko16Variant {
    /// The main CPU's clock, lines a frame, the line VBLANK starts at (after the visible area)
    /// and the frame rate as `num / den` Hz (MAME `kaneko16.cpp` machine configs).
    const fn frame_timing(self) -> (u64, u32, u32, u64, u64) {
        match self {
            Self::Berlwall | Self::Mgcrystl => (12_000_000, 256, 240, 60, 1),
            Self::Bakubrkr => (12_000_000, 256, 240, 59, 1),
            Self::Blazeon => (12_000_000, 240, 232, 60, 1),
            Self::Wingforc => (16_000_000, 240, 224, 591_854, 10_000),
            Self::Gtmr | Self::Gtmre | Self::Gtmr2 | Self::Bloodwar | Self::Bonkadv => {
                (16_000_000, 240, 0, 60, 1)
            }
            Self::Shogwarr | Self::Brapboys => (12_000_000, 240, 0, 591_854, 10_000),
        }
    }

    fn from_machine(m: &str) -> Self {
        match m {
            "berlwall" => Self::Berlwall,
            "bakubrkr" => Self::Bakubrkr,
            "mgcrystl" => Self::Mgcrystl,
            "blazeon" => Self::Blazeon,
            "wingforc" => Self::Wingforc,
            "gtmr" => Self::Gtmr,
            "gtmre" => Self::Gtmre,
            "gtmr2" => Self::Gtmr2,
            "bloodwar" => Self::Bloodwar,
            "bonkadv" => Self::Bonkadv,
            "shogwarr" => Self::Shogwarr,
            "brapboys" => Self::Brapboys,
            _ => Self::Gtmr,
        }
    }

    const fn is_toybox(self) -> bool {
        matches!(self, Self::Gtmr | Self::Gtmre | Self::Gtmr2 | Self::Bloodwar | Self::Bonkadv)
    }

    const fn is_calc3(self) -> bool {
        matches!(self, Self::Shogwarr | Self::Brapboys)
    }

    const fn has_z80(self) -> bool {
        matches!(self, Self::Blazeon | Self::Wingforc)
    }

    const fn has_ym2149(self) -> bool {
        matches!(self, Self::Berlwall | Self::Bakubrkr | Self::Mgcrystl)
    }
}

/// Banked OKI6295 ROM view (fixed window + switchable bank window).
#[derive(Clone)]
pub(crate) struct BankedOkiRom {
    pub(crate) raw: Vec<u8>,
    pub(crate) window: Vec<u8>,
    fixed_size: usize,
    bank_size: usize,
    gtmr_style: bool,
    pub(crate) current_bank: u8,
}

impl BankedOkiRom {
    pub(crate) fn new(raw: Vec<u8>, fixed_size: usize, bank_size: usize, gtmr_style: bool) -> Self {
        let mut s = Self {
            raw,
            window: vec![0; 0x40000],
            fixed_size,
            bank_size,
            gtmr_style,
            current_bank: 0,
        };
        if !s.raw.is_empty() {
            let init_len = s.raw.len().min(0x40000);
            s.window[..init_len].copy_from_slice(&s.raw[..init_len]);
            if s.bank_size > 0 {
                s.set_bank(0);
            }
        }
        s
    }

    pub(crate) fn set_bank(&mut self, bank: u8) {
        self.current_bank = bank;
        if self.raw.is_empty() || self.bank_size == 0 {
            return;
        }
        let fixed = self.fixed_size.min(0x40000);
        if fixed > 0 {
            let flen = fixed.min(self.raw.len());
            self.window[..flen].copy_from_slice(&self.raw[..flen]);
        }
        let dst_start = fixed;
        let dst_len = self.bank_size.min(0x40000usize.saturating_sub(dst_start));
        let src_off = if self.gtmr_style {
            let bank_offs = self.fixed_size / self.bank_size;
            let b = usize::from(bank);
            if b < bank_offs {
                self.fixed_size
            } else {
                self.fixed_size + (b - bank_offs) * self.bank_size
            }
        } else {
            self.fixed_size + usize::from(bank) * self.bank_size
        };
        let src_off = if self.raw.len() > self.bank_size {
            if src_off + dst_len <= self.raw.len() { src_off } else { self.raw.len() - dst_len }
        } else {
            0
        };
        if src_off + dst_len <= self.raw.len() {
            self.window[dst_start..dst_start + dst_len]
                .copy_from_slice(&self.raw[src_off..src_off + dst_len]);
        }
    }
}

struct Kaneko16State {
    variant: Kaneko16Variant,
    main_rom: Vec<u8>,
    work_ram: Vec<u8>,
    extra_ram: Vec<u8>,
    mcu_ram: Vec<u8>,
    palette_raw: Vec<u16>,
    palette_rgba: Vec<[u8; 4]>,
    spriteram_live: Vec<u16>,
    spriteram_buf: Vec<u16>,
    spriteregs2: [u16; 0x10],

    view2_0: KanekoView2,
    view2_1: Option<KanekoView2>,
    view2_2_pri: bool,
    sprite: KanekoSprite,
    disp_enable: u16,

    bg15_screens: Vec<u16>,
    bg15_scroll: u16,
    bg15_select: u8,
    bg15_bright: u8,

    eeprom: Eeprom93c46,
    hit: KanekoHit,
    toybox: Option<KanekoToybox>,
    calc3: Option<KanekoCalc3>,

    ym2149: [Ym2149; 2],
    oki0: Oki6295,
    oki1: Oki6295,
    oki0_rom: BankedOkiRom,
    oki1_rom: BankedOkiRom,
    has_oki0: bool,
    has_oki1: bool,
    oki0_rate: f64,
    oki1_rate: f64,
    ym2149_clock: f64,

    sound_rom: Vec<u8>,
    sound_ram: Vec<u8>,
    sound_latch: u8,
    sound_nmi_pending: bool,
    ym2151: Ym2151,
    ym2151_rate: f64,
    ym2151_addr: u8,

    irq_mask: u8,
    input: FrameInput,
    wheel_val: u8,
}

impl Kaneko16State {
    fn read_u16_be(buf: &[u8], off: usize) -> u16 {
        let a = off & (buf.len() - 2);
        u16::from_be_bytes([buf[a], buf[a + 1]])
    }

    fn write_u16_be(buf: &mut [u8], off: usize, val: u16, mask: u16) {
        let a = off & (buf.len() - 2);
        if (mask & 0xff00) != 0 {
            buf[a] = (val >> 8) as u8;
        }
        if (mask & 0x00ff) != 0 {
            buf[a + 1] = (val & 0xff) as u8;
        }
    }

    fn read_palette(&self, byte_off: usize) -> u16 {
        let idx = (byte_off >> 1) & (self.palette_raw.len() - 1);
        self.palette_raw[idx]
    }

    fn write_palette(&mut self, byte_off: usize, val: u16, mask: u16) {
        let idx = (byte_off >> 1) & (self.palette_raw.len() - 1);
        let next = (self.palette_raw[idx] & !mask) | (val & mask);
        self.palette_raw[idx] = next;
        self.palette_rgba[idx] = xgrb555_to_rgba(next);
    }

    fn berlwall_spr_offset(word_off: usize) -> usize {
        let o = word_off & 0x0fff;
        let b2 = (o >> 2) & 1;
        let b11_3 = (o >> 3) & 0x1ff;
        let b1_0 = o & 3;
        ((b2 << 11) | (b11_3 << 2) | b1_0) ^ 0x800
    }

    fn berlwall_reg_offset(word_off: usize) -> Option<usize> {
        if (word_off & 0x04) != 0 {
            return None;
        }
        let b4_3 = (word_off >> 3) & 3;
        let b1_0 = word_off & 3;
        Some((b4_3 << 2) | b1_0)
    }

    fn player_bits(&self, p: usize, extra_btn4: bool) -> u16 {
        let pad = self.input.pads[p];
        let mut bits: u16 = 0xff00;
        let is_gtmr = matches!(
            self.variant,
            Kaneko16Variant::Gtmr | Kaneko16Variant::Gtmre | Kaneko16Variant::Gtmr2
        );
        if is_gtmr && p == 0 {
            // The driving layout (`cab_board::drive`): the stick or the D-pad steers, R2/A is
            // the gas and L2/B the brake; up and down do nothing. The games accelerate on
            // button 2 and brake on button 1 (GTMR's "Press ACCELERATOR" screen leaves on
            // button 2, GTMR 2 revs its engine on button 2).
            let drive = Drive::read(&self.input, 0);
            for (held, bit) in [
                (drive.left_on(), 0x0400),
                (drive.right_on(), 0x0800),
                (drive.gas_on(), 0x2000),
                (drive.brake_on(), 0x1000),
            ] {
                if held {
                    bits &= !bit;
                }
            }
            return bits;
        }

        if pad.has(ArcadePad::UP) {
            bits &= !0x0100;
        }
        if pad.has(ArcadePad::DOWN) {
            bits &= !0x0200;
        }
        if pad.has(ArcadePad::LEFT) {
            bits &= !0x0400;
        }
        if pad.has(ArcadePad::RIGHT) {
            bits &= !0x0800;
        }
        if pad.has(ArcadePad::BTN1) {
            bits &= !0x1000;
        }
        if pad.has(ArcadePad::BTN2) {
            bits &= !0x2000;
        }
        match self.variant {
            Kaneko16Variant::Blazeon
            | Kaneko16Variant::Wingforc
            | Kaneko16Variant::Shogwarr
            | Kaneko16Variant::Brapboys => {
                if pad.has(ArcadePad::START) {
                    bits &= !0x4000;
                }
                if pad.has(ArcadePad::COIN) {
                    bits &= !0x8000;
                }
            }
            _ => {
                if pad.has(ArcadePad::BTN3) {
                    bits &= !0x4000;
                }
                if extra_btn4 && pad.has(ArcadePad::BTN4) {
                    bits &= !0x8000;
                }
            }
        }
        bits
    }

    fn system_bits_std(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v: u16 = 0xffff;
        if p1.has(ArcadePad::START) {
            v &= !0x0100;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x0200;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x0400;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x0800;
        }
        if self.input.service_active || p1.has(ArcadePad::TEST) {
            v &= !0x1000;
        }
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x4000;
        }
        v
    }

    fn read_port(&self, idx: usize) -> u16 {
        match self.variant {
            Kaneko16Variant::Berlwall | Kaneko16Variant::Bakubrkr | Kaneko16Variant::Mgcrystl => {
                match idx {
                    0 => self.player_bits(0, false) | 0x00ff,
                    1 => self.player_bits(1, false) | 0x00ff,
                    2 => self.system_bits_std(),
                    _ => 0xffff,
                }
            }
            Kaneko16Variant::Blazeon | Kaneko16Variant::Wingforc => match idx {
                0 => self.player_bits(0, false) | 0x00ff,
                1 => self.player_bits(1, false) | 0x00ff,
                2 => 0xffff,
                3 => {
                    let mut v: u16 = 0xffff;
                    if self.input.pads[0].has(ArcadePad::SERVICE) {
                        v &= !0x8000;
                    }
                    if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
                        v &= !0x2000;
                    }
                    v
                }
                _ => 0xffff,
            },
            Kaneko16Variant::Bloodwar => match idx {
                0 => self.player_bits(0, true) | 0x00ff,
                1 => self.player_bits(1, false) | 0x00ff,
                2 => self.system_bits_std(),
                3 => {
                    let mut v: u16 = 0xffff;
                    if self.input.pads[1].has(ArcadePad::BTN4) {
                        v &= !0x0400;
                    }
                    v
                }
                _ => 0xffff,
            },
            Kaneko16Variant::Bonkadv => match idx {
                0 => self.player_bits(0, true) | 0x00ff,
                1 => self.player_bits(1, true) | 0x00ff,
                2 => self.system_bits_std(),
                _ => 0xffff,
            },
            Kaneko16Variant::Gtmr | Kaneko16Variant::Gtmre | Kaneko16Variant::Gtmr2 => match idx {
                0 => self.player_bits(0, false) | 0x00ff,
                1 => self.player_bits(1, false) | 0x00ff,
                2 => self.system_bits_std(),
                3 => {
                    let mut v: u16 = 0xffff;
                    if self.input.pads[0].has(ArcadePad::BTN3) {
                        v &= !0x4000;
                    }
                    v
                }
                _ => 0xffff,
            },
            Kaneko16Variant::Shogwarr | Kaneko16Variant::Brapboys => match idx {
                0 => self.player_bits(0, false) | 0x00ff,
                1 => self.player_bits(1, false) | 0x00ff,
                2 => {
                    let p1 = self.input.pads[0];
                    let p2 = self.input.pads[1];
                    let mut v: u16 = 0xffff;
                    if p1.has(ArcadePad::START) {
                        v &= !0x0100;
                    }
                    if p2.has(ArcadePad::START) {
                        v &= !0x0200;
                    }
                    if p1.has(ArcadePad::BTN4) {
                        v &= !0x0400;
                    }
                    if p1.has(ArcadePad::BTN3) {
                        v &= !0x0800;
                    }
                    if p2.has(ArcadePad::BTN3) {
                        v &= !0x1000;
                    }
                    if p2.has(ArcadePad::BTN4) {
                        v &= !0x2000;
                    }
                    if p1.has(ArcadePad::SERVICE) {
                        v &= !0x4000;
                    }
                    v
                }
                _ => 0xffff,
            },
        }
    }

    fn dsw1_toybox(&self) -> u16 {
        match self.variant {
            Kaneko16Variant::Bloodwar => 0xfe00,
            Kaneko16Variant::Bonkadv => 0xef00,
            Kaneko16Variant::Gtmr | Kaneko16Variant::Gtmre | Kaneko16Variant::Gtmr2 => 0xff00,
            _ => 0xff00,
        }
    }

    fn dsw_calc3(&self) -> u8 {
        match self.variant {
            Kaneko16Variant::Shogwarr => 0xe7,
            Kaneko16Variant::Brapboys => 0xff,
            _ => 0xff,
        }
    }

    fn read16_bus(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00ff_fffe;
        match self.variant {
            Kaneko16Variant::Berlwall => match a {
                0x00_0000..=0x03_ffff => Self::read_u16_be(&self.main_rom, a as usize),
                0x20_0000..=0x20_ffff => {
                    Self::read_u16_be(&self.work_ram, (a - 0x20_0000) as usize)
                }
                0x30_e000..=0x30_ffff => {
                    let idx = Self::berlwall_spr_offset(((a - 0x30_e000) >> 1) as usize);
                    self.spriteram_live[idx]
                }
                0x40_0000..=0x40_0fff => self.read_palette((a - 0x40_0000) as usize),
                0x48_0000 => self.bg15_scroll,
                0x50_0000 => u16::from(self.bg15_bright),
                0x58_0000 => u16::from(self.bg15_select),
                0x60_0000..=0x60_003e => {
                    if let Some(ro) = Self::berlwall_reg_offset(((a - 0x60_0000) >> 1) as usize) {
                        self.sprite.regs_read16(ro * 2)
                    } else {
                        0
                    }
                }
                0x68_0000..=0x68_0006 => self.read_port(((a - 0x68_0000) >> 1) as usize),
                0x78_0000 => 0xffff,
                0x80_0000..=0x80_001e => {
                    let reg = ((a - 0x80_0000) >> 1) as u8;
                    if reg == 14 {
                        0x00ff
                    } else if reg == 15 {
                        if self.input.service_active { 0x007f } else { 0x00ff }
                    } else {
                        u16::from(self.ym2149[0].read(reg))
                    }
                }
                0x80_0200..=0x80_021e => {
                    let reg = ((a - 0x80_0200) >> 1) as u8;
                    u16::from(self.ym2149[1].read(reg))
                }
                0x80_0400 => {
                    let st = u16::from(self.oki0.read_status());
                    st | (st << 8)
                }
                0xc0_0000..=0xc0_3ffe => self.view2_0.vram_read16((a - 0xc0_0000) as usize),
                0xd0_0000..=0xd0_001e => self.view2_0.regs_read16((a - 0xd0_0000) as usize),
                _ => 0,
            },
            Kaneko16Variant::Bakubrkr => match a {
                0x00_0000..=0x07_ffff => Self::read_u16_be(&self.main_rom, a as usize),
                0x10_0000..=0x10_ffff => {
                    Self::read_u16_be(&self.work_ram, (a - 0x10_0000) as usize)
                }
                0x40_0000..=0x40_001e => {
                    let reg = ((a - 0x40_0000) >> 1) as u8;
                    u16::from(self.ym2149[0].read(reg))
                }
                0x40_0200..=0x40_021e => {
                    let reg = ((a - 0x40_0200) >> 1) as u8;
                    if reg == 14 {
                        u16::from(self.eeprom.do_read())
                    } else {
                        u16::from(self.ym2149[1].read(reg))
                    }
                }
                0x40_0400 => u16::from(self.oki0.read_status()),
                0x50_0000..=0x50_3ffe => self.view2_0.vram_read16((a - 0x50_0000) as usize),
                0x58_0000..=0x58_3ffe => {
                    self.view2_1.as_ref().map_or(0, |v| v.vram_read16((a - 0x58_0000) as usize))
                }
                0x60_0000..=0x60_1ffe => self.spriteram_live[((a - 0x60_0000) >> 1) as usize],
                0x70_0000..=0x70_0ffe => self.read_palette((a - 0x70_0000) as usize),
                0x80_0000..=0x80_001e => self.view2_0.regs_read16((a - 0x80_0000) as usize),
                0x90_0000..=0x90_001e => self.sprite.regs_read16((a - 0x90_0000) as usize),
                0xa8_0000 => 0xffff,
                0xb0_0000..=0xb0_001e => {
                    self.view2_1.as_ref().map_or(0, |v| v.regs_read16((a - 0xb0_0000) as usize))
                }
                0xe0_0000..=0xe0_0006 => self.read_port(((a - 0xe0_0000) >> 1) as usize),
                _ => 0,
            },
            Kaneko16Variant::Mgcrystl => match a {
                0x00_0000..=0x07_ffff => Self::read_u16_be(&self.main_rom, a as usize),
                0x30_0000..=0x30_ffff => {
                    Self::read_u16_be(&self.work_ram, (a - 0x30_0000) as usize)
                }
                0x40_0000..=0x40_001e => {
                    let reg = ((a - 0x40_0000) >> 1) as u8;
                    u16::from(self.ym2149[0].read(reg))
                }
                0x40_0200..=0x40_021e => {
                    let reg = ((a - 0x40_0200) >> 1) as u8;
                    if reg == 14 {
                        u16::from(self.eeprom.do_read())
                    } else {
                        u16::from(self.ym2149[1].read(reg))
                    }
                }
                0x40_0400 => u16::from(self.oki0.read_status()),
                0x50_0000..=0x50_0ffe => self.read_palette((a - 0x50_0000) as usize),
                0x60_0000..=0x60_3ffe => self.view2_0.vram_read16((a - 0x60_0000) as usize),
                0x68_0000..=0x68_3ffe => {
                    self.view2_1.as_ref().map_or(0, |v| v.vram_read16((a - 0x68_0000) as usize))
                }
                0x70_0000..=0x70_1ffe => self.spriteram_live[((a - 0x70_0000) >> 1) as usize],
                0x80_0000..=0x80_001e => self.view2_0.regs_read16((a - 0x80_0000) as usize),
                0x90_0000..=0x90_001e => self.sprite.regs_read16((a - 0x90_0000) as usize),
                0xa0_0000 => 0xffff,
                0xb0_0000..=0xb0_001e => {
                    self.view2_1.as_ref().map_or(0, |v| v.regs_read16((a - 0xb0_0000) as usize))
                }
                0xc0_0000..=0xc0_0006 => self.read_port(((a - 0xc0_0000) >> 1) as usize),
                _ => 0,
            },
            Kaneko16Variant::Blazeon | Kaneko16Variant::Wingforc => match a {
                0x00_0000..=0x0f_ffff => Self::read_u16_be(&self.main_rom, a as usize),
                0x30_0000..=0x30_ffff => {
                    Self::read_u16_be(&self.work_ram, (a - 0x30_0000) as usize)
                }
                0x50_0000..=0x50_0ffe => self.read_palette((a - 0x50_0000) as usize),
                0x60_0000..=0x60_3ffe => self.view2_0.vram_read16((a - 0x60_0000) as usize),
                0x70_0000..=0x70_0ffe => self.spriteram_live[((a - 0x70_0000) >> 1) as usize],
                0x80_0000..=0x80_001e => self.view2_0.regs_read16((a - 0x80_0000) as usize),
                0x90_0000..=0x90_001e => self.sprite.regs_read16((a - 0x90_0000) as usize),
                0x98_0000..=0x98_001e => self.spriteregs2[((a - 0x98_0000) >> 1) as usize],
                0xc0_0000..=0xc0_0006 => self.read_port(((a - 0xc0_0000) >> 1) as usize),
                0xe0_0000 | 0xe4_0000 | 0xe8_0000 | 0xec_0000 => 0xffff,
                _ => 0,
            },
            Kaneko16Variant::Gtmr
            | Kaneko16Variant::Gtmre
            | Kaneko16Variant::Gtmr2
            | Kaneko16Variant::Bloodwar
            | Kaneko16Variant::Bonkadv => match a {
                0x0f_fffe
                    if matches!(
                        self.variant,
                        Kaneko16Variant::Gtmr | Kaneko16Variant::Gtmre | Kaneko16Variant::Gtmr2
                    ) =>
                {
                    if self.variant == Kaneko16Variant::Gtmr2 {
                        0xffff
                    } else {
                        u16::from(self.wheel_val)
                    }
                }
                0x00_0000..=0x0f_ffff => Self::read_u16_be(&self.main_rom, a as usize),
                0x10_0000..=0x10_ffff => {
                    Self::read_u16_be(&self.work_ram, (a - 0x10_0000) as usize)
                }
                0x20_0000..=0x20_ffff => Self::read_u16_be(&self.mcu_ram, (a - 0x20_0000) as usize),
                0x30_0000..=0x30_fffe => self.read_palette((a - 0x30_0000) as usize),
                0x31_0000..=0x32_7ffe => {
                    Self::read_u16_be(&self.extra_ram, (a - 0x31_0000) as usize)
                }
                0x40_0000..=0x40_1ffe => self.spriteram_live[((a - 0x40_0000) >> 1) as usize],
                0x50_0000..=0x50_3ffe => self.view2_0.vram_read16((a - 0x50_0000) as usize),
                0x58_0000..=0x58_3ffe => {
                    self.view2_1.as_ref().map_or(0, |v| v.vram_read16((a - 0x58_0000) as usize))
                }
                0x60_0000..=0x60_001e => self.view2_0.regs_read16((a - 0x60_0000) as usize),
                0x68_0000..=0x68_001e => {
                    self.view2_1.as_ref().map_or(0, |v| v.regs_read16((a - 0x68_0000) as usize))
                }
                0x70_0000..=0x70_001e => self.sprite.regs_read16((a - 0x70_0000) as usize),
                0x80_0000 => u16::from(self.oki0.read_status()),
                0x88_0000 => u16::from(self.oki1.read_status()),
                0x90_0000..=0x90_003e => self.hit.read16(((a - 0x90_0000) >> 1) as usize),
                0xa0_0000 => 0xffff,
                0xb0_0000..=0xb0_0006 => self.read_port(((a - 0xb0_0000) >> 1) as usize),
                0xd0_0000 => 0x0000,
                _ => 0,
            },
            Kaneko16Variant::Shogwarr | Kaneko16Variant::Brapboys => match a {
                0x00_0000..=0x03_ffff => Self::read_u16_be(&self.main_rom, a as usize),
                0x10_0000..=0x10_ffff => {
                    Self::read_u16_be(&self.work_ram, (a - 0x10_0000) as usize)
                }
                0x20_0000..=0x20_ffff => Self::read_u16_be(&self.mcu_ram, (a - 0x20_0000) as usize),
                0x38_0000..=0x38_0ffe => self.read_palette((a - 0x38_0000) as usize),
                0x40_0000 => u16::from(self.oki0.read_status()),
                0x48_0000 => u16::from(self.oki1.read_status()),
                0x58_0000..=0x58_1ffe => self.spriteram_live[((a - 0x58_0000) >> 1) as usize],
                0x60_0000..=0x60_3ffe => self.view2_0.vram_read16((a - 0x60_0000) as usize),
                0x80_0000..=0x80_001e => self.view2_0.regs_read16((a - 0x80_0000) as usize),
                0x90_0000..=0x90_001e => self.sprite.regs_read16((a - 0x90_0000) as usize),
                0xa0_0000..=0xa0_007e => self.hit.read16(((a - 0xa0_0000) >> 1) as usize),
                0xa8_0000 => 0xffff,
                0xb8_0000..=0xb8_0006 => self.read_port(((a - 0xb8_0000) >> 1) as usize),
                0xd0_0000 => 0,
                _ => 0,
            },
        }
    }

    fn write16_bus(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00ff_fffe;
        match self.variant {
            Kaneko16Variant::Berlwall => match a {
                0x20_0000..=0x20_ffff => {
                    Self::write_u16_be(&mut self.work_ram, (a - 0x20_0000) as usize, val, mask);
                }
                0x30_e000..=0x30_ffff => {
                    let idx = Self::berlwall_spr_offset(((a - 0x30_e000) >> 1) as usize);
                    self.spriteram_live[idx] = (self.spriteram_live[idx] & !mask) | (val & mask);
                }
                0x40_0000..=0x40_0ffe => self.write_palette((a - 0x40_0000) as usize, val, mask),
                0x48_0000 => self.bg15_scroll = (self.bg15_scroll & !mask) | (val & mask),
                0x50_0000 => {
                    if (mask & 0x00ff) != 0 {
                        self.bg15_bright = (val & 0xff) as u8;
                    }
                }
                0x58_0000 => {
                    if (mask & 0x00ff) != 0 {
                        self.bg15_select = (val & 0xff) as u8;
                    }
                }
                0x60_0000..=0x60_003e => {
                    if let Some(ro) = Self::berlwall_reg_offset(((a - 0x60_0000) >> 1) as usize) {
                        self.sprite.regs_write16(ro * 2, val, mask);
                    }
                }
                0x80_0000..=0x80_001e => {
                    let reg = ((a - 0x80_0000) >> 1) as u8;
                    let data =
                        if (mask & 0x00ff) != 0 { (val & 0xff) as u8 } else { (val >> 8) as u8 };
                    self.ym2149[0].write(reg, data);
                }
                0x80_0200..=0x80_021e => {
                    let reg = ((a - 0x80_0200) >> 1) as u8;
                    let data =
                        if (mask & 0x00ff) != 0 { (val & 0xff) as u8 } else { (val >> 8) as u8 };
                    self.ym2149[1].write(reg, data);
                }
                0x80_0400 => {
                    let data = if mask == 0xff00 { (val >> 8) as u8 } else { (val & 0xff) as u8 };
                    self.oki0.write(data, &self.oki0_rom.window);
                }
                0xc0_0000..=0xc0_3ffe => {
                    self.view2_0.vram_write16((a - 0xc0_0000) as usize, val, mask);
                }
                0xd0_0000..=0xd0_001e => {
                    self.view2_0.regs_write16((a - 0xd0_0000) as usize, val, mask);
                }
                _ => {}
            },
            Kaneko16Variant::Bakubrkr => match a {
                0x10_0000..=0x10_ffff => {
                    Self::write_u16_be(&mut self.work_ram, (a - 0x10_0000) as usize, val, mask);
                }
                0x40_0000..=0x40_001e => {
                    let reg = ((a - 0x40_0000) >> 1) as u8;
                    let data =
                        if (mask & 0x00ff) != 0 { (val & 0xff) as u8 } else { (val >> 8) as u8 };
                    self.ym2149[0].write(reg, data);
                    if reg == 14 {
                        self.oki0_rom.set_bank(data & 0x07);
                    }
                }
                0x40_0200..=0x40_021e => {
                    let reg = ((a - 0x40_0200) >> 1) as u8;
                    let data =
                        if (mask & 0x00ff) != 0 { (val & 0xff) as u8 } else { (val >> 8) as u8 };
                    self.ym2149[1].write(reg, data);
                    if reg == 15 {
                        self.eeprom.set_cs((data & 0x01) != 0);
                    }
                }
                0x40_0400 => {
                    if (mask & 0x00ff) != 0 {
                        self.oki0.write((val & 0xff) as u8, &self.oki0_rom.window);
                    }
                }
                0x50_0000..=0x50_3ffe => {
                    self.view2_0.vram_write16((a - 0x50_0000) as usize, val, mask);
                }
                0x58_0000..=0x58_3ffe => {
                    if let Some(v) = &mut self.view2_1 {
                        v.vram_write16((a - 0x58_0000) as usize, val, mask);
                    }
                }
                0x60_0000..=0x60_1ffe => {
                    let idx = ((a - 0x60_0000) >> 1) as usize;
                    self.spriteram_live[idx] = (self.spriteram_live[idx] & !mask) | (val & mask);
                }
                0x70_0000..=0x70_0ffe => self.write_palette((a - 0x70_0000) as usize, val, mask),
                0x80_0000..=0x80_001e => {
                    self.view2_0.regs_write16((a - 0x80_0000) as usize, val, mask);
                }
                0x90_0000..=0x90_001e => {
                    self.sprite.regs_write16((a - 0x90_0000) as usize, val, mask);
                }
                0xb0_0000..=0xb0_001e => {
                    if let Some(v) = &mut self.view2_1 {
                        v.regs_write16((a - 0xb0_0000) as usize, val, mask);
                    }
                }
                0xd0_0000 if (mask & 0x00ff) != 0 => {
                    let d = (val & 0xff) as u8;
                    self.eeprom.write_lines(self.eeprom.cs(), (d & 0x01) != 0, (d & 0x02) != 0);
                }
                _ => {}
            },
            Kaneko16Variant::Mgcrystl => match a {
                0x30_0000..=0x30_ffff => {
                    Self::write_u16_be(&mut self.work_ram, (a - 0x30_0000) as usize, val, mask);
                }
                0x40_0000..=0x40_001e => {
                    let reg = ((a - 0x40_0000) >> 1) as u8;
                    let data =
                        if (mask & 0x00ff) != 0 { (val & 0xff) as u8 } else { (val >> 8) as u8 };
                    self.ym2149[0].write(reg, data);
                }
                0x40_0200..=0x40_021e => {
                    let reg = ((a - 0x40_0200) >> 1) as u8;
                    let data =
                        if (mask & 0x00ff) != 0 { (val & 0xff) as u8 } else { (val >> 8) as u8 };
                    self.ym2149[1].write(reg, data);
                    if reg == 15 {
                        self.eeprom.set_cs((data & 0x01) != 0);
                    }
                }
                0x40_0400 => {
                    if (mask & 0x00ff) != 0 {
                        self.oki0.write((val & 0xff) as u8, &self.oki0_rom.window);
                    }
                }
                0x50_0000..=0x50_0ffe => self.write_palette((a - 0x50_0000) as usize, val, mask),
                0x60_0000..=0x60_3ffe => {
                    self.view2_0.vram_write16((a - 0x60_0000) as usize, val, mask);
                }
                0x68_0000..=0x68_3ffe => {
                    if let Some(v) = &mut self.view2_1 {
                        v.vram_write16((a - 0x68_0000) as usize, val, mask);
                    }
                }
                0x70_0000..=0x70_1ffe => {
                    let idx = ((a - 0x70_0000) >> 1) as usize;
                    self.spriteram_live[idx] = (self.spriteram_live[idx] & !mask) | (val & mask);
                }
                0x80_0000..=0x80_001e => {
                    self.view2_0.regs_write16((a - 0x80_0000) as usize, val, mask);
                }
                0x90_0000..=0x90_001e => {
                    self.sprite.regs_write16((a - 0x90_0000) as usize, val, mask);
                }
                0xb0_0000..=0xb0_001e => {
                    if let Some(v) = &mut self.view2_1 {
                        v.regs_write16((a - 0xb0_0000) as usize, val, mask);
                    }
                }
                0xd0_0000 if (mask & 0x00ff) != 0 => {
                    let d = (val & 0xff) as u8;
                    self.eeprom.write_lines(self.eeprom.cs(), (d & 0x01) != 0, (d & 0x02) != 0);
                }
                _ => {}
            },
            Kaneko16Variant::Blazeon | Kaneko16Variant::Wingforc => match a {
                0x30_0000..=0x30_ffff => {
                    Self::write_u16_be(&mut self.work_ram, (a - 0x30_0000) as usize, val, mask);
                }
                0x50_0000..=0x50_0ffe => self.write_palette((a - 0x50_0000) as usize, val, mask),
                0x60_0000..=0x60_3ffe => {
                    self.view2_0.vram_write16((a - 0x60_0000) as usize, val, mask);
                }
                0x70_0000..=0x70_0ffe => {
                    let idx = ((a - 0x70_0000) >> 1) as usize;
                    self.spriteram_live[idx] = (self.spriteram_live[idx] & !mask) | (val & mask);
                }
                0x80_0000..=0x80_001e => {
                    self.view2_0.regs_write16((a - 0x80_0000) as usize, val, mask);
                }
                0x90_0000..=0x90_001e => {
                    self.sprite.regs_write16((a - 0x90_0000) as usize, val, mask);
                }
                0x98_0000..=0x98_001e => {
                    let idx = ((a - 0x98_0000) >> 1) as usize;
                    self.spriteregs2[idx] = (self.spriteregs2[idx] & !mask) | (val & mask);
                }
                0xe0_0000 if (mask & 0xff00) != 0 => {
                    self.sound_latch = (val >> 8) as u8;
                    self.sound_nmi_pending = true;
                }
                _ => {}
            },
            Kaneko16Variant::Gtmr
            | Kaneko16Variant::Gtmre
            | Kaneko16Variant::Gtmr2
            | Kaneko16Variant::Bloodwar
            | Kaneko16Variant::Bonkadv => match a {
                0x10_0000..=0x10_ffff => {
                    Self::write_u16_be(&mut self.work_ram, (a - 0x10_0000) as usize, val, mask);
                }
                0x20_0000..=0x20_ffff => {
                    Self::write_u16_be(&mut self.mcu_ram, (a - 0x20_0000) as usize, val, mask);
                }
                0x2a_0000 | 0x2b_0000 | 0x2c_0000 | 0x2d_0000 => {
                    let idx = ((a - 0x2a_0000) >> 16) as usize;
                    let dsw = self.dsw1_toybox();
                    if let Some(tb) = &mut self.toybox {
                        tb.write_com(idx, val, mask, &mut self.mcu_ram, &mut self.eeprom, dsw);
                    }
                }
                0x30_0000..=0x30_fffe => self.write_palette((a - 0x30_0000) as usize, val, mask),
                0x31_0000..=0x32_7ffe => {
                    Self::write_u16_be(&mut self.extra_ram, (a - 0x31_0000) as usize, val, mask);
                }
                0x40_0000..=0x40_1ffe => {
                    let idx = ((a - 0x40_0000) >> 1) as usize;
                    self.spriteram_live[idx] = (self.spriteram_live[idx] & !mask) | (val & mask);
                }
                0x50_0000..=0x50_3ffe => {
                    self.view2_0.vram_write16((a - 0x50_0000) as usize, val, mask);
                }
                0x58_0000..=0x58_3ffe => {
                    if let Some(v) = &mut self.view2_1 {
                        v.vram_write16((a - 0x58_0000) as usize, val, mask);
                    }
                }
                0x60_0000..=0x60_001e => {
                    self.view2_0.regs_write16((a - 0x60_0000) as usize, val, mask);
                }
                0x68_0000..=0x68_001e => {
                    if let Some(v) = &mut self.view2_1 {
                        v.regs_write16((a - 0x68_0000) as usize, val, mask);
                    }
                }
                0x70_0000..=0x70_001e => {
                    self.sprite.regs_write16((a - 0x70_0000) as usize, val, mask);
                }
                0x80_0000 => {
                    if (mask & 0x00ff) != 0 {
                        self.oki0.write((val & 0xff) as u8, &self.oki0_rom.window);
                    }
                }
                0x88_0000 => {
                    if (mask & 0x00ff) != 0 {
                        self.oki1.write((val & 0xff) as u8, &self.oki1_rom.window);
                    }
                }
                0x90_0000..=0x90_003e => {
                    self.hit.write16(((a - 0x90_0000) >> 1) as usize, val, mask);
                }
                0xc0_0000 => {
                    self.disp_enable = (self.disp_enable & !mask) | (val & mask);
                }
                0xe0_0000 => {
                    if (mask & 0x00ff) != 0 {
                        self.oki0_rom.set_bank((val & 0x0f) as u8);
                    }
                }
                0xe8_0000 if (mask & 0x00ff) != 0 => {
                    let bank_mask = match self.variant {
                        Kaneko16Variant::Bonkadv => 0x0f,
                        Kaneko16Variant::Bloodwar => 0x03,
                        _ => 0x01,
                    };
                    self.oki1_rom.set_bank((val as u8) & bank_mask);
                }
                _ => {}
            },
            Kaneko16Variant::Shogwarr | Kaneko16Variant::Brapboys => match a {
                0x10_0000..=0x10_ffff => {
                    Self::write_u16_be(&mut self.work_ram, (a - 0x10_0000) as usize, val, mask);
                }
                0x20_0000..=0x20_ffff => {
                    Self::write_u16_be(&mut self.mcu_ram, (a - 0x20_0000) as usize, val, mask);
                }
                0x28_0000 => {
                    if let Some(c3) = &mut self.calc3 {
                        c3.write_com(0);
                    }
                }
                0x29_0000 => {
                    if let Some(c3) = &mut self.calc3 {
                        c3.write_com(1);
                    }
                }
                0x2b_0000 => {
                    if let Some(c3) = &mut self.calc3 {
                        c3.write_com(2);
                    }
                }
                0x2d_0000 => {
                    if let Some(c3) = &mut self.calc3 {
                        c3.write_com(3);
                    }
                }
                0x38_0000..=0x38_0ffe => self.write_palette((a - 0x38_0000) as usize, val, mask),
                0x40_0000 => {
                    if (mask & 0x00ff) != 0 {
                        self.oki0.write((val & 0xff) as u8, &self.oki0_rom.window);
                    }
                }
                0x48_0000 => {
                    if (mask & 0x00ff) != 0 {
                        self.oki1.write((val & 0xff) as u8, &self.oki1_rom.window);
                    }
                }
                0x58_0000..=0x58_1ffe => {
                    let idx = ((a - 0x58_0000) >> 1) as usize;
                    self.spriteram_live[idx] = (self.spriteram_live[idx] & !mask) | (val & mask);
                }
                0x60_0000..=0x60_3ffe => {
                    self.view2_0.vram_write16((a - 0x60_0000) as usize, val, mask);
                }
                0x80_0000..=0x80_001e => {
                    self.view2_0.regs_write16((a - 0x80_0000) as usize, val, mask);
                }
                0x90_0000..=0x90_001e => {
                    self.sprite.regs_write16((a - 0x90_0000) as usize, val, mask);
                }
                0xa0_0000..=0xa0_007e => {
                    self.hit.write16(((a - 0xa0_0000) >> 1) as usize, val, mask);
                }
                0xe0_0000 if (mask & 0x00ff) != 0 => {
                    let d = (val & 0xff) as u8;
                    self.oki0_rom.set_bank((d >> 4) & 0x0f);
                    self.oki1_rom.set_bank(d & 0x0f);
                }
                _ => {}
            },
        }
    }
}

impl M68kBus for Kaneko16State {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.read16_bus(addr);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { (w & 0xff) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read16_bus(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.write16_bus(addr, u16::from(val) << 8, 0xff00);
        } else {
            self.write16_bus(addr, u16::from(val), 0x00ff);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write16_bus(addr, val, 0xffff);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        for lvl in (1..=7u8).rev() {
            if (self.irq_mask & (1 << lvl)) != 0 {
                return lvl;
            }
        }
        0
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.irq_mask != 0 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        // Hold-line semantics: clear only the acknowledged IRQ level.
        if (1..=7).contains(&level) {
            self.irq_mask &= !(1 << level);
        }
        None
    }
}

struct BlazeonZ80Bus<'a> {
    st: &'a mut Kaneko16State,
}

impl Z80Bus for BlazeonZ80Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0xbfff => self.st.sound_rom.get(usize::from(addr)).copied().unwrap_or(0),
            0xc000..=0xdfff => self.st.sound_ram[usize::from(addr - 0xc000)],
            _ => 0xff,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        if (0xc000..=0xdfff).contains(&addr) {
            self.st.sound_ram[usize::from(addr - 0xc000)] = val;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xff {
            0x02 | 0x03 => self.st.ym2151.status,
            0x06 => self.st.sound_latch,
            0x0a if self.st.variant == Kaneko16Variant::Wingforc => self.st.oki0.read_status(),
            _ => 0xff,
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        match port & 0xff {
            0x02 => self.st.ym2151_addr = val,
            0x03 => self.st.ym2151.write_reg(self.st.ym2151_addr, val),
            0x0a if self.st.variant == Kaneko16Variant::Wingforc => {
                self.st.oki0.write(val, &self.st.oki0_rom.window);
            }
            0x0c if self.st.variant == Kaneko16Variant::Wingforc => {
                self.st.oki0_rom.set_bank(val & 0x03);
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        // Blaze On / Wing Force poll YM2151 timers in their Z80 main loop
        // (vector 0x0038 is `EI; RETI` / `RETI`); YM2151 /IRQ is not wired to Z80 /INT.
        false
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.st.sound_nmi_pending {
            self.st.sound_nmi_pending = false;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.st.sound_nmi_pending { at } else { u64::MAX }
    }
}

fn decrypt_berlwall_bg15(raw: &[u8]) -> Vec<u16> {
    if raw.is_empty() {
        return Vec::new();
    }
    let total_pixels = (32 * 256 * 256).min(raw.len() / 2);
    let mut out = vec![0u16; 32 * 256 * 256];
    for i in 0..total_pixels {
        let data = u16::from_be_bytes([raw[i * 2], raw[i * 2 + 1]]);
        let mut r = ((data & 0x07c0) >> 6) as i32;
        let mut g = ((data & 0xf800) >> 11) as i32;
        let mut b = ((data & 0x003e) >> 1) as i32;

        r ^= 0x09;
        if (g & 0x08) == 0 {
            g ^= 0x10;
        }
        g = (g - 1) & 0x1f;
        b ^= 0x03;
        if (b & 0x08) == 0 {
            b ^= 0x10;
        }
        b = (b + 2) & 0x1f;
        if (r & 0x10) != 0 && (b & 0x10) != 0 {
            g = (g - 1) & 0x1f;
        }
        out[i] = (((g << 10) | (r << 5) | b) & 0x7fff) as u16;
    }
    out
}

/// Complete Kaneko 16-bit arcade board instance.
pub struct Kaneko16Board {
    desc: &'static RomSetDesc,
    cpu: M68kCpu,
    z80: Z80Cpu,
    st: Kaneko16State,
    cpu_speed_percent: u32,
    vis_x: usize,
    vis_y: usize,
    width: usize,
    height: usize,
    z80_hz: f64,
    total_lines: usize,
    fb: Framebuffer,
    primap: Vec<u8>,
    mixer: AudioMixer,
    audio_phase: f64,
    ym2149_acc: f64,
    oki0_acc: f64,
    oki1_acc: f64,
    ym2151_acc: f64,
    ym2149_tmp: Vec<i16>,
    oki0_tmp: Vec<i16>,
    oki1_tmp: Vec<i16>,
    ym2151_tmp: Vec<i16>,
}

impl Kaneko16Board {
    /// Instantiates a Kaneko 16-bit board from a loaded ROM set.
    pub fn new(roms: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = roms.desc;
        let meta = find_meta(desc.shortname)
            .ok_or_else(|| format!("missing kaneko16 metadata for {}", desc.shortname))?;
        let variant = Kaneko16Variant::from_machine(meta.machine);

        let mut main_rom =
            roms.region("maincpu").ok_or("missing kaneko16 'maincpu' region")?.to_vec();

        let patch_be16 = |rom: &mut [u8], off: usize, val: u16| {
            if off + 1 < rom.len() {
                let b = val.to_be_bytes();
                rom[off] = b[0];
                rom[off + 1] = b[1];
            }
        };
        match meta.init {
            "init_berlwall" => {
                patch_be16(&mut main_rom, 0x1a3ea, 0x602c);
                patch_be16(&mut main_rom, 0x3fffe, 0xc40d);
            }
            "init_berlwallt" => {
                patch_be16(&mut main_rom, 0x1cf48, 0x602c);
                patch_be16(&mut main_rom, 0x3fffe, 0xaed4);
            }
            "init_berlwallk" => {
                patch_be16(&mut main_rom, 0x1ceb0, 0x602c);
                patch_be16(&mut main_rom, 0x3fffe, 0x8364);
            }
            _ => {}
        }

        let v2_0_rom = roms.region("view2_0").unwrap_or(&[]).to_vec();
        let v2_1_raw = roms.region("view2_1").unwrap_or(&[]);
        let v2_1_rom = if !v2_1_raw.is_empty() {
            v2_1_raw.to_vec()
        } else if variant.is_toybox() {
            v2_0_rom.clone()
        } else {
            Vec::new()
        };
        let spr_rom = roms.region("kan_spr").unwrap_or(&[]).to_vec();
        let oki1_raw = roms.region("oki1").unwrap_or(&[]).to_vec();
        let oki2_raw = roms.region("oki2").unwrap_or(&[]).to_vec();
        let sound_rom = roms.region("audiocpu").unwrap_or(&[]).to_vec();

        let (vis_x, vis_y, width, height, total_lines, pal_count) = match variant {
            Kaneko16Variant::Berlwall | Kaneko16Variant::Mgcrystl => (0, 16, 256, 224, 256, 2048),
            Kaneko16Variant::Bakubrkr => (0, 0, 320, 224, 240, 2048),
            Kaneko16Variant::Blazeon | Kaneko16Variant::Wingforc => (0, 0, 320, 224, 240, 2048),
            Kaneko16Variant::Gtmr
            | Kaneko16Variant::Gtmre
            | Kaneko16Variant::Gtmr2
            | Kaneko16Variant::Bloodwar
            | Kaneko16Variant::Bonkadv => (0, 0, 320, 240, 240, 32768),
            Kaneko16Variant::Shogwarr | Kaneko16Variant::Brapboys => (40, 16, 256, 224, 240, 2048),
        };

        let (v2_colbase, v2_dx, v2_dy, v2_xdim, v2_ydim) = match variant {
            Kaneko16Variant::Berlwall => (0x40 * 16, 0x5b, -0x08, 256, 256),
            Kaneko16Variant::Mgcrystl => (0x40 * 16, 0x5b, -0x08, 256, 240),
            Kaneko16Variant::Bakubrkr => (0x40 * 16, 0x33, 0x08, 320, 240),
            Kaneko16Variant::Blazeon | Kaneko16Variant::Wingforc => {
                (0x40 * 16, 0x33, 0x09, 320, 240)
            }
            Kaneko16Variant::Gtmr
            | Kaneko16Variant::Gtmre
            | Kaneko16Variant::Gtmr2
            | Kaneko16Variant::Bloodwar
            | Kaneko16Variant::Bonkadv => (0, 0x33, 0x00, 320, 240),
            Kaneko16Variant::Shogwarr | Kaneko16Variant::Brapboys => {
                (0x40 * 16, 0x33, -0x08, 320, 240)
            }
        };

        let view2_0 = KanekoView2::new(v2_0_rom, v2_colbase, v2_dx, v2_dy, v2_xdim, v2_ydim, false);
        let view2_1 = if !v2_1_rom.is_empty() {
            Some(KanekoView2::new(v2_1_rom, v2_colbase, v2_dx, v2_dy, v2_xdim, v2_ydim, false))
        } else {
            None
        };

        let spr_kind =
            if variant.is_toybox() { KanekoSpriteKind::Kc002 } else { KanekoSpriteKind::Vu002 };
        let spr_colbase = if variant.is_toybox() { 0x40 * 256 } else { 0 };
        let mut sprite = KanekoSprite::new(spr_kind, spr_rom, spr_colbase);
        match variant {
            Kaneko16Variant::Berlwall => sprite.yoffs = -64,
            Kaneko16Variant::Mgcrystl => sprite.pri_table = [2, 3, 5, 7],
            Kaneko16Variant::Bakubrkr => {
                sprite.pri_table = [2, 3, 5, 7];
                sprite.xoffs = 0x10000 - 0x680;
            }
            Kaneko16Variant::Blazeon | Kaneko16Variant::Wingforc => {
                sprite.pri_table = [1, 2, 8, 8];
                sprite.xoffs = 0x10000 - 0x680;
            }
            Kaneko16Variant::Bloodwar | Kaneko16Variant::Bonkadv => {
                sprite.pri_table = [2, 3, 5, 7];
            }
            Kaneko16Variant::Shogwarr | Kaneko16Variant::Brapboys => {
                sprite.pri_table = [1, 3, 5, 7];
                sprite.xoffs = 0xa00;
                sprite.yoffs = -0x40;
                sprite.fliptype = 1;
            }
            _ => {}
        }

        let mut eeprom = Eeprom93c46::new(false);
        if variant == Kaneko16Variant::Shogwarr {
            eeprom.load_words(&SHOGWARR_DEFAULT_EEPROM);
        } else if variant == Kaneko16Variant::Brapboys {
            eeprom.load_words(&BRAPBOYS_DEFAULT_EEPROM);
        }

        let hit_type = match variant {
            Kaneko16Variant::Bonkadv => 0,
            Kaneko16Variant::Brapboys => 2,
            _ => 1,
        };

        let toybox = if variant.is_toybox() {
            let mcu = roms.region("mcudata").unwrap_or(&[]).to_vec();
            let alt = matches!(variant, Kaneko16Variant::Gtmre | Kaneko16Variant::Gtmr2);
            Some(KanekoToybox::new(mcu, alt, variant == Kaneko16Variant::Bonkadv))
        } else {
            None
        };

        let calc3 = if variant.is_calc3() {
            let c3 = roms.region("calc3_rom").unwrap_or(&[]).to_vec();
            Some(KanekoCalc3::new(c3))
        } else {
            None
        };

        let (oki0_fixed, oki0_bank, oki0_gtmr, oki0_pin7, oki0_clk) = match variant {
            Kaneko16Variant::Berlwall => (0, 0, false, false, 2_000_000.0),
            Kaneko16Variant::Mgcrystl => (0, 0, false, true, 2_000_000.0),
            Kaneko16Variant::Bakubrkr => (0x20000, 0x20000, false, true, 2_000_000.0),
            Kaneko16Variant::Wingforc => (0x20000, 0x20000, false, true, 1_000_000.0),
            Kaneko16Variant::Blazeon => (0, 0, false, false, 1_000_000.0),
            Kaneko16Variant::Shogwarr | Kaneko16Variant::Brapboys => {
                (0x30000, 0x10000, false, false, 2_000_000.0)
            }
            _ => (0x30000, 0x10000, true, false, 2_000_000.0),
        };
        let (oki1_fixed, oki1_bank, oki1_gtmr) = match variant {
            Kaneko16Variant::Brapboys => (0x20000, 0x20000, false),
            Kaneko16Variant::Shogwarr => (0, 0x40000, false),
            _ => (0, 0x40000, true),
        };

        let oki0 = Oki6295::new(oki0_pin7);
        let oki1 = Oki6295::new(false);

        let oki0_rate = oki0_clk / if oki0_pin7 { 132.0 } else { 165.0 };
        let oki1_rate = 2_000_000.0 / 165.0;
        let ym2149_clock =
            if variant == Kaneko16Variant::Berlwall { 1_000_000.0 } else { 2_000_000.0 };
        let ym2151_rate = 4_000_000.0 / 64.0;

        let bg15_screens = if variant == Kaneko16Variant::Berlwall {
            decrypt_berlwall_bg15(roms.region("bitmap").unwrap_or(&[]))
        } else {
            Vec::new()
        };

        let has_oki0 = !oki1_raw.is_empty() && variant != Kaneko16Variant::Blazeon;
        let has_oki1 = !oki2_raw.is_empty();

        let st = Kaneko16State {
            variant,
            main_rom,
            work_ram: vec![0; 0x10000],
            extra_ram: vec![0; 0x18000],
            mcu_ram: vec![0; 0x10000],
            palette_raw: vec![0; pal_count],
            palette_rgba: vec![[0, 0, 0, 0xff]; pal_count],
            spriteram_live: vec![0; 0x1000],
            spriteram_buf: vec![0; 0x1000],
            spriteregs2: [0; 0x10],
            view2_0,
            view2_1,
            view2_2_pri: variant.is_toybox(),
            sprite,
            disp_enable: 1,
            bg15_screens,
            bg15_scroll: 0,
            bg15_select: 0,
            bg15_bright: 0xff,
            eeprom,
            hit: KanekoHit::new(hit_type),
            toybox,
            calc3,
            ym2149: [Ym2149::new(), Ym2149::new()],
            oki0,
            oki1,
            oki0_rom: BankedOkiRom::new(oki1_raw, oki0_fixed, oki0_bank, oki0_gtmr),
            oki1_rom: BankedOkiRom::new(oki2_raw, oki1_fixed, oki1_bank, oki1_gtmr),
            has_oki0,
            has_oki1,
            oki0_rate,
            oki1_rate,
            ym2149_clock,
            sound_rom,
            sound_ram: vec![0; 0x2000],
            sound_latch: 0,
            sound_nmi_pending: false,
            ym2151: Ym2151::new(),
            ym2151_rate,
            ym2151_addr: 0,
            irq_mask: 0,
            input: FrameInput::default(),
            wheel_val: 0x80,
        };

        let mut board = Self {
            desc,
            cpu: M68kCpu::new(),
            z80: crate::z80::power_on(),
            st,
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
            vis_x,
            vis_y,
            width,
            height,
            z80_hz: 4_000_000.0,
            total_lines,
            fb: Framebuffer::new(width as u32, height as u32),
            primap: vec![0; width * height],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_phase: 0.0,
            ym2149_acc: 0.0,
            oki0_acc: 0.0,
            oki1_acc: 0.0,
            ym2151_acc: 0.0,
            ym2149_tmp: Vec::new(),
            oki0_tmp: Vec::new(),
            oki1_tmp: Vec::new(),
            ym2151_tmp: Vec::new(),
        };
        board.reset();
        Ok(board)
    }

    fn render_frame(&mut self) {
        let fb = self.fb.rgba_mut();
        self.primap.fill(0);

        if self.st.variant == Kaneko16Variant::Berlwall && !self.st.bg15_screens.is_empty() {
            let scr = usize::from(self.st.bg15_select & 0x1f);
            let flip = (self.st.bg15_select & 0x20) != 0;
            let mut sx = i32::from(self.st.bg15_scroll & 0xff);
            let mut sy = i32::from((self.st.bg15_scroll >> 8) & 0xff);
            if !flip {
                sx -= 0x80;
                sy -= 0x08;
            } else {
                sx -= 0xff - 0x80;
                sy -= 0xff - 0x08;
            }
            let brt = u32::from(self.st.bg15_bright);
            let base = scr * 256 * 256;
            for y in 0..self.height {
                let py = (self.vis_y + y) as i32;
                let src_y = (if flip { !(py - sy) } else { py - sy } & 0xff) as usize;
                let row = base + src_y * 256;
                for x in 0..self.width {
                    let px = (self.vis_x + x) as i32;
                    let src_x = (if flip { !(px - sx) } else { px - sx } & 0xff) as usize;
                    let pix = self.st.bg15_screens[row + src_x];
                    let r = ((u32::from(pal5bit(pix >> 5)) * brt) / 255) as u8;
                    let g = ((u32::from(pal5bit(pix >> 10)) * brt) / 255) as u8;
                    let b = ((u32::from(pal5bit(pix)) * brt) / 255) as u8;
                    let dst = (y * self.width + x) * 4;
                    fb[dst] = r;
                    fb[dst + 1] = g;
                    fb[dst + 2] = b;
                    fb[dst + 3] = 0xff;
                }
            }
        } else {
            let bg_pen = if self.st.variant.is_toybox() {
                0x7f00.min(self.st.palette_rgba.len() - 1)
            } else {
                0
            };
            let bg = self.st.palette_rgba[bg_pen];
            for px in fb.as_chunks_mut::<4>().0 {
                *px = bg;
            }
        }

        if self.st.disp_enable == 0 {
            return;
        }

        for pri in 0..8u8 {
            self.st.view2_0.render_tilemap(
                pri,
                pri,
                self.vis_x,
                self.vis_y,
                self.width,
                self.height,
                &self.st.palette_rgba,
                fb,
                &mut self.primap,
            );
            if let Some(v2) = &self.st.view2_1 {
                let stamp = if self.st.view2_2_pri { pri } else { 0 };
                v2.render_tilemap(
                    pri,
                    stamp,
                    self.vis_x,
                    self.vis_y,
                    self.width,
                    self.height,
                    &self.st.palette_rgba,
                    fb,
                    &mut self.primap,
                );
            }
        }

        self.st.sprite.copy_to_fb(
            self.vis_x,
            self.vis_y,
            self.width,
            self.height,
            &self.st.palette_rgba,
            fb,
            &self.primap,
        );
    }

    fn mix_audio_frame(&mut self, render_audio: bool) {
        let hz = self.desc.screen.refresh_hz;
        self.audio_phase += f64::from(DEFAULT_SAMPLE_RATE) / hz;
        let out_frames = self.audio_phase as usize;
        self.audio_phase -= out_frames as f64;
        self.mixer.begin_frame(out_frames);

        if self.st.variant.has_ym2149() {
            let native_rate = self.st.ym2149_clock / 16.0;
            self.ym2149_acc += native_rate / hz;
            let n = self.ym2149_acc.floor() as usize;
            self.ym2149_acc -= n as f64;
            self.ym2149_tmp.clear();
            if render_audio {
                self.ym2149_tmp.reserve(n);
            }
            for _ in 0..n {
                self.st.ym2149[0].clock_many(16);
                self.st.ym2149[1].clock_many(16);
                if render_audio {
                    let s = (self.st.ym2149[0].output() + self.st.ym2149[1].output()) * 5_000.0;
                    self.ym2149_tmp.push(s as i16);
                }
            }
            if render_audio && !self.ym2149_tmp.is_empty() {
                self.mixer.mix_resampled_mono(&self.ym2149_tmp, route(0.50, ssg(5_000.0)));
            }
        }

        if self.st.has_oki0 {
            self.oki0_acc += self.st.oki0_rate / hz;
            let n = self.oki0_acc.floor() as usize;
            self.oki0_acc -= n as f64;
            self.oki0_tmp.clear();
            if render_audio {
                self.oki0_tmp.reserve(n);
            }
            for _ in 0..n {
                let s = self.st.oki0.step_sample(&self.st.oki0_rom.window);
                if render_audio {
                    self.oki0_tmp.push(s);
                }
            }
            if render_audio && !self.oki0_tmp.is_empty() {
                self.mixer.mix_resampled_mono(&self.oki0_tmp, route(0.50, MSM6295));
            }
        }

        if self.st.has_oki1 {
            self.oki1_acc += self.st.oki1_rate / hz;
            let n = self.oki1_acc.floor() as usize;
            self.oki1_acc -= n as f64;
            self.oki1_tmp.clear();
            if render_audio {
                self.oki1_tmp.reserve(n);
            }
            for _ in 0..n {
                let s = self.st.oki1.step_sample(&self.st.oki1_rom.window);
                if render_audio {
                    self.oki1_tmp.push(s);
                }
            }
            if render_audio && !self.oki1_tmp.is_empty() {
                self.mixer.mix_resampled_mono(&self.oki1_tmp, route(0.50, MSM6295));
            }
        }

        if self.st.variant.has_z80() && render_audio && !self.ym2151_tmp.is_empty() {
            // One speaker and two chips with *Wing Force*, two speakers with the others.
            if self.st.has_oki0 {
                self.mixer.mix_resampled_sum(&self.ym2151_tmp, route(0.20, YM2151));
            } else {
                self.mixer.mix_resampled_stereo(&self.ym2151_tmp, route(1.0, YM2151));
            }
        }

        self.mixer.finish_frame(false);
    }
}

impl ArcadeDriver for Kaneko16Board {
    fn control_hints(&self) -> Vec<ControlHint> {
        match self.st.variant {
            Kaneko16Variant::Gtmr | Kaneko16Variant::Gtmre | Kaneko16Variant::Gtmr2 => {
                crate::drive::hints(Shifter::None, true, &[])
            }
            _ => Vec::new(),
        }
    }

    /// The 93C46 EEPROM (settings and scores), kept as the board keeps it.
    fn nvram(&self) -> Option<&[u8]> {
        Some(self.st.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if !data.is_empty() {
            self.st.eeprom.load_bytes(data);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.st.work_ram)
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!("Kaneko 16-bit ({:?})", self.st.variant)
    }

    fn reset(&mut self) {
        self.st.work_ram.fill(0);
        self.st.extra_ram.fill(0);
        self.st.mcu_ram.fill(0);
        self.st.palette_raw.fill(0);
        self.st.palette_rgba.fill([0, 0, 0, 0xff]);
        self.st.spriteram_live.fill(0);
        self.st.spriteram_buf.fill(0);
        self.st.spriteregs2 = [0; 0x10];
        self.st.view2_0.reset();
        if let Some(v) = &mut self.st.view2_1 {
            v.reset();
        }
        self.st.sprite.reset();
        self.st.disp_enable = 1;
        self.st.bg15_scroll = 0;
        self.st.bg15_select = 0;
        self.st.bg15_bright = 0xff;
        self.st.hit.reset();
        if let Some(tb) = &mut self.st.toybox {
            tb.reset();
        }
        if let Some(c3) = &mut self.st.calc3 {
            c3.reset();
        }
        self.st.ym2149 = [Ym2149::new(), Ym2149::new()];
        self.st.oki0.reset();
        self.st.oki1.reset();
        self.st.oki0_rom.set_bank(0);
        self.st.oki1_rom.set_bank(0);
        self.st.sound_ram.fill(0);
        self.st.sound_latch = 0;
        self.st.sound_nmi_pending = false;
        self.st.ym2151 = Ym2151::new();
        self.st.ym2151_addr = 0;
        self.st.irq_mask = 0;
        self.mixer.reset();
        self.audio_phase = 0.0;
        self.ym2149_acc = 0.0;
        self.oki0_acc = 0.0;
        self.oki1_acc = 0.0;
        self.ym2151_acc = 0.0;
        self.cpu.reset(&mut self.st);
        if self.st.variant.has_z80() {
            self.z80.reset();
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.st.input = *input;
        let lx = input.drive.steer(input.axes[0][0]);
        if lx != 0 {
            self.st.wheel_val = ((i32::from(lx) * 127 / 32767 + 128).clamp(0, 255)) as u8;
        } else if input.pads[0].has(ArcadePad::LEFT) {
            self.st.wheel_val = self.st.wheel_val.saturating_sub(12);
        } else if input.pads[0].has(ArcadePad::RIGHT) {
            self.st.wheel_val = self.st.wheel_val.saturating_add(12);
        } else if self.st.wheel_val > 0x80 {
            self.st.wheel_val = self.st.wheel_val.saturating_sub(8).max(0x80);
        } else if self.st.wheel_val < 0x80 {
            self.st.wheel_val = self.st.wheel_val.saturating_add(8).min(0x80);
        }

        let hz = self.desc.screen.refresh_hz;
        let z80_per_line = (self.z80_hz / hz / self.total_lines as f64).round() as u64;
        let is_calc3 = self.st.variant.is_calc3();
        let has_z80 = self.st.variant.has_z80();
        if has_z80 {
            self.ym2151_tmp.clear();
        }
        let ym_per_line = self.st.ym2151_rate / hz / self.total_lines as f64;

        // The frame starts at VBLANK on the 68000's clock; the scanline timer first fires at line 0
        // after power on (`crate::frame`).
        let (clock, lines, vblank, num, den) = self.st.variant.frame_timing();
        let clock = clock * u64::from(self.cpu_speed_percent) / 100;
        let (start, end) = crate::frame::bounds_rate(self.cpu.cycles(), clock, num, den);
        let frame_len = (end as i64 - start) as u64;
        for i in 0..lines {
            let line = ((vblank + i) % lines) as usize;
            if start < 0 && i < lines - vblank && vblank != 0 {
                // Before line 0 at power on: no timer has fired yet.
            } else if line == 64 {
                self.st.irq_mask |= 1 << if is_calc3 { 3 } else { 4 };
                self.cpu.invalidate_irq_cache();
            } else if line == 144 {
                self.st.irq_mask |= 1 << if is_calc3 { 2 } else { 3 };
                self.cpu.invalidate_irq_cache();
            } else if line == 224 {
                self.st.sprite.render_sprites(
                    &self.st.spriteram_buf,
                    self.vis_x,
                    self.vis_y,
                    self.width,
                    self.height,
                );
                self.st.spriteram_buf.copy_from_slice(&self.st.spriteram_live);
                self.st.irq_mask |= 1 << if is_calc3 { 4 } else { 5 };
                self.cpu.invalidate_irq_cache();
            }

            let target = crate::frame::at(start, frame_len * u64::from(i + 1) / u64::from(lines));
            self.cpu.run(&mut self.st, target);

            if has_z80 {
                let ztarget = self.z80.cycles().wrapping_add(z80_per_line);
                let mut zbus = BlazeonZ80Bus { st: &mut self.st };
                self.z80.run(&mut zbus, ztarget);
                self.ym2151_acc += ym_per_line;
                let n = self.ym2151_acc.floor() as usize;
                self.ym2151_acc -= n as f64;
                for _ in 0..n {
                    let (l, r) = self.st.ym2151.step_sample();
                    if render_audio {
                        self.ym2151_tmp.push(l);
                        self.ym2151_tmp.push(r);
                    }
                }
            }
        }

        if self.st.calc3.is_some() {
            let dsw = self.st.dsw_calc3();
            let mut calc3 = self.st.calc3.take();
            if let Some(c3) = &mut calc3 {
                c3.tick(&mut self.st.mcu_ram, &mut self.st.eeprom, dsw);
            }
            self.st.calc3 = calc3;
        }

        if render_video {
            self.render_frame();
        }
        self.mix_audio_frame(render_audio);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KN16", 1, |io, _| {
            self.cpu.state(io);
            if self.st.variant.has_z80() {
                self.z80.state(io);
            }
            self.st.work_ram.state(io);
            self.st.extra_ram.state(io);
            self.st.mcu_ram.state(io);
            state_u16_slice(io, &mut self.st.palette_raw);
            state_u16_slice(io, &mut self.st.spriteram_live);
            state_u16_slice(io, &mut self.st.spriteram_buf);
            state_u16_slice(io, &mut self.st.spriteregs2);
            self.st.view2_0.state(io);
            if let Some(v) = &mut self.st.view2_1 {
                v.state(io);
            }
            self.st.sprite.state(io);
            self.st.disp_enable.state(io);
            self.st.bg15_scroll.state(io);
            self.st.bg15_select.state(io);
            self.st.bg15_bright.state(io);
            self.st.eeprom.state(io);
            self.st.hit.state(io);
            if let Some(tb) = &mut self.st.toybox {
                tb.state(io);
            }
            if let Some(c3) = &mut self.st.calc3 {
                c3.state(io);
            }
            self.st.ym2149[0].state(io);
            self.st.ym2149[1].state(io);
            self.st.oki0.state(io);
            self.st.oki1.state(io);
            self.st.oki0_rom.current_bank.state(io);
            self.st.oki1_rom.current_bank.state(io);
            self.st.sound_ram.state(io);
            self.st.sound_latch.state(io);
            self.st.sound_nmi_pending.state(io);
            self.st.ym2151.state(io);
            self.st.ym2151_addr.state(io);
            self.st.irq_mask.state(io);
            self.st.wheel_val.state(io);
            self.mixer.state(io);
            self.audio_phase.state(io);
            self.ym2149_acc.state(io);
            self.oki0_acc.state(io);
            self.oki1_acc.state(io);
            self.ym2151_acc.state(io);
        });
        if io.loading() {
            for (d, &w) in self.st.palette_rgba.iter_mut().zip(self.st.palette_raw.iter()) {
                *d = xgrb555_to_rgba(w);
            }
            let b0 = self.st.oki0_rom.current_bank;
            let b1 = self.st.oki1_rom.current_bank;
            self.st.oki0_rom.set_bank(b0);
            self.st.oki1_rom.set_bank(b1);
            self.cpu.invalidate_irq_cache();
        }
    }
}
