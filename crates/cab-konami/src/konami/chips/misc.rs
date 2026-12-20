//! Miscellaneous Konami custom support ASICs:
//! - [`K007452`]: 8x8 multiplier and 16/16 divider (`contra`, `combatsc`, `flkatck`, `wecleman`)
//! - [`K051733`]: 16-bit divider, sqrt, LFSR, octant collision, and NMI timer (`bladestl`, `chqflag`, `fastlane`, `labyrunr`, `mainevt`)
//! - [`K054000`]: 24-bit AABB hitbox collision chip (`vendetta`, `moo`, `mystwarr`, `lethal`, `thunderx`)
//! - [`K053252`]: CCU CRT timing and IRQ/acknowledge controller (`vendetta`, `rollerg`, `hexion`, `moo`, `mystwarr`, `xexex`, `dbz`)
//! - [`K054321`]: Main-to-sound 3-latch communication and digital volume control (`xmen`, `moo`, `mystwarr`, `xexex`, `gijoe`, `lethal`)
//! - [`K053251`]: 5-input priority encoder and palette bank selector (`tmnt2`, `simpsons`, `xmen`, `vendetta`, `parodius`, `asterix`, `gijoe`, `dbz`, `surpratk`)
//! - [`K055555`]: 8-input priority encoder and palette/shadow/brightness selector (`mystwarr`, `bishi`)
//! - [`K054338`]: Final color combiner, backdrop gradient, 3-preset shadow/highlight, and alpha mixer (`mystwarr`, `bishi`)
//!
//! Hardware register behavior is derived from audited MAME `mame0289` sources
//! (`BSD-3-Clause`, and `LGPL-2.1+` for `k053252.cpp`).

use forge_state::{StateIo, Stateful};

use super::KonamiPalette;

// ---------------------------------------------------------------------------
// K007452: Hardware multiplier / divider
// ---------------------------------------------------------------------------

/// Konami `007452` 8x8 multiplier and 16/16 divider.
#[derive(Clone, Debug, Default)]
pub struct K007452 {
    regs: [u8; 6],
    mul_result: u16,
    div_quotient: u16,
    div_remainder: u16,
}

impl K007452 {
    /// Creates a reset `K007452`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Resets all registers.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Reads register `offset & 7`.
    #[must_use]
    pub fn read(&self, offset: usize) -> u8 {
        match offset & 7 {
            0 => (self.mul_result & 0xFF) as u8,
            1 => (self.mul_result >> 8) as u8,
            2 => (self.div_remainder & 0xFF) as u8,
            3 => (self.div_remainder >> 8) as u8,
            4 => (self.div_quotient & 0xFF) as u8,
            5 => (self.div_quotient >> 8) as u8,
            _ => 0,
        }
    }

    /// Writes register `offset & 7`.
    pub fn write(&mut self, offset: usize, data: u8) {
        let idx = offset & 7;
        if idx < 6 {
            self.regs[idx] = data;
        }
        if idx == 1 {
            self.mul_result = u16::from(self.regs[0]) * u16::from(self.regs[1]);
        } else if idx == 5 {
            let dividend = (u16::from(self.regs[4]) << 8) | u16::from(self.regs[5]);
            let divisor = (u16::from(self.regs[2]) << 8) | u16::from(self.regs[3]);
            self.div_quotient = dividend.checked_div(divisor).unwrap_or(0xFFFF);
            self.div_remainder = dividend.checked_rem(divisor).unwrap_or(0);
        }
    }
}

impl Stateful for K007452 {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.regs);
        self.mul_result.state(io);
        self.div_quotient.state(io);
        self.div_remainder.state(io);
    }
}

// ---------------------------------------------------------------------------
// K051733: Protection / math / LFSR / octant collision / NMI timer
// ---------------------------------------------------------------------------

/// Konami `051733` arithmetic, LFSR, octant collision, and NMI timer ASIC.
#[derive(Clone, Debug)]
pub struct K051733 {
    ram: [u8; 0x20],
    lfsr: u32,
    nmi_clock: bool,
    nmi_timer: u16,
}

impl Default for K051733 {
    fn default() -> Self {
        Self::new()
    }
}

impl K051733 {
    /// Creates a reset `K051733`.
    #[must_use]
    pub fn new() -> Self {
        Self { ram: [0; 0x20], lfsr: 0xFF, nmi_clock: false, nmi_timer: 0 }
    }

    /// Resets internal registers and seeds the LFSR to `0xFF`.
    pub fn reset(&mut self) {
        self.ram = [0; 0x20];
        self.lfsr = 0xFF;
        self.nmi_clock = false;
        self.nmi_timer = 0;
    }

    fn clock_lfsr(&mut self) {
        let fb = ((self.lfsr >> 1) ^ (self.lfsr >> 8) ^ (self.lfsr >> 12)) & 1;
        self.lfsr = (self.lfsr << 1) | fb;
    }

    fn isqrt_even(op: u32) -> u32 {
        if op == 0 {
            return 0;
        }
        ((op as f64).sqrt() as u32) & !1
    }

    /// Reads register `offset & 7`, advancing the internal LFSR.
    pub fn read(&mut self, offset: usize) -> u8 {
        let lfsr_out = (self.lfsr & 0xFF) as u8;
        self.clock_lfsr();

        let op1 = i16::from_be_bytes([self.ram[0x00], self.ram[0x01]]);
        let op2 = i16::from_be_bytes([self.ram[0x02], self.ram[0x03]]);
        let op3 = u32::from(u16::from_be_bytes([self.ram[0x04], self.ram[0x05]]));

        match offset & 7 {
            0x00 => {
                if op2 != 0 {
                    ((op1.wrapping_div(op2)) >> 8) as u8
                } else {
                    0
                }
            }
            0x01 => {
                if op2 != 0 {
                    (op1.wrapping_div(op2) & 0xFF) as u8
                } else {
                    0
                }
            }
            0x02 => {
                if op2 != 0 {
                    ((op1.wrapping_rem(op2)) >> 8) as u8
                } else {
                    (op1 >> 8) as u8
                }
            }
            0x03 => {
                if op2 != 0 {
                    (op1.wrapping_rem(op2) & 0xFF) as u8
                } else {
                    (op1 & 0xFF) as u8
                }
            }
            0x04 => ((Self::isqrt_even(op3 << 16)) >> 8) as u8,
            0x05 => (Self::isqrt_even(op3 << 16) & 0xFF) as u8,
            0x06 => lfsr_out,
            0x07 => {
                let rad = i32::from(u16::from_be_bytes([self.ram[0x06], self.ram[0x07]]));
                let y1 = i32::from(u16::from_be_bytes([self.ram[0x08], self.ram[0x09]]));
                let x1 = i32::from(u16::from_be_bytes([self.ram[0x0A], self.ram[0x0B]]));
                let y2 = i32::from(u16::from_be_bytes([self.ram[0x0C], self.ram[0x0D]]));
                let x2 = i32::from(u16::from_be_bytes([self.ram[0x0E], self.ram[0x0F]]));
                let dx = x2 - x1;
                let dy = y2 - y1;
                if dx.abs() > rad || dy.abs() > rad {
                    return 0xFF;
                }
                if dy <= 0 {
                    if dx <= 0 {
                        if dy >= dx { 0x00 } else { 0x06 }
                    } else if dy >= -dx {
                        0x04
                    } else {
                        0x07
                    }
                } else if dx <= 0 {
                    if dy > -dx { 0x02 } else { 0x01 }
                } else if dy > dx {
                    0x03
                } else {
                    0x05
                }
            }
            _ => 0,
        }
    }

    /// Writes register `offset & 0x1F`, advancing the internal LFSR.
    pub fn write(&mut self, offset: usize, data: u8) {
        self.ram[offset & 0x1F] = data;
        self.clock_lfsr();
    }

    /// Clocks the NMI divider input; returns `true` on the rising edge that fires an NMI pulse.
    pub fn clock_nmi(&mut self, state: bool) -> bool {
        let mut fired = false;
        if !self.nmi_clock && state {
            if self.nmi_timer == 0 {
                if (self.ram[0x12] & 1) != 0 {
                    fired = true;
                }
                self.nmi_timer = u16::from_be_bytes([self.ram[0x10], self.ram[0x11]]);
            } else {
                self.nmi_timer = self.nmi_timer.wrapping_sub(1);
            }
        }
        self.nmi_clock = state;
        fired
    }
}

impl Stateful for K051733 {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.ram);
        self.lfsr.state(io);
        self.nmi_clock.state(io);
        self.nmi_timer.state(io);
    }
}

// ---------------------------------------------------------------------------
// K054000: Hitbox / AABB collision protection chip
// ---------------------------------------------------------------------------

/// Konami `054000` 24-bit AABB hitbox collision detector.
#[derive(Clone, Debug)]
pub struct K054000 {
    raw_acx: [u8; 4],
    raw_acy: [u8; 4],
    raw_bcx: [u8; 3],
    raw_bcy: [u8; 3],
    acx: i32,
    acy: i32,
    aax: u8,
    aay: u8,
    bcx: i32,
    bcy: i32,
    bax: u8,
    bay: u8,
}

impl Default for K054000 {
    fn default() -> Self {
        Self::new()
    }
}

impl K054000 {
    /// Creates a reset `K054000`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            raw_acx: [0; 4],
            raw_acy: [0; 4],
            raw_bcx: [0; 3],
            raw_bcy: [0; 3],
            acx: 0,
            acy: 0,
            aax: 1,
            aay: 1,
            bcx: 0,
            bcy: 0,
            bax: 1,
            bay: 1,
        }
    }

    /// Resets all hitbox coordinates and semiaxes.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    fn convert_delta(buf: &[u8; 4]) -> i32 {
        let mut res = (i32::from(buf[0]) << 16) | (i32::from(buf[1]) << 8) | i32::from(buf[2]);
        if (buf[3] & 0x80) != 0 {
            res -= 0x100 - i32::from(buf[3]);
        } else {
            res += i32::from(buf[3]);
        }
        res
    }

    fn convert_plain(buf: &[u8; 3]) -> i32 {
        (i32::from(buf[0]) << 16) | (i32::from(buf[1]) << 8) | i32::from(buf[2])
    }

    fn axis_check(ac: i32, bc: i32, aa: u8, ba: u8) -> u8 {
        let mut res = 0u8;
        let sub = ac.wrapping_sub(bc);
        if sub > 511 || sub <= -1024 {
            res |= 1;
        }
        if ((sub.unsigned_abs()) & 0x1FF) > ((u32::from(aa) + u32::from(ba)) & 0x1FF) {
            res |= 1;
        }
        res
    }

    /// Reads register `offset` (`0x18` returns `0` on collision, `1` on no collision).
    #[must_use]
    pub fn read(&self, offset: usize) -> u8 {
        if (offset & 0x1F) == 0x18 {
            Self::axis_check(self.acx, self.bcx, self.aax, self.bax)
                | Self::axis_check(self.acy, self.bcy, self.aay, self.bay)
        } else {
            0
        }
    }

    /// Writes register `offset & 0x1F`.
    pub fn write(&mut self, offset: usize, data: u8) {
        match offset & 0x1F {
            0x01..=0x04 => {
                self.raw_acx[(offset & 0x1F) - 1] = data;
                self.acx = Self::convert_delta(&self.raw_acx);
            }
            0x06 => self.aax = data,
            0x07 => self.aay = data,
            0x09..=0x0C => {
                self.raw_acy[(offset & 0x1F) - 9] = data;
                self.acy = Self::convert_delta(&self.raw_acy);
            }
            0x0E => self.bax = data,
            0x0F => self.bay = data,
            0x11..=0x13 => {
                self.raw_bcy[(offset & 0x1F) - 0x11] = data;
                self.bcy = Self::convert_plain(&self.raw_bcy);
            }
            0x15..=0x17 => {
                self.raw_bcx[(offset & 0x1F) - 0x15] = data;
                self.bcx = Self::convert_plain(&self.raw_bcx);
            }
            _ => {}
        }
    }
}

impl Stateful for K054000 {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.raw_acx);
        io.bytes(&mut self.raw_acy);
        io.bytes(&mut self.raw_bcx);
        io.bytes(&mut self.raw_bcy);
        self.acx.state(io);
        self.acy.state(io);
        self.aax.state(io);
        self.aay.state(io);
        self.bcx.state(io);
        self.bcy.state(io);
        self.bax.state(io);
        self.bay.state(io);
    }
}

// ---------------------------------------------------------------------------
// K053252: CCU Timing and Interrupt Controller
// ---------------------------------------------------------------------------

/// Konami `053252` CCU timing, V-counter readback, and interrupt enable/ack controller.
#[derive(Clone, Debug)]
pub struct K053252 {
    /// 16 8-bit registers (`0x00..=0x0F`).
    pub regs: [u8; 16],
    /// Total horizontal count (`HC + 1`).
    pub hc: u16,
    /// Total vertical count (`VC + 1`).
    pub vc: u16,
    /// `INT1` enabled flag (reg `0x06` non-zero).
    pub int1_en: bool,
    /// `INT2` enabled flag (reg `0x07` non-zero).
    pub int2_en: bool,
    /// Pending `INT1` acknowledge edge (set when reg `0x0E` written).
    pub int1_acked: bool,
    /// Pending `INT2` acknowledge edge (set when reg `0x0F` written).
    pub int2_acked: bool,
    /// `INT-TIME` register (`0x0D`).
    pub int_time: u8,
}

impl Default for K053252 {
    fn default() -> Self {
        Self::new()
    }
}

impl K053252 {
    /// Creates a reset `K053252`.
    #[must_use]
    pub fn new() -> Self {
        let mut regs = [0u8; 16];
        regs[0x08] = 1;
        Self {
            regs,
            hc: 0,
            vc: 256,
            int1_en: false,
            int2_en: false,
            int1_acked: false,
            int2_acked: false,
            int_time: 0,
        }
    }

    /// Resets the CCU.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Reads register `offset & 0x0F` with current scanline `vpos`.
    #[must_use]
    pub fn read(&self, offset: usize, vpos: i32) -> u8 {
        match offset & 0x0F {
            0x0E => (((vpos - i32::from(self.vc)) >> 8) & 1) as u8,
            0x0F => ((vpos - i32::from(self.vc)) & 0xFF) as u8,
            idx => self.regs[idx],
        }
    }

    /// Writes register `offset & 0x0F`.
    pub fn write(&mut self, offset: usize, data: u8) {
        let idx = offset & 0x0F;
        self.regs[idx] = data;
        match idx {
            0x00 | 0x01 => {
                self.hc = (u16::from_be_bytes([self.regs[0], self.regs[1]]) & 0x03FF) + 1;
            }
            0x06 => self.int1_en = data != 0,
            0x07 => self.int2_en = data != 0,
            0x08 | 0x09 => {
                self.vc = (u16::from_be_bytes([self.regs[8], self.regs[9]]) & 0x01FF) + 1;
            }
            0x0D => self.int_time = data,
            0x0E => self.int1_acked = true,
            0x0F => self.int2_acked = true,
            _ => {}
        }
    }

    /// Consumes and returns whether `INT1` was acknowledged.
    pub fn take_int1_ack(&mut self) -> bool {
        let v = self.int1_acked;
        self.int1_acked = false;
        v
    }

    /// Consumes and returns whether `INT2` was acknowledged.
    pub fn take_int2_ack(&mut self) -> bool {
        let v = self.int2_acked;
        self.int2_acked = false;
        v
    }
}

impl Stateful for K053252 {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.regs);
        self.hc.state(io);
        self.vc.state(io);
        self.int1_en.state(io);
        self.int2_en.state(io);
        self.int1_acked.state(io);
        self.int2_acked.state(io);
        self.int_time.state(io);
    }
}

// ---------------------------------------------------------------------------
// K054321: Main-to-Sound 3-latch communication + volume controller
// ---------------------------------------------------------------------------

/// Konami `054321` main-to-sound communication latches and digital volume control.
#[derive(Clone, Debug)]
pub struct K054321 {
    /// Three 8-bit latches: `[0..=1]` main->sound, `[2]` sound->main.
    pub latches: [u8; 3],
    /// Digital volume step (`0..=64`, nominal `40`).
    pub volume: u8,
    /// Speaker channel enable mask (`bit 1` = left, `bit 0` = right).
    pub active: u8,
}

impl Default for K054321 {
    fn default() -> Self {
        Self::new()
    }
}

impl K054321 {
    /// Creates a reset `K054321`.
    #[must_use]
    pub fn new() -> Self {
        Self { latches: [0; 3], volume: 40, active: 3 }
    }

    /// Resets latches and volume.
    pub fn reset(&mut self) {
        self.latches = [0; 3];
        self.volume = 0;
        self.active = 0;
    }

    /// Main-CPU register read (`offset`: `0x08` busy, `0x0A` sound->main latch).
    #[must_use]
    pub fn main_read(&self, offset: usize) -> u8 {
        match offset & 0x0F {
            0x08 => 0, // bit 0 = 0 (not busy)
            0x0A => self.latches[2],
            _ => 0,
        }
    }

    /// Main-CPU register write (`0x00` active, `0x02` vol reset, `0x03` vol up, `0x06`/`0x07` latches).
    pub fn main_write(&mut self, offset: usize, data: u8) {
        match offset & 0x0F {
            0x00 => self.active = data,
            0x02 => self.volume = 0,
            0x03 => {
                if data != 0 && self.volume < 64 {
                    self.volume += 1;
                }
            }
            0x06 => self.latches[0] = data,
            0x07 => self.latches[1] = data,
            _ => {}
        }
    }

    /// Sound-CPU register read (`0x02` latch 0, `0x03` latch 1).
    #[must_use]
    pub fn sound_read(&self, offset: usize) -> u8 {
        match offset & 0x03 {
            0x02 => self.latches[0],
            0x03 => self.latches[1],
            _ => 0,
        }
    }

    /// Sound-CPU register write (`0x00` sound->main latch 2).
    pub fn sound_write(&mut self, offset: usize, data: u8) {
        if (offset & 0x03) == 0 {
            self.latches[2] = data;
        }
    }

    /// Returns `(left_q8, right_q8)` volume gains (`256` = unity at nominal step `40`).
    #[must_use]
    pub fn stereo_gains_q8(&self) -> (i32, i32) {
        let vol = if self.volume == 0 && self.active == 0 {
            // Before sound init sets volume, fall back to muted only when active == 0.
            0
        } else {
            let f = 2.0_f32.powf((f32::from(self.volume) - 40.0) / 10.0);
            (f * 256.0).clamp(0.0, 2048.0) as i32
        };
        let l = if (self.active & 2) != 0 { vol } else { 0 };
        let r = if (self.active & 1) != 0 { vol } else { 0 };
        (l, r)
    }
}

impl Stateful for K054321 {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.latches);
        self.volume.state(io);
        self.active.state(io);
    }
}

// ---------------------------------------------------------------------------
// K053251: 5-channel Priority Encoder
// ---------------------------------------------------------------------------

/// Konami `053251` 5-channel priority encoder and palette bank selector.
#[derive(Clone, Debug, Default)]
pub struct K053251 {
    ram: [u8; 16],
    palette_index: [u8; 5],
}

impl K053251 {
    /// Channel 0 (`CI0`).
    pub const CI0: usize = 0;
    /// Channel 1 (`CI1`).
    pub const CI1: usize = 1;
    /// Channel 2 (`CI2`).
    pub const CI2: usize = 2;
    /// Channel 3 (`CI3`).
    pub const CI3: usize = 3;
    /// Channel 4 (`CI4`).
    pub const CI4: usize = 4;

    /// Creates a reset `K053251`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Resets all 16 registers.
    pub fn reset(&mut self) {
        self.ram = [0; 16];
        self.palette_index = [0; 5];
    }

    /// Writes register `offset & 0x0F`.
    pub fn write(&mut self, offset: usize, data: u8) {
        let idx = offset & 0x0F;
        self.ram[idx] = data & 0x3F;
        if idx == 9 || idx == 10 {
            self.recompute_indexes();
        }
    }

    /// Reads 6-bit priority register `ci & 0x0F` (lower numeric value = higher visual priority).
    #[inline]
    #[must_use]
    pub fn get_priority(&self, ci: usize) -> u8 {
        self.ram[ci & 0x0F]
    }

    /// Returns palette base index (`0..=112` in 16-color units) for channel `ci` (`0..=4`).
    #[inline]
    #[must_use]
    pub fn get_palette_index(&self, ci: usize) -> usize {
        usize::from(self.palette_index[ci.min(4)])
    }

    fn recompute_indexes(&mut self) {
        self.palette_index[0] = 32 * (self.ram[9] & 0x03);
        self.palette_index[1] = 32 * ((self.ram[9] >> 2) & 0x03);
        self.palette_index[2] = 32 * ((self.ram[9] >> 4) & 0x03);
        self.palette_index[3] = 16 * (self.ram[10] & 0x07);
        self.palette_index[4] = 16 * ((self.ram[10] >> 3) & 0x07);
    }
}

impl Stateful for K053251 {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.ram);
        if io.loading() {
            self.recompute_indexes();
        }
    }
}

// ---------------------------------------------------------------------------
// K055555: 8-channel Priority Encoder (Mystical Warriors / Bishi Bashi / GX)
// ---------------------------------------------------------------------------

/// Konami `055555` priority encoder register indices.
#[allow(missing_docs)]
pub mod k55 {
    pub const BGC_CBLK: usize = 0;
    pub const BGC_SET: usize = 1;
    pub const PRI_A_0: usize = 7;
    pub const PRI_A_1: usize = 8;
    pub const PRI_A_COL: usize = 9;
    pub const PRI_B_0: usize = 10;
    pub const PRI_B_1: usize = 11;
    pub const PRI_B_COL: usize = 12;
    pub const PRI_C: usize = 13;
    pub const PRI_D: usize = 14;
    pub const PRI_OBJ: usize = 15;
    pub const PRI_SUB1: usize = 16;
    pub const PRI_SUB2: usize = 17;
    pub const PRI_SUB3: usize = 18;
    pub const INPRI_OBJ: usize = 19;
    pub const INPRI_SUB1: usize = 20;
    pub const INPRI_SUB2: usize = 21;
    pub const INPRI_SUB3: usize = 22;
    pub const PALBASE_A: usize = 23;
    pub const PALBASE_B: usize = 24;
    pub const PALBASE_C: usize = 25;
    pub const PALBASE_D: usize = 26;
    pub const PALBASE_OBJ: usize = 27;
    pub const PALBASE_SUB1: usize = 28;
    pub const PALBASE_SUB2: usize = 29;
    pub const PALBASE_SUB3: usize = 30;
    pub const PALBASE_SUB2_ON: usize = 31;
    pub const PALBASE_SUB3_ON: usize = 32;
    pub const VINMIX: usize = 33;
    pub const VINMIX_ON: usize = 34;
    pub const OSINMIX: usize = 35;
    pub const OSINMIX_ON: usize = 36;
    pub const SHD_PRI1: usize = 37;
    pub const SHD_PRI2: usize = 38;
    pub const SHD_PRI3: usize = 39;
    pub const SHD_ON: usize = 40;
    pub const SHD_PRI_SEL: usize = 41;
    pub const VBRI: usize = 42;
    pub const OSINBRI: usize = 43;
    pub const OSINBRI_ON: usize = 44;
    pub const INPUT_ENABLES: usize = 45;
}

/// Konami `055555` 48-register priority encoder.
#[derive(Clone, Debug)]
pub struct K055555 {
    /// 48 8-bit configuration registers.
    pub regs: [u8; 48],
}

impl Default for K055555 {
    fn default() -> Self {
        Self::new()
    }
}

impl K055555 {
    /// Creates a zeroed `K055555`.
    #[must_use]
    pub fn new() -> Self {
        Self { regs: [0; 48] }
    }

    /// Resets all 48 registers.
    pub fn reset(&mut self) {
        self.regs = [0; 48];
    }

    /// Writes register `regnum` (`0..48`).
    #[inline]
    pub fn write_reg(&mut self, regnum: usize, val: u8) {
        if regnum < 48 {
            self.regs[regnum] = val;
        }
    }

    /// Handles a 16-bit M68000 write (byte lane decoded from `mem_mask`).
    #[inline]
    pub fn write_word(&mut self, offset: usize, data: u16, mem_mask: u16) {
        let val = if mem_mask == 0x00FF { (data & 0xFF) as u8 } else { (data >> 8) as u8 };
        self.write_reg(offset, val);
    }

    /// Reads register `regnum`.
    #[inline]
    #[must_use]
    pub fn read_reg(&self, regnum: usize) -> u8 {
        self.regs.get(regnum).copied().unwrap_or(0)
    }

    /// Returns the palette index base for layer `idx` (`0..=7`: A, B, C, D, OBJ, SUB1, SUB2, SUB3).
    #[inline]
    #[must_use]
    pub fn palette_index(&self, idx: usize) -> usize {
        usize::from(self.read_reg(k55::PALBASE_A + idx))
    }
}

impl Stateful for K055555 {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.regs);
    }
}

// ---------------------------------------------------------------------------
// K054338: Color Combiner / Shadow / Highlight / Alpha Mixer
// ---------------------------------------------------------------------------

/// Konami `054338` final color combiner, backdrop generator, and shadow/alpha controller.
#[derive(Clone, Debug)]
pub struct K054338 {
    /// 32 16-bit registers (`0..32`).
    pub regs: [u16; 32],
    /// Invert alpha level flag (used on selected boards).
    pub alpha_inv: bool,
}

impl Default for K054338 {
    fn default() -> Self {
        Self::new()
    }
}

impl K054338 {
    /// Creates a reset `K054338`.
    #[must_use]
    pub fn new() -> Self {
        Self { regs: [0; 32], alpha_inv: false }
    }

    /// Resets all 32 registers.
    pub fn reset(&mut self) {
        self.regs = [0; 32];
    }

    /// Writes 16-bit register `offset` with `mem_mask`.
    #[inline]
    pub fn write_word(&mut self, offset: usize, data: u16, mem_mask: u16) {
        if let Some(slot) = self.regs.get_mut(offset) {
            *slot = (*slot & !mem_mask) | (data & mem_mask);
        }
    }

    /// Reads 16-bit register `offset`.
    #[inline]
    #[must_use]
    pub fn read_word(&self, offset: usize) -> u16 {
        self.regs.get(offset).copied().unwrap_or(0)
    }

    /// Returns the solid background color from registers `0` (`R`) and `1` (`G:B`) as RGBA8888.
    #[inline]
    #[must_use]
    pub fn solid_bg_rgba(&self) -> [u8; 4] {
        let r = (self.regs[0] & 0xFF) as u8;
        let g = (self.regs[1] >> 8) as u8;
        let b = (self.regs[1] & 0xFF) as u8;
        [r, g, b, 0xFF]
    }

    /// Updates a [`KonamiPalette`]'s 3 shadow/highlight RGB delta presets from registers `2..=10`.
    pub fn update_shadows(&self, palette: &mut KonamiPalette) {
        palette.multiplicative_shadow = false;
        for preset in 0..3 {
            for ch in 0..3 {
                let raw = (self.regs[2 + preset * 3 + ch] & 0x01FF) as i16;
                palette.shadow_rgb[preset][ch] = if raw >= 0x100 { raw - 0x200 } else { raw };
            }
        }
    }

    /// Returns `(alpha_8bit, additive)` for blend register index `pblend` (`1..=3`; `0` = opaque).
    #[must_use]
    pub fn alpha_params(&self, pblend: u8) -> (u8, bool) {
        if pblend == 0 {
            return (255, false);
        }
        let pb = (pblend & 3) as usize;
        let reg = self.regs[13 + ((pb >> 1) & 1)];
        let shift = (!pb & 1) * 8;
        let mixset = ((reg >> shift) & 0xFF) as u8;
        let mut lv = mixset & 0x1F;
        if self.alpha_inv {
            lv = 0x1F - lv;
        }
        let alpha = (lv << 3) | (lv >> 2);
        let additive = (mixset & 0x20) != 0;
        (alpha, additive)
    }
}

impl Stateful for K054338 {
    fn state(&mut self, io: &mut StateIo) {
        super::state_u16_slice(io, &mut self.regs);
        self.alpha_inv.state(io);
    }
}
