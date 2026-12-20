//! Shared Midway T-Unit, W-Unit (Wolf-Unit), and X-Unit DMA2 video and blitter engine.
//!
//! Hardware model based on MAME `williams/midtunit_v.h`, `williams/midtunit_v.cpp`, and
//! `williams/midtunit_v.ipp` (BSD-3-Clause; Alex Pasadyn, Zsolt Vasvari, Ernesto Corvi,
//! Aaron Giles).
//!
//! Features:
//! - 1 MiB (`512 KiW`) local 16-bit VRAM (pixel data in low byte, palette index in high byte);
//! - 1024-word VRAM shift register for TMS340x0 `SRT` fast row clears / auto-erase;
//! - 32768-entry 15-bit xRGB555 palette RAM with pre-expanded RGBA8888 lookup table;
//! - Full DMA2 blitter (1..=8 bpp packed ROM streams, pre/post skip compression, X/Y flip,
//!   8.8 fixed-point X/Y scaling, start/end row skip, 4-edge hardware clipping, all 16
//!   zero/nonzero copy/color/skip operations, and DMA completion interrupt timing).

#![forbid(unsafe_code)]

use forge_state::{StateIo, Stateful, state_enum};
use forge_tms34010::{Tms34010, int_bit, io_reg, io_reg34020};

/// Decoded TMS34010 / TMS34020 display parameters for the current scanline.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TmsDisplayParams {
    /// True when `DPYCTL.ENV` (bit 15) is set.
    pub enabled: bool,
    /// Current vertical scanline counter (`VCOUNT`).
    pub vcount: u16,
    /// Vertical end blank (`VEBLNK`).
    pub veblnk: u16,
    /// Vertical start blank (`VSBLNK`).
    pub vsblnk: u16,
    /// Horizontal end blank in pixels (`HEBLNK * pixperclock`).
    pub heblnk: usize,
    /// Horizontal start blank in pixels (`HSBLNK * pixperclock`).
    pub hsblnk: usize,
    /// VRAM row address.
    pub rowaddr: u16,
    /// VRAM column address.
    pub coladdr: u16,
}

/// Begins scanline `vcount` on a TMS34010 / TMS34020: updates `VCOUNT`, fires `DPYINT`
/// (`INTPEND.DI`) when `DPYCTL.ENV` is set and `vcount == DPYINT`, and reloads `DPYADR` /
/// `DPYNX` at `vcount == VSBLNK`.
#[inline]
pub fn tms_begin_scanline(tms: &mut Tms34010, vcount: u16) {
    let is_20 = tms.model().is_34020();
    tms.io[if is_20 { io_reg34020::VCOUNT } else { io_reg::VCOUNT }] = vcount;
    let enabled = (tms.io[io_reg::DPYCTL] & 0x8000) != 0;
    if enabled && vcount == tms.io[io_reg::DPYINT] {
        tms.io[io_reg::INTPEND] |= int_bit::DI;
    }
    let vsblnk = tms.io[if is_20 { io_reg34020::VSBLNK } else { io_reg::VSBLNK }];
    if vcount == vsblnk {
        if !is_20 {
            tms.io[io_reg::DPYADR] = tms.io[io_reg::DPYSTRT];
        } else {
            tms.io[io_reg::DPYNXL] = tms.io[io_reg::DPYSTL] & 0xFFE0;
            tms.io[io_reg::DPYNXH] = tms.io[io_reg::DPYSTH];
        }
    }
}

/// Computes the TMS34010 / TMS34020 display parameters for the current scanline.
#[inline]
#[must_use]
pub fn tms_display_params(tms: &Tms34010, pixperclock: usize) -> TmsDisplayParams {
    let is_20 = tms.model().is_34020();
    let enabled = (tms.io[io_reg::DPYCTL] & 0x8000) != 0;
    let vcount = tms.io[if is_20 { io_reg34020::VCOUNT } else { io_reg::VCOUNT }];
    let veblnk = tms.io[if is_20 { io_reg34020::VEBLNK } else { io_reg::VEBLNK }];
    let vsblnk = tms.io[if is_20 { io_reg34020::VSBLNK } else { io_reg::VSBLNK }];
    let heblnk =
        usize::from(tms.io[if is_20 { io_reg34020::HEBLNK } else { io_reg::HEBLNK }]) * pixperclock;
    let hsblnk =
        usize::from(tms.io[if is_20 { io_reg34020::HSBLNK } else { io_reg::HSBLNK }]) * pixperclock;

    let (rowaddr, coladdr) = if !is_20 {
        let mut dpyadr = tms.io[io_reg::DPYADR];
        if (tms.io[io_reg::DPYCTL] & 0x0400) == 0 {
            dpyadr ^= 0xFFFC;
        }
        let row = dpyadr >> 4;
        let col = ((dpyadr & 0x007C) << 4) | (tms.io[io_reg::DPYTAP] & 0x3FFF);
        (row, col)
    } else {
        (tms.io[io_reg::DPYNXH], tms.io[io_reg::DPYNXL] & 0xFFE0)
    };

    TmsDisplayParams { enabled, vcount, veblnk, vsblnk, heblnk, hsblnk, rowaddr, coladdr }
}

/// Advances `DPYADR` (TMS34010) or `DPYNX` (TMS34020) after rendering scanline `vcount`.
#[inline]
pub fn tms_end_scanline(tms: &mut Tms34010, vcount: u16) {
    let is_20 = tms.model().is_34020();
    let veblnk = tms.io[if is_20 { io_reg34020::VEBLNK } else { io_reg::VEBLNK }];
    let vsblnk = tms.io[if is_20 { io_reg34020::VSBLNK } else { io_reg::VSBLNK }];
    if vcount >= veblnk && vcount < vsblnk {
        if !is_20 {
            let dpyadr = tms.io[io_reg::DPYADR];
            tms.io[io_reg::DPYADR] = if (dpyadr & 3) == 0 {
                (dpyadr & 0xFFFC).wrapping_sub(tms.io[io_reg::DPYCTL] & 0x03FC)
                    | (tms.io[io_reg::DPYSTRT] & 3)
            } else {
                (dpyadr & 0xFFFC) | (dpyadr.wrapping_sub(1) & 3)
            };
        } else {
            let mut dpynx =
                u32::from(tms.io[io_reg::DPYNXL]) | (u32::from(tms.io[io_reg::DPYNXH]) << 16);
            let dinc = u32::from(tms.io[io_reg::DINCL]) | (u32::from(tms.io[io_reg::DINCH]) << 16);
            dpynx = (dpynx & 0xFFFF_FFE0) | (dpynx.wrapping_add(dinc) & 0x1F);
            if (dpynx & 0x1F) == 0 {
                dpynx = dpynx.wrapping_add(dinc & 0xFFFF_FFE0);
            }
            tms.io[io_reg::DPYNXL] = dpynx as u16;
            tms.io[io_reg::DPYNXH] = (dpynx >> 16) as u16;
        }
    }
}

/// A TMS34010's or TMS34020's time against the screen's lines, in 16ths of its cycles: what an instruction
/// runs over the end of a line is missing from the next ones.
#[derive(Clone, Copy, Debug, Default)]
pub struct LineTime {
    left: i64,
}

impl LineTime {
    /// 16ths of a cycle in one of `lines_hz` lines a second on a processor of `hz` cycles.
    #[must_use]
    pub const fn per_line(hz: u32, lines_hz: f64) -> u32 {
        (hz as f64 * 16.0 / lines_hz + 0.5) as u32
    }

    /// Another line of `sixteenths` begins, with the speed setting in percent.
    pub fn begin(&mut self, sixteenths: u32, speed: u32) {
        self.left += i64::from(sixteenths) * i64::from(speed) / 100;
    }

    /// The cycles to run now, `most` of them at most; 0 when the line is over.
    #[must_use]
    pub fn next(&self, most: u32) -> u32 {
        ((self.left + 15) / 16).clamp(0, i64::from(most)) as u32
    }

    /// The processor ran `cycles`, or stood still for them.
    pub fn spend(&mut self, cycles: u32) {
        self.left -= i64::from(cycles) * 16;
    }
}

impl forge_state::Stateful for LineTime {
    fn state(&mut self, io: &mut forge_state::StateIo) {
        self.left.state(io);
    }
}

/// Runs the TMS34010 or TMS34020 that MAME tags `tag` as [`Tms34010::run`] does, writing a line
/// before each instruction while the trace is active: `PC ST A0-A14 B0-B14 SP cycles`.
pub fn tms_run<B: forge_tms34010::Bus>(
    tag: &str,
    tms: &mut Tms34010,
    bus: &mut B,
    cycles: u32,
) -> u32 {
    use std::fmt::Write as _;
    if !crate::trace::active_for(tag) {
        return tms.run(bus, cycles);
    }
    let mut lines = String::new();
    let mut done = 0;
    while done < cycles {
        let _ = write!(lines, "{:08X} {:08X}", tms.pc, tms.st);
        for r in tms.a.iter().chain(&tms.b).chain([&tms.sp]) {
            let _ = write!(lines, " {r:08X}");
        }
        let _ = writeln!(lines, " {}", tms.cycles());
        done += tms.step(bus);
    }
    crate::trace::write_lines(&lines);
    done
}

/// Number of 16-bit words in local VRAM (`1 MiB = 512 KiW`).
pub const VRAM_WORDS: usize = 0x8_0000;

/// Number of 16-bit entries in the 15-bit xRGB555 palette RAM.
pub const PALETTE_ENTRIES: usize = 0x8000;

/// Number of 16-bit words transferred in one VRAM shift-register operation (`2 * 512`).
pub const SHIFTREG_WORDS: usize = 1024;

/// Horizontal position wrap mask in the DMA2 blitter.
const XPOS_MASK: i32 = 0x3FF;

/// Vertical position wrap mask in the DMA2 blitter.
const YPOS_MASK: i32 = 0x1FF;

/// DMA2 register indices.
pub mod reg {
    /// Start/end pixel drop counts (`0x0`).
    pub const LRSKIP: usize = 0;
    /// Command and trigger register (`0x1`, bit 15 = start/busy).
    pub const COMMAND: usize = 1;
    /// Source bit offset low 16 bits (`0x2`).
    pub const OFFSETLO: usize = 2;
    /// Source bit offset high 16 bits (`0x3`).
    pub const OFFSETHI: usize = 3;
    /// Destination X start (`0x4`).
    pub const XSTART: usize = 4;
    /// Destination Y start (`0x5`).
    pub const YSTART: usize = 5;
    /// Source width in pixels (`0x6`).
    pub const WIDTH: usize = 6;
    /// Source height in pixels (`0x7`).
    pub const HEIGHT: usize = 7;
    /// Palette base in bits 14..=8 (`0x8`).
    pub const PALETTE: usize = 8;
    /// Constant foreground color in bits 7..=0 (`0x9`).
    pub const COLOR: usize = 9;
    /// Horizontal 8.8 fixed-point scale step (`0xA`).
    pub const SCALE_X: usize = 10;
    /// Vertical 8.8 fixed-point scale step (`0xB`).
    pub const SCALE_Y: usize = 11;
    /// Top clip scanline (`0xC` when `CONFIG` bit 5 = 1).
    pub const TOPCLIP: usize = 12;
    /// Bottom clip scanline (`0xD` when `CONFIG` bit 5 = 1).
    pub const BOTCLIP: usize = 13;
    /// Test / auxiliary register (`0xE`).
    pub const TEST: usize = 14;
    /// Configuration register (`0xF`, bit 5 selects clip register bank).
    pub const CONFIG: usize = 15;
    /// Left clip column (`0xC` when `CONFIG` bit 5 = 0).
    pub const LEFTCLIP: usize = 16;
    /// Right clip column (`0xD` when `CONFIG` bit 5 = 0).
    pub const RIGHTCLIP: usize = 17;
}

/// Midway DMA2 video board generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dma2Variant {
    /// T-Unit (`midtunit`): bit 7 selects 8 MiB GFX ROM bank, bit 5 selects VRAM bank.
    TUnit,
    /// Wolf-Unit (`midwunit`): bits 9..=8 select 8 MiB GFX ROM bank, bit 11 selects VRAM bank.
    WUnit,
    /// X-Unit (`midxunit`, TMS34020): large GFX ROM, VRAM bank fixed to data mode, 34020 scanlines.
    XUnit,
}

state_enum!(Dma2Variant { TUnit, WUnit, XUnit });

/// Pixel action for zero or non-zero source pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PixelOp {
    Skip,
    Color,
    Copy,
}

/// Decoded parameters for one DMA2 blit operation.
#[derive(Clone, Copy, Debug)]
struct BlitParams {
    offset: usize,
    xpos: i32,
    ypos: i32,
    width: i32,
    height: i32,
    palette: u16,
    color: u16,
    yflip: bool,
    xflip: bool,
    skip: bool,
    preskip: u32,
    postskip: u32,
    topclip: i32,
    botclip: i32,
    leftclip: i32,
    rightclip: i32,
    startskip: i32,
    endskip: i32,
    xstep: i32,
    ystep: i32,
    bpp: u32,
    zero_op: PixelOp,
    nonzero_op: PixelOp,
}

/// Converts a 15-bit xRGB555 palette entry (`0RRRRRGGGGGBBBBB`) into RGBA8888.
#[inline(always)]
#[must_use]
pub const fn rgb555_to_rgba(raw: u16) -> [u8; 4] {
    let r5 = ((raw >> 10) & 0x1F) as u8;
    let g5 = ((raw >> 5) & 0x1F) as u8;
    let b5 = (raw & 0x1F) as u8;
    [(r5 << 3) | (r5 >> 2), (g5 << 3) | (g5 >> 2), (b5 << 3) | (b5 >> 2), 0xFF]
}

/// Extracts up to 8 bits starting at bit offset `bit_off` from `rom`, masked by `mask`.
#[inline(always)]
fn extract_bits(rom: &[u8], bit_off: usize, mask: u16) -> u16 {
    let byte_off = bit_off >> 3;
    let shift = bit_off & 7;
    if byte_off + 1 < rom.len() {
        let word = u16::from(rom[byte_off]) | (u16::from(rom[byte_off + 1]) << 8);
        (word >> shift) & mask
    } else if byte_off < rom.len() {
        (u16::from(rom[byte_off]) >> shift) & mask
    } else {
        0
    }
}

/// Shared Midway T/W/X-Unit DMA2 video and blitter subsystem.
#[derive(Clone, Debug)]
pub struct MidwayDma2 {
    variant: Dma2Variant,
    gfx_rom_large: bool,
    control: u16,
    gfxbank_offset: [usize; 2],
    videobank_select: u8,
    dma_reg: [u16; 18],
    vram: Vec<u16>,
    shiftreg: Vec<u16>,
    palette: Vec<u16>,
    palette_rgba: Vec<[u8; 4]>,
    dma_cycles_left: i32,
    dma_irq: bool,
    cpu_clock_hz: u32,
}

impl MidwayDma2 {
    /// Creates a new [`MidwayDma2`] subsystem for `variant` and TMS340x0 `cpu_clock_hz`.
    #[must_use]
    pub fn new(variant: Dma2Variant, gfx_rom_large: bool, cpu_clock_hz: u32) -> Self {
        let large = gfx_rom_large || matches!(variant, Dma2Variant::WUnit | Dma2Variant::XUnit);
        let videobank_select = if variant == Dma2Variant::XUnit { 1 } else { 0 };
        Self {
            variant,
            gfx_rom_large: large,
            control: 0,
            gfxbank_offset: [0x00_0000, 0x40_0000],
            videobank_select,
            dma_reg: [0; 18],
            vram: vec![0; VRAM_WORDS],
            shiftreg: vec![0; SHIFTREG_WORDS],
            palette: vec![0; PALETTE_ENTRIES],
            palette_rgba: vec![[0, 0, 0, 0xFF]; PALETTE_ENTRIES],
            dma_cycles_left: 0,
            dma_irq: false,
            cpu_clock_hz,
        }
    }

    /// Resets control registers, DMA state, VRAM, shift register, and palette RAM.
    pub fn reset(&mut self) {
        self.control = 0;
        self.gfxbank_offset = [0x00_0000, 0x40_0000];
        self.videobank_select = if self.variant == Dma2Variant::XUnit { 1 } else { 0 };
        self.dma_reg = [0; 18];
        self.vram.fill(0);
        self.shiftreg.fill(0);
        self.palette.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.dma_cycles_left = 0;
        self.dma_irq = false;
    }

    /// Rebuilds the pre-expanded RGBA8888 palette table from `self.palette`.
    pub fn rebuild_palette_rgba(&mut self) {
        for (dst, &raw) in self.palette_rgba.iter_mut().zip(self.palette.iter()) {
            *dst = rgb555_to_rgba(raw);
        }
    }

    /// Returns whether the DMA completion IRQ line is currently asserted.
    #[inline]
    #[must_use]
    pub const fn dma_irq(&self) -> bool {
        self.dma_irq
    }

    /// Returns the current video control register value.
    #[inline]
    #[must_use]
    pub const fn control(&self) -> u16 {
        self.control
    }

    /// Advances the DMA completion timer by `cycles` TMS340x0 clock cycles.
    ///
    /// Returns `true` if the DMA completion IRQ line changed state.
    #[inline]
    pub fn step_cycles(&mut self, cycles: u32) -> bool {
        if self.dma_cycles_left > 0 {
            self.dma_cycles_left -= cycles as i32;
            if self.dma_cycles_left <= 0 {
                self.dma_cycles_left = 0;
                self.dma_reg[reg::COMMAND] &= !0x8000;
                if !self.dma_irq {
                    self.dma_irq = true;
                    return true;
                }
            }
        }
        false
    }

    /// Writes the board video control register (T-Unit or W-Unit layout).
    #[inline]
    pub fn write_control(&mut self, data: u16) {
        self.control = data;
        match self.variant {
            Dma2Variant::TUnit => {
                if (data & 0x0080) == 0 || !self.gfx_rom_large {
                    self.gfxbank_offset[0] = 0x00_0000;
                } else {
                    self.gfxbank_offset[0] = 0x80_0000;
                }
                self.videobank_select = ((data >> 5) & 1) as u8;
            }
            Dma2Variant::WUnit | Dma2Variant::XUnit => {
                self.gfxbank_offset[0] = 0x80_0000 * usize::from((data >> 8) & 3);
                if self.variant == Dma2Variant::WUnit {
                    self.videobank_select = ((data >> 11) & 1) as u8;
                }
            }
        }
    }

    /// Reads the board video control register.
    #[inline]
    #[must_use]
    pub const fn read_control(&self) -> u16 {
        self.control
    }

    /// Reads a 16-bit palette entry at index `idx` (`0..32768`).
    #[inline]
    #[must_use]
    pub fn read_palette(&self, idx: usize) -> u16 {
        self.palette[idx & (PALETTE_ENTRIES - 1)]
    }

    /// Writes a 16-bit xRGB555 palette entry at index `idx` (`0..32768`).
    #[inline]
    pub fn write_palette(&mut self, idx: usize, val: u16) {
        let i = idx & (PALETTE_ENTRIES - 1);
        self.palette[i] = val;
        self.palette_rgba[i] = rgb555_to_rgba(val);
    }

    /// Reads a 16-bit word from banked graphics ROM (word offset within the mapped window).
    #[inline]
    #[must_use]
    pub fn read_gfxrom(&self, gfxrom: &[u8], word_offset: usize) -> u16 {
        if gfxrom.is_empty() {
            return 0;
        }
        let byte_off = match self.variant {
            Dma2Variant::TUnit => {
                let bank = self.gfxbank_offset[(word_offset >> 21) & 1];
                bank + ((word_offset & 0x01F_FFFF) << 1)
            }
            Dma2Variant::WUnit | Dma2Variant::XUnit => self.gfxbank_offset[0] + (word_offset << 1),
        };
        if byte_off + 1 < gfxrom.len() {
            u16::from(gfxrom[byte_off]) | (u16::from(gfxrom[byte_off + 1]) << 8)
        } else if byte_off < gfxrom.len() {
            u16::from(gfxrom[byte_off])
        } else {
            0
        }
    }

    /// Reads VRAM through the bank-selected window (`videobank_select`: 1 = pixel data, 0 = color).
    #[inline]
    #[must_use]
    pub fn read_vram(&self, word_offset: usize) -> u16 {
        let off = (word_offset << 1) & (VRAM_WORDS - 2);
        if self.videobank_select != 0 {
            (self.vram[off] & 0x00FF) | (self.vram[off + 1] << 8)
        } else {
            (self.vram[off] >> 8) | (self.vram[off + 1] & 0xFF00)
        }
    }

    /// Writes VRAM through the bank-selected window (`videobank_select`: 1 = pixel data, 0 = color).
    #[inline]
    pub fn write_vram(&mut self, word_offset: usize, data: u16) {
        let off = (word_offset << 1) & (VRAM_WORDS - 2);
        if self.videobank_select != 0 {
            let pal = self.dma_reg[reg::PALETTE];
            self.vram[off] = (data & 0x00FF) | ((pal & 0x00FF) << 8);
            self.vram[off + 1] = ((data >> 8) & 0x00FF) | (pal & 0xFF00);
        } else {
            self.vram[off] = (self.vram[off] & 0x00FF) | ((data & 0x00FF) << 8);
            self.vram[off + 1] = (self.vram[off + 1] & 0x00FF) | (data & 0xFF00);
        }
    }

    /// Reads VRAM pixel-data bytes directly (two pixels packed into one `u16`).
    #[inline]
    #[must_use]
    pub fn read_vram_data(&self, word_offset: usize) -> u16 {
        let off = (word_offset << 1) & (VRAM_WORDS - 2);
        (self.vram[off] & 0x00FF) | (self.vram[off + 1] << 8)
    }

    /// Writes VRAM pixel-data bytes directly, stamping the current `DMA_PALETTE` into high bytes.
    #[inline]
    pub fn write_vram_data(&mut self, word_offset: usize, data: u16) {
        let off = (word_offset << 1) & (VRAM_WORDS - 2);
        let pal = self.dma_reg[reg::PALETTE];
        self.vram[off] = (data & 0x00FF) | ((pal & 0x00FF) << 8);
        self.vram[off + 1] = ((data >> 8) & 0x00FF) | (pal & 0xFF00);
    }

    /// Reads VRAM palette/color bytes directly.
    #[inline]
    #[must_use]
    pub fn read_vram_color(&self, word_offset: usize) -> u16 {
        let off = (word_offset << 1) & (VRAM_WORDS - 2);
        (self.vram[off] >> 8) | (self.vram[off + 1] & 0xFF00)
    }

    /// Writes VRAM palette/color bytes directly without disturbing low pixel bytes.
    #[inline]
    pub fn write_vram_color(&mut self, word_offset: usize, data: u16) {
        let off = (word_offset << 1) & (VRAM_WORDS - 2);
        self.vram[off] = (self.vram[off] & 0x00FF) | ((data & 0x00FF) << 8);
        self.vram[off + 1] = (self.vram[off + 1] & 0x00FF) | (data & 0xFF00);
    }

    /// Copies `1024` VRAM words from `bit_addr >> 3` into the internal shift register.
    #[inline]
    pub fn to_shiftreg(&mut self, bit_addr: u32) {
        let start = ((bit_addr >> 3) as usize) & (VRAM_WORDS - 1);
        if start + SHIFTREG_WORDS <= VRAM_WORDS {
            self.shiftreg.copy_from_slice(&self.vram[start..start + SHIFTREG_WORDS]);
        } else {
            for (i, dst) in self.shiftreg.iter_mut().enumerate() {
                *dst = self.vram[(start + i) & (VRAM_WORDS - 1)];
            }
        }
    }

    /// Copies `1024` words from the internal shift register into VRAM at `bit_addr >> 3`.
    #[inline]
    pub fn from_shiftreg(&mut self, bit_addr: u32) {
        let start = ((bit_addr >> 3) as usize) & (VRAM_WORDS - 1);
        if start + SHIFTREG_WORDS <= VRAM_WORDS {
            self.vram[start..start + SHIFTREG_WORDS].copy_from_slice(&self.shiftreg);
        } else {
            for (i, &src) in self.shiftreg.iter().enumerate() {
                self.vram[(start + i) & (VRAM_WORDS - 1)] = src;
            }
        }
    }

    /// Reads a DMA2 register (`reg_idx & 0xF`). Register 0 aliases register 1 (`COMMAND`).
    #[inline]
    #[must_use]
    pub fn read_dma(&self, reg_idx: usize) -> u16 {
        let idx = reg_idx & 0xF;
        if idx == 0 { self.dma_reg[reg::COMMAND] } else { self.dma_reg[idx] }
    }

    /// Writes a DMA2 register (`reg_idx & 0xF`) and executes a blit when `COMMAND` bit 15 is set.
    ///
    /// Returns `true` if `dma_irq` was cleared (caller should deassert TMS `INT1`).
    pub fn write_dma(&mut self, reg_idx: usize, data: u16, gfxrom: &[u8]) -> bool {
        const REG_MAP: [[usize; 16]; 2] = [
            [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 16, 17, 14, 15],
            [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        ];
        let bank = usize::from((self.dma_reg[reg::CONFIG] >> 5) & 1);
        let regnum = REG_MAP[bank][reg_idx & 0xF];
        self.dma_reg[regnum] = data;

        if regnum != reg::COMMAND {
            return false;
        }

        let cleared_irq = self.dma_irq;
        self.dma_irq = false;

        let command = self.dma_reg[reg::COMMAND];
        if (command & 0x8000) == 0 {
            return cleared_irq;
        }

        let bpp_raw = (command >> 12) & 7;
        let bpp = if bpp_raw == 0 { 8 } else { u32::from(bpp_raw) };

        let (zero_op, nonzero_op) = decode_pixel_ops(command & 0x0F);

        let xpos = i32::from(self.dma_reg[reg::XSTART] & (XPOS_MASK as u16));
        let ypos = i32::from(self.dma_reg[reg::YSTART] & (YPOS_MASK as u16));
        let width = i32::from(self.dma_reg[reg::WIDTH] & 0x03FF);
        let height = i32::from(self.dma_reg[reg::HEIGHT] & 0x03FF);
        let palette = self.dma_reg[reg::PALETTE] & 0x7F00;
        let color = palette | (self.dma_reg[reg::COLOR] & 0x00FF);
        let xflip = (command & 0x0010) != 0;
        let yflip = (command & 0x0020) != 0;
        let skip = (command & 0x0080) != 0;
        let preskip = u32::from((command >> 8) & 3);
        let postskip = u32::from((command >> 10) & 3);
        let xstep = if self.dma_reg[reg::SCALE_X] != 0 {
            i32::from(self.dma_reg[reg::SCALE_X])
        } else {
            0x100
        };
        let ystep = if self.dma_reg[reg::SCALE_Y] != 0 {
            i32::from(self.dma_reg[reg::SCALE_Y])
        } else {
            0x100
        };

        let topclip = i32::from(self.dma_reg[reg::TOPCLIP] & 0x01FF);
        let botclip = i32::from(self.dma_reg[reg::BOTCLIP] & 0x01FF);
        let leftclip = i32::from(self.dma_reg[reg::LEFTCLIP] & 0x03FF);
        let rightclip = i32::from(self.dma_reg[reg::RIGHTCLIP] & 0x03FF);

        let mut gfxoffset =
            u32::from(self.dma_reg[reg::OFFSETLO]) | (u32::from(self.dma_reg[reg::OFFSETHI]) << 16);
        if (command & 0x0F) == 0x0C {
            gfxoffset = 0;
        }
        if !self.gfx_rom_large && gfxoffset >= 0x0200_0000 {
            gfxoffset -= 0x0200_0000;
        }
        if gfxoffset >= 0xF800_0000 {
            gfxoffset -= 0xF800_0000;
        }

        let pixels: u64 = if gfxoffset < 0x1000_0000
            && (zero_op != PixelOp::Skip || nonzero_op != PixelOp::Skip)
        {
            let (startskip, endskip) = if (command & 0x0040) != 0 {
                (
                    i32::from(self.dma_reg[reg::LRSKIP] & 0x00FF),
                    i32::from(self.dma_reg[reg::LRSKIP] >> 8),
                )
            } else {
                (0, i32::from(self.dma_reg[reg::LRSKIP]))
            };

            let params = BlitParams {
                offset: gfxoffset as usize,
                xpos,
                ypos,
                width,
                height,
                palette,
                color,
                yflip,
                xflip,
                skip,
                preskip,
                postskip,
                topclip,
                botclip,
                leftclip,
                rightclip,
                startskip,
                endskip,
                xstep,
                ystep,
                bpp,
                zero_op,
                nonzero_op,
            };

            if xstep == 0x100 && ystep == 0x100 {
                self.blit_unscaled(&params, gfxrom);
                (width as u64) * (height as u64)
            } else {
                self.blit_scaled(&params, gfxrom);
                (((width as u64) << 8) / (xstep as u64)) * (((height as u64) << 8) / (ystep as u64))
            }
        } else {
            0
        };

        // 41 ns per pixel converted to TMS340x0 CPU cycles.
        let cycles = ((pixels.saturating_mul(41).saturating_mul(u64::from(self.cpu_clock_hz)))
            / 1_000_000_000)
            .clamp(1, i32::MAX as u64) as i32;
        self.dma_cycles_left = cycles;

        cleared_irq
    }

    /// Renders one scanline from local VRAM into `dst_rgba` (4 bytes per pixel).
    ///
    /// `vis_min_x` is the pixel column of the visible screen's left edge; `vis_width` is the
    /// visible width in pixels.
    pub fn render_scanline(
        &self,
        dst_rgba: &mut [u8],
        params: &TmsDisplayParams,
        vis_min_x: usize,
        vis_width: usize,
    ) {
        let pixels = dst_rgba.as_chunks_mut::<4>().0;
        let out_w = pixels.len().min(vis_width);
        if !params.enabled {
            for px in &mut pixels[..out_w] {
                *px = [0, 0, 0, 0xFF];
            }
            return;
        }

        let (row_base, mut col) = match self.variant {
            Dma2Variant::XUnit => {
                let fulladdr =
                    ((usize::from(params.rowaddr) << 16) | usize::from(params.coladdr)) >> 3;
                (fulladdr & 0x3_FE00, fulladdr & 0x1FF)
            }
            Dma2Variant::TUnit | Dma2Variant::WUnit => (
                (usize::from(params.rowaddr) << 9) & 0x3_FE00,
                (usize::from(params.coladdr) << 1) & 0x1FF,
            ),
        };

        let src_row = &self.vram[row_base..row_base + 512];
        let pal = &self.palette_rgba;

        let active_start = params.heblnk.max(vis_min_x);
        let active_end = params.hsblnk.min(vis_min_x + out_w);

        // Blank left margin before heblnk.
        let left_blank = active_start.saturating_sub(vis_min_x).min(out_w);
        for px in &mut pixels[..left_blank] {
            *px = [0, 0, 0, 0xFF];
        }

        // Advance column address if active_start is past heblnk.
        if active_start > params.heblnk {
            col = (col + (active_start - params.heblnk)) & 0x1FF;
        }

        // Active visible region.
        if active_start < active_end {
            let start_i = active_start - vis_min_x;
            let end_i = active_end - vis_min_x;
            for px in &mut pixels[start_i..end_i] {
                let idx = usize::from(src_row[col] & 0x7FFF);
                *px = pal[idx];
                col = (col + 1) & 0x1FF;
            }
        }

        // Blank right margin after hsblnk.
        let right_start = active_end.saturating_sub(vis_min_x).min(out_w);
        for px in &mut pixels[right_start..out_w] {
            *px = [0, 0, 0, 0xFF];
        }
    }

    /// Unscaled DMA2 blitter path (`xstep == 0x100 && ystep == 0x100`) with hoisted span clipping.
    fn blit_unscaled(&mut self, p: &BlitParams, rom: &[u8]) {
        let bpp = p.bpp as usize;
        let mask = ((1u32 << p.bpp) - 1) as u16;
        let pal = p.palette;
        let color = p.color;
        let mut offset = p.offset;
        let mut sy = p.ypos;
        let ystep_dir = if p.yflip { -1 } else { 1 };
        let xstep_dir = if p.xflip { -1 } else { 1 };
        let clip_l = p.leftclip;
        let clip_r = p.rightclip;
        let max_w_end = p.width - p.endskip;

        for _ in 0..p.height {
            let mut o = offset;
            let mut sx = p.xpos;
            let mut ix = 0i32;
            let mut width = p.width;
            let mut pre = 0i32;
            let mut post = 0i32;

            if p.skip {
                let value = extract_bits(rom, o, 0xFF) as i32;
                o += 8;
                pre = (value & 0x0F) << p.preskip;
                sx = (sx + pre * xstep_dir) & XPOS_MASK;
                ix += pre;
                post = ((value >> 4) & 0x0F) << p.postskip;
                width -= post;
            }

            if sy >= p.topclip && sy <= p.botclip {
                if ix < p.startskip {
                    let tx = p.startskip - ix;
                    ix += tx;
                    o += (tx as usize) * bpp;
                }
                if width > max_w_end {
                    width = max_w_end;
                }

                let count = width - ix;
                if count > 0 {
                    let row = &mut self.vram[(sy as usize) * 512..(sy as usize) * 512 + 1024];
                    // Fast path when horizontal span does not wrap 0..1024 and stays contiguous.
                    if !p.xflip && sx + count <= 1024 {
                        let span_l = sx.max(clip_l);
                        let span_r = (sx + count - 1).min(clip_r);
                        if span_l <= span_r {
                            let skip_left = (span_l - sx) as usize;
                            let draw_len = (span_r - span_l + 1) as usize;
                            let mut bit_o = o + skip_left * bpp;
                            let dst = &mut row[span_l as usize..span_l as usize + draw_len];
                            blit_span_forward(
                                dst,
                                rom,
                                &mut bit_o,
                                bpp,
                                mask,
                                pal,
                                color,
                                p.zero_op,
                                p.nonzero_op,
                            );
                        }
                    } else {
                        let mut bit_o = o;
                        for _ in 0..count {
                            if sx >= clip_l && sx <= clip_r {
                                write_pixel(
                                    &mut row[sx as usize],
                                    rom,
                                    bit_o,
                                    mask,
                                    pal,
                                    color,
                                    p.zero_op,
                                    p.nonzero_op,
                                );
                            }
                            sx = (sx + xstep_dir) & XPOS_MASK;
                            bit_o += bpp;
                        }
                    }
                }
            }

            sy = (sy + ystep_dir) & YPOS_MASK;
            if p.skip {
                offset += 8;
                let rem = p.width - pre - post;
                if rem > 0 {
                    offset += (rem as usize) * bpp;
                }
            } else {
                offset += (p.width as usize) * bpp;
            }
        }
    }

    /// Scaled DMA2 blitter path (`xstep != 0x100 || ystep != 0x100`).
    fn blit_scaled(&mut self, p: &BlitParams, rom: &[u8]) {
        let bpp = p.bpp as usize;
        let mask = ((1u32 << p.bpp) - 1) as u16;
        let pal = p.palette;
        let color = p.color;
        let height_fp = p.height << 8;
        let startskip_fp = p.startskip << 8;
        let max_w_end = p.width - p.endskip;
        let xstep = p.xstep;
        let ystep = p.ystep;
        let xstep_dir = if p.xflip { -1 } else { 1 };
        let ystep_dir = if p.yflip { -1 } else { 1 };
        let clip_l = p.leftclip;
        let clip_r = p.rightclip;

        let mut offset = p.offset;
        let mut sy = p.ypos;
        let mut iy = 0i32;

        while iy < height_fp {
            let mut o = offset;
            let mut sx = p.xpos;
            let mut ix = 0i32;
            let mut width_fp = p.width << 8;
            let mut pre_fp = 0i32;
            let mut post_fp = 0i32;

            if p.skip {
                let value = extract_bits(rom, o, 0xFF) as i32;
                o += 8;
                pre_fp = (value & 0x0F) << (p.preskip + 8);
                let tx = pre_fp / xstep;
                sx = (sx + tx * xstep_dir) & XPOS_MASK;
                ix += tx * xstep;
                post_fp = ((value >> 4) & 0x0F) << (p.postskip + 8);
                width_fp -= post_fp;
            }

            if sy >= p.topclip && sy <= p.botclip {
                if ix < startskip_fp {
                    let tx = ((startskip_fp - ix) / xstep) * xstep;
                    ix += tx;
                    o += ((tx >> 8) as usize) * bpp;
                }
                if (width_fp >> 8) > max_w_end {
                    width_fp = max_w_end << 8;
                }

                let row = &mut self.vram[(sy as usize) * 512..(sy as usize) * 512 + 1024];
                let mut bit_o = o;
                while ix < width_fp {
                    if sx >= clip_l && sx <= clip_r {
                        write_pixel(
                            &mut row[sx as usize],
                            rom,
                            bit_o,
                            mask,
                            pal,
                            color,
                            p.zero_op,
                            p.nonzero_op,
                        );
                    }
                    sx = (sx + xstep_dir) & XPOS_MASK;
                    let prev_px = ix >> 8;
                    ix += xstep;
                    let adv = (ix >> 8) - prev_px;
                    bit_o += (adv as usize) * bpp;
                }
            }

            sy = (sy + ystep_dir) & YPOS_MASK;
            let prev_py = iy >> 8;
            iy += ystep;
            let mut ty = (iy >> 8) - prev_py;

            if !p.skip {
                offset += (ty as usize) * (p.width as usize) * bpp;
            } else if ty > 0 {
                ty -= 1;
                let mut o_next = offset + 8;
                let rem = p.width - ((pre_fp + post_fp) >> 8);
                if rem > 0 {
                    o_next += (rem as usize) * bpp;
                }
                while ty > 0 {
                    ty -= 1;
                    let value = extract_bits(rom, o_next, 0xFF) as i32;
                    o_next += 8;
                    let pre = (value & 0x0F) << p.preskip;
                    let post = ((value >> 4) & 0x0F) << p.postskip;
                    let w = p.width - pre - post;
                    if w > 0 {
                        o_next += (w as usize) * bpp;
                    }
                }
                offset = o_next;
            }
        }
    }
}

/// Decodes the low 4 bits of `DMA_COMMAND` into `(zero_op, nonzero_op)`.
#[inline(always)]
const fn decode_pixel_ops(cmd_lo: u16) -> (PixelOp, PixelOp) {
    match cmd_lo & 0x0F {
        0 => (PixelOp::Skip, PixelOp::Skip),
        1 => (PixelOp::Copy, PixelOp::Skip),
        2 => (PixelOp::Skip, PixelOp::Copy),
        3 => (PixelOp::Copy, PixelOp::Copy),
        4 | 5 => (PixelOp::Color, PixelOp::Skip),
        6 | 7 => (PixelOp::Color, PixelOp::Copy),
        8 | 10 => (PixelOp::Skip, PixelOp::Color),
        9 | 11 => (PixelOp::Copy, PixelOp::Color),
        _ => (PixelOp::Color, PixelOp::Color),
    }
}

/// Writes one pixel according to `(zero_op, nonzero_op)`.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn write_pixel(
    dst: &mut u16,
    rom: &[u8],
    bit_off: usize,
    mask: u16,
    pal: u16,
    color: u16,
    zero_op: PixelOp,
    nonzero_op: PixelOp,
) {
    if zero_op == nonzero_op {
        match zero_op {
            PixelOp::Color => *dst = color,
            PixelOp::Copy => *dst = extract_bits(rom, bit_off, mask) | pal,
            PixelOp::Skip => {}
        }
    } else {
        let px = extract_bits(rom, bit_off, mask);
        if px != 0 {
            match nonzero_op {
                PixelOp::Color => *dst = color,
                PixelOp::Copy => *dst = px | pal,
                PixelOp::Skip => {}
            }
        } else {
            match zero_op {
                PixelOp::Color => *dst = color,
                PixelOp::Copy => *dst = pal,
                PixelOp::Skip => {}
            }
        }
    }
}

/// Hot inner span blitter for unclipped forward spans (branch-free per pixel for common modes).
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn blit_span_forward(
    dst: &mut [u16],
    rom: &[u8],
    bit_o: &mut usize,
    bpp: usize,
    mask: u16,
    pal: u16,
    color: u16,
    zero_op: PixelOp,
    nonzero_op: PixelOp,
) {
    let mut o = *bit_o;
    match (zero_op, nonzero_op) {
        (PixelOp::Color, PixelOp::Color) => {
            dst.fill(color);
            o += dst.len() * bpp;
        }
        (PixelOp::Copy, PixelOp::Copy) => {
            for slot in dst.iter_mut() {
                *slot = extract_bits(rom, o, mask) | pal;
                o += bpp;
            }
        }
        (PixelOp::Skip, PixelOp::Copy) => {
            for slot in dst.iter_mut() {
                let px = extract_bits(rom, o, mask);
                if px != 0 {
                    *slot = px | pal;
                }
                o += bpp;
            }
        }
        (PixelOp::Skip, PixelOp::Color) => {
            for slot in dst.iter_mut() {
                if extract_bits(rom, o, mask) != 0 {
                    *slot = color;
                }
                o += bpp;
            }
        }
        _ => {
            for slot in dst.iter_mut() {
                write_pixel(slot, rom, o, mask, pal, color, zero_op, nonzero_op);
                o += bpp;
            }
        }
    }
    *bit_o = o;
}

impl Stateful for MidwayDma2 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DMA2", 1, |io, _v| {
            self.variant.state(io);
            self.gfx_rom_large.state(io);
            self.control.state(io);
            let mut b0 = self.gfxbank_offset[0] as u32;
            let mut b1 = self.gfxbank_offset[1] as u32;
            b0.state(io);
            b1.state(io);
            self.gfxbank_offset = [b0 as usize, b1 as usize];
            self.videobank_select.state(io);
            self.dma_reg.state(io);
            self.vram.state(io);
            self.shiftreg.state(io);
            self.palette.state(io);
            self.dma_cycles_left.state(io);
            self.dma_irq.state(io);
            if io.loading() {
                self.vram.resize(VRAM_WORDS, 0);
                self.shiftreg.resize(SHIFTREG_WORDS, 0);
                self.palette.resize(PALETTE_ENTRIES, 0);
                self.palette_rgba.resize(PALETTE_ENTRIES, [0, 0, 0, 0xFF]);
                self.rebuild_palette_rgba();
            }
        });
    }
}
