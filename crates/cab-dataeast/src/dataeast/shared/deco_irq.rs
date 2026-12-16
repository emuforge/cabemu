//! Data East raster and VBlank IRQ controller (`deco_irq`).
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `deco_irq.cpp`, `deco_irq.h`.

use forge_state::{StateIo, Stateful};

/// Data East scanline / VBlank IRQ controller used on `cninja`, `rohga`, `cbuster`, etc.
#[derive(Clone, Debug)]
pub struct DecoIrq {
    /// Latched raster IRQ pending flag.
    pub raster_irq: bool,
    /// Latched VBlank IRQ pending flag.
    pub vblank_irq: bool,
    /// Latched lightgun IRQ pending flag.
    pub lightgun_irq: bool,
    /// Target line for raster IRQ: `true` (control bit 4 set) = raster1, `false` = raster2
    /// (`deco_irq.h`: `RASTER1_IRQ = 1`, `RASTER2_IRQ = 0`; raster1 at power on).
    pub raster_irq_target: bool,
    /// Whether raster IRQs are masked (`true` = disabled).
    pub raster_irq_masked: bool,
    /// Trigger scanline for raster IRQ.
    pub raster_irq_scanline: u8,
    /// Active line outputs `(raster1, raster2, vblank)`.
    pub raster1_line: bool,
    /// Active raster2 line output.
    pub raster2_line: bool,
    /// Active vblank line output.
    pub vblank_line: bool,
}

impl Default for DecoIrq {
    fn default() -> Self {
        Self::new()
    }
}

impl DecoIrq {
    /// Creates a new Data East IRQ controller with raster IRQ masked.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            raster_irq: false,
            vblank_irq: false,
            lightgun_irq: false,
            raster_irq_target: true,
            raster_irq_masked: true,
            raster_irq_scanline: 0,
            raster1_line: false,
            raster2_line: false,
            vblank_line: false,
        }
    }

    /// Resets the IRQ controller to power-on state.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Writes the control register (`offset 0`).
    pub fn control_w(&mut self, data: u8) {
        self.raster_irq_target = (data & 0x10) != 0;
        self.raster_irq_masked = (data & 0x02) != 0;
        if self.raster_irq_masked {
            self.raster_irq_ack();
        }
    }

    /// Reads the programmed raster scanline register (`offset 1`).
    #[inline]
    #[must_use]
    pub const fn scanline_r(&self) -> u8 {
        self.raster_irq_scanline
    }

    /// Writes the programmed raster scanline register (`offset 1`).
    pub fn scanline_w(&mut self, data: u8) {
        self.raster_irq_scanline = data;
    }

    /// Reads offset 2, acknowledging any pending raster IRQ and returning `0xFF`.
    pub fn raster_irq_ack_r(&mut self) -> u8 {
        self.raster_irq_ack();
        0xFF
    }

    /// Acknowledges raster IRQ lines.
    pub fn raster_irq_ack(&mut self) {
        self.raster_irq = false;
        self.raster1_line = false;
        self.raster2_line = false;
    }

    /// Writes offset 2, acknowledging any pending VBlank IRQ.
    pub fn vblank_irq_ack_w(&mut self) {
        self.vblank_irq = false;
        self.vblank_line = false;
    }

    /// Reads the IRQ status register (`offset 3`).
    #[inline]
    #[must_use]
    pub const fn status_r(&self, in_vblank: bool) -> u8 {
        let mut data = 0u8;
        if self.lightgun_irq {
            data |= 0x40;
        }
        if self.raster_irq {
            data |= 0x20;
        }
        if self.vblank_irq {
            data |= 0x10;
        }
        if in_vblank {
            data |= 0x02;
        }
        data
    }

    /// Evaluates scanline `y` against `[vis_top..=vis_bottom]` and updates IRQ lines.
    pub fn step_scanline(&mut self, y: u16, vis_top: u16, vis_bottom: u16) {
        let target = u16::from(self.raster_irq_scanline);
        if target >= vis_top && target <= vis_bottom && y == target && !self.raster_irq_masked {
            self.raster_irq = true;
            if self.raster_irq_target {
                self.raster1_line = true;
            } else {
                self.raster2_line = true;
            }
        }
        if y == vis_bottom + 1 {
            self.vblank_irq = true;
            self.vblank_line = true;
        }
    }

    /// Computes the highest active M68000 IPL level given `(raster1_ipl, raster2_ipl, vblank_ipl)`.
    #[inline]
    #[must_use]
    pub const fn active_ipl(&self, raster1_ipl: u8, raster2_ipl: u8, vblank_ipl: u8) -> u8 {
        let mut level = 0u8;
        if self.raster1_line && raster1_ipl > level {
            level = raster1_ipl;
        }
        if self.raster2_line && raster2_ipl > level {
            level = raster2_ipl;
        }
        if self.vblank_line && vblank_ipl > level {
            level = vblank_ipl;
        }
        level
    }
}

impl Stateful for DecoIrq {
    fn state(&mut self, io: &mut StateIo) {
        self.raster_irq.state(io);
        self.vblank_irq.state(io);
        self.lightgun_irq.state(io);
        self.raster_irq_target.state(io);
        self.raster_irq_masked.state(io);
        self.raster_irq_scanline.state(io);
        self.raster1_line.state(io);
        self.raster2_line.state(io);
        self.vblank_line.state(io);
    }
}
