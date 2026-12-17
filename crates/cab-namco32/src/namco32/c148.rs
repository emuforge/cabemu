//! Namco C148 CPU bus and interrupt controller.
//!
//! Used by Namco System 2 (`namcos2`, one for master 68000 and one for slave 68000).
//! Manages programmable 68000 IPL levels (`0..=7`) and pending latches for five interrupt
//! sources (CPU inter-processor, EX, POS raster, SCI serial, and VBLANK), bus priority,
//! and 3-bit external control/reset lines.
//!
//! Hardware details derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/namco/namco_c148.h` / `namco_c148.cpp`

use forge_state::{StateIo, Stateful};

/// Side effect signaled by a C148 write back to the host board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C148Event {
    /// No external side effect.
    None,
    /// Assert inter-CPU IRQ on the linked C148 (`offset 0x10000..=0x11FFF`).
    AssertLinkedCpuIrq,
    /// External output port 1 written (`offset 0x22000..=0x23FFF`, e.g. sound CPU reset).
    Ext1(u8),
    /// External output port 2 written (`offset 0x24000..=0x25FFF`, e.g. slave & I/O MCU reset).
    Ext2(u8),
}

/// Namco C148 interrupt and bus controller state for one 68000 CPU.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NamcoC148 {
    /// Programmed IPL level (`0..=7`) for inter-CPU IRQ.
    pub lvl_cpu: u8,
    /// Programmed IPL level (`0..=7`) for external IRQ.
    pub lvl_ex: u8,
    /// Programmed IPL level (`0..=7`) for raster position IRQ.
    pub lvl_pos: u8,
    /// Programmed IPL level (`0..=7`) for serial communications IRQ.
    pub lvl_sci: u8,
    /// Programmed IPL level (`0..=7`) for VBLANK IRQ.
    pub lvl_vblank: u8,
    /// Pending latch for inter-CPU IRQ.
    pub pend_cpu: bool,
    /// Pending latch for external IRQ.
    pub pend_ex: bool,
    /// Pending latch for raster position IRQ.
    pub pend_pos: bool,
    /// Pending latch for serial communications IRQ.
    pub pend_sci: bool,
    /// Pending latch for VBLANK IRQ (auto-clears on CPU acknowledge for games like Phelios).
    pub pend_vblank: bool,
    /// Bus control register (`0..=7`).
    pub bus_reg: u8,
}

impl NamcoC148 {
    /// Creates a freshly reset C148 controller.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            lvl_cpu: 0,
            lvl_ex: 0,
            lvl_pos: 0,
            lvl_sci: 0,
            lvl_vblank: 0,
            pend_cpu: false,
            pend_ex: false,
            pend_pos: false,
            pend_sci: false,
            pend_vblank: false,
            bus_reg: 0,
        }
    }

    /// Resets all IRQ levels, pending latches, and bus control to power-on state.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Triggers the VBLANK interrupt latch (`HOLD_LINE` semantics: cleared on ack or IACK).
    #[inline]
    pub fn trigger_vblank(&mut self) {
        if self.lvl_vblank != 0 {
            self.pend_vblank = true;
        }
    }

    /// Triggers the raster POSIRQ interrupt latch (`ASSERT_LINE` semantics).
    #[inline]
    pub fn trigger_pos(&mut self) {
        if self.lvl_pos != 0 {
            self.pend_pos = true;
        }
    }

    /// Triggers the inter-CPU interrupt latch (`ASSERT_LINE` semantics).
    #[inline]
    pub fn trigger_cpu(&mut self) {
        if self.lvl_cpu != 0 {
            self.pend_cpu = true;
        }
    }

    /// Triggers the external interrupt latch (`ASSERT_LINE` semantics).
    #[inline]
    pub fn trigger_ex(&mut self) {
        if self.lvl_ex != 0 {
            self.pend_ex = true;
        }
    }

    /// Triggers the serial communications interrupt latch (`ASSERT_LINE` semantics).
    #[inline]
    pub fn trigger_sci(&mut self) {
        if self.lvl_sci != 0 {
            self.pend_sci = true;
        }
    }

    /// Computes the highest active 68000 IPL level (`0..=7`).
    #[inline]
    #[must_use]
    pub const fn ipl(&self) -> u8 {
        let mut best = 0u8;
        if self.pend_vblank && self.lvl_vblank > best {
            best = self.lvl_vblank;
        }
        if self.pend_pos && self.lvl_pos > best {
            best = self.lvl_pos;
        }
        if self.pend_cpu && self.lvl_cpu > best {
            best = self.lvl_cpu;
        }
        if self.pend_ex && self.lvl_ex > best {
            best = self.lvl_ex;
        }
        if self.pend_sci && self.lvl_sci > best {
            best = self.lvl_sci;
        }
        best
    }

    /// Called by the host 68000 `Bus::acknowledge_irq` for `level`.
    ///
    /// Matches MAME's `vblank_irq_trigger()` using `HOLD_LINE` (required by *Phelios*, which
    /// never writes the explicit VBLANK ack address).
    #[inline]
    pub fn on_cpu_ack(&mut self, level: u8) {
        if self.pend_vblank && self.lvl_vblank == level {
            self.pend_vblank = false;
        }
    }

    /// Reads a 16-bit word from the C148 window (`byte_offset` in `0x00000..=0x3FFFF`).
    #[inline]
    pub fn read_u16(&mut self, byte_offset: u32, ext_in: u8) -> u16 {
        match (byte_offset >> 13) & 0x1F {
            0x02 => u16::from(self.bus_reg & 7),
            0x03 => u16::from(self.lvl_cpu & 7),
            0x04 => u16::from(self.lvl_ex & 7),
            0x05 => u16::from(self.lvl_pos & 7),
            0x06 => u16::from(self.lvl_sci & 7),
            0x07 => u16::from(self.lvl_vblank & 7),
            0x0B => {
                self.pend_cpu = false;
                0
            }
            0x0C => {
                self.pend_ex = false;
                0
            }
            0x0D => {
                self.pend_pos = false;
                0
            }
            0x0E => {
                self.pend_sci = false;
                0
            }
            0x0F => {
                self.pend_vblank = false;
                0
            }
            0x10 => u16::from(ext_in & 7),
            _ => 0,
        }
    }

    /// Writes a 16-bit word to the C148 window (`byte_offset` in `0x00000..=0x3FFFF`).
    #[inline]
    pub fn write_u16(&mut self, byte_offset: u32, data: u16) -> C148Event {
        let low3 = (data & 7) as u8;
        match (byte_offset >> 13) & 0x1F {
            0x02 => {
                self.bus_reg = low3;
                C148Event::None
            }
            0x03 => {
                self.pend_cpu = false;
                self.lvl_cpu = low3;
                C148Event::None
            }
            0x04 => {
                self.pend_ex = false;
                self.lvl_ex = low3;
                C148Event::None
            }
            0x05 => {
                self.pend_pos = false;
                self.lvl_pos = low3;
                C148Event::None
            }
            0x06 => {
                self.pend_sci = false;
                self.lvl_sci = low3;
                C148Event::None
            }
            0x07 => {
                self.pend_vblank = false;
                self.lvl_vblank = low3;
                C148Event::None
            }
            0x08 => C148Event::AssertLinkedCpuIrq,
            0x0B => {
                self.pend_cpu = false;
                C148Event::None
            }
            0x0C => {
                self.pend_ex = false;
                C148Event::None
            }
            0x0D => {
                self.pend_pos = false;
                C148Event::None
            }
            0x0E => {
                self.pend_sci = false;
                C148Event::None
            }
            0x0F => {
                self.pend_vblank = false;
                C148Event::None
            }
            0x11 => C148Event::Ext1(low3),
            0x12 => C148Event::Ext2(low3),
            _ => C148Event::None,
        }
    }
}

impl Stateful for NamcoC148 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"C148", 1, |io, _| {
            self.lvl_cpu.state(io);
            self.lvl_ex.state(io);
            self.lvl_pos.state(io);
            self.lvl_sci.state(io);
            self.lvl_vblank.state(io);
            self.pend_cpu.state(io);
            self.pend_ex.state(io);
            self.pend_pos.state(io);
            self.pend_sci.state(io);
            self.pend_vblank.state(io);
            self.bus_reg.state(io);
        });
    }
}
