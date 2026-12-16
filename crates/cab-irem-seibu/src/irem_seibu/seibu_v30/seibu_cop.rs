//! Seibu COP (`raiden2cop`) math, trigonometry, hitbox collision, sorting, and DMA coprocessor.
//!
//! Shared by `raiden2`, `raidendx`, `zeroteam`, `xsedae`, and all `legionna` family boards.
//!
//! Reference: MAME `seibu/seibucop.cpp`, `seibu/seibucop_cmd.ipp`, `seibu/seibucop_dma.ipp`
//! (LGPL-2.1+).

use std::f64::consts::PI;

use forge_state::{StateIo, Stateful};

/// Host CPU memory and video/palette callback bridge for [`SeibuCop`].
pub trait CopHost {
    /// Returns `true` for big-endian hosts (M68000 `legionna`), `false` for little-endian (V30).
    fn is_big_endian(&self) -> bool;

    /// Total elapsed host CPU cycles (used by the COP PRNG).
    fn total_cycles(&self) -> u64;

    /// Reads an 8-bit byte from the host CPU address space.
    fn read_u8(&mut self, addr: u32) -> u8;

    /// Reads a 16-bit native-endian word from the host CPU address space.
    fn read_u16(&mut self, addr: u32) -> u16;

    /// Reads a 32-bit native-endian dword from the host CPU address space.
    fn read_u32(&mut self, addr: u32) -> u32;

    /// Writes an 8-bit byte to the host CPU address space.
    fn write_u8(&mut self, addr: u32, val: u8);

    /// Writes a 16-bit native-endian word to the host CPU address space.
    fn write_u16(&mut self, addr: u32, val: u16);

    /// Writes a 32-bit native-endian dword to the host CPU address space.
    fn write_u32(&mut self, addr: u32, val: u32);

    /// Delivers a 16-bit tilemap word during COP DMA mode `0x14`.
    fn videoram_out(&mut self, word_off: usize, val: u16);

    /// Delivers a 16-bit palette word during COP DMA mode `0x15`.
    fn paletteram_out(&mut self, word_off: usize, val: u16);
}

/// Per-slot collision bounding box state inside [`SeibuCop`].
#[derive(Clone, Copy, Debug, Default)]
pub struct CollisionInfo {
    /// Object `[x, y, z]` anchor coordinates.
    pub pos: [i16; 3],
    /// Signed hitbox offsets `[dx, dy, dz]`.
    pub dx: [i8; 3],
    /// Unsigned hitbox extents `[sx, sy, sz]`.
    pub size: [u8; 3],
    /// Whether `flags_swap` may mirror hitbox extents.
    pub allow_swap: bool,
    /// Mirroring flags read from object `+2`.
    pub flags_swap: u16,
    /// Source object address.
    pub spradr: u32,
    /// Computed AABB minimum coordinates.
    pub min: [i16; 3],
    /// Computed AABB maximum coordinates.
    pub max: [i16; 3],
}

impl Stateful for CollisionInfo {
    fn state(&mut self, io: &mut StateIo) {
        self.pos.state(io);
        self.dx.state(io);
        self.size.state(io);
        self.allow_swap.state(io);
        self.flags_swap.state(io);
        self.spradr.state(io);
        self.min.state(io);
        self.max.state(io);
    }
}

/// Seibu COP coprocessor state (registers, uploaded command table, DMA channels, BCD, collision).
#[derive(Clone, Debug)]
pub struct SeibuCop {
    /// Uploaded trigger words (32 slots).
    pub func_trigger: [u16; 32],
    /// Uploaded function value words (32 slots).
    pub func_value: [u16; 32],
    /// Uploaded function mask words (32 slots).
    pub func_mask: [u16; 32],
    /// Uploaded micro-operation sequence table (32 slots x 8 words).
    pub program: [u16; 0x100],
    /// Latched upload address (`0..0x100`).
    pub latch_addr: u16,
    /// Latched upload trigger word.
    pub latch_trigger: u16,
    /// Latched upload value word.
    pub latch_value: u16,
    /// Latched upload mask word.
    pub latch_mask: u16,

    /// DMA fill value low word.
    pub dma_v1: u16,
    /// DMA fill value high word.
    pub dma_v2: u16,
    /// Active DMA channel / mode register.
    pub dma_mode: u16,
    /// Per-channel DMA source addresses (shifted left by 6).
    pub dma_src: [u16; 0x200],
    /// Per-channel DMA destination addresses (shifted left by 6).
    pub dma_dst: [u16; 0x200],
    /// Per-channel DMA size / end registers.
    pub dma_size: [u16; 0x200],
    /// Relative address offset for palette fade target table (`* 0x400`).
    pub dma_adr_rel: u16,

    /// Palette fade brightness value.
    pub pal_brightness_val: u16,
    /// Palette fade brightness mode (`4` or `5`).
    pub pal_brightness_mode: u16,

    /// 32-bit binary value for ASCII decimal conversion (`itoa`).
    pub itoa: u32,
    /// BCD/ASCII mode (`3` uses `'0'` leading fill for Godzilla, else `' '`).
    pub itoa_mode: u16,
    /// Converted ASCII decimal digits (9 digits + null).
    pub itoa_digits: [u8; 10],

    /// General-purpose 32-bit pointer registers `r0..r7`.
    pub regs: [u32; 8],
    /// Status register (bit 15 = divide-by-zero / exception, bit 1 = 68k sprite DMA done).
    pub status: u16,
    /// Shift scale (`0..=3`).
    pub scale: u16,
    /// Last computed 8-bit angle (`0..=255`).
    pub angle: u16,
    /// Last computed integer distance.
    pub dist: u16,

    /// Target angle for step-toward command `0x6200`.
    pub angle_target: u16,
    /// Maximum step size for command `0x6200`.
    pub angle_step: u16,

    /// Two collision object slots.
    pub collision_info: [CollisionInfo; 2],
    /// Hitbox collision result bitmask (0 bit = axis overlaps).
    pub hit_status: u16,
    /// High 16 bits of hitbox table base address.
    pub hit_baseadr: u16,
    /// Per-axis signed delta `pos[0] - pos[1]`.
    pub hit_val: [i16; 3],
    /// Auxiliary collision status mirror.
    pub hit_val_stat: u16,

    /// Z-sort DMA base RAM address.
    pub sort_ram_addr: u32,
    /// Z-sort DMA lookup table address.
    pub sort_lookup: u32,
    /// Z-sort direction (`1` ascending, `2` descending).
    pub sort_param: u16,

    /// PRNG upper bound (`cop_prng_r` returns `cycles % (max_value + 1)`).
    pub rng_max_value: u16,

    /// 68K SD Gundam sprite DMA color/priority parameter.
    pub sprite_dma_param: u32,
    /// 68K SD Gundam sprite DMA source pointer.
    pub sprite_dma_src: u32,
    /// 68K SD Gundam sprite DMA remaining count.
    pub sprite_dma_size: i32,
    /// 68K SD Gundam sprite DMA absolute X anchor.
    pub sprite_dma_abs_x: i32,
    /// 68K SD Gundam sprite DMA absolute Y anchor.
    pub sprite_dma_abs_y: i32,
    /// 68K SD Gundam sprite DMA relative X byte.
    pub sprite_dma_rel_x: i32,
    /// 68K SD Gundam sprite DMA relative Y byte.
    pub sprite_dma_rel_y: i32,
    /// 68K SD Gundam sprite DMA clipped X coordinate.
    pub sprite_dma_x_clip: i32,

    /// Misc 68K COP parameters (`0x440..0x44B`).
    pub unk_param_a: u16,
    /// Misc 68K COP parameter B.
    pub unk_param_b: u16,
    /// Misc 68K ROM address low.
    pub rom_addr_lo: u16,
    /// Misc 68K ROM address high.
    pub rom_addr_hi: u16,
    /// Misc 68K pre-command parameter.
    pub precmd: u16,

    /// Legacy Cupsoc cached dy/dx.
    pub legacy_r0: i32,
    /// Legacy Cupsoc cached dx.
    pub legacy_r1: i32,
}

impl Default for SeibuCop {
    fn default() -> Self {
        Self::new()
    }
}

impl SeibuCop {
    /// Creates a freshly reset [`SeibuCop`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            func_trigger: [0; 32],
            func_value: [0; 32],
            func_mask: [0; 32],
            program: [0; 0x100],
            latch_addr: 0,
            latch_trigger: 0,
            latch_value: 0,
            latch_mask: 0,
            dma_v1: 0,
            dma_v2: 0,
            dma_mode: 0,
            dma_src: [0; 0x200],
            dma_dst: [0; 0x200],
            dma_size: [0; 0x200],
            dma_adr_rel: 0,
            pal_brightness_val: 0,
            pal_brightness_mode: 0,
            itoa: 0,
            itoa_mode: 0,
            itoa_digits: [0; 10],
            regs: [0; 8],
            status: 0,
            scale: 0,
            angle: 0,
            dist: 0,
            angle_target: 0,
            angle_step: 0,
            collision_info: [CollisionInfo::default(); 2],
            hit_status: 0,
            hit_baseadr: 0,
            hit_val: [0; 3],
            hit_val_stat: 0,
            sort_ram_addr: 0,
            sort_lookup: 0,
            sort_param: 0,
            rng_max_value: 0,
            sprite_dma_param: 0,
            sprite_dma_src: 0,
            sprite_dma_size: 0,
            sprite_dma_abs_x: 0,
            sprite_dma_abs_y: 0,
            sprite_dma_rel_x: 0,
            sprite_dma_rel_y: 0,
            sprite_dma_x_clip: 0,
            unk_param_a: 0,
            unk_param_b: 0,
            rom_addr_lo: 0,
            rom_addr_hi: 0,
            precmd: 0,
            legacy_r0: 0,
            legacy_r1: 0,
        }
    }

    /// Resets all COP registers and tables to power-on state.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    #[inline]
    fn combine(dst: &mut u16, data: u16, mask: u16) {
        *dst = (*dst & !mask) | (data & mask);
    }

    #[inline]
    fn cop_read_word<H: CopHost>(host: &mut H, addr: u32) -> u16 {
        let xor = if host.is_big_endian() { 2 } else { 0 };
        host.read_u16(addr ^ xor)
    }

    #[inline]
    fn cop_read_byte<H: CopHost>(host: &mut H, addr: u32) -> u8 {
        let xor = if host.is_big_endian() { 3 } else { 0 };
        host.read_u8(addr ^ xor)
    }

    #[inline]
    fn cop_write_word<H: CopHost>(host: &mut H, addr: u32, data: u16) {
        let xor = if host.is_big_endian() { 2 } else { 0 };
        host.write_u16(addr ^ xor, data);
    }

    #[inline]
    fn cop_write_byte<H: CopHost>(host: &mut H, addr: u32, data: u8) {
        let xor = if host.is_big_endian() { 3 } else { 0 };
        host.write_u8(addr ^ xor, data);
    }

    // -------------------------------------------------------------------------
    // Command table upload
    // -------------------------------------------------------------------------

    /// Writes a program micro-op word at `latch_addr` and records the slot's trigger/value/mask.
    pub fn pgm_data_w(&mut self, data: u16) {
        let addr = usize::from(self.latch_addr) & 0xFF;
        self.program[addr] = data;
        let idx = addr >> 3;
        self.func_trigger[idx] = self.latch_trigger;
        self.func_value[idx] = self.latch_value;
        self.func_mask[idx] = self.latch_mask;
    }

    /// Sets the command upload address (`0..0x100`).
    pub fn pgm_addr_w(&mut self, data: u16) {
        self.latch_addr = data & 0xFF;
    }

    /// Sets the command upload value latch.
    pub fn pgm_value_w(&mut self, data: u16) {
        self.latch_value = data;
    }

    /// Sets the command upload mask latch.
    pub fn pgm_mask_w(&mut self, data: u16) {
        self.latch_mask = data;
    }

    /// Sets the command upload trigger latch.
    pub fn pgm_trigger_w(&mut self, data: u16) {
        self.latch_trigger = data;
    }

    fn find_trigger_match(&self, triggerval: u16, mask: u16) -> Option<usize> {
        let mut matched = 0usize;
        let mut command = 0usize;
        for (i, &trig) in self.func_trigger.iter().enumerate() {
            if trig != 0 && (triggerval & mask) == (trig & mask) {
                command = i;
                matched += 1;
            }
        }
        if matched == 1 { Some(command) } else { None }
    }

    #[allow(clippy::too_many_arguments)]
    fn check_command_matches(
        &self,
        command: usize,
        seq: [u16; 8],
        funcval: u16,
        funcmask: u16,
    ) -> bool {
        let base = command * 8;
        self.program[base..base + 8] == seq
            && self.func_value[command] == funcval
            && self.func_mask[command] == funcmask
    }

    // -------------------------------------------------------------------------
    // DMA registers and execution
    // -------------------------------------------------------------------------

    /// Writes `dma_adr_rel`.
    pub fn dma_adr_rel_w(&mut self, data: u16, mask: u16) {
        Self::combine(&mut self.dma_adr_rel, data, mask);
    }

    /// Writes `dma_v1`.
    pub fn dma_v1_w(&mut self, data: u16, mask: u16) {
        Self::combine(&mut self.dma_v1, data, mask);
    }

    /// Writes `dma_v2`.
    pub fn dma_v2_w(&mut self, data: u16, mask: u16) {
        Self::combine(&mut self.dma_v2, data, mask);
    }

    /// Reads `dma_mode`.
    #[must_use]
    pub const fn dma_mode_r(&self) -> u16 {
        self.dma_mode
    }

    /// Writes `dma_mode`.
    pub fn dma_mode_w(&mut self, data: u16, mask: u16) {
        Self::combine(&mut self.dma_mode, data, mask);
    }

    /// Writes the active DMA channel's source register.
    pub fn dma_src_w(&mut self, data: u16, mask: u16) {
        let ch = usize::from(self.dma_mode & 0x1FF);
        Self::combine(&mut self.dma_src[ch], data, mask);
    }

    /// Writes the active DMA channel's size register.
    pub fn dma_size_w(&mut self, data: u16, mask: u16) {
        let ch = usize::from(self.dma_mode & 0x1FF);
        Self::combine(&mut self.dma_size[ch], data, mask);
    }

    /// Writes the active DMA channel's destination register.
    pub fn dma_dst_w(&mut self, data: u16, mask: u16) {
        let ch = usize::from(self.dma_mode & 0x1FF);
        Self::combine(&mut self.dma_dst[ch], data, mask);
    }

    /// Writes `pal_brightness_val`.
    pub fn pal_brightness_val_w(&mut self, data: u16, mask: u16) {
        Self::combine(&mut self.pal_brightness_val, data, mask);
    }

    /// Writes `pal_brightness_mode`.
    pub fn pal_brightness_mode_w(&mut self, data: u16, mask: u16) {
        Self::combine(&mut self.pal_brightness_mode, data, mask);
    }

    /// Seibu palette fade lookup table formula.
    #[inline]
    #[must_use]
    const fn fade_table(v: u32) -> u16 {
        let low = v & 0x001F;
        let high = v & 0x03E0;
        ((low * (high | (high >> 5)) + 0x210) >> 10) as u16
    }

    /// Triggers a COP DMA transfer using the current `dma_mode`.
    pub fn dma_trigger_w<H: CopHost>(&mut self, host: &mut H, _data: u16) {
        let mode = self.dma_mode;
        let ch = usize::from(mode & 0x1FF);
        match mode {
            0x14 => {
                // Tilemap buffer DMA (RAM -> private VRAM).
                let mut src = u32::from(self.dma_src[ch]) << 6;
                if src == 0xCFC0 {
                    src = 0xD000;
                }
                for i in 0..(0x2800 / 2) {
                    let val = host.read_u16(src);
                    src = src.wrapping_add(2);
                    host.videoram_out(i, val);
                }
            }
            0x15 => {
                // Palette buffer DMA (RAM -> private palette RAM).
                let mut src = u32::from(self.dma_src[ch]) << 6;
                for i in 0..(0x1000 / 2) {
                    let val = host.read_u16(src);
                    src = src.wrapping_add(2);
                    host.paletteram_out(i, val);
                }
            }
            0x80..=0x87 => {
                self.dma_palette_brightness(host, ch);
            }
            0x09 | 0x0E => {
                let mut src = u32::from(self.dma_src[ch]) << 6;
                let mut dst = u32::from(self.dma_dst[ch]) << 6;
                let end_bytes =
                    (u32::from(self.dma_size[ch]) << 5).wrapping_sub(dst).wrapping_add(0x20);
                let count = ((end_bytes / 2) as usize).min(0x8000);
                for _ in 0..count {
                    let val = host.read_u16(src);
                    host.write_u16(dst, val);
                    src = src.wrapping_add(2);
                    dst = dst.wrapping_add(2);
                }
            }
            0x116 => {
                let addr = u32::from(self.dma_src[ch]) << 6;
                let len = (u32::from(self.dma_size[ch]).wrapping_add(1)) << 4;
                let fill = u32::from(self.dma_v1) | (u32::from(self.dma_v2) << 16);
                let words = ((len / 4) as usize).min(0x10000);
                for i in 0..words {
                    host.write_u32(addr.wrapping_add((i as u32) * 4), fill);
                }
            }
            0x118..=0x11F => {
                if self.dma_dst[ch] != 0 {
                    return;
                }
                let addr = u32::from(self.dma_src[ch]) << 6;
                let len = (u32::from(self.dma_size[ch]).wrapping_add(1)) << 5;
                let fill = u32::from(self.dma_v1) | (u32::from(self.dma_v2) << 16);
                let words = ((len / 4) as usize).min(0x10000);
                for i in 0..words {
                    host.write_u32(addr.wrapping_add((i as u32) * 4), fill);
                }
            }
            _ => {}
        }
    }

    fn dma_palette_brightness<H: CopHost>(&self, host: &mut H, ch: usize) {
        let mut src = u32::from(self.dma_src[ch]) << 6;
        let mut dst = u32::from(self.dma_dst[ch]) << 6;
        let end_bytes = (u32::from(self.dma_size[ch]) << 5).wrapping_sub(dst).wrapping_add(0x20);
        let size = ((end_bytes / 2) as usize).min(0x4000);
        let rel_bytes = u32::from(self.dma_adr_rel) * 0x400;

        for _ in 0..size {
            let pal_val = if self.pal_brightness_mode == 5 {
                let paldata = host.read_u16(src);
                if (paldata & 0x8000) != 0 {
                    paldata
                } else {
                    let target = host.read_u16(src.wrapping_add(rel_bytes));
                    let bright = u32::from(self.pal_brightness_val);
                    let bt = Self::fade_table((u32::from(target & 0x7C00) >> 5) | bright);
                    let b = Self::fade_table((u32::from(paldata & 0x7C00) >> 5) | (bright ^ 0x1F));
                    let gt = Self::fade_table(u32::from(target & 0x03E0) | bright);
                    let g = Self::fade_table(u32::from(paldata & 0x03E0) | (bright ^ 0x1F));
                    let rt = Self::fade_table((u32::from(target & 0x001F) << 5) | bright);
                    let r = Self::fade_table((u32::from(paldata & 0x001F) << 5) | (bright ^ 0x1F));
                    (((b + bt) & 0x1F) << 10) | (((g + gt) & 0x1F) << 5) | ((r + rt) & 0x1F)
                }
            } else if self.pal_brightness_mode == 4 {
                let target = host.read_u16(src.wrapping_add(rel_bytes));
                let paldata = host.read_u16(src);
                let bt0 = u32::from((target & 0x7C00) >> 10);
                let b0 = u32::from((paldata & 0x7C00) >> 10);
                let gt0 = u32::from((target & 0x03E0) >> 5);
                let g0 = u32::from((paldata & 0x03E0) >> 5);
                let rt0 = u32::from(target & 0x001F);
                let r0 = u32::from(paldata & 0x001F);

                if self.pal_brightness_val == 0x10 || self.pal_brightness_val == 0xFFFF {
                    ((bt0 as u16) << 10) | ((gt0 as u16) << 5) | (rt0 as u16)
                } else {
                    let b2 = u32::from(self.pal_brightness_val.wrapping_mul(2));
                    let bt = Self::fade_table((bt0 << 5) | b2);
                    let b = Self::fade_table((b0 << 5) | (b2 ^ 0x1F));
                    let gt = Self::fade_table((gt0 << 5) | b2);
                    let g = Self::fade_table((g0 << 5) | (b2 ^ 0x1F));
                    let rt = Self::fade_table((rt0 << 5) | b2);
                    let r = Self::fade_table((r0 << 5) | (b2 ^ 0x1F));
                    (((b + bt) & 0x1F) << 10) | (((g + gt) & 0x1F) << 5) | ((r + rt) & 0x1F)
                }
            } else {
                host.read_u16(src)
            };

            host.write_u16(dst, pal_val);
            src = src.wrapping_add(2);
            dst = dst.wrapping_add(2);
        }
    }

    // -------------------------------------------------------------------------
    // Sort DMA
    // -------------------------------------------------------------------------

    /// Writes `sort_lookup` high 16 bits.
    pub fn sort_lookup_hi_w(&mut self, data: u16) {
        self.sort_lookup = (self.sort_lookup & 0x0000_FFFF) | (u32::from(data) << 16);
    }

    /// Writes `sort_lookup` low 16 bits.
    pub fn sort_lookup_lo_w(&mut self, data: u16) {
        self.sort_lookup = (self.sort_lookup & 0xFFFF_0000) | u32::from(data);
    }

    /// Writes `sort_ram_addr` high 16 bits.
    pub fn sort_ram_addr_hi_w(&mut self, data: u16) {
        self.sort_ram_addr = (self.sort_ram_addr & 0x0000_FFFF) | (u32::from(data) << 16);
    }

    /// Writes `sort_ram_addr` low 16 bits.
    pub fn sort_ram_addr_lo_w(&mut self, data: u16) {
        self.sort_ram_addr = (self.sort_ram_addr & 0xFFFF_0000) | u32::from(data);
    }

    /// Writes `sort_param`.
    pub fn sort_param_w(&mut self, data: u16) {
        self.sort_param = data;
    }

    /// Triggers Z-sorting DMA over `data` entries.
    pub fn sort_dma_trig_w<H: CopHost>(&self, host: &mut H, data: u16) {
        let count = usize::from(data).min(0x2000);
        let mut entries = Vec::with_capacity(count);
        for i in 0..count {
            let val = host.read_u16(self.sort_lookup.wrapping_add((i as u32) * 2));
            let key = host.read_u32(self.sort_ram_addr.wrapping_add(u32::from(val))) as i32;
            entries.push((key, val));
        }
        match self.sort_param {
            2 => entries.sort_by_key(|a| std::cmp::Reverse(a.0)),
            1 => entries.sort_by_key(|a| a.0),
            _ => {}
        }
        for (i, &(_, val)) in entries.iter().enumerate() {
            host.write_u16(self.sort_lookup.wrapping_add((i as u32) * 2), val);
        }
    }

    // -------------------------------------------------------------------------
    // Number conversion (BCD / itoa)
    // -------------------------------------------------------------------------

    fn bcd_update(&mut self) {
        let mut val = self.itoa;
        for i in 0..9 {
            if val == 0 && i != 0 {
                self.itoa_digits[i] = if self.itoa_mode == 3 { 0x30 } else { 0x20 };
            } else {
                self.itoa_digits[i] = 0x30 | ((val % 10) as u8);
                val /= 10;
            }
        }
        self.itoa_digits[9] = 0;
    }

    /// Writes low 16 bits of `itoa` and updates digits.
    pub fn itoa_low_w(&mut self, data: u16, mask: u16) {
        let m = u32::from(mask);
        self.itoa = (self.itoa & !m) | (u32::from(data) & m);
        self.bcd_update();
    }

    /// Writes high 16 bits of `itoa` and updates digits.
    pub fn itoa_high_w(&mut self, data: u16, mask: u16) {
        let m = u32::from(mask) << 16;
        self.itoa = (self.itoa & !m) | ((u32::from(data) << 16) & m);
        self.bcd_update();
    }

    /// Writes `itoa_mode`.
    pub fn itoa_mode_w(&mut self, data: u16, mask: u16) {
        Self::combine(&mut self.itoa_mode, data, mask);
    }

    /// Reads two ASCII digits at word index `word_off` (`0..=4`).
    #[must_use]
    pub fn itoa_digits_r(&self, word_off: usize) -> u16 {
        let i = word_off.min(4) * 2;
        u16::from(self.itoa_digits[i]) | (u16::from(self.itoa_digits[i + 1]) << 8)
    }

    // -------------------------------------------------------------------------
    // Scalar registers & PRNG
    // -------------------------------------------------------------------------

    /// Reads COP status word.
    #[must_use]
    pub const fn status_r(&self) -> u16 {
        self.status
    }

    /// Reads computed distance word.
    #[must_use]
    pub const fn dist_r(&self) -> u16 {
        self.dist
    }

    /// Reads computed angle word.
    #[must_use]
    pub const fn angle_r(&self) -> u16 {
        self.angle
    }

    /// Writes `scale` (masked to 2 bits).
    pub fn scale_w(&mut self, data: u16, mask: u16) {
        Self::combine(&mut self.scale, data, mask);
        self.scale &= 3;
    }

    /// Writes `angle_target`.
    pub fn angle_target_w(&mut self, data: u16, mask: u16) {
        Self::combine(&mut self.angle_target, data, mask);
    }

    /// Writes `angle_step`.
    pub fn angle_step_w(&mut self, data: u16, mask: u16) {
        Self::combine(&mut self.angle_step, data, mask);
    }

    /// Reads high 16 bits of `regs[idx]`.
    #[must_use]
    pub fn reg_high_r(&self, idx: usize) -> u16 {
        (self.regs[idx & 7] >> 16) as u16
    }

    /// Writes high 16 bits of `regs[idx]`.
    pub fn reg_high_w(&mut self, idx: usize, data: u16, mask: u16) {
        let i = idx & 7;
        let m = u32::from(mask) << 16;
        self.regs[i] = (self.regs[i] & !m) | ((u32::from(data) << 16) & m);
    }

    /// Reads low 16 bits of `regs[idx]`.
    #[must_use]
    pub fn reg_low_r(&self, idx: usize) -> u16 {
        self.regs[idx & 7] as u16
    }

    /// Writes low 16 bits of `regs[idx]`.
    pub fn reg_low_w(&mut self, idx: usize, data: u16, mask: u16) {
        let i = idx & 7;
        let m = u32::from(mask);
        self.regs[i] = (self.regs[i] & !m) | (u32::from(data) & m);
    }

    /// Writes hitbox table base address (high 16 bits).
    pub fn hitbox_baseadr_w(&mut self, data: u16, mask: u16) {
        Self::combine(&mut self.hit_baseadr, data, mask);
    }

    /// Reads hitbox collision status bitmask.
    #[must_use]
    pub const fn collision_status_r(&self) -> u16 {
        self.hit_status
    }

    /// Reads per-axis collision delta (`0..=2`).
    #[must_use]
    pub fn collision_status_val_r(&self, idx: usize) -> u16 {
        self.hit_val[idx.min(2)] as u16
    }

    /// Reads collision auxiliary status register.
    #[must_use]
    pub const fn collision_status_stat_r(&self) -> u16 {
        self.hit_val_stat
    }

    /// Reads PRNG output (`cycles % (rng_max_value + 1)`).
    #[must_use]
    pub fn prng_r<H: CopHost>(&self, host: &H) -> u16 {
        let modulus = u64::from(self.rng_max_value) + 1;
        (host.total_cycles() % modulus) as u16
    }

    /// Reads PRNG upper bound.
    #[must_use]
    pub const fn prng_maxvalue_r(&self) -> u16 {
        self.rng_max_value
    }

    /// Writes PRNG upper bound.
    pub fn prng_maxvalue_w(&mut self, data: u16, mask: u16) {
        Self::combine(&mut self.rng_max_value, data, mask);
    }

    // -------------------------------------------------------------------------
    // Misc 68K registers (grainbow, cupsoc)
    // -------------------------------------------------------------------------

    /// Writes 68K sprite DMA parameter high word.
    pub fn sprite_dma_param_hi_w(&mut self, data: u16) {
        self.sprite_dma_param = (self.sprite_dma_param & 0x0000_FFFF) | (u32::from(data) << 16);
    }

    /// Writes 68K sprite DMA parameter low word.
    pub fn sprite_dma_param_lo_w(&mut self, data: u16) {
        self.sprite_dma_param = (self.sprite_dma_param & 0xFFFF_0000) | u32::from(data);
    }

    /// Writes 68K sprite DMA size.
    pub fn sprite_dma_size_w(&mut self, data: u16) {
        self.sprite_dma_size = i32::from(data);
    }

    /// Writes 68K sprite DMA source high word.
    pub fn sprite_dma_src_hi_w(&mut self, data: u16) {
        self.sprite_dma_src = (self.sprite_dma_src & 0x0000_FFFF) | (u32::from(data) << 16);
    }

    /// Writes 68K sprite DMA source low word.
    pub fn sprite_dma_src_lo_w(&mut self, data: u16) {
        self.sprite_dma_src = (self.sprite_dma_src & 0xFFFF_0000) | u32::from(data);
    }

    /// Steps 68K SD Gundam sprite DMA pointers and updates status bit 1.
    pub fn sprite_dma_inc_w(&mut self, data: u16) {
        if data == 0 {
            if self.sprite_dma_x_clip >= -160 && self.sprite_dma_x_clip < 320 {
                self.regs[4] = self.regs[4].wrapping_add(8);
            }
            self.sprite_dma_src = self.sprite_dma_src.wrapping_add(6);
            self.sprite_dma_size -= 1;
            if self.sprite_dma_size > 0 {
                self.status &= !2;
            } else {
                self.status |= 2;
            }
        }
    }

    /// Writes 68K sprite DMA absolute Y anchor.
    pub fn sprite_dma_abs_y_w(&mut self, data: u16) {
        self.sprite_dma_abs_y = i32::from(data);
    }

    /// Writes 68K sprite DMA absolute X anchor.
    pub fn sprite_dma_abs_x_w(&mut self, data: u16) {
        self.sprite_dma_abs_x = i32::from(data);
    }

    /// Writes `unk_param_a`.
    pub fn unk_param_a_w(&mut self, data: u16, mask: u16) {
        Self::combine(&mut self.unk_param_a, data, mask);
    }

    /// Writes `unk_param_b`.
    pub fn unk_param_b_w(&mut self, data: u16, mask: u16) {
        Self::combine(&mut self.unk_param_b, data, mask);
    }

    /// Writes `precmd`.
    pub fn precmd_w(&mut self, data: u16, mask: u16) {
        Self::combine(&mut self.precmd, data, mask);
    }

    /// Writes `rom_addr_lo`.
    pub fn rom_addr_lo_w(&mut self, data: u16, mask: u16) {
        Self::combine(&mut self.rom_addr_lo, data, mask);
    }

    /// Writes `rom_addr_hi`.
    pub fn rom_addr_hi_w(&mut self, data: u16, mask: u16) {
        Self::combine(&mut self.rom_addr_hi, data, mask);
    }

    // -------------------------------------------------------------------------
    // Collision helpers
    // -------------------------------------------------------------------------

    fn collision_read_pos<H: CopHost>(
        &mut self,
        host: &mut H,
        slot: usize,
        spradr: u32,
        allow_swap: bool,
    ) {
        self.collision_info[slot].allow_swap = allow_swap;
        self.collision_info[slot].flags_swap = Self::cop_read_word(host, spradr.wrapping_add(2));
        self.collision_info[slot].spradr = spradr;
        for (i, pos) in self.collision_info[slot].pos.iter_mut().enumerate() {
            *pos = Self::cop_read_word(host, spradr.wrapping_add(6 + 4 * (i as u32))) as i16;
        }
    }

    fn collision_update_hitbox<H: CopHost>(
        &mut self,
        host: &mut H,
        data: u16,
        slot: usize,
        hitadr: u32,
    ) {
        let mut hitadr2 = u32::from(host.read_u16(hitadr)) | (u32::from(self.hit_baseadr) << 16);
        let num_axis = if (data & 0x0100) != 0 { 3 } else { 2 };
        let extraxor: u32 = u32::from(host.is_big_endian());

        for i in 0..3 {
            self.collision_info[slot].dx[i] = 0;
            self.collision_info[slot].size[i] = 0;
        }

        for i in 0..num_axis {
            self.collision_info[slot].dx[i] = host.read_u8(extraxor ^ hitadr2) as i8;
            hitadr2 = hitadr2.wrapping_add(1);
            self.collision_info[slot].size[i] = host.read_u8(extraxor ^ hitadr2);
            hitadr2 = hitadr2.wrapping_add(1);
        }

        let mut res: u8 = if num_axis == 3 { 7 } else { 3 };
        for i in 0..num_axis {
            let dx = i16::from(self.collision_info[slot].dx[i]);
            let size = i16::from(self.collision_info[slot].size[i]);
            let pos = self.collision_info[slot].pos[i];
            if self.collision_info[slot].allow_swap
                && (self.collision_info[slot].flags_swap & (1 << i)) != 0
            {
                let max = pos.wrapping_sub(dx);
                let min = max.wrapping_sub(size);
                self.collision_info[slot].max[i] = max;
                self.collision_info[slot].min[i] = min;
            } else {
                let min = pos.wrapping_add(dx);
                let max = min.wrapping_add(size);
                self.collision_info[slot].min[i] = min;
                self.collision_info[slot].max[i] = max;
            }

            let c0 = self.collision_info[0];
            let c1 = self.collision_info[1];
            if c0.max[i] > c1.min[i] && c0.min[i] < c1.max[i] {
                res &= !(1 << i);
            }
            self.hit_val[i] = c0.pos[i].wrapping_sub(c1.pos[i]);
        }

        self.hit_val_stat = u16::from(res);
        self.hit_status = u16::from(res);
    }

    // -------------------------------------------------------------------------
    // COP macro commands
    // -------------------------------------------------------------------------

    fn execute_0205<H: CopHost>(&mut self, host: &mut H, offset: u32) {
        let ppos = host.read_u32(self.regs[0].wrapping_add(0x04 + offset * 4)) as i32;
        let vel = host.read_u32(self.regs[0].wrapping_add(0x10 + offset * 4)) as i32;
        let npos = ppos.wrapping_add(vel);
        let delta = ((npos >> 16) - (ppos >> 16)) as u16;
        host.write_u32(self.regs[0].wrapping_add(0x04 + offset * 4), npos as u32);
        let addr = self.regs[0].wrapping_add(0x1E + offset * 4);
        let cur = Self::cop_read_word(host, addr);
        Self::cop_write_word(host, addr, cur.wrapping_add(delta));
    }

    fn execute_0904<H: CopHost>(&mut self, host: &mut H, offset: u32, data: u16) {
        let dst = self.regs[0].wrapping_add(16 + offset * 4);
        let a = host.read_u32(dst);
        let b = host.read_u32(self.regs[0].wrapping_add(0x28 + offset * 4));
        let res = if (data & 1) != 0 { a.wrapping_add(b) } else { a.wrapping_sub(b) };
        host.write_u32(dst, res);
    }

    fn execute_2288<H: CopHost>(&mut self, host: &mut H, data: u16) {
        let dx = host.read_u16(self.regs[0].wrapping_add(0x12)) as i16 as i32;
        let dy = host.read_u16(self.regs[0].wrapping_add(0x16)) as i16 as i32;
        if dy == 0 {
            self.status |= 0x8000;
            self.angle = 0;
        } else {
            let mut ang = ((f64::from(dx) / f64::from(dy)).atan() * 128.0 / PI) as i32;
            if dy < 0 {
                ang += 0x80;
            }
            self.angle = (ang & 0xFF) as u16;
        }
        if (data & 0x0080) != 0 {
            host.write_u8(self.regs[0].wrapping_add(0x34), self.angle as u8);
        }
    }

    fn execute_2a05<H: CopHost>(&mut self, host: &mut H, offset: u32) {
        let delta = u32::from(host.read_u16(self.regs[1].wrapping_add(0x1E + offset * 4)));
        let a1 = self.regs[0].wrapping_add(6 + offset * 4);
        let v1 = u32::from(host.read_u16(a1)).wrapping_add(delta);
        host.write_u32(a1, v1);
        let a2 = self.regs[0].wrapping_add(0x1E + offset * 4);
        let v2 = u32::from(host.read_u16(a2)).wrapping_add(delta);
        host.write_u32(a2, v2);
    }

    fn execute_338e<H: CopHost>(&mut self, host: &mut H, data: u16, is_yflip: bool) {
        let dx = (host.read_u32(self.regs[1].wrapping_add(4)) as i32)
            .wrapping_sub(host.read_u32(self.regs[0].wrapping_add(4)) as i32);
        let dy = (host.read_u32(self.regs[1].wrapping_add(8)) as i32)
            .wrapping_sub(host.read_u32(self.regs[0].wrapping_add(8)) as i32);
        self.status = 7;
        if dy == 0 {
            self.status |= 0x8000;
            self.angle = 0;
        } else {
            let mut ang = ((f64::from(dx) / f64::from(dy)).atan() * 128.0 / PI) as i32;
            if dy < 0 {
                ang += 0x80;
            }
            self.angle = (ang & 0xFF) as u16;
        }
        if (data & 0x0080) != 0 {
            let out = if is_yflip { (self.angle as u8) ^ 0x80 } else { self.angle as u8 };
            Self::cop_write_byte(host, self.regs[0].wrapping_add(0x34), out);
        }
    }

    fn legacy_execute_130e_cupsoc<H: CopHost>(&mut self, host: &mut H, data: u16) {
        let dy = (host.read_u32(self.regs[1].wrapping_add(4)) as i32)
            .wrapping_sub(host.read_u32(self.regs[0].wrapping_add(4)) as i32);
        let dx = (host.read_u32(self.regs[1].wrapping_add(8)) as i32)
            .wrapping_sub(host.read_u32(self.regs[0].wrapping_add(8)) as i32);
        self.status = 7;
        if dx == 0 {
            self.status |= 0x8000;
            self.angle = 0;
        } else {
            let mut ang = ((f64::from(dy) / f64::from(dx)).atan() * 128.0 / PI) as i32;
            if dx < 0 {
                ang += 0x80;
            }
            self.angle = (ang & 0xFF) as u16;
        }
        self.legacy_r0 = dy;
        self.legacy_r1 = dx;
        if (data & 0x0080) != 0 {
            Self::cop_write_byte(host, self.regs[0].wrapping_add(0x34), self.angle as u8);
        }
    }

    fn execute_3b30<H: CopHost>(&mut self, host: &mut H, data: u16) {
        let dx = ((host.read_u32(self.regs[1].wrapping_add(4)) as i32)
            .wrapping_sub(host.read_u32(self.regs[0].wrapping_add(4)) as i32))
            >> 16;
        let dy = ((host.read_u32(self.regs[1].wrapping_add(8)) as i32)
            .wrapping_sub(host.read_u32(self.regs[0].wrapping_add(8)) as i32))
            >> 16;
        let sum = f64::from(dx) * f64::from(dx) + f64::from(dy) * f64::from(dy);
        self.dist = sum.sqrt() as u16;
        if (data & 0x0080) != 0 {
            let off = if (data & 0x0200) != 0 { 0x3A } else { 0x38 };
            Self::cop_write_word(host, self.regs[0].wrapping_add(off), self.dist);
        }
    }

    fn execute_42c2<H: CopHost>(&mut self, host: &mut H) {
        let div = i32::from(Self::cop_read_word(host, self.regs[0].wrapping_add(0x36)));
        if div == 0 {
            self.status |= 0x8000;
            Self::cop_write_word(host, self.regs[0].wrapping_add(0x38), 0);
            return;
        }
        self.status = 7;
        let shift = 5u32.saturating_sub(u32::from(self.scale));
        let res = (i32::from(self.dist) << shift) / div;
        Self::cop_write_word(host, self.regs[0].wrapping_add(0x38), res as u16);
    }

    fn execute_4aa0<H: CopHost>(&mut self, host: &mut H) {
        let mut div = i32::from(host.read_u16(self.regs[0].wrapping_add(0x38)));
        if div == 0 {
            div = 1;
        }
        self.status = 7;
        let shift = 5u32.saturating_sub(u32::from(self.scale));
        let res = (i32::from(self.dist) << shift) / div;
        host.write_u16(self.regs[0].wrapping_add(0x36), res as u16);
    }

    fn execute_6200_inner<H: CopHost>(
        &mut self,
        host: &mut H,
        primary_reg: usize,
        primary_offset: u32,
    ) {
        let base = self.regs[primary_reg];
        let mut angle = Self::cop_read_byte(host, base.wrapping_add(primary_offset));
        let mut flags = Self::cop_read_word(host, base);
        self.angle_target &= 0xFF;
        self.angle_step &= 0xFF;
        let target = self.angle_target as u8;
        let step = self.angle_step as i32;
        flags &= !0x0004;
        let mut delta = i32::from(angle) - i32::from(target);
        if delta >= 128 {
            delta -= 256;
        } else if delta < -128 {
            delta += 256;
        }
        if delta < 0 {
            if delta >= -step {
                angle = target;
                flags |= 0x0004;
            } else {
                angle = angle.wrapping_add(step as u8);
            }
        } else if delta <= step {
            angle = target;
            flags |= 0x0004;
        } else {
            angle = angle.wrapping_sub(step as u8);
        }
        Self::cop_write_word(host, base, flags);
        if !host.is_big_endian() {
            Self::cop_write_byte(host, base.wrapping_add(primary_offset), angle);
        } else {
            Self::cop_write_word(host, base.wrapping_add(primary_offset), u16::from(angle));
        }
    }

    fn execute_8100<H: CopHost>(&self, host: &mut H) {
        let raw_angle = Self::cop_read_word(host, self.regs[0].wrapping_add(0x34)) & 0xFF;
        let angle = f64::from(raw_angle) * PI / 128.0;
        let mut amp = f64::from(
            (65536 >> 5)
                * i32::from(Self::cop_read_word(host, self.regs[0].wrapping_add(0x36)) & 0xFF),
        );
        if raw_angle == 0xC0 {
            amp *= 2.0;
        }
        let res = ((amp * angle.sin()) as i32).wrapping_shl(u32::from(self.scale));
        host.write_u32(self.regs[0].wrapping_add(16), res as u32);
    }

    fn execute_8900<H: CopHost>(&self, host: &mut H) {
        let raw_angle = Self::cop_read_word(host, self.regs[0].wrapping_add(0x34)) & 0xFF;
        let angle = f64::from(raw_angle) * PI / 128.0;
        let mut amp = f64::from(
            (65536 >> 5)
                * i32::from(Self::cop_read_word(host, self.regs[0].wrapping_add(0x36)) & 0xFF),
        );
        if raw_angle == 0x80 {
            amp *= 2.0;
        }
        let res = ((amp * angle.cos()) as i32).wrapping_shl(u32::from(self.scale));
        host.write_u32(self.regs[0].wrapping_add(20), res as u32);
    }

    fn execute_ede5<H: CopHost>(&self, host: &mut H) {
        let v1 = host.read_u32(self.regs[4].wrapping_add(8)) as i32;
        let v2 = host.read_u32(self.regs[4].wrapping_add(12)) as i32;
        let v3 = host.read_u32(self.regs[4].wrapping_add(16)) as i32;
        if v3 != 0 {
            Self::cop_write_word(
                host,
                self.regs[4].wrapping_add(22),
                (v1.wrapping_add(v2) / v3) as u16,
            );
        }
    }

    fn execute_f790<H: CopHost>(&mut self, host: &mut H) {
        let val = host.read_u32(self.regs[4].wrapping_add(8));
        self.dist = f64::from(val).sqrt() as u16;
    }

    fn execute_fc84<H: CopHost>(&self, host: &mut H) {
        let a = host.read_u32(self.regs[4]);
        let b = host.read_u32(self.regs[4].wrapping_add(4));
        host.write_u32(self.regs[4].wrapping_add(8), a.wrapping_sub(b));
    }

    fn legacy_execute_6980<H: CopHost>(&mut self, host: &mut H, offset: u32) {
        let offs = (offset & 3) * 4;
        let rel_xy = host.read_u16(self.sprite_dma_src.wrapping_add(4 + offs));
        self.sprite_dma_rel_x = i32::from(rel_xy & 0xFF);
        self.sprite_dma_rel_y = i32::from((rel_xy >> 8) & 0xFF);
    }

    fn legacy_execute_c480<H: CopHost>(&mut self, host: &mut H, offset: u32) {
        let offs = (offset & 3) * 4;
        let sprite_info = host
            .read_u16(self.sprite_dma_src.wrapping_add(offs))
            .wrapping_add((self.sprite_dma_param & 0x3F) as u16);
        host.write_u16(self.regs[4].wrapping_add(offs), sprite_info);

        let abs_x = i32::from(host.read_u16(self.regs[0].wrapping_add(8))) - self.sprite_dma_abs_x;
        let abs_y = i32::from(host.read_u16(self.regs[0].wrapping_add(4))) - self.sprite_dma_abs_y;

        let fx = (sprite_info & 0x4000) != 0;
        let fy = (sprite_info & 0x2000) != 0;
        let dx = i32::from((sprite_info & 0x1C00) >> 10) + 1;

        let sprite_x = if fx {
            let mut sx = (0x100 - dx * 16) + abs_x - (self.sprite_dma_rel_x & 0x78);
            if (self.sprite_dma_rel_x & 0x80) != 0 {
                sx -= 0x80;
            } else {
                sx -= 0x100;
            }
            sx as u16
        } else {
            ((self.sprite_dma_rel_x & 0x78) + abs_x
                - if (self.sprite_dma_rel_x & 0x80) != 0 { 0x80 } else { 0 }) as u16
        };

        let sprite_y = if fy {
            (abs_y + if (self.sprite_dma_rel_y & 0x80) != 0 { 0x80 } else { 0 }
                - (self.sprite_dma_rel_y & 0x78)) as u16
        } else {
            ((self.sprite_dma_rel_y & 0x78) + abs_y
                - if (self.sprite_dma_rel_y & 0x80) != 0 { 0x80 } else { 0 }) as u16
        };

        if (self.sprite_dma_param & 0x0002_0000) != 0 {
            let addr = self.regs[4].wrapping_add(offs + 2);
            let pri = host.read_u16(addr) | 0x8000;
            host.write_u16(addr, pri);
        }

        self.sprite_dma_x_clip = i32::from(sprite_x);
        host.write_u16(self.regs[4].wrapping_add(offs + 4), sprite_x);
        host.write_u16(self.regs[4].wrapping_add(offs + 6), sprite_y);
    }

    fn legacy_execute_dde5<H: CopHost>(&self, host: &mut H, offset: u32) {
        let offs = (offset & 3) * 4;
        let mut div = i32::from(host.read_u16(self.regs[4].wrapping_add(offs)));
        let dir_offset = host.read_u16(self.regs[4].wrapping_add(offs + 8)) as i16 as i32;
        if div == 0 {
            div = 1;
        }
        let src_val = i32::from(host.read_u16(self.regs[5].wrapping_add(offs + 4)));
        host.write_u16(self.regs[6].wrapping_add(offs + 4), ((src_val + dir_offset) / div) as u16);
    }

    fn legacy_execute_e30e<H: CopHost>(&mut self, host: &mut H, data: u16) {
        let dy = (host.read_u32(self.regs[2].wrapping_add(4)) as i32)
            .wrapping_sub(host.read_u32(self.regs[0].wrapping_add(4)) as i32);
        let dx = (host.read_u32(self.regs[2].wrapping_add(8)) as i32)
            .wrapping_sub(host.read_u32(self.regs[0].wrapping_add(8)) as i32);
        self.status = 7;
        if dx == 0 {
            self.status |= 0x8000;
            self.angle = 0;
        } else {
            let mut ang = ((f64::from(dy) / f64::from(dx)).atan() * 128.0 / PI) as i32;
            if dx < 0 {
                ang += 0x80;
            }
            self.angle = (ang & 0xFF) as u16;
        }
        if (data & 0x0080) != 0 {
            Self::cop_write_byte(host, self.regs[0].wrapping_add(0x34), self.angle as u8);
        }
    }

    /// Executes a Raiden II / Raiden DX / Zero Team / X Se Dae COP command (`0x500..=0x505`).
    pub fn cmd_w<H: CopHost>(&mut self, host: &mut H, offset: u32, data: u16) {
        self.status &= 0x7FFF;
        match data {
            0x0205 => self.execute_0205(host, offset),
            0x0904 | 0x0905 => self.execute_0904(host, offset, data),
            0x130E | 0x138E | 0x330E | 0x338E => self.execute_338e(host, data, false),
            0x2208 | 0x2288 => self.execute_2288(host, data),
            0x2A05 => self.execute_2a05(host, offset),
            0x39B0 | 0x3B30 | 0x3BB0 => self.execute_3b30(host, data),
            0x42C2 => self.execute_42c2(host),
            0x4AA0 => self.execute_4aa0(host),
            0x6200 => self.execute_6200_inner(host, 0, 0x34),
            0x8100 => self.execute_8100(host),
            0x8900 => self.execute_8900(host),
            0x5205 | 0x5A05 => {
                let val = host.read_u32(self.regs[0]);
                host.write_u32(self.regs[1], val);
            }
            0xF205 => {
                let val = host.read_u32(self.regs[0].wrapping_add(4));
                host.write_u32(self.regs[2], val);
            }
            0x7E05 => {
                let val = host.read_u8(self.regs[4]);
                host.write_u8(0x470, val);
            }
            0xA100 | 0xA180 => self.collision_read_pos(host, 0, self.regs[0], (data & 0x80) != 0),
            0xA900 | 0xA980 => self.collision_read_pos(host, 1, self.regs[1], (data & 0x80) != 0),
            0xB100 => self.collision_update_hitbox(host, data, 0, self.regs[2]),
            0xB900 => self.collision_update_hitbox(host, data, 1, self.regs[3]),
            0xEDE5 => self.execute_ede5(host),
            0xF790 => self.execute_f790(host),
            0xFC84 => self.execute_fc84(host),
            _ => {}
        }
    }

    /// Executes a `legionna.cpp` COP command using uploaded table sequence matching (`0x100500..=0x100505`).
    pub fn legacy_cmd_w<H: CopHost>(&mut self, host: &mut H, offset: u32, data: u16) {
        let Some(command) = self.find_trigger_match(data, 0xF800) else {
            return;
        };
        let funcval = self.func_value[command];
        let funcmask = self.func_mask[command];

        if self.check_command_matches(
            command,
            [0x188, 0x282, 0x082, 0xB8E, 0x98E, 0, 0, 0],
            6,
            0xFFEB,
        ) {
            self.execute_0205(host, offset);
        } else if self.check_command_matches(
            command,
            [0x194, 0x288, 0x088, 0, 0, 0, 0, 0],
            6,
            0xFBFB,
        ) {
            self.execute_0904(host, offset, data);
        } else if self.check_command_matches(
            command,
            [0xB9A, 0xB88, 0x888, 0, 0, 0, 0, 0],
            7,
            0xFDFB,
        ) {
            self.execute_8100(host);
        } else if self.check_command_matches(
            command,
            [0xB9A, 0xB8A, 0x88A, 0, 0, 0, 0, 0],
            7,
            0xFDFB,
        ) {
            self.execute_8900(host);
        } else if self.check_command_matches(
            command,
            [0x984, 0xAA4, 0xD82, 0xAA2, 0x39B, 0xB9A, 0xB9A, 0xA9A],
            5,
            0xBF7F,
        ) {
            self.legacy_execute_130e_cupsoc(host, data);
        } else if self.check_command_matches(
            command,
            [0x984, 0xAA4, 0xD82, 0xAA2, 0x39B, 0xB9A, 0xB9A, 0xB9A],
            5,
            0xBF7F,
        ) {
            self.execute_338e(host, data, true);
        } else if self.check_command_matches(
            command,
            [0xF9C, 0xB9C, 0xB9C, 0xB9C, 0xB9C, 0xB9C, 0xB9C, 0x99C],
            4,
            0x007F,
        ) {
            self.execute_3b30(host, data);
        } else if self.check_command_matches(
            command,
            [0xF9A, 0xB9A, 0xB9C, 0xB9C, 0xB9C, 0x29C, 0, 0],
            5,
            0xFCDD,
        ) {
            self.execute_42c2(host);
        } else if self.check_command_matches(
            command,
            [0xB80, 0xB82, 0xB84, 0xB86, 0, 0, 0, 0],
            funcval,
            funcmask,
        ) {
            self.collision_read_pos(host, 0, self.regs[0], (data & 0x80) != 0);
        } else if self.check_command_matches(
            command,
            [0xB40, 0xBC0, 0xBC2, 0, 0, 0, 0, 0],
            funcval,
            funcmask,
        ) {
            self.collision_update_hitbox(host, data, 0, self.regs[2]);
        } else if self.check_command_matches(
            command,
            [0xBA0, 0xBA2, 0xBA4, 0xBA6, 0, 0, 0, 0],
            funcval,
            funcmask,
        ) {
            self.collision_read_pos(host, 1, self.regs[1], (data & 0x80) != 0);
        } else if self.check_command_matches(
            command,
            [0xB60, 0xBE0, 0xBE2, 0, 0, 0, 0, 0],
            funcval,
            funcmask,
        ) {
            self.collision_update_hitbox(host, data, 1, self.regs[3]);
        } else if self.check_command_matches(command, [0xB80, 0xBA0, 0, 0, 0, 0, 0, 0], 10, 0xFFF3)
        {
            self.legacy_execute_6980(host, offset);
        } else if self.check_command_matches(command, [0x080, 0x882, 0, 0, 0, 0, 0, 0], 10, 0xFF00)
        {
            self.legacy_execute_c480(host, offset);
        } else if self.check_command_matches(
            command,
            [0xF80, 0xAA2, 0x984, 0x0C2, 0, 0, 0, 0],
            5,
            0x7FF7,
        ) {
            self.legacy_execute_dde5(host, offset);
        } else if self.check_command_matches(
            command,
            [0x3A0, 0x3A6, 0x380, 0xAA0, 0x2A6, 0, 0, 0],
            8,
            0xF3E7,
        ) {
            self.execute_6200_inner(host, 1, 0x0C);
        } else if self.check_command_matches(
            command,
            [0x380, 0x39A, 0x380, 0xA80, 0x29A, 0, 0, 0],
            8,
            0xF3E7,
        ) {
            self.execute_6200_inner(host, 0, 0x34);
        } else if self.check_command_matches(
            command,
            [0x984, 0xAC4, 0xD82, 0xAC2, 0x39B, 0xB9A, 0xB9A, 0xA9A],
            5,
            0xB07F,
        ) {
            self.legacy_execute_e30e(host, data);
        }
    }
}

impl Stateful for SeibuCop {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SCOP", 1, |io, _| {
            self.func_trigger.state(io);
            self.func_value.state(io);
            self.func_mask.state(io);
            for w in &mut self.program {
                w.state(io);
            }
            self.latch_addr.state(io);
            self.latch_trigger.state(io);
            self.latch_value.state(io);
            self.latch_mask.state(io);
            self.dma_v1.state(io);
            self.dma_v2.state(io);
            self.dma_mode.state(io);
            for w in &mut self.dma_src {
                w.state(io);
            }
            for w in &mut self.dma_dst {
                w.state(io);
            }
            for w in &mut self.dma_size {
                w.state(io);
            }
            self.dma_adr_rel.state(io);
            self.pal_brightness_val.state(io);
            self.pal_brightness_mode.state(io);
            self.itoa.state(io);
            self.itoa_mode.state(io);
            self.itoa_digits.state(io);
            self.regs.state(io);
            self.status.state(io);
            self.scale.state(io);
            self.angle.state(io);
            self.dist.state(io);
            self.angle_target.state(io);
            self.angle_step.state(io);
            self.collision_info[0].state(io);
            self.collision_info[1].state(io);
            self.hit_status.state(io);
            self.hit_baseadr.state(io);
            self.hit_val.state(io);
            self.hit_val_stat.state(io);
            self.sort_ram_addr.state(io);
            self.sort_lookup.state(io);
            self.sort_param.state(io);
            self.rng_max_value.state(io);
            self.sprite_dma_param.state(io);
            self.sprite_dma_src.state(io);
            self.sprite_dma_size.state(io);
            self.sprite_dma_abs_x.state(io);
            self.sprite_dma_abs_y.state(io);
            self.sprite_dma_rel_x.state(io);
            self.sprite_dma_rel_y.state(io);
            self.sprite_dma_x_clip.state(io);
            self.unk_param_a.state(io);
            self.unk_param_b.state(io);
            self.rom_addr_lo.state(io);
            self.rom_addr_hi.state(io);
            self.precmd.state(io);
            self.legacy_r0.state(io);
            self.legacy_r1.state(io);
        });
    }
}
