//! Clean-room Sega 315-5313 (YM7101) Mode 5 Video Display Processor.
//!
//! Used by Sega System 18 (as an auxiliary pixel layer mixed with System 16B
//! tilemaps/sprites) and Sega System C / C2 (as the primary display generator
//! driving the external 315-5242 color encoder and palette bank RAM).
//!
//! Written clean-room from public Sega 315-5313 / YM7101 hardware documentation
//! (Sega hardware manual register definitions, VRAM/CRAM/VSRAM layouts, DMA
//! modes, and Mode 5 plane/window/sprite priority rules).

use forge_state::{StateIo, Stateful};

/// Clean-room Sega 315-5313 (YM7101) VDP state.
#[derive(Clone, Debug)]
pub struct Vdp315_5313 {
    /// 64 KiB Video RAM (big-endian byte order).
    pub vram: Vec<u8>,
    /// 64-entry internal Color RAM (9-bit `0000 BBB0 GGG0 RRR0`).
    pub cram: [u16; 64],
    /// 40-entry Vertical Scroll RAM (10-bit per 2-cell column).
    pub vsram: [u16; 40],
    /// 24 VDP control registers (`$00..=$17`).
    pub regs: [u8; 24],
    /// Current 16-bit read/write address register.
    pub addr: u16,
    /// Current 6-bit command code (`CD5..CD0`).
    pub code: u8,
    /// True after first word of a 2-word control port write.
    pub cmd_pending: bool,
    /// True while a VRAM fill DMA awaits its fill-data write.
    pub dma_fill_pending: bool,
    /// Pending vertical interrupt request (MC68000 level 6 on C2, level 4/6 on S18).
    pub vint_pending: bool,
    /// Pending horizontal interrupt request (MC68000 level 4 on C2).
    pub hint_pending: bool,
    /// Horizontal interrupt countdown register.
    pub hint_counter: i16,
    /// Current scanline (`0..262`) for HV counter and status reads.
    pub current_line: u16,
    /// True during vertical blanking interval.
    pub in_vblank: bool,
    /// True when a sprite collision occurred this frame (cleared on status read).
    pub sprite_collision: bool,
    /// True when more than 20 sprites appeared on a scanline (cleared on status read).
    pub sprite_overflow: bool,
    /// Optional System C2 external palette bank select callback / mirror (`regs[7]` backdrop).
    pub cram_dirty: bool,
    /// Most recently written CRAM `(index, value)` for System C2 external palette syncing.
    pub last_cram_write: Option<(u8, u16)>,
}

impl Default for Vdp315_5313 {
    fn default() -> Self {
        Self::new()
    }
}

impl Vdp315_5313 {
    /// Creates a freshly reset Sega 315-5313 VDP.
    #[must_use]
    pub fn new() -> Self {
        Self {
            vram: vec![0; 0x10000],
            cram: [0; 64],
            vsram: [0; 40],
            regs: [0; 24],
            addr: 0,
            code: 0,
            cmd_pending: false,
            dma_fill_pending: false,
            vint_pending: false,
            hint_pending: false,
            hint_counter: 0,
            current_line: 0,
            in_vblank: false,
            sprite_collision: false,
            sprite_overflow: false,
            cram_dirty: false,
            last_cram_write: None,
        }
    }

    /// Resets VDP registers, VRAM, CRAM, VSRAM, and IRQ latches.
    pub fn reset(&mut self) {
        self.vram.fill(0);
        self.cram = [0; 64];
        self.vsram = [0; 40];
        self.regs = [0; 24];
        self.addr = 0;
        self.code = 0;
        self.cmd_pending = false;
        self.dma_fill_pending = false;
        self.vint_pending = false;
        self.hint_pending = false;
        self.hint_counter = 0;
        self.current_line = 0;
        self.in_vblank = false;
        self.sprite_collision = false;
        self.sprite_overflow = false;
        self.cram_dirty = false;
        self.last_cram_write = None;
    }

    /// Returns `true` when display output is enabled (`reg 1 bit 6`).
    #[inline]
    #[must_use]
    pub const fn display_enabled(&self) -> bool {
        (self.regs[1] & 0x40) != 0
    }

    /// Returns `true` when V-Int generation is enabled (`reg 1 bit 5`).
    #[inline]
    #[must_use]
    pub const fn vint_enabled(&self) -> bool {
        (self.regs[1] & 0x20) != 0
    }

    /// Returns `true` when H-Int generation is enabled (`reg 0 bit 4`).
    #[inline]
    #[must_use]
    pub const fn hint_enabled(&self) -> bool {
        (self.regs[0] & 0x10) != 0
    }

    /// Returns `true` when H40 (320-pixel wide) mode is active (`reg 12 bit 0`).
    #[inline]
    #[must_use]
    pub const fn is_h40(&self) -> bool {
        (self.regs[12] & 0x01) != 0
    }

    /// Returns active display width (`320` in H40, `256` in H32).
    #[inline]
    #[must_use]
    pub const fn active_width(&self) -> usize {
        if self.is_h40() { 320 } else { 256 }
    }

    /// Returns backdrop palette index (`reg 7 bits 5..0`).
    #[inline]
    #[must_use]
    pub const fn backdrop_pen(&self) -> u8 {
        self.regs[7] & 0x3F
    }

    /// [`Self::read_control`] at horizontal position `hpos` of the 512-wide screen: H-blank (bit 2)
    /// reads 1 from 401 to 460 (MAME `ctrl_port_r`).
    pub fn read_control_at(&mut self, hpos: u64) -> u16 {
        let hblank = if (401..=460).contains(&hpos) { 0x0004 } else { 0 };
        self.read_control() | hblank
    }

    /// Reads the 16-bit VDP status register (clears `cmd_pending`, overflow, collision).
    pub fn read_control(&mut self) -> u16 {
        self.cmd_pending = false;
        // Bits 13, 12 and 10 read 1, and the FIFO is always empty (bit 9) (MAME `ctrl_port_r`).
        let mut status = 0x3600u16;
        if self.in_vblank || !self.display_enabled() {
            status |= 0x0008;
        }
        if self.sprite_collision {
            status |= 0x0020;
            self.sprite_collision = false;
        }
        if self.sprite_overflow {
            status |= 0x0040;
            self.sprite_overflow = false;
        }
        if self.vint_pending {
            status |= 0x0080;
        }
        status
    }

    /// Reads the 16-bit HV beam counter (`(v << 8) | h`).
    #[must_use]
    pub fn read_hv(&self, h_cycle_frac: u8) -> u16 {
        let v = if self.current_line <= 0xEA {
            self.current_line as u8
        } else {
            (self.current_line.wrapping_sub(6)) as u8
        };
        (u16::from(v) << 8) | u16::from(h_cycle_frac)
    }

    /// Writes a 16-bit word to the VDP control port (`0xC00004` / `0xC00006`).
    ///
    /// `read_bus_word` supplies 16-bit 68000 bus words when a 68k-to-VDP DMA triggers.
    pub fn write_control<F>(&mut self, val: u16, mut read_bus_word: F)
    where
        F: FnMut(u32) -> u16,
    {
        if !self.cmd_pending && (val & 0xC000) == 0x8000 {
            // Single-word register write: 100r rrrr dddd dddd
            let reg = ((val >> 8) & 0x1F) as usize;
            if reg < self.regs.len() {
                self.regs[reg] = (val & 0xFF) as u8;
            }
            self.code &= !0x03;
            self.addr = (self.addr & 0xC000) | (val & 0x3FFF);
            return;
        }

        if !self.cmd_pending {
            self.addr = (self.addr & 0xC000) | (val & 0x3FFF);
            self.code = (self.code & 0x3C) | ((val >> 14) as u8 & 0x03);
            self.cmd_pending = true;
        } else {
            self.addr = (self.addr & 0x3FFF) | ((val & 0x0003) << 14);
            self.code = (self.code & 0x03) | (((val >> 2) as u8) & 0x3C);
            self.cmd_pending = false;

            // Check DMA trigger (CD5 == 1 and reg 1 bit 4 == 1)
            if (self.code & 0x20) != 0 && (self.regs[1] & 0x10) != 0 {
                self.execute_dma(&mut read_bus_word);
            }
        }
    }

    /// Reads a 16-bit word from the VDP data port (`0xC00000` / `0xC00002`).
    pub fn read_data(&mut self) -> u16 {
        self.cmd_pending = false;
        let val = match self.code & 0x0F {
            0x00 => {
                // VRAM read
                let a = usize::from(self.addr & 0xFFFE);
                u16::from_be_bytes([self.vram[a], self.vram[a + 1]])
            }
            0x04 => {
                // VSRAM read
                let idx = usize::from((self.addr >> 1) & 0x3F);
                if idx < self.vsram.len() { self.vsram[idx] } else { 0 }
            }
            0x08 => {
                // CRAM read
                let idx = usize::from((self.addr >> 1) & 0x3F);
                self.cram[idx]
            }
            _ => 0,
        };
        self.addr = self.addr.wrapping_add(u16::from(self.regs[15]));
        val
    }

    /// Writes a 16-bit word to the VDP data port (`0xC00000` / `0xC00002`).
    pub fn write_data(&mut self, val: u16) {
        self.cmd_pending = false;
        self.write_target_word(val);
        if self.dma_fill_pending {
            self.dma_fill_pending = false;
            self.execute_dma_fill((val >> 8) as u8);
        }
    }

    fn write_target_word(&mut self, val: u16) {
        match self.code & 0x0F {
            0x01 => {
                // VRAM write (if addr is odd, bytes are swapped per YM7101 hardware behavior)
                let a = usize::from(self.addr & 0xFFFE);
                if (self.addr & 1) == 0 {
                    self.vram[a] = (val >> 8) as u8;
                    self.vram[a + 1] = val as u8;
                } else {
                    self.vram[a] = val as u8;
                    self.vram[a + 1] = (val >> 8) as u8;
                }
            }
            0x03 => {
                // CRAM write
                let idx = usize::from((self.addr >> 1) & 0x3F);
                self.cram[idx] = val & 0x0EEE;
                self.cram_dirty = true;
                self.last_cram_write = Some((idx as u8, val));
            }
            0x05 => {
                // VSRAM write
                let idx = usize::from((self.addr >> 1) & 0x3F);
                if idx < self.vsram.len() {
                    self.vsram[idx] = val & 0x03FF;
                }
            }
            _ => {}
        }
        self.addr = self.addr.wrapping_add(u16::from(self.regs[15]));
    }

    fn dma_length(&self) -> u32 {
        let len = (u32::from(self.regs[20]) << 8) | u32::from(self.regs[19]);
        if len == 0 { 0x10000 } else { len }
    }

    fn execute_dma<F>(&mut self, read_bus_word: &mut F)
    where
        F: FnMut(u32) -> u16,
    {
        match self.regs[23] >> 6 {
            0 | 1 => {
                // 68000 memory-to-VDP DMA
                let mut len = self.dma_length();
                let high = (u32::from(self.regs[23] & 0x7F)) << 17;
                let mut low =
                    ((u32::from(self.regs[22]) << 9) | (u32::from(self.regs[21]) << 1)) & 0x1FFFE;
                while len > 0 {
                    let word = read_bus_word(high | low);
                    self.write_target_word(word);
                    low = (low.wrapping_add(2)) & 0x1FFFE;
                    len -= 1;
                }
                self.regs[19] = 0;
                self.regs[20] = 0;
                self.regs[21] = (low >> 1) as u8;
                self.regs[22] = (low >> 9) as u8;
            }
            2 => {
                // VRAM fill: waits for the next data port write
                self.dma_fill_pending = true;
            }
            _ => {
                // VRAM-to-VRAM copy
                let mut len = self.dma_length();
                let mut src = (u16::from(self.regs[22]) << 8) | u16::from(self.regs[21]);
                let inc = u16::from(self.regs[15]);
                while len > 0 {
                    let b = self.vram[usize::from(src ^ 1)];
                    self.vram[usize::from(self.addr ^ 1)] = b;
                    src = src.wrapping_add(1);
                    self.addr = self.addr.wrapping_add(inc);
                    len -= 1;
                }
                self.regs[19] = 0;
                self.regs[20] = 0;
                self.regs[21] = src as u8;
                self.regs[22] = (src >> 8) as u8;
            }
        }
    }

    fn execute_dma_fill(&mut self, fill_byte: u8) {
        let mut len = self.dma_length();
        let inc = u16::from(self.regs[15]);
        while len > 0 {
            self.vram[usize::from(self.addr ^ 1)] = fill_byte;
            self.addr = self.addr.wrapping_add(inc);
            len -= 1;
        }
        self.regs[19] = 0;
        self.regs[20] = 0;
    }

    /// Advances VDP scanline timing for `line` (`0..262`), updating H-Int and V-Int latches.
    pub fn begin_scanline(&mut self, line: u16) {
        self.current_line = line;
        self.in_vblank = line >= 224;
        if line <= 224 {
            self.hint_counter -= 1;
            if self.hint_counter < 0 {
                self.hint_counter = i16::from(self.regs[10]);
                if self.hint_enabled() {
                    self.hint_pending = true;
                }
            }
            if line == 224 {
                // The status register's V-int pending bit is set at line 224 and stays set (MAME
                // `m_irq6_pending`, cleared only by a reset).
                self.vint_pending = true;
            }
        } else {
            self.hint_counter = i16::from(self.regs[10]);
        }
    }

    /// Decodes an internal CRAM entry (`0000 BBB0 GGG0 RRR0`) to RGBA8888.
    #[must_use]
    pub fn cram_rgba(&self, idx: usize) -> [u8; 4] {
        const LUT: [u8; 8] = [0, 36, 73, 109, 146, 182, 219, 255];
        let v = self.cram[idx & 0x3F];
        let r = LUT[((v >> 1) & 7) as usize];
        let g = LUT[((v >> 5) & 7) as usize];
        let b = LUT[((v >> 9) & 7) as usize];
        [r, g, b, 255]
    }

    /// Renders active scanline `y` (`0..224`) into `out_pen` (`0..=63`) and `out_flags`:
    /// - bit 0 (`0x01`): non-backdrop opaque pixel
    /// - bit 1 (`0x02`): high priority pixel
    /// - bit 2 (`0x04`): shadow modifier (when S/H enabled in reg 12 bit 3)
    /// - bit 3 (`0x08`): highlight modifier (when S/H enabled in reg 12 bit 3)
    pub fn render_scanline(&mut self, y: usize, out_pen: &mut [u8], out_flags: &mut [u8]) {
        let width = self.active_width().min(out_pen.len());
        let backdrop = self.backdrop_pen();

        for x in 0..width {
            out_pen[x] = backdrop;
            out_flags[x] = 0;
        }
        if !self.display_enabled() || y >= 224 {
            return;
        }

        let sh_enabled = (self.regs[12] & 0x08) != 0;

        // Plane sizes from reg 16: 0=32, 1=64, 3=128
        let plane_w = match self.regs[16] & 0x03 {
            1 => 64usize,
            3 => 128,
            _ => 32,
        };
        let plane_h = match (self.regs[16] >> 4) & 0x03 {
            1 => 64usize,
            3 => 128,
            _ => 32,
        };

        let plane_a_base = usize::from(self.regs[2] & 0x38) << 10;
        let plane_b_base = usize::from(self.regs[4] & 0x07) << 13;
        let window_base = if self.is_h40() {
            usize::from(self.regs[3] & 0x3C) << 10
        } else {
            usize::from(self.regs[3] & 0x3E) << 10
        };
        let hscroll_base = usize::from(self.regs[13] & 0x3F) << 10;

        let hscroll_off = match self.regs[11] & 0x03 {
            0 => 0,
            2 => (y & !7) * 4,
            3 => y * 4,
            _ => (y & 7) * 4,
        };
        let hscroll_a = self.read_vram_u16(hscroll_base + hscroll_off) & 0x3FF;
        let hscroll_b = self.read_vram_u16(hscroll_base + hscroll_off + 2) & 0x3FF;
        let vscroll_2cell = (self.regs[11] & 0x04) != 0;

        // Window geometry
        let win_h_pos = usize::from(self.regs[17] & 0x1F) * 16;
        let win_h_right = (self.regs[17] & 0x80) != 0;
        let win_v_pos = usize::from(self.regs[18] & 0x1F) * 8;
        let win_v_down = (self.regs[18] & 0x80) != 0;
        let win_full_line = if win_v_down { y >= win_v_pos } else { y < win_v_pos };
        let win_cols = if self.is_h40() { 64usize } else { 32 };

        // Per-pixel scratch buffers for Plane B, Plane A/Window, and Sprites.
        let mut pb_pen = [0u8; 320];
        let mut pb_pri = [0u8; 320];
        let mut pa_pen = [0u8; 320];
        let mut pa_pri = [0u8; 320];
        let mut sp_pen = [0u8; 320];
        let mut sp_pri = [0u8; 320];

        // 1. Sample Plane B and Plane A / Window in 8-pixel tile spans
        self.render_scroll_plane(
            plane_b_base,
            plane_w,
            plane_h,
            usize::from(hscroll_b),
            1,
            vscroll_2cell,
            y,
            0,
            width,
            &mut pb_pen,
            &mut pb_pri,
        );

        if win_full_line {
            self.render_window_span(window_base, win_cols, y, 0, width, &mut pa_pen, &mut pa_pri);
        } else {
            let split = win_h_pos.min(width);
            if win_h_right {
                if split > 0 {
                    self.render_scroll_plane(
                        plane_a_base,
                        plane_w,
                        plane_h,
                        usize::from(hscroll_a),
                        0,
                        vscroll_2cell,
                        y,
                        0,
                        split,
                        &mut pa_pen,
                        &mut pa_pri,
                    );
                }
                if split < width {
                    self.render_window_span(
                        window_base,
                        win_cols,
                        y,
                        split,
                        width,
                        &mut pa_pen,
                        &mut pa_pri,
                    );
                }
            } else {
                if split > 0 {
                    self.render_window_span(
                        window_base,
                        win_cols,
                        y,
                        0,
                        split,
                        &mut pa_pen,
                        &mut pa_pri,
                    );
                }
                if split < width {
                    self.render_scroll_plane(
                        plane_a_base,
                        plane_w,
                        plane_h,
                        usize::from(hscroll_a),
                        0,
                        vscroll_2cell,
                        y,
                        split,
                        width,
                        &mut pa_pen,
                        &mut pa_pri,
                    );
                }
            }
        }

        // 2. Sample Sprites on scanline y
        self.render_sprites_line(y, width, &mut sp_pen, &mut sp_pri);

        // 3. Composite: priority order (low->high): Backdrop -> B0 -> A0 -> S0 -> B1 -> A1 -> S1
        for x in 0..width {
            let mut pen = backdrop;
            let mut flags = 0u8;
            let mut sh_state: i8 = if sh_enabled { -1 } else { 0 }; // -1=shadow, 0=normal, +1=hilight

            if (pb_pen[x] & 0x0F) != 0 && pb_pri[x] == 0 {
                pen = pb_pen[x];
                flags = 0x01;
            }
            if (pa_pen[x] & 0x0F) != 0 && pa_pri[x] == 0 {
                pen = pa_pen[x];
                flags = 0x01;
            }
            if (sp_pen[x] & 0x0F) != 0 && sp_pri[x] == 0 {
                if sh_enabled && sp_pen[x] == 0x3E {
                    sh_state = (sh_state + 1).min(1);
                } else if sh_enabled && sp_pen[x] == 0x3F {
                    sh_state = (sh_state - 1).max(-1);
                } else {
                    pen = sp_pen[x];
                    flags = 0x01;
                    if sh_enabled && (sp_pen[x] & 0x0F) == 0x0E {
                        sh_state = 0;
                    }
                }
            }
            if (pb_pen[x] & 0x0F) != 0 && pb_pri[x] != 0 {
                pen = pb_pen[x];
                flags = 0x03;
                if sh_enabled {
                    sh_state = 0;
                }
            }
            if (pa_pen[x] & 0x0F) != 0 && pa_pri[x] != 0 {
                pen = pa_pen[x];
                flags = 0x03;
                if sh_enabled {
                    sh_state = 0;
                }
            }
            if (sp_pen[x] & 0x0F) != 0 && sp_pri[x] != 0 {
                if sh_enabled && sp_pen[x] == 0x3E {
                    sh_state = (sh_state + 1).min(1);
                } else if sh_enabled && sp_pen[x] == 0x3F {
                    sh_state = (sh_state - 1).max(-1);
                } else {
                    pen = sp_pen[x];
                    flags = 0x03;
                    if sh_enabled {
                        sh_state = 0;
                    }
                }
            }

            if sh_enabled {
                if sh_state < 0 {
                    flags |= 0x04;
                } else if sh_state > 0 {
                    flags |= 0x08;
                }
            }
            out_pen[x] = pen;
            out_flags[x] = flags;
        }
    }

    #[inline]
    fn read_vram_u16(&self, addr: usize) -> u16 {
        let a = addr & 0xFFFE;
        u16::from_be_bytes([self.vram[a], self.vram[a + 1]])
    }

    #[allow(clippy::too_many_arguments)]
    fn render_tile_pixels(
        &self,
        entry: u16,
        fine_y: usize,
        fine_x0: usize,
        span: usize,
        dst_x: usize,
        out_pen: &mut [u8; 320],
        out_pri: &mut [u8; 320],
    ) {
        let pri = ((entry >> 15) & 1) as u8;
        let pal_hi = (((entry >> 13) & 3) as u8) << 4;
        let vflip = (entry & 0x1000) != 0;
        let hflip = (entry & 0x0800) != 0;
        let tile = usize::from(entry & 0x07FF);
        let py = if vflip { 7 - fine_y } else { fine_y };
        let row_addr = (tile * 32 + py * 4) & 0xFFFC;
        let b0 = self.vram[row_addr];
        let b1 = self.vram[row_addr + 1];
        let b2 = self.vram[row_addr + 2];
        let b3 = self.vram[row_addr + 3];

        if (b0 | b1 | b2 | b3) == 0 {
            out_pen[dst_x..dst_x + span].fill(pal_hi);
            out_pri[dst_x..dst_x + span].fill(pri);
            return;
        }
        if span == 8 {
            out_pri[dst_x..dst_x + 8].fill(pri);
            if !hflip {
                out_pen[dst_x] = pal_hi | (b0 >> 4);
                out_pen[dst_x + 1] = pal_hi | (b0 & 0x0F);
                out_pen[dst_x + 2] = pal_hi | (b1 >> 4);
                out_pen[dst_x + 3] = pal_hi | (b1 & 0x0F);
                out_pen[dst_x + 4] = pal_hi | (b2 >> 4);
                out_pen[dst_x + 5] = pal_hi | (b2 & 0x0F);
                out_pen[dst_x + 6] = pal_hi | (b3 >> 4);
                out_pen[dst_x + 7] = pal_hi | (b3 & 0x0F);
            } else {
                out_pen[dst_x] = pal_hi | (b3 & 0x0F);
                out_pen[dst_x + 1] = pal_hi | (b3 >> 4);
                out_pen[dst_x + 2] = pal_hi | (b2 & 0x0F);
                out_pen[dst_x + 3] = pal_hi | (b2 >> 4);
                out_pen[dst_x + 4] = pal_hi | (b1 & 0x0F);
                out_pen[dst_x + 5] = pal_hi | (b1 >> 4);
                out_pen[dst_x + 6] = pal_hi | (b0 & 0x0F);
                out_pen[dst_x + 7] = pal_hi | (b0 >> 4);
            }
            return;
        }
        let row = [b0, b1, b2, b3];
        for k in 0..span {
            let px = if hflip { 7 - (fine_x0 + k) } else { fine_x0 + k };
            let byte = row[px >> 1];
            let pix = if (px & 1) == 0 { byte >> 4 } else { byte & 0x0F };
            out_pen[dst_x + k] = pal_hi | pix;
            out_pri[dst_x + k] = pri;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_scroll_plane(
        &self,
        base: usize,
        plane_w: usize,
        plane_h: usize,
        hscroll: usize,
        vsram_off: usize,
        vscroll_2cell: bool,
        y: usize,
        x_start: usize,
        x_end: usize,
        out_pen: &mut [u8; 320],
        out_pri: &mut [u8; 320],
    ) {
        let w_mask = plane_w * 8 - 1;
        let h_mask = plane_h * 8 - 1;
        let fixed_vs = usize::from(self.vsram[vsram_off]);
        let mut x = x_start;
        while x < x_end {
            let sx = x.wrapping_sub(hscroll) & w_mask;
            let fine_x0 = sx & 7;
            let mut span = (8 - fine_x0).min(x_end - x);
            let vs = if vscroll_2cell {
                span = span.min(16 - (x & 15));
                let col2 = (x >> 4).min(19);
                usize::from(self.vsram[col2 * 2 + vsram_off])
            } else {
                fixed_vs
            };
            let sy = y.wrapping_add(vs) & h_mask;
            let entry = self.read_vram_u16(base + ((sy >> 3) * plane_w + (sx >> 3)) * 2);
            self.render_tile_pixels(entry, sy & 7, fine_x0, span, x, out_pen, out_pri);
            x += span;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_window_span(
        &self,
        base: usize,
        win_cols: usize,
        y: usize,
        x_start: usize,
        x_end: usize,
        out_pen: &mut [u8; 320],
        out_pri: &mut [u8; 320],
    ) {
        let ty = y >> 3;
        let fine_y = y & 7;
        let row_base = base + ty * win_cols * 2;
        let mut x = x_start;
        while x < x_end {
            let fine_x0 = x & 7;
            let span = (8 - fine_x0).min(x_end - x);
            let entry = self.read_vram_u16(row_base + (x >> 3) * 2);
            self.render_tile_pixels(entry, fine_y, fine_x0, span, x, out_pen, out_pri);
            x += span;
        }
    }

    fn render_sprites_line(
        &mut self,
        y: usize,
        width: usize,
        sp_pen: &mut [u8; 320],
        sp_pri: &mut [u8; 320],
    ) {
        let sat_base = if self.is_h40() {
            usize::from(self.regs[5] & 0x7E) << 9
        } else {
            usize::from(self.regs[5] & 0x7F) << 9
        };
        let max_sprites = if self.is_h40() { 80usize } else { 64 };
        let max_per_line = if self.is_h40() { 20usize } else { 16 };
        let max_dots = if self.is_h40() { 320usize } else { 256 };

        let mut link = 0usize;
        let mut count = 0usize;
        let mut line_sprites = 0usize;
        let mut line_dots = 0usize;
        let mut masked = false;
        let mut seen_nonzero_x = false;

        while count < max_sprites {
            let entry_addr = sat_base + link * 8;
            let w0 = self.read_vram_u16(entry_addr);
            let w1 = self.read_vram_u16(entry_addr + 2);
            let w2 = self.read_vram_u16(entry_addr + 4);
            let w3 = self.read_vram_u16(entry_addr + 6);

            let sy = i32::from(w0 & 0x03FF) - 128;
            let h_cells = usize::from((w1 >> 8) & 3) + 1;
            let w_cells = usize::from((w1 >> 10) & 3) + 1;
            let next_link = usize::from(w1 & 0x7F);

            let sh = (h_cells * 8) as i32;
            let yi = y as i32;
            if yi >= sy && yi < sy + sh {
                if line_sprites >= max_per_line {
                    self.sprite_overflow = true;
                    break;
                }
                line_sprites += 1;

                let sx_raw = w3 & 0x01FF;
                if sx_raw == 0 {
                    if seen_nonzero_x {
                        masked = true;
                    }
                } else {
                    seen_nonzero_x = true;
                }

                if !masked {
                    let sx = i32::from(sx_raw) - 128;
                    let pri = ((w2 >> 15) & 1) as u8;
                    let pal = ((w2 >> 13) & 3) as u8;
                    let vflip = (w2 & 0x1000) != 0;
                    let hflip = (w2 & 0x0800) != 0;
                    let base_tile = usize::from(w2 & 0x07FF);

                    let local_y =
                        if vflip { (sh - 1 - (yi - sy)) as usize } else { (yi - sy) as usize };
                    let tile_row = local_y >> 3;
                    let py = local_y & 7;
                    let sw = w_cells * 8;

                    for lx in 0..sw {
                        if line_dots >= max_dots {
                            break;
                        }
                        line_dots += 1;
                        let screen_x = sx + lx as i32;
                        if screen_x < 0 || screen_x >= width as i32 {
                            continue;
                        }
                        let ux = screen_x as usize;
                        let fx = if hflip { sw - 1 - lx } else { lx };
                        let tile_col = fx >> 3;
                        let px = fx & 7;
                        let tile = (base_tile + tile_col * h_cells + tile_row) & 0x7FF;
                        let byte = self.vram[(tile * 32 + py * 4 + (px >> 1)) & 0xFFFF];
                        let pix = if (px & 1) == 0 { byte >> 4 } else { byte & 0x0F };
                        if pix != 0 {
                            if (sp_pen[ux] & 0x0F) != 0 {
                                self.sprite_collision = true;
                            } else {
                                sp_pen[ux] = (pal << 4) | pix;
                                sp_pri[ux] = pri;
                            }
                        }
                    }
                }
            }

            count += 1;
            if next_link == 0 || next_link >= max_sprites {
                break;
            }
            link = next_link;
        }
    }
}

impl Stateful for Vdp315_5313 {
    fn state(&mut self, io: &mut StateIo) {
        self.vram.state(io);
        self.cram.state(io);
        self.vsram.state(io);
        self.regs.state(io);
        self.addr.state(io);
        self.code.state(io);
        self.cmd_pending.state(io);
        self.dma_fill_pending.state(io);
        self.vint_pending.state(io);
        self.hint_pending.state(io);
        self.hint_counter.state(io);
        self.current_line.state(io);
        self.in_vblank.state(io);
        self.sprite_collision.state(io);
        self.sprite_overflow.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::Vdp315_5313;

    #[test]
    fn hint_counter_decrements_on_line_zero_and_fires_on_reg10() {
        let mut vdp = Vdp315_5313::new();
        vdp.regs[0] = 0x10; // enable H-INT
        vdp.regs[10] = 0x9F; // fire at scanline 0x9F (159)
        vdp.begin_scanline(261); // reload during VBlank
        for line in 0..=0x9E {
            vdp.begin_scanline(line);
            assert!(!vdp.hint_pending, "H-INT fired early on line {line}");
        }
        vdp.begin_scanline(0x9F);
        assert!(vdp.hint_pending, "H-INT should fire on scanline 0x9F");
    }
}
