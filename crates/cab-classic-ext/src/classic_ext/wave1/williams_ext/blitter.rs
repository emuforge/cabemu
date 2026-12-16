//! Williams Special Chip 1 (SC1, VL2001) and Special Chip 2 (SC2, VL2001A)
//! DMA bit-blitter with configurable clipping window and optional PROM color
//! remapping table (used by Blaster).
//!
//! Reference (audited MAME `mame0289` BSD-3-Clause):
//! `src/mame/williams/williamsblitter.cpp` and `williamsblitter.h`.

use forge_state::{StateIo, Stateful};

/// Memory bus callbacks used during a Williams blitter transfer.
pub trait BlitterBus {
    /// Reads from the main CPU address space (respecting ROM banking).
    fn read_cpu(&mut self, addr: u16) -> u8;
    /// Reads directly from VRAM (`addr < 0xC000`), bypassing ROM overlay.
    fn read_vram(&self, addr: u16) -> u8;
    /// Writes to the main CPU address space.
    fn write_cpu(&mut self, addr: u16, val: u8);
}

/// Williams Special Chip 1 / Special Chip 2 bit-blitter.
#[derive(Clone, Debug)]
pub struct WilliamsBlitter {
    /// Width/height XOR quirk: `4` on SC1, `0` on SC2.
    size_xor: u8,
    /// Upper VRAM clipping bound when `window_enable` is active
    /// (`0xC000` default, `0x7400` Sinistar, `0x9700` Blaster, `0x9000` Williams 2nd-Gen).
    clip_address: u16,
    /// Whether the clipping window is currently active.
    window_enable: bool,
    /// Control byte written to register 0.
    control: u8,
    /// Solid fill color byte (register 1).
    solid_color: u8,
    /// Source start address (registers 2-3).
    sstart: u16,
    /// Destination start address (registers 4-5).
    dstart: u16,
    /// Raw width register (register 6).
    width: u8,
    /// Raw height register (register 7).
    height: u8,
    /// Active Blaster PROM color remap bank (`0..=255`).
    remap_index: u8,
    /// Optional 64 KiB precomputed byte remap table (`256 * 256`, Blaster only).
    remap_table: Option<Vec<u8>>,
}

impl WilliamsBlitter {
    const CTRL_SRC_STRIDE_256: u8 = 1 << 0;
    const CTRL_DST_STRIDE_256: u8 = 1 << 1;
    const CTRL_SLOW: u8 = 1 << 2;
    const CTRL_FG_ONLY: u8 = 1 << 3;
    const CTRL_SOLID: u8 = 1 << 4;
    const CTRL_SHIFT: u8 = 1 << 5;
    const CTRL_NO_ODD: u8 = 1 << 6;
    const CTRL_NO_EVEN: u8 = 1 << 7;

    /// Creates a new Williams blitter configured as SC1 (`is_sc2 = false`) or
    /// SC2 (`is_sc2 = true`), with clipping bound `clip_address` and optional
    /// color remap PROM (`blaster.col`, 2 KiB = 128 x 16 nibble LUTs).
    #[must_use]
    pub fn new(is_sc2: bool, clip_address: u16, remap_prom: Option<&[u8]>) -> Self {
        let remap_table = remap_prom.filter(|p| p.len() >= 0x800).map(|prom| {
            let mut lut = vec![0u8; 256 * 256];
            for bank in 0..256usize {
                let base = (bank & 0x7F) * 16;
                for raw in 0..256usize {
                    let hi = prom[base + (raw >> 4)] & 0x0F;
                    let lo = prom[base + (raw & 0x0F)] & 0x0F;
                    lut[bank * 256 + raw] = (hi << 4) | lo;
                }
            }
            lut
        });

        Self {
            size_xor: if is_sc2 { 0 } else { 4 },
            clip_address,
            window_enable: false,
            control: 0,
            solid_color: 0,
            sstart: 0,
            dstart: 0,
            width: 0,
            height: 0,
            remap_index: 0,
            remap_table,
        }
    }

    /// Resets dynamic blitter registers (preserving chip revision, clip bound, and PROM table).
    pub fn reset(&mut self) {
        self.window_enable = false;
        self.control = 0;
        self.solid_color = 0;
        self.sstart = 0;
        self.dstart = 0;
        self.width = 0;
        self.height = 0;
        self.remap_index = 0;
    }

    /// Enables or disables the destination clipping window (bit 0).
    #[inline]
    pub fn set_window_enable(&mut self, enable: bool) {
        self.window_enable = enable;
    }

    /// Selects the Blaster color remap PROM bank (`$C940..=$C97F`).
    #[inline]
    pub fn set_remap_index(&mut self, index: u8) {
        self.remap_index = index;
    }

    /// Writes a non-trigger blitter register (`1..=7`).
    #[inline]
    pub fn write_reg(&mut self, reg: u8, val: u8) {
        match reg & 7 {
            1 => self.solid_color = val,
            2 => self.sstart = (self.sstart & 0x00FF) | (u16::from(val) << 8),
            3 => self.sstart = (self.sstart & 0xFF00) | u16::from(val),
            4 => self.dstart = (self.dstart & 0x00FF) | (u16::from(val) << 8),
            5 => self.dstart = (self.dstart & 0xFF00) | u16::from(val),
            6 => self.width = val,
            7 => self.height = val,
            _ => {}
        }
    }

    /// Executes a blit triggered by writing `control` to register 0 and returns
    /// the number of 6809 E-cycles the main CPU is halted.
    pub fn execute(&mut self, control: u8, bus: &mut impl BlitterBus) -> u32 {
        self.control = control;
        let src_stride_256 = (control & Self::CTRL_SRC_STRIDE_256) != 0;
        let dst_stride_256 = (control & Self::CTRL_DST_STRIDE_256) != 0;
        let slow = (control & Self::CTRL_SLOW) != 0;
        let fg_only = (control & Self::CTRL_FG_ONLY) != 0;
        let solid = (control & Self::CTRL_SOLID) != 0;
        let shift = (control & Self::CTRL_SHIFT) != 0;
        let no_odd = (control & Self::CTRL_NO_ODD) != 0;
        let no_even = (control & Self::CTRL_NO_EVEN) != 0;

        let mut w = usize::from(self.width ^ self.size_xor);
        let mut h = usize::from(self.height ^ self.size_xor);
        if w == 0 {
            w = 1;
        }
        if h == 0 {
            h = 1;
        }

        let sxadv: u16 = if src_stride_256 { 0x0100 } else { 1 };
        let syadv: u16 = if src_stride_256 { 1 } else { w as u16 };
        let dxadv: u16 = if dst_stride_256 { 0x0100 } else { 1 };
        let dyadv: u16 = if dst_stride_256 { 1 } else { w as u16 };

        let remap_base = usize::from(self.remap_index) * 256;
        let mut accesses = 0u32;
        let mut pixdata = 0u16;
        let mut sstart = self.sstart;
        let mut dstart = self.dstart;

        for _y in 0..h {
            let mut src = sstart;
            let mut dst = dstart;

            for _x in 0..w {
                let raw_bus = bus.read_cpu(src);
                let raw = match &self.remap_table {
                    Some(tbl) => tbl[remap_base + usize::from(raw_bus)],
                    None => raw_bus,
                };
                let srcdata = if shift {
                    pixdata = (pixdata << 8) | u16::from(raw);
                    ((pixdata >> 4) & 0xFF) as u8
                } else {
                    raw
                };

                // Destination reads always come from VRAM below 0xC000, bypassing ROM overlay.
                let mut curpix = if dst < 0xC000 { bus.read_vram(dst) } else { bus.read_cpu(dst) };

                let mut keepmask = 0xFFu8;

                // Even pixel (D7..D4)
                if fg_only && (srcdata & 0xF0) == 0 {
                    if no_even {
                        keepmask &= 0x0F;
                    }
                } else if !no_even {
                    keepmask &= 0x0F;
                }

                // Odd pixel (D3..D0)
                if fg_only && (srcdata & 0x0F) == 0 {
                    if no_odd {
                        keepmask &= 0xF0;
                    }
                } else if !no_odd {
                    keepmask &= 0xF0;
                }

                curpix &= keepmask;
                if solid {
                    curpix |= self.solid_color & !keepmask;
                } else {
                    curpix |= srcdata & !keepmask;
                }

                // Clipping window blocks writes inside clip_address..0xC000, while
                // allowing non-VRAM destinations >= 0xC000 (e.g. Sinistar $DXXX SRAM
                // and Williams 2nd-Gen tilemap RAM).
                if !self.window_enable || dst < self.clip_address || dst >= 0xC000 {
                    bus.write_cpu(dst, curpix);
                }
                accesses += 2;

                src = src.wrapping_add(sxadv);
                dst = dst.wrapping_add(dxadv);
            }

            if dst_stride_256 {
                dstart = (dstart & 0xFF00) | (dstart.wrapping_add(dyadv) & 0x00FF);
            } else {
                dstart = dstart.wrapping_add(dyadv);
            }

            if src_stride_256 {
                sstart = (sstart & 0xFF00) | (sstart.wrapping_add(syadv) & 0x00FF);
            } else {
                sstart = sstart.wrapping_add(syadv);
            }
        }

        let est_4mhz = if slow { 4 + 4 * (accesses + 2) } else { 4 + 2 * (accesses + 3) };
        est_4mhz.div_ceil(4)
    }
}

impl Stateful for WilliamsBlitter {
    fn state(&mut self, io: &mut StateIo) {
        self.window_enable.state(io);
        self.control.state(io);
        self.solid_color.state(io);
        self.sstart.state(io);
        self.dstart.state(io);
        self.width.state(io);
        self.height.state(io);
        self.remap_index.state(io);
    }
}
