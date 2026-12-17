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
    /// Ensoniq ES5510 (ESP) DSP.
    esp: Es5510,
    /// MC68681 DUART timer / interrupt source.
    duart: Mc68681,
    /// Per-voice ES5505 ROM bank registers (`0x300000..=0x30003F`).
    otis_bank: [u16; 32],
    /// Three 128 KiB / 256 KiB ROM bank indices for `0xC00000..=0xC7FFFF`.
    cpubank: [u32; 3],
    /// Maximum valid `0x20000`-byte ROM bank count in `audio_rom[0x100000..]`.
    max_banks: u32,
    /// MB87078 volume data register latch and per-channel gain (`0..=32`).
    vol_latch: u8,
    vol_gain: [u8; 4],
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
            duart: Mc68681::new(),
            otis_bank: [0; 32],
            cpubank: [0, 1 % max_banks, 2 % max_banks],
            max_banks,
            vol_latch: 0,
            vol_gain: [32; 4],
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
        self.duart.reset();
        self.otis_bank.fill(0);
        self.cpubank = [0, 1 % self.max_banks, 2 % self.max_banks];
        self.vol_latch = 0;
        self.vol_gain = [32; 4];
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
                let w = self.es5505.read_u16(reg);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x260000..=0x2601FF => {
                if (a & 1) != 0 {
                    self.esp.read(((a - 0x260000) >> 1) as u8)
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
                let w = if (a & 1) == 0 { u16::from(val) << 8 } else { u16::from(val) };
                self.es5505.write_u16(reg, w);
            }
            0x260000..=0x2601FF => {
                if (a & 1) != 0 {
                    self.esp.write(((a - 0x260000) >> 1) as u8, val);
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
                    let reg = ((a - 0x340000) >> 1) ^ 1;
                    if reg == 0 {
                        self.vol_latch = val;
                    } else {
                        let ch = usize::from((val >> 6) & 3);
                        let gain = if (val & 0x20) != 0 { 0 } else { (val & 0x1F) + 1 };
                        self.vol_gain[ch] = gain;
                    }
                }
            }
            0xFF0000..=0xFFFFFF => self.osram[a - 0xFF0000] = val,
            _ => {}
        }
    }

    #[inline]
    fn read_u16(&mut self, addr: u32) -> u16 {
        let a = (addr & 0x00FF_FFFF) as usize;
        if (a & 1) == 0 {
            match a {
                0x000000..=0x03FFFE => return read_be16(&self.osram, a & 0xFFFE),
                0x200000..=0x20001E => return self.es5505.read_u16(((a - 0x200000) >> 1) as u8),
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
        if self.0.duart.irq() {
            6
        } else if self.0.dpram_irq_sound {
            5
        } else {
            0
        }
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
    pub fn reset(&mut self) {
        self.inner.reset();
        self.reset_held = false;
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

    /// Generates one stereo audio sample `(left, right)` from ES5505 -> ES5510 -> MB87078.
    pub fn step_sample(&mut self) -> (i16, i16) {
        let rom = &self.inner.otis_rom;
        let empty: &[u8] = &[];
        let regions: [&[u8]; 4] = if rom.len() >= 0x100_0000 {
            [
                &rom[0x000_0000..0x040_0000],
                &rom[0x040_0000..0x080_0000],
                &rom[0x080_0000..0x0C0_0000],
                &rom[0x0C0_0000..0x100_0000],
            ]
        } else if rom.len() >= 0x080_0000 {
            [
                &rom[0x000_0000..0x040_0000],
                &rom[0x040_0000..0x080_0000],
                &rom[0x000_0000..0x040_0000],
                &rom[0x040_0000..0x080_0000],
            ]
        } else if !rom.is_empty() {
            [rom.as_slice(), rom.as_slice(), rom.as_slice(), rom.as_slice()]
        } else {
            [empty, empty, empty, empty]
        };

        let (dry_l, dry_r) = self.inner.es5505.step_sample(&regions);
        let (wet_l, wet_r) = self.inner.esp.process_sample(dry_l, dry_r);
        let gain_l = i32::from(self.inner.vol_gain[2].max(1));
        let gain_r = i32::from(self.inner.vol_gain[3].max(1));
        let out_l = ((i32::from(wet_l) * gain_l) >> 5).clamp(-32768, 32767) as i16;
        let out_r = ((i32::from(wet_r) * gain_r) >> 5).clamp(-32768, 32767) as i16;
        (out_l, out_r)
    }
}

impl Stateful for TaitoEn {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TAEN", 1, |io, _| {
            self.cpu.state(io);
            self.reset_held.state(io);
            io.bytes(&mut self.inner.osram);
            io.bytes(&mut self.inner.dpram);
            self.inner.dpram_irq_sound.state(io);
            self.inner.dpram_irq_main.state(io);
            self.inner.es5505.state(io);
            self.inner.esp.state(io);
            self.inner.duart.state(io);
            for b in &mut self.inner.otis_bank {
                b.state(io);
            }
            for b in &mut self.inner.cpubank {
                b.state(io);
            }
            self.inner.vol_latch.state(io);
            self.inner.vol_gain.state(io);
            self.inner.duart_accum.state(io);
        });
    }
}
