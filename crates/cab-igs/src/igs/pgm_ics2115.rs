//! Hardware-accurate ICS2115 WaveFront 32-voice wavetable synthesizer for IGS PGM.
//!
//! Clean-room Rust implementation matching audited MAME `mame0289`
//! (`src/devices/sound/ics2115.cpp`, `src/devices/sound/ics2115.h`, BSD-3-Clause):
//! - Correct 8-bit / 16-bit register byte lanes across Z80 I/O ports `0x8000..=0x8003`
//!   (low-byte Port 2 for timer presets/prescalers `0x40..=0x43`, IRQ enable `0x4A`,
//!   voice select `0x4F`, volume start/end `0x07..=0x08`; high-byte Port 3 for
//!   oscillator config/control/pan/saddr/active-osc/irqv);
//! - Hardware `osc_conf` bit layout (`ulaw`, `stop`, `8bit`, `loop`, `bidir`, `irq`,
//!   `invert`, `irq_pending`) and `osc_ctl` (`0x10`) key-on/key-off behavior;
//! - Hardware-measured 4096-entry logarithmic volume table, pan law, G.711 u-law
//!   decoding, 20.12 phase accumulator with 9-bit linear interpolation, and
//!   dual master-clock-scaled timers with read-to-clear IRQ status.
//! - `#![forbid(unsafe_code)]` and complete `forge-state` serialization (`PICS` v1).

#![forbid(unsafe_code)]

use forge_state::{StateIo, Stateful};

/// Standard ICS2115 master crystal clock on IGS PGM (`33.8688 MHz`).
pub const ICS2115_CLOCK_HZ: u64 = 33_868_800;

/// Number of wavetable oscillator voices.
pub const NUM_VOICES: usize = 32;

/// Hardware-measured 4096-entry logarithmic volume lookup table.
const VOLUME_TABLE: [u16; 4096] = {
    let mut table = [0u16; 4096];
    let mut i = 0usize;
    while i < 4096 {
        let exponent = (i >> 8) as u32;
        let mantissa = (i & 0xFF) as u32;
        table[i] = if exponent == 0 {
            (mantissa >> 7) as u16
        } else {
            ((((0x100 | mantissa) << (exponent - 1)) + 0xFF) >> 8) as u16
        };
        i += 1;
    }
    table
};

/// MIL-STD-188-113 / G.711 u-law decoding table (256 entries, 16-bit signed).
const ULAW_TABLE: [i16; 256] = {
    let mut lut = [0u16; 8];
    let lut_initial = 33u16 << 2;
    let mut j = 0usize;
    while j < 8 {
        lut[j] = (lut_initial << j) - lut_initial;
        j += 1;
    }
    let mut table = [0i16; 256];
    let mut i = 0usize;
    while i < 256 {
        let exponent = ((!i) >> 4) & 0x07;
        let mantissa = (!i) & 0x0F;
        let value = (lut[exponent] as i32) + ((mantissa as i32) << (exponent + 3));
        table[i] = if (i & 0x80) != 0 { -value as i16 } else { value as i16 };
        i += 1;
    }
    table
};

/// Hardware pan-law attenuation offsets (log2 table with `PAN_LEVEL = 16`).
const PAN_LAW: [i32; 256] = {
    let mut table = [0i32; 256];
    table[0] = 0xFFF;
    let mut i = 1usize;
    while i < 256 {
        let bit_width = (usize::BITS - i.leading_zeros()) as i32;
        table[i] = 16 - (bit_width - 1);
        i += 1;
    }
    table
};

/// Precomputed exponential volume increment fractions: `round(1024 * 2^(i/32))`.
const VOLINC_FRAC: [u32; 32] = [
    1024, 1046, 1069, 1093, 1117, 1141, 1166, 1192, 1218, 1244, 1272, 1299, 1328, 1357, 1387, 1417,
    1448, 1480, 1512, 1545, 1579, 1614, 1649, 1685, 1722, 1760, 1798, 1838, 1878, 1919, 1961, 2004,
];

/// Oscillator configuration (`0x00`) bit flags.
mod osc_conf {
    pub const ULAW: u8 = 0x01;
    pub const STOP: u8 = 0x02;
    pub const EIGHTBIT: u8 = 0x04;
    pub const LOOP: u8 = 0x08;
    pub const LOOP_BIDIR: u8 = 0x10;
    pub const IRQ: u8 = 0x20;
    pub const INVERT: u8 = 0x40;
    pub const IRQ_PENDING: u8 = 0x80;
}

/// Volume envelope control (`0x0D`) bit flags.
mod vol_ctrl {
    pub const DONE: u8 = 0x01;
    pub const STOP: u8 = 0x02;
    pub const LOOP: u8 = 0x08;
    pub const LOOP_BIDIR: u8 = 0x10;
    pub const IRQ: u8 = 0x20;
    pub const INVERT: u8 = 0x40;
    pub const IRQ_PENDING: u8 = 0x80;
}

/// Per-voice wavetable and volume envelope state.
#[derive(Clone, Debug)]
struct Voice {
    osc_left: i32,
    osc_acc: u32,
    osc_start: u32,
    osc_end: u32,
    osc_fc: u16,
    osc_ctl: u8,
    osc_saddr: u8,
    osc_conf: u8,

    vol_left: i32,
    vol_add: i32,
    vol_start: i32,
    vol_end: i32,
    vol_acc: i32,
    vol_regacc: u16,
    vol_incr: u8,
    vol_pan: u8,
    vol_mode: u8,
    vol_ctrl: u8,

    state_on: bool,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            osc_left: 0,
            osc_acc: 0,
            osc_start: 0,
            osc_end: 0,
            osc_fc: 0,
            osc_ctl: 0,
            osc_saddr: 0,
            osc_conf: osc_conf::STOP,
            vol_left: 0,
            vol_add: 0,
            vol_start: 0,
            vol_end: 0,
            vol_acc: 0,
            vol_regacc: 0,
            vol_incr: 0,
            vol_pan: 0x7F,
            vol_mode: 0,
            vol_ctrl: vol_ctrl::DONE,
            state_on: false,
        }
    }
}

impl Voice {
    #[inline]
    fn playing(&self) -> bool {
        self.state_on && (self.osc_conf & osc_conf::STOP) == 0
    }

    #[inline]
    fn read_sample(&self, rom: &[u8], addr: u32) -> u8 {
        if rom.is_empty() {
            return 0;
        }
        // ICS2115 exposes a 24-bit external wave address bus (saddr bits 3..0).
        let full = (((u32::from(self.osc_saddr) & 0x0F) << 20) | (addr & 0xF_FFFF)) as usize;
        if full < rom.len() { rom[full] } else { 0 }
    }

    #[inline]
    fn get_sample(&self, rom: &[u8]) -> i32 {
        let curaddr = self.osc_acc >> 12;
        let nextaddr = if self.state_on
            && (self.osc_conf & osc_conf::LOOP) != 0
            && (self.osc_conf & osc_conf::LOOP_BIDIR) == 0
            && self.osc_left < (i32::from(self.osc_fc) << 2)
        {
            self.osc_start >> 12
        } else {
            curaddr.wrapping_add(2)
        };

        let (sample1, sample2) = if (self.osc_conf & osc_conf::ULAW) != 0 {
            let s1 = i32::from(ULAW_TABLE[usize::from(self.read_sample(rom, curaddr))]);
            let s2 =
                i32::from(ULAW_TABLE[usize::from(self.read_sample(rom, curaddr.wrapping_add(1)))]);
            (s1, s2)
        } else if (self.osc_conf & osc_conf::EIGHTBIT) != 0 {
            let s1 = i32::from(self.read_sample(rom, curaddr) as i8) << 8;
            let s2 = i32::from(self.read_sample(rom, curaddr.wrapping_add(1)) as i8) << 8;
            (s1, s2)
        } else {
            let lo1 = i32::from(self.read_sample(rom, curaddr));
            let hi1 = i32::from(self.read_sample(rom, curaddr.wrapping_add(1)) as i8) << 8;
            let lo2 = i32::from(self.read_sample(rom, nextaddr));
            let hi2 = i32::from(self.read_sample(rom, nextaddr.wrapping_add(1)) as i8) << 8;
            (lo1 | hi1, lo2 | hi2)
        };

        let diff = sample2 - sample1;
        let fract = ((self.osc_acc & 0xFF8) >> 3) as i32;
        ((sample1 << 9) + (diff * fract)) >> 9
    }

    fn update_oscillator(&mut self) -> bool {
        if (self.osc_conf & osc_conf::STOP) != 0 {
            return false;
        }
        let step = u32::from(self.osc_fc) << 2;
        if (self.osc_conf & osc_conf::INVERT) != 0 {
            self.osc_acc = self.osc_acc.wrapping_sub(step);
            self.osc_left = self.osc_acc.wrapping_sub(self.osc_start) as i32;
        } else {
            self.osc_acc = self.osc_acc.wrapping_add(step);
            self.osc_left = self.osc_end.wrapping_sub(self.osc_acc) as i32;
        }
        if self.osc_left > 0 {
            return false;
        }

        let mut irq = false;
        if (self.osc_conf & osc_conf::IRQ) != 0 {
            self.osc_conf |= osc_conf::IRQ_PENDING;
            irq = true;
        }

        if (self.osc_conf & osc_conf::LOOP) != 0 {
            if (self.osc_conf & osc_conf::LOOP_BIDIR) != 0 {
                self.osc_conf ^= osc_conf::INVERT;
            }
            if (self.osc_conf & osc_conf::INVERT) != 0 {
                self.osc_acc = self.osc_end.wrapping_add(self.osc_left as u32);
                self.osc_left = self.osc_acc.wrapping_sub(self.osc_start) as i32;
            } else {
                self.osc_acc = self.osc_start.wrapping_sub(self.osc_left as u32);
                self.osc_left = self.osc_end.wrapping_sub(self.osc_acc) as i32;
            }
        } else {
            self.state_on = false;
            self.osc_conf |= osc_conf::STOP;
            if (self.osc_conf & osc_conf::INVERT) == 0 {
                self.osc_acc = self.osc_end;
            } else {
                self.osc_acc = self.osc_start;
            }
        }
        irq
    }

    fn update_volume_envelope(&mut self) -> bool {
        if (self.vol_ctrl & (vol_ctrl::DONE | vol_ctrl::STOP)) != 0 {
            return false;
        }
        if (self.vol_ctrl & vol_ctrl::INVERT) != 0 {
            self.vol_acc = self.vol_acc.wrapping_sub(self.vol_add);
            self.vol_left = self.vol_acc.wrapping_sub(self.vol_start);
        } else {
            self.vol_acc = self.vol_acc.wrapping_add(self.vol_add);
            self.vol_left = self.vol_end.wrapping_sub(self.vol_acc);
        }
        if self.vol_left > 0 {
            return false;
        }

        let mut irq = false;
        if (self.vol_ctrl & vol_ctrl::IRQ) != 0 {
            self.vol_ctrl |= vol_ctrl::IRQ_PENDING;
            irq = true;
        }
        if (self.osc_conf & osc_conf::EIGHTBIT) != 0 {
            return irq;
        }

        if (self.vol_ctrl & vol_ctrl::LOOP) != 0 {
            let incr = i32::from(self.vol_incr);
            if (self.vol_ctrl & vol_ctrl::LOOP_BIDIR) == 0 {
                if (self.vol_ctrl & vol_ctrl::INVERT) == 0 {
                    self.vol_acc = self
                        .vol_start
                        .wrapping_sub(self.vol_end.wrapping_sub(self.vol_acc.wrapping_add(incr)));
                } else {
                    self.vol_acc = self
                        .vol_end
                        .wrapping_add(self.vol_acc.wrapping_sub(incr).wrapping_sub(self.vol_start));
                }
            } else if (self.vol_ctrl & vol_ctrl::INVERT) == 0 {
                self.vol_acc = self
                    .vol_end
                    .wrapping_add(self.vol_end.wrapping_sub(self.vol_acc.wrapping_add(incr)));
            } else {
                self.vol_acc = self
                    .vol_start
                    .wrapping_sub(self.vol_acc.wrapping_sub(incr).wrapping_sub(self.vol_start));
            }
        } else {
            self.vol_ctrl |= vol_ctrl::DONE;
        }
        irq
    }

    fn state(&mut self, io: &mut StateIo) {
        self.osc_left.state(io);
        self.osc_acc.state(io);
        self.osc_start.state(io);
        self.osc_end.state(io);
        self.osc_fc.state(io);
        self.osc_ctl.state(io);
        self.osc_saddr.state(io);
        self.osc_conf.state(io);

        self.vol_left.state(io);
        self.vol_add.state(io);
        self.vol_start.state(io);
        self.vol_end.state(io);
        self.vol_acc.state(io);
        self.vol_regacc.state(io);
        self.vol_incr.state(io);
        self.vol_pan.state(io);
        self.vol_mode.state(io);
        self.vol_ctrl.state(io);

        self.state_on.state(io);
    }
}

/// Hardware ICS2115 programmable timer counted in master clocks.
#[derive(Clone, Debug, Default)]
struct IcsTimer {
    scale: u8,
    preset: u8,
    period_clocks: u64,
    remaining_clocks: u64,
}

impl IcsTimer {
    fn recalc(&mut self) {
        let mult = u64::from((self.scale & 0x1F) + 1) * u64::from(u16::from(self.preset) + 1);
        let shift = 4 + u32::from(self.scale >> 5);
        let period = mult << shift;
        if self.period_clocks != period {
            self.period_clocks = period;
            self.remaining_clocks = period;
        }
    }

    fn advance(&mut self, master_clocks: u64) -> bool {
        if self.period_clocks == 0 {
            return false;
        }
        if master_clocks >= self.remaining_clocks {
            let over = master_clocks - self.remaining_clocks;
            self.remaining_clocks = self.period_clocks - (over % self.period_clocks);
            true
        } else {
            self.remaining_clocks -= master_clocks;
            false
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        self.scale.state(io);
        self.preset.state(io);
        self.period_clocks.state(io);
        self.remaining_clocks.state(io);
    }
}

/// Hardware-accurate ICS2115 WaveFront synthesizer for IGS PGM.
#[derive(Clone, Debug)]
pub struct PgmIcs2115 {
    active_osc: u8,
    osc_select: u8,
    reg_select: u8,
    irq_enabled: u8,
    irq_pending: u8,
    irq_on: bool,
    timers: [IcsTimer; 2],
    voices: [Voice; NUM_VOICES],
}

impl Default for PgmIcs2115 {
    fn default() -> Self {
        Self::new()
    }
}

impl PgmIcs2115 {
    /// Creates a new [`PgmIcs2115`] in its power-on reset state.
    #[must_use]
    pub fn new() -> Self {
        let mut chip = Self {
            active_osc: 31,
            osc_select: 0,
            reg_select: 0,
            irq_enabled: 0,
            irq_pending: 0,
            irq_on: false,
            timers: [IcsTimer::default(), IcsTimer::default()],
            voices: core::array::from_fn(|_| Voice::default()),
        };
        chip.reset();
        chip
    }

    /// Resets all voices, timers, and interrupt flags.
    pub fn reset(&mut self) {
        self.irq_enabled = 0;
        self.irq_pending = 0;
        self.active_osc = 31;
        self.osc_select = 0;
        self.reg_select = 0;
        self.irq_on = false;
        self.timers = [IcsTimer::default(), IcsTimer::default()];
        for v in &mut self.voices {
            *v = Voice::default();
        }
    }

    /// Returns `true` while the chip is asserting its Z80 `/INT` line.
    #[inline]
    #[must_use]
    pub const fn irq_pending(&self) -> bool {
        self.irq_on
    }

    /// Current native sample period in master clocks (`(active_osc + 1) * 32`).
    #[inline]
    #[must_use]
    pub const fn clocks_per_sample(&self) -> u64 {
        (self.active_osc as u64 + 1) * 32
    }

    fn recalc_irq(&mut self) {
        let mut irq = (self.irq_pending & self.irq_enabled) != 0;
        if !irq {
            for v in &self.voices {
                let osc_i =
                    (v.osc_conf & osc_conf::IRQ) != 0 && (v.osc_conf & osc_conf::IRQ_PENDING) != 0;
                let vol_i =
                    (v.vol_ctrl & vol_ctrl::IRQ) != 0 && (v.vol_ctrl & vol_ctrl::IRQ_PENDING) != 0;
                if osc_i || vol_i {
                    irq = true;
                    break;
                }
            }
        }
        self.irq_on = irq;
    }

    /// Reads one of the 4 host I/O ports (`offset & 3`).
    pub fn read(&mut self, offset: u8) -> u8 {
        match offset & 3 {
            0 => {
                let mut ret = 0u8;
                if self.irq_on {
                    ret |= 0x80;
                    if self.irq_enabled != 0 && (self.irq_pending & 3) != 0 {
                        ret |= 1;
                    }
                    let limit = usize::from(self.active_osc) + 1;
                    for v in &self.voices[..limit] {
                        if (v.osc_conf & osc_conf::IRQ_PENDING) != 0 {
                            ret |= 2;
                            break;
                        }
                    }
                }
                ret
            }
            1 => self.reg_select,
            2 => (self.reg_read() & 0xFF) as u8,
            3 => (self.reg_read() >> 8) as u8,
            _ => unreachable!(),
        }
    }

    /// Writes one of the 4 host I/O ports (`offset & 3`).
    pub fn write(&mut self, offset: u8, data: u8) {
        match offset & 3 {
            1 => self.reg_select = data,
            2 => self.reg_write(u16::from(data), 0x00FF),
            3 => self.reg_write(u16::from(data) << 8, 0xFF00),
            _ => {}
        }
    }

    /// Reads the currently selected 16-bit indirect register.
    pub fn reg_read(&mut self) -> u16 {
        let osc = usize::from(self.osc_select & 0x1F);
        match self.reg_select {
            0x00 => {
                let v = &self.voices[osc];
                let mut r = u16::from(v.osc_conf);
                if v.state_on {
                    r |= 8;
                } else {
                    r &= !8;
                }
                r << 8
            }
            0x01 => self.voices[osc].osc_fc,
            0x02 => (self.voices[osc].osc_start >> 16) as u16,
            0x03 => (self.voices[osc].osc_start & 0xFF00) as u16,
            0x04 => (self.voices[osc].osc_end >> 16) as u16,
            0x05 => (self.voices[osc].osc_end & 0xFF00) as u16,
            0x06 => u16::from(self.voices[osc].vol_incr),
            0x07 => (self.voices[osc].vol_start >> 18) as u16,
            0x08 => (self.voices[osc].vol_end >> 18) as u16,
            0x09 => (self.voices[osc].vol_acc >> 10) as u16,
            0x0A => (self.voices[osc].osc_acc >> 16) as u16,
            0x0B => (self.voices[osc].osc_acc & 0xFFF8) as u16,
            0x0C => u16::from(self.voices[osc].vol_pan) << 8,
            0x0D => {
                let mut r = 0x01u16;
                if (self.voices[osc].vol_ctrl & vol_ctrl::IRQ) != 0 {
                    r |= 0x80;
                }
                r << 8
            }
            0x0E => u16::from(self.active_osc),
            0x0F => {
                let mut ret = 0xFFu16;
                let limit = usize::from(self.active_osc) + 1;
                for i in 0..limit {
                    let v = &mut self.voices[i];
                    let o_pend = (v.osc_conf & osc_conf::IRQ_PENDING) != 0;
                    let v_pend = (v.vol_ctrl & vol_ctrl::IRQ_PENDING) != 0;
                    if o_pend || v_pend {
                        ret = (i as u16) | 0xE0;
                        if o_pend {
                            v.osc_conf &= !osc_conf::IRQ_PENDING;
                            ret &= !0x80;
                        }
                        if v_pend {
                            v.vol_ctrl &= !vol_ctrl::IRQ_PENDING;
                            ret &= !0x40;
                        }
                        self.recalc_irq();
                        break;
                    }
                }
                ret << 8
            }
            0x10 => u16::from(self.voices[osc].osc_ctl) << 8,
            0x11 => u16::from(self.voices[osc].osc_saddr) << 8,
            0x40 | 0x41 => {
                let idx = usize::from(self.reg_select & 1);
                let ret = u16::from(self.timers[idx].preset);
                self.irq_pending &= !(1u8 << idx);
                self.recalc_irq();
                ret
            }
            0x43 => u16::from(self.irq_pending & 3),
            0x4A => u16::from(self.irq_pending),
            0x4B => 0x80,
            0x4C => 0x01, // Chip revision 1
            _ => 0,
        }
    }

    /// Writes the currently selected 16-bit indirect register with a byte-lane mask.
    pub fn reg_write(&mut self, data: u16, mem_mask: u16) {
        let osc = usize::from(self.osc_select & 0x1F);
        let hi = (mem_mask & 0xFF00) != 0;
        let lo = (mem_mask & 0x00FF) != 0;

        match self.reg_select {
            0x00 => {
                if hi {
                    let v = &mut self.voices[osc];
                    v.osc_conf = (v.osc_conf & 0x80) | (((data >> 8) as u8) & 0x7F);
                    self.recalc_irq();
                }
            }
            0x01 => {
                let v = &mut self.voices[osc];
                if hi {
                    v.osc_fc = (v.osc_fc & 0x00FE) | (data & 0xFF00);
                }
                if lo {
                    v.osc_fc = (v.osc_fc & 0xFF00) | (data & 0x00FE);
                }
            }
            0x02 => {
                let v = &mut self.voices[osc];
                if hi {
                    v.osc_start = (v.osc_start & 0x00FF_FFFF) | (u32::from(data & 0xFF00) << 16);
                }
                if lo {
                    v.osc_start = (v.osc_start & 0xFF00_FFFF) | (u32::from(data & 0x00FF) << 16);
                }
            }
            0x03 => {
                if hi {
                    let v = &mut self.voices[osc];
                    v.osc_start = (v.osc_start & 0xFFFF_00FF) | u32::from(data & 0xFF00);
                }
            }
            0x04 => {
                let v = &mut self.voices[osc];
                if hi {
                    v.osc_end = (v.osc_end & 0x00FF_FFFF) | (u32::from(data & 0xFF00) << 16);
                }
                if lo {
                    v.osc_end = (v.osc_end & 0xFF00_FFFF) | (u32::from(data & 0x00FF) << 16);
                }
            }
            0x05 => {
                if hi {
                    let v = &mut self.voices[osc];
                    v.osc_end = (v.osc_end & 0xFFFF_00FF) | u32::from(data & 0xFF00);
                }
            }
            0x06 => {
                if hi {
                    self.voices[osc].vol_incr = (data >> 8) as u8;
                }
            }
            0x07 => {
                if lo {
                    self.voices[osc].vol_start = i32::from(data & 0xFF) << 18;
                }
            }
            0x08 => {
                if lo {
                    self.voices[osc].vol_end = i32::from(data & 0xFF) << 18;
                }
            }
            0x09 => {
                let v = &mut self.voices[osc];
                if hi {
                    v.vol_regacc = (v.vol_regacc & 0x00FF) | (data & 0xFF00);
                }
                if lo {
                    v.vol_regacc = (v.vol_regacc & 0xFF00) | (data & 0x00FF);
                }
                v.vol_acc = i32::from(v.vol_regacc) << 10;
            }
            0x0A => {
                let v = &mut self.voices[osc];
                if hi {
                    v.osc_acc = (v.osc_acc & 0x00FF_FFFF) | (u32::from(data & 0xFF00) << 16);
                }
                if lo {
                    v.osc_acc = (v.osc_acc & 0xFF00_FFFF) | (u32::from(data & 0x00FF) << 16);
                }
            }
            0x0B => {
                let v = &mut self.voices[osc];
                if hi {
                    v.osc_acc = (v.osc_acc & 0xFFFF_00FF) | u32::from(data & 0xFF00);
                }
                if lo {
                    v.osc_acc = (v.osc_acc & 0xFFFF_FF00) | u32::from(data & 0x00F8);
                }
            }
            0x0C => {
                if hi {
                    self.voices[osc].vol_pan = (data >> 8) as u8;
                }
            }
            0x0D => {
                if hi {
                    let v = &mut self.voices[osc];
                    v.vol_ctrl = (v.vol_ctrl & 0x80) | (((data >> 8) as u8) & 0x7F);
                    self.recalc_irq();
                }
            }
            0x0E => {
                if hi {
                    self.active_osc = ((data >> 8) as u8) & 0x1F;
                }
            }
            0x10 => {
                if hi {
                    let d = (data >> 8) as u8;
                    let v = &mut self.voices[osc];
                    v.osc_ctl = d;
                    v.state_on = d == 0;
                    if d == 0x0F {
                        v.osc_conf |= osc_conf::STOP;
                        v.vol_ctrl |= vol_ctrl::STOP;
                    }
                }
            }
            0x11 => {
                if hi {
                    self.voices[osc].osc_saddr = (data >> 8) as u8;
                }
            }
            0x12 => {
                if hi {
                    self.voices[osc].vol_mode = (data >> 8) as u8;
                }
            }
            0x40 | 0x41 => {
                if lo {
                    let idx = usize::from(self.reg_select & 1);
                    self.timers[idx].preset = data as u8;
                    self.timers[idx].recalc();
                }
            }
            0x42 | 0x43 => {
                if lo {
                    let idx = usize::from(self.reg_select & 1);
                    self.timers[idx].scale = data as u8;
                    self.timers[idx].recalc();
                }
            }
            0x4A => {
                if lo {
                    self.irq_enabled = data as u8;
                    self.recalc_irq();
                }
            }
            0x4F if lo => {
                let count = u16::from(self.active_osc) + 1;
                self.osc_select = ((data & 0xFF) % count) as u8;
            }
            _ => {}
        }
    }

    /// Advances both programmable timers and synthesizes one native stereo sample `(left, right)`.
    pub fn step_sample_stereo(&mut self, rom: &[u8]) -> (i16, i16) {
        let clocks = self.clocks_per_sample();
        let mut irq_dirty = false;
        for idx in 0..2 {
            if self.timers[idx].advance(clocks) && (self.irq_pending & (1 << idx)) == 0 {
                self.irq_pending |= 1 << idx;
                irq_dirty = true;
            }
        }

        let mut mix_l = 0i64;
        let mut mix_r = 0i64;
        let limit = usize::from(self.active_osc) + 1;

        for v in &mut self.voices[..limit] {
            if !v.playing() {
                continue;
            }
            v.vol_add = match v.vol_mode & 3 {
                0x02 => i32::from(v.vol_incr) << 10,
                _ => {
                    let e = u32::from(v.vol_incr) + if (v.vol_mode & 1) != 0 { 256 } else { 0 };
                    let frac = VOLINC_FRAC[(e & 0x1F) as usize];
                    let shift = e >> 5;
                    ((u64::from(frac) << shift) >> 10) as i32
                }
            };

            let volacc = (v.vol_acc >> 14) & 0xFFF;
            let vlefti = volacc - PAN_LAW[usize::from(255u8.wrapping_sub(v.vol_pan))];
            let vrighti = volacc - PAN_LAW[usize::from(v.vol_pan)];
            let vleft =
                if vlefti > 0 { i64::from(VOLUME_TABLE[(vlefti as usize) & 0xFFF]) } else { 0 };
            let vright =
                if vrighti > 0 { i64::from(VOLUME_TABLE[(vrighti as usize) & 0xFFF]) } else { 0 };

            let sample = i64::from(v.get_sample(rom));
            mix_l += (sample * vleft) >> 15;
            mix_r += (sample * vright) >> 15;

            if v.update_oscillator() {
                irq_dirty = true;
            }
            if v.update_volume_envelope() {
                irq_dirty = true;
            }
        }

        if irq_dirty {
            self.recalc_irq();
        }

        // Scale down by 4 (matching MAME's 0.1..0.25 headroom mix across 32 voices) and saturate.
        let out_l = (mix_l >> 2).clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as i16;
        let out_r = (mix_r >> 2).clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as i16;
        (out_l, out_r)
    }
}

impl Stateful for PgmIcs2115 {
    /// Section `PICS`, version 1.
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PICS", 1, |io, _| {
            self.active_osc.state(io);
            self.osc_select.state(io);
            self.reg_select.state(io);
            self.irq_enabled.state(io);
            self.irq_pending.state(io);
            self.irq_on.state(io);
            for t in &mut self.timers {
                t.state(io);
            }
            for v in &mut self.voices {
                v.state(io);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_and_voice_keyon_produce_audio_and_irq() {
        let mut ics = PgmIcs2115::new();
        // Configure timer 1 on Port 2 (low byte) and enable timer 1 IRQ.
        ics.write(1, 0x42);
        ics.write(2, 0x00);
        ics.write(1, 0x40);
        ics.write(2, 0x04);
        ics.write(1, 0x4A);
        ics.write(2, 0x01);

        let mut fired = false;
        for _ in 0..16 {
            let _ = ics.step_sample_stereo(&[]);
            if ics.irq_pending() {
                fired = true;
                break;
            }
        }
        assert!(fired, "ICS2115 timer 1 IRQ should fire");

        // Reading 0x40 on Port 2 clears Timer 1 IRQ.
        ics.write(1, 0x40);
        let _ = ics.read(2);
        assert!(!ics.irq_pending());

        // Key on voice 0 with 8-bit signed PCM sample.
        let rom = vec![0x40u8; 0x4000];
        ics.write(1, 0x4F);
        ics.write(2, 0x00); // voice 0
        ics.write(1, 0x00);
        ics.write(3, osc_conf::EIGHTBIT | osc_conf::LOOP);
        ics.write(1, 0x01);
        ics.write(2, 0x00);
        ics.write(3, 0x04); // FC = 0x0400
        ics.write(1, 0x04);
        ics.write(2, 0x10);
        ics.write(3, 0x00); // end
        ics.write(1, 0x09);
        ics.write(2, 0xFF);
        ics.write(3, 0xFF); // max volume
        ics.write(1, 0x0C);
        ics.write(3, 0x80); // center pan
        ics.write(1, 0x10);
        ics.write(3, 0x00); // key on

        let (l, r) = ics.step_sample_stereo(&rom);
        assert!(l > 0 && r > 0, "expected non-zero stereo sample, got ({l}, {r})");
    }
}
