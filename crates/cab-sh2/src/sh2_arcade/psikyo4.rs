//! Psikyo PS4 (PS6807) SH-2 arcade board driver.
//!
//! Hardware architecture (audited MAME `mame0289` `src/mame/psikyo/psikyo4.cpp`,
//! `psikyo4.h`, `psikyo4_v.cpp`, BSD-3-Clause):
//! - Main CPU: Hitachi SH7604 (SH-2) @ 28.63635 MHz (`57.2727 MHz / 2`, `forge-sh2`)
//! - Sound chip: Yamaha YMF278B (OPL4) @ 28.63635 MHz (`forge-ymf278b`), 4 x 1 MiB
//!   banked wave ROM space, IRQ wired to SH-2 IRL 12
//! - Video chip: Psikyo PS6807 8bpp 16x16 sprite engine (`320x224` or `320x240` @ 60 Hz,
//!   primary screen output, 2048-entry RGB888 palette with 32-color granularity,
//!   per-screen clear color and brightness fade)
//! - NVRAM: 93C56 (256 x 8-bit) Microwire serial EEPROM (`forge-eeprom`)

use cab_board::{
    ArcadeDriver, ArcadePad, CpuMode, DriverConfig, FrameInput, Region, VideoFrame, frame,
};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_sh2::{Bus as Sh2Bus, Plain, Sh2};
use forge_state::{StateIo, Stateful};
use forge_ymf278b::{CLOCKS_PER_SAMPLE as YMF_CLOCKS_PER_SAMPLE, WaveMemory, Ymf278b};

use crate::sh2_arcade::common::{Eeprom93c56x8, effective_pad, frame_audio_samples};
use crate::sh2_arcade::psikyo4_manifest::{Ps4InputKind, Ps4Meta, meta_for};

/// Stock SH7604 and YMF278B master clock (`57.2727 MHz / 2 = 28,636,350 Hz`).
const PS4_CLOCK_HZ: u64 = 28_636_350;
/// Native screen width in pixels (`40 * 8`).
const PS4_WIDTH: usize = 320;
/// Number of palette RAM entries (`0x2000 / 4`).
const PALETTE_ENTRIES: usize = 0x800;

/// 4-bank 4 MiB wave ROM mapper for the Psikyo PS4 YMF278B.
struct Ps4YmfMem<'a> {
    rom: &'a [u8],
    banks: [u8; 4],
    max_bank: usize,
}

impl WaveMemory for Ps4YmfMem<'_> {
    #[inline(always)]
    fn read_u8(&self, addr: u32) -> u8 {
        if self.rom.is_empty() {
            return 0;
        }
        let slot = ((addr >> 20) & 3) as usize;
        let bank = usize::from(self.banks[slot]);
        let bank = if self.max_bank > 0 { bank % self.max_bank } else { 0 };
        let full = (bank << 20) | ((addr as usize) & 0xF_FFFF);
        self.rom.get(full).copied().unwrap_or(0)
    }
}

/// Mutable board hardware state exposed to the SH-2 CPU bus.
struct Ps4Hardware {
    meta: Ps4Meta,
    config: DriverConfig,

    // ROMs (immutable after load)
    prog_rom: Vec<u8>,
    gfx_rom: Vec<u8>,
    ymf_rom: Vec<u8>,
    gfx_max_bank: usize,
    ymf_max_bank: usize,

    // RAMs
    main_ram: Vec<u8>,
    spriteram: Vec<u8>,
    paletteram: Vec<u32>,
    vidregs: [u32; 3],
    bgpen: [u32; 2],
    screen_brt: [u8; 2],
    palette_rgba: Vec<[u8; 4]>,
    bg_rgba: [[u8; 4]; 2],
    palette_dirty: bool,

    // Banking, I/O, peripherals
    gfx_bank: usize,
    ymf_banks: [u8; 4],
    io_select: u8,
    eeprom: Eeprom93c56x8,
    ymf: Ymf278b,
    vbl_irq: bool,

    // Current frame input snapshot
    input: FrameInput,
}

impl Ps4Hardware {
    fn new(rom_set: &LoadedRomSet, config: DriverConfig) -> Result<Self, String> {
        let meta = meta_for(rom_set.desc.shortname);
        let prog_rom = rom_set.require_region("maincpu")?.to_vec();
        let gfx_rom = rom_set.require_region("gfx1")?.to_vec();
        let ymf_rom = rom_set.require_region("ymf")?.to_vec();
        let gfx_max_bank = (gfx_rom.len() / 0x2000).max(1);
        let ymf_max_bank = (ymf_rom.len() / 0x10_0000).max(1);

        let mut eeprom = Eeprom93c56x8::new(0x00);
        if let Some(eep) = rom_set.region("eeprom") {
            eeprom.load(eep);
        }

        let mut hw = Self {
            meta,
            config,
            prog_rom,
            gfx_rom,
            ymf_rom,
            gfx_max_bank,
            ymf_max_bank,
            main_ram: vec![0u8; 0x10_0000],
            spriteram: vec![0u8; 0x3800],
            paletteram: vec![0u32; PALETTE_ENTRIES],
            vidregs: [0; 3],
            bgpen: [0; 2],
            screen_brt: [0; 2],
            palette_rgba: vec![[0, 0, 0, 0xFF]; PALETTE_ENTRIES],
            bg_rgba: [[0, 0, 0, 0xFF]; 2],
            palette_dirty: true,
            gfx_bank: 0,
            ymf_banks: [0, 1, 2, 3],
            io_select: 0,
            eeprom,
            ymf: Ymf278b::new(),
            vbl_irq: false,
            input: FrameInput::default(),
        };
        hw.reset_volatile();
        Ok(hw)
    }

    fn reset_volatile(&mut self) {
        self.main_ram.fill(0);
        self.spriteram.fill(0);
        self.paletteram.fill(0);
        self.vidregs = [0; 3];
        self.bgpen = [0; 2];
        self.screen_brt = [0; 2];
        self.gfx_bank = 0;
        self.ymf_banks = [0, 1, 2, 3];
        self.io_select = 0;
        self.ymf.reset();
        self.vbl_irq = false;
        self.palette_dirty = true;
        self.rebuild_palette();
    }

    #[inline]
    fn scale_rgb(val: u32, brt: u8) -> [u8; 4] {
        let r = (val >> 24) & 0xFF;
        let g = (val >> 16) & 0xFF;
        let b = (val >> 8) & 0xFF;
        let factor = u32::from(0x7Fu8.saturating_sub(brt.min(0x7F)));
        [((r * factor) / 127) as u8, ((g * factor) / 127) as u8, ((b * factor) / 127) as u8, 0xFF]
    }

    fn rebuild_palette(&mut self) {
        let brt0 = self.screen_brt[0];
        for (dst, &raw) in self.palette_rgba.iter_mut().zip(self.paletteram.iter()) {
            *dst = Self::scale_rgb(raw, brt0);
        }
        self.bg_rgba[0] = [
            ((self.bgpen[0] >> 24) & 0xFF) as u8,
            ((self.bgpen[0] >> 16) & 0xFF) as u8,
            ((self.bgpen[0] >> 8) & 0xFF) as u8,
            0xFF,
        ];
        self.bg_rgba[1] = [
            ((self.bgpen[1] >> 24) & 0xFF) as u8,
            ((self.bgpen[1] >> 16) & 0xFF) as u8,
            ((self.bgpen[1] >> 8) & 0xFF) as u8,
            0xFF,
        ];
        self.palette_dirty = false;
    }

    fn read_jp4(&self) -> u32 {
        let mut v = match self.config.region {
            Region::Japan => 0x0000_0000,
            Region::World | Region::Usa | Region::Europe => {
                if self.meta.input_kind == Ps4InputKind::Joystick {
                    0x0001_0000
                } else {
                    self.meta.default_jp4
                }
            }
            Region::Auto => self.meta.default_jp4,
        };
        if self.eeprom.output() {
            v |= 0x0010_0000;
        }
        v
    }

    fn read_system_byte(&self) -> u8 {
        let mut v = 0xFFu8;
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        if p1.has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x10;
        }
        if p1.has(ArcadePad::TEST) || self.input.service_active {
            v &= !0x20;
        }
        v
    }

    fn read_mahjong_byte(&self, player: usize) -> u8 {
        let p = effective_pad(&self.input, player);
        let mut ret = 0x3Fu8;
        // Map standard gamepad inputs cleanly onto the active mahjong matrix rows so
        // menu navigation, Start, and primary play actions work without a mahjong panel.
        if (self.io_select & 1) != 0 {
            if p.has(ArcadePad::BTN1) {
                ret &= !0x01; // A
            }
            if p.has(ArcadePad::BTN2) {
                ret &= !0x02; // E
            }
            if p.has(ArcadePad::BTN3) {
                ret &= !0x04; // I
            }
            if p.has(ArcadePad::BTN4) {
                ret &= !0x08; // M
            }
            if p.has(ArcadePad::BTN5) {
                ret &= !0x10; // Kan
            }
            if p.has(ArcadePad::START) {
                ret &= !0x20; // Start
            }
        }
        if (self.io_select & 2) != 0 {
            if p.has(ArcadePad::LEFT) {
                ret &= !0x01; // B
            }
            if p.has(ArcadePad::RIGHT) {
                ret &= !0x02; // F
            }
            if p.has(ArcadePad::UP) {
                ret &= !0x04; // J
            }
            if p.has(ArcadePad::DOWN) {
                ret &= !0x08; // N
            }
            if p.has(ArcadePad::BTN6) {
                ret &= !0x10; // Reach
            }
        }
        ret | 0xC0
    }

    fn read_p1_p2(&self) -> u32 {
        match self.meta.input_kind {
            Ps4InputKind::Mahjong => {
                let sys = u32::from(self.read_system_byte());
                let mj = u32::from(self.read_mahjong_byte(0));
                (mj << 24) | 0x00FF_FF00 | sys
            }
            Ps4InputKind::Joystick => {
                let mut v = 0xFFFF_FF00u32 | u32::from(self.read_system_byte());
                let p1 = effective_pad(&self.input, 0);
                let p2 = effective_pad(&self.input, 1);
                if p2.has(ArcadePad::UP) {
                    v &= !0x0001_0000;
                }
                if p2.has(ArcadePad::DOWN) {
                    v &= !0x0002_0000;
                }
                if p2.has(ArcadePad::LEFT) {
                    v &= !0x0004_0000;
                }
                if p2.has(ArcadePad::RIGHT) {
                    v &= !0x0008_0000;
                }
                if p2.has(ArcadePad::BTN1) {
                    v &= !0x0010_0000;
                }
                if p2.has(ArcadePad::BTN2) {
                    v &= !0x0020_0000;
                }
                if p2.has(ArcadePad::BTN3) {
                    v &= !0x0040_0000;
                }
                if p2.has(ArcadePad::START) {
                    v &= !0x0080_0000;
                }
                if p1.has(ArcadePad::UP) {
                    v &= !0x0100_0000;
                }
                if p1.has(ArcadePad::DOWN) {
                    v &= !0x0200_0000;
                }
                if p1.has(ArcadePad::LEFT) {
                    v &= !0x0400_0000;
                }
                if p1.has(ArcadePad::RIGHT) {
                    v &= !0x0800_0000;
                }
                if p1.has(ArcadePad::BTN1) {
                    v &= !0x1000_0000;
                }
                if p1.has(ArcadePad::BTN2) {
                    v &= !0x2000_0000;
                }
                if p1.has(ArcadePad::BTN3) {
                    v &= !0x4000_0000;
                }
                if p1.has(ArcadePad::START) {
                    v &= !0x8000_0000;
                }
                v
            }
            Ps4InputKind::Quiz => {
                let mut v = 0xFFFF_FF00u32 | u32::from(self.read_system_byte());
                let p1 = effective_pad(&self.input, 0);
                let p2 = effective_pad(&self.input, 1);
                if p2.has(ArcadePad::BTN1) {
                    v &= !0x0001_0000;
                }
                if p2.has(ArcadePad::BTN2) {
                    v &= !0x0002_0000;
                }
                if p2.has(ArcadePad::BTN3) {
                    v &= !0x0004_0000;
                }
                if p2.has(ArcadePad::BTN4) {
                    v &= !0x0008_0000;
                }
                if p2.has(ArcadePad::START) {
                    v &= !0x0080_0000;
                }
                if p1.has(ArcadePad::BTN1) {
                    v &= !0x0100_0000;
                }
                if p1.has(ArcadePad::BTN2) {
                    v &= !0x0200_0000;
                }
                if p1.has(ArcadePad::BTN3) {
                    v &= !0x0400_0000;
                }
                if p1.has(ArcadePad::BTN4) {
                    v &= !0x0800_0000;
                }
                if p1.has(ArcadePad::START) {
                    v &= !0x8000_0000;
                }
                v
            }
        }
    }

    fn read_p3_p4(&self) -> u32 {
        match self.meta.input_kind {
            Ps4InputKind::Mahjong => {
                let sys = u32::from(self.read_system_byte());
                let mj = u32::from(self.read_mahjong_byte(1));
                (mj << 24) | 0x00FF_FF00 | sys
            }
            Ps4InputKind::Joystick | Ps4InputKind::Quiz => 0xFFFF_FFFF,
        }
    }

    fn write_paletteram_u32(&mut self, idx: usize, val: u32, mask: u32) {
        if idx < PALETTE_ENTRIES {
            let cur = self.paletteram[idx];
            let next = (cur & !mask) | (val & mask);
            self.paletteram[idx] = next;
            self.palette_rgba[idx] = Self::scale_rgb(next, self.screen_brt[0]);
        }
    }

    fn write_vidreg_u32(&mut self, idx: usize, val: u32, mask: u32) {
        if idx < 3 {
            let old = self.vidregs[idx];
            let next = (old & !mask) | (val & mask);
            self.vidregs[idx] = next;
            if idx == 2 && ((old ^ next) & 0x1FFF) != 0 {
                let bank = (next & 0x1FFF) as usize;
                if bank < self.gfx_max_bank {
                    self.gfx_bank = bank;
                }
            }
        }
    }

    fn write_ymf_bank(&mut self, val: u16, mask: u16) {
        let mut bd = val;
        let mut bm = mask;
        for slot in &mut self.ymf_banks {
            if (bm & 0x0F) != 0 {
                let b = (bd & 0x0F) as usize;
                if b < self.ymf_max_bank {
                    *slot = b as u8;
                }
            }
            bd >>= 4;
            bm >>= 4;
        }
    }

    fn render_primary_screen(&mut self, fb: &mut [u8]) {
        if self.palette_dirty {
            self.rebuild_palette();
        }
        let width = PS4_WIDTH;
        let height = self.meta.screen_height as usize;
        let bg = self.bg_rgba[0];

        let pixels = fb.as_chunks_mut::<4>().0;
        pixels[..width * height].fill(bg);

        let total_tiles = self.gfx_rom.len() / 256;
        if total_tiles == 0 {
            return;
        }
        let tile_mask = if total_tiles.is_power_of_two() { Some(total_tiles - 1) } else { None };
        let flipscreen = (self.vidregs[1] & 0x8000_0000) != 0;

        let list_base = 0x2C04usize;
        let list_len = (0x0C00 - 0x04) / 2;

        for entry_idx in 0..list_len {
            let loff = list_base + entry_idx * 2;
            let listdat = u16::from_be_bytes([self.spriteram[loff], self.spriteram[loff + 1]]);
            let end_list = (listdat & 0x4000) != 0;

            // Primary screen only (bit 13 == 0, bit 15 == 0).
            if (listdat & 0xA000) == 0 {
                let spr_off = usize::from(listdat & 0x03FF) * 8;
                let w0 = u32::from_be_bytes([
                    self.spriteram[spr_off],
                    self.spriteram[spr_off + 1],
                    self.spriteram[spr_off + 2],
                    self.spriteram[spr_off + 3],
                ]);
                let w1 = u32::from_be_bytes([
                    self.spriteram[spr_off + 4],
                    self.spriteram[spr_off + 5],
                    self.spriteram[spr_off + 6],
                    self.spriteram[spr_off + 7],
                ]);

                let mut ypos = ((w0 >> 16) & 0x03FF) as i32;
                let mut xpos = (w0 & 0x03FF) as i32;
                if (ypos & 0x200) != 0 {
                    ypos -= 0x400;
                }
                if (xpos & 0x200) != 0 {
                    xpos -= 0x400;
                }

                let high = (((w0 >> 28) & 0x0F) + 1) as i32;
                let wide = (((w0 >> 12) & 0x0F) + 1) as i32;
                let tnum = (w1 & 0x0007_FFFF) as usize;
                let colr = ((w1 >> 24) & 0x3F) as usize;
                let mut flipx = (w1 & 0x4000_0000) != 0;
                let mut flipy = (w1 & 0x8000_0000) != 0;

                if flipscreen {
                    ypos = (height as i32) - ypos - high * 16;
                    xpos = (width as i32) - xpos - wide * 16;
                    flipx = !flipx;
                    flipy = !flipy;
                }

                let sprite_w = wide * 16;
                let sprite_h = high * 16;
                if xpos >= width as i32
                    || ypos >= height as i32
                    || xpos + sprite_w <= 0
                    || ypos + sprite_h <= 0
                {
                    if end_list {
                        break;
                    }
                    continue;
                }

                let pal_base = colr * 32;
                let mut loopnum = 0usize;
                for j_idx in 0..high {
                    let j = if flipy { high - 1 - j_idx } else { j_idx };
                    let ty = ypos + j * 16;
                    if ty >= height as i32 || ty + 16 <= 0 {
                        loopnum += wide as usize;
                        continue;
                    }
                    let y0 = ty.max(0);
                    let y1 = (ty + 16).min(height as i32);

                    for i_idx in 0..wide {
                        let i = if flipx { wide - 1 - i_idx } else { i_idx };
                        let tx = xpos + i * 16;
                        let code = tnum.wrapping_add(loopnum);
                        loopnum += 1;

                        if tx >= width as i32 || tx + 16 <= 0 {
                            continue;
                        }
                        let tile_idx = match tile_mask {
                            Some(m) => code & m,
                            None => code % total_tiles,
                        };
                        let tile_base = tile_idx * 256;
                        let x0 = tx.max(0);
                        let x1 = (tx + 16).min(width as i32);
                        let dx_start = (x0 - tx) as usize;
                        let span = (x1 - x0) as usize;

                        for sy in y0..y1 {
                            let local_y = (sy - ty) as usize;
                            let src_y = if flipy { 15 - local_y } else { local_y };
                            let row =
                                &self.gfx_rom[tile_base + src_y * 16..tile_base + src_y * 16 + 16];
                            let dst_row = &mut pixels[sy as usize * width + x0 as usize
                                ..sy as usize * width + x1 as usize];

                            if !flipx {
                                let src = &row[dx_start..dx_start + span];
                                for (d, &p) in dst_row.iter_mut().zip(src.iter()) {
                                    if p != 0 {
                                        *d = self.palette_rgba[(pal_base + usize::from(p)) & 0x7FF];
                                    }
                                }
                            } else {
                                for (k, d) in dst_row.iter_mut().enumerate() {
                                    let p = row[15 - (dx_start + k)];
                                    if p != 0 {
                                        *d = self.palette_rgba[(pal_base + usize::from(p)) & 0x7FF];
                                    }
                                }
                            }
                        }
                    }
                }
            }

            if end_list {
                break;
            }
        }
    }
}

impl Sh2Bus for Ps4Hardware {
    /// Main RAM, and the program ROM, which nothing writes.
    #[inline]
    fn plain(&self, addr: u32) -> Plain {
        let a = (addr & 0x1FFF_FFFF) as usize;
        if (0x0600_0000..=0x060F_FFFF).contains(&a) {
            Plain::ReadWrite
        } else if a < 0x10_0000.min(self.prog_rom.len())
            || ((0x0200_0000..=0x021F_FFFF).contains(&a)
                && 0x10_0000 + (a - 0x0200_0000) < self.prog_rom.len())
        {
            Plain::Read
        } else {
            Plain::No
        }
    }

    #[inline(always)]
    fn fetch_u16(&mut self, addr: u32, at: u64) -> u16 {
        let a = (addr & 0x1FFF_FFFF) as usize;
        if a < 0x10_0000 && a + 1 < self.prog_rom.len() {
            return u16::from_be_bytes([self.prog_rom[a], self.prog_rom[a + 1]]);
        }
        if (0x0600_0000..=0x060F_FFFF).contains(&a) {
            let off = a & 0xF_FFFE;
            return u16::from_be_bytes([self.main_ram[off], self.main_ram[off + 1]]);
        }
        self.read_u16(addr, at)
    }

    #[inline(always)]
    fn read_u32(&mut self, addr: u32, _at: u64) -> u32 {
        let a = (addr & 0x1FFF_FFFF) as usize;
        if a < 0x10_0000 && a + 3 < self.prog_rom.len() {
            return u32::from_be_bytes([
                self.prog_rom[a],
                self.prog_rom[a + 1],
                self.prog_rom[a + 2],
                self.prog_rom[a + 3],
            ]);
        }
        if (0x0600_0000..=0x060F_FFFF).contains(&a) {
            let off = a & 0xF_FFFC;
            return u32::from_be_bytes([
                self.main_ram[off],
                self.main_ram[off + 1],
                self.main_ram[off + 2],
                self.main_ram[off + 3],
            ]);
        }
        if (0x0200_0000..=0x021F_FFFF).contains(&a) {
            let off = 0x10_0000 + (a - 0x0200_0000);
            if off + 3 < self.prog_rom.len() {
                return u32::from_be_bytes([
                    self.prog_rom[off],
                    self.prog_rom[off + 1],
                    self.prog_rom[off + 2],
                    self.prog_rom[off + 3],
                ]);
            }
            return 0;
        }
        if (0x0300_0000..=0x0300_37FF).contains(&a) {
            let off = (a - 0x0300_0000) & !3;
            return u32::from_be_bytes([
                self.spriteram[off],
                self.spriteram[off + 1],
                self.spriteram[off + 2],
                self.spriteram[off + 3],
            ]);
        }
        match a {
            0x0300_3FE0..=0x0300_3FE3 => self.read_jp4(),
            0x0300_3FE4..=0x0300_3FE7 => 0,
            0x0300_3FE8..=0x0300_3FEF => self.vidregs[(a - 0x0300_3FE4) >> 2],
            0x0300_4000..=0x0300_5FFF => self.paletteram[(a - 0x0300_4000) >> 2],
            0x0300_6000..=0x0300_7FFF => {
                let off = (self.gfx_bank << 13) | ((a - 0x0300_6000) & 0x1FFC);
                if off + 3 < self.gfx_rom.len() {
                    u32::from_be_bytes([
                        self.gfx_rom[off],
                        self.gfx_rom[off + 1],
                        self.gfx_rom[off + 2],
                        self.gfx_rom[off + 3],
                    ])
                } else {
                    0
                }
            }
            0x0580_0000..=0x0580_0003 => self.read_p1_p2(),
            0x0580_0004..=0x0580_0007 => self.read_p3_p4(),
            _ => {
                let b0 = self.read_u8(addr, _at);
                let b1 = self.read_u8(addr.wrapping_add(1), _at);
                let b2 = self.read_u8(addr.wrapping_add(2), _at);
                let b3 = self.read_u8(addr.wrapping_add(3), _at);
                u32::from_be_bytes([b0, b1, b2, b3])
            }
        }
    }

    #[inline(always)]
    fn read_u16(&mut self, addr: u32, at: u64) -> u16 {
        let a = (addr & 0x1FFF_FFFF) as usize;
        if a < 0x10_0000 && a + 1 < self.prog_rom.len() {
            return u16::from_be_bytes([self.prog_rom[a], self.prog_rom[a + 1]]);
        }
        if (0x0600_0000..=0x060F_FFFF).contains(&a) {
            let off = a & 0xF_FFFE;
            return u16::from_be_bytes([self.main_ram[off], self.main_ram[off + 1]]);
        }
        if (0x0200_0000..=0x021F_FFFF).contains(&a) {
            let off = 0x10_0000 + (a - 0x0200_0000);
            if off + 1 < self.prog_rom.len() {
                return u16::from_be_bytes([self.prog_rom[off], self.prog_rom[off + 1]]);
            }
            return 0;
        }
        if (0x0300_0000..=0x0300_37FF).contains(&a) {
            let off = a - 0x0300_0000;
            return u16::from_be_bytes([self.spriteram[off], self.spriteram[off + 1]]);
        }
        let w = self.read_u32(addr & !3, at);
        if (a & 2) == 0 { (w >> 16) as u16 } else { w as u16 }
    }

    #[inline(always)]
    fn read_u8(&mut self, addr: u32, _at: u64) -> u8 {
        let a = (addr & 0x1FFF_FFFF) as usize;
        if a < 0x10_0000 {
            return self.prog_rom.get(a).copied().unwrap_or(0);
        }
        if (0x0600_0000..=0x060F_FFFF).contains(&a) {
            return self.main_ram[a & 0xF_FFFF];
        }
        if (0x0200_0000..=0x021F_FFFF).contains(&a) {
            return self.prog_rom.get(0x10_0000 + (a - 0x0200_0000)).copied().unwrap_or(0);
        }
        if (0x0300_0000..=0x0300_37FF).contains(&a) {
            return self.spriteram[a - 0x0300_0000];
        }
        if (0x0300_6000..=0x0300_7FFF).contains(&a) {
            let off = (self.gfx_bank << 13) | ((a - 0x0300_6000) & 0x1FFF);
            return self.gfx_rom.get(off).copied().unwrap_or(0);
        }
        if (0x0500_0000..=0x0500_0007).contains(&a) {
            let mem = Ps4YmfMem {
                rom: &self.ymf_rom,
                banks: self.ymf_banks,
                max_bank: self.ymf_max_bank,
            };
            return self.ymf.read_port_mem((a & 7) as u8, &mem);
        }
        let w = match a & !3 {
            0x0300_3FE0 => self.read_jp4(),
            0x0300_3FE4 => 0,
            0x0300_3FE8..=0x0300_3FEC => self.vidregs[(a - 0x0300_3FE4) >> 2],
            0x0300_4000..=0x0300_5FFC => self.paletteram[(a - 0x0300_4000) >> 2],
            0x0580_0000 => self.read_p1_p2(),
            0x0580_0004 => self.read_p3_p4(),
            _ => 0,
        };
        let shift = (3 - (a & 3)) * 8;
        ((w >> shift) & 0xFF) as u8
    }

    #[inline(always)]
    fn write_u32(&mut self, addr: u32, val: u32, _at: u64) {
        let a = (addr & 0x1FFF_FFFF) as usize;
        if (0x0600_0000..=0x060F_FFFF).contains(&a) {
            let off = a & 0xF_FFFC;
            self.main_ram[off..off + 4].copy_from_slice(&val.to_be_bytes());
            return;
        }
        if (0x0300_0000..=0x0300_37FF).contains(&a) {
            let off = (a - 0x0300_0000) & !3;
            self.spriteram[off..off + 4].copy_from_slice(&val.to_be_bytes());
            return;
        }
        match a & !3 {
            0x0300_3FE0 => {
                let b = ((val >> 16) & 0xFF) as u8;
                self.eeprom.wire((b & 0x80) != 0, (b & 0x40) != 0, (b & 0x20) != 0);
            }
            0x0300_3FE4..=0x0300_3FEC => {
                self.write_vidreg_u32((a - 0x0300_3FE4) >> 2, val, 0xFFFF_FFFF);
            }
            0x0300_3FF0 => {
                let brt = (val & 0xFF) as u8;
                if self.screen_brt[0] != brt {
                    self.screen_brt[0] = brt;
                    self.palette_dirty = true;
                }
            }
            0x0300_3FF4 => {
                self.bgpen[0] = val;
                self.bg_rgba[0] = [
                    ((val >> 24) & 0xFF) as u8,
                    ((val >> 16) & 0xFF) as u8,
                    ((val >> 8) & 0xFF) as u8,
                    0xFF,
                ];
            }
            0x0300_3FF8 => {
                self.screen_brt[1] = (val & 0xFF) as u8;
            }
            0x0300_3FFC => {
                self.bgpen[1] = val;
            }
            0x0300_4000..=0x0300_5FFC => {
                self.write_paletteram_u32((a - 0x0300_4000) >> 2, val, 0xFFFF_FFFF);
            }
            0x0580_0008 => {
                self.write_ymf_bank((val >> 16) as u16, 0xFFFF);
                self.io_select = ((val >> 8) & 0xFF) as u8;
            }
            _ => {
                let bytes = val.to_be_bytes();
                for (i, &b) in bytes.iter().enumerate() {
                    self.write_u8(addr.wrapping_add(i as u32), b, _at);
                }
            }
        }
    }

    #[inline(always)]
    fn write_u16(&mut self, addr: u32, val: u16, at: u64) {
        let a = (addr & 0x1FFF_FFFF) as usize;
        if (0x0600_0000..=0x060F_FFFF).contains(&a) {
            let off = a & 0xF_FFFE;
            self.main_ram[off..off + 2].copy_from_slice(&val.to_be_bytes());
            return;
        }
        if (0x0300_0000..=0x0300_37FF).contains(&a) {
            let off = a - 0x0300_0000;
            self.spriteram[off..off + 2].copy_from_slice(&val.to_be_bytes());
            return;
        }
        if a == 0x0580_0008 {
            self.write_ymf_bank(val, 0xFFFF);
            return;
        }
        if (0x0300_4000..=0x0300_5FFF).contains(&a) {
            let idx = (a - 0x0300_4000) >> 2;
            let (shifted, mask) = if (a & 2) == 0 {
                (u32::from(val) << 16, 0xFFFF_0000)
            } else {
                (u32::from(val), 0x0000_FFFF)
            };
            self.write_paletteram_u32(idx, shifted, mask);
            return;
        }
        if (0x0300_3FE4..=0x0300_3FEF).contains(&a) {
            let idx = (a - 0x0300_3FE4) >> 2;
            let (shifted, mask) = if (a & 2) == 0 {
                (u32::from(val) << 16, 0xFFFF_0000)
            } else {
                (u32::from(val), 0x0000_FFFF)
            };
            self.write_vidreg_u32(idx, shifted, mask);
            return;
        }
        let [hi, lo] = val.to_be_bytes();
        self.write_u8(addr, hi, at);
        self.write_u8(addr.wrapping_add(1), lo, at);
    }

    #[inline(always)]
    fn write_u8(&mut self, addr: u32, val: u8, _at: u64) {
        let a = (addr & 0x1FFF_FFFF) as usize;
        if (0x0600_0000..=0x060F_FFFF).contains(&a) {
            self.main_ram[a & 0xF_FFFF] = val;
            return;
        }
        if (0x0300_0000..=0x0300_37FF).contains(&a) {
            self.spriteram[a - 0x0300_0000] = val;
            return;
        }
        if (0x0500_0000..=0x0500_0007).contains(&a) {
            let mut mem = Ps4YmfMem {
                rom: &self.ymf_rom,
                banks: self.ymf_banks,
                max_bank: self.ymf_max_bank,
            };
            self.ymf.write_port_mem((a & 7) as u8, val, &mut mem);
            return;
        }
        match a {
            0x0300_3FE1 => {
                self.eeprom.wire((val & 0x80) != 0, (val & 0x40) != 0, (val & 0x20) != 0);
            }
            0x0300_3FE4..=0x0300_3FEF => {
                let idx = (a - 0x0300_3FE4) >> 2;
                let shift = (3 - (a & 3)) * 8;
                self.write_vidreg_u32(idx, u32::from(val) << shift, 0xFFu32 << shift);
            }
            0x0300_3FF3 => {
                if self.screen_brt[0] != val {
                    self.screen_brt[0] = val;
                    self.palette_dirty = true;
                }
            }
            0x0300_3FF4..=0x0300_3FF7 => {
                let shift = (3 - (a & 3)) * 8;
                let mask = 0xFFu32 << shift;
                self.bgpen[0] = (self.bgpen[0] & !mask) | (u32::from(val) << shift);
                self.bg_rgba[0] = [
                    ((self.bgpen[0] >> 24) & 0xFF) as u8,
                    ((self.bgpen[0] >> 16) & 0xFF) as u8,
                    ((self.bgpen[0] >> 8) & 0xFF) as u8,
                    0xFF,
                ];
            }
            0x0300_3FFB => {
                self.screen_brt[1] = val;
            }
            0x0300_3FFC..=0x0300_3FFF => {
                let shift = (3 - (a & 3)) * 8;
                let mask = 0xFFu32 << shift;
                self.bgpen[1] = (self.bgpen[1] & !mask) | (u32::from(val) << shift);
            }
            0x0300_4000..=0x0300_5FFF => {
                let idx = (a - 0x0300_4000) >> 2;
                let shift = (3 - (a & 3)) * 8;
                self.write_paletteram_u32(idx, u32::from(val) << shift, 0xFFu32 << shift);
            }
            0x0580_0008 => self.write_ymf_bank(u16::from(val) << 8, 0xFF00),
            0x0580_0009 => self.write_ymf_bank(u16::from(val), 0x00FF),
            0x0580_000A => self.io_select = val,
            _ => {}
        }
    }

    #[inline(always)]
    fn irq_level(&self) -> u8 {
        if self.ymf.irq() {
            12
        } else if self.vbl_irq {
            4
        } else {
            0
        }
    }

    #[inline]
    fn ack_irq(&mut self, level: u8, _vector: u8, _at: u64) {
        if level == 4 {
            self.vbl_irq = false;
        }
    }
}

/// Complete Psikyo PS4 (PS6807) arcade board driver.
pub struct Psikyo4Driver {
    desc: &'static RomSetDesc,
    cpu: Sh2,
    hw: Ps4Hardware,
    fb: Vec<u8>,
    mixer: AudioMixer,
    ymf_buf: Vec<i16>,
    ymf_frac: u64,
    out_frac: u64,
    frame_count: u64,
}

impl Psikyo4Driver {
    /// Creates a new Psikyo PS4 board driver instance from `rom_set`.
    ///
    /// # Errors
    /// Returns an error if required ROM regions (`maincpu`, `gfx1`, `ymf`) are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let hw = Ps4Hardware::new(rom_set, *config)?;
        let fb_len = PS4_WIDTH * (hw.meta.screen_height as usize) * 4;
        let mut drv = Self {
            desc: rom_set.desc,
            cpu: Sh2::new(),
            hw,
            fb: vec![0u8; fb_len],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ymf_buf: Vec::with_capacity(1600),
            ymf_frac: 0,
            out_frac: 0,
            frame_count: 0,
        };
        drv.cpu.reset(&mut drv.hw);
        Ok(drv)
    }

    fn effective_cpu_clock(&self) -> u64 {
        let pct = u64::from(self.hw.config.cpu_speed_percent.clamp(25, 400));
        (PS4_CLOCK_HZ * pct) / 100
    }
}

impl ArcadeDriver for Psikyo4Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "SH7604 @ 28.64 MHz, YMF278B (OPL4), PS6807 8bpp Sprites ({}x{} @ 60 Hz)",
            PS4_WIDTH, self.hw.meta.screen_height
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.cpu.set_idle_skip(self.hw.config.cpu != CpuMode::Plain);
        self.hw.input = *input;
        let cpu_clock = self.effective_cpu_clock();
        let (frame_start, frame_end) = frame::bounds_rate(self.cpu.cycles(), cpu_clock, 60, 1);

        // VBLANK IRQ at start of every frame after power-on (Rules 1-3).
        if frame_start >= 0 {
            self.hw.vbl_irq = true;
        }

        // Run CPU and step YMF278B in 16 slices per frame so OPL4 timer IRQs fire promptly.
        let ymf_samples = frame_audio_samples(
            PS4_CLOCK_HZ,
            u64::from(YMF_CLOCKS_PER_SAMPLE),
            60,
            1,
            &mut self.ymf_frac,
        );
        self.ymf_buf.clear();
        if render_audio {
            self.ymf_buf.reserve(ymf_samples);
        }

        const SLICES: usize = 16;
        let start_cyc = self.cpu.cycles();
        let span_cyc = frame_end.saturating_sub(start_cyc);
        let mut produced = 0usize;

        for s in 1..=SLICES {
            let target_cyc = if s == SLICES {
                frame_end
            } else {
                start_cyc + (span_cyc * s as u64) / SLICES as u64
            };
            self.cpu.run(&mut self.hw, target_cyc);

            let target_samples = (ymf_samples * s) / SLICES;
            let count = target_samples.saturating_sub(produced);
            produced = target_samples;

            let mem = Ps4YmfMem {
                rom: &self.hw.ymf_rom,
                banks: self.hw.ymf_banks,
                max_bank: self.hw.ymf_max_bank,
            };
            for _ in 0..count {
                let (l, r) = self.hw.ymf.step_sample(&mem);
                if render_audio {
                    // Dual-screen PS4 cabinets route Screen 1 and Screen 2 to separate mono
                    // speakers (one per YMF278B channel). Sum to mono for single-screen playback
                    // so Screen 1 audio is balanced on both stereo ears.
                    let mono = (i32::from(l) + i32::from(r))
                        .clamp(i32::from(i16::MIN), i32::from(i16::MAX))
                        as i16;
                    self.ymf_buf.push(mono);
                }
            }
        }

        let out_frames =
            frame_audio_samples(u64::from(DEFAULT_SAMPLE_RATE), 1, 60, 1, &mut self.out_frac);
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.ymf_buf, 181);
        }
        self.mixer.finish_frame(false);

        if render_video {
            self.hw.render_primary_screen(&mut self.fb);
        }
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.hw.reset_volatile();
        self.cpu = Sh2::new();
        self.cpu.reset(&mut self.hw);
        self.mixer.reset();
        self.ymf_frac = 0;
        self.out_frac = 0;
        self.frame_count = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: PS4_WIDTH as u32, height: self.hw.meta.screen_height, rgba: &self.fb }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PS4\0", 1, |io, _ver| {
            self.cpu.state(io);
            io.bytes(&mut self.hw.main_ram);
            io.bytes(&mut self.hw.spriteram);
            for p in &mut self.hw.paletteram {
                p.state(io);
            }
            for r in &mut self.hw.vidregs {
                r.state(io);
            }
            for b in &mut self.hw.bgpen {
                b.state(io);
            }
            for b in &mut self.hw.screen_brt {
                b.state(io);
            }
            let mut gfx_bank = self.hw.gfx_bank as u32;
            gfx_bank.state(io);
            if io.loading() {
                self.hw.gfx_bank = (gfx_bank as usize).min(self.hw.gfx_max_bank.saturating_sub(1));
            }
            io.bytes(&mut self.hw.ymf_banks);
            self.hw.io_select.state(io);
            self.hw.vbl_irq.state(io);
            self.hw.eeprom.state(io);
            self.hw.ymf.state(io);
            self.ymf_frac.state(io);
            self.out_frac.state(io);
            self.frame_count.state(io);
            self.mixer.state(io);
            if io.loading() {
                self.hw.palette_dirty = true;
                self.hw.rebuild_palette();
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.hw.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.hw.eeprom.load(data);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.main_ram)
    }
}

/// Factory function registered in `sh2_arcade::drivers()`.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Psikyo4Driver::new(rom_set, config)?))
}
