//! Shared utilities and peripheral devices for Wave 4 MC68020 arcade boards.
//!
//! Includes fast big-endian memory helpers, color expansion helpers, MOS 6522 VIA
//! timer/I/O (for `itech32`), Signetics/Philips MC68681 DUART counter/timer (for
//! `taito_f3` / `taito_en`), and ST M48T02 2 KiB timekeeper NVRAM (for `itech32`
//! tournament boards).

use forge_state::{StateIo, Stateful};

/// Expands a 4-bit color component (`0..=15`) to 8-bit (`0..=255`).
#[inline(always)]
#[must_use]
pub const fn pal4_to_8(v: u8) -> u8 {
    let c = v & 0x0F;
    (c << 4) | c
}

/// Expands a 5-bit color component (`0..=31`) to 8-bit (`0..=255`).
#[inline(always)]
#[must_use]
pub const fn pal5_to_8(v: u8) -> u8 {
    let c = v & 0x1F;
    (c << 3) | (c >> 2)
}

/// Expands a 6-bit color component (`0..=63`) to 8-bit (`0..=255`).
#[inline(always)]
#[must_use]
pub const fn pal6_to_8(v: u8) -> u8 {
    let c = v & 0x3F;
    (c << 2) | (c >> 4)
}

/// Alpha-blends `src` over `dst` using `alpha` in `0..=255` (`0` = transparent, `255` = opaque).
#[inline(always)]
#[must_use]
pub const fn blend_rgba(dst: [u8; 4], src: [u8; 4], alpha: u16) -> [u8; 4] {
    let inv = 255u16.saturating_sub(alpha);
    let r = ((src[0] as u16 * alpha + dst[0] as u16 * inv) / 255) as u8;
    let g = ((src[1] as u16 * alpha + dst[1] as u16 * inv) / 255) as u8;
    let b = ((src[2] as u16 * alpha + dst[2] as u16 * inv) / 255) as u8;
    [r, g, b, 0xFF]
}

/// Reads a big-endian `u16` from `buf` at `off`, returning `0` if out of bounds.
#[inline(always)]
#[must_use]
pub fn read_be16(buf: &[u8], off: usize) -> u16 {
    if off + 1 < buf.len() { u16::from_be_bytes([buf[off], buf[off + 1]]) } else { 0 }
}

/// Reads a big-endian `u32` from `buf` at `off`, returning `0` if out of bounds.
#[inline(always)]
#[must_use]
pub fn read_be32(buf: &[u8], off: usize) -> u32 {
    if off + 3 < buf.len() {
        u32::from_be_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
    } else {
        0
    }
}

/// Writes a big-endian `u16` into `buf` at `off` if in bounds.
#[inline(always)]
pub fn write_be16(buf: &mut [u8], off: usize, val: u16) {
    if off + 1 < buf.len() {
        let [hi, lo] = val.to_be_bytes();
        buf[off] = hi;
        buf[off + 1] = lo;
    }
}

/// Writes a big-endian `u32` into `buf` at `off` if in bounds.
#[inline(always)]
pub fn write_be32(buf: &mut [u8], off: usize, val: u32) {
    if off + 3 < buf.len() {
        let [b0, b1, b2, b3] = val.to_be_bytes();
        buf[off] = b0;
        buf[off + 1] = b1;
        buf[off + 2] = b2;
        buf[off + 3] = b3;
    }
}

/// Reads a big-endian byte from a `u32` slice at byte offset `off`.
#[inline(always)]
#[must_use]
pub fn read_u8_from_u32(words: &[u32], off: usize) -> u8 {
    let idx = off >> 2;
    if idx < words.len() {
        let shift = (3 - (off & 3)) * 8;
        (words[idx] >> shift) as u8
    } else {
        0
    }
}

/// Writes a big-endian byte into a `u32` slice at byte offset `off`.
#[inline(always)]
pub fn write_u8_to_u32(words: &mut [u32], off: usize, val: u8) {
    let idx = off >> 2;
    if idx < words.len() {
        let shift = (3 - (off & 3)) * 8;
        let mask = !(0xFFu32 << shift);
        words[idx] = (words[idx] & mask) | (u32::from(val) << shift);
    }
}

/// Reads a big-endian `u16` from a `u32` slice at even byte offset `off`.
#[inline(always)]
#[must_use]
pub fn read_u16_from_u32(words: &[u32], off: usize) -> u16 {
    if (off & 1) == 0 {
        let idx = off >> 2;
        if idx < words.len() {
            if (off & 2) == 0 { (words[idx] >> 16) as u16 } else { words[idx] as u16 }
        } else {
            0
        }
    } else {
        let hi = read_u8_from_u32(words, off);
        let lo = read_u8_from_u32(words, off + 1);
        u16::from_be_bytes([hi, lo])
    }
}

/// Writes a big-endian `u16` into a `u32` slice at byte offset `off`.
#[inline(always)]
pub fn write_u16_to_u32(words: &mut [u32], off: usize, val: u16) {
    if (off & 1) == 0 {
        let idx = off >> 2;
        if idx < words.len() {
            if (off & 2) == 0 {
                words[idx] = (words[idx] & 0x0000_FFFF) | (u32::from(val) << 16);
            } else {
                words[idx] = (words[idx] & 0xFFFF_0000) | u32::from(val);
            }
        }
    } else {
        let [hi, lo] = val.to_be_bytes();
        write_u8_to_u32(words, off, hi);
        write_u8_to_u32(words, off + 1, lo);
    }
}

/// Reads a big-endian `u32` from a `u32` slice at byte offset `off` (aligned fast path).
#[inline(always)]
#[must_use]
pub fn read_u32_from_u32(words: &[u32], off: usize) -> u32 {
    if (off & 3) == 0 {
        words.get(off >> 2).copied().unwrap_or(0)
    } else {
        let hi = read_u16_from_u32(words, off);
        let lo = read_u16_from_u32(words, off + 2);
        (u32::from(hi) << 16) | u32::from(lo)
    }
}

/// Writes a big-endian `u32` into a `u32` slice at byte offset `off` (aligned fast path).
#[inline(always)]
pub fn write_u32_to_u32(words: &mut [u32], off: usize, val: u32) {
    if (off & 3) == 0 {
        if let Some(slot) = words.get_mut(off >> 2) {
            *slot = val;
        }
    } else {
        write_u16_to_u32(words, off, (val >> 16) as u16);
        write_u16_to_u32(words, off + 2, val as u16);
    }
}

/// Reads a big-endian byte from a `u16` slice at byte offset `off`.
#[inline(always)]
#[must_use]
pub fn read_u8_from_u16(words: &[u16], off: usize) -> u8 {
    let idx = off >> 1;
    if idx < words.len() {
        if (off & 1) == 0 { (words[idx] >> 8) as u8 } else { words[idx] as u8 }
    } else {
        0
    }
}

/// Writes a big-endian byte into a `u16` slice at byte offset `off`.
#[inline(always)]
pub fn write_u8_to_u16(words: &mut [u16], off: usize, val: u8) {
    let idx = off >> 1;
    if idx < words.len() {
        if (off & 1) == 0 {
            words[idx] = (words[idx] & 0x00FF) | (u16::from(val) << 8);
        } else {
            words[idx] = (words[idx] & 0xFF00) | u16::from(val);
        }
    }
}

/// Reads a big-endian `u16` from a `u16` slice at byte offset `off`.
#[inline(always)]
#[must_use]
pub fn read_u16_from_u16(words: &[u16], off: usize) -> u16 {
    if (off & 1) == 0 {
        words.get(off >> 1).copied().unwrap_or(0)
    } else {
        u16::from_be_bytes([read_u8_from_u16(words, off), read_u8_from_u16(words, off + 1)])
    }
}

/// Writes a big-endian `u16` into a `u16` slice at byte offset `off`.
#[inline(always)]
pub fn write_u16_to_u16(words: &mut [u16], off: usize, val: u16) {
    if (off & 1) == 0 {
        if let Some(slot) = words.get_mut(off >> 1) {
            *slot = val;
        }
    } else {
        let [hi, lo] = val.to_be_bytes();
        write_u8_to_u16(words, off, hi);
        write_u8_to_u16(words, off + 1, lo);
    }
}

/// MOS 6522 Versatile Interface Adapter (VIA) for sound board timer and I/O control.
///
/// Implements the 16 register offsets (`0x00..=0x0F`), Port A/B direction & latches,
/// Timer 1 (one-shot and continuous free-run modes), Timer 2 (one-shot mode), and
/// `IFR`/`IER` interrupt aggregation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Via6522 {
    /// Output Register A.
    pub ora: u8,
    /// Output Register B.
    pub orb: u8,
    /// Input pins A.
    pub ina: u8,
    /// Input pins B.
    pub inb: u8,
    /// Data Direction Register A.
    pub ddra: u8,
    /// Data Direction Register B.
    pub ddrb: u8,
    /// Timer 1 counter.
    pub t1c: u16,
    /// Timer 1 latch.
    pub t1l: u16,
    /// Timer 1 active (armed for interrupt).
    pub t1_active: bool,
    /// Timer 2 counter.
    pub t2c: u16,
    /// Timer 2 latch low byte.
    pub t2l_lo: u8,
    /// Timer 2 active (armed for interrupt).
    pub t2_active: bool,
    /// Shift Register.
    pub sr: u8,
    /// Auxiliary Control Register.
    pub acr: u8,
    /// Peripheral Control Register.
    pub pcr: u8,
    /// Interrupt Flag Register (bits 6..0; bit 7 synthesized on read).
    pub ifr: u8,
    /// Interrupt Enable Register (bits 6..0).
    pub ier: u8,
}

impl Default for Via6522 {
    fn default() -> Self {
        Self::new()
    }
}

impl Via6522 {
    /// IFR/IER bit for Timer 1 timeout.
    pub const IRQ_T1: u8 = 0x40;
    /// IFR/IER bit for Timer 2 timeout.
    pub const IRQ_T2: u8 = 0x20;

    /// Creates a freshly reset MOS 6522 VIA.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            ora: 0,
            orb: 0,
            ina: 0xFF,
            inb: 0xFF,
            ddra: 0,
            ddrb: 0,
            t1c: 0xFFFF,
            t1l: 0xFFFF,
            t1_active: false,
            t2c: 0xFFFF,
            t2l_lo: 0xFF,
            t2_active: false,
            sr: 0,
            acr: 0,
            pcr: 0,
            ifr: 0,
            ier: 0,
        }
    }

    /// Resets VIA registers to power-on state.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Returns `true` when any enabled VIA interrupt flag is pending.
    #[inline]
    #[must_use]
    pub const fn irq(&self) -> bool {
        (self.ifr & self.ier & 0x7F) != 0
    }

    /// Returns the effective Port B output byte (`(orb & ddrb) | (!ddrb)`).
    #[inline]
    #[must_use]
    pub const fn port_b_out(&self) -> u8 {
        (self.orb & self.ddrb) | !self.ddrb
    }

    /// Reads one of the 16 VIA registers (`offset & 0x0F`).
    pub fn read(&mut self, offset: u8) -> u8 {
        match offset & 0x0F {
            0x00 => {
                self.ifr &= !0x18;
                (self.orb & self.ddrb) | (self.inb & !self.ddrb)
            }
            0x01 => {
                self.ifr &= !0x03;
                (self.ora & self.ddra) | (self.ina & !self.ddra)
            }
            0x02 => self.ddrb,
            0x03 => self.ddra,
            0x04 => {
                self.ifr &= !Self::IRQ_T1;
                self.t1c as u8
            }
            0x05 => (self.t1c >> 8) as u8,
            0x06 => self.t1l as u8,
            0x07 => (self.t1l >> 8) as u8,
            0x08 => {
                self.ifr &= !Self::IRQ_T2;
                self.t2c as u8
            }
            0x09 => (self.t2c >> 8) as u8,
            0x0A => {
                self.ifr &= !0x04;
                self.sr
            }
            0x0B => self.acr,
            0x0C => self.pcr,
            0x0D => {
                let pending = if self.irq() { 0x80 } else { 0 };
                (self.ifr & 0x7F) | pending
            }
            0x0E => (self.ier & 0x7F) | 0x80,
            0x0F => (self.ora & self.ddra) | (self.ina & !self.ddra),
            _ => 0,
        }
    }

    /// Writes one of the 16 VIA registers (`offset & 0x0F`). Returns `true` if Port B changed.
    pub fn write(&mut self, offset: u8, val: u8) -> bool {
        match offset & 0x0F {
            0x00 => {
                self.ifr &= !0x18;
                self.orb = val;
                true
            }
            0x01 => {
                self.ifr &= !0x03;
                self.ora = val;
                false
            }
            0x02 => {
                self.ddrb = val;
                true
            }
            0x03 => {
                self.ddra = val;
                false
            }
            0x04 | 0x06 => {
                self.t1l = (self.t1l & 0xFF00) | u16::from(val);
                false
            }
            0x05 => {
                self.t1l = (self.t1l & 0x00FF) | (u16::from(val) << 8);
                self.t1c = self.t1l;
                self.t1_active = true;
                self.ifr &= !Self::IRQ_T1;
                false
            }
            0x07 => {
                self.t1l = (self.t1l & 0x00FF) | (u16::from(val) << 8);
                self.ifr &= !Self::IRQ_T1;
                false
            }
            0x08 => {
                self.t2l_lo = val;
                false
            }
            0x09 => {
                self.t2c = u16::from(self.t2l_lo) | (u16::from(val) << 8);
                self.t2_active = true;
                self.ifr &= !Self::IRQ_T2;
                false
            }
            0x0A => {
                self.ifr &= !0x04;
                self.sr = val;
                false
            }
            0x0B => {
                self.acr = val;
                false
            }
            0x0C => {
                self.pcr = val;
                false
            }
            0x0D => {
                self.ifr &= !(val & 0x7F);
                false
            }
            0x0E => {
                if (val & 0x80) != 0 {
                    self.ier |= val & 0x7F;
                } else {
                    self.ier &= !(val & 0x7F);
                }
                false
            }
            0x0F => {
                self.ora = val;
                false
            }
            _ => false,
        }
    }

    /// Advances VIA timers by `cycles` PHI2 clock cycles.
    pub fn step(&mut self, cycles: u32) {
        if cycles == 0 {
            return;
        }
        // Timer 1
        let c1 = u32::from(self.t1c);
        if cycles > c1 {
            if self.t1_active {
                self.ifr |= Self::IRQ_T1;
            }
            if (self.acr & 0x40) != 0 {
                // Free-run continuous reload mode.
                let reload = u32::from(self.t1l) + 2;
                let rem = (cycles - c1 - 1) % reload.max(1);
                self.t1c = self.t1l.wrapping_sub(rem as u16);
            } else {
                // One-shot mode: counter continues wrapping without re-raising IRQ.
                self.t1_active = false;
                self.t1c = self.t1c.wrapping_sub(cycles as u16);
            }
        } else {
            self.t1c = self.t1c.wrapping_sub(cycles as u16);
        }

        // Timer 2 (when clocked by PHI2, ACR bit 5 == 0)
        if (self.acr & 0x20) == 0 {
            let c2 = u32::from(self.t2c);
            if cycles > c2 && self.t2_active {
                self.ifr |= Self::IRQ_T2;
                self.t2_active = false;
            }
            self.t2c = self.t2c.wrapping_sub(cycles as u16);
        }
    }
}

impl Stateful for Via6522 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"V622", 1, |io, _| {
            self.ora.state(io);
            self.orb.state(io);
            self.ina.state(io);
            self.inb.state(io);
            self.ddra.state(io);
            self.ddrb.state(io);
            self.t1c.state(io);
            self.t1l.state(io);
            self.t1_active.state(io);
            self.t2c.state(io);
            self.t2l_lo.state(io);
            self.t2_active.state(io);
            self.sr.state(io);
            self.acr.state(io);
            self.pcr.state(io);
            self.ifr.state(io);
            self.ier.state(io);
        });
    }
}

/// Signetics/Philips MC68681 Dual UART / 16-bit Counter-Timer (used on Taito F3 `taito_en`).
///
/// Implements the 16 register offsets (`0x00..=0x0F`), ACR timer clock prescaler, 16-bit
/// `CTUR`/`CTLR` counter-timer with start/stop strobes (`0x0E`/`0x0F`), `IMR`/`ISR` interrupt
/// status and vector register `IVR`, and general-purpose output port `OPR`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mc68681 {
    /// Auxiliary Control Register (`0x04` write).
    pub acr: u8,
    /// Interrupt Status Register (`0x05` read).
    pub isr: u8,
    /// Interrupt Mask Register (`0x05` write).
    pub imr: u8,
    /// Counter/Timer preload (`CTUR << 8 | CTLR`).
    pub ct_preload: u16,
    /// Counter/Timer running countdown value.
    pub ct_value: u16,
    /// Fractional prescaler accumulator in input clocks.
    pub ct_accum: u32,
    /// `true` while the counter/timer is running.
    pub ct_running: bool,
    /// Interrupt Vector Register (`0x0C`).
    pub ivr: u8,
    /// Output Port Configuration Register (`0x0D` write).
    pub opcr: u8,
    /// Output Port Register (set via `0x0E`, reset via `0x0F`).
    pub opr: u8,
    /// Input Port level (`IP0..IP5`).
    pub ip: u8,
    /// Mode registers for channels A and B (`MR1`/`MR2`).
    pub mr: [[u8; 2]; 2],
    /// Mode register pointer index per channel (`0` or `1`).
    pub mr_ptr: [u8; 2],
}

impl Default for Mc68681 {
    fn default() -> Self {
        Self::new()
    }
}

impl Mc68681 {
    /// ISR/IMR bit 3: Counter/Timer Ready interrupt.
    pub const IRQ_COUNTER: u8 = 0x08;

    /// Creates a freshly reset MC68681 DUART.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            acr: 0,
            isr: 0,
            imr: 0,
            ct_preload: 0xFFFF,
            ct_value: 0xFFFF,
            ct_accum: 0,
            ct_running: false,
            ivr: 0x0F,
            opcr: 0,
            opr: 0,
            ip: 0xFF,
            mr: [[0; 2]; 2],
            mr_ptr: [0; 2],
        }
    }

    /// Resets the DUART to power-on state.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Returns `true` when any unmasked DUART interrupt is asserted.
    #[inline]
    #[must_use]
    pub const fn irq(&self) -> bool {
        (self.isr & self.imr) != 0
    }

    /// Reads one of the 16 DUART registers (`offset & 0x0F`).
    pub fn read(&mut self, offset: u8) -> u8 {
        match offset & 0x0F {
            0x00 => {
                let v = self.mr[0][usize::from(self.mr_ptr[0] & 1)];
                self.mr_ptr[0] = 1;
                v
            }
            0x01 | 0x09 => 0x0C, // SRA / SRB: TxRDY + TxEMT always ready
            0x03 | 0x0B => 0x00, // RHR A/B
            0x04 => 0x00,        // IPCR
            0x05 => self.isr,
            0x06 => (self.ct_value >> 8) as u8,
            0x07 => self.ct_value as u8,
            0x08 => {
                let v = self.mr[1][usize::from(self.mr_ptr[1] & 1)];
                self.mr_ptr[1] = 1;
                v
            }
            0x0C => self.ivr,
            0x0D => self.ip,
            0x0E => {
                // Start Counter command.
                self.ct_running = true;
                self.ct_value = self.ct_preload;
                self.ct_accum = 0;
                0xFF
            }
            0x0F => {
                // Stop Counter command: clears Counter Ready bit in ISR.
                self.isr &= !Self::IRQ_COUNTER;
                if (self.acr & 0x40) == 0 {
                    // Counter mode stops; Timer mode keeps running and only clears ISR.
                    self.ct_running = false;
                }
                0xFF
            }
            _ => 0xFF,
        }
    }

    /// Writes one of the 16 DUART registers (`offset & 0x0F`).
    pub fn write(&mut self, offset: u8, val: u8) {
        match offset & 0x0F {
            0x00 => {
                self.mr[0][usize::from(self.mr_ptr[0] & 1)] = val;
                self.mr_ptr[0] = 1;
            }
            0x02 => {
                if ((val >> 4) & 0x07) == 1 {
                    self.mr_ptr[0] = 0;
                }
            }
            0x04 => self.acr = val,
            0x05 => self.imr = val,
            0x06 => self.ct_preload = (self.ct_preload & 0x00FF) | (u16::from(val) << 8),
            0x07 => self.ct_preload = (self.ct_preload & 0xFF00) | u16::from(val),
            0x08 => {
                self.mr[1][usize::from(self.mr_ptr[1] & 1)] = val;
                self.mr_ptr[1] = 1;
            }
            0x0A => {
                if ((val >> 4) & 0x07) == 1 {
                    self.mr_ptr[1] = 0;
                }
            }
            0x0C => self.ivr = val,
            0x0D => self.opcr = val,
            0x0E => self.opr |= val,
            0x0F => self.opr &= !val,
            _ => {}
        }
    }

    /// Advances the MC68681 counter/timer by `clocks` ticks of its X1 crystal input.
    ///
    /// On Taito F3 (`taito_en`), X1 is `3.6864 MHz` (or `16 MHz / 4` depending on board)
    /// and `ACR` bits `6..4` select the mode and prescaler (`110` = Timer X1/1, `111` = Timer X1/16,
    /// `011` = Counter X1/16).
    pub fn step(&mut self, clocks: u32) {
        if clocks == 0 {
            return;
        }
        let mode = (self.acr >> 4) & 0x07;
        // Timer mode (bits 6 == 1) runs continuously; Counter mode runs only after start strobe.
        let is_timer = (mode & 0x04) != 0;
        if !is_timer && !self.ct_running {
            return;
        }
        // On Taito F3 (taito_en), X1 is 4.0 MHz and IP2 is 1.0 MHz (X1 / 4).
        // ACR bits 6..4:
        //   000 / 100 = external IP2 (X1 / 4)
        //   101       = external IP2 / 16 (X1 / 64)
        //   011 / 111 = X1 / 16
        //   110       = X1 / 1
        let divider: u32 = match mode {
            0x00 | 0x04 => 4,
            0x05 => 64,
            0x03 | 0x07 => 16,
            0x06 => 1,
            _ => 16,
        };
        // In Timer mode, MC68681 generates a square wave whose half-period is `preload`,
        // raising ISR bit 3 every `2 * preload` ticks (full period).
        let period_ticks = u32::from(self.ct_preload).max(1) * if is_timer { 2 } else { 1 };
        let total = self.ct_accum + clocks;
        let ticks = total / divider;
        self.ct_accum = total % divider;
        if ticks == 0 {
            return;
        }
        let cur = u32::from(self.ct_value).max(1);
        if ticks >= cur {
            self.isr |= Self::IRQ_COUNTER;
            let rem = (ticks - cur) % period_ticks;
            self.ct_value = (period_ticks - rem) as u16;
        } else {
            self.ct_value = (cur - ticks) as u16;
        }
    }
}

impl Stateful for Mc68681 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"6868", 1, |io, _| {
            self.acr.state(io);
            self.isr.state(io);
            self.imr.state(io);
            self.ct_preload.state(io);
            self.ct_value.state(io);
            self.ct_accum.state(io);
            self.ct_running.state(io);
            self.ivr.state(io);
            self.opcr.state(io);
            self.opr.state(io);
            self.ip.state(io);
            for ch in &mut self.mr {
                ch.state(io);
            }
            self.mr_ptr.state(io);
        });
    }
}

/// STMicroelectronics M48T02 2 KiB battery-backed NVRAM + deterministic BCD clock
/// (used on Incredible Technologies tournament boards).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct M48t02 {
    /// 2 KiB battery-backed memory (`0x000..=0x7FF`, clock registers at `0x7F8..=0x7FF`).
    pub ram: [u8; 0x800],
    /// Monotonic frame counter used to derive deterministic BCD time without host clock jitter.
    pub frame_ticks: u64,
}

impl Default for M48t02 {
    fn default() -> Self {
        Self::new()
    }
}

impl M48t02 {
    /// Creates a zero-initialized M48T02 NVRAM with a fixed deterministic epoch (1998-01-01 12:00:00).
    #[must_use]
    pub fn new() -> Self {
        let mut s = Self { ram: [0; 0x800], frame_ticks: 0 };
        s.sync_clock_regs();
        s
    }

    /// Advances the deterministic timekeeper by one ~60 Hz video frame.
    pub fn tick_frame(&mut self) {
        self.frame_ticks = self.frame_ticks.wrapping_add(1);
        if (self.ram[0x7F8] & 0xC0) == 0 {
            self.sync_clock_regs();
        }
    }

    fn sync_clock_regs(&mut self) {
        let total_secs = self.frame_ticks / 60;
        let sec = (total_secs % 60) as u8;
        let min = ((total_secs / 60) % 60) as u8;
        let hour = ((12 + total_secs / 3600) % 24) as u8;
        let bcd = |v: u8| ((v / 10) << 4) | (v % 10);
        self.ram[0x7F9] = bcd(sec);
        self.ram[0x7FA] = bcd(min);
        self.ram[0x7FB] = bcd(hour);
        self.ram[0x7FC] = 0x05; // Thursday
        self.ram[0x7FD] = 0x01; // 1st
        self.ram[0x7FE] = 0x01; // January
        self.ram[0x7FF] = 0x98; // 1998
    }

    /// Reads one byte from `0x000..=0x7FF`.
    #[inline]
    #[must_use]
    pub fn read(&self, addr: usize) -> u8 {
        self.ram[addr & 0x7FF]
    }

    /// Writes one byte to `0x000..=0x7FF`.
    #[inline]
    pub fn write(&mut self, addr: usize, val: u8) {
        self.ram[addr & 0x7FF] = val;
    }
}

impl Stateful for M48t02 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"48T2", 1, |io, _| {
            io.bytes(&mut self.ram);
            self.frame_ticks.state(io);
        });
    }
}

/// Runs an MC68020 until `until`, as [`forge_m68020::Cpu::run`] does, writing a line before each
/// instruction while `cabemu-dev --trace` is active for the CPU that MAME tags `tag`:
/// `PC SR D0-D7 A0-A7 cycles` (hexadecimal but the cycles; A7 is the active stack pointer).
pub fn run_m68020_traced<B: forge_m68020::Bus>(
    tag: &str,
    cpu: &mut forge_m68020::Cpu,
    bus: &mut B,
    until: u64,
) {
    if !cab_board::trace::active_for(tag) {
        cpu.run(bus, until);
        return;
    }
    let mut lines = String::new();
    while cpu.cycles() < until {
        use std::fmt::Write as _;
        if !cpu.stopped {
            let _ = write!(lines, "{:08X} {:04X}", cpu.pc, cpu.sr);
            let at = cpu.cycles();
            let pc = cpu.pc & cpu.addr_mask();
            let (w0, w1, w2) = (
                bus.fetch_u16(pc, at),
                bus.fetch_u16(pc.wrapping_add(2), at),
                bus.fetch_u16(pc.wrapping_add(4), at),
            );
            let _ = write!(lines, " [{w0:04X} {w1:04X} {w2:04X}]");
            for r in cpu.d {
                let _ = write!(lines, " {r:08X}");
            }
            for r in 0..8 {
                let _ = write!(lines, " {:08X}", cpu.a(r));
            }
            let _ = writeln!(lines, " {}", cpu.cycles());
        }
        cpu.step(bus);
    }
    cab_board::trace::write_lines(&lines);
}
