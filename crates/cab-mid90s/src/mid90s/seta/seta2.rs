//! Seta 2 family arcade board driver (`seta2.cpp`, 32 sets).
//!
//! Covers:
//! - *Guardians / Denjin Makai II* (`grdians`, `grdiansa`, `grdiansbl`): TMP68301 + X1-020/DX-101 + 8-bank X1-010
//! - *Mobile Suit Gundam EX Revue* (`gundamex`): TMP68301 (32.53 MHz/2) + X1-020 + 93C46x16 EEPROM + X1-010
//! - *Penguin Brothers* (`penbros`, `ablast`, `ablastb`)
//! - *Puzzle De Bowling* (`pzlbowl`)
//! - *Kosodate Quiz My Angel 1 / 2* (`myangel`, `myangel2`)
//! - *Wakakusamonogatari Mahjong Yonshimai* (`mj4simai`)
//! - *Reel'N Quake!* (`reelquak`), *Endless Riches* (`endrichs`, `endrichsa`, `endrichsb`)
//! - *Star Audition* (`staraudi`), *TelePachi Fever Lion* (`telpacfl`)
//! - *Balance Try* (`blnctry`), *Namco Stars* (`namcostr`)
//! - Sammy Shooting (*Deer Hunting USA*, *Turkey Hunting USA*, *Wing Shooting Championship*, *Trophy Hunting*)
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as Bus68k, Cpu as Cpu68k};
use forge_state::{StateIo, Stateful};

use super::chips::{
    CoinImpulse, Eeprom93c46x16, TileSet, Tmp68301, X1010Wrap, X1020, decode_x1_020_8x8_8bpp,
    xrgb555_to_rgba,
};
use super::seta2_roms::{self, Seta2Continue};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Driver identifier matching [`seta2_roms::DRIVER_ID`].
pub const DRIVER_ID: &str = seta2_roms::DRIVER_ID;

/// Driver factory registered in the Seta family registry.
pub const DRIVER_FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Seta 2 (Guardians / Gundam EX Revue / Penguin Brothers)",
    create: create_driver,
};

/// Seta 2 PCB sub-variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    Grdians,
    Grdiansa,
    Gundamex,
    Mj4simai,
    Myangel,
    Myangel2,
    Pzlbowl,
    Penbros,
    Ablastb,
    Reelquak,
    Samshoot,
    Staraudi,
    Telpacfl,
    Namcostr,
}

impl Variant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "grdians" => Self::Grdians,
            "grdiansa" | "grdiansbl" => Self::Grdiansa,
            "gundamex" => Self::Gundamex,
            "mj4simai" => Self::Mj4simai,
            "myangel" => Self::Myangel,
            "myangel2" => Self::Myangel2,
            "pzlbowl" => Self::Pzlbowl,
            "penbros" | "ablast" => Self::Penbros,
            "ablastb" => Self::Ablastb,
            "reelquak" | "endrichs" | "endrichsa" | "endrichsb" => Self::Reelquak,
            "staraudi" => Self::Staraudi,
            "telpacfl" => Self::Telpacfl,
            "blnctry" | "namcostr" => Self::Namcostr,
            _ => Self::Samshoot,
        }
    }

    const fn clock_hz(self) -> u32 {
        match self {
            Self::Gundamex | Self::Grdiansa => 16_265_235, // 32.53047 MHz / 2
            Self::Ablastb => 16_000_000,
            _ => 16_666_667, // 50 MHz / 3
        }
    }

    /// The 68000's clock as a crystal and its divider.
    const fn crystal(self) -> (u64, u64) {
        match self {
            Self::Gundamex | Self::Grdiansa => (32_530_470, 2),
            Self::Ablastb => (16_000_000, 1),
            _ => (50_000_000, 3),
        }
    }

    const fn uses_tmp68301(self) -> bool {
        !matches!(self, Self::Ablastb)
    }

    const fn default_dsw(self) -> (u16, u16) {
        match self {
            Self::Pzlbowl => (0xFFFF, 0xFF7F),
            _ => (0xFFFF, 0xFFFF),
        }
    }
}

/// Hardware bus state for Seta 2 boards.
struct Seta2Hw {
    variant: Variant,
    main_rom: Vec<u8>,
    x1_rom_full: Vec<u8>,
    main_ram: Vec<u8>,
    extra_ram: Vec<u8>,
    nvram: Vec<u8>,
    pal_ram: Vec<u16>,
    pal_rgba: Vec<[u8; 4]>,
    pal_extra: Vec<u16>,

    tmp: Tmp68301,
    vdp: X1020,
    x1snd: X1010Wrap,
    eeprom: Eeprom93c46x16,

    // Plain 68k IRQ line for ablastb
    ablastb_irq2_hold: bool,

    // Board-specific state
    mj_row: u8,
    pzlbowl_lfsr: u32,

    // Live inputs
    in_p1: u16,
    in_p2: u16,
    in_system: u16,
    in_ex0: u16,
    in_ex1: u16,
    in_dsw1: u16,
    in_dsw2: u16,
    gun1_pos: u16,
    gun2_pos: u16,
    gun_trigger: u16,
    gun_pump: u16,
    mj_keys: [u8; 10],

    // Audio
    x1_buf: Vec<i16>,
    audio_frac: u64,
}

impl Seta2Hw {
    fn new(variant: Variant, rom_set: &LoadedRomSet) -> Self {
        let short = rom_set.desc.shortname;
        let conts = seta2_roms::continue_chunks(short);
        let mut main_rom = reconstruct_region(rom_set, "maincpu", conts);
        if short == "namcostr" {
            patch_namcostr(&mut main_rom);
        }
        let x1_rom_full = reconstruct_region(rom_set, "x1snd", conts);

        let main_ram_size = match variant {
            Variant::Penbros | Variant::Ablastb | Variant::Staraudi => 0x40000,
            Variant::Namcostr => 0x20000,
            _ => 0x10000,
        };
        let extra_ram_size = match variant {
            Variant::Grdians | Variant::Grdiansa | Variant::Penbros => 0x10000,
            Variant::Staraudi => 0x80000,
            _ => 0x1000,
        };
        let nvram_size = match variant {
            Variant::Samshoot => 0x10000,
            Variant::Reelquak | Variant::Telpacfl => 0x4000,
            Variant::Namcostr => 0x400,
            _ => 0x1000,
        };

        let mut nvram = vec![0u8; nvram_size];
        if let Some(nv_rom) = rom_set.region("nvram") {
            let n = nv_rom.len().min(nvram.len());
            nvram[..n].copy_from_slice(&nv_rom[..n]);
        }

        let mut eeprom = Eeprom93c46x16::new();
        if let Some(ee_rom) = rom_set.region("eeprom") {
            eeprom.load(ee_rom);
        }

        let mut x1snd = X1010Wrap::new(variant.clock_hz(), &x1_rom_full);
        for slot in 0..8 {
            x1snd.set_bank_128k(slot, slot as u8, &x1_rom_full);
        }

        let (dsw1, dsw2) = variant.default_dsw();

        let mut hw = Self {
            variant,
            main_rom,
            x1_rom_full,
            main_ram: vec![0; main_ram_size],
            extra_ram: vec![0; extra_ram_size],
            nvram,
            pal_ram: vec![0; 0x8000],
            pal_rgba: vec![[0, 0, 0, 0xFF]; 0x8000],
            pal_extra: vec![0; 0x8000],
            tmp: Tmp68301::new(),
            vdp: X1020::new(),
            x1snd,
            eeprom,
            ablastb_irq2_hold: false,
            mj_row: 0,
            pzlbowl_lfsr: 0x1234_5678,
            in_p1: 0xFFFF,
            in_p2: 0xFFFF,
            in_system: 0xFFFF,
            in_ex0: 0xFFFF,
            in_ex1: 0xFFFF,
            in_dsw1: dsw1,
            in_dsw2: dsw2,
            gun1_pos: 0x8080,
            gun2_pos: 0x8080,
            gun_trigger: 0xFFFF,
            gun_pump: 0xFFFF,
            mj_keys: [0x3F; 10],
            x1_buf: Vec::with_capacity(1400),
            audio_frac: 0,
        };
        hw.reset_preserve_nvram();
        hw
    }

    fn reset_preserve_nvram(&mut self) {
        self.main_ram.fill(0);
        self.extra_ram.fill(0);
        self.pal_ram.fill(0);
        self.pal_rgba.fill([0, 0, 0, 0xFF]);
        self.pal_extra.fill(0);
        self.tmp.reset();
        self.vdp.reset();
        self.x1snd.reset();
        self.eeprom.reset();
        self.ablastb_irq2_hold = false;
        self.mj_row = 0;
        self.pzlbowl_lfsr = 0x1234_5678;
        self.audio_frac = 0;
        for slot in 0..8 {
            self.x1snd.set_bank_128k(slot, slot as u8, &self.x1_rom_full);
        }
    }

    fn read_video_map(&self, off: u32) -> u16 {
        match off {
            0x00000..=0x3FFFE => self.vdp.spriteram_r((off >> 1) as usize),
            0x40000..=0x4FFFE => self.pal_ram[((off - 0x40000) >> 1) as usize],
            0x50000..=0x5FFFE => self.pal_extra[((off - 0x50000) >> 1) as usize],
            0x60000..=0x6003E => self.vdp.vregs_r(((off - 0x60000) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_video_map(&mut self, off: u32, data: u16, mask: u16) {
        match off {
            0x00000..=0x3FFFE => self.vdp.spriteram_w((off >> 1) as usize, data, mask),
            0x40000..=0x4FFFE => {
                let idx = ((off - 0x40000) >> 1) as usize;
                let w = (self.pal_ram[idx] & !mask) | (data & mask);
                self.pal_ram[idx] = w;
                self.pal_rgba[idx] = xrgb555_to_rgba(w);
            }
            0x50000..=0x5FFFE => {
                let idx = ((off - 0x50000) >> 1) as usize;
                self.pal_extra[idx] = (self.pal_extra[idx] & !mask) | (data & mask);
            }
            0x60000..=0x6003E => self.vdp.vregs_w(((off - 0x60000) >> 1) as usize, data, mask),
            _ => {}
        }
    }

    fn sound_bank_w(&mut self, slot: usize, bank: u8) {
        self.x1snd.set_bank_128k(slot & 7, bank, &self.x1_rom_full);
    }

    fn mj4simai_key_r(&self, player: usize) -> u16 {
        let mut data = 0x3Fu8;
        let base = if player == 0 { 0 } else { 5 };
        for i in 0..5 {
            if (self.mj_row & (1 << i)) == 0 {
                data &= self.mj_keys[base + i];
            }
        }
        0xFFC0 | u16::from(data)
    }

    fn read_68k_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0xFF_FFFE;
        // TMP68301 internal peripheral range: 0xFFFC00..=0xFFFFFF
        if self.variant.uses_tmp68301() && a >= 0xFFFC00 {
            if a == 0xFFFD0A {
                self.tmp.pdata_in = match self.variant {
                    Variant::Gundamex => {
                        let bit = u16::from(self.eeprom.do_r()) << 3;
                        0xFFF7 | bit
                    }
                    Variant::Samshoot => self.in_dsw2,
                    Variant::Telpacfl => 0x0080,
                    _ => 0xFFFF,
                };
            }
            return self.tmp.read16(((a - 0xFFFC00) >> 1) as usize);
        }

        match self.variant {
            Variant::Grdians | Variant::Grdiansa => match a {
                0x000000..=0x1FFFFE => read_be16(&self.main_rom, a as usize),
                0x200000..=0x20FFFE => read_be16(&self.main_ram, (a - 0x200000) as usize),
                0x304000..=0x30FFFE => read_be16(&self.extra_ram, (a - 0x300000) as usize),
                0x600000 => self.in_dsw1,
                0x600002 => self.in_dsw2,
                0x700000 => self.in_p1,
                0x700002 => self.in_p2,
                0x700004 => self.in_system,
                0x70000C => 0,
                0xB00000..=0xB03FFE => self.x1snd.word_r(((a - 0xB00000) >> 1) as usize),
                0xC00000..=0xC7FFFE => self.read_video_map(a - 0xC00000),
                _ => 0xFFFF,
            },
            Variant::Gundamex => match a {
                0x000000..=0x1FFFFE => read_be16(&self.main_rom, a as usize),
                0x200000..=0x20FFFE => read_be16(&self.main_ram, (a - 0x200000) as usize),
                0x500000..=0x57FFFE => read_be16(&self.main_rom, a as usize),
                0x600000 => self.in_dsw1,
                0x600002 => self.in_dsw2,
                0x700000 => self.in_p1,
                0x700002 => self.in_p2,
                0x700004 => self.in_system,
                0x700008 => self.in_ex0,
                0x70000A => self.in_ex1,
                0xB00000..=0xB03FFE => self.x1snd.word_r(((a - 0xB00000) >> 1) as usize),
                0xC00000..=0xC7FFFE => self.read_video_map(a - 0xC00000),
                _ => 0xFFFF,
            },
            Variant::Mj4simai => match a {
                0x000000..=0x1FFFFE => read_be16(&self.main_rom, a as usize),
                0x200000..=0x20FFFE => read_be16(&self.main_ram, (a - 0x200000) as usize),
                0x600000 => self.mj4simai_key_r(0),
                0x600002 => self.mj4simai_key_r(1),
                0x600006 => 0,
                0x600100 => self.in_system,
                0x600300 => self.in_dsw1,
                0x600302 => self.in_dsw2,
                0xB00000..=0xB03FFE => self.x1snd.word_r(((a - 0xB00000) >> 1) as usize),
                0xC00000..=0xC7FFFE => self.read_video_map(a - 0xC00000),
                _ => 0xFFFF,
            },
            Variant::Myangel => match a {
                0x000000..=0x1FFFFE => read_be16(&self.main_rom, a as usize),
                0x200000..=0x20FFFE => read_be16(&self.main_ram, (a - 0x200000) as usize),
                0x700000 => self.in_p1,
                0x700002 => self.in_p2,
                0x700004 => self.in_system,
                0x700006 => 0,
                0x700300 => self.in_dsw1,
                0x700302 => self.in_dsw2,
                0xB00000..=0xB03FFE => self.x1snd.word_r(((a - 0xB00000) >> 1) as usize),
                0xC00000..=0xC7FFFE => self.read_video_map(a - 0xC00000),
                _ => 0xFFFF,
            },
            Variant::Myangel2 => match a {
                0x000000..=0x1FFFFE => read_be16(&self.main_rom, a as usize),
                0x200000..=0x20FFFE => read_be16(&self.main_ram, (a - 0x200000) as usize),
                0x600000 => self.in_p1,
                0x600002 => self.in_p2,
                0x600004 => self.in_system,
                0x600006 => 0,
                0x600300 => self.in_dsw1,
                0x600302 => self.in_dsw2,
                0xB00000..=0xB03FFE => self.x1snd.word_r(((a - 0xB00000) >> 1) as usize),
                0xD00000..=0xD7FFFE => self.read_video_map(a - 0xD00000),
                _ => 0xFFFF,
            },
            Variant::Pzlbowl => match a {
                0x000000..=0x0FFFFE => read_be16(&self.main_rom, a as usize),
                0x200000..=0x20FFFE => read_be16(&self.main_ram, (a - 0x200000) as usize),
                0x400300 => self.in_dsw1,
                0x400302 => self.in_dsw2,
                0x500000 => self.in_p1,
                0x500002 => self.in_p2,
                0x500004 => {
                    // Deterministic LFSR bit 7 for pzlbowl_coins_r
                    let x = self.pzlbowl_lfsr;
                    self.pzlbowl_lfsr = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let bit7 = if (self.pzlbowl_lfsr & 0x8000_0000) != 0 { 0x80u16 } else { 0 };
                    (self.in_system & !0x80) | bit7
                }
                0x500006 => 0,
                0x700000 => {
                    let hi = u32::from(read_be16(&self.main_ram, 0xBA16));
                    let lo = u32::from(read_be16(&self.main_ram, 0xBA18));
                    let target = (hi << 16) | lo;
                    let idx = target.saturating_sub(2) as usize;
                    read_be16(&self.main_rom, idx)
                }
                0x800000..=0x87FFFE => self.read_video_map(a - 0x800000),
                0x900000..=0x903FFE => self.x1snd.word_r(((a - 0x900000) >> 1) as usize),
                _ => 0xFFFF,
            },
            Variant::Penbros | Variant::Ablastb => match a {
                0x000000..=0x0FFFFE => read_be16(&self.main_rom, a as usize),
                0x200000..=0x23FFFE => read_be16(&self.main_ram, (a - 0x200000) as usize),
                0x300000..=0x30FFFE if self.variant == Variant::Penbros => {
                    read_be16(&self.extra_ram, (a - 0x300000) as usize)
                }
                0x500300 if self.variant == Variant::Penbros => self.in_dsw1,
                0x500302 if self.variant == Variant::Penbros => self.in_dsw2,
                0x508300 if self.variant == Variant::Ablastb => self.in_dsw1,
                0x508302 if self.variant == Variant::Ablastb => self.in_dsw2,
                0x600000 => self.in_p1,
                0x600002 => self.in_p2,
                0x600004 => self.in_system,
                0x600006 => 0,
                0xA00000..=0xA03FFE => self.x1snd.word_r(((a - 0xA00000) >> 1) as usize),
                0xB00000..=0xB7FFFE => self.read_video_map(a - 0xB00000),
                _ => 0xFFFF,
            },
            Variant::Reelquak => match a {
                0x000000..=0x0FFFFE => read_be16(&self.main_rom, a as usize),
                0x200000..=0x20FFFE => read_be16(&self.main_ram, (a - 0x200000) as usize),
                0x300000..=0x303FFE => read_be16(&self.nvram, (a - 0x300000) as usize),
                0x400000 => self.in_p1,
                0x400002 => 0xFFFF,
                0x400004 => self.in_system,
                0x400006 => 0,
                0x400300 => self.in_dsw1,
                0x400302 => self.in_dsw2,
                0xB00000..=0xB03FFE => self.x1snd.word_r(((a - 0xB00000) >> 1) as usize),
                0xC00000..=0xC7FFFE => self.read_video_map(a - 0xC00000),
                _ => 0xFFFF,
            },
            Variant::Samshoot => match a {
                0x000000..=0x1FFFFE => read_be16(&self.main_rom, a as usize),
                0x200000..=0x20FFFE => read_be16(&self.main_ram, (a - 0x200000) as usize),
                0x300000..=0x30FFFE => read_be16(&self.nvram, (a - 0x300000) as usize),
                0x400000 => self.in_dsw1,
                0x400002 => self.in_p1,
                0x500000 => self.gun1_pos,
                0x580000 => self.gun2_pos,
                0x700000 => self.gun_trigger,
                0x700002 => self.gun_pump,
                0x700004 => self.in_system,
                0x700006 => 0,
                0x800000..=0x87FFFE => self.read_video_map(a - 0x800000),
                0x900000..=0x903FFE => self.x1snd.word_r(((a - 0x900000) >> 1) as usize),
                _ => 0xFFFF,
            },
            Variant::Staraudi => match a {
                0x000000..=0x1FFFFE => read_be16(&self.main_rom, a as usize),
                0x200000..=0x23FFFE => read_be16(&self.main_ram, (a - 0x200000) as usize),
                0x500000..=0x57FFFE => read_be16(&self.extra_ram, (a - 0x500000) as usize),
                0x700000 => self.in_p1,
                0x700002 => self.in_p2,
                0x700004 => self.in_system,
                0x700006 => 0,
                0x700300 => self.in_dsw1,
                0x700302 => self.in_dsw2,
                0xB00000..=0xB03FFE => self.x1snd.word_r(((a - 0xB00000) >> 1) as usize),
                0xC00000..=0xC7FFFE => self.read_video_map(a - 0xC00000),
                _ => 0xFFFF,
            },
            Variant::Telpacfl => match a {
                0x000000..=0x0FFFFE => read_be16(&self.main_rom, a as usize),
                0x200000..=0x20FFFE => read_be16(&self.main_ram, (a - 0x200000) as usize),
                0x300000..=0x303FFE => read_be16(&self.nvram, (a - 0x300000) as usize),
                0x600000 => self.in_dsw1,
                0x600002 => self.in_dsw2,
                0x700000 => self.in_system,
                0x700002 => self.in_p1,
                0x700004 => self.in_p2,
                0x700006 => 0xFFFF,
                0x900000..=0x903FFE => self.x1snd.word_r(((a - 0x900000) >> 1) as usize),
                0xB00000..=0xB7FFFE => self.read_video_map(a - 0xB00000),
                0xD00006 => 0,
                _ => 0xFFFF,
            },
            Variant::Namcostr => match a {
                0x000000..=0x07FFFE => read_be16(&self.main_rom, a as usize),
                0x200000..=0x21FFFE => read_be16(&self.main_ram, (a - 0x200000) as usize),
                0x300000..=0x3003FE => read_be16(&self.nvram, (a - 0x300000) as usize),
                0x400000 => self.in_dsw1,
                0x400002 => self.in_system,
                0x400006 => 0,
                0x800000..=0x87FFFE => self.read_video_map(a - 0x800000),
                _ => 0xFFFF,
            },
        }
    }

    fn write_68k_word(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0xFF_FFFE;
        if self.variant.uses_tmp68301() && a >= 0xFFFC00 {
            if let Some(pdata) = self.tmp.write16(((a - 0xFFFC00) >> 1) as usize, data, mask)
                && self.variant == Variant::Gundamex
            {
                self.eeprom.write_pins((pdata & 4) != 0, (pdata & 2) != 0, (pdata & 1) != 0);
            }
            return;
        }

        match self.variant {
            Variant::Grdians | Variant::Grdiansa => match a {
                0x200000..=0x20FFFE => {
                    write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask)
                }
                0x304000..=0x30FFFE => {
                    write_be16(&mut self.extra_ram, (a - 0x300000) as usize, data, mask)
                }
                0xB00000..=0xB03FFE => {
                    self.x1snd.word_w(((a - 0xB00000) >> 1) as usize, data, mask)
                }
                0xC00000..=0xC7FFFE => self.write_video_map(a - 0xC00000, data, mask),
                0xE00010..=0xE0001E if (mask & 0x00FF) != 0 => {
                    self.sound_bank_w(((a - 0xE00010) >> 1) as usize, (data & 0xFF) as u8);
                }
                _ => {}
            },
            Variant::Gundamex => match a {
                0x200000..=0x20FFFE => {
                    write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask)
                }
                0xB00000..=0xB03FFE => {
                    self.x1snd.word_w(((a - 0xB00000) >> 1) as usize, data, mask)
                }
                0xC00000..=0xC7FFFE => self.write_video_map(a - 0xC00000, data, mask),
                0xE00010..=0xE0001E if (mask & 0x00FF) != 0 => {
                    self.sound_bank_w(((a - 0xE00010) >> 1) as usize, (data & 0xFF) as u8);
                }
                _ => {}
            },
            Variant::Mj4simai => match a {
                0x200000..=0x20FFFE => {
                    write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask)
                }
                0x600004 => {
                    if (mask & 0x00FF) != 0 {
                        self.mj_row = (data & 0xFF) as u8;
                    }
                }
                0x600300..=0x60030E => {
                    if (mask & 0x00FF) != 0 {
                        self.sound_bank_w(((a - 0x600300) >> 1) as usize, (data & 0xFF) as u8);
                    }
                }
                0xB00000..=0xB03FFE => {
                    self.x1snd.word_w(((a - 0xB00000) >> 1) as usize, data, mask)
                }
                0xC00000..=0xC7FFFE => self.write_video_map(a - 0xC00000, data, mask),
                _ => {}
            },
            Variant::Myangel => match a {
                0x200000..=0x20FFFE => {
                    write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask)
                }
                0x700310..=0x70031E => {
                    if (mask & 0x00FF) != 0 {
                        self.sound_bank_w(((a - 0x700310) >> 1) as usize, (data & 0xFF) as u8);
                    }
                }
                0xB00000..=0xB03FFE => {
                    self.x1snd.word_w(((a - 0xB00000) >> 1) as usize, data, mask)
                }
                0xC00000..=0xC7FFFE => self.write_video_map(a - 0xC00000, data, mask),
                _ => {}
            },
            Variant::Myangel2 => match a {
                0x200000..=0x20FFFE => {
                    write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask)
                }
                0x600300..=0x60030E => {
                    if (mask & 0x00FF) != 0 {
                        self.sound_bank_w(((a - 0x600300) >> 1) as usize, (data & 0xFF) as u8);
                    }
                }
                0xB00000..=0xB03FFE => {
                    self.x1snd.word_w(((a - 0xB00000) >> 1) as usize, data, mask)
                }
                0xD00000..=0xD7FFFE => self.write_video_map(a - 0xD00000, data, mask),
                _ => {}
            },
            Variant::Pzlbowl => match a {
                0x200000..=0x20FFFE => {
                    write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask)
                }
                0x400300..=0x40030E => {
                    if (mask & 0x00FF) != 0 {
                        self.sound_bank_w(((a - 0x400300) >> 1) as usize, (data & 0xFF) as u8);
                    }
                }
                0x800000..=0x87FFFE => self.write_video_map(a - 0x800000, data, mask),
                0x900000..=0x903FFE => {
                    self.x1snd.word_w(((a - 0x900000) >> 1) as usize, data, mask)
                }
                _ => {}
            },
            Variant::Penbros | Variant::Ablastb => match a {
                0x200000..=0x23FFFE => {
                    write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask)
                }
                0x300000..=0x30FFFE if self.variant == Variant::Penbros => {
                    write_be16(&mut self.extra_ram, (a - 0x300000) as usize, data, mask);
                }
                0x500300..=0x50030E if self.variant == Variant::Penbros => {
                    if (mask & 0x00FF) != 0 {
                        self.sound_bank_w(((a - 0x500300) >> 1) as usize, (data & 0xFF) as u8);
                    }
                }
                0xA00000..=0xA03FFE => {
                    self.x1snd.word_w(((a - 0xA00000) >> 1) as usize, data, mask)
                }
                0xB00000..=0xB7FFFE => self.write_video_map(a - 0xB00000, data, mask),
                _ => {}
            },
            Variant::Reelquak => match a {
                0x200000..=0x20FFFE => {
                    write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask)
                }
                0x300000..=0x303FFE => {
                    write_be16(&mut self.nvram, (a - 0x300000) as usize, data, mask)
                }
                0x400300..=0x40030E => {
                    if (mask & 0x00FF) != 0 {
                        self.sound_bank_w(((a - 0x400300) >> 1) as usize, (data & 0xFF) as u8);
                    }
                }
                0xB00000..=0xB03FFE => {
                    self.x1snd.word_w(((a - 0xB00000) >> 1) as usize, data, mask)
                }
                0xC00000..=0xC7FFFE => self.write_video_map(a - 0xC00000, data, mask),
                _ => {}
            },
            Variant::Samshoot => match a {
                0x200000..=0x20FFFE => {
                    write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask)
                }
                0x300000..=0x30FFFE => {
                    write_be16(&mut self.nvram, (a - 0x300000) as usize, data, mask)
                }
                0x400300..=0x40030E => {
                    if (mask & 0x00FF) != 0 {
                        self.sound_bank_w(((a - 0x400300) >> 1) as usize, (data & 0xFF) as u8);
                    }
                }
                0x800000..=0x87FFFE => self.write_video_map(a - 0x800000, data, mask),
                0x900000..=0x903FFE => {
                    self.x1snd.word_w(((a - 0x900000) >> 1) as usize, data, mask)
                }
                _ => {}
            },
            Variant::Staraudi => match a {
                0x200000..=0x23FFFE => {
                    write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask)
                }
                0x500000..=0x57FFFE => {
                    write_be16(&mut self.extra_ram, (a - 0x500000) as usize, data, mask)
                }
                0x700300..=0x70030E => {
                    if (mask & 0x00FF) != 0 {
                        self.sound_bank_w(((a - 0x700300) >> 1) as usize, (data & 0xFF) as u8);
                    }
                }
                0xB00000..=0xB03FFE => {
                    self.x1snd.word_w(((a - 0xB00000) >> 1) as usize, data, mask)
                }
                0xC00000..=0xC7FFFE => self.write_video_map(a - 0xC00000, data, mask),
                _ => {}
            },
            Variant::Telpacfl => match a {
                0x200000..=0x20FFFE => {
                    write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask)
                }
                0x300000..=0x303FFE => {
                    write_be16(&mut self.nvram, (a - 0x300000) as usize, data, mask)
                }
                0x900000..=0x903FFE => {
                    self.x1snd.word_w(((a - 0x900000) >> 1) as usize, data, mask)
                }
                0xB00000..=0xB7FFFE => self.write_video_map(a - 0xB00000, data, mask),
                0xE00010..=0xE0001E if (mask & 0x00FF) != 0 => {
                    self.sound_bank_w(((a - 0xE00010) >> 1) as usize, (data & 0xFF) as u8);
                }
                _ => {}
            },
            Variant::Namcostr => match a {
                0x200000..=0x21FFFE => {
                    write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask)
                }
                0x300000..=0x3003FE => {
                    write_be16(&mut self.nvram, (a - 0x300000) as usize, data, mask)
                }
                0x800000..=0x87FFFE => self.write_video_map(a - 0x800000, data, mask),
                _ => {}
            },
        }
    }

    fn step_audio(&mut self, main_cycles: u64, render_audio: bool) {
        if self.variant == Variant::Namcostr {
            return;
        }
        // On Seta 2, X1-010 shares the CPU clock -> 1 native sample every 512 CPU cycles!
        self.audio_frac += main_cycles;
        let samples = self.audio_frac / 512;
        self.audio_frac %= 512;
        for _ in 0..samples {
            let (l, r) = self.x1snd.step_sample();
            if render_audio {
                self.x1_buf.push(l);
                self.x1_buf.push(r);
            }
        }
    }
}

impl Bus68k for Seta2Hw {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.read_68k_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_68k_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.write_68k_word(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_68k_word(addr & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_68k_word(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.variant.uses_tmp68301() {
            self.tmp.highest_irq()
        } else if self.ablastb_irq2_hold {
            2
        } else {
            0
        }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if self.variant.uses_tmp68301() {
            self.tmp.acknowledge_irq(level)
        } else {
            if level == 2 {
                self.ablastb_irq2_hold = false;
            }
            None
        }
    }
}

impl Stateful for Seta2Hw {
    fn state(&mut self, io: &mut StateIo) {
        self.main_ram.state(io);
        self.extra_ram.state(io);
        self.nvram.state(io);
        self.pal_ram.state(io);
        self.pal_extra.state(io);
        self.tmp.state(io);
        self.vdp.state(io);
        self.x1snd.state(io);
        self.eeprom.state(io);
        self.ablastb_irq2_hold.state(io);
        self.mj_row.state(io);
        self.pzlbowl_lfsr.state(io);
        self.audio_frac.state(io);

        if io.loading() {
            for (dst, &raw) in self.pal_rgba.iter_mut().zip(self.pal_ram.iter()) {
                *dst = xrgb555_to_rgba(raw);
            }
            for slot in 0..8 {
                let bank = self.x1snd.banks[slot];
                self.x1snd.set_bank_128k(slot, bank, &self.x1_rom_full);
            }
        }
    }
}

/// Complete Seta 2 family arcade board driver.
pub struct Seta2Driver {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,
    maincpu: Cpu68k,
    hw: Seta2Hw,
    video_gfx: TileSet,
    coins: CoinImpulse,
    mixer: AudioMixer,
    audio_frac_out: u64,
    indexed_fb: Vec<u16>,
    rgba_fb: Vec<u8>,
}

impl Seta2Driver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Self {
        let variant = Variant::from_shortname(rom_set.desc.shortname);
        let hw = Seta2Hw::new(variant, rom_set);

        let video_rom = build_video_rom(rom_set);
        let video_gfx = decode_x1_020_8x8_8bpp(&video_rom);

        let w = rom_set.desc.screen.width as usize;
        let h = rom_set.desc.screen.height as usize;

        let mut drv = Self {
            rom_set: rom_set.desc,
            config: *config,
            maincpu: Cpu68k::new(),
            hw,
            video_gfx,
            coins: CoinImpulse::default(),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_frac_out: 0,
            indexed_fb: vec![0; w * h],
            rgba_fb: vec![0; w * h * 4],
        };
        drv.apply_config(config);
        drv.reset();
        drv
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        self.coins.update(
            [
                input.pads[0].has(ArcadePad::COIN),
                input.pads[1].has(ArcadePad::COIN),
                input.service_active || input.pads[0].has(ArcadePad::SERVICE),
                input.pads[0].has(ArcadePad::TEST),
            ],
            5,
        );

        let pack_p = |pad: ArcadePad| -> u16 {
            let mut b = 0xFFFFu16;
            if pad.has(ArcadePad::LEFT) {
                b &= !0x01;
            }
            if pad.has(ArcadePad::RIGHT) {
                b &= !0x02;
            }
            if pad.has(ArcadePad::UP) {
                b &= !0x04;
            }
            if pad.has(ArcadePad::DOWN) {
                b &= !0x08;
            }
            if pad.has(ArcadePad::BTN1) {
                b &= !0x10;
            }
            if pad.has(ArcadePad::BTN2) {
                b &= !0x20;
            }
            if pad.has(ArcadePad::BTN3) {
                b &= !0x40;
            }
            if pad.has(ArcadePad::START) {
                b &= !0x80;
            }
            b
        };

        self.hw.in_p1 = pack_p(input.pads[0]);
        self.hw.in_p2 = pack_p(input.pads[1]);

        // Gundam EX Revue extra buttons (BTN4/5/6)
        if self.hw.variant == Variant::Gundamex {
            let mut ex0 = 0xFFFFu16;
            let mut ex1 = 0xFFFFu16;
            if input.pads[0].has(ArcadePad::BTN4) {
                ex0 &= !0x01;
            }
            if input.pads[0].has(ArcadePad::BTN5) {
                ex0 &= !0x02;
            }
            if input.pads[0].has(ArcadePad::BTN6) {
                ex0 &= !0x04;
            }
            if input.pads[1].has(ArcadePad::BTN4) {
                ex1 &= !0x01;
            }
            if input.pads[1].has(ArcadePad::BTN5) {
                ex1 &= !0x02;
            }
            if input.pads[1].has(ArcadePad::BTN6) {
                ex1 &= !0x04;
            }
            self.hw.in_ex0 = ex0;
            self.hw.in_ex1 = ex1;
        }

        // Sammy Shooting lightguns
        if self.hw.variant == Variant::Samshoot {
            let gx1 = if input.pointer.on_screen {
                (input.pointer.x.clamp(0.0, 1.0) * 255.0) as u8
            } else {
                ((0.5 + (f32::from(input.axes[0][0]) / 32767.0) * 0.5).clamp(0.0, 1.0) * 255.0)
                    as u8
            };
            let gy1 = if input.pointer.on_screen {
                (input.pointer.y.clamp(0.0, 1.0) * 255.0) as u8
            } else {
                ((0.5 - (f32::from(input.axes[0][1]) / 32767.0) * 0.5).clamp(0.0, 1.0) * 255.0)
                    as u8
            };
            self.hw.gun1_pos = (u16::from(gy1) << 8) | u16::from(gx1);
            let gx2 = ((0.5 + (f32::from(input.axes[1][0]) / 32767.0) * 0.5).clamp(0.0, 1.0)
                * 255.0) as u8;
            let gy2 = ((0.5 - (f32::from(input.axes[1][1]) / 32767.0) * 0.5).clamp(0.0, 1.0)
                * 255.0) as u8;
            self.hw.gun2_pos = (u16::from(gy2) << 8) | u16::from(gx2);

            // :BUTTONS at 0x400002 (P1 BTN1/2 = bits 0..1, P2 BTN1/2 = bits 4..5)
            let mut btns = 0xFFFFu16;
            if input.pointer.left || input.pads[0].has(ArcadePad::BTN1) {
                btns &= !0x01;
            }
            if input.pointer.right || input.pads[0].has(ArcadePad::BTN2) {
                btns &= !0x02;
            }
            if input.pads[1].has(ArcadePad::BTN1) {
                btns &= !0x10;
            }
            if input.pads[1].has(ArcadePad::BTN2) {
                btns &= !0x20;
            }
            self.hw.in_p1 = btns;

            // :TRIGGER at 0x700000 (bit 7 = P1 START)
            let mut trig = 0xFFFFu16;
            if input.pointer.left || input.pads[0].has(ArcadePad::BTN1) {
                trig &= !0x01;
            }
            if input.pads[1].has(ArcadePad::BTN1) {
                trig &= !0x02;
            }
            if input.pads[0].has(ArcadePad::START) {
                trig &= !0x80;
            }
            self.hw.gun_trigger = trig;

            // :PUMP at 0x700002 (bit 7 = P2 START)
            let mut pump = 0xFFFFu16;
            if input.pointer.right || input.pads[0].has(ArcadePad::BTN2) {
                pump &= !0x01;
            }
            if input.pads[1].has(ArcadePad::BTN2) {
                pump &= !0x02;
            }
            if input.pads[1].has(ArcadePad::START) {
                pump &= !0x80;
            }
            self.hw.gun_pump = pump;
        }

        // Mahjong matrix mapping for mj4simai (gamepad friendly: Start/D-pad/BTN1..6)
        if self.hw.variant == Variant::Mj4simai {
            self.hw.mj_keys = [0x3F; 10];
            let p1 = input.pads[0];
            if p1.has(ArcadePad::START) {
                self.hw.mj_keys[3] &= !0x01;
            }
            if p1.has(ArcadePad::BTN1) {
                self.hw.mj_keys[0] &= !0x01;
            }
            if p1.has(ArcadePad::BTN2) {
                self.hw.mj_keys[0] &= !0x02;
            }
            if p1.has(ArcadePad::BTN3) {
                self.hw.mj_keys[0] &= !0x04;
            }
            if p1.has(ArcadePad::BTN4) {
                self.hw.mj_keys[0] &= !0x08;
            }
            if p1.has(ArcadePad::BTN5) {
                self.hw.mj_keys[1] &= !0x01;
            }
            if p1.has(ArcadePad::BTN6) {
                self.hw.mj_keys[1] &= !0x02;
            }
        }

        let mut sys = 0xFFFFu16;
        if self.coins.active(0) {
            sys &= !0x01;
        }
        if self.coins.active(1) {
            sys &= !0x02;
        }
        if self.coins.active(2) {
            sys &= !0x04;
        }
        if self.coins.active(3) {
            sys &= !0x08;
        }
        self.hw.in_system = sys;
    }

    fn resolve_rgba(&mut self) {
        let pal = &self.hw.pal_rgba;
        for (dst, &pen) in
            self.rgba_fb.as_chunks_mut::<4>().0.iter_mut().zip(self.indexed_fb.iter())
        {
            *dst = pal[(pen as usize) & 0x7FFF];
        }
    }
}

impl ArcadeDriver for Seta2Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        let mhz = f64::from(self.hw.variant.clock_hz()) / 1_000_000.0;
        if self.hw.variant.uses_tmp68301() {
            format!("TMP68301 ({mhz:.2} MHz) | Allumer X1-020/DX-101 | Seta X1-010 (8-bank)")
        } else {
            format!("M68000 ({mhz:.2} MHz) | Allumer X1-020/DX-101 | Seta X1-010")
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.hw.x1_buf.clear();

        let refresh = self.rom_set.screen.refresh_hz;
        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        // Frames on the 68000's clock from VBLANK (the line after the visible area), as MAME's
        // screen (`crate::frame`); VBLANK lasts 2500 us (38 of 256 lines at 60 Hz).
        let (xtal, div) = self.hw.variant.crystal();
        let (start, end) = crate::frame::bounds_rate(
            self.maincpu.cycles(),
            xtal * speed / 100,
            (refresh * 10_000.0).round() as u64 * div,
            10_000,
        );
        let frame_cycles = end - (start + 1) as u64;
        let mut prev = start.max(0) as u64;

        const TOTAL_LINES: usize = 256;
        let vis_w = self.rom_set.screen.width as usize;
        let vis_h = self.rom_set.screen.height as usize;
        let min_x = if self.hw.variant == Variant::Namcostr { 1 } else { 0 };
        let max_x = min_x + vis_w as i32 - 1;

        for i in 0..TOTAL_LINES {
            let line = (vis_h + i) % TOTAL_LINES;
            if self.hw.variant.uses_tmp68301() {
                if i == 38 {
                    self.hw.tmp.set_ext_irq(0, false);
                } else if i == 0 && start >= 0 {
                    self.hw.tmp.set_ext_irq(0, true);
                }
                if self.hw.vdp.check_raster_irq(line as i32) {
                    self.hw.tmp.pulse_ext_irq(1);
                }
            } else if i == 0 && start >= 0 {
                self.hw.ablastb_irq2_hold = true;
            }

            // Render visible scanline BEFORE running the scanline's CPU cycles (or after raster update)
            if render_video && line < vis_h {
                self.hw.vdp.render_scanline(
                    &self.video_gfx,
                    &mut self.indexed_fb,
                    vis_w,
                    min_x,
                    max_x,
                    line as i32,
                    0,
                );
            }

            let target = if i + 1 == TOTAL_LINES {
                end
            } else {
                crate::frame::at(start, frame_cycles * (i as u64 + 1) / TOTAL_LINES as u64)
            };
            let cyc = target.saturating_sub(prev);
            prev = target;
            while self.maincpu.cycles() < target {
                self.maincpu.step(&mut self.hw);
            }

            if self.hw.variant.uses_tmp68301() {
                self.hw.tmp.step_timers(cyc as u32);
            }
            self.hw.step_audio(cyc, render_audio);
        }

        if render_video {
            self.resolve_rgba();
        }

        let rate_num = u64::from(DEFAULT_SAMPLE_RATE) * 10_000;
        let rate_den = (refresh * 10_000.0).round() as u64;
        self.audio_frac_out += rate_num;
        let out_frames = (self.audio_frac_out / rate_den) as usize;
        self.audio_frac_out %= rate_den;

        self.mixer.begin_frame(out_frames);
        if render_audio && !self.hw.x1_buf.is_empty() {
            // One speaker (MAME `seta2`: both outputs to "mono" at 1.0). The X1-010 gives a
            // channel at full volume as sample x 15 here and as sample x 15 x 546 / 256 there.
            let mono: Vec<i16> = self
                .hw
                .x1_buf
                .as_chunks::<2>()
                .0
                .iter()
                .map(|[l, r]| ((i32::from(*l) + i32::from(*r)) / 2) as i16)
                .collect();
            self.mixer.mix_resampled_mono(&mono, 2 * 546);
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.hw.reset_preserve_nvram();
        self.maincpu.reset(&mut self.hw);
        self.coins = CoinImpulse::default();
        self.mixer.reset();
        self.audio_frac_out = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.rom_set.screen.width,
            height: self.rom_set.screen.height,
            rgba: &self.rgba_fb,
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        let (d1, d2) = self.hw.variant.default_dsw();
        self.hw.in_dsw1 = d1;
        self.hw.in_dsw2 = d2;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.maincpu.state(io);
        self.hw.state(io);
        self.coins.state(io);
        self.mixer.state(io);
        self.audio_frac_out.state(io);
    }

    fn nvram(&self) -> Option<&[u8]> {
        match self.hw.variant {
            Variant::Gundamex => Some(&self.hw.eeprom.data),
            Variant::Reelquak | Variant::Samshoot | Variant::Telpacfl | Variant::Namcostr => {
                Some(&self.hw.nvram)
            }
            _ => None,
        }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        match self.hw.variant {
            Variant::Gundamex => self.hw.eeprom.load(data),
            Variant::Reelquak | Variant::Samshoot | Variant::Telpacfl | Variant::Namcostr => {
                let len = data.len().min(self.hw.nvram.len());
                self.hw.nvram[..len].copy_from_slice(&data[..len]);
            }
            _ => {}
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.main_ram)
    }
}

fn reconstruct_region(rom_set: &LoadedRomSet, name: &str, conts: &[Seta2Continue]) -> Vec<u8> {
    let mut out = rom_set.region(name).map(<[u8]>::to_vec).unwrap_or_default();
    for cc in conts {
        if cc.dst_region != name {
            continue;
        }
        if out.len() < cc.dst_total_size {
            out.resize(cc.dst_total_size, 0);
        }
        if let Some(src) = rom_set.region(cc.src_region) {
            for &(src_off, dst_off, len) in cc.chunks {
                for i in 0..len {
                    let s_idx = src_off + i;
                    let d_idx = dst_off + i * cc.stride;
                    if s_idx < src.len() && d_idx < out.len() {
                        out[d_idx] = src[s_idx];
                    }
                }
            }
        }
    }
    out
}

/// Reassembles Seta 2's X1-020 `"video"` ROM from either plain `"video"` or 4x 16-bit word lanes
/// (`video_w0..video_w3` matching `ROM_LOAD64_WORD`, including `ROM_CONTINUE` lanes on `grdiansbl`).
fn build_video_rom(rom_set: &LoadedRomSet) -> Vec<u8> {
    let short = rom_set.desc.shortname;
    let total_size = seta2_roms::video_region_size(short);
    let conts = seta2_roms::continue_chunks(short);

    if let Some(plain) = rom_set.region("video") {
        let mut out = vec![0u8; total_size.max(plain.len())];
        out[..plain.len()].copy_from_slice(plain);
        return out;
    }

    let w0 = reconstruct_region(rom_set, "video_w0", conts);
    let w1 = reconstruct_region(rom_set, "video_w1", conts);
    let w2 = reconstruct_region(rom_set, "video_w2", conts);
    let w3 = reconstruct_region(rom_set, "video_w3", conts);

    let lane_len = (total_size / 4).max(w0.len()).max(w1.len()).max(w2.len()).max(w3.len());
    let mut out = vec![0u8; lane_len * 4];
    let words = lane_len / 2;
    for i in 0..words {
        let s = i * 2;
        let d = i * 8;
        if s + 1 < w0.len() {
            out[d] = w0[s];
            out[d + 1] = w0[s + 1];
        }
        if s + 1 < w1.len() {
            out[d + 2] = w1[s];
            out[d + 3] = w1[s + 1];
        }
        if s + 1 < w2.len() {
            out[d + 4] = w2[s];
            out[d + 5] = w2[s + 1];
        }
        if s + 1 < w3.len() {
            out[d + 6] = w3[s];
            out[d + 7] = w3[s + 1];
        }
    }
    out
}

fn patch_namcostr(rom: &mut [u8]) {
    let mask_range = |buf: &mut [u8], start: usize, end: usize| {
        let mut a = start;
        while a + 1 < end && a + 1 < buf.len() {
            let w = u16::from_be_bytes([buf[a], buf[a + 1]]) & 0xFBFF;
            let b = w.to_be_bytes();
            buf[a] = b[0];
            buf[a + 1] = b[1];
            a += 2;
        }
    };
    mask_range(rom, 0x000, 0x100);
    let mut a = 0x100usize;
    while a + 1 < 0x180 && a + 1 < rom.len() {
        let w = u16::from_be_bytes([rom[a], rom[a + 1]]);
        if (w & 0x0200) == 0 {
            let b = (w & 0xFBFF).to_be_bytes();
            rom[a] = b[0];
            rom[a + 1] = b[1];
        }
        a += 2;
    }
    mask_range(rom, 0x184, 0x186);
    mask_range(rom, 0x204, 0x2AE);
    mask_range(rom, 0x2B0, 0x32C);
    mask_range(rom, 0x332, 0x334);
    mask_range(rom, 0x336, 0x344);
    mask_range(rom, 0x348, 0x364);
    mask_range(rom, 0x368, 0x370);
    mask_range(rom, 0x374, 0x3AE);
    mask_range(rom, 0x3B0, 0x400);
}

#[inline]
fn read_be16(mem: &[u8], off: usize) -> u16 {
    if off + 1 < mem.len() { u16::from_be_bytes([mem[off], mem[off + 1]]) } else { 0xFFFF }
}

#[inline]
fn write_be16(mem: &mut [u8], off: usize, data: u16, mask: u16) {
    if off + 1 < mem.len() {
        let cur = u16::from_be_bytes([mem[off], mem[off + 1]]);
        let next = (cur & !mask) | (data & mask);
        let b = next.to_be_bytes();
        mem[off] = b[0];
        mem[off + 1] = b[1];
    }
}

fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Seta2Driver::new(rom_set, config)))
}
