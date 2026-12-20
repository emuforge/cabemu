//! The Motorola 6821 PIA, from Motorola's data sheet. A read or a write that strobes CA2 or CB2
//! for one E clock leaves a mark that the board takes as a pulse.

use forge_state::{StateIo, Stateful};

/// One half: port A with CA1 and CA2, or port B with CB1 and CB2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Half {
    out: u8,
    ddr: u8,
    /// The control register without its two flags.
    control: u8,
    flag1: bool,
    flag2: bool,
    pins: u8,
    c1: bool,
    /// The level of C2, as an input or as an output.
    c2: bool,
    strobed: bool,
}

impl Half {
    const IRQ1_ON: u8 = 1;
    const RISING1: u8 = 2;
    const DATA: u8 = 4;
    const BIT3: u8 = 8;
    const BIT4: u8 = 16;
    const C2_OUT: u8 = 32;

    /// The levels that the port gives its pins; those that are inputs are pulled up.
    pub fn out(&self) -> u8 {
        self.out & self.ddr | !self.ddr
    }

    /// C2's level.
    pub fn c2(&self) -> bool {
        self.c2
    }

    /// Whether C2 went low and high again since the last call.
    pub fn take_strobe(&mut self) -> bool {
        std::mem::take(&mut self.strobed)
    }

    /// The interrupt output.
    pub fn irq(&self) -> bool {
        let two = self.control & (Self::C2_OUT | Self::BIT3) == Self::BIT3;
        self.flag1 && self.control & Self::IRQ1_ON != 0 || self.flag2 && two
    }

    /// The levels at the port's pins.
    pub fn set_pins(&mut self, value: u8) {
        self.pins = value;
    }

    /// C1's level.
    pub fn set_c1(&mut self, level: bool) {
        if level != self.c1 && level == (self.control & Self::RISING1 != 0) {
            self.flag1 = true;
            // A handshake ends.
            if self.control & (Self::C2_OUT | Self::BIT4 | Self::BIT3) == Self::C2_OUT {
                self.c2 = true;
            }
        }
        self.c1 = level;
    }

    /// C2's level from outside, where it is an input.
    pub fn set_c2(&mut self, level: bool) {
        if self.control & Self::C2_OUT == 0 {
            self.flag2 |= level != self.c2 && level == (self.control & Self::BIT4 != 0);
            self.c2 = level;
        }
    }

    fn start_handshake(&mut self) {
        match self.control & (Self::C2_OUT | Self::BIT4 | Self::BIT3) {
            0x20 => self.c2 = false,
            0x28 => self.strobed = true,
            _ => {}
        }
    }

    fn data(&self) -> u8 {
        self.out & self.ddr | self.pins & !self.ddr
    }

    fn read_control(&self) -> u8 {
        self.control | u8::from(self.flag2) << 6 | u8::from(self.flag1) << 7
    }

    fn write_control(&mut self, value: u8) {
        self.control = value & 0x3F;
        if value & Self::C2_OUT != 0 {
            self.c2 = value & Self::BIT4 == 0 || value & Self::BIT3 != 0;
            self.flag2 = false;
        }
    }
}

/// The chip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pia {
    /// Port A, CA1 and CA2.
    pub a: Half,
    /// Port B, CB1 and CB2.
    pub b: Half,
}

impl Pia {
    /// The reset pin.
    pub fn reset(&mut self) {
        for half in [&mut self.a, &mut self.b] {
            *half = Half { pins: half.pins, c1: half.c1, ..Half::default() };
        }
    }

    /// Reads register `reg`.
    pub fn read(&mut self, reg: u16) -> u8 {
        let port_b = reg & 2 != 0;
        let h = if port_b { &mut self.b } else { &mut self.a };
        if reg & 1 != 0 {
            return h.read_control();
        }
        if h.control & Half::DATA == 0 {
            return h.ddr;
        }
        (h.flag1, h.flag2) = (false, false);
        if !port_b {
            h.start_handshake();
        }
        h.data()
    }

    /// Writes register `reg`.
    pub fn write(&mut self, reg: u16, value: u8) {
        let port_b = reg & 2 != 0;
        let h = if port_b { &mut self.b } else { &mut self.a };
        if reg & 1 != 0 {
            h.write_control(value);
        } else if h.control & Half::DATA == 0 {
            h.ddr = value;
        } else {
            h.out = value;
            if port_b {
                h.start_handshake();
            }
        }
    }
}

impl Stateful for Half {
    fn state(&mut self, io: &mut StateIo) {
        crate::state_all!(
            io,
            self.out,
            self.ddr,
            self.control,
            self.flag1,
            self.flag2,
            self.pins,
            self.c1,
            self.c2,
            self.strobed
        );
    }
}

impl Stateful for Pia {
    fn state(&mut self, io: &mut StateIo) {
        self.a.state(io);
        self.b.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_edge_on_c1_sets_the_flag_that_reading_the_port_clears() {
        let mut p = Pia::default();
        // Data register, interrupt on the rising edge.
        p.write(1, 0x07);
        p.a.set_pins(0x5A);
        p.a.set_c1(true);
        assert!(p.a.irq());
        assert_eq!(p.read(1), 0x87);
        assert_eq!(p.read(0), 0x5A);
        assert!(!p.a.irq());
        p.a.set_c1(false);
        assert!(!p.a.irq());
    }

    #[test]
    fn a_write_to_port_b_lowers_cb2_until_cb1_answers() {
        let mut p = Pia::default();
        p.write(2, 0xFF);
        p.write(3, 0x24);
        assert!(p.b.c2());
        p.write(2, 0x12);
        assert_eq!((p.b.out(), p.b.c2()), (0x12, false));
        p.b.set_c1(true);
        assert!(!p.b.c2());
        p.b.set_c1(false);
        assert!(p.b.c2());
    }

    #[test]
    fn a_strobe_is_seen_once() {
        let mut p = Pia::default();
        p.write(1, 0x2C);
        p.read(0);
        assert!(p.a.c2() && p.a.take_strobe() && !p.a.take_strobe());
    }
}
