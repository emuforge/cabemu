//! Motorola MC6821 Peripheral Interface Adapter (PIA) with full CA2/CB2
//! output and handshake tracking for Williams extended and 2nd-generation
//! arcade boards (including Sinistar / PlayBall HC55516 CVSD speech control
//! and Williams 2nd-Gen bidirectional sound handshaking).

use forge_state::{StateIo, Stateful};

/// Output notifications emitted by [`ExtPia6821::read`] and [`ExtPia6821::write`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PiaEvent {
    /// New Port A output pin levels if Port A output data register was written.
    pub port_a: Option<u8>,
    /// New Port B output pin levels if Port B output data register was written.
    pub port_b: Option<u8>,
    /// New CA2 output level if CA2 changed (or pulsed).
    pub ca2: Option<bool>,
    /// New CB2 output level if CB2 changed (or pulsed).
    pub cb2: Option<bool>,
    /// `true` when CA2 produced a single-cycle E-strobe pulse (low then high).
    pub ca2_strobe: bool,
    /// `true` when CB2 produced a single-cycle E-strobe pulse (low then high).
    pub cb2_strobe: bool,
}

/// Motorola MC6821 PIA supporting CA2/CB2 output, handshake, and E-strobe modes.
#[derive(Clone, Debug)]
pub struct ExtPia6821 {
    ora: u8,
    ddra: u8,
    cra: u8,
    orb: u8,
    ddrb: u8,
    crb: u8,

    in_a: u8,
    in_b: u8,
    in_a_override_mask: u8,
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

impl ExtPia6821 {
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
            in_a_override_mask: 0x00,
            ca1: false,
            ca2: false,
            cb1: false,
            cb2: false,
            ca2_out: true,
            cb2_out: true,
            irq_a1: false,
            irq_a2: false,
            irq_b1: false,
            irq_b2: false,
        };
        pia.reset();
        pia
    }

    /// Configures a mask of Port A bits where external input overrides output latches
    /// (used by Williams 2nd-Gen `inferno` sound PIA2).
    pub fn set_port_a_input_override_mask(&mut self, mask: u8) {
        self.in_a_override_mask = mask;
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

    /// Returns `true` when either IRQA or IRQB is asserted.
    #[inline]
    #[must_use]
    pub fn irq(&self) -> bool {
        self.irq_a() || self.irq_b()
    }

    /// Returns the current CA2 output pin level.
    #[inline]
    #[must_use]
    pub fn ca2_out(&self) -> bool {
        self.ca2_out
    }

    /// Returns the current CB2 output pin level.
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

    /// Drives the CA1 control input line and returns any resulting CA2 handshake change.
    pub fn set_ca1(&mut self, state: bool) -> PiaEvent {
        let mut ev = PiaEvent::default();
        if state != self.ca1 {
            self.ca1 = state;
            let rising = (self.cra & 0x02) != 0;
            if state == rising {
                self.irq_a1 = true;
                if (self.cra & 0x38) == 0x20 && !self.ca2_out {
                    self.ca2_out = true;
                    ev.ca2 = Some(true);
                }
            }
        }
        ev
    }

    /// Drives the CA2 control input line (effective when CA2 is configured as input).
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

    /// Drives the CB1 control input line and returns any resulting CB2 handshake change.
    pub fn set_cb1(&mut self, state: bool) -> PiaEvent {
        let mut ev = PiaEvent::default();
        if state != self.cb1 {
            self.cb1 = state;
            let rising = (self.crb & 0x02) != 0;
            if state == rising {
                self.irq_b1 = true;
                if (self.crb & 0x38) == 0x20 && !self.cb2_out {
                    self.cb2_out = true;
                    ev.cb2 = Some(true);
                }
            }
        }
        ev
    }

    /// Drives the CB2 control input line (effective when CB2 is configured as input).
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

    /// Reads one of the 4 PIA registers (`offset & 3`) and returns `(value, event)`.
    pub fn read(&mut self, offset: u16, live_a: Option<u8>, live_b: Option<u8>) -> (u8, PiaEvent) {
        let mut ev = PiaEvent::default();
        let val = match offset & 3 {
            0 => {
                if (self.cra & 0x04) != 0 {
                    self.irq_a1 = false;
                    self.irq_a2 = false;
                    match self.cra & 0x38 {
                        0x20 => {
                            if self.ca2_out {
                                self.ca2_out = false;
                                ev.ca2 = Some(false);
                            }
                        }
                        0x28 => {
                            self.ca2_out = true;
                            ev.ca2_strobe = true;
                            ev.ca2 = Some(true);
                        }
                        _ => {}
                    }
                    let pin_a = live_a.unwrap_or(self.in_a);
                    let eff_ddr = self.ddra & !self.in_a_override_mask;
                    (self.ora & eff_ddr) | (pin_a & !eff_ddr)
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
        };
        (val, ev)
    }

    /// Writes one of the 4 PIA registers (`offset & 3`) and returns any output events.
    pub fn write(&mut self, offset: u16, val: u8) -> PiaEvent {
        let mut ev = PiaEvent::default();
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
                    let next = (self.cra & 0x08) != 0;
                    if next != self.ca2_out {
                        self.ca2_out = next;
                        ev.ca2 = Some(next);
                    }
                } else if (self.cra & 0x38) == 0x28 && !self.ca2_out {
                    self.ca2_out = true;
                    ev.ca2 = Some(true);
                }
            }
            2 => {
                if (self.crb & 0x04) != 0 {
                    self.orb = val;
                    ev.port_b = Some(self.orb & self.ddrb);
                    match self.crb & 0x38 {
                        0x20 => {
                            if self.cb2_out {
                                self.cb2_out = false;
                                ev.cb2 = Some(false);
                            }
                        }
                        0x28 => {
                            self.cb2_out = true;
                            ev.cb2_strobe = true;
                            ev.cb2 = Some(true);
                        }
                        _ => {}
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
                } else if (self.crb & 0x38) == 0x28 && !self.cb2_out {
                    self.cb2_out = true;
                    ev.cb2 = Some(true);
                }
            }
        }
        ev
    }
}

impl Default for ExtPia6821 {
    fn default() -> Self {
        Self::new()
    }
}

impl Stateful for ExtPia6821 {
    fn state(&mut self, io: &mut StateIo) {
        self.ora.state(io);
        self.ddra.state(io);
        self.cra.state(io);
        self.orb.state(io);
        self.ddrb.state(io);
        self.crb.state(io);
        self.in_a.state(io);
        self.in_b.state(io);
        self.in_a_override_mask.state(io);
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
