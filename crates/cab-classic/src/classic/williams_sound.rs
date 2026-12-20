//! Motorola MC6821 PIA and Williams 1st-Generation M6808/M6800 sound board.
//!
//! Hardware overview (Williams 1980-1982 arcade sound board):
//! - CPU: Motorola MC6808 (MC6800 instruction set) @ 894.886 kHz (3.579545 MHz XTAL / 4).
//! - RAM: 128 bytes (`$0000..=$007F`) on Defender, 256 bytes (`$0000..=$00FF`) on
//!   Stargate, Joust, Robotron, and Bubbles.
//! - PIA2 (MC6821) at `$0400..=$0403` (mirrored at `$8400..=$8403`):
//!   - Port A output -> 8-bit unsigned MC1408 DAC.
//!   - Port B input + CB1 strobe <- sound command byte from Main Board PIA1 Port B.
//!   - IRQA | IRQB -> Sound CPU IRQ line.
//! - ROM: Mapped at `$B000..=$FFFF` (typically 2 KiB at `$F800` or 4 KiB at `$F000`).

use cab_sched::levels::{DAC, route};
use forge_state::{StateIo, Stateful};

/// Sound CPU effective clock frequency in Hz (`3_579_545 / 4`).
pub const SOUND_CLOCK_HZ: u64 = 894_886;
/// Sound CPU cycles per DAC sample capture (~44.74 kHz, resampled to 44.1 kHz).
const DAC_SAMPLE_DIV: u32 = 20;

/// Output notification returned by [`Pia6821::write`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PiaWriteEvent {
    /// New Port A output pin levels if Port A data register was written.
    pub port_a: Option<u8>,
    /// New Port B output pin levels if Port B data register was written.
    pub port_b: Option<u8>,
    /// New CB2 output state if CB2 changed.
    pub cb2: Option<bool>,
}

/// Motorola MC6821 Peripheral Interface Adapter (PIA).
///
/// Shared by both the Williams 6809 main board (PIA0, PIA1) and the 6808 sound board (PIA2).
#[derive(Clone, Debug)]
pub struct Pia6821 {
    ora: u8,
    ddra: u8,
    cra: u8,
    orb: u8,
    ddrb: u8,
    crb: u8,

    in_a: u8,
    in_b: u8,
    ca1: bool,
    ca2: bool,
    cb1: bool,
    cb2: bool,
    ca2_out: bool,
    cb2_out: bool,

    irq_a1: bool,
    irq_a2: bool,
    irq_b1: bool,
    irq_b2: bool,
}

impl Pia6821 {
    /// Creates a new reset MC6821 PIA.
    #[must_use]
    pub fn new() -> Self {
        let mut pia = Self {
            ora: 0,
            ddra: 0,
            cra: 0,
            orb: 0,
            ddrb: 0,
            crb: 0,
            in_a: 0xFF,
            in_b: 0xFF,
            ca1: false,
            ca2: false,
            cb1: false,
            cb2: false,
            ca2_out: true,
            cb2_out: false,
            irq_a1: false,
            irq_a2: false,
            irq_b1: false,
            irq_b2: false,
        };
        pia.reset();
        pia
    }

    /// Resets all PIA registers and interrupt flags to power-on state.
    pub fn reset(&mut self) {
        self.ora = 0;
        self.ddra = 0;
        self.cra = 0;
        self.orb = 0;
        self.ddrb = 0;
        self.crb = 0;
        self.ca2_out = true;
        self.cb2_out = false;
        self.irq_a1 = false;
        self.irq_a2 = false;
        self.irq_b1 = false;
        self.irq_b2 = false;
    }

    /// Returns `true` when IRQA output is asserted.
    #[inline]
    #[must_use]
    pub fn irq_a(&self) -> bool {
        (self.irq_a1 && (self.cra & 0x01) != 0)
            || (self.irq_a2 && (self.cra & 0x20) == 0 && (self.cra & 0x08) != 0)
    }

    /// Returns `true` when IRQB output is asserted.
    #[inline]
    #[must_use]
    pub fn irq_b(&self) -> bool {
        (self.irq_b1 && (self.crb & 0x01) != 0)
            || (self.irq_b2 && (self.crb & 0x20) == 0 && (self.crb & 0x08) != 0)
    }

    /// Returns `true` if either IRQA or IRQB is asserted.
    #[inline]
    #[must_use]
    pub fn irq(&self) -> bool {
        self.irq_a() || self.irq_b()
    }

    /// Returns the current CB2 output level (used for Joust P1/P2 input muxing).
    #[inline]
    #[must_use]
    pub fn cb2_out(&self) -> bool {
        self.cb2_out
    }

    /// Updates external input pins on Port A.
    #[inline]
    pub fn set_port_a_input(&mut self, val: u8) {
        self.in_a = val;
    }

    /// Updates external input pins on Port B.
    #[inline]
    pub fn set_port_b_input(&mut self, val: u8) {
        self.in_b = val;
    }

    /// Drives the CA1 control input line and latches edge-triggered IRQA1.
    pub fn set_ca1(&mut self, state: bool) {
        if state != self.ca1 {
            self.ca1 = state;
            let rising = (self.cra & 0x02) != 0;
            if state == rising {
                self.irq_a1 = true;
                // Handshake restore mode for CA2 output.
                if (self.cra & 0x38) == 0x20 {
                    self.ca2_out = true;
                }
            }
        }
    }

    /// Drives the CA2 control input line (when configured as input).
    pub fn set_ca2(&mut self, state: bool) {
        if state != self.ca2 {
            self.ca2 = state;
            if (self.cra & 0x20) == 0 {
                let rising = (self.cra & 0x10) != 0;
                if state == rising {
                    self.irq_a2 = true;
                }
            }
        }
    }

    /// Drives the CB1 control input line and latches edge-triggered IRQB1.
    pub fn set_cb1(&mut self, state: bool) {
        if state != self.cb1 {
            self.cb1 = state;
            let rising = (self.crb & 0x02) != 0;
            if state == rising {
                self.irq_b1 = true;
                // Handshake restore mode for CB2 output.
                if (self.crb & 0x38) == 0x20 {
                    self.cb2_out = true;
                }
            }
        }
    }

    /// Drives the CB2 control input line (when configured as input).
    pub fn set_cb2(&mut self, state: bool) {
        if state != self.cb2 {
            self.cb2 = state;
            if (self.crb & 0x20) == 0 {
                let rising = (self.crb & 0x10) != 0;
                if state == rising {
                    self.irq_b2 = true;
                }
            }
        }
    }

    /// Reads one of the 4 PIA registers (`offset & 3`), optionally using live port inputs.
    pub fn read(&mut self, offset: u16, live_a: Option<u8>, live_b: Option<u8>) -> u8 {
        match offset & 3 {
            0 => {
                if (self.cra & 0x04) != 0 {
                    self.irq_a1 = false;
                    self.irq_a2 = false;
                    if (self.cra & 0x38) == 0x20 {
                        self.ca2_out = false;
                    }
                    let pin_a = live_a.unwrap_or(self.in_a);
                    (self.ora & self.ddra) | (pin_a & !self.ddra)
                } else {
                    self.ddra
                }
            }
            1 => {
                let mut v = self.cra & 0x3F;
                if self.irq_a1 {
                    v |= 0x80;
                }
                if self.irq_a2 {
                    v |= 0x40;
                }
                v
            }
            2 => {
                if (self.crb & 0x04) != 0 {
                    self.irq_b1 = false;
                    self.irq_b2 = false;
                    let pin_b = live_b.unwrap_or(self.in_b);
                    (self.orb & self.ddrb) | (pin_b & !self.ddrb)
                } else {
                    self.ddrb
                }
            }
            _ => {
                let mut v = self.crb & 0x3F;
                if self.irq_b1 {
                    v |= 0x80;
                }
                if self.irq_b2 {
                    v |= 0x40;
                }
                v
            }
        }
    }

    /// Writes one of the 4 PIA registers (`offset & 3`) and returns any output events.
    pub fn write(&mut self, offset: u16, val: u8) -> PiaWriteEvent {
        let mut ev = PiaWriteEvent::default();
        match offset & 3 {
            0 => {
                if (self.cra & 0x04) != 0 {
                    self.ora = val;
                    ev.port_a = Some((self.ora & self.ddra) | (!self.ddra));
                } else {
                    self.ddra = val;
                }
            }
            1 => {
                self.cra = val & 0x3F;
                if (self.cra & 0x30) == 0x30 {
                    self.ca2_out = (self.cra & 0x08) != 0;
                }
            }
            2 => {
                if (self.crb & 0x04) != 0 {
                    self.orb = val;
                    ev.port_b = Some(self.orb & self.ddrb);
                    if (self.crb & 0x38) == 0x20 {
                        self.cb2_out = false;
                        ev.cb2 = Some(false);
                    }
                } else {
                    self.ddrb = val;
                }
            }
            _ => {
                self.crb = val & 0x3F;
                if (self.crb & 0x30) == 0x30 {
                    let next = (self.crb & 0x08) != 0;
                    if next != self.cb2_out {
                        self.cb2_out = next;
                        ev.cb2 = Some(next);
                    }
                }
            }
        }
        ev
    }
}

impl Default for Pia6821 {
    fn default() -> Self {
        Self::new()
    }
}

impl Stateful for Pia6821 {
    fn state(&mut self, io: &mut StateIo) {
        self.ora.state(io);
        self.ddra.state(io);
        self.cra.state(io);
        self.orb.state(io);
        self.ddrb.state(io);
        self.crb.state(io);
        self.in_a.state(io);
        self.in_b.state(io);
        self.ca1.state(io);
        self.ca2.state(io);
        self.cb1.state(io);
        self.cb2.state(io);
        self.ca2_out.state(io);
        self.cb2_out.state(io);
        self.irq_a1.state(io);
        self.irq_a2.state(io);
        self.irq_b1.state(io);
        self.irq_b2.state(io);
    }
}

/// Memory bus interface for the Motorola MC6800/MC6808 CPU.
pub trait M6800Bus {
    /// Reads one byte from the 16-bit address bus.
    fn read(&mut self, addr: u16) -> u8;
    /// Writes one byte to the 16-bit address bus.
    fn write(&mut self, addr: u16, val: u8);
}

/// Motorola MC6800 / MC6808 8-bit microprocessor.
#[derive(Clone, Debug)]
pub struct M6800Cpu {
    /// Accumulator A.
    pub a: u8,
    /// Accumulator B.
    pub b: u8,
    /// 16-bit Index register X.
    pub x: u16,
    /// 16-bit Stack Pointer.
    pub sp: u16,
    /// 16-bit Program Counter.
    pub pc: u16,
    /// Condition Code register (`11HINZVC`).
    pub cc: u8,
    /// True while halted in a `WAI` instruction awaiting an interrupt.
    pub wai: bool,
    /// Maskable IRQ line state.
    pub irq_line: bool,
    /// Latched falling/rising NMI trigger.
    pub nmi_pending: bool,
    /// Previous NMI line level for edge detection.
    pub nmi_prev: bool,
    /// Total executed E-cycles.
    pub cycles: u64,
}

impl M6800Cpu {
    const CC_C: u8 = 0x01;
    const CC_V: u8 = 0x02;
    const CC_Z: u8 = 0x04;
    const CC_N: u8 = 0x08;
    const CC_I: u8 = 0x10;
    const CC_H: u8 = 0x20;
    const CC_FIXED: u8 = 0xC0;

    /// Creates a new MC6800/MC6808 CPU instance.
    #[must_use]
    pub fn new() -> Self {
        Self {
            a: 0,
            b: 0,
            x: 0,
            sp: 0,
            pc: 0,
            cc: Self::CC_FIXED | Self::CC_I,
            wai: false,
            irq_line: false,
            nmi_pending: false,
            nmi_prev: false,
            cycles: 0,
        }
    }

    /// Resets the CPU and loads the initial PC from `$FFFE..=$FFFF`.
    pub fn reset(&mut self, bus: &mut impl M6800Bus) {
        self.a = 0;
        self.b = 0;
        self.x = 0;
        self.sp = 0;
        self.cc = Self::CC_FIXED | Self::CC_I;
        self.wai = false;
        self.irq_line = false;
        self.nmi_pending = false;
        self.nmi_prev = false;
        self.pc = Self::read16(bus, 0xFFFE);
        self.cycles = 0;
    }

    /// Sets the level-sensitive IRQ line.
    #[inline]
    pub fn set_irq(&mut self, asserted: bool) {
        self.irq_line = asserted;
    }

    /// Sets the edge-sensitive NMI line (triggers on false -> true transition).
    #[inline]
    pub fn set_nmi(&mut self, asserted: bool) {
        if asserted && !self.nmi_prev {
            self.nmi_pending = true;
        }
        self.nmi_prev = asserted;
    }

    #[inline]
    fn read16(bus: &mut impl M6800Bus, addr: u16) -> u16 {
        let hi = u16::from(bus.read(addr));
        let lo = u16::from(bus.read(addr.wrapping_add(1)));
        (hi << 8) | lo
    }

    #[inline]
    fn write16(bus: &mut impl M6800Bus, addr: u16, val: u16) {
        bus.write(addr, (val >> 8) as u8);
        bus.write(addr.wrapping_add(1), val as u8);
    }

    #[inline]
    fn fetch8(&mut self, bus: &mut impl M6800Bus) -> u8 {
        let v = bus.read(self.pc);
        self.pc = self.pc.wrapping_add(1);
        v
    }

    #[inline]
    fn fetch16(&mut self, bus: &mut impl M6800Bus) -> u16 {
        let hi = u16::from(self.fetch8(bus));
        let lo = u16::from(self.fetch8(bus));
        (hi << 8) | lo
    }

    #[inline]
    fn push8(&mut self, bus: &mut impl M6800Bus, val: u8) {
        bus.write(self.sp, val);
        self.sp = self.sp.wrapping_sub(1);
    }

    #[inline]
    fn pull8(&mut self, bus: &mut impl M6800Bus) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        bus.read(self.sp)
    }

    #[inline]
    fn push16(&mut self, bus: &mut impl M6800Bus, val: u16) {
        self.push8(bus, val as u8);
        self.push8(bus, (val >> 8) as u8);
    }

    #[inline]
    fn pull16(&mut self, bus: &mut impl M6800Bus) -> u16 {
        let hi = u16::from(self.pull8(bus));
        let lo = u16::from(self.pull8(bus));
        (hi << 8) | lo
    }

    fn push_interrupt_frame(&mut self, bus: &mut impl M6800Bus) {
        self.push16(bus, self.pc);
        self.push16(bus, self.x);
        self.push8(bus, self.a);
        self.push8(bus, self.b);
        self.push8(bus, self.cc | Self::CC_FIXED);
    }

    #[inline]
    fn flag(&self, mask: u8) -> bool {
        (self.cc & mask) != 0
    }

    #[inline]
    fn set_flag(&mut self, mask: u8, val: bool) {
        if val {
            self.cc |= mask;
        } else {
            self.cc &= !mask;
        }
    }

    #[inline]
    fn set_nz(&mut self, val: u8) {
        self.set_flag(Self::CC_N, (val & 0x80) != 0);
        self.set_flag(Self::CC_Z, val == 0);
    }

    #[inline]
    fn set_nz16(&mut self, val: u16) {
        self.set_flag(Self::CC_N, (val & 0x8000) != 0);
        self.set_flag(Self::CC_Z, val == 0);
    }

    #[inline]
    fn alu_add(&mut self, lhs: u8, rhs: u8, carry: u8) -> u8 {
        let sum = u16::from(lhs) + u16::from(rhs) + u16::from(carry);
        let res = sum as u8;
        self.set_flag(Self::CC_H, ((lhs ^ rhs ^ res) & 0x10) != 0);
        self.set_nz(res);
        self.set_flag(Self::CC_V, ((!(lhs ^ rhs)) & (lhs ^ res) & 0x80) != 0);
        self.set_flag(Self::CC_C, sum > 0xFF);
        res
    }

    #[inline]
    fn alu_sub(&mut self, lhs: u8, rhs: u8, borrow: u8) -> u8 {
        let diff = u16::from(lhs).wrapping_sub(u16::from(rhs)).wrapping_sub(u16::from(borrow));
        let res = diff as u8;
        self.set_nz(res);
        self.set_flag(Self::CC_V, ((lhs ^ rhs) & (lhs ^ res) & 0x80) != 0);
        self.set_flag(Self::CC_C, (diff & 0x0100) != 0);
        res
    }

    #[inline]
    fn alu_cpx(&mut self, m: u16) {
        let diff = self.x.wrapping_sub(m);
        self.set_nz16(diff);
        self.set_flag(Self::CC_V, ((self.x ^ m) & (self.x ^ diff) & 0x8000) != 0);
    }

    #[inline]
    fn alu_neg(&mut self, val: u8) -> u8 {
        let res = 0u8.wrapping_sub(val);
        self.set_nz(res);
        self.set_flag(Self::CC_V, res == 0x80);
        self.set_flag(Self::CC_C, res != 0);
        res
    }

    #[inline]
    fn alu_com(&mut self, val: u8) -> u8 {
        let res = !val;
        self.set_nz(res);
        self.set_flag(Self::CC_V, false);
        self.set_flag(Self::CC_C, true);
        res
    }

    #[inline]
    fn alu_lsr(&mut self, val: u8) -> u8 {
        let c = (val & 0x01) != 0;
        let res = val >> 1;
        self.set_flag(Self::CC_N, false);
        self.set_flag(Self::CC_Z, res == 0);
        self.set_flag(Self::CC_C, c);
        self.set_flag(Self::CC_V, c); // N ^ C = 0 ^ C
        res
    }

    #[inline]
    fn alu_ror(&mut self, val: u8) -> u8 {
        let old_c = if self.flag(Self::CC_C) { 0x80 } else { 0 };
        let new_c = (val & 0x01) != 0;
        let res = (val >> 1) | old_c;
        self.set_nz(res);
        self.set_flag(Self::CC_C, new_c);
        self.set_flag(Self::CC_V, self.flag(Self::CC_N) ^ new_c);
        res
    }

    #[inline]
    fn alu_asr(&mut self, val: u8) -> u8 {
        let new_c = (val & 0x01) != 0;
        let res = (val >> 1) | (val & 0x80);
        self.set_nz(res);
        self.set_flag(Self::CC_C, new_c);
        self.set_flag(Self::CC_V, self.flag(Self::CC_N) ^ new_c);
        res
    }

    #[inline]
    fn alu_asl(&mut self, val: u8) -> u8 {
        let new_c = (val & 0x80) != 0;
        let res = val << 1;
        self.set_nz(res);
        self.set_flag(Self::CC_C, new_c);
        self.set_flag(Self::CC_V, self.flag(Self::CC_N) ^ new_c);
        res
    }

    #[inline]
    fn alu_rol(&mut self, val: u8) -> u8 {
        let old_c = u8::from(self.flag(Self::CC_C));
        let new_c = (val & 0x80) != 0;
        let res = (val << 1) | old_c;
        self.set_nz(res);
        self.set_flag(Self::CC_C, new_c);
        self.set_flag(Self::CC_V, self.flag(Self::CC_N) ^ new_c);
        res
    }

    #[inline]
    fn alu_dec(&mut self, val: u8) -> u8 {
        let res = val.wrapping_sub(1);
        self.set_nz(res);
        self.set_flag(Self::CC_V, res == 0x7F);
        res
    }

    #[inline]
    fn alu_inc(&mut self, val: u8) -> u8 {
        let res = val.wrapping_add(1);
        self.set_nz(res);
        self.set_flag(Self::CC_V, res == 0x80);
        res
    }

    #[inline]
    fn alu_tst(&mut self, val: u8) {
        self.set_nz(val);
        self.set_flag(Self::CC_V, false);
        self.set_flag(Self::CC_C, false);
    }

    #[inline]
    fn alu_clr(&mut self) -> u8 {
        self.set_flag(Self::CC_N, false);
        self.set_flag(Self::CC_Z, true);
        self.set_flag(Self::CC_V, false);
        self.set_flag(Self::CC_C, false);
        0
    }

    #[inline]
    fn alu_daa(&mut self) {
        let msn = self.a & 0xF0;
        let lsn = self.a & 0x0F;
        let mut adj = 0u8;
        if lsn > 9 || self.flag(Self::CC_H) {
            adj |= 0x06;
        }
        if msn > 0x80 && lsn > 9 {
            adj |= 0x60;
        }
        if msn > 0x90 || self.flag(Self::CC_C) {
            adj |= 0x60;
        }
        let sum = u16::from(self.a) + u16::from(adj);
        self.a = sum as u8;
        self.set_nz(self.a);
        if sum > 0xFF {
            self.set_flag(Self::CC_C, true);
        }
    }

    #[inline]
    fn branch(&mut self, bus: &mut impl M6800Bus, cond: bool) -> u32 {
        let rel = self.fetch8(bus) as i8;
        if cond {
            self.pc = self.pc.wrapping_add(i16::from(rel) as u16);
        }
        4
    }

    #[inline]
    fn ea_dir(&mut self, bus: &mut impl M6800Bus) -> u16 {
        u16::from(self.fetch8(bus))
    }

    #[inline]
    fn ea_idx(&mut self, bus: &mut impl M6800Bus) -> u16 {
        let off = u16::from(self.fetch8(bus));
        self.x.wrapping_add(off)
    }

    #[inline]
    fn ea_ext(&mut self, bus: &mut impl M6800Bus) -> u16 {
        self.fetch16(bus)
    }

    /// Executes a single instruction or pending interrupt and returns E-cycles elapsed.
    pub fn step(&mut self, bus: &mut impl M6800Bus) -> u32 {
        // Check pending NMI first.
        if self.nmi_pending {
            self.nmi_pending = false;
            if !self.wai {
                self.push_interrupt_frame(bus);
            }
            self.wai = false;
            self.cc |= Self::CC_I;
            self.pc = Self::read16(bus, 0xFFFC);
            let cyc = 12;
            self.cycles += u64::from(cyc);
            return cyc;
        }

        // Check maskable IRQ.
        if self.irq_line && !self.flag(Self::CC_I) {
            if !self.wai {
                self.push_interrupt_frame(bus);
            }
            self.wai = false;
            self.cc |= Self::CC_I;
            self.pc = Self::read16(bus, 0xFFF8);
            let cyc = 12;
            self.cycles += u64::from(cyc);
            return cyc;
        }

        // If waiting in WAI, consume idle cycles until an interrupt arrives.
        if self.wai {
            self.cycles += 2;
            return 2;
        }

        let op = self.fetch8(bus);
        let cyc = match op {
            // 0x00..=0x1F: Inherent / Flag / Accumulator transfers
            0x01 => 2, // NOP
            0x06 => {
                // TAP
                self.cc = self.a | Self::CC_FIXED;
                2
            }
            0x07 => {
                // TPA
                self.a = self.cc | Self::CC_FIXED;
                2
            }
            0x08 => {
                // INX
                self.x = self.x.wrapping_add(1);
                self.set_flag(Self::CC_Z, self.x == 0);
                4
            }
            0x09 => {
                // DEX
                self.x = self.x.wrapping_sub(1);
                self.set_flag(Self::CC_Z, self.x == 0);
                4
            }
            0x0A => {
                // CLV
                self.set_flag(Self::CC_V, false);
                2
            }
            0x0B => {
                // SEV
                self.set_flag(Self::CC_V, true);
                2
            }
            0x0C => {
                // CLC
                self.set_flag(Self::CC_C, false);
                2
            }
            0x0D => {
                // SEC
                self.set_flag(Self::CC_C, true);
                2
            }
            0x0E => {
                // CLI
                self.set_flag(Self::CC_I, false);
                2
            }
            0x0F => {
                // SEI
                self.set_flag(Self::CC_I, true);
                2
            }
            0x10 => {
                // SBA
                self.a = self.alu_sub(self.a, self.b, 0);
                2
            }
            0x11 => {
                // CBA
                let _ = self.alu_sub(self.a, self.b, 0);
                2
            }
            0x16 => {
                // TAB
                self.b = self.a;
                self.set_nz(self.b);
                self.set_flag(Self::CC_V, false);
                2
            }
            0x17 => {
                // TBA
                self.a = self.b;
                self.set_nz(self.a);
                self.set_flag(Self::CC_V, false);
                2
            }
            0x19 => {
                // DAA
                self.alu_daa();
                2
            }
            0x1B => {
                // ABA
                self.a = self.alu_add(self.a, self.b, 0);
                2
            }

            // 0x20..=0x2F: Branches
            0x20 => self.branch(bus, true), // BRA
            0x22 => self.branch(bus, !self.flag(Self::CC_C) && !self.flag(Self::CC_Z)), // BHI
            0x23 => self.branch(bus, self.flag(Self::CC_C) || self.flag(Self::CC_Z)), // BLS
            0x24 => self.branch(bus, !self.flag(Self::CC_C)), // BCC
            0x25 => self.branch(bus, self.flag(Self::CC_C)), // BCS
            0x26 => self.branch(bus, !self.flag(Self::CC_Z)), // BNE
            0x27 => self.branch(bus, self.flag(Self::CC_Z)), // BEQ
            0x28 => self.branch(bus, !self.flag(Self::CC_V)), // BVC
            0x29 => self.branch(bus, self.flag(Self::CC_V)), // BVS
            0x2A => self.branch(bus, !self.flag(Self::CC_N)), // BPL
            0x2B => self.branch(bus, self.flag(Self::CC_N)), // BMI
            0x2C => self.branch(bus, self.flag(Self::CC_N) == self.flag(Self::CC_V)), // BGE
            0x2D => self.branch(bus, self.flag(Self::CC_N) != self.flag(Self::CC_V)), // BLT
            0x2E => self.branch(
                bus,
                !self.flag(Self::CC_Z) && (self.flag(Self::CC_N) == self.flag(Self::CC_V)),
            ), // BGT
            0x2F => self.branch(
                bus,
                self.flag(Self::CC_Z) || (self.flag(Self::CC_N) != self.flag(Self::CC_V)),
            ), // BLE

            // 0x30..=0x3F: Stack and system control
            0x30 => {
                // TSX
                self.x = self.sp.wrapping_add(1);
                4
            }
            0x31 => {
                // INS
                self.sp = self.sp.wrapping_add(1);
                4
            }
            0x32 => {
                // PULA
                self.a = self.pull8(bus);
                4
            }
            0x33 => {
                // PULB
                self.b = self.pull8(bus);
                4
            }
            0x34 => {
                // DES
                self.sp = self.sp.wrapping_sub(1);
                4
            }
            0x35 => {
                // TXS
                self.sp = self.x.wrapping_sub(1);
                4
            }
            0x36 => {
                // PSHA
                self.push8(bus, self.a);
                4
            }
            0x37 => {
                // PSHB
                self.push8(bus, self.b);
                4
            }
            0x39 => {
                // RTS
                self.pc = self.pull16(bus);
                5
            }
            0x3B => {
                // RTI
                self.cc = self.pull8(bus) | Self::CC_FIXED;
                self.b = self.pull8(bus);
                self.a = self.pull8(bus);
                self.x = self.pull16(bus);
                self.pc = self.pull16(bus);
                10
            }
            0x3E => {
                // WAI
                self.push_interrupt_frame(bus);
                self.wai = true;
                9
            }
            0x3F => {
                // SWI
                self.push_interrupt_frame(bus);
                self.cc |= Self::CC_I;
                self.pc = Self::read16(bus, 0xFFFA);
                12
            }

            // 0x40..=0x4F: Unary ops on A
            0x40 => {
                self.a = self.alu_neg(self.a);
                2
            }
            0x43 => {
                self.a = self.alu_com(self.a);
                2
            }
            0x44 => {
                self.a = self.alu_lsr(self.a);
                2
            }
            0x46 => {
                self.a = self.alu_ror(self.a);
                2
            }
            0x47 => {
                self.a = self.alu_asr(self.a);
                2
            }
            0x48 => {
                self.a = self.alu_asl(self.a);
                2
            }
            0x49 => {
                self.a = self.alu_rol(self.a);
                2
            }
            0x4A => {
                self.a = self.alu_dec(self.a);
                2
            }
            0x4C => {
                self.a = self.alu_inc(self.a);
                2
            }
            0x4D => {
                self.alu_tst(self.a);
                2
            }
            0x4F => {
                self.a = self.alu_clr();
                2
            }

            // 0x50..=0x5F: Unary ops on B
            0x50 => {
                self.b = self.alu_neg(self.b);
                2
            }
            0x53 => {
                self.b = self.alu_com(self.b);
                2
            }
            0x54 => {
                self.b = self.alu_lsr(self.b);
                2
            }
            0x56 => {
                self.b = self.alu_ror(self.b);
                2
            }
            0x57 => {
                self.b = self.alu_asr(self.b);
                2
            }
            0x58 => {
                self.b = self.alu_asl(self.b);
                2
            }
            0x59 => {
                self.b = self.alu_rol(self.b);
                2
            }
            0x5A => {
                self.b = self.alu_dec(self.b);
                2
            }
            0x5C => {
                self.b = self.alu_inc(self.b);
                2
            }
            0x5D => {
                self.alu_tst(self.b);
                2
            }
            0x5F => {
                self.b = self.alu_clr();
                2
            }

            // 0x60..=0x6F: Indexed unary ops and JMP
            0x60 | 0x63 | 0x64 | 0x66 | 0x67 | 0x68 | 0x69 | 0x6A | 0x6C | 0x6D | 0x6E | 0x6F => {
                let ea = self.ea_idx(bus);
                match op & 0x0F {
                    0x00 => {
                        let v = bus.read(ea);
                        let r = self.alu_neg(v);
                        bus.write(ea, r);
                        7
                    }
                    0x03 => {
                        let v = bus.read(ea);
                        let r = self.alu_com(v);
                        bus.write(ea, r);
                        7
                    }
                    0x04 => {
                        let v = bus.read(ea);
                        let r = self.alu_lsr(v);
                        bus.write(ea, r);
                        7
                    }
                    0x06 => {
                        let v = bus.read(ea);
                        let r = self.alu_ror(v);
                        bus.write(ea, r);
                        7
                    }
                    0x07 => {
                        let v = bus.read(ea);
                        let r = self.alu_asr(v);
                        bus.write(ea, r);
                        7
                    }
                    0x08 => {
                        let v = bus.read(ea);
                        let r = self.alu_asl(v);
                        bus.write(ea, r);
                        7
                    }
                    0x09 => {
                        let v = bus.read(ea);
                        let r = self.alu_rol(v);
                        bus.write(ea, r);
                        7
                    }
                    0x0A => {
                        let v = bus.read(ea);
                        let r = self.alu_dec(v);
                        bus.write(ea, r);
                        7
                    }
                    0x0C => {
                        let v = bus.read(ea);
                        let r = self.alu_inc(v);
                        bus.write(ea, r);
                        7
                    }
                    0x0D => {
                        let v = bus.read(ea);
                        self.alu_tst(v);
                        7
                    }
                    0x0E => {
                        self.pc = ea;
                        4
                    }
                    _ => {
                        let r = self.alu_clr();
                        bus.write(ea, r);
                        7
                    }
                }
            }

            // 0x70..=0x7F: Extended unary ops and JMP
            0x70 | 0x73 | 0x74 | 0x76 | 0x77 | 0x78 | 0x79 | 0x7A | 0x7C | 0x7D | 0x7E | 0x7F => {
                let ea = self.ea_ext(bus);
                match op & 0x0F {
                    0x00 => {
                        let v = bus.read(ea);
                        let r = self.alu_neg(v);
                        bus.write(ea, r);
                        6
                    }
                    0x03 => {
                        let v = bus.read(ea);
                        let r = self.alu_com(v);
                        bus.write(ea, r);
                        6
                    }
                    0x04 => {
                        let v = bus.read(ea);
                        let r = self.alu_lsr(v);
                        bus.write(ea, r);
                        6
                    }
                    0x06 => {
                        let v = bus.read(ea);
                        let r = self.alu_ror(v);
                        bus.write(ea, r);
                        6
                    }
                    0x07 => {
                        let v = bus.read(ea);
                        let r = self.alu_asr(v);
                        bus.write(ea, r);
                        6
                    }
                    0x08 => {
                        let v = bus.read(ea);
                        let r = self.alu_asl(v);
                        bus.write(ea, r);
                        6
                    }
                    0x09 => {
                        let v = bus.read(ea);
                        let r = self.alu_rol(v);
                        bus.write(ea, r);
                        6
                    }
                    0x0A => {
                        let v = bus.read(ea);
                        let r = self.alu_dec(v);
                        bus.write(ea, r);
                        6
                    }
                    0x0C => {
                        let v = bus.read(ea);
                        let r = self.alu_inc(v);
                        bus.write(ea, r);
                        6
                    }
                    0x0D => {
                        let v = bus.read(ea);
                        self.alu_tst(v);
                        6
                    }
                    0x0E => {
                        self.pc = ea;
                        3
                    }
                    _ => {
                        let r = self.alu_clr();
                        bus.write(ea, r);
                        6
                    }
                }
            }

            // 0x80..=0xBF: Accumulator A, CPX, LDS, STS, BSR/JSR
            0x80..=0xBF => self.exec_group_a(op, bus),

            // 0xC0..=0xFF: Accumulator B, LDX, STX
            0xC0..=0xFF => self.exec_group_b(op, bus),

            // Undocumented / unimplemented opcodes behave as 2-cycle NOPs.
            _ => 2,
        };

        self.cycles += u64::from(cyc);
        cyc
    }

    fn exec_group_a(&mut self, op: u8, bus: &mut impl M6800Bus) -> u32 {
        let mode = (op >> 4) & 3; // 0=IMM, 1=DIR, 2=IDX, 3=EXT
        let lo = op & 0x0F;

        // Special 16-bit and control ops in 0x8C..=0xBF
        match lo {
            0x07 => {
                // STAA (DIR/IDX/EXT)
                let (ea, cyc) = match mode {
                    1 => (self.ea_dir(bus), 4),
                    2 => (self.ea_idx(bus), 6),
                    3 => (self.ea_ext(bus), 5),
                    _ => return 2,
                };
                self.set_nz(self.a);
                self.set_flag(Self::CC_V, false);
                bus.write(ea, self.a);
                return cyc;
            }
            0x0C => {
                // CPX
                let (m, cyc) = match mode {
                    0 => (self.fetch16(bus), 3),
                    1 => {
                        let ea = self.ea_dir(bus);
                        (Self::read16(bus, ea), 4)
                    }
                    2 => {
                        let ea = self.ea_idx(bus);
                        (Self::read16(bus, ea), 6)
                    }
                    _ => {
                        let ea = self.ea_ext(bus);
                        (Self::read16(bus, ea), 5)
                    }
                };
                self.alu_cpx(m);
                return cyc;
            }
            0x0D => {
                // BSR (0x8D) / JSR IDX (0xAD) / JSR EXT (0xBD)
                return match mode {
                    0 => {
                        let rel = self.fetch8(bus) as i8;
                        self.push16(bus, self.pc);
                        self.pc = self.pc.wrapping_add(i16::from(rel) as u16);
                        8
                    }
                    2 => {
                        let ea = self.ea_idx(bus);
                        self.push16(bus, self.pc);
                        self.pc = ea;
                        8
                    }
                    3 => {
                        let ea = self.ea_ext(bus);
                        self.push16(bus, self.pc);
                        self.pc = ea;
                        9
                    }
                    _ => 2,
                };
            }
            0x0E => {
                // LDS
                let (v, cyc) = match mode {
                    0 => (self.fetch16(bus), 3),
                    1 => {
                        let ea = self.ea_dir(bus);
                        (Self::read16(bus, ea), 4)
                    }
                    2 => {
                        let ea = self.ea_idx(bus);
                        (Self::read16(bus, ea), 6)
                    }
                    _ => {
                        let ea = self.ea_ext(bus);
                        (Self::read16(bus, ea), 5)
                    }
                };
                self.sp = v;
                self.set_nz16(v);
                self.set_flag(Self::CC_V, false);
                return cyc;
            }
            0x0F => {
                // STS (DIR/IDX/EXT)
                let (ea, cyc) = match mode {
                    1 => (self.ea_dir(bus), 5),
                    2 => (self.ea_idx(bus), 7),
                    3 => (self.ea_ext(bus), 6),
                    _ => return 2,
                };
                self.set_nz16(self.sp);
                self.set_flag(Self::CC_V, false);
                Self::write16(bus, ea, self.sp);
                return cyc;
            }
            _ => {}
        }

        let (m, cyc) = match mode {
            0 => (self.fetch8(bus), 2),
            1 => {
                let ea = self.ea_dir(bus);
                (bus.read(ea), 3)
            }
            2 => {
                let ea = self.ea_idx(bus);
                (bus.read(ea), 5)
            }
            _ => {
                let ea = self.ea_ext(bus);
                (bus.read(ea), 4)
            }
        };

        match lo {
            0x00 => self.a = self.alu_sub(self.a, m, 0), // SUBA
            0x01 => {
                let _ = self.alu_sub(self.a, m, 0); // CMPA
            }
            0x02 => {
                let c = u8::from(self.flag(Self::CC_C));
                self.a = self.alu_sub(self.a, m, c); // SBCA
            }
            0x04 => {
                self.a &= m; // ANDA
                self.set_nz(self.a);
                self.set_flag(Self::CC_V, false);
            }
            0x05 => {
                let r = self.a & m; // BITA
                self.set_nz(r);
                self.set_flag(Self::CC_V, false);
            }
            0x06 => {
                self.a = m; // LDAA
                self.set_nz(self.a);
                self.set_flag(Self::CC_V, false);
            }
            0x08 => {
                self.a ^= m; // EORA
                self.set_nz(self.a);
                self.set_flag(Self::CC_V, false);
            }
            0x09 => {
                let c = u8::from(self.flag(Self::CC_C));
                self.a = self.alu_add(self.a, m, c); // ADCA
            }
            0x0A => {
                self.a |= m; // ORAA
                self.set_nz(self.a);
                self.set_flag(Self::CC_V, false);
            }
            0x0B => self.a = self.alu_add(self.a, m, 0), // ADDA
            _ => {}
        }
        cyc
    }

    fn exec_group_b(&mut self, op: u8, bus: &mut impl M6800Bus) -> u32 {
        let mode = (op >> 4) & 3; // 0=IMM, 1=DIR, 2=IDX, 3=EXT
        let lo = op & 0x0F;

        match lo {
            0x07 => {
                // STAB (DIR/IDX/EXT)
                let (ea, cyc) = match mode {
                    1 => (self.ea_dir(bus), 4),
                    2 => (self.ea_idx(bus), 6),
                    3 => (self.ea_ext(bus), 5),
                    _ => return 2,
                };
                self.set_nz(self.b);
                self.set_flag(Self::CC_V, false);
                bus.write(ea, self.b);
                return cyc;
            }
            0x0E => {
                // LDX
                let (v, cyc) = match mode {
                    0 => (self.fetch16(bus), 3),
                    1 => {
                        let ea = self.ea_dir(bus);
                        (Self::read16(bus, ea), 4)
                    }
                    2 => {
                        let ea = self.ea_idx(bus);
                        (Self::read16(bus, ea), 6)
                    }
                    _ => {
                        let ea = self.ea_ext(bus);
                        (Self::read16(bus, ea), 5)
                    }
                };
                self.x = v;
                self.set_nz16(v);
                self.set_flag(Self::CC_V, false);
                return cyc;
            }
            0x0F => {
                // STX (DIR/IDX/EXT)
                let (ea, cyc) = match mode {
                    1 => (self.ea_dir(bus), 5),
                    2 => (self.ea_idx(bus), 7),
                    3 => (self.ea_ext(bus), 6),
                    _ => return 2,
                };
                self.set_nz16(self.x);
                self.set_flag(Self::CC_V, false);
                Self::write16(bus, ea, self.x);
                return cyc;
            }
            0x03 | 0x0C | 0x0D => return 2,
            _ => {}
        }

        let (m, cyc) = match mode {
            0 => (self.fetch8(bus), 2),
            1 => {
                let ea = self.ea_dir(bus);
                (bus.read(ea), 3)
            }
            2 => {
                let ea = self.ea_idx(bus);
                (bus.read(ea), 5)
            }
            _ => {
                let ea = self.ea_ext(bus);
                (bus.read(ea), 4)
            }
        };

        match lo {
            0x00 => self.b = self.alu_sub(self.b, m, 0), // SUBB
            0x01 => {
                let _ = self.alu_sub(self.b, m, 0); // CMPB
            }
            0x02 => {
                let c = u8::from(self.flag(Self::CC_C));
                self.b = self.alu_sub(self.b, m, c); // SBCB
            }
            0x04 => {
                self.b &= m; // ANDB
                self.set_nz(self.b);
                self.set_flag(Self::CC_V, false);
            }
            0x05 => {
                let r = self.b & m; // BITB
                self.set_nz(r);
                self.set_flag(Self::CC_V, false);
            }
            0x06 => {
                self.b = m; // LDAB
                self.set_nz(self.b);
                self.set_flag(Self::CC_V, false);
            }
            0x08 => {
                self.b ^= m; // EORB
                self.set_nz(self.b);
                self.set_flag(Self::CC_V, false);
            }
            0x09 => {
                let c = u8::from(self.flag(Self::CC_C));
                self.b = self.alu_add(self.b, m, c); // ADCB
            }
            0x0A => {
                self.b |= m; // ORAB
                self.set_nz(self.b);
                self.set_flag(Self::CC_V, false);
            }
            0x0B => self.b = self.alu_add(self.b, m, 0), // ADDB
            _ => {}
        }
        cyc
    }
}

impl Default for M6800Cpu {
    fn default() -> Self {
        Self::new()
    }
}

impl Stateful for M6800Cpu {
    fn state(&mut self, io: &mut StateIo) {
        self.a.state(io);
        self.b.state(io);
        self.x.state(io);
        self.sp.state(io);
        self.pc.state(io);
        self.cc.state(io);
        self.wai.state(io);
        self.irq_line.state(io);
        self.nmi_pending.state(io);
        self.nmi_prev.state(io);
        self.cycles.state(io);
    }
}

/// Complete Williams 1st-Generation sound board (MC6808 + RAM + PIA2 + MC1408 DAC).
pub struct WilliamsSoundBoard {
    rom: Vec<u8>,
    ram: [u8; 256],
    ram_mask: usize,
    cpu: M6800Cpu,
    pia: Pia6821,
    dac_level: u8,
    cycle_credit: i32,
    sample_accum: u32,
    dc_prev_in: i32,
    dc_prev_out: i32,
    samples: Vec<i16>,
}

impl WilliamsSoundBoard {
    /// Creates a new Williams sound board from a 64 KiB `soundcpu` ROM image.
    ///
    /// Set `extended_ram` to `false` for Defender (128B internal RAM) or `true`
    /// for Stargate, Joust, Robotron, and Bubbles (128B internal + 128B MC6810).
    #[must_use]
    pub fn new(rom_image: &[u8], extended_ram: bool) -> Self {
        let mut rom = vec![0u8; 0x10000];
        let len = rom_image.len().min(0x10000);
        rom[..len].copy_from_slice(&rom_image[..len]);

        let mut board = Self {
            rom,
            ram: [0; 256],
            ram_mask: if extended_ram { 0xFF } else { 0x7F },
            cpu: M6800Cpu::new(),
            pia: Pia6821::new(),
            dac_level: 0x80,
            cycle_credit: 0,
            sample_accum: 0,
            dc_prev_in: 0,
            dc_prev_out: 0,
            samples: Vec::with_capacity(800),
        };
        board.reset();
        board
    }

    /// Resets the sound CPU, RAM, PIA2, and DAC filter state.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.pia.reset();
        self.pia.set_port_b_input(0xFF);
        self.pia.set_cb1(false);
        self.dac_level = 0x80;
        self.cycle_credit = 0;
        self.sample_accum = 0;
        self.dc_prev_in = 0;
        self.dc_prev_out = 0;
        self.samples.clear();

        let mut cpu = std::mem::take(&mut self.cpu);
        {
            let mut bus = SoundBus { board: self };
            cpu.reset(&mut bus);
        }
        self.cpu = cpu;
    }

    /// Delivers a 6-bit command byte from Main PIA1 Port B into Sound PIA2.
    pub fn write_command(&mut self, data: u8) {
        let val = data | 0xC0;
        self.pia.set_port_b_input(val);
        self.pia.set_cb1(val != 0xFF);
        self.cpu.set_irq(self.pia.irq());
    }

    /// Clears the per-frame DAC sample buffer before running a new frame.
    pub fn begin_frame(&mut self) {
        self.samples.clear();
    }

    /// Runs the sound CPU for `cycles` E-cycles and captures DAC audio samples.
    pub fn run_cycles(&mut self, cycles: u32) {
        self.cycle_credit += cycles as i32;
        while self.cycle_credit > 0 {
            self.cpu.set_irq(self.pia.irq());
            let mut cpu = std::mem::take(&mut self.cpu);
            let ran = {
                let mut bus = SoundBus { board: self };
                cpu.step(&mut bus)
            };
            self.cpu = cpu;
            self.cpu.set_irq(self.pia.irq());

            self.sample_accum += ran;
            while self.sample_accum >= DAC_SAMPLE_DIV {
                self.sample_accum -= DAC_SAMPLE_DIV;
                self.push_dac_sample();
            }

            self.cycle_credit -= ran as i32;
        }
    }

    /// Captures one DC-blocked mono sample from the 8-bit MC1408 DAC.
    #[inline]
    fn push_dac_sample(&mut self) {
        // The MC1408 at 0.25 (MAME's `williams.cpp`).
        let x = (i32::from(self.dac_level) - 128) * route(0.25, DAC);
        // Single-pole high-pass DC blocker: y[n] = x[n] - x[n-1] + 0.996 * y[n-1].
        let y = x - self.dc_prev_in + ((self.dc_prev_out * 255) >> 8);
        self.dc_prev_in = x;
        self.dc_prev_out = y;
        let out = y.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
        self.samples.push(out);
    }

    /// Returns the mono DAC samples generated during the current frame.
    #[inline]
    #[must_use]
    pub fn audio(&self) -> &[i16] {
        &self.samples
    }

    fn bus_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x00FF => {
                if usize::from(addr) <= self.ram_mask {
                    self.ram[usize::from(addr)]
                } else {
                    0xFF
                }
            }
            0x0400..=0x0403 | 0x8400..=0x8403 => self.pia.read(addr & 3, None, None),
            0xB000..=0xFFFF => self.rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn bus_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x00FF => {
                if usize::from(addr) <= self.ram_mask {
                    self.ram[usize::from(addr)] = val;
                }
            }
            0x0400..=0x0403 | 0x8400..=0x8403 => {
                let ev = self.pia.write(addr & 3, val);
                if let Some(dac) = ev.port_a {
                    self.dac_level = dac;
                }
            }
            _ => {}
        }
    }
}

struct SoundBus<'a> {
    board: &'a mut WilliamsSoundBoard,
}

impl M6800Bus for SoundBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.board.bus_read(addr)
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.board.bus_write(addr, val);
    }
}

impl Stateful for WilliamsSoundBoard {
    fn state(&mut self, io: &mut StateIo) {
        self.ram.state(io);
        self.cpu.state(io);
        self.pia.state(io);
        self.dac_level.state(io);
        self.cycle_credit.state(io);
        self.sample_accum.state(io);
        self.dc_prev_in.state(io);
        self.dc_prev_out.state(io);
    }
}
