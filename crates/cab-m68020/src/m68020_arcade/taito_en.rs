//! Taito Ensoniq (`taito_en`) sound subsystem for Taito F3 arcade hardware.
//!
//! Audited against MAME `mame0289` `src/mame/taito/taito_en.cpp` and `taito_en.h`
//! (BSD-3-Clause).
//!
//! Architecture:
//! - Motorola MC68000 @ 15.23809 MHz (`30.47618 MHz / 2`)
//! - 64 KiB work RAM (`0x000000..=0x00FFFF`, mirrored at `0xFF0000..=0xFFFFFF`;
//!   first 8 bytes populated from `audiocpu[0x100000..0x100008]` on reset)
//! - 2 KiB MB8421 dual-port RAM (`0xC00000..=0xC007FF` on main 68EC020,
//!   even bytes of `0x140000..=0x140FFF` on sound 68000)
//! - Ensoniq ES5505 (OTIS) 32-voice wavetable synthesizer @ 15.23809 MHz
//! - Ensoniq ES5510 (ESP) digital effects processor (`0x260000..=0x2601FF` odd bytes)
//! - Signetics/Philips MC68681 DUART (`0x280000..=0x28001F` odd bytes, IRQ 6 + `OP6` ESP halt)
//! - 32-entry per-voice ES5505 bank table (`0x300000..=0x30003F`)
//! - Fujitsu MB87078 6-bit electronic volume controller (`0x340000..=0x340003`)
//! - Banked sound ROM window at `0xC00000..=0xC7FFFF` (`cpubank1..3`, supporting
//!   `kirameki` dynamic bank switching)

use forge_es5505::es5510::Es5510;
use forge_es5505::{Es5505, SampleEndian};
use forge_m68000::{Bus as M68000Bus, Cpu as M68000Cpu};
use forge_state::{StateIo, Stateful};

use super::shared::{Mc68681, read_be16, write_be16};

/// Taito F3 sound 68000 and ES5505 master clock (`30.47618 MHz / 2`).
pub const TAITO_EN_CLOCK_HZ: f64 = 30_476_180.0 / 2.0;

/// ES5505 native stereo output sample rate (`15.23809 MHz / (16 * 32)` = 29,761.9 Hz).
pub const TAITO_EN_SAMPLE_HZ: f64 = TAITO_EN_CLOCK_HZ / 512.0;

/// MC68681 DUART X1 input crystal frequency (`4.0 MHz` on F3 motherboards).
const DUART_CLOCK_HZ: f64 = 4_000_000.0;

/// Sound subsystem state separated from the MC68000 core so the CPU can borrow it as a bus.
struct TaitoEnInner {
    /// Sound CPU ROM region (`taito_en:audiocpu`, code starts at offset `0x100000`).
    audio_rom: Vec<u8>,
    /// ES5505 sample ROM (`taito_en:ensoniq`, 4 MiB / 8 MiB / 16 MiB big-endian 16-bit).
    otis_rom: Vec<u8>,
    /// 64 KiB sound 68000 work RAM (`osram`).
    osram: Vec<u8>,
    /// 2 KiB MB8421 dual-port RAM shared with the main 68EC020.
    dpram: [u8; 0x800],
    /// MB8421 interrupt flag to sound CPU (set when main writes `0x7FF`, cleared on sound read `0x7FF`).
    dpram_irq_sound: bool,
    /// MB8421 interrupt flag to main CPU (set when sound writes `0x7FE`, cleared on main read `0x7FE`).
    dpram_irq_main: bool,
    /// Ensoniq ES5505 (OTIS) synthesizer.
    es5505: Es5505,
    /// Ensoniq ES5510 (ESP) DSP and host-bus latches (works around forge-es5505 0x1F offset mask).
    esp: Es5510,
    esp_dil_latch: u32,
    esp_dol_latch: u32,
    esp_dadr_latch: u32,
    esp_ram_sel: u8,
    /// MC68681 DUART timer / interrupt source.
    duart: Mc68681,
    /// Per-voice ES5505 ROM bank registers (`0x300000..=0x30003F`).
    otis_bank: [u16; 32],
    /// Three 128 KiB / 256 KiB ROM bank indices for `0xC00000..=0xC7FFFF`.
    cpubank: [u32; 3],
    /// Maximum valid `0x20000`-byte ROM bank count in `audio_rom[0x100000..]`.
    max_banks: u32,
    /// MB87078 volume control/data latches and per-channel linear gains (`0..=256`).
    vol_ctrl: u8,
    vol_latch: [u16; 4],
    vol_gain: [u16; 4],
    /// Fractional DUART clock accumulator per 68000 cycle.
    duart_accum: u64,
}

impl TaitoEnInner {
    fn new(audio_rom: Vec<u8>, otis_rom: Vec<u8>) -> Self {
        let rom_tail = audio_rom.len().saturating_sub(0x100000);
        let max_banks = ((rom_tail / 0x20000) as u32).max(1);
        let mut es5505 = Es5505::new_es5505();
        es5505.set_sample_endian(SampleEndian::Big);
        let mut s = Self {
            audio_rom,
            otis_rom,
            osram: vec![0u8; 0x10000],
            dpram: [0u8; 0x800],
            dpram_irq_sound: false,
            dpram_irq_main: false,
            es5505,
            esp: Es5510::new(),
            esp_dil_latch: 0,
            esp_dol_latch: 0,
            esp_dadr_latch: 0,
            esp_ram_sel: 0,
            duart: Mc68681::new(),
            otis_bank: [0; 32],
            cpubank: [0, 1 % max_banks, 2 % max_banks],
            max_banks,
            vol_ctrl: 0,
            vol_latch: [0x7F; 4],
            vol_gain: [256; 4],
            duart_accum: 0,
        };
        s.copy_vectors();
        s
    }

    fn copy_vectors(&mut self) {
        if self.audio_rom.len() >= 0x100008 {
            self.osram[..8].copy_from_slice(&self.audio_rom[0x100000..0x100008]);
        }
    }

    fn reset(&mut self) {
        self.osram.fill(0);
        self.dpram.fill(0);
        self.dpram_irq_sound = false;
        self.dpram_irq_main = false;
        self.es5505.reset();
        self.esp.reset();
        self.esp_dil_latch = 0;
        self.esp_dol_latch = 0;
        self.esp_dadr_latch = 0;
        self.esp_ram_sel = 0;
        self.duart.reset();
        self.otis_bank.fill(0);
        self.cpubank = [0, 1 % self.max_banks, 2 % self.max_banks];
        self.vol_ctrl = 0;
        self.vol_latch = [0x7F; 4];
        self.vol_gain = [256; 4];
        self.duart_accum = 0;
        self.copy_vectors();
    }

    #[inline]
    fn read_banked_rom(&self, bank_slot: usize, offset: usize) -> u8 {
        let bank = self.cpubank[bank_slot] as usize;
        let addr = 0x100000 + bank * 0x20000 + offset;
        self.audio_rom.get(addr).copied().unwrap_or(0xFF)
    }

    #[inline]
    fn read_banked_rom16(&self, bank_slot: usize, offset: usize) -> u16 {
        let bank = self.cpubank[bank_slot] as usize;
        let addr = 0x100000 + bank * 0x20000 + offset;
        read_be16(&self.audio_rom, addr)
    }

    #[inline]
    fn read_otis_word(&self, vidx: usize, idx: usize) -> i16 {
        let word_count = self.otis_rom.len() >> 1;
        if word_count == 0 {
            return 0;
        }
        let word_mask = word_count - 1;
        let bank_mask = (self.otis_rom.len() / 0x20_0000).saturating_sub(1);
        let bank = usize::from(self.otis_bank[vidx & 31]) & bank_mask;
        let word_addr = ((bank << 20) | (idx & 0xF_FFFF)) & word_mask;
        let byte_off = word_addr << 1;
        i16::from_be_bytes([self.otis_rom[byte_off], self.otis_rom[byte_off + 1]])
    }

    #[inline]
    fn read_es5505_u16(&mut self, reg: u8) -> u16 {
        let page = self.es5505.page();
        if (0x20..0x40).contains(&page) && reg == 0x06 {
            // Taito F3 sound drivers read sequence/instrument tables out of the Ensoniq
            // sample ROM by setting ACC on a stopped voice and reading O1(n-1) (es5506.cpp).
            let vidx = usize::from(page - 0x20);
            if !self.es5505.voices[vidx].is_running() {
                let idx = ((self.es5505.voices[vidx].accum >> 9) as usize) & 0xF_FFFF;
                self.es5505.voices[vidx].o1n1 = i32::from(self.read_otis_word(vidx, idx));
            }
        }
        let w = self.es5505.read_u16(reg);
        if page < 0x40 && reg == 0x00 { w | 0xF000 } else { w }
    }

    fn read_u8(&mut self, addr: u32) -> u8 {
        let a = (addr & 0x00FF_FFFF) as usize;
        match a {
            0x000000..=0x03FFFF => self.osram[a & 0xFFFF],
            0x140000..=0x140FFF => {
                if (a & 1) == 0 {
                    let off = (a - 0x140000) >> 1;
                    if off == 0x7FF {
                        self.dpram_irq_sound = false;
                    }
                    self.dpram[off]
                } else {
                    0xFF
                }
            }
            0x200000..=0x20001F => {
                let reg = ((a - 0x200000) >> 1) as u8;
                let w = self.read_es5505_u16(reg);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x260000..=0x2601FF => {
                if (a & 1) != 0 {
                    self.esp_host_r(((a - 0x260000) >> 1) as u8)
                } else {
                    0xFF
                }
            }
            0x280000..=0x28001F => {
                if (a & 1) != 0 {
                    self.duart.read(((a - 0x280000) >> 1) as u8)
                } else {
                    0xFF
                }
            }
            0xC00000..=0xC1FFFF => self.read_banked_rom(0, a - 0xC00000),
            0xC20000..=0xC3FFFF => self.read_banked_rom(1, a - 0xC20000),
            0xC40000..=0xC7FFFF => self.read_banked_rom(2, a - 0xC40000),
            0xFF0000..=0xFFFFFF => self.osram[a - 0xFF0000],
            _ => 0xFF,
        }
    }

    fn write_u8(&mut self, addr: u32, val: u8) {
        let a = (addr & 0x00FF_FFFF) as usize;
        match a {
            0x000000..=0x03FFFF => self.osram[a & 0xFFFF] = val,
            0x140000..=0x140FFF => {
                if (a & 1) == 0 {
                    let off = (a - 0x140000) >> 1;
                    self.dpram[off] = val;
                    if off == 0x7FE {
                        self.dpram_irq_main = true;
                    }
                }
            }
            0x200000..=0x20001F => {
                let reg = ((a - 0x200000) >> 1) as u8;
                let odd = (a & 1) != 0;
                match reg {
                    0x0D | 0x0F => {
                        // ACT and PAGE only respond to D0..D7 (odd byte on big-endian 68000).
                        if odd {
                            self.es5505.write_u16(reg, u16::from(val));
                        }
                    }
                    0x0E => {} // IRQV is read-only
                    _ => {
                        let cur = self.read_es5505_u16(reg);
                        let merged = if odd {
                            (cur & 0xFF00) | u16::from(val)
                        } else {
                            (cur & 0x00FF) | (u16::from(val) << 8)
                        };
                        self.es5505.write_u16(reg, merged);
                    }
                }
            }
            0x260000..=0x2601FF => {
                if (a & 1) != 0 {
                    self.esp_host_w(((a - 0x260000) >> 1) as u8, val);
                }
            }
            0x280000..=0x28001F => {
                if (a & 1) != 0 {
                    self.duart.write(((a - 0x280000) >> 1) as u8, val);
                    // OP6 controls ESPHALT on Taito EN hardware.
                    self.esp.halted = (self.duart.opr & 0x40) != 0;
                }
            }
            0x300000..=0x30003F => {
                let idx = (a - 0x300000) >> 1;
                if (a & 1) == 0 {
                    self.otis_bank[idx] = (self.otis_bank[idx] & 0x00FF) | (u16::from(val) << 8);
                } else {
                    self.otis_bank[idx] = (self.otis_bank[idx] & 0xFF00) | u16::from(val);
                }
            }
            0x340000..=0x340003 => {
                if (a & 1) == 0 {
                    // Audited from MAME taito_en.cpp en_volume_w + mb87077.cpp:
                    // offset ^ 1 == 1: control (bits 1..0 = ch, bit 2 = EN, bit 3 = C0, bit 4 = C32)
                    // offset ^ 1 == 0: 6-bit gain data (0x3F = 0 dB .. 0x00 = -31.5 dB)
                    let reg = ((a - 0x340000) >> 1) ^ 1;
                    if reg != 0 {
                        self.vol_ctrl = val & 0x1F;
                    } else {
                        let ch = usize::from(self.vol_ctrl & 3);
                        let latch =
                            ((u16::from(self.vol_ctrl) << 4) & 0x1C0) | u16::from(val & 0x3F);
                        self.vol_latch[ch] = latch;
                        self.vol_gain[ch] = Self::mb87078_linear_gain(latch);
                    }
                }
            }
            0xFF0000..=0xFFFFFF => self.osram[a - 0xFF0000] = val,
            _ => {}
        }
    }

    /// Full 8-bit ES5510 host register read (works around forge-es5505 `offset & 0x1F` truncation).
    fn esp_host_r(&self, off: u8) -> u8 {
        match off {
            0x00 => ((self.esp.gpr_latch >> 16) & 0xFF) as u8,
            0x01 => ((self.esp.gpr_latch >> 8) & 0xFF) as u8,
            0x02 => (self.esp.gpr_latch & 0xFF) as u8,
            0x03..=0x08 => {
                let shift = u32::from(8 - off) * 8;
                ((self.esp.instr_latch >> shift) & 0xFF) as u8
            }
            0x09 => ((self.esp_dil_latch >> 16) & 0xFF) as u8,
            0x0A => ((self.esp_dil_latch >> 8) & 0xFF) as u8,
            0x0B => 0x00,
            0x0C => ((self.esp_dol_latch >> 16) & 0xFF) as u8,
            0x0D => ((self.esp_dol_latch >> 8) & 0xFF) as u8,
            0x0E => 0xFF,
            0x0F => ((self.esp_dadr_latch >> 16) & 0xFF) as u8,
            0x10 => ((self.esp_dadr_latch >> 8) & 0xFF) as u8,
            0x11 => (self.esp_dadr_latch & 0xFF) as u8,
            0x12 => 0x00, // Host Control: bit 2 = 0 (Host Access OK)
            0x16 => 0x27, // Diagnostic PC readback
            _ => 0x00,
        }
    }

    /// Full 8-bit ES5510 host register write (including 0x80/0xA0/0xC0/0xE0 select triggers).
    fn esp_host_w(&mut self, off: u8, val: u8) {
        match off {
            0x00 => {
                self.esp.gpr_latch = (self.esp.gpr_latch & 0x0000_FFFF) | (u32::from(val) << 16);
            }
            0x01 => {
                self.esp.gpr_latch = (self.esp.gpr_latch & 0x00FF_00FF) | (u32::from(val) << 8);
            }
            0x02 => {
                self.esp.gpr_latch = (self.esp.gpr_latch & 0x00FF_FF00) | u32::from(val);
            }
            0x03..=0x08 => {
                let shift = u32::from(8 - off) * 8;
                let mask = !(0xFFu64 << shift);
                self.esp.instr_latch = (self.esp.instr_latch & mask) | (u64::from(val) << shift);
            }
            0x0C => {
                self.esp_dol_latch = (self.esp_dol_latch & 0x0000_FFFF) | (u32::from(val) << 16);
            }
            0x0D => {
                self.esp_dol_latch = (self.esp_dol_latch & 0x00FF_00FF) | (u32::from(val) << 8);
            }
            0x0E => {
                self.esp_dol_latch = (self.esp_dol_latch & 0x00FF_FF00) | u32::from(val);
            }
            0x0F => {
                self.esp_dadr_latch = (self.esp_dadr_latch & 0x0000_FFFF) | (u32::from(val) << 16);
                let addr = (self.esp_dadr_latch & 0xFFFF) as u16;
                if self.esp_ram_sel != 0 {
                    let s = self.esp.read_dram(addr);
                    self.esp_dil_latch = u32::from(s as u16) << 8;
                } else {
                    let s = ((self.esp_dol_latch >> 8) & 0xFFFF) as u16 as i16;
                    self.esp.write_dram(addr, s);
                }
            }
            0x10 => {
                self.esp_dadr_latch = (self.esp_dadr_latch & 0x00FF_00FF) | (u32::from(val) << 8);
            }
            0x11 => {
                self.esp_dadr_latch = (self.esp_dadr_latch & 0x00FF_FF00) | u32::from(val);
            }
            0x12 => {
                self.esp.host_ctrl = (self.esp.host_ctrl & 0x04) | (val & 0x03);
                if (val & 0x02) != 0 && self.esp.halted {
                    self.esp.dram.fill(0);
                    self.esp.host_ctrl &= !0x02;
                }
            }
            0x14 => self.esp_ram_sel = val & 0x80,
            0x18 => self.esp.sermode = val,
            0x80 => {
                if val < 0xA0 {
                    self.esp.instr_latch = self.esp.read_instr(val);
                }
                if val < 0xC0 {
                    self.esp.gpr_latch = (self.esp.read_gpr(val) as u32) & 0x00FF_FFFF;
                }
            }
            0xA0 => {
                if val < 0xC0 {
                    self.esp.write_gpr(val, self.esp.gpr_latch as i32);
                }
            }
            0xC0 => {
                if val < 0xA0 {
                    self.esp.write_instr(val, self.esp.instr_latch);
                }
            }
            0xE0 => {
                if val < 0xA0 {
                    self.esp.write_instr(val, self.esp.instr_latch);
                }
                if val < 0xC0 {
                    self.esp.write_gpr(val, self.esp.gpr_latch as i32);
                }
            }
            _ => {}
        }
    }

    /// Converts an MB87078 channel latch into a linear gain in `0..=256` (`256` = 0 dB).
    fn mb87078_linear_gain(latch: u16) -> u16 {
        if (latch & 0x40) == 0 {
            return 0; // EN = 0 (-infinity)
        }
        let atten_half_db: u8 = if (latch & 0x100) != 0 {
            64 // C32 = 1 (-32 dB)
        } else if (latch & 0x80) != 0 {
            0 // C0 = 1 (0 dB)
        } else {
            (!latch & 0x3F) as u8
        };
        // 10^(-0.5 * atten / 20) * 256
        let gain = (256.0 * 10.0_f64.powf(-0.025 * f64::from(atten_half_db))).round();
        (gain as i32).clamp(0, 256) as u16
    }

    #[inline]
    fn read_u16(&mut self, addr: u32) -> u16 {
        let a = (addr & 0x00FF_FFFF) as usize;
        if (a & 1) == 0 {
            match a {
                0x000000..=0x03FFFE => return read_be16(&self.osram, a & 0xFFFE),
                0x200000..=0x20001E => return self.read_es5505_u16(((a - 0x200000) >> 1) as u8),
                0xC00000..=0xC1FFFE => return self.read_banked_rom16(0, a - 0xC00000),
                0xC20000..=0xC3FFFE => return self.read_banked_rom16(1, a - 0xC20000),
                0xC40000..=0xC7FFFE => return self.read_banked_rom16(2, a - 0xC40000),
                0xFF0000..=0xFFFFFE => return read_be16(&self.osram, a - 0xFF0000),
                _ => {}
            }
        }
        let hi = self.read_u8(addr);
        let lo = self.read_u8(addr.wrapping_add(1));
        u16::from_be_bytes([hi, lo])
    }

    #[inline]
    fn write_u16(&mut self, addr: u32, val: u16) {
        let a = (addr & 0x00FF_FFFF) as usize;
        if (a & 1) == 0 {
            match a {
                0x000000..=0x03FFFE => {
                    write_be16(&mut self.osram, a & 0xFFFE, val);
                    return;
                }
                0x200000..=0x20001E => {
                    self.es5505.write_u16(((a - 0x200000) >> 1) as u8, val);
                    return;
                }
                0x300000..=0x30003E => {
                    self.otis_bank[(a - 0x300000) >> 1] = val;
                    return;
                }
                0xFF0000..=0xFFFFFE => {
                    write_be16(&mut self.osram, a - 0xFF0000, val);
                    return;
                }
                _ => {}
            }
        }
        let [hi, lo] = val.to_be_bytes();
        self.write_u8(addr, hi);
        self.write_u8(addr.wrapping_add(1), lo);
    }
}

struct TaitoEnBus<'a>(&'a mut TaitoEnInner);

impl M68000Bus for TaitoEnBus<'_> {
    #[inline]
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        self.0.read_u8(addr)
    }
    #[inline]
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_u16(addr)
    }
    #[inline]
    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        self.0.write_u8(addr, val);
    }
    #[inline]
    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_u16(addr, val);
    }
    #[inline]
    fn fetch_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_u16(addr)
    }
    #[inline]
    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.duart.irq() { 6 } else { 0 }
    }
    #[inline]
    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 6 { Some(self.0.duart.ivr) } else { None }
    }
    #[inline]
    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        (0x280000..=0x28001F).contains(&a)
    }
}

/// Complete Taito Ensoniq (`taito_en`) sound subsystem.
pub struct TaitoEn {
    cpu: M68000Cpu,
    inner: TaitoEnInner,
    reset_held: bool,
}

impl TaitoEn {
    /// Creates a new `taito_en` sound subsystem from the `taito_en:audiocpu` and
    /// `taito_en:ensoniq` ROM regions.
    #[must_use]
    pub fn new(audio_rom: Vec<u8>, otis_rom: Vec<u8>) -> Self {
        let mut s = Self {
            cpu: M68000Cpu::new(),
            inner: TaitoEnInner::new(audio_rom, otis_rom),
            reset_held: false,
        };
        s.reset();
        s
    }

    /// Resets the sound MC68000, ES5505, ES5510, DUART, and dual-port RAM.
    ///
    /// On Taito F3 hardware the sound 68000 starts held in reset until the main
    /// 68EC020 releases it via `0xC80000` (`taito_f3.cpp` `machine_reset`).
    pub fn reset(&mut self) {
        self.inner.reset();
        self.reset_held = true;
        let mut bus = TaitoEnBus(&mut self.inner);
        self.cpu.reset(&mut bus);
    }

    /// Asserts or releases the sound CPU reset line (`0xC80000` / `0xC80100`).
    pub fn set_reset_line(&mut self, held: bool) {
        if self.reset_held && !held {
            self.inner.copy_vectors();
            let mut bus = TaitoEnBus(&mut self.inner);
            self.cpu.reset(&mut bus);
        }
        self.reset_held = held;
    }

    /// Switches one of the 3 sound CPU ROM banks (`bank_slot` in `0..3`, used by `kirameki`).
    pub fn set_bank(&mut self, bank_slot: usize, bank_index: u32) {
        if bank_slot < 3 {
            self.inner.cpubank[bank_slot] = bank_index % self.inner.max_banks;
        }
    }

    /// Reads one byte from the main-CPU side of the 2 KiB MB8421 dual-port RAM.
    #[inline]
    pub fn dpram_left_r(&mut self, offset: usize) -> u8 {
        let off = offset & 0x7FF;
        if off == 0x7FE {
            self.inner.dpram_irq_main = false;
        }
        self.inner.dpram[off]
    }

    /// Writes one byte to the main-CPU side of the 2 KiB MB8421 dual-port RAM.
    #[inline]
    pub fn dpram_left_w(&mut self, offset: usize, val: u8) {
        let off = offset & 0x7FF;
        self.inner.dpram[off] = val;
        if off == 0x7FF {
            self.inner.dpram_irq_sound = true;
        }
    }

    /// Steps the sound MC68000 and MC68681 DUART for `cycles` 68000 clocks.
    pub fn step_cycles(&mut self, cycles: u32) {
        if self.reset_held || cycles == 0 {
            return;
        }
        // Step in ~1024-cycle chunks so DUART counter interrupts wake the 68000 accurately.
        let mut remaining = u64::from(cycles);
        while remaining > 0 {
            let chunk = remaining.min(1024);
            remaining -= chunk;

            self.cpu.invalidate_irq_cache();
            let start = self.cpu.cycles();
            let target = start.saturating_add(chunk);
            let mut bus = TaitoEnBus(&mut self.inner);
            self.cpu.run(&mut bus, target);
            let ran = self.cpu.cycles().saturating_sub(start).max(chunk);

            self.inner.duart_accum += ran * (DUART_CLOCK_HZ as u64);
            let duart_ticks = (self.inner.duart_accum / (TAITO_EN_CLOCK_HZ as u64)) as u32;
            self.inner.duart_accum %= TAITO_EN_CLOCK_HZ as u64;
            if duart_ticks > 0 {
                self.inner.duart.step(duart_ticks);
            }
        }
    }

    /// Returns the dynamic ES5505 sample rate (`15.23809 MHz / (16 * active_voices)`).
    #[must_use]
    pub fn sample_rate_hz(&self) -> f64 {
        let active = self.inner.es5505.active_voice_count().max(1) as f64;
        TAITO_EN_CLOCK_HZ / (16.0 * active)
    }

    /// Generates one stereo audio sample `(left, right)` from ES5505 -> ES5510 -> MB87078.
    pub fn step_sample(&mut self) -> (i16, i16) {
        let rom = &self.inner.otis_rom;
        let word_count = rom.len() >> 1;
        let word_mask = word_count.saturating_sub(1);
        let bank_mask = (rom.len() / 0x20_0000).saturating_sub(1);
        let otis_bank = self.inner.otis_bank;

        // Local workaround for forge-es5505 ES5505 CR bit layout and filter polarity/K1-K2 bugs:
        // On ES5505 hardware: bit 2 = BS, bits 9..8 = CA, bits 11..10 = LP (LP3=bit10, LP4=bit11),
        // and filter poles 1-2 use K1 while poles 3-4 use K2.
        // forge-es5505 expects: bits 9..8 = inverted LP, bits 11..10 = CA, and swaps K1/K2.
        // Mask ES5505 29-bit addresses (20 int + 9 frac) and 20-bit word index per bank.
        let limit = self.inner.es5505.active_voice_count();
        let mut saved_cr = [0u16; 32];
        for (i, v) in self.inner.es5505.voices[..limit].iter_mut().enumerate() {
            v.start &= 0x1FFF_FFE0;
            v.end &= 0x1FFF_FFE0;
            v.accum &= 0x1FFF_FFFF;
            let hw_cr = v.control;
            saved_cr[i] = hw_cr;
            let lp_hw = (hw_cr >> 10) & 3;
            let lp_forge = match lp_hw {
                2 | 3 => 0b00u16, // 4-pole LP
                1 => 0b10u16,     // 3-pole LP + 1-pole HP
                _ => 0b11u16,     // 2-pole LP + 2-pole HP
            };
            let ca_hw = (hw_cr >> 8) & 3;
            // Clear bit 2 (BS on ES5505) so forge-es5505 does not treat it as LEI.
            v.control = (hw_cr & 0x00FB) | (lp_forge << 8) | (ca_hw << 10);
            core::mem::swap(&mut v.k1, &mut v.k2);
        }

        let (dry_l, dry_r) = self.inner.es5505.step_sample_with(|vidx, _bank, idx| {
            if word_count == 0 {
                return 0;
            }
            let bank = usize::from(otis_bank[vidx & 31]) & bank_mask;
            let word_addr = ((bank << 20) | ((idx as usize) & 0xF_FFFF)) & word_mask;
            let byte_off = word_addr << 1;
            i32::from(i16::from_be_bytes([rom[byte_off], rom[byte_off + 1]]))
        });

        for (i, v) in self.inner.es5505.voices[..limit].iter_mut().enumerate() {
            core::mem::swap(&mut v.k1, &mut v.k2);
            // Preserve STOP0/STOP1, DIR, and IRQ updates from stepping while restoring hardware CR bits.
            v.control = (saved_cr[i] & !0x00C3) | (v.control & 0x00C3);
        }

        let (wet_l, wet_r) = self.inner.esp.process_sample(dry_l, dry_r);
        // MAME's `taito_en.cpp` has the volume on the ES5505 and on the ES5510 both: it counts twice.
        let gain = |ch: usize| (i32::from(self.inner.vol_gain[ch]).pow(2) * 7) >> 9;
        let (gain_l, gain_r) = (gain(2), gain(3));
        let out_l = ((i32::from(wet_l) * gain_l) >> 8).clamp(-32768, 32767) as i16;
        let out_r = ((i32::from(wet_r) * gain_r) >> 8).clamp(-32768, 32767) as i16;
        (out_l, out_r)
    }
}

impl Stateful for TaitoEn {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TAEN", 2, |io, _| {
            self.cpu.state(io);
            self.reset_held.state(io);
            io.bytes(&mut self.inner.osram);
            io.bytes(&mut self.inner.dpram);
            self.inner.dpram_irq_sound.state(io);
            self.inner.dpram_irq_main.state(io);
            self.inner.es5505.state(io);
            self.inner.esp.state(io);
            self.inner.esp_dil_latch.state(io);
            self.inner.esp_dol_latch.state(io);
            self.inner.esp_dadr_latch.state(io);
            self.inner.esp_ram_sel.state(io);
            self.inner.duart.state(io);
            for b in &mut self.inner.otis_bank {
                b.state(io);
            }
            for b in &mut self.inner.cpubank {
                b.state(io);
            }
            self.inner.vol_ctrl.state(io);
            for l in &mut self.inner.vol_latch {
                l.state(io);
            }
            for g in &mut self.inner.vol_gain {
                g.state(io);
            }
            self.inner.duart_accum.state(io);
        });
    }
}
