//! Hitachi HD647180X (Z180 MCU) peripheral wrapper for Toaplan `ghox` and `tekipaki`.
//!
//! Wraps `forge_z80::Cpu::new_z180()` with the HD647180X 20-bit MMU (`CBAR`,
//! `CBR`, `BBR`), internal I/O relocation (`ICR`), programmable reload timers
//! (`PRT0`/`PRT1` with interrupt vector generation via `IL`), 512-byte internal
//! RAM (`0x0FE00..=0x0FFFF` / `RMCR` window), and internal parallel I/O ports
//! (`PA..PG` at `0xFE60..=0xFE76` and `0x00E0..=0x00FF`).

use forge_state::{StateIo, Stateful};

/// Internal peripheral state of the Hitachi HD647180X microcontroller.
#[derive(Clone, Debug)]
pub struct Hd647180Peripherals {
    /// Internal 512-byte on-chip SRAM.
    pub iram: [u8; 512],
    /// Common Base Register (`0x38`): physical 4 KiB page offset for Common Area 1.
    pub cbr: u8,
    /// Bank Base Register (`0x39`): physical 4 KiB page offset for Bank Area.
    pub bbr: u8,
    /// Common/Bank Area Register (`0x3A`): `[CA3..0 | BA3..0]`, reset `0xF0`.
    pub cbar: u8,
    /// I/O Control Register (`0x3F`): bits 7..6 select 64-byte internal I/O base.
    pub icr: u8,
    /// Interrupt Vector Low register (`0x33`, bits 7..5).
    pub il: u8,
    /// Interrupt/Trap Control (`0x34`).
    pub itc: u8,
    /// DMA/WAIT Control Register (`0x32`).
    pub dcntl: u8,
    /// Refresh Control Register (`0x36`).
    pub rcr: u8,
    /// Timer Control Register (`0x10`): TDE0/1, TIE0/1, TIF0/1.
    pub tcr: u8,
    /// PRT0 down-counter and reload register.
    pub tmdr0: u16,
    /// PRT0 reload latch.
    pub rldr0: u16,
    /// PRT1 down-counter and reload register.
    pub tmdr1: u16,
    /// PRT1 reload latch.
    pub rldr1: u16,
    /// Prescaler divider (`clock / 20` per Z180 datasheet).
    pub timer_prescale: u32,
    /// Flag indicating TCR was read prior to reading TMDR0/1 (clears TIF0/1).
    pub tcr_read: bool,
    /// Internal RAM Control Register (RMCR): bit 7 enables internal RAM.
    pub rmcr: u8,
    /// Parallel port data direction registers (Ports A..G).
    pub ddr: [u8; 7],
    /// Parallel port output latches (Ports A..G).
    pub port_out: [u8; 7],
    /// Pending internal PRT0 interrupt request.
    pub prt0_irq: bool,
    /// Pending internal PRT1 interrupt request.
    pub prt1_irq: bool,
    /// External INT0 line state (used by YM3812 IRQ in `tekipaki`).
    pub ext_int0: bool,
}

impl Default for Hd647180Peripherals {
    fn default() -> Self {
        Self::new()
    }
}

impl Hd647180Peripherals {
    /// Creates freshly reset HD647180X internal peripheral state.
    #[must_use]
    pub fn new() -> Self {
        let mut s = Self {
            iram: [0; 512],
            cbr: 0,
            bbr: 0,
            cbar: 0xF0,
            icr: 0x00,
            il: 0x00,
            itc: 0x01,
            dcntl: 0x00,
            rcr: 0x00,
            tcr: 0x00,
            tmdr0: 0xFFFF,
            rldr0: 0xFFFF,
            tmdr1: 0xFFFF,
            rldr1: 0xFFFF,
            timer_prescale: 0,
            tcr_read: false,
            rmcr: 0x00,
            ddr: [0; 7],
            port_out: [0; 7],
            prt0_irq: false,
            prt1_irq: false,
            ext_int0: false,
        };
        s.reset();
        s
    }

    /// Resets all MMU, timer, and port registers to power-on state.
    pub fn reset(&mut self) {
        self.iram.fill(0);
        self.cbr = 0;
        self.bbr = 0;
        self.cbar = 0xF0;
        self.icr = 0x00;
        self.il = 0x00;
        self.itc = 0x01;
        self.dcntl = 0x00;
        self.rcr = 0x00;
        self.tcr = 0x00;
        self.tmdr0 = 0xFFFF;
        self.rldr0 = 0xFFFF;
        self.tmdr1 = 0xFFFF;
        self.rldr1 = 0xFFFF;
        self.timer_prescale = 0;
        self.tcr_read = false;
        self.rmcr = 0x00;
        self.ddr = [0; 7];
        self.port_out = [0; 7];
        self.prt0_irq = false;
        self.prt1_irq = false;
        self.ext_int0 = false;
    }

    /// Translates a 16-bit Z180 logical address into a 20-bit physical address via `CBAR`/`CBR`/`BBR`.
    #[inline]
    #[must_use]
    pub const fn translate(&self, addr: u16) -> u32 {
        let page = (addr >> 12) as u8;
        let ba = self.cbar & 0x0F;
        let ca = (self.cbar >> 4) & 0x0F;
        let base = if page >= ca {
            self.cbr
        } else if page >= ba {
            self.bbr
        } else {
            0
        };
        ((((base as u32) + (page as u32)) & 0xFF) << 12) | ((addr & 0x0FFF) as u32)
    }

    /// Returns the base offset (`0x00`, `0x40`, `0x80`, or `0xC0`) of the 64-byte Z180 internal I/O block.
    #[inline]
    #[must_use]
    pub const fn io_base(&self) -> u8 {
        self.icr & 0xC0
    }

    /// Returns `true` if `addr` (16-bit I/O port) hits the 64-byte Z180 internal I/O block.
    #[inline]
    #[must_use]
    pub const fn is_internal_z180_io(&self, port: u16) -> bool {
        if (port & 0xFF00) != 0x0000 || (self.icr & 0x20) != 0 {
            return false;
        }
        let lo = (port & 0xFF) as u8;
        (lo & 0xC0) == self.io_base()
    }

    /// Returns `true` if `port` accesses HD647180X extended internal I/O (`0x0040..=0x007F` or `0xFE40..=0xFE7F`).
    #[inline]
    #[must_use]
    pub const fn is_hd647180_ext_io(&self, port: u16) -> bool {
        let hi = port & 0xFF00;
        let lo = (port & 0xFF) as u8;
        (hi == 0x0000 || hi == 0xFE00) && lo >= 0x40 && lo <= 0x7F
    }

    /// Returns `Some(index)` into the 512-byte internal SRAM if physical `phys` hits it.
    ///
    /// On HD647180X, `RMCR` (port `0x51`) bits `7..4` select the 64 KiB physical page
    /// holding the 512-byte on-chip SRAM (`((rmcr & 0xF0) << 12) | 0x0FE00..=0x0FFFF`).
    #[inline]
    #[must_use]
    pub const fn iram_index(&self, phys: u32) -> Option<usize> {
        let base = (((self.rmcr & 0xF0) as u32) << 12) | 0x0FE00;
        if phys >= base && phys <= base + 0x1FF { Some((phys - base) as usize) } else { None }
    }

    /// Advances PRT0 and PRT1 timers by `cycles` CPU T-states (`clock / 20` prescaler).
    pub fn step_timers(&mut self, cycles: u32) {
        self.timer_prescale += cycles;
        while self.timer_prescale >= 20 {
            self.timer_prescale -= 20;
            // PRT0
            if (self.tcr & 0x01) != 0 {
                if self.tmdr0 == 0 {
                    self.tmdr0 = self.rldr0;
                    self.tcr |= 0x40;
                    if (self.tcr & 0x10) != 0 {
                        self.prt0_irq = true;
                    }
                } else {
                    self.tmdr0 = self.tmdr0.wrapping_sub(1);
                }
            }
            // PRT1
            if (self.tcr & 0x02) != 0 {
                if self.tmdr1 == 0 {
                    self.tmdr1 = self.rldr1;
                    self.tcr |= 0x80;
                    if (self.tcr & 0x20) != 0 {
                        self.prt1_irq = true;
                    }
                } else {
                    self.tmdr1 = self.tmdr1.wrapping_sub(1);
                }
            }
        }
    }

    /// Returns `true` if any enabled interrupt (external INT0 or internal PRT0/PRT1) is pending.
    #[inline]
    #[must_use]
    pub const fn irq_pending(&self) -> bool {
        (self.ext_int0 && (self.itc & 0x01) != 0)
            || (self.prt0_irq && (self.tcr & 0x10) != 0)
            || (self.prt1_irq && (self.tcr & 0x20) != 0)
    }

    /// Returns the Z180 IM2 low vector byte for the highest-priority pending interrupt.
    #[inline]
    #[must_use]
    pub const fn irq_vector(&self) -> u8 {
        if self.ext_int0 && (self.itc & 0x01) != 0 {
            0xFF
        } else if self.prt0_irq && (self.tcr & 0x10) != 0 {
            (self.il & 0xE0) | 0x04
        } else if self.prt1_irq && (self.tcr & 0x20) != 0 {
            (self.il & 0xE0) | 0x06
        } else {
            0xFF
        }
    }

    /// Reads an internal Z180 register at offset `reg` (`0x00..=0x3F`).
    pub fn read_z180_reg(&mut self, reg: u8) -> u8 {
        match reg & 0x3F {
            0x0C => {
                if self.tcr_read {
                    self.tcr &= !0x40;
                    self.prt0_irq = false;
                    self.tcr_read = false;
                }
                self.tmdr0 as u8
            }
            0x0D => {
                if self.tcr_read {
                    self.tcr &= !0x40;
                    self.prt0_irq = false;
                    self.tcr_read = false;
                }
                (self.tmdr0 >> 8) as u8
            }
            0x0E => self.rldr0 as u8,
            0x0F => (self.rldr0 >> 8) as u8,
            0x10 => {
                self.tcr_read = true;
                self.tcr
            }
            0x14 => {
                if self.tcr_read {
                    self.tcr &= !0x80;
                    self.prt1_irq = false;
                    self.tcr_read = false;
                }
                self.tmdr1 as u8
            }
            0x15 => {
                if self.tcr_read {
                    self.tcr &= !0x80;
                    self.prt1_irq = false;
                    self.tcr_read = false;
                }
                (self.tmdr1 >> 8) as u8
            }
            0x16 => self.rldr1 as u8,
            0x17 => (self.rldr1 >> 8) as u8,
            0x32 => self.dcntl,
            0x33 => self.il,
            0x34 => self.itc,
            0x36 => self.rcr,
            0x38 => self.cbr,
            0x39 => self.bbr,
            0x3A => self.cbar,
            0x3F => self.icr,
            _ => 0x00,
        }
    }

    /// Writes an internal Z180 register at offset `reg` (`0x00..=0x3F`).
    pub fn write_z180_reg(&mut self, reg: u8, val: u8) {
        match reg & 0x3F {
            0x0C => self.tmdr0 = (self.tmdr0 & 0xFF00) | u16::from(val),
            0x0D => self.tmdr0 = (self.tmdr0 & 0x00FF) | (u16::from(val) << 8),
            0x0E => self.rldr0 = (self.rldr0 & 0xFF00) | u16::from(val),
            0x0F => self.rldr0 = (self.rldr0 & 0x00FF) | (u16::from(val) << 8),
            0x10 => {
                self.tcr = (self.tcr & 0xC0) | (val & 0x3F);
                if (self.tcr & 0x10) == 0 {
                    self.prt0_irq = false;
                }
                if (self.tcr & 0x20) == 0 {
                    self.prt1_irq = false;
                }
            }
            0x14 => self.tmdr1 = (self.tmdr1 & 0xFF00) | u16::from(val),
            0x15 => self.tmdr1 = (self.tmdr1 & 0x00FF) | (u16::from(val) << 8),
            0x16 => self.rldr1 = (self.rldr1 & 0xFF00) | u16::from(val),
            0x17 => self.rldr1 = (self.rldr1 & 0x00FF) | (u16::from(val) << 8),
            0x32 => self.dcntl = val,
            0x33 => self.il = val & 0xE0,
            0x34 => self.itc = val,
            0x36 => self.rcr = val,
            0x38 => self.cbr = val,
            0x39 => self.bbr = val,
            0x3A => self.cbar = val,
            0x3F => self.icr = val & 0xE0,
            _ => {}
        }
    }

    /// Reads an extended HD647180X internal I/O register (`0x40..=0x7F`).
    pub fn read_ext_io(&self, lo: u8, port_a_in: u8) -> u8 {
        match lo {
            0x51 => self.rmcr | 0x0F,
            0x60 => (self.port_out[0] & self.ddr[0]) | (port_a_in & !self.ddr[0]),
            0x61..=0x66 => {
                let idx = usize::from(lo - 0x60);
                self.port_out[idx] & self.ddr[idx]
            }
            0x70..=0x76 => self.ddr[usize::from(lo - 0x70)],
            _ => 0xFF,
        }
    }

    /// Writes an extended HD647180X internal I/O register (`0x40..=0x7F`).
    pub fn write_ext_io(&mut self, lo: u8, val: u8) {
        match lo {
            0x51 => self.rmcr = val & 0xF0,
            0x60..=0x66 => self.port_out[usize::from(lo - 0x60)] = val,
            0x70..=0x76 => self.ddr[usize::from(lo - 0x70)] = val,
            _ => {}
        }
    }
}

impl Stateful for Hd647180Peripherals {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"H180", 1, |io, _| {
            io.bytes(&mut self.iram);
            self.cbr.state(io);
            self.bbr.state(io);
            self.cbar.state(io);
            self.icr.state(io);
            self.il.state(io);
            self.itc.state(io);
            self.dcntl.state(io);
            self.rcr.state(io);
            self.tcr.state(io);
            self.tmdr0.state(io);
            self.rldr0.state(io);
            self.tmdr1.state(io);
            self.rldr1.state(io);
            self.timer_prescale.state(io);
            self.tcr_read.state(io);
            self.rmcr.state(io);
            io.bytes(&mut self.ddr);
            io.bytes(&mut self.port_out);
            self.prt0_irq.state(io);
            self.prt1_irq.state(io);
            self.ext_int0.state(io);
        });
    }
}
