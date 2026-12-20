//! Konami `GX151` / `moo.cpp` arcade board driver:
//! *Wild West C.O.W.-Boys of Moo Mesa* (1992) and *Bucky O'Hare* (1992).
//!
//! Hardware summary (derived from audited MAME `mame0289` `src/mame/konami/moo.cpp`, `BSD-3-Clause`):
//! - Main CPU: Motorola 68000 @ 16 MHz (`32 MHz / 2`).
//! - Sound CPU: Zilog Z80 @ 8 MHz (`32 MHz / 4`, banked `0x8000..=0xBFFF`) on original PCBs;
//!   `moomesabl` bootleg replaces Z80 + YM2151 + K054539 with a banked OKI M6295 @ 1.056 MHz.
//! - Audio: Yamaha YM2151 @ 4 MHz + Konami K054539 @ 18.432 MHz (48 kHz native stereo,
//!   channels swapped L/R) + Konami K054321 sound communication and digital volume controller.
//! - Video: `384 x 224` @ 59.1858 Hz (`visarea 40..424, 16..240`), 24-bit xRGB888 palette
//!   (2048 entries on `moo`, 4096 entries on `bucky`), Konami K054156/K054157 (`K056832` 4bpp),
//!   K053246/K053247 256-sprite generator with VBlank object DMA, K053251 priority encoder,
//!   K054338 color/shadow/alpha combiner, and K053252 CCU.
//! - Protection / Support: K053990 word math DMA (`moo_prot_w`), K054000 AABB collision (`bucky`),
//!   ER5911 128-byte serial EEPROM (`0x80` bytes), and 4-player cabinet controls.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{K054539, MSM6295, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_konami_snd::K054539;
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    Er5911, draw_k056832_layer_alpha, interleave_64_word, konami_sortlayers3, konami16_player_byte,
};
use crate::konami::chips::k053246::K053247Sprite;
use crate::konami::chips::k056832::K056832Tile;
use crate::konami::chips::{
    GfxBank, K053247, K053251, K053252, K054000, K054321, K054338, K055673Layout, K056832,
    K056832Bpp, KonamiPalFormat, KonamiPalette, KonamiSurface, state_u16_slice,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Konami `moo.cpp` hardware.
pub const DRIVER_ID: &str = "konami_moo";

const SCREEN_W: u32 = 384;
const SCREEN_H: u32 = 224;
const ORIGIN_X: i32 = 40;
const ORIGIN_Y: i32 = 16;

const M68K_CLOCK_HZ: f64 = 16_000_000.0;
const Z80_CLOCK_HZ: f64 = 8_000_000.0;
const REFRESH_HZ: f64 = 59.1858;
const TOTAL_SCANLINES: i32 = 256;
const VBLANK_SCANLINE: i32 = 240;

const M68K_CYCLES_PER_FRAME: u64 = (M68K_CLOCK_HZ / REFRESH_HZ) as u64; // ~270_335
const Z80_CYCLES_PER_FRAME: u64 = (Z80_CLOCK_HZ / REFRESH_HZ) as u64; // ~135_167
const DMA_DELAY_M68K_CYCLES: u64 = 1_600; // 100 us at 16 MHz

const YM2151_CLOCK_HZ: f64 = 4_000_000.0;
const YM2151_RATE: f64 = YM2151_CLOCK_HZ / 64.0; // 62_500 Hz
const K054539_RATE: f64 = 48_000.0;
const OKI_RATE: f64 = 1_056_000.0 / 132.0; // 8_000 Hz
const OUT_SAMPLES_PER_FRAME: usize = ((DEFAULT_SAMPLE_RATE as f64) / REFRESH_HZ) as usize; // 745

/// Hardware variant within the `moo.cpp` family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MooVariant {
    /// Original *Wild West C.O.W.-Boys of Moo Mesa* PCB (`GX151`).
    Moo,
    /// Original *Bucky O'Hare* PCB (`GX173`, 4096 palette, K054000, 3 buttons/player).
    Bucky,
    /// *Moo Mesa* bootleg PCB (single M68000 + banked OKI M6295).
    MooBl,
}

impl MooVariant {
    fn from_shortname(name: &str) -> Self {
        if name == "moomesabl" {
            Self::MooBl
        } else if name.starts_with("bucky") {
            Self::Bucky
        } else {
            Self::Moo
        }
    }
}

/// Complete mutable board state shared with M68000 and Z80 bus wrappers.
struct MooBoard {
    variant: MooVariant,

    // ROMs (read-only after load, never serialized in savestates)
    main_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    tile_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    pcm_rom: Vec<u8>,
    oki_rom: Vec<u8>,
    tile_gfx: GfxBank,
    sprite_gfx: GfxBank,

    // RAMs
    work_ram: Vec<u8>,
    spriteram: Vec<u16>,
    extra_spr_ram: Vec<u8>,  // bucky 0x0A0000..=0x0AFFFF
    extra_tile_ram: Vec<u8>, // bucky 0x184000..=0x187FFF
    sound_ram: Vec<u8>,      // 8 KiB Z80 RAM (0xC000..=0xDFFF)
    protram: [u16; 16],

    // Konami ASICs
    k056832: K056832,
    k053247: K053247,
    k053251: K053251,
    k053252: K053252,
    k054338: K054338,
    k054000: K054000,
    k054321: K054321,
    palette: KonamiPalette,
    eeprom: Er5911,

    // Sound chips
    ym2151: Ym2151,
    k054539: K054539,
    oki: Oki6295,
    oki_bank: u8,
    sound_bank: u8,
    sound_irq_pending: bool,

    // Control / IRQ / video state
    cur_control2: u16,
    m68k_ipl_mask: u8, // bitmask of pending HOLD_LINE IPLs (bit 4 = IPL4, bit 5 = IPL5)
    dma_irq_due_at: u64,
    current_vpos: i32,
    layer_colorbase: [usize; 4],
    sprite_colorbase: usize,
    layerpri: [i32; 3],
    zmask: u16,

    // Cached frame input and DIP settings
    input: FrameInput,
    dip_in1_hi: u8,
}

impl MooBoard {
    fn read_m68k_u8(&mut self, addr: u32) -> u8 {
        let a = addr & 0x00FF_FFFF;
        match self.variant {
            MooVariant::Bucky => self.read_bucky_u8(a),
            MooVariant::Moo | MooVariant::MooBl => self.read_moo_u8(a),
        }
    }

    fn read_m68k_u16(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match self.variant {
            MooVariant::Bucky => self.read_bucky_u16(a),
            MooVariant::Moo | MooVariant::MooBl => self.read_moo_u16(a),
        }
    }

    fn write_m68k_u8(&mut self, addr: u32, val: u8) {
        let a = addr & 0x00FF_FFFF;
        match self.variant {
            MooVariant::Bucky => self.write_bucky_u8(a, val),
            MooVariant::Moo | MooVariant::MooBl => self.write_moo_u8(a, val),
        }
    }

    fn write_m68k_u16(&mut self, addr: u32, val: u16) {
        let a = addr & 0x00FF_FFFE;
        match self.variant {
            MooVariant::Bucky => self.write_bucky_u16(a, val),
            MooVariant::Moo | MooVariant::MooBl => self.write_moo_u16(a, val),
        }
    }

    fn read_rom_u8(&self, addr: u32) -> u8 {
        self.main_rom.get(addr as usize).copied().unwrap_or(0xFF)
    }

    fn read_rom_u16(&self, addr: u32) -> u16 {
        let idx = addr as usize;
        let hi = self.main_rom.get(idx).copied().unwrap_or(0xFF);
        let lo = self.main_rom.get(idx + 1).copied().unwrap_or(0xFF);
        u16::from_be_bytes([hi, lo])
    }

    fn p1_p3_word(&self) -> u16 {
        let btn3 = self.variant == MooVariant::Bucky;
        let lo = konami16_player_byte(self.input.pads[0], btn3, true);
        let hi = konami16_player_byte(self.input.pads[2], btn3, true);
        u16::from_be_bytes([hi, lo])
    }

    fn p2_p4_word(&self) -> u16 {
        let btn3 = self.variant == MooVariant::Bucky;
        let lo = konami16_player_byte(self.input.pads[1], btn3, true);
        let hi = konami16_player_byte(self.input.pads[3], btn3, true);
        u16::from_be_bytes([hi, lo])
    }

    fn in0_word(&self) -> u16 {
        let mut lo = 0xFFu8;
        if self.input.pads[0].has(ArcadePad::COIN) {
            lo &= !0x01;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            lo &= !0x02;
        }
        if self.input.pads[2].has(ArcadePad::COIN) {
            lo &= !0x04;
        }
        if self.input.pads[3].has(ArcadePad::COIN) {
            lo &= !0x08;
        }
        if self.input.pads[0].has(ArcadePad::SERVICE) {
            lo &= !0x10;
        }
        if self.input.pads[1].has(ArcadePad::SERVICE) {
            lo &= !0x20;
        }
        if self.input.pads[2].has(ArcadePad::SERVICE) {
            lo &= !0x40;
        }
        if self.input.pads[3].has(ArcadePad::SERVICE) {
            lo &= !0x80;
        }
        0xFF00 | u16::from(lo)
    }

    fn in1_word(&self) -> u16 {
        // bit 0: EEPROM DO, bit 1: EEPROM READY, bit 2: 0, bit 3: TEST (active low)
        // bits 4..7: DIP switches (default 0xA0 = Stereo, Common coin mech, 4 players)
        let mut lo = self.dip_in1_hi & 0xF0;
        if self.eeprom.do_read() {
            lo |= 0x01;
        }
        if self.eeprom.ready_read() {
            lo |= 0x02;
        }
        if !(self.input.service_active || self.input.pads[0].has(ArcadePad::TEST)) {
            lo |= 0x08;
        }
        0xFF00 | u16::from(lo)
    }

    fn write_control2(&mut self, data: u16, mask: u16) {
        self.cur_control2 = (self.cur_control2 & !mask) | (data & mask);
        let di = (self.cur_control2 & 0x01) != 0;
        let cs = (self.cur_control2 & 0x02) != 0;
        let clk = (self.cur_control2 & 0x04) != 0;
        self.eeprom.write_lines(cs, clk, di);
        self.k053247.set_objcha((self.cur_control2 & 0x0100) != 0);
    }

    fn write_prot(&mut self, word_off: usize, data: u16, mask: u16) {
        let idx = word_off & 0x0F;
        self.protram[idx] = (self.protram[idx] & !mask) | (data & mask);
        if idx == 0x0C {
            let mut src1 = (u32::from(self.protram[1] & 0xFF) << 16) | u32::from(self.protram[0]);
            let mut src2 = (u32::from(self.protram[3] & 0xFF) << 16) | u32::from(self.protram[2]);
            let mut dst = (u32::from(self.protram[5] & 0xFF) << 16) | u32::from(self.protram[4]);
            let mut length = u32::from(self.protram[0x0F]);
            while length > 0 {
                let a = u32::from(self.read_m68k_u16(src1));
                let b = u32::from(self.read_m68k_u16(src2));
                let res = a.wrapping_add(b.wrapping_mul(2)) as u16;
                self.write_m68k_u16(dst, res);
                src1 = src1.wrapping_add(2);
                src2 = src2.wrapping_add(2);
                dst = dst.wrapping_add(2);
                length -= 1;
            }
        }
    }

    fn object_dma(&mut self) {
        let mut dst = 0usize;
        let mut src = 0usize;
        let mut num_inactive = 256usize;
        for _ in 0..256 {
            let w0 = self.spriteram[src];
            if (w0 & 0x8000) != 0 && (w0 & self.zmask) != 0 {
                self.k053247.ram[dst..dst + 8].copy_from_slice(&self.spriteram[src..src + 8]);
                dst += 8;
                num_inactive -= 1;
            }
            src += 0x80;
        }
        for _ in 0..num_inactive {
            self.k053247.ram[dst] = 0;
            dst += 8;
        }
    }

    fn read_common_io_u16(&mut self, a: u32) -> Option<u16> {
        match a {
            0x0C_2F00 if self.variant == MooVariant::MooBl => Some(0),
            0x0C_4000 => {
                let hi = self.k053247.k053246_r(0, &self.sprite_rom);
                let lo = self.k053247.k053246_r(1, &self.sprite_rom);
                Some(u16::from_be_bytes([hi, lo]))
            }
            0x0D_0000..=0x0D_001E => {
                if self.variant == MooVariant::MooBl {
                    Some(0xFF00)
                } else {
                    let reg = ((a - 0x0D_0000) >> 1) as usize;
                    Some(0xFF00 | u16::from(self.k053252.read(reg, self.current_vpos)))
                }
            }
            0x0D_2000..=0x0D_203E if self.variant == MooVariant::Bucky => {
                let reg = ((a - 0x0D_2000) >> 1) as usize;
                Some(0xFF00 | u16::from(self.k054000.read(reg)))
            }
            0x0D_6000..=0x0D_601E if self.variant != MooVariant::MooBl => {
                let reg = ((a - 0x0D_6000) >> 1) as usize;
                Some(0xFF00 | u16::from(self.k054321.main_read(reg)))
            }
            0x0D_6FFE if self.variant == MooVariant::MooBl => {
                Some(0xFF00 | u16::from(self.oki.read_status()))
            }
            0x0D_A000 => Some(self.p1_p3_word()),
            0x0D_A002 => Some(self.p2_p4_word()),
            0x0D_C000 => Some(self.in0_word()),
            0x0D_C002 => Some(self.in1_word()),
            0x0D_E000 => Some(self.cur_control2),
            _ => None,
        }
    }

    fn write_common_io_u16(&mut self, a: u32, val: u16, mask: u16) -> bool {
        match a {
            0x0C_0000..=0x0C_003E => {
                self.k056832.word_w(((a - 0x0C_0000) >> 1) as usize, val, mask);
                true
            }
            0x0C_2000..=0x0C_2006 => {
                let off = (a - 0x0C_2000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.k053247.k053246_w(off, (val >> 8) as u8);
                }
                if (mask & 0x00FF) != 0 {
                    self.k053247.k053246_w(off + 1, val as u8);
                }
                true
            }
            0x0C_A000..=0x0C_A01E => {
                self.k054338.write_word(((a - 0x0C_A000) >> 1) as usize, val, mask);
                true
            }
            0x0C_C000..=0x0C_C01E => {
                if (mask & 0x00FF) != 0 {
                    self.k053251.write(((a - 0x0C_C000) >> 1) as usize, val as u8);
                }
                true
            }
            0x0C_E000..=0x0C_E01E if self.variant != MooVariant::MooBl => {
                self.write_prot(((a - 0x0C_E000) >> 1) as usize, val, mask);
                true
            }
            0x0D_0000..=0x0D_001E => {
                if self.variant != MooVariant::MooBl && (mask & 0x00FF) != 0 {
                    self.k053252.write(((a - 0x0D_0000) >> 1) as usize, val as u8);
                }
                true
            }
            0x0D_2000..=0x0D_203E if self.variant == MooVariant::Bucky => {
                if (mask & 0x00FF) != 0 {
                    self.k054000.write(((a - 0x0D_2000) >> 1) as usize, val as u8);
                }
                true
            }
            0x0D_4000 if self.variant != MooVariant::MooBl => {
                self.sound_irq_pending = true;
                true
            }
            0x0D_6000..=0x0D_601E if self.variant != MooVariant::MooBl => {
                if (mask & 0x00FF) != 0 {
                    self.k054321.main_write(((a - 0x0D_6000) >> 1) as usize, val as u8);
                }
                true
            }
            0x0D_6FFC if self.variant == MooVariant::MooBl => {
                self.oki_bank = (val & 0x0F) as u8;
                true
            }
            0x0D_6FFE if self.variant == MooVariant::MooBl => {
                if (mask & 0x00FF) != 0 {
                    let bank_off = (usize::from(self.oki_bank) * 0x40000)
                        .min(self.oki_rom.len().saturating_sub(0x40000));
                    let slice =
                        &self.oki_rom[bank_off..(bank_off + 0x40000).min(self.oki_rom.len())];
                    self.oki.write(val as u8, slice);
                }
                true
            }
            0x0D_8000..=0x0D_8006 => {
                self.k056832.b_word_w(((a - 0x0D_8000) >> 1) as usize, val, mask);
                true
            }
            0x0D_E000 => {
                self.write_control2(val, mask);
                true
            }
            _ => false,
        }
    }

    // ---- Moo / MooBl memory map ----

    fn read_moo_u16(&mut self, a: u32) -> u16 {
        if let Some(v) = self.read_common_io_u16(a) {
            return v;
        }
        match a {
            0x00_0000..=0x07_FFFE | 0x10_0000..=0x17_FFFE => self.read_rom_u16(a),
            0x18_0000..=0x18_FFFE => {
                let idx = (a - 0x18_0000) as usize;
                u16::from_be_bytes([self.work_ram[idx], self.work_ram[idx + 1]])
            }
            0x19_0000..=0x19_FFFE => self.spriteram[((a - 0x19_0000) >> 1) as usize],
            0x1A_0000..=0x1A_3FFE => self.k056832.ram_word_r(((a - 0x1A_0000) >> 1) as usize),
            0x1B_0000..=0x1B_1FFE => {
                self.k056832.rom_word_r(((a - 0x1B_0000) >> 1) as usize, &self.tile_rom)
            }
            0x1C_0000..=0x1C_1FFE => self.palette.read_u16(((a - 0x1C_0000) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn read_moo_u8(&mut self, a: u32) -> u8 {
        match a {
            0x00_0000..=0x07_FFFF | 0x10_0000..=0x17_FFFF => self.read_rom_u8(a),
            0x18_0000..=0x18_FFFF => self.work_ram[(a - 0x18_0000) as usize],
            0x0C_4000..=0x0C_4001 => {
                self.k053247.k053246_r((a - 0x0C_4000) as usize, &self.sprite_rom)
            }
            _ => {
                let w = self.read_moo_u16(a & !1);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
        }
    }

    fn write_moo_u16(&mut self, a: u32, val: u16) {
        if self.write_common_io_u16(a, val, 0xFFFF) {
            return;
        }
        match a {
            0x18_0000..=0x18_FFFE => {
                let idx = (a - 0x18_0000) as usize;
                let [hi, lo] = val.to_be_bytes();
                self.work_ram[idx] = hi;
                self.work_ram[idx + 1] = lo;
            }
            0x19_0000..=0x19_FFFE => {
                self.spriteram[((a - 0x19_0000) >> 1) as usize] = val;
            }
            0x1A_0000..=0x1A_3FFE => {
                self.k056832.ram_word_w(((a - 0x1A_0000) >> 1) as usize, val, 0xFFFF);
            }
            0x1C_0000..=0x1C_1FFE => {
                self.palette.write_u16(((a - 0x1C_0000) >> 1) as usize, val, 0xFFFF);
            }
            _ => {}
        }
    }

    fn write_moo_u8(&mut self, a: u32, val: u8) {
        let even = a & !1;
        let (word, mask) =
            if (a & 1) == 0 { (u16::from(val) << 8, 0xFF00) } else { (u16::from(val), 0x00FF) };
        if self.write_common_io_u16(even, word, mask) {
            return;
        }
        match a {
            0x18_0000..=0x18_FFFF => self.work_ram[(a - 0x18_0000) as usize] = val,
            0x19_0000..=0x19_FFFF => {
                let slot = &mut self.spriteram[((a - 0x19_0000) >> 1) as usize];
                *slot = (*slot & !mask) | (word & mask);
            }
            0x1A_0000..=0x1A_3FFF => {
                self.k056832.ram_word_w(((a - 0x1A_0000) >> 1) as usize, word, mask);
            }
            0x1C_0000..=0x1C_1FFF => {
                self.palette.write_u8((a - 0x1C_0000) as usize, val);
            }
            _ => {}
        }
    }

    // ---- Bucky O'Hare memory map ----

    fn read_bucky_u16(&mut self, a: u32) -> u16 {
        if let Some(v) = self.read_common_io_u16(a) {
            return v;
        }
        match a {
            0x00_0000..=0x07_FFFE | 0x20_0000..=0x23_FFFE => self.read_rom_u16(a),
            0x08_0000..=0x08_FFFE => {
                let idx = (a - 0x08_0000) as usize;
                u16::from_be_bytes([self.work_ram[idx], self.work_ram[idx + 1]])
            }
            0x09_0000..=0x09_FFFE => self.spriteram[((a - 0x09_0000) >> 1) as usize],
            0x0A_0000..=0x0A_FFFE => {
                let idx = (a - 0x0A_0000) as usize;
                u16::from_be_bytes([self.extra_spr_ram[idx], self.extra_spr_ram[idx + 1]])
            }
            0x18_0000..=0x18_3FFE => self.k056832.ram_word_r(((a - 0x18_0000) >> 1) as usize),
            0x18_4000..=0x18_7FFE => {
                let idx = (a - 0x18_4000) as usize;
                u16::from_be_bytes([self.extra_tile_ram[idx], self.extra_tile_ram[idx + 1]])
            }
            0x19_0000..=0x19_1FFE => {
                self.k056832.rom_word_r(((a - 0x19_0000) >> 1) as usize, &self.tile_rom)
            }
            0x1B_0000..=0x1B_3FFE => self.palette.read_u16(((a - 0x1B_0000) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn read_bucky_u8(&mut self, a: u32) -> u8 {
        match a {
            0x00_0000..=0x07_FFFF | 0x20_0000..=0x23_FFFF => self.read_rom_u8(a),
            0x08_0000..=0x08_FFFF => self.work_ram[(a - 0x08_0000) as usize],
            0x0A_0000..=0x0A_FFFF => self.extra_spr_ram[(a - 0x0A_0000) as usize],
            0x18_4000..=0x18_7FFF => self.extra_tile_ram[(a - 0x18_4000) as usize],
            0x0C_4000..=0x0C_4001 => {
                self.k053247.k053246_r((a - 0x0C_4000) as usize, &self.sprite_rom)
            }
            _ => {
                let w = self.read_bucky_u16(a & !1);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
        }
    }

    fn write_bucky_u16(&mut self, a: u32, val: u16) {
        if self.write_common_io_u16(a, val, 0xFFFF) {
            return;
        }
        match a {
            0x08_0000..=0x08_FFFE => {
                let idx = (a - 0x08_0000) as usize;
                let [hi, lo] = val.to_be_bytes();
                self.work_ram[idx] = hi;
                self.work_ram[idx + 1] = lo;
            }
            0x09_0000..=0x09_FFFE => {
                self.spriteram[((a - 0x09_0000) >> 1) as usize] = val;
            }
            0x0A_0000..=0x0A_FFFE => {
                let idx = (a - 0x0A_0000) as usize;
                let [hi, lo] = val.to_be_bytes();
                self.extra_spr_ram[idx] = hi;
                self.extra_spr_ram[idx + 1] = lo;
            }
            0x18_0000..=0x18_3FFE => {
                self.k056832.ram_word_w(((a - 0x18_0000) >> 1) as usize, val, 0xFFFF);
            }
            0x18_4000..=0x18_7FFE => {
                let idx = (a - 0x18_4000) as usize;
                let [hi, lo] = val.to_be_bytes();
                self.extra_tile_ram[idx] = hi;
                self.extra_tile_ram[idx + 1] = lo;
            }
            0x1B_0000..=0x1B_3FFE => {
                self.palette.write_u16(((a - 0x1B_0000) >> 1) as usize, val, 0xFFFF);
            }
            _ => {}
        }
    }

    fn write_bucky_u8(&mut self, a: u32, val: u8) {
        let even = a & !1;
        let (word, mask) =
            if (a & 1) == 0 { (u16::from(val) << 8, 0xFF00) } else { (u16::from(val), 0x00FF) };
        if self.write_common_io_u16(even, word, mask) {
            return;
        }
        match a {
            0x08_0000..=0x08_FFFF => self.work_ram[(a - 0x08_0000) as usize] = val,
            0x09_0000..=0x09_FFFF => {
                let slot = &mut self.spriteram[((a - 0x09_0000) >> 1) as usize];
                *slot = (*slot & !mask) | (word & mask);
            }
            0x0A_0000..=0x0A_FFFF => self.extra_spr_ram[(a - 0x0A_0000) as usize] = val,
            0x18_0000..=0x18_3FFF => {
                self.k056832.ram_word_w(((a - 0x18_0000) >> 1) as usize, word, mask);
            }
            0x18_4000..=0x18_7FFF => self.extra_tile_ram[(a - 0x18_4000) as usize] = val,
            0x1B_0000..=0x1B_3FFF => self.palette.write_u8((a - 0x1B_0000) as usize, val),
            _ => {}
        }
    }

    fn render_frame(&mut self, surface: &mut KonamiSurface) {
        const K053251_CI: [usize; 4] = [K053251::CI1, K053251::CI2, K053251::CI3, K053251::CI4];
        self.sprite_colorbase = self.k053251.get_palette_index(K053251::CI0);
        self.layer_colorbase[0] = 0x70;
        for plane in 1..4 {
            self.layer_colorbase[plane] = self.k053251.get_palette_index(K053251_CI[plane]);
        }

        let mut layer = [1i32, 2, 3];
        for i in 0..3 {
            self.layerpri[i] = i32::from(self.k053251.get_priority(K053251_CI[i + 1]));
        }
        konami_sortlayers3(&mut layer, &mut self.layerpri);

        self.k054338.update_shadows(&mut self.palette);
        surface.clear(self.k054338.solid_bg_rgba());

        let layer_cb = self.layer_colorbase;
        let tile_cb =
            |pl: usize, code: usize, color: usize, fx: bool, fy: bool, _attr: u16| K056832Tile {
                code,
                color: layer_cb[pl] | ((color >> 2) & 0x0F),
                flip_x: fx,
                flip_y: fy,
                category: 0,
            };

        // Bucky hides back layer behind background when layerpri[0] >= CI1 priority
        if self.layerpri[0] < i32::from(self.k053251.get_priority(K053251::CI1)) {
            self.k056832.draw_layer(
                surface,
                layer[0] as usize,
                &self.tile_gfx,
                &self.palette,
                false,
                None,
                1,
                0xFF,
                tile_cb,
            );
        }

        self.k056832.draw_layer(
            surface,
            layer[1] as usize,
            &self.tile_gfx,
            &self.palette,
            false,
            None,
            2,
            0xFF,
            tile_cb,
        );

        let alpha_enabled = (self.k054338.read_word(15) & 0x02) != 0;
        let (alpha, additive) =
            if alpha_enabled { self.k054338.alpha_params(1) } else { (255, false) };
        if alpha > 0 {
            draw_k056832_layer_alpha(
                &self.k056832,
                surface,
                layer[2] as usize,
                &self.tile_gfx,
                &self.palette,
                alpha,
                additive,
                None,
                4,
                0xFF,
                tile_cb,
            );
        }

        let sprite_cb_base = self.sprite_colorbase;
        let lpri = self.layerpri;
        self.k053247.draw_sprites(surface, &self.sprite_gfx, &self.palette, |code, w6, _w7| {
            let pri = i32::from((w6 & 0x03E0) >> 4);
            let prio_mask = if pri <= lpri[2] {
                0
            } else if pri <= lpri[1] {
                0xF0
            } else if pri <= lpri[0] {
                0xF0 | 0xCC
            } else {
                0xF0 | 0xCC | 0xAA
            };
            let shadow_preset = ((w6 >> 10) & 3) as u8;
            K053247Sprite::normal(
                code,
                sprite_cb_base | usize::from(w6 & 0x001F),
                prio_mask,
                shadow_preset,
            )
        });

        self.k056832.draw_layer(
            surface,
            0,
            &self.tile_gfx,
            &self.palette,
            false,
            None,
            0,
            0xFF,
            tile_cb,
        );
    }
}

struct MooM68kBus<'a>(&'a mut MooBoard);

impl M68kBus for MooM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        self.0.read_m68k_u8(addr)
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_m68k_u16(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        self.0.write_m68k_u8(addr, val);
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_m68k_u16(addr, val);
    }

    fn ipl(&mut self, at: u64) -> u8 {
        if at >= self.0.dma_irq_due_at {
            self.0.dma_irq_due_at = u64::MAX;
            if self.0.variant == MooVariant::MooBl || (self.0.cur_control2 & 0x0800) != 0 {
                self.0.m68k_ipl_mask |= 1 << 4;
            }
        }
        if (self.0.m68k_ipl_mask & (1 << 5)) != 0 {
            5
        } else if (self.0.m68k_ipl_mask & (1 << 4)) != 0 {
            4
        } else {
            0
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.m68k_ipl_mask != 0 { at } else { self.0.dma_irq_due_at }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level < 8 {
            self.0.m68k_ipl_mask &= !(1 << level);
        }
        None
    }
}

struct MooZ80Bus<'a>(&'a mut MooBoard);

impl Z80Bus for MooZ80Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.0.sound_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                if self.0.sound_rom.is_empty() {
                    return 0xFF;
                }
                let bank_off = usize::from(self.0.sound_bank & 0x0F) * 0x4000;
                let idx = (bank_off + usize::from(addr - 0x8000)) % self.0.sound_rom.len();
                self.0.sound_rom[idx]
            }
            0xC000..=0xDFFF => self.0.sound_ram[usize::from(addr - 0xC000)],
            0xE000..=0xE22F => self.0.k054539.read(addr - 0xE000),
            0xEC00..=0xEC01 => self.0.ym2151.read_port((addr & 1) as u8),
            0xF000..=0xF003 => self.0.k054321.sound_read(usize::from(addr - 0xF000)),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC000..=0xDFFF => self.0.sound_ram[usize::from(addr - 0xC000)] = val,
            0xE000..=0xE22F => {
                self.0.k054539.write(addr - 0xE000, val, Some(&self.0.pcm_rom));
            }
            0xEC00..=0xEC01 => self.0.ym2151.write_port((addr & 1) as u8, val),
            0xF000..=0xF003 => self.0.k054321.sound_write(usize::from(addr - 0xF000), val),
            0xF800 => self.0.sound_bank = val & 0x0F,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _val: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.sound_irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.sound_irq_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.sound_irq_pending = false;
        0xFF
    }
}

/// Konami `moo.cpp` arcade board driver (`moomesa`, `bucky`, `moomesabl`).
pub struct MooDriver {
    desc: &'static RomSetDesc,
    m68k: M68kCpu,
    z80: Z80Cpu,
    board: MooBoard,
    surface: KonamiSurface,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    k539_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    ym_frac: f64,
    k539_frac: f64,
    oki_frac: f64,
    m68k_cycle: u64,
    z80_cycle: u64,
    cpu_speed_percent: u32,
}

fn assemble_moomesabl_oki(oki0: &[u8], oki1: &[u8]) -> Vec<u8> {
    // 0x340000 bytes (13 banks x 0x40000): bank 0..12 lo (0x00000..0x30000) = oki0[0..0x30000],
    // bank 0..4 hi (0x30000..0x40000) = oki0[0x30000..0x80000],
    // bank 5..12 hi (0x30000..0x40000) = oki1[0x00000..0x80000].
    let mut out = vec![0u8; 0x34_0000];
    let lo_len = 0x30000.min(oki0.len());
    for bank in 0..13usize {
        let base = bank * 0x40000;
        out[base..base + lo_len].copy_from_slice(&oki0[..lo_len]);
        if bank < 5 {
            let src = 0x30000 + bank * 0x10000;
            if src + 0x10000 <= oki0.len() {
                out[base + 0x30000..base + 0x40000].copy_from_slice(&oki0[src..src + 0x10000]);
            }
        } else {
            let src = (bank - 5) * 0x10000;
            if src + 0x10000 <= oki1.len() {
                out[base + 0x30000..base + 0x40000].copy_from_slice(&oki1[src..src + 0x10000]);
            }
        }
    }
    out
}

/// Constructs a Konami `moo.cpp` driver (`moomesa`, `bucky`, `moomesabl`).
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let desc = rom_set.desc;
    let variant = MooVariant::from_shortname(desc.shortname);

    let main_rom = rom_set.require_region("maincpu")?.to_vec();
    let sound_rom = if variant == MooVariant::MooBl {
        Vec::new()
    } else {
        rom_set.require_region("soundcpu")?.to_vec()
    };
    let tile_rom = rom_set.require_region("k056832")?.to_vec();
    let spr0 = rom_set.require_region("k053246_0")?;
    let spr1 = rom_set.require_region("k053246_1")?;
    let spr2 = rom_set.require_region("k053246_2")?;
    let spr3 = rom_set.require_region("k053246_3")?;
    let sprite_rom = interleave_64_word(spr0, spr1, spr2, spr3);

    let (pcm_rom, oki_rom) = if variant == MooVariant::MooBl {
        let o0 = rom_set.require_region("oki0")?;
        let o1 = rom_set.require_region("oki1")?;
        (Vec::new(), assemble_moomesabl_oki(o0, o1))
    } else {
        (rom_set.require_region("k054539")?.to_vec(), Vec::new())
    };

    let tile_gfx = GfxBank::decode_k056832(&tile_rom, K056832Bpp::Bpp4);
    let sprite_gfx = GfxBank::decode_k055673(&sprite_rom, K055673Layout::Normal4Bpp);

    let mut k056832 = K056832::new(tile_rom.len());
    let (spr_dx, zmask, pal_entries) = match variant {
        MooVariant::Bucky => {
            k056832.default_layer_assoc = false;
            k056832.layer_assoc = false;
            k056832.set_layer_offs(0, -2, 0);
            k056832.set_layer_offs(1, 2, 0);
            k056832.set_layer_offs(2, 4, 0);
            k056832.set_layer_offs(3, 6, 0);
            (-48, 0x00FFu16, 4096usize)
        }
        MooVariant::Moo | MooVariant::MooBl => {
            k056832.set_layer_offs(0, -1, 0);
            k056832.set_layer_offs(1, 3, 0);
            k056832.set_layer_offs(2, 5, 0);
            k056832.set_layer_offs(3, 7, 0);
            (-47, 0xFFFFu16, 2048usize)
        }
    };

    let mut eeprom = Er5911::new();
    if let Some(nv) = rom_set.region("eeprom")
        && nv.iter().any(|&b| b != 0 && b != 0xFF)
    {
        eeprom.load(nv);
    }

    let oki = Oki6295::new(true);

    let board = MooBoard {
        variant,
        main_rom,
        sound_rom,
        tile_rom,
        sprite_rom,
        pcm_rom,
        oki_rom,
        tile_gfx,
        sprite_gfx,
        work_ram: vec![0; 0x10000],
        spriteram: vec![0; 0x8000],
        extra_spr_ram: vec![0; if variant == MooVariant::Bucky { 0x10000 } else { 0 }],
        extra_tile_ram: vec![0; if variant == MooVariant::Bucky { 0x4000 } else { 0 }],
        sound_ram: vec![0; 0x2000],
        protram: [0; 16],
        k056832,
        k053247: K053247::new(4, spr_dx, 23),
        k053251: K053251::new(),
        k053252: K053252::new(),
        k054338: K054338::new(),
        k054000: K054000::new(),
        k054321: K054321::new(),
        palette: KonamiPalette::new(pal_entries, KonamiPalFormat::Rgb888WordPair),
        eeprom,
        ym2151: Ym2151::new(),
        k054539: K054539::new(),
        oki,
        oki_bank: 0,
        sound_bank: 0,
        sound_irq_pending: false,
        cur_control2: 0,
        m68k_ipl_mask: 0,
        dma_irq_due_at: u64::MAX,
        current_vpos: 0,
        layer_colorbase: [0; 4],
        sprite_colorbase: 0,
        layerpri: [0; 3],
        zmask,
        input: FrameInput::default(),
        dip_in1_hi: 0xA0, // Stereo, Common coin mech, 4 players
    };

    let mut drv = MooDriver {
        desc,
        m68k: M68kCpu::new(),
        z80: crate::z80::power_on(),
        board,
        surface: KonamiSurface::new(SCREEN_W, SCREEN_H, ORIGIN_X, ORIGIN_Y),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        ym_buf: Vec::with_capacity(2200),
        k539_buf: Vec::with_capacity(1800),
        oki_buf: Vec::with_capacity(200),
        ym_frac: 0.0,
        k539_frac: 0.0,
        oki_frac: 0.0,
        m68k_cycle: 0,
        z80_cycle: 0,
        cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
    };
    drv.apply_config(config);
    drv.reset();
    Ok(Box::new(drv))
}

impl ArcadeDriver for MooDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.board.variant {
            MooVariant::Moo => {
                "M68000 @ 16 MHz + Z80 @ 8 MHz, K056832 + K053246/47 + K053251 + K054338, YM2151 + K054539".to_string()
            }
            MooVariant::Bucky => {
                "M68000 @ 16 MHz + Z80 @ 8 MHz, K056832 + K053246/47 + K053251 + K054338 + K054000, YM2151 + K054539".to_string()
            }
            MooVariant::MooBl => {
                "M68000 @ 16 MHz, K056832 + K053246/47 + K053251 + K054338, OKI M6295 (bootleg)".to_string()
            }
        }
    }

    fn reset(&mut self) {
        self.board.work_ram.fill(0);
        self.board.spriteram.fill(0);
        self.board.extra_spr_ram.fill(0);
        self.board.extra_tile_ram.fill(0);
        self.board.sound_ram.fill(0);
        self.board.protram = [0; 16];
        self.board.k056832.reset();
        self.board.k053247.reset();
        self.board.k053251.reset();
        self.board.k053252.reset();
        self.board.k054338.reset();
        self.board.k054000.reset();
        self.board.k054321.reset();
        self.board.palette.reset();
        self.board.eeprom.reset_bus();
        self.board.ym2151.reset();
        self.board.k054539.reset();
        self.board.oki.reset();
        self.board.oki.set_pin7(true);
        self.board.oki_bank = 0;
        self.board.sound_bank = 0;
        self.board.sound_irq_pending = false;
        self.board.cur_control2 = 0;
        self.board.m68k_ipl_mask = 0;
        self.board.dma_irq_due_at = u64::MAX;
        self.board.current_vpos = 0;
        self.mixer.reset();
        self.ym_frac = 0.0;
        self.k539_frac = 0.0;
        self.oki_frac = 0.0;
        self.m68k_cycle = 0;
        self.z80_cycle = 0;

        self.m68k.set_cycles(0);
        {
            let mut bus = MooM68kBus(&mut self.board);
            self.m68k.reset(&mut bus);
        }
        self.z80.reset();
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
        if config.dip_a != 0 {
            self.board.dip_in1_hi = config.dip_a & 0xF0;
        }
    }

    fn fast_boot_frames(&self) -> usize {
        360
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.input = *input;

        let total_m68k = (M68K_CYCLES_PER_FRAME * u64::from(self.cpu_speed_percent)) / 100;
        let slices: u64 = 32;
        let m68k_start = self.m68k_cycle;
        let z80_start = self.z80_cycle;

        self.ym_buf.clear();
        self.k539_buf.clear();
        self.oki_buf.clear();

        let ym_per_slice = (YM2151_RATE / REFRESH_HZ) / (slices as f64);
        let k539_per_slice = (K054539_RATE / REFRESH_HZ) / (slices as f64);
        let oki_per_slice = (OKI_RATE / REFRESH_HZ) / (slices as f64);
        let vblank_slice = ((VBLANK_SCANLINE as u64) * slices) / (TOTAL_SCANLINES as u64);

        for s in 0..slices {
            self.board.current_vpos = ((s * (TOTAL_SCANLINES as u64)) / slices) as i32;

            if s == vblank_slice {
                let now = self.m68k_cycle;
                if self.board.variant == MooVariant::MooBl {
                    self.board.object_dma();
                    self.board.dma_irq_due_at = now.saturating_add(DMA_DELAY_M68K_CYCLES);
                    self.board.m68k_ipl_mask |= 1 << 5;
                } else {
                    if self.board.k053247.is_irq_enabled() {
                        self.board.object_dma();
                        self.board.dma_irq_due_at = now.saturating_add(DMA_DELAY_M68K_CYCLES);
                    }
                    if (self.board.cur_control2 & 0x0020) != 0 {
                        self.board.m68k_ipl_mask |= 1 << 5;
                    }
                }
                self.m68k.invalidate_irq_cache();
            }

            let m68k_target = m68k_start + (total_m68k * (s + 1)) / slices;
            {
                let mut bus = MooM68kBus(&mut self.board);
                self.m68k.run(&mut bus, m68k_target);
            }
            self.m68k_cycle = m68k_target;

            if self.board.variant != MooVariant::MooBl {
                let z80_target = z80_start + (Z80_CYCLES_PER_FRAME * (s + 1)) / slices;
                {
                    let mut bus = MooZ80Bus(&mut self.board);
                    self.z80.run(&mut bus, z80_target);
                }
                self.z80_cycle = z80_target;

                self.ym_frac += ym_per_slice;
                let ym_n = self.ym_frac as usize;
                self.ym_frac -= ym_n as f64;
                if render_audio {
                    for _ in 0..ym_n {
                        let (l, r) = self.board.ym2151.step_sample();
                        self.ym_buf.push(l);
                        self.ym_buf.push(r);
                    }
                } else if ym_n > 0 {
                    self.board.ym2151.step_timers_only(ym_n as u32);
                }

                self.k539_frac += k539_per_slice;
                let k_n = self.k539_frac as usize;
                self.k539_frac -= k_n as f64;
                let (gl, gr) = self.board.k054321.stereo_gains_q8();
                for _ in 0..k_n {
                    // K054539 stereo channels are swapped (0 -> right, 1 -> left)
                    let (ch0, ch1) = self.board.k054539.step_sample_stereo(&self.board.pcm_rom);
                    if render_audio {
                        let l = ((i32::from(ch1) * gl) >> 8)
                            .clamp(i32::from(i16::MIN), i32::from(i16::MAX))
                            as i16;
                        let r = ((i32::from(ch0) * gr) >> 8)
                            .clamp(i32::from(i16::MIN), i32::from(i16::MAX))
                            as i16;
                        self.k539_buf.push(l);
                        self.k539_buf.push(r);
                    }
                }
            } else {
                self.oki_frac += oki_per_slice;
                let o_n = self.oki_frac as usize;
                self.oki_frac -= o_n as f64;
                let bank_off = (usize::from(self.board.oki_bank) * 0x40000)
                    .min(self.board.oki_rom.len().saturating_sub(0x40000));
                let slice = &self.board.oki_rom
                    [bank_off..(bank_off + 0x40000).min(self.board.oki_rom.len())];
                for _ in 0..o_n {
                    let s = self.board.oki.step_sample(slice);
                    if render_audio {
                        self.oki_buf.push(s);
                    }
                }
            }
        }

        if render_video {
            self.board.render_frame(&mut self.surface);
        }

        self.mixer.begin_frame(OUT_SAMPLES_PER_FRAME);
        if render_audio {
            if self.board.variant != MooVariant::MooBl {
                let (gl, gr) = self.board.k054321.stereo_gains_q8();
                let ym_gain = (((gl + gr) / 2) * route(0.30, YM2151)) >> 8;
                self.mixer.mix_resampled_stereo(&self.ym_buf, ym_gain);
                self.mixer.mix_resampled_stereo(&self.k539_buf, route(0.50, K054539));
            } else {
                self.mixer.mix_resampled_mono(&self.oki_buf, route(1.0, MSM6295));
            }
        }
        self.mixer.finish_frame(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.surface.as_video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.board.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.board.eeprom.load(data);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KMOO", 1, |io, _| {
            self.m68k.state(io);
            self.z80.state(io);
            self.m68k_cycle.state(io);
            self.z80_cycle.state(io);
            io.bytes(&mut self.board.work_ram);
            state_u16_slice(io, &mut self.board.spriteram);
            io.bytes(&mut self.board.extra_spr_ram);
            io.bytes(&mut self.board.extra_tile_ram);
            io.bytes(&mut self.board.sound_ram);
            state_u16_slice(io, &mut self.board.protram);
            self.board.k056832.state(io);
            self.board.k053247.state(io);
            self.board.k053251.state(io);
            self.board.k053252.state(io);
            self.board.k054338.state(io);
            self.board.k054000.state(io);
            self.board.k054321.state(io);
            self.board.palette.state(io);
            self.board.eeprom.state(io);
            self.board.ym2151.state(io);
            self.board.k054539.state(io);
            self.board.oki.state(io);
            self.board.oki_bank.state(io);
            self.board.sound_bank.state(io);
            self.board.sound_irq_pending.state(io);
            self.board.cur_control2.state(io);
            self.board.m68k_ipl_mask.state(io);
            self.board.dma_irq_due_at.state(io);
            self.board.current_vpos.state(io);
            self.board.dip_in1_hi.state(io);
            self.ym_frac.state(io);
            self.k539_frac.state(io);
            self.oki_frac.state(io);
        });
    }
}
