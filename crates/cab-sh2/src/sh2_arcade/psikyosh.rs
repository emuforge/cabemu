//! Psikyo SH-2 (`psikyosh.cpp`, PS3v1 / PS5 / PS5v2) arcade board driver.
//!
//! Hardware architecture (audited MAME `mame0289` `src/mame/psikyo/psikyosh.cpp`,
//! `psikyosh.h`, `psikyosh_v.cpp`, BSD-3-Clause):
//! - Main CPU: Hitachi SH7604 (SH-2) @ 28.63635 MHz (`57.272727 MHz / 2`, `forge-sh2`)
//! - Video chip: Psikyo PS6406B custom VDP (`320x224 @ 60 Hz`, or `320x240 @ 61.68 Hz`
//!   on `tgm2`/`tgm2p`), up to 1024 sprites with zoom LUT + Z-buffer + per-sprite/per-pen
//!   alpha, 4 tilemap layers with row/line scroll, zoom, and alpha, plus pre-line fill
//!   and post-line blend layers
//! - Sound chip: Yamaha YMF278B (OPL4) @ 28.63635 MHz (`forge-ymf278b`), up to 4 MiB
//!   sample ROM, IRQ wired to SH-2 IRL 12
//! - NVRAM: 93C56 (256 x 8-bit) Microwire serial EEPROM (`forge-eeprom`)

use cab_board::{
    ArcadeDriver, ArcadePad, CpuMode, DriverConfig, FrameInput, Region, VideoFrame, frame,
};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_sh2::{Bus as Sh2Bus, Plain, Sh2};
use forge_state::{StateIo, Stateful};
use forge_ymf278b::{CLOCKS_PER_SAMPLE as YMF_CLOCKS_PER_SAMPLE, WaveMemory, Ymf278b};

use crate::sh2_arcade::common::{
    Eeprom93c56x8, alpha_blend_rgba, effective_pad, frame_audio_samples, pal6bit,
};
use crate::sh2_arcade::psikyosh_manifest::{PsikyoshMeta, PsikyoshVariant, meta_for};

/// Master oscillator (`57.272727 MHz`) and SH7604 / YMF278B clock (`MASTER / 2`).
const CPU_CLOCK_HZ: u64 = 28_636_364;
const SCREEN_W: usize = 320;
const VBLANK_IRQ_LEVEL: u8 = 4;
const YMF_IRQ_LEVEL: u8 = 12;

/// Exact frame rate fraction for `tgm2`/`tgm2p`: `57_272_727 / (8 * 443 * 262)`.
const TGM2_FPS_NUM: u64 = 57_272_727;
const TGM2_FPS_DEN: u64 = 8 * 443 * 262;

const MAIN_RAM_SIZE: usize = 0x10_0000;
const SPRITE_RAM_SIZE: usize = 0x01_0000;
const PALETTE_RAM_SIZE: usize = 0x5000;
const PALETTE_ENTRIES: usize = PALETTE_RAM_SIZE / 4;
const ZOOM_RAM_SIZE: usize = 0x0200;
const EXTRA_RAM_SIZE: usize = 0x0200;
const MAX_SPRITES: usize = 0x0800 / 2;

const STATE_TAG: [u8; 4] = *b"PSH\0";
const STATE_VERSION: u32 = 1;

/// Direct linear 4 MiB wave ROM mapper for YMF278B on `psikyosh`.
struct LinearYmfMem<'a> {
    rom: &'a [u8],
}

impl WaveMemory for LinearYmfMem<'_> {
    #[inline(always)]
    fn read_u8(&self, addr: u32) -> u8 {
        if self.rom.is_empty() {
            return 0;
        }
        let idx = (addr as usize) % self.rom.len();
        self.rom[idx]
    }
}

/// Latched PS6406B sprite entry captured at VBLANK start.
#[derive(Clone, Copy, Default)]
struct SpriteEntry {
    ypos: i32,
    xpos: i32,
    high: u8,
    wide: u8,
    flpy: bool,
    flpx: bool,
    bg_pri: u8,
    zoomy: u8,
    zoomx: u8,
    tnum: u32,
    colr: u16,
    dpth_8bpp: bool,
    alpha: u8,
}

/// Sign-extends an `n`-bit value in `val` to `i32`.
#[inline]
const fn sext(val: u32, bits: u32) -> i32 {
    let shift = 32 - bits;
    ((val << shift) as i32) >> shift
}

/// Computes the 256-entry PS6406B background zoom table (6.10 fixed-point).
pub(crate) fn build_bg_zoom_table() -> [u16; 256] {
    let mut table = [0u16; 256];
    let mut i = 0usize;
    while i < 256 {
        table[i] = ((64 * 0x400) / (i + 64)) as u16;
        i += 1;
    }
    table
}

/// Computes the 256-entry PS6406B per-pen alpha table (pens `0xC0..=0xFF` fade).
pub(crate) fn build_alpha_table() -> [u8; 256] {
    let mut table = [0xFFu8; 256];
    let mut i = 0usize;
    while i < 0x40 {
        table[i + 0xC0] = pal6bit((0x3F - i) as u32);
        i += 1;
    }
    table
}

/// Shared memory bus and peripherals for Psikyo SH-2 boards.
struct PsikyoshHardware {
    meta: PsikyoshMeta,
    config: DriverConfig,

    main_rom: Vec<u8>,
    gfx_rom: Vec<u8>,
    ymf_rom: Vec<u8>,

    main_ram: Vec<u8>,
    spriteram: Vec<u8>,
    palram: Vec<u8>,
    pal_rgba: Vec<[u8; 4]>,
    zoomram: Vec<u8>,
    extra_ram: Vec<u8>,
    vidregs: [u32; 8],
    gfx_bank: u16,

    ymf: Ymf278b,
    eeprom: Eeprom93c56x8,
    input: FrameInput,
    vbl_irq_pending: bool,
}

impl PsikyoshHardware {
    fn new(rom_set: &LoadedRomSet, config: DriverConfig) -> Result<Self, String> {
        let meta = meta_for(rom_set.desc.shortname);
        let mut main_rom = rom_set
            .region("maincpu")
            .ok_or_else(|| "psikyosh: missing maincpu ROM region".to_string())?
            .to_vec();

        // Compact s1945iiibl u3 data loaded at 0x40_0000 down to 0x20_0000.
        if meta.variant == PsikyoshVariant::S1945iiiBl && main_rom.len() >= 0x48_0000 {
            main_rom.copy_within(0x40_0000..0x48_0000, 0x20_0000);
            main_rom.truncate(0x28_0000);
        }

        let gfx_rom = rom_set.region("gfx").unwrap_or(&[]).to_vec();
        let ymf_rom = rom_set.region("ymf").unwrap_or(&[]).to_vec();

        let mut eeprom = Eeprom93c56x8::new(0x00);
        if let Some(init) = rom_set.region("eeprom") {
            eeprom.load(init);
        }

        Ok(Self {
            meta,
            config,
            main_rom,
            gfx_rom,
            ymf_rom,
            main_ram: vec![0u8; MAIN_RAM_SIZE],
            spriteram: vec![0u8; SPRITE_RAM_SIZE],
            palram: vec![0u8; PALETTE_RAM_SIZE],
            pal_rgba: vec![[0, 0, 0, 0xFF]; PALETTE_ENTRIES],
            zoomram: vec![0u8; ZOOM_RAM_SIZE],
            extra_ram: vec![0u8; EXTRA_RAM_SIZE],
            vidregs: [0u32; 8],
            gfx_bank: 0,
            ymf: Ymf278b::new(),
            eeprom,
            input: FrameInput::default(),
            vbl_irq_pending: false,
        })
    }

    fn reset_volatile(&mut self) {
        self.main_ram.fill(0);
        self.spriteram.fill(0);
        self.palram.fill(0);
        self.pal_rgba.fill([0, 0, 0, 0xFF]);
        self.zoomram.fill(0);
        self.extra_ram.fill(0);
        self.vidregs = [0; 8];
        self.gfx_bank = 0;
        self.ymf.reset();
        self.vbl_irq_pending = false;
    }

    #[inline]
    fn rebuild_palette_cache(&mut self) {
        for (i, chunk) in self.palram.as_chunks::<4>().0.iter().enumerate() {
            self.pal_rgba[i] = [chunk[0], chunk[1], chunk[2], 0xFF];
        }
    }

    #[inline]
    fn update_palette_entry(&mut self, byte_off: usize) {
        let idx = byte_off >> 2;
        if idx < PALETTE_ENTRIES {
            let base = idx << 2;
            self.pal_rgba[idx] =
                [self.palram[base], self.palram[base + 1], self.palram[base + 2], 0xFF];
        }
    }

    #[inline]
    fn read_inputs_u32(&self) -> u32 {
        let p1 = effective_pad(&self.input, 0);
        let p2 = effective_pad(&self.input, 1);
        let mut val = 0xFFFF_FFFFu32;

        // Coin / service / test (active-low bits 0..5).
        if p1.has(ArcadePad::COIN) {
            val &= !0x0000_0001;
        }
        if p2.has(ArcadePad::COIN) {
            val &= !0x0000_0002;
        }
        if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
            val &= !0x0000_0010;
        }
        if p1.has(ArcadePad::TEST) || p2.has(ArcadePad::TEST) || self.input.service_active {
            val &= !0x0000_0020;
        }

        // Player 1 controls (active-low bits 31..24).
        if p1.has(ArcadePad::UP) {
            val &= !0x8000_0000;
        }
        if p1.has(ArcadePad::DOWN) {
            val &= !0x4000_0000;
        }
        if p1.has(ArcadePad::RIGHT) {
            val &= !0x2000_0000;
        }
        if p1.has(ArcadePad::LEFT) {
            val &= !0x1000_0000;
        }
        if p1.has(ArcadePad::BTN1) {
            val &= !0x0800_0000;
        }
        if p1.has(ArcadePad::BTN2) {
            val &= !0x0400_0000;
        }
        if !self.meta.four_button_daraku && p1.has(ArcadePad::BTN3) {
            val &= !0x0200_0000;
        }
        if p1.has(ArcadePad::START) {
            val &= !0x0100_0000;
        }

        // Player 2 controls (active-low bits 23..16).
        if p2.has(ArcadePad::UP) {
            val &= !0x0080_0000;
        }
        if p2.has(ArcadePad::DOWN) {
            val &= !0x0040_0000;
        }
        if p2.has(ArcadePad::RIGHT) {
            val &= !0x0020_0000;
        }
        if p2.has(ArcadePad::LEFT) {
            val &= !0x0010_0000;
        }
        if p2.has(ArcadePad::BTN1) {
            val &= !0x0008_0000;
        }
        if p2.has(ArcadePad::BTN2) {
            val &= !0x0004_0000;
        }
        if !self.meta.four_button_daraku && p2.has(ArcadePad::BTN3) {
            val &= !0x0002_0000;
        }
        if p2.has(ArcadePad::START) {
            val &= !0x0001_0000;
        }

        // Daraku Tenshi 4-button fighting extras (bits 15..10).
        if self.meta.four_button_daraku {
            if p1.has(ArcadePad::BTN3) {
                val &= !0x0000_8000;
            }
            if p1.has(ArcadePad::BTN4) {
                val &= !0x0000_4000;
            }
            if p2.has(ArcadePad::BTN3) {
                val &= !0x0000_0800;
            }
            if p2.has(ArcadePad::BTN4) {
                val &= !0x0000_0400;
            }
        }

        val
    }

    #[inline]
    fn read_jp4_u32(&self) -> u32 {
        let mut val = match self.config.region {
            Region::Japan => 0x0000_0000,
            Region::Auto | Region::World | Region::Usa | Region::Europe => self.meta.jp4_default,
        };
        if self.eeprom.output() {
            val |= 0x1000_0000;
        }
        val
    }

    #[inline]
    fn read_gfx_bank_u8(&self, off: usize) -> u8 {
        if self.gfx_rom.is_empty() {
            return 0;
        }
        let base = (self.gfx_bank as usize) << 17;
        let idx = base + (off & 0x1_FFFF);
        self.gfx_rom.get(idx).copied().unwrap_or(0)
    }

    #[inline]
    fn write_eeprom_u8(&mut self, data: u8) {
        self.eeprom.wire((data & 0x80) != 0, (data & 0x40) != 0, (data & 0x20) != 0);
    }

    #[inline]
    fn write_irqctrl(&mut self, data: u32) {
        if (data & 0x00C0_0000) == 0 {
            self.vbl_irq_pending = false;
        }
    }

    #[inline]
    fn write_vidreg(&mut self, idx: usize, data: u32, mask: u32) {
        let old = self.vidregs[idx];
        let new = (old & !mask) | (data & mask);
        self.vidregs[idx] = new;
        if idx == 4 && ((old ^ new) & 0x0FFF) != 0 {
            self.gfx_bank = (new & 0x0FFF) as u16;
        }
    }

    #[inline]
    fn read_io_u32(&self, off: u32) -> u32 {
        if off < 4 { self.read_inputs_u32() } else { self.read_jp4_u32() }
    }

    #[inline]
    fn is_bootleg(&self) -> bool {
        matches!(self.meta.variant, PsikyoshVariant::S1945iiiBl | PsikyoshVariant::S1945iiiBla)
    }

    #[inline]
    fn read_video_u8(&self, off: u32) -> u8 {
        match off {
            0x00000..=0x0FFFF => {
                if self.is_bootleg() && (0x3000..=0x31FF).contains(&off) {
                    return self.zoomram[(off - 0x3000) as usize];
                }
                self.spriteram[off as usize]
            }
            0x30000..=0x301FF if self.meta.variant == PsikyoshVariant::S1945iiiBla => {
                self.extra_ram[(off - 0x30000) as usize]
            }
            0x40000..=0x44FFF => self.palram[(off - 0x40000) as usize],
            0x50000..=0x501FF if !self.is_bootleg() => self.zoomram[(off - 0x50000) as usize],
            0x53FE0..=0x53FFF if self.is_bootleg() => {
                let reg = ((off - 0x53FE0) >> 2) as usize;
                let shift = (3 - (off & 3)) * 8;
                (self.vidregs[reg] >> shift) as u8
            }
            0x5FFE0..=0x5FFFF if !self.is_bootleg() => {
                let reg = ((off - 0x5FFE0) >> 2) as usize;
                let shift = (3 - (off & 3)) * 8;
                (self.vidregs[reg] >> shift) as u8
            }
            0x60000..=0x7FFFF => self.read_gfx_bank_u8((off - 0x60000) as usize),
            _ => 0,
        }
    }

    #[inline]
    fn write_video_u8(&mut self, off: u32, val: u8) {
        match off {
            0x00000..=0x0FFFF => {
                if self.is_bootleg() && (0x3000..=0x31FF).contains(&off) {
                    self.zoomram[(off - 0x3000) as usize] = val;
                    return;
                }
                self.spriteram[off as usize] = val;
            }
            0x30000..=0x301FF if self.meta.variant == PsikyoshVariant::S1945iiiBla => {
                self.extra_ram[(off - 0x30000) as usize] = val;
            }
            0x40000..=0x44FFF => {
                let p = (off - 0x40000) as usize;
                self.palram[p] = val;
                self.update_palette_entry(p);
            }
            0x50000..=0x501FF if !self.is_bootleg() => {
                self.zoomram[(off - 0x50000) as usize] = val;
            }
            0x53FDC..=0x53FDF if self.is_bootleg() => {
                let shift = (3 - (off & 3)) * 8;
                self.write_irqctrl(u32::from(val) << shift);
            }
            0x53FE0..=0x53FFF if self.is_bootleg() => {
                let reg = ((off - 0x53FE0) >> 2) as usize;
                let shift = (3 - (off & 3)) * 8;
                self.write_vidreg(reg, u32::from(val) << shift, 0xFF << shift);
            }
            0x5FFDC..=0x5FFDF if !self.is_bootleg() => {
                let shift = (3 - (off & 3)) * 8;
                self.write_irqctrl(u32::from(val) << shift);
            }
            0x5FFE0..=0x5FFFF if !self.is_bootleg() => {
                let reg = ((off - 0x5FFE0) >> 2) as usize;
                let shift = (3 - (off & 3)) * 8;
                self.write_vidreg(reg, u32::from(val) << shift, 0xFF << shift);
            }
            _ => {}
        }
    }

    #[inline]
    fn write_video_u32(&mut self, off: u32, val: u32) {
        let bytes = val.to_be_bytes();
        match off {
            0x00000..=0x0FFFC => {
                if self.is_bootleg() && (0x3000..=0x31FC).contains(&off) {
                    let o = (off - 0x3000) as usize;
                    self.zoomram[o..o + 4].copy_from_slice(&bytes);
                    return;
                }
                let o = off as usize;
                self.spriteram[o..o + 4].copy_from_slice(&bytes);
            }
            0x30000..=0x301FC if self.meta.variant == PsikyoshVariant::S1945iiiBla => {
                let o = (off - 0x30000) as usize;
                self.extra_ram[o..o + 4].copy_from_slice(&bytes);
            }
            0x40000..=0x44FFC => {
                let o = (off - 0x40000) as usize;
                self.palram[o..o + 4].copy_from_slice(&bytes);
                self.pal_rgba[o >> 2] = [bytes[0], bytes[1], bytes[2], 0xFF];
            }
            0x50000..=0x501FC if !self.is_bootleg() => {
                let o = (off - 0x50000) as usize;
                self.zoomram[o..o + 4].copy_from_slice(&bytes);
            }
            0x53FDC if self.is_bootleg() => self.write_irqctrl(val),
            0x53FE0..=0x53FFC if self.is_bootleg() => {
                let reg = ((off - 0x53FE0) >> 2) as usize;
                self.write_vidreg(reg, val, 0xFFFF_FFFF);
            }
            0x5FFDC if !self.is_bootleg() => self.write_irqctrl(val),
            0x5FFE0..=0x5FFFC if !self.is_bootleg() => {
                let reg = ((off - 0x5FFE0) >> 2) as usize;
                self.write_vidreg(reg, val, 0xFFFF_FFFF);
            }
            _ => {}
        }
    }

    #[inline]
    fn read_data_rom(&self, off: usize) -> u8 {
        let base =
            if self.meta.variant == PsikyoshVariant::S1945iiiBl { 0x20_0000 } else { 0x10_0000 };
        self.main_rom.get(base + off).copied().unwrap_or(0)
    }

    #[inline]
    fn main_rom_limit(&self) -> u32 {
        if self.meta.variant == PsikyoshVariant::S1945iiiBl { 0x001F_FFFF } else { 0x000F_FFFF }
    }

    #[inline]
    fn is_ps3(&self) -> bool {
        self.meta.variant == PsikyoshVariant::Ps3V1
    }

    #[inline]
    fn read_ymf(&mut self, reg: u8) -> u8 {
        let mem = LinearYmfMem { rom: &self.ymf_rom };
        self.ymf.read_port_mem(reg, &mem)
    }

    #[inline]
    fn write_ymf(&mut self, reg: u8, val: u8) {
        let mut mem = LinearYmfMem { rom: &self.ymf_rom };
        self.ymf.write_port_mem(reg, val, &mut mem);
    }
}

impl Sh2Bus for PsikyoshHardware {
    /// Main RAM, and the program ROM, which nothing writes.
    #[inline]
    fn plain(&self, addr: u32) -> Plain {
        let a = addr & 0x1FFF_FFFF;
        if (0x0600_0000..=0x060F_FFFF).contains(&a) {
            Plain::ReadWrite
        } else if a <= self.main_rom_limit() {
            Plain::Read
        } else {
            Plain::No
        }
    }

    #[inline(always)]
    fn read_u8(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x1FFF_FFFF;
        if (0x0600_0000..=0x060F_FFFF).contains(&a) {
            return self.main_ram[(a & 0x000F_FFFF) as usize];
        }
        if a <= self.main_rom_limit() {
            return self.main_rom.get(a as usize).copied().unwrap_or(0);
        }

        if self.is_ps3() {
            match a {
                0x0200_0000..=0x020F_FFFF => self.read_data_rom((a & 0x000F_FFFF) as usize),
                0x0300_0000..=0x0307_FFFF => self.read_video_u8(a & 0x0007_FFFF),
                0x0406_0000..=0x0407_FFFF => self.read_gfx_bank_u8((a & 0x0001_FFFF) as usize),
                0x0500_0000..=0x0500_0007 => self.read_ymf((a & 7) as u8),
                0x0580_0000..=0x0580_0007 => {
                    let word = self.read_io_u32(a & 7);
                    (word >> ((3 - (a & 3)) * 8)) as u8
                }
                _ => 0,
            }
        } else {
            match a {
                0x0300_0000..=0x0300_0007 => {
                    let word = self.read_io_u32(a & 7);
                    (word >> ((3 - (a & 3)) * 8)) as u8
                }
                0x0310_0000..=0x0310_0007 => self.read_ymf((a & 7) as u8),
                0x0400_0000..=0x0407_FFFF => self.read_video_u8(a & 0x0007_FFFF),
                0x0500_0000..=0x0507_FFFF => self.read_data_rom((a & 0x0007_FFFF) as usize),
                _ => 0,
            }
        }
    }

    #[inline(always)]
    fn write_u8(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x1FFF_FFFF;
        if (0x0600_0000..=0x060F_FFFF).contains(&a) {
            self.main_ram[(a & 0x000F_FFFF) as usize] = val;
            return;
        }
        if self.is_ps3() {
            match a {
                0x0300_0000..=0x0307_FFFF => self.write_video_u8(a & 0x0007_FFFF, val),
                0x0500_0000..=0x0500_0007 => self.write_ymf((a & 7) as u8, val),
                0x0580_0004 => self.write_eeprom_u8(val),
                _ => {}
            }
        } else {
            match a {
                0x0300_0004 => self.write_eeprom_u8(val),
                0x0310_0000..=0x0310_0007 => self.write_ymf((a & 7) as u8, val),
                0x0400_0000..=0x0407_FFFF => self.write_video_u8(a & 0x0007_FFFF, val),
                _ => {}
            }
        }
    }

    #[inline(always)]
    fn fetch_u16(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x1FFF_FFFE;
        if a < self.main_rom_limit() {
            let o = a as usize;
            if o + 1 < self.main_rom.len() {
                return u16::from_be_bytes([self.main_rom[o], self.main_rom[o + 1]]);
            }
            return 0;
        }
        if (0x0600_0000..=0x060F_FFFE).contains(&a) {
            let o = (a & 0x000F_FFFF) as usize;
            return u16::from_be_bytes([self.main_ram[o], self.main_ram[o + 1]]);
        }
        self.read_u16(addr, at)
    }

    #[inline(always)]
    fn read_u16(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x1FFF_FFFE;
        if (0x0600_0000..=0x060F_FFFE).contains(&a) {
            let o = (a & 0x000F_FFFF) as usize;
            return u16::from_be_bytes([self.main_ram[o], self.main_ram[o + 1]]);
        }
        if a < self.main_rom_limit() {
            let o = a as usize;
            if o + 1 < self.main_rom.len() {
                return u16::from_be_bytes([self.main_rom[o], self.main_rom[o + 1]]);
            }
            return 0;
        }
        let hi = self.read_u8(a, at);
        let lo = self.read_u8(a.wrapping_add(1), at);
        u16::from_be_bytes([hi, lo])
    }

    #[inline(always)]
    fn read_u32(&mut self, addr: u32, at: u64) -> u32 {
        let a = addr & 0x1FFF_FFFC;
        if (0x0600_0000..=0x060F_FFFC).contains(&a) {
            let o = (a & 0x000F_FFFF) as usize;
            return u32::from_be_bytes([
                self.main_ram[o],
                self.main_ram[o + 1],
                self.main_ram[o + 2],
                self.main_ram[o + 3],
            ]);
        }
        if a + 3 <= self.main_rom_limit() {
            let o = a as usize;
            if o + 3 < self.main_rom.len() {
                return u32::from_be_bytes([
                    self.main_rom[o],
                    self.main_rom[o + 1],
                    self.main_rom[o + 2],
                    self.main_rom[o + 3],
                ]);
            }
            return 0;
        }
        if self.is_ps3() {
            if a == 0x0580_0000 {
                return self.read_inputs_u32();
            }
            if a == 0x0580_0004 {
                return self.read_jp4_u32();
            }
        } else {
            if a == 0x0300_0000 {
                return self.read_inputs_u32();
            }
            if a == 0x0300_0004 {
                return self.read_jp4_u32();
            }
        }
        let b0 = self.read_u8(a, at);
        let b1 = self.read_u8(a.wrapping_add(1), at);
        let b2 = self.read_u8(a.wrapping_add(2), at);
        let b3 = self.read_u8(a.wrapping_add(3), at);
        u32::from_be_bytes([b0, b1, b2, b3])
    }

    #[inline(always)]
    fn write_u16(&mut self, addr: u32, val: u16, at: u64) {
        let a = addr & 0x1FFF_FFFE;
        if (0x0600_0000..=0x060F_FFFE).contains(&a) {
            let o = (a & 0x000F_FFFF) as usize;
            let bytes = val.to_be_bytes();
            self.main_ram[o] = bytes[0];
            self.main_ram[o + 1] = bytes[1];
            return;
        }
        let bytes = val.to_be_bytes();
        self.write_u8(a, bytes[0], at);
        self.write_u8(a.wrapping_add(1), bytes[1], at);
    }

    #[inline(always)]
    fn write_u32(&mut self, addr: u32, val: u32, at: u64) {
        let a = addr & 0x1FFF_FFFC;
        if (0x0600_0000..=0x060F_FFFC).contains(&a) {
            let o = (a & 0x000F_FFFF) as usize;
            self.main_ram[o..o + 4].copy_from_slice(&val.to_be_bytes());
            return;
        }
        if self.is_ps3() {
            if (0x0300_0000..=0x0307_FFFC).contains(&a) {
                self.write_video_u32(a & 0x0007_FFFF, val);
                return;
            }
        } else if (0x0400_0000..=0x0407_FFFC).contains(&a) {
            self.write_video_u32(a & 0x0007_FFFF, val);
            return;
        }
        let bytes = val.to_be_bytes();
        self.write_u8(a, bytes[0], at);
        self.write_u8(a.wrapping_add(1), bytes[1], at);
        self.write_u8(a.wrapping_add(2), bytes[2], at);
        self.write_u8(a.wrapping_add(3), bytes[3], at);
    }

    #[inline(always)]
    fn irq_level(&self) -> u8 {
        if self.ymf.irq() {
            YMF_IRQ_LEVEL
        } else if self.vbl_irq_pending {
            VBLANK_IRQ_LEVEL
        } else {
            0
        }
    }
}

/// Psikyo SH-2 (`psikyosh.cpp`) arcade board driver instance.
pub struct PsikyoshDriver {
    desc: &'static RomSetDesc,
    cpu: Sh2,
    hw: PsikyoshHardware,
    screen_h: usize,

    bg_zoom: [u16; 256],
    alphatable: [u8; 256],
    spritelist: Vec<SpriteEntry>,
    sprite_count: usize,
    z_buf: Vec<u16>,
    zoom_buf: Vec<u8>,

    fb: Vec<u8>,
    mixer: AudioMixer,
    ymf_buf: Vec<i16>,
    ymf_frac: u64,
    out_frac: u64,
    frame_count: u64,
}

impl PsikyoshDriver {
    /// Creates a new Psikyo SH-2 driver instance from `rom_set`.
    ///
    /// # Errors
    /// Returns an error if the required `maincpu` ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let hw = PsikyoshHardware::new(rom_set, *config)?;
        let screen_h = hw.meta.screen_height as usize;
        let mut drv = Self {
            desc: rom_set.desc,
            cpu: Sh2::new(),
            hw,
            screen_h,
            bg_zoom: build_bg_zoom_table(),
            alphatable: build_alpha_table(),
            spritelist: vec![SpriteEntry::default(); MAX_SPRITES],
            sprite_count: 0,
            z_buf: vec![0u16; SCREEN_W * screen_h],
            zoom_buf: vec![0u8; 256 * 256],
            fb: vec![0u8; SCREEN_W * screen_h * 4],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ymf_buf: Vec::with_capacity(1600),
            ymf_frac: 0,
            out_frac: 0,
            frame_count: 0,
        };
        drv.cpu.reset(&mut drv.hw);
        Ok(drv)
    }

    fn effective_cpu_clock(&self) -> u64 {
        let pct = u64::from(self.hw.config.cpu_speed_percent.clamp(25, 400));
        (CPU_CLOCK_HZ * pct) / 100
    }

    #[inline]
    fn fps_rational(&self) -> (u64, u64) {
        if self.hw.meta.variant == PsikyoshVariant::Ps5_240 {
            (TGM2_FPS_NUM, TGM2_FPS_DEN)
        } else {
            (60, 1)
        }
    }

    #[inline]
    fn spriteram_u32(&self, word_idx: usize) -> u32 {
        let off = (word_idx << 2) & (SPRITE_RAM_SIZE - 4);
        u32::from_be_bytes([
            self.hw.spriteram[off],
            self.hw.spriteram[off + 1],
            self.hw.spriteram[off + 2],
            self.hw.spriteram[off + 3],
        ])
    }

    #[inline]
    fn zoom_u16(&self, idx: u8) -> u16 {
        let off = (idx as usize) << 1;
        u16::from_be_bytes([self.hw.zoomram[off], self.hw.zoomram[off + 1]])
    }

    #[inline]
    fn bg_layer_enable(&self, n: usize) -> bool {
        ((self.hw.vidregs[7] << (4 * n)) & 0x0000_8000) != 0
    }

    #[inline]
    fn bg_depth_8bpp(&self, n: usize) -> bool {
        ((self.hw.vidregs[7] << (4 * n)) & 0x0000_4000) != 0
    }

    #[inline]
    fn bg_large(&self, n: usize) -> bool {
        ((self.hw.vidregs[7] << (4 * n)) & 0x0000_1000) != 0
    }

    #[inline]
    fn bg_type(&self, n: usize) -> u8 {
        (((self.hw.vidregs[6] << (8 * n)) & 0x7F00_0000) >> 24) as u8
    }

    #[inline]
    fn bg_line(&self, n: usize) -> bool {
        ((self.hw.vidregs[6] << (8 * n)) & 0x8000_0000) != 0
    }

    #[inline]
    fn sprite_pri(&self, n: u8) -> u8 {
        (((self.hw.vidregs[2] << (4 * (n as usize))) & 0xF000_0000) >> 28) as u8
    }

    #[inline]
    fn sprite_alpha_reg(&self, idx: u8) -> u8 {
        let word = self.hw.vidregs[(idx >> 2) as usize & 1];
        let shift = (3 - (idx & 3)) * 8;
        (word >> shift) as u8
    }

    /// Latches the PS6406B sprite list at VBLANK start (`psikyosh_v.cpp:get_sprites`).
    fn latch_sprites(&mut self) {
        let mut count = 0usize;
        while count < MAX_SPRITES {
            let list_off = 0x3800 + (count << 1);
            let listdat =
                u16::from_be_bytes([self.hw.spriteram[list_off], self.hw.spriteram[list_off + 1]]);
            let sprnum = ((listdat & 0x03FF) as usize) << 2;

            let w0 = self.spriteram_u32(sprnum);
            let w1 = self.spriteram_u32(sprnum + 1);
            let w2 = self.spriteram_u32(sprnum + 2);

            self.spritelist[count] = SpriteEntry {
                ypos: sext((w0 & 0x03FF_0000) >> 16, 10),
                xpos: sext(w0 & 0x0000_03FF, 10),
                high: (((w1 & 0x0F00_0000) >> 24) + 1) as u8,
                wide: (((w1 & 0x0000_0F00) >> 8) + 1) as u8,
                flpy: (w1 & 0x8000_0000) != 0,
                flpx: (w1 & 0x0000_8000) != 0,
                bg_pri: ((w1 & 0x0000_3000) >> 12) as u8,
                zoomy: ((w1 & 0x00FF_0000) >> 16) as u8,
                zoomx: (w1 & 0x0000_00FF) as u8,
                tnum: w2 & 0x0007_FFFF,
                alpha: ((w2 & 0x0070_0000) >> 20) as u8,
                dpth_8bpp: (w2 & 0x0080_0000) != 0,
                colr: ((w2 & 0xFF00_0000) >> 24) as u16,
            };
            count += 1;
            if (listdat & 0x4000) != 0 {
                break;
            }
        }
        self.sprite_count = count;
    }

    #[inline]
    fn decode_tile_row(&self, code: u32, row: usize, depth_8bpp: bool, out: &mut [u8; 16]) {
        let gfx = &self.hw.gfx_rom;
        if gfx.is_empty() {
            out.fill(0);
            return;
        }
        if depth_8bpp {
            let tile_count = gfx.len() >> 8;
            if tile_count == 0 {
                out.fill(0);
                return;
            }
            let base = ((code as usize % tile_count) << 8) + (row << 4);
            out.copy_from_slice(&gfx[base..base + 16]);
        } else {
            let tile_count = gfx.len() >> 7;
            if tile_count == 0 {
                out.fill(0);
                return;
            }
            let base = ((code as usize % tile_count) << 7) + (row << 3);
            let src = &gfx[base..base + 8];
            for (i, &b) in src.iter().enumerate() {
                out[i * 2] = b >> 4;
                out[i * 2 + 1] = b & 0x0F;
            }
        }
    }

    #[inline]
    fn prelineblend(&mut self) {
        let bank = (self.hw.vidregs[7] >> 24) as usize;
        let pixels = self.fb.as_chunks_mut::<4>().0;
        if bank > 0x1F {
            pixels.fill([0, 0, 0, 0xFF]);
            return;
        }
        let spr = &self.hw.spriteram;
        let base_word = (bank * 0x800) >> 2;
        for y in 0..self.screen_h {
            let off = ((base_word + y) * 4) & (SPRITE_RAM_SIZE - 4);
            let w = u32::from_be_bytes([spr[off], spr[off + 1], spr[off + 2], spr[off + 3]]);
            let col = [(w >> 24) as u8, (w >> 16) as u8, (w >> 8) as u8, 0xFF];
            let row = &mut pixels[y * SCREEN_W..(y + 1) * SCREEN_W];
            row.fill(col);
        }
    }

    #[inline]
    fn postlineblend(&mut self, req_pri: u8) {
        if (self.hw.vidregs[2] & 0x0F) as u8 != req_pri {
            return;
        }
        let bank = (self.hw.vidregs[7] >> 24) as usize;
        if bank > 0x1F {
            return;
        }
        let spr = &self.hw.spriteram;
        let base_word = (bank * 0x800 + 0x400) >> 2;
        let pixels = self.fb.as_chunks_mut::<4>().0;
        for y in 0..self.screen_h {
            let off = ((base_word + y) * 4) & (SPRITE_RAM_SIZE - 4);
            let color = u32::from_be_bytes([spr[off], spr[off + 1], spr[off + 2], spr[off + 3]]);
            let src = [(color >> 24) as u8, (color >> 16) as u8, (color >> 8) as u8, 0xFF];
            let row = &mut pixels[y * SCREEN_W..(y + 1) * SCREEN_W];
            if (color & 0x80) != 0 {
                row.fill(src);
            } else {
                let a = ((color & 0x7F) << 1) as u8;
                if a != 0 {
                    for dst in row.iter_mut() {
                        *dst = alpha_blend_rgba(*dst, src, a);
                    }
                }
            }
        }
    }

    fn draw_single_tilemap(&mut self, layer: usize, req_pri: u8) {
        let linebank = self.bg_type(layer) as usize;
        if linebank > 0x1F || self.hw.gfx_rom.is_empty() {
            return;
        }

        let height_mask = if self.bg_large(layer) { 511usize } else { 255usize };
        let depth_8bpp = self.bg_depth_8bpp(layer);
        let per_line = self.bg_line(layer);
        let fixed_regaddr = (0x3F0 / 4) + layer;
        let scroll_base = (linebank * 0x800) >> 2;
        let pzab_base = scroll_base + (0x400 >> 2);

        let mut row_pix = [0u8; 16];

        for scanline in 0..self.screen_h {
            let regaddr = (if per_line { scanline } else { fixed_regaddr }) & 0xFF;
            let pzab = self.spriteram_u32(pzab_base + regaddr);
            let pri = (pzab >> 24) as u8;
            if pri != req_pri {
                continue;
            }
            let tilebank = (pzab & 0xFF) as usize;
            if !(0x0A..=0x1F).contains(&tilebank) {
                continue;
            }

            let scroll = self.spriteram_u32(scroll_base + regaddr);
            let scrollx = (scroll & 0x01FF) as usize;
            let scrolly = ((scroll >> 16) & 0x01FF) as usize;
            let zoom = ((pzab >> 16) & 0xFF) as usize;
            let alphamap = (pzab & 0x8000) != 0;
            let alpha_raw = (pzab >> 8) & 0x3F;
            let alpha = if alphamap { 0 } else { pal6bit(0x3F - alpha_raw) };

            if !alphamap && alpha == 0 {
                continue;
            }

            let srcy = scanline.wrapping_sub(scrolly) & height_mask;
            let bank_idx = (tilebank + (srcy >> 8)) & 0x1F;
            let tmap_base = bank_idx << 9;
            let tile_row = (srcy & 0xFF) >> 4;
            let fine_y = srcy & 0x0F;
            let row_offset = scanline * SCREEN_W;

            if zoom == 0 {
                // Fast 1:1 horizontal tile-span path.
                let mut x = 0usize;
                while x < SCREEN_W {
                    let srcx = x.wrapping_sub(scrollx) & 0x1FF;
                    let tile_col = srcx >> 4;
                    let fine_x = srcx & 0x0F;
                    let span = (16 - fine_x).min(SCREEN_W - x);

                    let tile_word = self.spriteram_u32(tmap_base + (tile_row << 5) + tile_col);
                    let tileno = tile_word & 0x0007_FFFF;
                    let color_base = ((tile_word >> 24) as usize) << 4;
                    self.decode_tile_row(tileno, fine_y, depth_8bpp, &mut row_pix);

                    let pixels = self.fb.as_chunks_mut::<4>().0;
                    let dst_span = &mut pixels[row_offset + x..row_offset + x + span];
                    let pal = &self.hw.pal_rgba;

                    if alphamap {
                        for i in 0..span {
                            let pix = row_pix[fine_x + i];
                            if pix != 0 {
                                let a = self.alphatable[usize::from(pix)];
                                let col = pal[(color_base + usize::from(pix)) & 0xFFF];
                                if a == 0xFF {
                                    dst_span[i] = col;
                                } else if a > 0 {
                                    dst_span[i] = alpha_blend_rgba(dst_span[i], col, a);
                                }
                            }
                        }
                    } else if alpha == 0xFF {
                        for i in 0..span {
                            let pix = row_pix[fine_x + i];
                            if pix != 0 {
                                dst_span[i] = pal[(color_base + usize::from(pix)) & 0xFFF];
                            }
                        }
                    } else {
                        for i in 0..span {
                            let pix = row_pix[fine_x + i];
                            if pix != 0 {
                                let col = pal[(color_base + usize::from(pix)) & 0xFFF];
                                dst_span[i] = alpha_blend_rgba(dst_span[i], col, alpha);
                            }
                        }
                    }
                    x += span;
                }
            } else {
                // Zoomed line path with cached tile-row lookup.
                let xstep = usize::from(self.bg_zoom[zoom]);
                let mut xcnt = 0usize;
                let mut cached_col = usize::MAX;
                let mut color_base = 0usize;

                for x in 0..SCREEN_W {
                    let srcx = (xcnt >> 10).wrapping_sub(scrollx) & 0x1FF;
                    xcnt += xstep;
                    let tile_col = srcx >> 4;
                    if tile_col != cached_col {
                        cached_col = tile_col;
                        let tile_word = self.spriteram_u32(tmap_base + (tile_row << 5) + tile_col);
                        let tileno = tile_word & 0x0007_FFFF;
                        color_base = ((tile_word >> 24) as usize) << 4;
                        self.decode_tile_row(tileno, fine_y, depth_8bpp, &mut row_pix);
                    }
                    let pix = row_pix[srcx & 0x0F];
                    if pix != 0 {
                        let col = self.hw.pal_rgba[(color_base + usize::from(pix)) & 0xFFF];
                        let dst = &mut self.fb.as_chunks_mut::<4>().0[row_offset + x];
                        if alphamap {
                            let a = self.alphatable[usize::from(pix)];
                            if a == 0xFF {
                                *dst = col;
                            } else if a > 0 {
                                *dst = alpha_blend_rgba(*dst, col, a);
                            }
                        } else if alpha == 0xFF {
                            *dst = col;
                        } else {
                            *dst = alpha_blend_rgba(*dst, col, alpha);
                        }
                    }
                }
            }
        }
    }

    fn draw_sprites(&mut self, req_pri: u8) {
        if self.hw.gfx_rom.is_empty() {
            return;
        }
        let mut row_pix = [0u8; 16];

        for idx in 0..self.sprite_count {
            let spr = self.spritelist[idx];
            if self.sprite_pri(spr.bg_pri) != req_pri {
                continue;
            }
            let zoomy = i32::from(self.zoom_u16(spr.zoomy));
            let zoomx = i32::from(self.zoom_u16(spr.zoomx));
            if zoomx == 0 || zoomy == 0 {
                continue;
            }

            let alpha_reg = self.sprite_alpha_reg(spr.alpha);
            let alphamap = (alpha_reg & 0x80) != 0;
            let alpha_val =
                if alphamap { 0 } else { pal6bit(u32::from(0x3F - (alpha_reg & 0x3F))) };
            if !alphamap && alpha_val == 0 {
                continue;
            }

            let pal_base = usize::from(spr.colr) * 16;
            let z = idx as u16;
            let wide = i32::from(spr.wide);
            let high = i32::from(spr.high);

            if zoomx == 0x400 && zoomy == 0x400 {
                let total_w = wide * 16;
                let total_h = high * 16;
                if spr.xpos + total_w <= 0
                    || spr.xpos >= SCREEN_W as i32
                    || spr.ypos + total_h <= 0
                    || spr.ypos >= self.screen_h as i32
                {
                    continue;
                }

                let mut code_offset = 0u32;
                let y_iter: [i32; 3] = if spr.flpy { [high - 1, -1, -1] } else { [0, high, 1] };
                let x_iter: [i32; 3] = if spr.flpx { [wide - 1, -1, -1] } else { [0, wide, 1] };

                let mut ytile = y_iter[0];
                while ytile != y_iter[1] {
                    let mut xtile = x_iter[0];
                    while xtile != x_iter[1] {
                        let tile_code = spr.tnum.wrapping_add(code_offset);
                        code_offset += 1;

                        let sx0 = spr.xpos + xtile * 16;
                        let sy0 = spr.ypos + ytile * 16;
                        let sx = sx0.max(0);
                        let sy = sy0.max(0);
                        let ex = (sx0 + 16).min(SCREEN_W as i32);
                        let ey = (sy0 + 16).min(self.screen_h as i32);

                        if ex > sx && ey > sy {
                            for y in sy..ey {
                                let src_y = if spr.flpy {
                                    15 - (y - sy0) as usize
                                } else {
                                    (y - sy0) as usize
                                };
                                self.decode_tile_row(tile_code, src_y, spr.dpth_8bpp, &mut row_pix);

                                let row_off = (y as usize) * SCREEN_W;
                                let pixels = self.fb.as_chunks_mut::<4>().0;
                                let pal = &self.hw.pal_rgba;

                                for x in sx..ex {
                                    let src_x = if spr.flpx {
                                        15 - (x - sx0) as usize
                                    } else {
                                        (x - sx0) as usize
                                    };
                                    let pix = row_pix[src_x];
                                    if pix == 0 {
                                        continue;
                                    }
                                    let dst_idx = row_off + x as usize;
                                    if z > 0 && z < self.z_buf[dst_idx] {
                                        continue;
                                    }
                                    let col = pal[(pal_base + usize::from(pix)) % PALETTE_ENTRIES];
                                    if alphamap {
                                        let a = self.alphatable[usize::from(pix)];
                                        if a == 0xFF {
                                            pixels[dst_idx] = col;
                                        } else {
                                            pixels[dst_idx] =
                                                alpha_blend_rgba(pixels[dst_idx], col, a);
                                        }
                                    } else if alpha_val == 0xFF {
                                        pixels[dst_idx] = col;
                                    } else {
                                        pixels[dst_idx] =
                                            alpha_blend_rgba(pixels[dst_idx], col, alpha_val);
                                    }
                                    if z > 0 {
                                        self.z_buf[dst_idx] = z;
                                    }
                                }
                            }
                        }

                        xtile += x_iter[2];
                    }
                    ytile += y_iter[2];
                }
            } else {
                let spr_w_px = wide * 16;
                let spr_h_px = high * 16;
                let screen_h_spr = (((i64::from(spr_h_px) * (0x400 * 0x400)) / i64::from(zoomy)
                    + 0x200)
                    >> 10) as i32;
                let screen_w_spr = (((i64::from(spr_w_px) * (0x400 * 0x400)) / i64::from(zoomx)
                    + 0x200)
                    >> 10) as i32;
                if screen_w_spr <= 0 || screen_h_spr <= 0 {
                    continue;
                }

                let sx = spr.xpos.max(0);
                let sy = spr.ypos.max(0);
                let ex = (spr.xpos + screen_w_spr).min(SCREEN_W as i32);
                let ey = (spr.ypos + screen_h_spr).min(self.screen_h as i32);
                if ex <= sx || ey <= sy {
                    continue;
                }

                let mut code_offset = 0u32;
                for ytile in 0..high as usize {
                    for xtile in 0..wide as usize {
                        let tile_code = spr.tnum.wrapping_add(code_offset);
                        code_offset += 1;
                        for yp in 0..16usize {
                            self.decode_tile_row(tile_code, yp, spr.dpth_8bpp, &mut row_pix);
                            let dst_row = (ytile * 16 + yp) * 256 + xtile * 16;
                            self.zoom_buf[dst_row..dst_row + 16].copy_from_slice(&row_pix);
                        }
                    }
                }

                let (mut x_index_base, dx) =
                    if spr.flpx { ((screen_w_spr - 1) * zoomx, -zoomx) } else { (0, zoomx) };
                let (mut y_index, dy) =
                    if spr.flpy { ((screen_h_spr - 1) * zoomy, -zoomy) } else { (0, zoomy) };
                if sx > spr.xpos {
                    x_index_base += (sx - spr.xpos) * dx;
                }
                if sy > spr.ypos {
                    y_index += (sy - spr.ypos) * dy;
                }

                let max_sx = (spr_w_px - 1) as usize;
                let max_sy = (spr_h_px - 1) as usize;
                let pixels = self.fb.as_chunks_mut::<4>().0;
                let pal = &self.hw.pal_rgba;

                for y in sy..ey {
                    let src_y = ((y_index >> 10).max(0) as usize).min(max_sy);
                    let src_row = src_y * 256;
                    let dst_row = (y as usize) * SCREEN_W;
                    let mut x_index = x_index_base;

                    for x in sx..ex {
                        let src_x = ((x_index >> 10).max(0) as usize).min(max_sx);
                        x_index += dx;
                        let pix = self.zoom_buf[src_row + src_x];
                        if pix == 0 {
                            continue;
                        }
                        let dst_idx = dst_row + x as usize;
                        if z > 0 && z < self.z_buf[dst_idx] {
                            continue;
                        }
                        let col = pal[(pal_base + usize::from(pix)) % PALETTE_ENTRIES];
                        if alphamap {
                            let a = self.alphatable[usize::from(pix)];
                            if a == 0xFF {
                                pixels[dst_idx] = col;
                            } else {
                                pixels[dst_idx] = alpha_blend_rgba(pixels[dst_idx], col, a);
                            }
                        } else if alpha_val == 0xFF {
                            pixels[dst_idx] = col;
                        } else {
                            pixels[dst_idx] = alpha_blend_rgba(pixels[dst_idx], col, alpha_val);
                        }
                        if z > 0 {
                            self.z_buf[dst_idx] = z;
                        }
                    }
                    y_index += dy;
                }
            }
        }
    }

    fn render_frame(&mut self) {
        self.z_buf.fill(0);
        self.prelineblend();
        for req_pri in 0u8..=7 {
            self.draw_sprites(req_pri);
            for layer in 0..4 {
                if self.bg_layer_enable(layer) {
                    self.draw_single_tilemap(layer, req_pri);
                }
            }
            self.postlineblend(req_pri);
        }
    }
}

impl ArcadeDriver for PsikyoshDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let rev = match self.hw.meta.variant {
            PsikyoshVariant::Ps3V1 => "PS3v1",
            PsikyoshVariant::Ps5 => "PS5",
            PsikyoshVariant::Ps5_240 => "PS5v2 (240p)",
            PsikyoshVariant::Ps5Mahjong => "PS5v2 Mahjong",
            PsikyoshVariant::S1945iiiBl | PsikyoshVariant::S1945iiiBla => "PS5 Bootleg",
        };
        format!("SH7604 @ 28.64 MHz, YMF278B (OPL4), PS6406B ({rev}, {SCREEN_W}x{})", self.screen_h)
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.cpu.set_idle_skip(self.hw.config.cpu != CpuMode::Plain);
        self.hw.input = *input;
        let cpu_clock = self.effective_cpu_clock();
        let (fps_num, fps_den) = self.fps_rational();
        let (_frame_start, frame_end) =
            frame::bounds_rate(self.cpu.cycles(), cpu_clock, fps_num, fps_den);

        // Trigger VBLANK IRQ and latch sprites at frame boundary.
        self.latch_sprites();
        self.hw.vbl_irq_pending = true;

        let ymf_samples = frame_audio_samples(
            CPU_CLOCK_HZ,
            u64::from(YMF_CLOCKS_PER_SAMPLE),
            fps_num,
            fps_den,
            &mut self.ymf_frac,
        );
        self.ymf_buf.clear();
        if render_audio {
            self.ymf_buf.reserve(ymf_samples);
        }

        const SLICES: usize = 16;
        let start_cyc = self.cpu.cycles();
        let span_cyc = frame_end.saturating_sub(start_cyc);
        let mut produced = 0usize;

        for s in 1..=SLICES {
            let target_cyc = if s == SLICES {
                frame_end
            } else {
                start_cyc + (span_cyc * s as u64) / SLICES as u64
            };
            self.cpu.run(&mut self.hw, target_cyc);

            let target_samples = (ymf_samples * s) / SLICES;
            let count = target_samples.saturating_sub(produced);
            produced = target_samples;

            let mem = LinearYmfMem { rom: &self.hw.ymf_rom };
            for _ in 0..count {
                let (l, r) = self.hw.ymf.step_sample(&mem);
                if render_audio {
                    // PS3/PS5 boards sum all YMF278B outputs into a single HA13118 mono amp.
                    let mono = (i32::from(l) + i32::from(r))
                        .clamp(i32::from(i16::MIN), i32::from(i16::MAX))
                        as i16;
                    self.ymf_buf.push(mono);
                }
            }
        }

        let out_frames = frame_audio_samples(
            u64::from(DEFAULT_SAMPLE_RATE),
            1,
            fps_num,
            fps_den,
            &mut self.out_frac,
        );
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.ymf_buf, 256);
        }
        self.mixer.finish_frame(false);

        if render_video {
            self.render_frame();
        }
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.hw.reset_volatile();
        self.cpu = Sh2::new();
        self.cpu.reset(&mut self.hw);
        self.sprite_count = 0;
        self.mixer.reset();
        self.ymf_frac = 0;
        self.out_frac = 0;
        self.frame_count = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: self.screen_h as u32, rgba: &self.fb }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(STATE_TAG, STATE_VERSION, |io, _ver| {
            self.cpu.state(io);
            io.bytes(&mut self.hw.main_ram);
            io.bytes(&mut self.hw.spriteram);
            io.bytes(&mut self.hw.palram);
            io.bytes(&mut self.hw.zoomram);
            io.bytes(&mut self.hw.extra_ram);
            for r in &mut self.hw.vidregs {
                r.state(io);
            }
            self.hw.gfx_bank.state(io);
            self.hw.vbl_irq_pending.state(io);
            self.hw.eeprom.state(io);
            self.hw.ymf.state(io);
            self.ymf_frac.state(io);
            self.out_frac.state(io);
            self.frame_count.state(io);
            self.mixer.state(io);
            if io.loading() {
                self.hw.rebuild_palette_cache();
                self.latch_sprites();
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.hw.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.hw.eeprom.load(data);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.main_ram)
    }
}

/// Factory function registered in `sh2_arcade::drivers()`.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(PsikyoshDriver::new(rom_set, config)?))
}
