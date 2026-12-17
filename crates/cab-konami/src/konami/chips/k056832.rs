//! Konami `054156` / `054157` / `056832` 4-layer paged tilemap generator.
//!
//! Supports 16 VRAM pages arranged in a 4x4 grid, 4 logical layers (`A`, `B`, `C`, `D`),
//! 4/5/6/8bpp tile decoding, xyscroll / rowscroll / linescroll, screen flip offsets,
//! tile bank LUT, 8-bit (`lethalen`) and 16-bit RAM access, and all ROM checksum readback modes.
//!
//! Derived from audited MAME `mame0289` (`k054156_k054157_k056832.{h,cpp}`, `BSD-3-Clause`).

use forge_state::{StateIo, Stateful};

use super::{GfxBank, KonamiPalette, KonamiSurface, state_u16_slice};

/// Tile ROM bit-depth / packing layout for `K056832`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum K056832Bpp {
    /// 4bpp nibble-swapped (`asterix`, `gijoe`, `moo`, `dbz`).
    Bpp4,
    /// 5bpp planar (`mystwarr`, `viostorm`, `metamrph`, `gaiapols`, `mmaulers`, `dadandrn`, `xexex`).
    Bpp5,
    /// 6bpp planar.
    Bpp6,
    /// 8bpp planar (`bishi`).
    Bpp8,
    /// 8bpp split-half (`lethalen`).
    Bpp8Le,
}

/// Decoded tile attributes returned by a board's `K056832` tile callback.
#[derive(Clone, Copy, Debug, Default)]
pub struct K056832Tile {
    /// Final tile code.
    pub code: usize,
    /// Palette base color index (in units of 16 colors, matching MAME `granularity = 16`).
    pub color: usize,
    /// Flip X override.
    pub flip_x: bool,
    /// Flip Y override.
    pub flip_y: bool,
    /// Per-tile priority category (`0` or `1`).
    pub category: u8,
}

/// Konami `054156` / `054157` / `056832` 4-layer paged tilemap generator.
#[derive(Clone)]
pub struct K056832 {
    /// 17 pages x 4096 words (16 normal VRAM pages + 1 external linescroll page).
    pub videoram: Vec<u16>,
    /// Register bank 1 (32 x 16-bit words).
    pub regs: [u16; 32],
    /// Register bank 2 (4 x 16-bit words).
    pub regsb: [u16; 4],
    /// Currently selected RAM page (`0..=16`).
    pub selected_page: usize,
    /// Currently selected ROM bank for checksumming.
    pub cur_gfx_banks: usize,
    /// Total 8 KiB ROM banks (`rom.len() / 0x2000`).
    pub num_gfx_banks: usize,
    /// Per-layer page grid X (`0..=3`), Y (`0..=3`), width-1 (`0..=3`), height-1 (`0..=3`).
    pub layer_x: [usize; 4],
    /// Per-layer page grid Y (`0..=3`).
    pub layer_y: [usize; 4],
    /// Per-layer width in pages minus 1 (`0..=3`).
    pub layer_w: [usize; 4],
    /// Per-layer height in pages minus 1 (`0..=3`).
    pub layer_h: [usize; 4],
    /// Per-layer horizontal scroll (`dx`).
    pub dx: [i32; 4],
    /// Per-layer vertical scroll (`dy`).
    pub dy: [i32; 4],
    /// Per-layer static screen offsets `[layer][0=x, 1=y]`.
    pub layer_offs: [[i32; 2]; 4],
    /// Per-layer linescroll RAM logical-to-physical mapping `[layer][0=page_idx, 1=word_offset]`.
    pub lsram_page: [[usize; 2]; 4],
    /// Page-to-layer ownership table (`-1` = unmapped, `0..=3` = owner layer).
    pub page_owner: [i8; 16],
    /// Default layer association flag (`true` normally).
    pub default_layer_assoc: bool,
    /// Effective layer association flag.
    pub layer_assoc: bool,
    /// Active layer index when `layer_assoc` is `false`.
    pub active_layer: usize,
    /// Keep the first layer that claims a page (`m_djmain_hack == 1` in MAME, used by `dbz`).
    pub keep_first_page_owner: bool,
    /// Use external linescroll page (`lethalen`).
    pub use_ext_linescroll: bool,
    /// Asterix external tile bank enable + value.
    pub uses_tile_banks: bool,
    /// Asterix current tile bank.
    pub cur_tile_bank: usize,
    /// ROM readback byte-half toggle (`0` or `1`).
    pub rom_half: u8,
}

impl Default for K056832 {
    fn default() -> Self {
        Self::new(0)
    }
}

impl K056832 {
    /// Creates a reset `K056832` sized for `rom_bytes` of tile ROM.
    #[must_use]
    pub fn new(rom_bytes: usize) -> Self {
        let mut s = Self {
            videoram: vec![0; 17 * 0x1000],
            regs: [0; 32],
            regsb: [0; 4],
            selected_page: 0,
            cur_gfx_banks: 0,
            num_gfx_banks: (rom_bytes / 0x2000).max(1),
            layer_x: [0; 4],
            layer_y: [0; 4],
            layer_w: [0; 4],
            layer_h: [0; 4],
            dx: [0; 4],
            dy: [0; 4],
            layer_offs: [[0; 2]; 4],
            lsram_page: [[0, 0], [1, 0x800], [2, 0x1000], [3, 0x1800]],
            page_owner: [-1; 16],
            default_layer_assoc: true,
            layer_assoc: true,
            active_layer: 0,
            keep_first_page_owner: false,
            use_ext_linescroll: false,
            uses_tile_banks: false,
            cur_tile_bank: 0,
            rom_half: 0,
        };
        s.update_page_layout();
        s
    }

    /// Resets VRAM and registers while preserving static board offsets/config.
    pub fn reset(&mut self) {
        self.videoram.fill(0);
        self.regs = [0; 32];
        self.regsb = [0; 4];
        self.selected_page = 0;
        self.cur_gfx_banks = 0;
        self.layer_x = [0; 4];
        self.layer_y = [0; 4];
        self.layer_w = [0; 4];
        self.layer_h = [0; 4];
        self.dx = [0; 4];
        self.dy = [0; 4];
        self.cur_tile_bank = 0;
        self.rom_half = 0;
        self.update_page_layout();
    }

    /// Sets per-layer static pixel offsets `(offsx, offsy)`.
    #[inline]
    pub fn set_layer_offs(&mut self, layer: usize, offsx: i32, offsy: i32) {
        if layer < 4 {
            self.layer_offs[layer] = [offsx, offsy];
        }
    }

    /// Sets per-layer linescroll RAM mapping `(physical_page, physical_byte_offset)`.
    #[inline]
    pub fn set_lsram_page(
        &mut self,
        layer: usize,
        physical_page: usize,
        physical_byte_offset: usize,
    ) {
        if layer < 4 {
            self.lsram_page[layer] = [physical_page, physical_byte_offset];
        }
    }

    /// Sets Asterix external tile bank (`0..=3`).
    pub fn set_tile_bank(&mut self, bank: usize) {
        self.uses_tile_banks = true;
        self.cur_tile_bank = bank;
        self.change_rombank();
    }

    /// Looks up extended tile bank nibble from register `0x1C` (`0x38/2`).
    #[inline]
    #[must_use]
    pub fn get_lookup(&self, bits: usize) -> usize {
        let mut res = usize::from((self.regs[0x1C] >> ((bits & 3) * 4)) & 0x0F);
        if self.uses_tile_banks {
            res |= self.cur_tile_bank << 4;
        }
        res
    }

    /// Returns whether external IRQ line `irqline` (`0..=2`) is enabled in register `0x03` (`0x06/2`).
    #[inline]
    #[must_use]
    pub const fn is_irq_enabled(&self, irqline: u8) -> bool {
        (self.regs[3] & (1u16 << (irqline & 7))) != 0
    }

    /// Returns `(avac_mode, avac_data)` from registers `0x04/2` and `0x38/2`.
    #[inline]
    #[must_use]
    pub const fn read_avac(&self) -> (u16, u16) {
        (self.regs[2] & 7, self.regs[0x1C])
    }

    fn update_page_layout(&mut self) {
        self.layer_assoc = self.default_layer_assoc;
        for layer in 0..4 {
            if self.layer_y[layer] == 0
                && self.layer_x[layer] == 0
                && self.layer_h[layer] == 3
                && self.layer_w[layer] == 3
            {
                self.layer_assoc = false;
                break;
            }
        }
        self.page_owner = [-1; 16];
        for layer in 0..4 {
            let rs = self.layer_y[layer];
            let cs = self.layer_x[layer];
            let rspan = self.layer_h[layer] + 1;
            let cspan = self.layer_w[layer] + 1;
            let owner = if self.layer_assoc { layer as i8 } else { self.active_layer as i8 };
            for r in 0..rspan {
                for c in 0..cspan {
                    let page = (((rs + r) & 3) << 2) | ((cs + c) & 3);
                    if !self.keep_first_page_owner || self.page_owner[page] == -1 {
                        self.page_owner[page] = owner;
                    }
                }
            }
        }
    }

    fn change_rambank(&mut self) {
        let bank = usize::from(self.regs[0x19]);
        if (self.regs[0] & 0x02) != 0 {
            self.selected_page = 16;
        } else {
            self.selected_page = ((bank >> 1) & 0x0C) | (bank & 3);
        }
    }

    fn change_rombank(&mut self) {
        let bank = if self.uses_tile_banks {
            usize::from(self.regs[0x1A] >> 8)
                | (usize::from(self.regs[0x1B]) << 4)
                | (self.cur_tile_bank << 6)
        } else {
            usize::from(self.regs[0x1A]) | (usize::from(self.regs[0x1B]) << 16)
        };
        self.cur_gfx_banks = bank % self.num_gfx_banks;
    }

    /// Reads 16-bit paged VRAM window (`0..0x1000`).
    #[inline]
    pub fn ram_word_r(&mut self, offset: usize) -> u16 {
        self.rom_half = 0;
        self.videoram[(self.selected_page << 12) + (offset & 0xFFF)]
    }

    /// Writes 16-bit paged VRAM window (`0..0x1000`).
    #[inline]
    pub fn ram_word_w(&mut self, offset: usize, data: u16, mem_mask: u16) {
        let slot = &mut self.videoram[(self.selected_page << 12) + (offset & 0xFFF)];
        *slot = (*slot & !mem_mask) | (data & mem_mask);
    }

    /// Reads 16-bit half-word paged VRAM (`asterix` 2-byte/tile mode).
    #[inline]
    #[must_use]
    pub fn ram_half_word_r(&self, offset: usize) -> u16 {
        let idx = ((offset << 1) & 0xFFE) | (((offset >> 11) & 1) ^ 1);
        self.videoram[(self.selected_page << 12) + idx]
    }

    /// Writes 16-bit half-word paged VRAM (`asterix` 2-byte/tile mode).
    #[inline]
    pub fn ram_half_word_w(&mut self, offset: usize, data: u16, mem_mask: u16) {
        let idx = ((offset << 1) & 0xFFE) | 1;
        let slot = &mut self.videoram[(self.selected_page << 12) + idx];
        *slot = (*slot & !mem_mask) | (data & mem_mask);
    }

    /// Reads 16-bit unpaged VRAM (`0..0x10000`).
    #[inline]
    pub fn unpaged_ram_word_r(&mut self, offset: usize) -> u16 {
        self.rom_half = 0;
        self.videoram[offset & 0xFFFF]
    }

    /// Writes 16-bit unpaged VRAM (`0..0x10000`).
    #[inline]
    pub fn unpaged_ram_word_w(&mut self, offset: usize, data: u16, mem_mask: u16) {
        let slot = &mut self.videoram[offset & 0xFFFF];
        *slot = (*slot & !mem_mask) | (data & mem_mask);
    }

    /// 8-bit `lethalen` code-low read.
    #[inline]
    #[must_use]
    pub fn ram_code_lo_r(&self, offset: usize) -> u8 {
        (self.videoram[(self.selected_page << 12) + ((offset & 0x7FF) * 2) + 1] & 0xFF) as u8
    }

    /// 8-bit `lethalen` code-high read.
    #[inline]
    #[must_use]
    pub fn ram_code_hi_r(&self, offset: usize) -> u8 {
        (self.videoram[(self.selected_page << 12) + ((offset & 0x7FF) * 2) + 1] >> 8) as u8
    }

    /// 8-bit `lethalen` attr-low read.
    #[inline]
    #[must_use]
    pub fn ram_attr_lo_r(&self, offset: usize) -> u8 {
        (self.videoram[(self.selected_page << 12) + ((offset & 0x7FF) * 2)] & 0xFF) as u8
    }

    /// 8-bit `lethalen` attr-high read.
    #[inline]
    #[must_use]
    pub fn ram_attr_hi_r(&self, offset: usize) -> u8 {
        (self.videoram[(self.selected_page << 12) + ((offset & 0x7FF) * 2)] >> 8) as u8
    }

    /// 8-bit `lethalen` code-low write.
    #[inline]
    pub fn ram_code_lo_w(&mut self, offset: usize, data: u8) {
        let slot = &mut self.videoram[(self.selected_page << 12) + ((offset & 0x7FF) * 2) + 1];
        *slot = (*slot & 0xFF00) | u16::from(data);
    }

    /// 8-bit `lethalen` code-high write.
    #[inline]
    pub fn ram_code_hi_w(&mut self, offset: usize, data: u8) {
        let slot = &mut self.videoram[(self.selected_page << 12) + ((offset & 0x7FF) * 2) + 1];
        *slot = (*slot & 0x00FF) | (u16::from(data) << 8);
    }

    /// 8-bit `lethalen` attr-low write.
    #[inline]
    pub fn ram_attr_lo_w(&mut self, offset: usize, data: u8) {
        let slot = &mut self.videoram[(self.selected_page << 12) + ((offset & 0x7FF) * 2)];
        *slot = (*slot & 0xFF00) | u16::from(data);
    }

    /// 8-bit `lethalen` attr-high write.
    #[inline]
    pub fn ram_attr_hi_w(&mut self, offset: usize, data: u8) {
        let slot = &mut self.videoram[(self.selected_page << 12) + ((offset & 0x7FF) * 2)];
        *slot = (*slot & 0x00FF) | (u16::from(data) << 8);
    }

    /// Writes 16-bit register bank 1 (`offset = 0..32`).
    pub fn word_w(&mut self, offset: usize, data: u16, mem_mask: u16) {
        let idx = offset & 0x1F;
        let old = self.regs[idx];
        let new = (old & !mem_mask) | (data & mem_mask);
        if new == old {
            return;
        }
        self.regs[idx] = new;
        match idx {
            0x00 => {
                if ((new ^ old) & 0x02) != 0 {
                    self.change_rambank();
                }
            }
            0x19 => self.change_rambank(),
            0x1A | 0x1B => self.change_rombank(),
            0x08..=0x0B => {
                let layer = idx & 3;
                self.layer_y[layer] = usize::from((new & 0x18) >> 3);
                self.layer_h[layer] = usize::from(new & 3);
                self.active_layer = layer;
                self.update_page_layout();
            }
            0x0C..=0x0F => {
                let layer = idx & 3;
                self.layer_x[layer] = usize::from((new & 0x18) >> 3);
                self.layer_w[layer] = usize::from(new & 3);
                self.active_layer = layer;
                self.update_page_layout();
            }
            0x10..=0x13 => {
                let layer = idx & 3;
                self.dy[layer] = i32::from(new as i16);
            }
            0x14..=0x17 => {
                let layer = idx & 3;
                self.dx[layer] = i32::from(new as i16);
            }
            _ => {}
        }
    }

    /// Writes 8-bit register bank 1 (`offset = 0..64`, big-endian).
    pub fn write_u8(&mut self, offset: usize, data: u8) {
        if (offset & 1) != 0 {
            self.word_w(offset >> 1, u16::from(data), 0x00FF);
        } else {
            self.word_w(offset >> 1, u16::from(data) << 8, 0xFF00);
        }
    }

    /// Writes 16-bit register bank 2 (`offset = 0..4`).
    #[inline]
    pub fn b_word_w(&mut self, offset: usize, data: u16, mem_mask: u16) {
        let slot = &mut self.regsb[offset & 3];
        *slot = (*slot & !mem_mask) | (data & mem_mask);
    }

    /// Writes 8-bit register bank 2 (`offset = 0..8`, big-endian).
    pub fn b_write_u8(&mut self, offset: usize, data: u8) {
        if (offset & 1) != 0 {
            self.b_word_w(offset >> 1, u16::from(data), 0x00FF);
        } else {
            self.b_word_w(offset >> 1, u16::from(data) << 8, 0xFF00);
        }
    }

    /// Standard 16-bit ROM readback (`rom_word_r` / `old_rom_word_r`).
    #[must_use]
    pub fn rom_word_r(&self, offset: usize, tile_rom: &[u8]) -> u16 {
        if tile_rom.len() < 2 {
            return 0;
        }
        let addr = (0x2000 * self.cur_gfx_banks + 2 * offset) % tile_rom.len();
        let hi = tile_rom[addr];
        let lo = tile_rom[(addr + 1) % tile_rom.len()];
        u16::from_be_bytes([hi, lo])
    }

    /// Mystical Warriors 5bpp ROM readback (`mw_rom_word_r`).
    #[must_use]
    pub fn mw_rom_word_r(&self, offset: usize, tile_rom: &[u8]) -> u16 {
        if tile_rom.len() < 5 {
            return 0;
        }
        let bank = 10240 * self.cur_gfx_banks;
        if (self.regsb[2] & 0x08) != 0 {
            let bit = offset % 4;
            let addr = ((offset / 4) * 5 + 4 + bank) % tile_rom.len();
            let temp = u16::from(tile_rom[addr]);
            match bit {
                0 => ((temp & 0x80) << 5) | ((temp & 0x40) >> 2),
                1 => ((temp & 0x20) << 7) | (temp & 0x10),
                2 => ((temp & 0x08) << 9) | ((temp & 0x04) << 2),
                _ => ((temp & 0x02) << 11) | ((temp & 0x01) << 4),
            }
        } else {
            let mut addr = (offset >> 1) * 5;
            if (offset & 1) != 0 {
                addr += 2;
            }
            addr = (addr + bank) % tile_rom.len();
            let hi = tile_rom[addr];
            let lo = tile_rom[(addr + 1) % tile_rom.len()];
            u16::from_be_bytes([hi, lo])
        }
    }

    /// Bishi Bashi 8bpp ROM readback (`bishi_rom_word_r`).
    #[must_use]
    pub fn bishi_rom_word_r(&self, offset: usize, tile_rom: &[u8]) -> u16 {
        if tile_rom.len() < 3 {
            return 0;
        }
        let addr = (0x4000 * self.cur_gfx_banks + offset) % tile_rom.len();
        let hi = tile_rom[addr];
        let lo = tile_rom[(addr + 2) % tile_rom.len()];
        u16::from_be_bytes([hi, lo])
    }

    /// Draws layer `layer` (`0..=3`: A, B, C, D) onto `surface`.
    ///
    /// `tile_cb(layer, code, color, flip_x, flip_y, raw_attr) -> K056832Tile`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_layer<F>(
        &self,
        surface: &mut KonamiSurface,
        layer: usize,
        gfx: &GfxBank,
        palette: &KonamiPalette,
        opaque: bool,
        category_filter: Option<u8>,
        prio_val: u8,
        prio_mask: u8,
        mut tile_cb: F,
    ) where
        F: FnMut(usize, usize, usize, bool, bool, u16) -> K056832Tile,
    {
        // Shift/mask table for FBIT0/FBIT1 attribute decoding from MAME k056832.
        const SHIFTMASKS: [(u32, u16, u32, u16); 4] =
            [(6, 0x3F, 0, 0x00), (4, 0x0F, 2, 0x30), (2, 0x03, 2, 0x3C), (0, 0x00, 2, 0x3F)];

        if layer >= 4 || gfx.count == 0 {
            return;
        }
        let rowstart = self.layer_y[layer];
        let colstart = self.layer_x[layer];
        let rowspan = self.layer_h[layer] + 1;
        let colspan = self.layer_w[layer] + 1;
        let map_w = (colspan * 512) as i32;
        let map_h = (rowspan * 256) as i32;

        let flipy = (self.regs[0] & 0x20) != 0;
        let flipx = (self.regs[0] & 0x10) != 0;
        let corr_y = if flipy {
            let mut c = i32::from(self.regs[0x1E]);
            if (c & 0x400) != 0 {
                c |= !0x7FF;
            }
            c
        } else {
            0
        };
        let corr_x = if flipx {
            let mut c = i32::from(self.regs[0x1D]);
            if (c & 0x800) != 0 {
                c |= !0xFFF;
            }
            c
        } else {
            0
        } - self.layer_offs[layer][0];

        let dy_total = self.dy[layer] + corr_y - self.layer_offs[layer][1];
        let scrollbank = if self.use_ext_linescroll {
            16
        } else {
            usize::from(((self.regs[0x18] >> 1) & 0x0C) | (self.regs[0x18] & 3))
        };
        let scrollmode = (self.regs[0x05] >> (self.lsram_page[layer][0] * 2)) & 3;
        let ls_base = (scrollbank << 12) + (self.lsram_page[layer][1] >> 1);

        let fbits = usize::from((self.regs[3] >> 6) & 3);
        let (flips, palm1, pals2, palm2) = SHIFTMASKS[fbits];
        let flip_override = (self.regs[1] >> (layer * 2)) & 3;

        let w = surface.width as usize;
        let h = surface.height as usize;
        let w_i32 = w as i32;
        let h_i32 = h as i32;
        let origin_x = surface.origin_x;
        let origin_y = surface.origin_y;
        let yextent = 2 * origin_y + h_i32;
        let map_w_pow2 = map_w > 0 && (map_w as u32).is_power_of_two();
        let map_w_mask = map_w - 1;
        let map_h_pow2 = map_h > 0 && (map_h as u32).is_power_of_two();
        let map_h_mask = map_h - 1;
        let ay = if map_h_pow2 { dy_total & map_h_mask } else { dy_total.rem_euclid(map_h) };
        let pal_rgba = palette.rgba.as_slice();
        let pal_len = pal_rgba.len();
        let pal_pow2 = pal_len > 0 && pal_len.is_power_of_two();
        let pal_mask = pal_len.wrapping_sub(1);
        let update_prio = !(prio_mask == 0xFF && prio_val == 0);

        let (fb_pixels, _) = surface.fb.rgba_mut().as_chunks_mut::<4>();
        let prio_buf = &mut surface.prio;

        for sy in 0..h {
            let screen_y = sy as i32 + origin_y;
            let (page_r, local_y, sdat_y) = if flipy {
                let raw_py = map_h - 1 - screen_y + ay;
                let page_y =
                    if map_h_pow2 { raw_py & map_h_mask } else { raw_py.rem_euclid(map_h) };
                let pr = (page_y >> 8) as usize;
                let ly = ((yextent - 1 - screen_y + ay) & 0xFF) as usize;
                let sdy =
                    if rowspan == 1 { ((255 - screen_y) & 0xFF) as usize } else { page_y as usize };
                (pr, ly, sdy)
            } else {
                let raw_wy = screen_y.wrapping_add(dy_total);
                let world_y =
                    if map_h_pow2 { raw_wy & map_h_mask } else { raw_wy.rem_euclid(map_h) };
                ((world_y >> 8) as usize, (world_y & 0xFF) as usize, world_y as usize)
            };

            let line_dx = match scrollmode {
                0 => {
                    let sdat_offs = (sdat_y * 2) & 0x3FF;
                    let w_hi = self.videoram.get(ls_base + sdat_offs).copied().unwrap_or(0);
                    let w_lo = self.videoram.get(ls_base + sdat_offs + 1).copied().unwrap_or(0);
                    (((i32::from(w_hi)) << 16) | i32::from(w_lo)).wrapping_add(corr_x)
                }
                2 => {
                    let sdat_offs = ((sdat_y & !7) * 2) & 0x3FF;
                    let w_hi = self.videoram.get(ls_base + sdat_offs).copied().unwrap_or(0);
                    let w_lo = self.videoram.get(ls_base + sdat_offs + 1).copied().unwrap_or(0);
                    (((i32::from(w_hi)) << 16) | i32::from(w_lo)).wrapping_add(corr_x)
                }
                _ => self.dx[layer].wrapping_add(corr_x),
            };

            let tile_row = local_y >> 3;
            let ty = local_y & 7;
            let row_start = sy * w;
            let dst_rgba = &mut fb_pixels[row_start..row_start + w];
            let dst_prio = &mut prio_buf[row_start..row_start + w];

            let mut sx = 0usize;
            while sx < w {
                let sx_i32 = sx as i32;
                let vx = if flipx { origin_x + w_i32 - 1 - sx_i32 } else { sx_i32 + origin_x };
                let raw_wx = vx.wrapping_add(line_dx);
                let world_x =
                    if map_w_pow2 { raw_wx & map_w_mask } else { raw_wx.rem_euclid(map_w) };
                let local_x = (world_x & 0x1FF) as usize;
                let fine_x = local_x & 7;
                let span = if flipx { (fine_x + 1).min(w - sx) } else { (8 - fine_x).min(w - sx) };

                let page_c = (world_x >> 9) as usize;
                let page_idx = (((rowstart + page_r) & 3) << 2) | ((colstart + page_c) & 3);

                if self.layer_assoc {
                    if self.page_owner[page_idx] != layer as i8 {
                        sx += span;
                        continue;
                    }
                } else if self.page_owner[page_idx] == -1 {
                    sx += span;
                    continue;
                }

                let tile_col = local_x >> 3;
                let tile_index = (tile_row << 6) | tile_col;
                let vram_off = (page_idx << 12) + (tile_index << 1);
                let attr = self.videoram[vram_off];
                let raw_code = usize::from(self.videoram[vram_off + 1]);

                let f = flip_override & ((attr >> flips) & 3);
                let raw_color = usize::from((attr & palm1) | ((attr >> pals2) & palm2));
                let init_fx = (f & 1) != 0;
                let init_fy = (f & 2) != 0;

                let info = tile_cb(layer, raw_code, raw_color, init_fx, init_fy, attr);
                if let Some(want) = category_filter
                    && info.category != want
                {
                    sx += span;
                    continue;
                }
                let tile = gfx.tile(info.code);
                if tile.len() < 64 {
                    sx += span;
                    continue;
                }
                let py = if info.flip_y { 7 - ty } else { ty };
                let tile_line = &tile[py * 8..py * 8 + 8];
                let pal_base = info.color * 16;
                let start_px = if info.flip_x { 7 - fine_x } else { fine_x };
                let step_forward = flipx == info.flip_x;

                let out_rgba = &mut dst_rgba[sx..sx + span];
                let out_prio = &mut dst_prio[sx..sx + span];

                if gfx.granularity <= 16
                    && let Some(pal16) = palette.bank16(pal_base)
                {
                    if step_forward {
                        let src = &tile_line[start_px..start_px + span];
                        if opaque {
                            if update_prio {
                                for k in 0..span {
                                    out_rgba[k] = pal16[usize::from(src[k]) & 0x0F];
                                    out_prio[k] = (out_prio[k] & prio_mask) | prio_val;
                                }
                            } else {
                                for (dst, &pen) in out_rgba.iter_mut().zip(src) {
                                    *dst = pal16[usize::from(pen) & 0x0F];
                                }
                            }
                        } else if update_prio {
                            for k in 0..span {
                                let pen = src[k];
                                if pen != 0 {
                                    out_rgba[k] = pal16[usize::from(pen) & 0x0F];
                                    out_prio[k] = (out_prio[k] & prio_mask) | prio_val;
                                }
                            }
                        } else {
                            for (dst, &pen) in out_rgba.iter_mut().zip(src) {
                                if pen != 0 {
                                    *dst = pal16[usize::from(pen) & 0x0F];
                                }
                            }
                        }
                    } else if opaque {
                        if update_prio {
                            for k in 0..span {
                                let pen = tile_line[start_px - k];
                                out_rgba[k] = pal16[usize::from(pen) & 0x0F];
                                out_prio[k] = (out_prio[k] & prio_mask) | prio_val;
                            }
                        } else {
                            for k in 0..span {
                                let pen = tile_line[start_px - k];
                                out_rgba[k] = pal16[usize::from(pen) & 0x0F];
                            }
                        }
                    } else if update_prio {
                        for k in 0..span {
                            let pen = tile_line[start_px - k];
                            if pen != 0 {
                                out_rgba[k] = pal16[usize::from(pen) & 0x0F];
                                out_prio[k] = (out_prio[k] & prio_mask) | prio_val;
                            }
                        }
                    } else {
                        for k in 0..span {
                            let pen = tile_line[start_px - k];
                            if pen != 0 {
                                out_rgba[k] = pal16[usize::from(pen) & 0x0F];
                            }
                        }
                    }
                } else if step_forward {
                    let src = &tile_line[start_px..start_px + span];
                    for k in 0..span {
                        let pen = src[k];
                        if pen != 0 || opaque {
                            let idx = pal_base + usize::from(pen);
                            out_rgba[k] =
                                if pal_pow2 { pal_rgba[idx & pal_mask] } else { palette.get(idx) };
                            if update_prio {
                                out_prio[k] = (out_prio[k] & prio_mask) | prio_val;
                            }
                        }
                    }
                } else {
                    for k in 0..span {
                        let pen = tile_line[start_px - k];
                        if pen != 0 || opaque {
                            let idx = pal_base + usize::from(pen);
                            out_rgba[k] =
                                if pal_pow2 { pal_rgba[idx & pal_mask] } else { palette.get(idx) };
                            if update_prio {
                                out_prio[k] = (out_prio[k] & prio_mask) | prio_val;
                            }
                        }
                    }
                }
                sx += span;
            }
        }
    }
}

impl Stateful for K056832 {
    fn state(&mut self, io: &mut StateIo) {
        state_u16_slice(io, &mut self.videoram);
        state_u16_slice(io, &mut self.regs);
        state_u16_slice(io, &mut self.regsb);
        for v in &mut self.dx {
            v.state(io);
        }
        for v in &mut self.dy {
            v.state(io);
        }
        let mut tb = self.cur_tile_bank as u32;
        tb.state(io);
        self.cur_tile_bank = tb as usize;
        self.rom_half.state(io);
        if io.loading() {
            for layer in 0..4 {
                self.layer_y[layer] = usize::from((self.regs[0x08 + layer] & 0x18) >> 3);
                self.layer_h[layer] = usize::from(self.regs[0x08 + layer] & 3);
                self.layer_x[layer] = usize::from((self.regs[0x0C + layer] & 0x18) >> 3);
                self.layer_w[layer] = usize::from(self.regs[0x0C + layer] & 3);
            }
            self.update_page_layout();
            self.change_rambank();
            self.change_rombank();
        }
    }
}
