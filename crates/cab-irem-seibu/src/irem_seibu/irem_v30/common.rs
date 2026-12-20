//! Shared hardware building blocks for Irem NEC V30/V33/V35 arcade boards
//! (`m72`, `m90`, `m92`, `m107`).
//!
//! Includes:
//! - [`Pic8259`]: Intel 8259A / NEC uPD71059C programmable interrupt controller.
//! - [`RstNegBuffer`]: Open-collector Z80 IM 0 `RST` interrupt vector encoder.
//! - [`SoundLatch8`]: 8-bit CPU-to-CPU command latch with separate acknowledge.
//! - [`M72Audio`]: Irem M72 / M81 / M82 / M84 / M85 / M90 sample ROM pointer + 8-bit DAC.
//! - [`Mb8421Dpram`]: Fujitsu MB8421/MB8431 2Kx16 dual-port SRAM with mailbox IRQs.
//! - [`Upd4701`]: NEC uPD4701A dual-axis incremental encoder (trackball) interface.
//! - [`Eeprom2864`]: 8 KiB parallel 28C64 EEPROM backed by `.sav` persistence.
//! - Planar 4bpp tile/sprite decoders and 5-bit RGB palette helpers.

use forge_state::{StateIo, Stateful};

/// Expands a 5-bit color channel (`0..=31`) to an 8-bit channel (`0..=255`).
#[inline]
#[must_use]
pub const fn pal5bit(v: u8) -> u8 {
    let c = v & 0x1F;
    (c << 3) | (c >> 2)
}

/// Converts a 15-bit `xBGR_555` little-endian color word to packed RGBA8888 (`[R, G, B, 255]`).
#[inline]
#[must_use]
pub const fn xbgr555_to_rgba(word: u16) -> [u8; 4] {
    let r = pal5bit((word & 0x1F) as u8);
    let g = pal5bit(((word >> 5) & 0x1F) as u8);
    let b = pal5bit(((word >> 10) & 0x1F) as u8);
    [r, g, b, 0xFF]
}

/// Intel 8259A / NEC uPD71059C Programmable Interrupt Controller.
///
/// Models ICW1-ICW4 initialization, OCW1-OCW3 operational control, edge- and
/// level-triggered IR0..IR7 inputs, automatic EOI (`ICW4` bit 1), non-specific
/// and specific EOI, and IMR/IRR/ISR readback.
#[derive(Clone, Debug)]
pub struct Pic8259 {
    /// Interrupt Request Register (latched pending requests, bits 0..7).
    irr: u8,
    /// In-Service Register (active interrupts awaiting EOI, bits 0..7).
    isr: u8,
    /// Interrupt Mask Register (`1` = masked, bits 0..7).
    imr: u8,
    /// Last sampled physical IR0..IR7 pin levels (for rising-edge detection).
    ir_lines: u8,
    /// Vector base high 5 bits (from ICW2, `base & 0xF8`).
    vector_base: u8,
    /// True when level-triggered mode is selected (`ICW1` bit 3).
    level_triggered: bool,
    /// True when single-PIC mode is selected (`ICW1` bit 1).
    single: bool,
    /// True when ICW4 is expected (`ICW1` bit 0).
    expect_icw4: bool,
    /// True when Automatic EOI is active (`ICW4` bit 1).
    auto_eoi: bool,
    /// True when Special Mask Mode is active (OCW3).
    special_mask: bool,
    /// True when port 0 reads ISR instead of IRR (OCW3).
    read_isr: bool,
    /// Initialization state machine (`0` = ready, `1` = expect ICW2, `2` = expect ICW3, `3` = expect ICW4).
    init_state: u8,
    /// Lowest-priority IR line (default 7, meaning IR0 has highest priority).
    lowest_prio: u8,
}

impl Default for Pic8259 {
    fn default() -> Self {
        Self::new()
    }
}

impl Pic8259 {
    /// Creates a freshly reset 8259A PIC.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            irr: 0,
            isr: 0,
            imr: 0,
            ir_lines: 0,
            vector_base: 0,
            level_triggered: false,
            single: true,
            expect_icw4: false,
            auto_eoi: false,
            special_mask: false,
            read_isr: false,
            init_state: 0,
            lowest_prio: 7,
        }
    }

    /// Resets the PIC to power-on state.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Drives external interrupt line `ir` (`0..=7`) to `high`.
    pub fn set_ir(&mut self, ir: u8, high: bool) {
        let mask = 1u8 << (ir & 7);
        let prev = (self.ir_lines & mask) != 0;
        if high {
            self.ir_lines |= mask;
            if self.level_triggered || !prev {
                self.irr |= mask;
            }
        } else {
            self.ir_lines &= !mask;
            self.irr &= !mask;
        }
    }

    /// Reads PIC register `a0` (`0` = IRR/ISR, `1` = IMR).
    #[must_use]
    pub const fn read(&self, a0: u8) -> u8 {
        if a0 & 1 == 0 { if self.read_isr { self.isr } else { self.irr } } else { self.imr }
    }

    /// Writes PIC register `a0` (`0` = ICW1/OCW2/OCW3, `1` = ICW2..4/OCW1).
    pub fn write(&mut self, a0: u8, val: u8) {
        if a0 & 1 == 0 {
            if val & 0x10 != 0 {
                // ICW1
                self.irr = 0;
                self.isr = 0;
                self.imr = 0;
                self.lowest_prio = 7;
                self.special_mask = false;
                self.read_isr = false;
                self.auto_eoi = false;
                self.level_triggered = (val & 0x08) != 0;
                self.single = (val & 0x02) != 0;
                self.expect_icw4 = (val & 0x01) != 0;
                self.init_state = 1;
            } else if val & 0x08 == 0 {
                // OCW2
                let cmd = (val >> 5) & 7;
                let level = val & 7;
                match cmd {
                    1 => {
                        // Non-specific EOI
                        if let Some(bit) = self.highest_isr_bit() {
                            self.isr &= !(1u8 << bit);
                        }
                    }
                    3 => {
                        // Specific EOI
                        self.isr &= !(1u8 << level);
                    }
                    5 => {
                        // Rotate on non-specific EOI
                        if let Some(bit) = self.highest_isr_bit() {
                            self.isr &= !(1u8 << bit);
                            self.lowest_prio = bit;
                        }
                    }
                    6 => {
                        // Set priority
                        self.lowest_prio = level;
                    }
                    7 => {
                        // Rotate on specific EOI
                        self.isr &= !(1u8 << level);
                        self.lowest_prio = level;
                    }
                    _ => {}
                }
            } else {
                // OCW3
                if val & 0x02 != 0 {
                    self.read_isr = (val & 0x01) != 0;
                }
                if val & 0x40 != 0 {
                    self.special_mask = (val & 0x20) != 0;
                }
            }
        } else {
            match self.init_state {
                1 => {
                    // ICW2
                    self.vector_base = val & 0xF8;
                    if !self.single {
                        self.init_state = 2;
                    } else if self.expect_icw4 {
                        self.init_state = 3;
                    } else {
                        self.init_state = 0;
                    }
                }
                2 => {
                    // ICW3 (cascade)
                    self.init_state = if self.expect_icw4 { 3 } else { 0 };
                }
                3 => {
                    // ICW4
                    self.auto_eoi = (val & 0x02) != 0;
                    self.init_state = 0;
                }
                _ => {
                    // OCW1 (IMR)
                    self.imr = val;
                }
            }
        }
    }

    fn highest_isr_bit(&self) -> Option<u8> {
        for offset in 1..=8u8 {
            let bit = (self.lowest_prio + offset) & 7;
            if self.isr & (1u8 << bit) != 0 {
                return Some(bit);
            }
        }
        None
    }

    fn highest_pending_ir(&self) -> Option<u8> {
        let active = self.irr & !self.imr;
        if active == 0 {
            return None;
        }
        let in_service = if self.special_mask { self.isr & !self.imr } else { self.isr };
        for offset in 1..=8u8 {
            let bit = (self.lowest_prio + offset) & 7;
            let mask = 1u8 << bit;
            if in_service & mask != 0 {
                // Equal or higher priority interrupt already in service.
                return None;
            }
            if active & mask != 0 {
                return Some(bit);
            }
        }
        None
    }

    /// Non-destructively polls the highest-priority pending interrupt vector, if any.
    #[must_use]
    pub fn poll_irq(&self) -> Option<u8> {
        self.highest_pending_ir().map(|ir| self.vector_base | ir)
    }

    /// Acknowledges (`INTA`) the highest-priority pending interrupt and returns its vector.
    pub fn acknowledge(&mut self) -> u8 {
        if let Some(ir) = self.highest_pending_ir() {
            let mask = 1u8 << ir;
            if !self.level_triggered {
                self.irr &= !mask;
            }
            if !self.auto_eoi {
                self.isr |= mask;
            }
            self.vector_base | ir
        } else {
            self.vector_base | 7
        }
    }
}

impl Stateful for Pic8259 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"P859", 1, |io, _| {
            self.irr.state(io);
            self.isr.state(io);
            self.imr.state(io);
            self.ir_lines.state(io);
            self.vector_base.state(io);
            self.level_triggered.state(io);
            self.single.state(io);
            self.expect_icw4.state(io);
            self.auto_eoi.state(io);
            self.special_mask.state(io);
            self.read_isr.state(io);
            self.init_state.state(io);
            self.lowest_prio.state(io);
        });
    }
}

/// Negative-logic open-collector Z80 IM 0 `RST` vector buffer used on Irem M72 and M90
/// sound boards.
///
/// Pulling `rst18` pulls D5 low (`0xDF` = `RST 18h`); pulling `rst28` pulls D4 low
/// (`0xEF` = `RST 28h`); pulling `rst30` pulls D3 low (`0xF7` = `RST 30h`). When multiple
/// lines are active simultaneously, their 0-bits combine (for example `rst18` + `rst28` =
/// `0xCF` = `RST 08h`).
#[derive(Clone, Copy, Debug, Default)]
pub struct RstNegBuffer {
    /// Active bitmask of cleared data lines (`0x20` = RST 18h, `0x10` = RST 28h, `0x08` = RST 30h).
    mask: u8,
}

impl RstNegBuffer {
    /// Creates a cleared buffer (no active interrupts).
    #[must_use]
    pub const fn new() -> Self {
        Self { mask: 0 }
    }

    /// Resets all inputs to inactive.
    pub fn reset(&mut self) {
        self.mask = 0;
    }

    /// Asserts or clears the `RST 18h` (`0xDF`, D5) line.
    #[inline]
    pub fn set_rst18(&mut self, active: bool) {
        if active {
            self.mask |= 0x20;
        } else {
            self.mask &= !0x20;
        }
    }

    /// Asserts or clears the `RST 28h` (`0xEF`, D4) line.
    #[inline]
    pub fn set_rst28(&mut self, active: bool) {
        if active {
            self.mask |= 0x10;
        } else {
            self.mask &= !0x10;
        }
    }

    /// Returns `true` while any `RST` line is asserted (`/INT` low).
    #[inline]
    #[must_use]
    pub const fn int_active(&self) -> bool {
        self.mask != 0
    }

    /// Returns the Z80 IM 0 `RST` opcode driven onto the data bus during INTA.
    #[inline]
    #[must_use]
    pub const fn vector(&self) -> u8 {
        !self.mask
    }
}

impl Stateful for RstNegBuffer {
    fn state(&mut self, io: &mut StateIo) {
        self.mask.state(io);
    }
}

/// Single-byte bidirectional/unidirectional command latch with pending flag.
#[derive(Clone, Copy, Debug, Default)]
pub struct SoundLatch8 {
    /// Latched 8-bit command value.
    pub value: u8,
    /// True while a written byte has not yet been acknowledged (or read).
    pub pending: bool,
}

impl SoundLatch8 {
    /// Creates an empty latch.
    #[must_use]
    pub const fn new() -> Self {
        Self { value: 0, pending: false }
    }

    /// Resets the latch value and pending flag.
    pub fn reset(&mut self) {
        self.value = 0;
        self.pending = false;
    }

    /// Writes a new byte and sets `pending`.
    #[inline]
    pub fn write(&mut self, val: u8) {
        self.value = val;
        self.pending = true;
    }

    /// Reads the latched byte without clearing `pending` (for separate-acknowledge latches).
    #[inline]
    #[must_use]
    pub const fn read_keep(&self) -> u8 {
        self.value
    }

    /// Reads the latched byte and clears `pending`.
    #[inline]
    pub fn read_ack(&mut self) -> u8 {
        self.pending = false;
        self.value
    }

    /// Clears `pending` explicitly.
    #[inline]
    pub fn acknowledge(&mut self) {
        self.pending = false;
    }
}

impl Stateful for SoundLatch8 {
    fn state(&mut self, io: &mut StateIo) {
        self.value.state(io);
        self.pending.state(io);
    }
}

/// The scale of [`M72Audio::dac_i16`], which is half of the DAC's range, for `levels::route`.
pub const DAC: f64 = 2.0;

/// Irem M72 / M81 / M82 / M84 / M85 / M90 sample ROM pointer and 8-bit unsigned R2R DAC.
#[derive(Clone, Copy, Debug)]
pub struct M72Audio {
    /// Current byte address in the sample ROM.
    pub sample_addr: u32,
    /// Current unsigned 8-bit DAC latch (`0x80` = zero / center).
    pub dac_level: u8,
}

impl Default for M72Audio {
    fn default() -> Self {
        Self::new()
    }
}

impl M72Audio {
    /// Creates a freshly reset M72 audio interface (DAC centered at `0x80` for silent idle).
    #[must_use]
    pub const fn new() -> Self {
        Self { sample_addr: 0, dac_level: 0x80 }
    }

    /// Resets sample pointer and centers DAC output.
    pub fn reset(&mut self) {
        self.sample_addr = 0;
        self.dac_level = 0x80;
    }

    /// Sets the sample start byte address directly.
    #[inline]
    pub fn set_sample_start(&mut self, start: u32) {
        self.sample_addr = start;
    }

    /// Sets sample start address with 5-bit alignment (R-Type II / M81 / M82 / M84 / M90).
    #[inline]
    pub fn rtype2_sample_addr_w(&mut self, offset: u8, data: u8) {
        let mut addr = self.sample_addr >> 5;
        if offset & 1 != 0 {
            addr = (addr & 0x00FF) | (u32::from(data) << 8);
        } else {
            addr = (addr & 0xFF00) | u32::from(data);
        }
        self.sample_addr = addr << 5;
    }

    /// Sets sample start address with 4-bit alignment (Pound for Pound / M99).
    #[inline]
    pub fn poundfor_sample_addr_w(&mut self, offset: u8, data: u8) {
        if offset > 1 {
            return;
        }
        let mut addr = self.sample_addr >> 4;
        if offset & 1 != 0 {
            addr = (addr & 0x00FF) | (u32::from(data) << 8);
        } else {
            addr = (addr & 0xFF00) | u32::from(data);
        }
        self.sample_addr = addr << 4;
    }

    /// Reads the current sample byte from `samples_rom` (returns `0` if empty or out of bounds).
    #[inline]
    #[must_use]
    pub fn sample_r(&self, samples_rom: &[u8]) -> u8 {
        if samples_rom.is_empty() {
            return 0;
        }
        let idx = (self.sample_addr as usize) % samples_rom.len();
        samples_rom[idx]
    }

    /// Writes `data` to the 8-bit DAC and increments `sample_addr`.
    #[inline]
    pub fn sample_w(&mut self, data: u8) {
        self.dac_level = data;
        self.sample_addr = self.sample_addr.wrapping_add(1);
    }

    /// Writes `data` directly to the 8-bit DAC without advancing `sample_addr`.
    #[inline]
    pub fn dac_write(&mut self, data: u8) {
        self.dac_level = data;
    }

    /// Returns the current DAC output as a centered signed 16-bit PCM sample.
    #[inline]
    #[must_use]
    pub const fn dac_i16(&self) -> i16 {
        ((self.dac_level as i16) - 128) << 7
    }
}

impl Stateful for M72Audio {
    fn state(&mut self, io: &mut StateIo) {
        self.sample_addr.state(io);
        self.dac_level.state(io);
    }
}

/// Fujitsu MB8421 + MB8431 2Kx16 (4096-byte) dual-port SRAM with mailbox interrupts.
///
/// Left port (main V30 at `0xB0000..=0xB0FFF`) writes to word `0x7FF` (`0xFFE`/`0xFFF`)
/// assert `intr` (routed to i8751 `/INT0`); right port (MCU at `0xC000..=0xCFFF`) reads of
/// `0xFFE`/`0xFFF` clear `intr`.
#[derive(Clone, Debug)]
pub struct Mb8421Dpram {
    /// 4096 bytes of shared little-endian dual-port RAM.
    pub ram: [u8; 0x1000],
    /// Left-port interrupt output (`/INTL`, asserted when right writes word `0x7FE`).
    pub intl: bool,
    /// Right-port interrupt output (`/INTR`, asserted when left writes word `0x7FF`).
    pub intr: bool,
}

impl Default for Mb8421Dpram {
    fn default() -> Self {
        Self::new()
    }
}

impl Mb8421Dpram {
    /// Creates a zeroed dual-port SRAM.
    #[must_use]
    pub const fn new() -> Self {
        Self { ram: [0; 0x1000], intl: false, intr: false }
    }

    /// Resets RAM contents and interrupt latches.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.intl = false;
        self.intr = false;
    }

    /// Left-side (main V30) byte read at `offset` (`0x000..=0xFFF`).
    pub fn left_read_u8(&mut self, offset: usize) -> u8 {
        let off = offset & 0x0FFF;
        if (off >> 1) == 0x7FE {
            self.intl = false;
        }
        self.ram[off]
    }

    /// Left-side (main V30) byte write at `offset` (`0x000..=0xFFF`).
    pub fn left_write_u8(&mut self, offset: usize, val: u8) {
        let off = offset & 0x0FFF;
        self.ram[off] = val;
        if (off >> 1) == 0x7FF {
            self.intr = true;
        }
    }

    /// Right-side (MCU) byte read at `offset` (`0x000..=0xFFF`).
    pub fn right_read_u8(&mut self, offset: usize) -> u8 {
        let off = offset & 0x0FFF;
        if (off >> 1) == 0x7FF {
            self.intr = false;
        }
        self.ram[off]
    }

    /// Right-side (MCU) byte write at `offset` (`0x000..=0xFFF`).
    pub fn right_write_u8(&mut self, offset: usize, val: u8) {
        let off = offset & 0x0FFF;
        self.ram[off] = val;
        if (off >> 1) == 0x7FE {
            self.intl = true;
        }
    }
}

impl Stateful for Mb8421Dpram {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DP84", 1, |io, _| {
            self.ram.state(io);
            self.intl.state(io);
            self.intr.state(io);
        });
    }
}

/// NEC uPD4701A 12-bit X/Y quadrature counter interface (used by Pound for Pound trackballs).
#[derive(Clone, Copy, Debug, Default)]
pub struct Upd4701 {
    /// 12-bit signed X counter.
    pub x: i16,
    /// 12-bit signed Y counter.
    pub y: i16,
    /// Active-low button bits (bit 0 = left, bit 1 = right, bit 2 = middle).
    pub switches: u8,
    /// Byte toggle for reading low/high byte of X/Y latches.
    pub byte_sel: bool,
    /// Axis select (`false` = X, `true` = Y).
    pub axis_sel: bool,
    /// Reset line state.
    pub reset_line: bool,
}

impl Upd4701 {
    /// Creates a reset uPD4701A counter.
    #[must_use]
    pub const fn new() -> Self {
        Self { x: 0, y: 0, switches: 0x07, byte_sel: false, axis_sel: false, reset_line: false }
    }

    /// Resets counters and latches.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Applies per-frame delta movement and active-high button states.
    pub fn update(&mut self, dx: i16, dy: i16, left: bool, right: bool) {
        if !self.reset_line {
            self.x = self.x.wrapping_add(dx) & 0x0FFF;
            self.y = self.y.wrapping_add(dy) & 0x0FFF;
        }
        let mut sw = 0x07u8;
        if left {
            sw &= !0x01;
        }
        if right {
            sw &= !0x02;
        }
        self.switches = sw;
    }

    /// Sets the counter reset line.
    pub fn set_reset(&mut self, active: bool) {
        self.reset_line = active;
        if active {
            self.x = 0;
            self.y = 0;
        }
    }

    /// Reads the multiplexed XY counter/status register (`offset` bit 0 = SF/byte, bit 1 = XY).
    pub fn read_xy(&mut self, offset: u8) -> u8 {
        let val = if (offset & 2) == 0 { self.x as u16 } else { self.y as u16 };
        if (offset & 1) == 0 {
            (val & 0xFF) as u8
        } else {
            (((val >> 8) & 0x0F) as u8) | ((self.switches & 0x07) << 4)
        }
    }
}

impl Stateful for Upd4701 {
    fn state(&mut self, io: &mut StateIo) {
        self.x.state(io);
        self.y.state(io);
        self.switches.state(io);
        self.byte_sel.state(io);
        self.axis_sel.state(io);
        self.reset_line.state(io);
    }
}

/// 8 KiB parallel 28C64 EEPROM (`majtitl2`, `skingame`, `wpksoc`).
#[derive(Clone, Debug)]
pub struct Eeprom2864 {
    /// 8 KiB non-volatile memory contents.
    pub data: Vec<u8>,
}

impl Eeprom2864 {
    /// Creates an 8 KiB EEPROM initialized from optional ROM data (or `0xFF`).
    #[must_use]
    pub fn new(initial: Option<&[u8]>) -> Self {
        let mut data = vec![0xFFu8; 0x2000];
        if let Some(src) = initial {
            let n = src.len().min(0x2000);
            data[..n].copy_from_slice(&src[..n]);
        }
        Self { data }
    }

    /// Reads a byte at `offset & 0x1FFF`.
    #[inline]
    #[must_use]
    pub fn read(&self, offset: usize) -> u8 {
        self.data[offset & 0x1FFF]
    }

    /// Writes a byte at `offset & 0x1FFF`.
    #[inline]
    pub fn write(&mut self, offset: usize, val: u8) {
        self.data[offset & 0x1FFF] = val;
    }

    /// Loads persisted NVRAM bytes.
    pub fn load(&mut self, src: &[u8]) {
        let n = src.len().min(self.data.len());
        self.data[..n].copy_from_slice(&src[..n]);
    }
}

impl Stateful for Eeprom2864 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"EP64", 1, |io, _| {
            self.data.state(io);
        });
    }
}

/// Decodes 4-plane separated 8x8 4bpp tiles (`RGN_FRAC(3,4)..(0,4)`, 8 bytes per plane per tile)
/// into chunky 1-byte-per-pixel data (`num_tiles * 64` bytes).
#[must_use]
pub fn decode_8x8_planar4(rom: &[u8]) -> (Vec<u8>, usize) {
    let plane_size = rom.len() / 4;
    let num_tiles = plane_size / 8;
    let mut out = vec![0u8; num_tiles * 64];
    for t in 0..num_tiles {
        let base = t * 8;
        let dst_base = t * 64;
        for y in 0..8 {
            let b3 = rom[plane_size * 3 + base + y];
            let b2 = rom[plane_size * 2 + base + y];
            let b1 = rom[plane_size + base + y];
            let b0 = rom[base + y];
            let row_dst = dst_base + y * 8;
            for x in 0..8 {
                let shift = 7 - x;
                let px = (((b3 >> shift) & 1) << 3)
                    | (((b2 >> shift) & 1) << 2)
                    | (((b1 >> shift) & 1) << 1)
                    | ((b0 >> shift) & 1);
                out[row_dst + x] = px;
            }
        }
    }
    (out, num_tiles)
}

/// Decodes 4-plane separated 16x16 4bpp sprites (`STEP8(0,1), STEP8(16*8,1)`, `STEP16(0,8)`,
/// 32 bytes per plane per sprite) into chunky 1-byte-per-pixel data (`num_sprites * 256` bytes).
#[must_use]
pub fn decode_16x16_planar4_split(rom: &[u8]) -> (Vec<u8>, usize) {
    let plane_size = rom.len() / 4;
    let num_sprites = plane_size / 32;
    let mut out = vec![0u8; num_sprites * 256];
    for s in 0..num_sprites {
        let base = s * 32;
        let dst_base = s * 256;
        for y in 0..16 {
            let row_dst = dst_base + y * 16;
            // Left 8 pixels: offset y; Right 8 pixels: offset 16 + y.
            for half in 0..2 {
                let off = base + half * 16 + y;
                let b3 = rom[plane_size * 3 + off];
                let b2 = rom[plane_size * 2 + off];
                let b1 = rom[plane_size + off];
                let b0 = rom[off];
                let x_base = half * 8;
                for x in 0..8 {
                    let shift = 7 - x;
                    let px = (((b3 >> shift) & 1) << 3)
                        | (((b2 >> shift) & 1) << 2)
                        | (((b1 >> shift) & 1) << 1)
                        | ((b0 >> shift) & 1);
                    out[row_dst + x_base + x] = px;
                }
            }
        }
    }
    (out, num_sprites)
}

/// Decodes 4-plane separated 16x16 4bpp sprites with linear 16-pixel rows (`STEP16(0,1)`,
/// `STEP16(0,16)`, used by M92 `spritelayout2` in `psoldier`/`dsoccr94j`/`leaguemna`).
#[must_use]
pub fn decode_16x16_planar4_linear(rom: &[u8]) -> (Vec<u8>, usize) {
    let plane_size = rom.len() / 4;
    let num_sprites = plane_size / 32;
    let mut out = vec![0u8; num_sprites * 256];
    for s in 0..num_sprites {
        let base = s * 32;
        let dst_base = s * 256;
        for y in 0..16 {
            let row_dst = dst_base + y * 16;
            for half in 0..2 {
                let off = base + y * 2 + half;
                let b3 = rom[plane_size * 3 + off];
                let b2 = rom[plane_size * 2 + off];
                let b1 = rom[plane_size + off];
                let b0 = rom[off];
                let x_base = half * 8;
                for x in 0..8 {
                    let shift = 7 - x;
                    let px = (((b3 >> shift) & 1) << 3)
                        | (((b2 >> shift) & 1) << 2)
                        | (((b1 >> shift) & 1) << 1)
                        | ((b0 >> shift) & 1);
                    out[row_dst + x_base + x] = px;
                }
            }
        }
    }
    (out, num_sprites)
}

/// Decodes 4-plane separated 16x16 4bpp sprites with swapped halves (`STEP8(8,1), STEP8(0,1)`,
/// `STEP16(0,16)`, used by M107 `firebarr`/`wpksoc`).
#[must_use]
pub fn decode_16x16_planar4_swapped(rom: &[u8]) -> (Vec<u8>, usize) {
    let plane_size = rom.len() / 4;
    let num_sprites = plane_size / 32;
    let mut out = vec![0u8; num_sprites * 256];
    for s in 0..num_sprites {
        let base = s * 32;
        let dst_base = s * 256;
        for y in 0..16 {
            let row_dst = dst_base + y * 16;
            for half in 0..2 {
                let byte_in_row = 1 - half; // x=0..7 from byte +1, x=8..15 from byte +0
                let off = base + y * 2 + byte_in_row;
                let b3 = rom[plane_size * 3 + off];
                let b2 = rom[plane_size * 2 + off];
                let b1 = rom[plane_size + off];
                let b0 = rom[off];
                let x_base = half * 8;
                for x in 0..8 {
                    let shift = 7 - x;
                    let px = (((b3 >> shift) & 1) << 3)
                        | (((b2 >> shift) & 1) << 2)
                        | (((b1 >> shift) & 1) << 1)
                        | ((b0 >> shift) & 1);
                    out[row_dst + x_base + x] = px;
                }
            }
        }
    }
    (out, num_sprites)
}

/// Decodes M107 interleaved 8x8 4bpp tiles (`planes = [8, 0, 24, 16]`, 32 bytes per tile).
#[must_use]
pub fn decode_8x8_m107(rom: &[u8]) -> (Vec<u8>, usize) {
    let num_tiles = rom.len() / 32;
    let mut out = vec![0u8; num_tiles * 64];
    for t in 0..num_tiles {
        let base = t * 32;
        let dst_base = t * 64;
        for y in 0..8 {
            let row = base + y * 4;
            // MAME plane offsets [8, 0, 24, 16] -> MSB..LSB = byte+1, byte+0, byte+3, byte+2
            let p3 = rom[row + 1];
            let p2 = rom[row];
            let p1 = rom[row + 3];
            let p0 = rom[row + 2];
            let row_dst = dst_base + y * 8;
            for x in 0..8 {
                let shift = 7 - x;
                let px = (((p3 >> shift) & 1) << 3)
                    | (((p2 >> shift) & 1) << 2)
                    | (((p1 >> shift) & 1) << 1)
                    | ((p0 >> shift) & 1);
                out[row_dst + x] = px;
            }
        }
    }
    (out, num_tiles)
}

/// Runs a V30 for `budget` clocks as [`forge_v30::V30::run`] does, writing a line before each
/// step while the developer trace is active: `address AW BW CW DW SP BP IX IY cycles`, the layout
/// of MAME's debugger trace (`curpc`, `totalcycles`).
pub fn run_v30(cpu: &mut forge_v30::V30, bus: &mut impl forge_v30::Bus, budget: u32) -> u32 {
    if !crate::trace::active() {
        return cpu.run(bus, budget);
    }
    let mut lines = String::new();
    let mut spent = 0u32;
    while spent < budget {
        let r = |i: usize| cpu.r16(i);
        lines.push_str(&format!(
            "{:05X} {:04X} {:04X} {:04X} {:04X} {:04X} {:04X} {:04X} {:04X} {}\n",
            forge_v30::V30::phys(cpu.sreg[1], cpu.ip),
            r(0),
            r(3),
            r(1),
            r(2),
            r(4),
            r(5),
            r(6),
            r(7),
            cpu.cycles()
        ));
        spent = spent.saturating_add(cpu.run_one(bus, budget - spent));
    }
    crate::trace::write_lines(&lines);
    spent
}

/// Steps a V30 whole instructions (a `REP` to its end) until `target`, writing the trace lines
/// [`run_v30`] writes while the developer trace is active; returns the clocks run.
pub fn step_v30(cpu: &mut forge_v30::V30, bus: &mut impl forge_v30::Bus, target: u64) -> u32 {
    let before = cpu.cycles();
    let active = crate::trace::active();
    let mut lines = String::new();
    while cpu.cycles() < target {
        if active {
            let r = |i: usize| cpu.r16(i);
            lines.push_str(&format!(
                "{:05X} {:04X} {:04X} {:04X} {:04X} {:04X} {:04X} {:04X} {:04X} {}\n",
                forge_v30::V30::phys(cpu.sreg[1], cpu.ip),
                r(0),
                r(3),
                r(1),
                r(2),
                r(4),
                r(5),
                r(6),
                r(7),
                cpu.cycles()
            ));
        }
        cpu.step(bus);
    }
    if active {
        crate::trace::write_lines(&lines);
    }
    (cpu.cycles() - before) as u32
}
