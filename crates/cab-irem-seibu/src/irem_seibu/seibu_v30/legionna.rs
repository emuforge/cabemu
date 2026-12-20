//! Seibu Kaihatsu / TAD / Banpresto 68000 + COP arcade board driver (`legionna.cpp`).
//!
//! Supported board families (22 sets):
//! - `legionna` (`legionna`, `legionnau`, `legionnaj`): M68000 @ 10 MHz, Z80 + YM3812 + OKI6295, 256x224
//! - `heatbrl` (`heatbrl`, `heatbrl2`, `heatbrl3`, `heatbrlo`, `heatbrlu`, `heatbrle`): M68000 @ 10 MHz, split mid ROM, 256x256
//! - `godzilla`: M68000 @ 10 MHz, Z80 + YM2151 + banked OKI6295, 320x224 @ ~61 Hz
//! - `grainbow` (`grainbow`, `grainbowk`): M68000 @ 10 MHz, Z80 + YM2151 + OKI6295, 320x224
//! - `denjinmk` (`denjinmk`, `denjinmka`): M68000 @ 10 MHz, Z80 + YM2151 + OKI6295, split mid ROM, 320x256 @ 56 Hz
//! - `cupsoc` / `cupsocs` (`cupsoc`, `cupsoca`, `cupsocb`, `cupsocs`, `cupsocs2`, `olysoc92`, `olysoc92a`, `olysoc92b`):
//!   M68000 @ 10 MHz, Z80 + YM3812 + OKI6295, 320x240
//!
//! Reference: MAME `seibu/legionna.cpp`, `seibu/legionna_v.cpp`, `seibu/seibucop.cpp`,
//! `seibu/sei021x_sei0220_spr.cpp` (BSD-3-Clause / LGPL-2.1+).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};

use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

use super::legionna_roms::ROM_SETS;
use super::seibu_cop::{CopHost, SeibuCop};
use super::seibu_crtc::SeibuCrtc;
use super::seibu_sound::{SeibuFmKind, SeibuSound, SeibuSoundConfig};
use super::sprites::{
    GfxSheet, decode_legionna_chars, decode_legionna_tiles, descramble_legionnaire_fore,
    draw_sei0211_sprites, xbgr555_to_rgba,
};

const M68K_CLOCK_HZ: u32 = 10_000_000; // 20 MHz / 2
const Z80_CLOCK_HZ: u32 = 3_579_545; // 14.318180 MHz / 4
const OKI_CLOCK_HZ: u32 = 1_000_000; // 20 MHz / 20
const SLICES_PER_FRAME: usize = 64;

/// Machine configuration sub-variant for `legionna.cpp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LegionnaVariant {
    Legionna,
    Heatbrl,
    Godzilla,
    Denjinmk,
    Grainbow,
    Cupsoc,
    Cupsocs,
}

impl LegionnaVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "legionna" | "legionnau" | "legionnaj" => Self::Legionna,
            "heatbrl" | "heatbrl2" | "heatbrl3" | "heatbrlo" | "heatbrlu" | "heatbrle" => {
                Self::Heatbrl
            }
            "godzilla" => Self::Godzilla,
            "denjinmk" | "denjinmka" => Self::Denjinmk,
            "grainbow" | "grainbowk" => Self::Grainbow,
            "cupsocs" | "cupsocs2" => Self::Cupsocs,
            _ => Self::Cupsoc,
        }
    }

    fn has_split_mid(self) -> bool {
        matches!(self, Self::Heatbrl | Self::Denjinmk)
    }

    fn fm_kind(self) -> SeibuFmKind {
        match self {
            Self::Legionna | Self::Heatbrl | Self::Cupsoc | Self::Cupsocs => SeibuFmKind::Ym3812,
            Self::Godzilla | Self::Denjinmk | Self::Grainbow => SeibuFmKind::Ym2151,
        }
    }

    fn vis_origin(self) -> (i32, i32) {
        match self {
            Self::Legionna => (0, 16),
            Self::Heatbrl | Self::Godzilla | Self::Denjinmk => (0, 0),
            Self::Grainbow => (16, 16),
            Self::Cupsoc | Self::Cupsocs => (0, 8),
        }
    }

    fn sprite_offset(self) -> (i32, i32) {
        match self {
            Self::Grainbow => (16, 16),
            _ => (0, 0),
        }
    }

    fn spriteram_range(self) -> (usize, usize) {
        match self {
            Self::Legionna | Self::Godzilla | Self::Denjinmk => (0x05000, 0x1000),
            Self::Heatbrl => (0x03000, 0x1000),
            Self::Grainbow => (0x07000, 0x1000),
            Self::Cupsoc | Self::Cupsocs => (0x07000, 0x0800),
        }
    }

    fn sprite_pri_masks(self) -> [u16; 4] {
        match self {
            Self::Legionna => [0x0000, 0xFFF0, 0xFFFC, 0xFFFE],
            Self::Heatbrl | Self::Godzilla => [0xFFF0, 0xFFFC, 0xFFFE, 0xFFFF],
            Self::Denjinmk | Self::Grainbow | Self::Cupsoc | Self::Cupsocs => {
                [0xFFF0, 0xFFFC, 0xFFFE, 0x0000]
            }
        }
    }
}

/// Video state and tilemap/sprite renderer for `legionna` hardware.
struct LegionnaVideo {
    variant: LegionnaVariant,
    width: usize,
    height: usize,
    vis_x0: i32,
    vis_y0: i32,

    back_data: Vec<u16>, // 0x400 words
    fore_data: Vec<u16>, // 0x400 words
    mid_data: Vec<u16>,  // 0x400 words
    text_data: Vec<u16>, // 0x800 words
    pal_data: Vec<u16>,  // 0x800 words
    palette_rgba: Vec<[u8; 4]>,

    back_gfx_bank: u32,
    mid_gfx_bank: u32,
    fore_gfx_bank: u32,
    text_scrolldy: i32,
    layer_config: [u16; 4],

    crtc: SeibuCrtc,

    char_gfx: GfxSheet,
    back_gfx: GfxSheet,
    mid_gfx: Option<GfxSheet>,
    fore_gfx: GfxSheet,
    sprite_gfx: GfxSheet,

    primap: Vec<u8>,
}

impl LegionnaVideo {
    #[allow(clippy::too_many_arguments)]
    fn new(
        variant: LegionnaVariant,
        width: usize,
        height: usize,
        char_gfx: GfxSheet,
        back_gfx: GfxSheet,
        mid_gfx: Option<GfxSheet>,
        fore_gfx: GfxSheet,
        sprite_gfx: GfxSheet,
    ) -> Self {
        let (vis_x0, vis_y0) = variant.vis_origin();
        Self {
            variant,
            width,
            height,
            vis_x0,
            vis_y0,
            back_data: vec![0; 0x400],
            fore_data: vec![0; 0x400],
            mid_data: vec![0; 0x400],
            text_data: vec![0; 0x800],
            pal_data: vec![0; 0x800],
            palette_rgba: vec![[0, 0, 0, 0xFF]; 0x800],
            back_gfx_bank: 0,
            mid_gfx_bank: 0,
            fore_gfx_bank: 0,
            text_scrolldy: 0,
            layer_config: [0; 4],
            crtc: SeibuCrtc::new(),
            char_gfx,
            back_gfx,
            mid_gfx,
            fore_gfx,
            sprite_gfx,
            primap: vec![0; width * height],
        }
    }

    fn reset(&mut self) {
        self.back_data.fill(0);
        self.fore_data.fill(0);
        self.mid_data.fill(0);
        self.text_data.fill(0);
        self.pal_data.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.back_gfx_bank = 0;
        self.mid_gfx_bank = 0;
        self.fore_gfx_bank = 0;
        self.text_scrolldy = 0;
        self.layer_config = [0; 4];
        self.crtc.reset();
    }

    fn rebuild_palette(&mut self) {
        for (i, &val) in self.pal_data.iter().enumerate() {
            self.palette_rgba[i] = xbgr555_to_rgba(val);
        }
    }

    #[inline]
    fn videowrite_cb_w(&mut self, word_off: usize, data: u16) {
        if word_off < 0x400 {
            self.back_data[word_off] = data;
        } else if word_off < 0x800 {
            self.fore_data[word_off - 0x400] = data;
        } else if word_off < 0xC00 {
            self.mid_data[word_off - 0x800] = data;
        } else if word_off < 0x1400 {
            self.text_data[word_off - 0xC00] = data;
        }
    }

    #[inline]
    fn paletteram_w(&mut self, word_off: usize, data: u16) {
        if word_off < self.pal_data.len() {
            self.pal_data[word_off] = data;
            self.palette_rgba[word_off] = xbgr555_to_rgba(data);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_16x16_layer(
        &mut self,
        rgba: &mut [u8],
        vram: &[u16],
        use_mid_sheet: bool,
        use_fore_sheet: bool,
        code_or: usize,
        color_base: usize,
        color_or: usize,
        scroll_x: i32,
        scroll_y: i32,
        prio_val: u8,
    ) {
        let gfx = if use_mid_sheet {
            self.mid_gfx.as_ref().unwrap_or(&self.back_gfx)
        } else if use_fore_sheet {
            &self.fore_gfx
        } else {
            &self.back_gfx
        };
        if gfx.count == 0 {
            return;
        }
        let flip = (self.crtc.reg_1a & 1) != 0;
        let w = self.width;
        let h = self.height;

        for sy in 0..h {
            let screen_y = if flip { (h - 1 - sy) as i32 } else { sy as i32 } + self.vis_y0;
            let ty = (screen_y + scroll_y) & 0x1FF;
            let tile_y = (ty >> 4) as usize;
            let py = (ty & 15) as usize;
            let row_off = tile_y * 32;
            let dst_row = sy * w;

            for sx in 0..w {
                let screen_x = if flip { (w - 1 - sx) as i32 } else { sx as i32 } + self.vis_x0;
                let tx = (screen_x + scroll_x) & 0x1FF;
                let tile_x = (tx >> 4) as usize;
                let px = (tx & 15) as usize;

                let entry = vram[row_off + tile_x];
                let code = usize::from(entry & 0x0FFF) | code_or;
                let color = (usize::from(entry >> 12) | color_or) * 16 + color_base;
                let tile = gfx.tile(code);
                let pen = tile[py * 16 + px];
                if pen == 15 {
                    continue;
                }
                let p = dst_row + sx;
                let c = self.palette_rgba[(color + usize::from(pen)) % self.palette_rgba.len()];
                rgba[p * 4..p * 4 + 4].copy_from_slice(&c);
                self.primap[p] |= prio_val;
            }
        }
    }

    fn draw_text_layer(&mut self, rgba: &mut [u8], prio_val: u8) {
        if self.char_gfx.count == 0 {
            return;
        }
        let flip = (self.crtc.reg_1a & 1) != 0;
        let trans_pen: u8 = if self.variant == LegionnaVariant::Denjinmk { 7 } else { 15 };
        let w = self.width;
        let h = self.height;

        for sy in 0..h {
            let screen_y = if flip { (h - 1 - sy) as i32 } else { sy as i32 } + self.vis_y0;
            let ty = (screen_y - self.text_scrolldy) & 0xFF;
            let tile_y = (ty >> 3) as usize;
            let py = (ty & 7) as usize;
            let row_off = tile_y * 64;
            let dst_row = sy * w;

            for sx in 0..w {
                let screen_x = if flip { (w - 1 - sx) as i32 } else { sx as i32 } + self.vis_x0;
                let tx = screen_x & 0x1FF;
                let tile_x = (tx >> 3) as usize;
                let px = (tx & 7) as usize;

                let entry = self.text_data[row_off + tile_x];
                let code = usize::from(entry & 0x0FFF);
                let color = 48 * 16 + usize::from(entry >> 12) * 16;
                let tile = self.char_gfx.tile(code);
                let pen = tile[py * 8 + px];
                if pen == trans_pen {
                    continue;
                }
                let p = dst_row + sx;
                let c = self.palette_rgba[(color + usize::from(pen)) % self.palette_rgba.len()];
                rgba[p * 4..p * 4 + 4].copy_from_slice(&c);
                self.primap[p] |= prio_val;
            }
        }
    }

    fn render(&mut self, rgba: &mut [u8], spriteram_be: &[u8]) {
        self.primap.fill(0);

        let bg_color = match self.variant {
            LegionnaVariant::Godzilla | LegionnaVariant::Denjinmk => {
                self.palette_rgba[0xFF % self.palette_rgba.len()]
            }
            _ => [0, 0, 0, 0xFF],
        };
        for px in rgba.as_chunks_mut::<4>().0 {
            px.copy_from_slice(&bg_color);
        }

        let dis = self.crtc.layer_en;
        let bg_sx = i32::from(self.crtc.scroll[0] as i16);
        let bg_sy = i32::from(self.crtc.scroll[1] as i16);
        let mid_sx = i32::from(self.crtc.scroll[2] as i16);
        let mid_sy = i32::from(self.crtc.scroll[3] as i16);
        let fg_sx = i32::from(self.crtc.scroll[4] as i16);
        let fg_sy = i32::from(self.crtc.scroll[5] as i16);

        let split_mid = self.variant.has_split_mid();
        let mid_code_or = if split_mid { self.mid_gfx_bank as usize } else { 0x1000 };
        let mid_color_base = if split_mid { 16 * 16 } else { 0 };
        let mid_color_or = if split_mid { 0 } else { 0x10 };

        let back_vram = self.back_data.clone();
        let mid_vram = self.mid_data.clone();
        let fore_vram = self.fore_data.clone();
        let back_bank = self.back_gfx_bank as usize;
        let fore_bank = self.fore_gfx_bank as usize;

        match self.variant {
            LegionnaVariant::Legionna => {
                if (dis & 0x01) == 0 {
                    self.draw_16x16_layer(
                        rgba,
                        &mid_vram,
                        false,
                        false,
                        mid_code_or,
                        mid_color_base,
                        mid_color_or,
                        mid_sx,
                        mid_sy,
                        0,
                    );
                }
                if (dis & 0x02) == 0 {
                    self.draw_16x16_layer(
                        rgba, &back_vram, false, false, back_bank, 0, 0, bg_sx, bg_sy, 1,
                    );
                }
                if (dis & 0x04) == 0 {
                    self.draw_16x16_layer(
                        rgba,
                        &fore_vram,
                        false,
                        true,
                        fore_bank,
                        32 * 16,
                        0,
                        fg_sx,
                        fg_sy,
                        2,
                    );
                }
                if (dis & 0x08) == 0 {
                    self.draw_text_layer(rgba, 4);
                }
            }
            LegionnaVariant::Heatbrl => {
                if (dis & 0x04) == 0 {
                    self.draw_16x16_layer(
                        rgba,
                        &fore_vram,
                        false,
                        true,
                        fore_bank,
                        32 * 16,
                        0,
                        fg_sx,
                        fg_sy,
                        0,
                    );
                }
                if (dis & 0x02) == 0 {
                    self.draw_16x16_layer(
                        rgba,
                        &mid_vram,
                        true,
                        false,
                        mid_code_or,
                        mid_color_base,
                        mid_color_or,
                        mid_sx,
                        mid_sy,
                        1,
                    );
                }
                if (dis & 0x01) == 0 {
                    self.draw_16x16_layer(
                        rgba, &back_vram, false, false, back_bank, 0, 0, bg_sx, bg_sy, 2,
                    );
                }
                if (dis & 0x08) == 0 {
                    self.draw_text_layer(rgba, 4);
                }
            }
            LegionnaVariant::Godzilla
            | LegionnaVariant::Denjinmk
            | LegionnaVariant::Grainbow
            | LegionnaVariant::Cupsoc
            | LegionnaVariant::Cupsocs => {
                if (dis & 0x01) == 0 {
                    self.draw_16x16_layer(
                        rgba, &back_vram, false, false, back_bank, 0, 0, bg_sx, bg_sy, 0,
                    );
                }
                if (dis & 0x02) == 0 {
                    self.draw_16x16_layer(
                        rgba,
                        &mid_vram,
                        split_mid,
                        false,
                        mid_code_or,
                        mid_color_base,
                        mid_color_or,
                        mid_sx,
                        mid_sy,
                        1,
                    );
                }
                if (dis & 0x04) == 0 {
                    self.draw_16x16_layer(
                        rgba,
                        &fore_vram,
                        false,
                        true,
                        fore_bank,
                        32 * 16,
                        0,
                        fg_sx,
                        fg_sy,
                        2,
                    );
                }
                if (dis & 0x08) == 0 {
                    self.draw_text_layer(rgba, 4);
                }
            }
        }

        if (dis & 0x10) == 0 {
            let mut spr_words = Vec::with_capacity(spriteram_be.len() / 2);
            for pair in spriteram_be.as_chunks::<2>().0 {
                spr_words.push(u16::from_be_bytes([pair[0], pair[1]]));
            }
            let (ox, oy) = self.variant.sprite_offset();
            let grainbow_pri = self.variant == LegionnaVariant::Grainbow;
            let godzilla_bank =
                matches!(self.variant, LegionnaVariant::Godzilla | LegionnaVariant::Denjinmk);
            draw_sei0211_sprites(
                rgba,
                &mut self.primap,
                self.width,
                self.height,
                self.vis_x0,
                self.vis_y0,
                ox,
                oy,
                &spr_words,
                &self.sprite_gfx,
                &self.palette_rgba,
                64 * 16,
                self.variant.sprite_pri_masks(),
                grainbow_pri,
                godzilla_bank,
            );
        }
    }
}

impl Stateful for LegionnaVideo {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"LGVD", 1, |io, _| {
            self.back_data.state(io);
            self.fore_data.state(io);
            self.mid_data.state(io);
            self.text_data.state(io);
            self.pal_data.state(io);
            self.back_gfx_bank.state(io);
            self.mid_gfx_bank.state(io);
            self.fore_gfx_bank.state(io);
            self.text_scrolldy.state(io);
            self.layer_config.state(io);
            self.crtc.state(io);
        });
        if io.loading() {
            self.rebuild_palette();
        }
    }
}

/// Core hardware state owned by [`LegionnaDriver`], excluding `M68kCpu` and `SeibuCop` during borrows.
struct LegionnaCore {
    variant: LegionnaVariant,
    main_rom: Vec<u8>,
    ram: Vec<u8>, // 0x20000 bytes mapping 0x100000..=0x11FFFF (I/O holes overlaid at 0x100400..=0x1007FF)
    sound: SeibuSound,
    video: LegionnaVideo,

    dsw1: u16,
    dsw2: u16,
    players12: u16,
    players34: u16,
    system_port: u16,

    irq4_asserted: bool,
    cpu_cycles: u64,
}

impl LegionnaCore {
    #[inline]
    fn read_mem_u8(&self, addr: u32) -> u8 {
        let a = addr & 0xFF_FFFF;
        if a < 0x100000 {
            self.main_rom.get(a as usize).copied().unwrap_or(0xFF)
        } else if (0x100000..0x120000).contains(&a) {
            self.ram[(a - 0x100000) as usize]
        } else {
            0xFF
        }
    }

    #[inline]
    fn write_mem_u8(&mut self, addr: u32, val: u8) {
        let a = addr & 0xFF_FFFF;
        if (0x100000..0x120000).contains(&a) {
            let mut off = (a - 0x100000) as usize;
            if self.variant == LegionnaVariant::Denjinmk && (0x04000..0x05000).contains(&off) {
                off ^= 2;
            }
            self.ram[off] = val;
        }
    }

    #[inline]
    fn read_mem_u16(&self, addr: u32) -> u16 {
        let a = addr & 0xFF_FFFE;
        let hi = self.read_mem_u8(a);
        let lo = self.read_mem_u8(a + 1);
        u16::from_be_bytes([hi, lo])
    }

    #[inline]
    fn write_mem_u16(&mut self, addr: u32, val: u16) {
        let a = addr & 0xFF_FFFE;
        let [hi, lo] = val.to_be_bytes();
        self.write_mem_u8(a, hi);
        self.write_mem_u8(a + 1, lo);
    }

    fn read_crtc_word(&self, word_off: usize) -> u16 {
        let idx = if self.variant == LegionnaVariant::Cupsocs { word_off ^ 0x20 } else { word_off };
        self.video.crtc.read_word(idx)
    }

    fn write_crtc_word(&mut self, word_off: usize, data: u16, mask: u16) {
        let idx = if self.variant == LegionnaVariant::Cupsocs { word_off ^ 0x20 } else { word_off };
        self.video.crtc.write_word(idx, data, mask);
        if self.variant == LegionnaVariant::Godzilla && (idx & 0x3F) == 0x1D {
            self.video.text_scrolldy = 0x1EF - i32::from(self.video.crtc.scroll_base[7]);
        }
    }

    fn read_sound_reg(&mut self, byte_off: u32) -> u8 {
        if self.variant == LegionnaVariant::Denjinmk && (byte_off >> 1) == 10 {
            // Routine at 0x5FDC spins until bit 0 of $100714 becomes 1.
            return 1;
        }
        self.sound.main_read(((byte_off >> 2) & 7) as usize)
    }

    fn write_sound_reg(&mut self, byte_off: u32, val: u8) {
        self.sound.main_write(((byte_off >> 2) & 7) as usize, val);
    }
}

impl CopHost for LegionnaCore {
    fn is_big_endian(&self) -> bool {
        true
    }

    fn total_cycles(&self) -> u64 {
        self.cpu_cycles
    }

    fn read_u8(&mut self, addr: u32) -> u8 {
        self.read_mem_u8(addr)
    }

    fn read_u16(&mut self, addr: u32) -> u16 {
        self.read_mem_u16(addr)
    }

    fn read_u32(&mut self, addr: u32) -> u32 {
        let a = addr & 0xFF_FFFE;
        let hi = u32::from(self.read_mem_u16(a));
        let lo = u32::from(self.read_mem_u16(a.wrapping_add(2)));
        (hi << 16) | lo
    }

    fn write_u8(&mut self, addr: u32, val: u8) {
        self.write_mem_u8(addr, val);
    }

    fn write_u16(&mut self, addr: u32, val: u16) {
        self.write_mem_u16(addr, val);
    }

    fn write_u32(&mut self, addr: u32, val: u32) {
        let a = addr & 0xFF_FFFE;
        self.write_mem_u16(a, (val >> 16) as u16);
        self.write_mem_u16(a.wrapping_add(2), val as u16);
    }

    fn videoram_out(&mut self, word_off: usize, val: u16) {
        self.video.videowrite_cb_w(word_off, val);
    }

    fn paletteram_out(&mut self, word_off: usize, val: u16) {
        self.video.paletteram_w(word_off, val);
    }
}

/// Temporary M68000 bus adapter pairing [`LegionnaCore`] and [`SeibuCop`].
struct LegionnaBus<'a> {
    core: &'a mut LegionnaCore,
    cop: &'a mut SeibuCop,
}

impl LegionnaBus<'_> {
    fn read_io_word(&mut self, addr: u32) -> u16 {
        let variant = self.core.variant;
        match addr {
            // COP registers
            0x10042C => self.cop.prng_maxvalue_r(),
            0x10047E => self.cop.dma_mode,
            0x1004A0..=0x1004AC => self.cop.reg_high_r(((addr - 0x1004A0) >> 1) as usize),
            0x1004C0..=0x1004CC => self.cop.reg_low_r(((addr - 0x1004C0) >> 1) as usize),
            0x100580 => self.cop.collision_status_r(),
            0x100582..=0x100586 => {
                self.cop.collision_status_val_r(((addr - 0x100582) >> 1) as usize)
            }
            0x100588 => self.cop.collision_status_stat_r(),
            0x100590..=0x100598 => self.cop.itoa_digits_r(((addr - 0x100590) >> 1) as usize),
            0x1005A0..=0x1005A6 => self.cop.prng_r(self.core),
            0x1005B0 => self.cop.status_r(),
            0x1005B2 => self.cop.dist_r(),
            0x1005B4 => self.cop.angle_r(),

            // CRTC
            0x100600..=0x10064E
                if !matches!(variant, LegionnaVariant::Heatbrl | LegionnaVariant::Cupsocs) =>
            {
                self.core.read_crtc_word(((addr - 0x100600) >> 1) as usize)
            }
            0x100640..=0x10068E if variant == LegionnaVariant::Heatbrl => {
                self.core.read_crtc_word(((addr - 0x100640) >> 1) as usize)
            }
            0x100600..=0x10067E if variant == LegionnaVariant::Cupsocs => {
                self.core.read_crtc_word(((addr - 0x100600) >> 1) as usize)
            }

            // Sound & Inputs
            0x100700..=0x10071E => match variant {
                LegionnaVariant::Cupsocs => match addr {
                    0x100700 => self.core.dsw1,
                    0x100704 => self.core.players12,
                    0x100708 => self.core.players34,
                    0x10070C => self.core.system_port,
                    0x10071C => self.core.dsw2,
                    _ => 0xFFFF,
                },
                LegionnaVariant::Heatbrl => 0xFFFF,
                _ => u16::from(self.core.read_sound_reg(addr - 0x100700)),
            },
            0x100740..=0x10075E => match variant {
                LegionnaVariant::Cupsocs => u16::from(self.core.read_sound_reg(addr - 0x100740)),
                _ => match addr {
                    0x100740 => self.core.dsw1,
                    0x100744 => self.core.players12,
                    0x100748 => self.core.players34,
                    0x10074C => self.core.system_port,
                    0x10075C
                        if matches!(
                            variant,
                            LegionnaVariant::Denjinmk
                                | LegionnaVariant::Grainbow
                                | LegionnaVariant::Cupsoc
                        ) =>
                    {
                        self.core.dsw2
                    }
                    _ => 0xFFFF,
                },
            },
            0x1007C0..=0x1007DE if variant == LegionnaVariant::Heatbrl => {
                u16::from(self.core.read_sound_reg(addr - 0x1007C0))
            }
            _ => 0xFFFF,
        }
    }

    fn write_io_word(&mut self, addr: u32, data: u16, mask: u16) {
        let variant = self.core.variant;
        match addr {
            // COP sprite DMA (68k grainbow)
            0x100400 => self.cop.sprite_dma_param_lo_w(data),
            0x100402 => self.cop.sprite_dma_param_hi_w(data),
            0x10040C => self.cop.sprite_dma_size_w(data),
            0x100410 => self.cop.sprite_dma_inc_w(data),
            0x100412 => self.cop.sprite_dma_src_hi_w(data),
            0x100414 => self.cop.sprite_dma_src_lo_w(data),

            0x10041C => self.cop.angle_target_w(data, mask),
            0x10041E => self.cop.angle_step_w(data, mask),

            0x100420 => self.cop.itoa_low_w(data, mask),
            0x100422 => self.cop.itoa_high_w(data, mask),
            0x100424 => self.cop.itoa_mode_w(data, mask),
            0x100428 => self.cop.dma_v1_w(data, mask),
            0x10042A => self.cop.dma_v2_w(data, mask),
            0x10042C => self.cop.prng_maxvalue_w(data, mask),

            0x100432 => self.cop.pgm_data_w(data),
            0x100434 => self.cop.pgm_addr_w(data),
            0x100436 => self.cop.hitbox_baseadr_w(data, mask),
            0x100438 => self.cop.pgm_value_w(data),
            0x10043A => self.cop.pgm_mask_w(data),
            0x10043C => self.cop.pgm_trigger_w(data),

            0x100440 => self.cop.unk_param_a_w(data, mask),
            0x100442 => self.cop.unk_param_b_w(data, mask),
            0x100444 => self.cop.scale_w(data, mask),
            0x100446 => self.cop.rom_addr_hi_w(data, mask),
            0x100448 => self.cop.rom_addr_lo_w(data, mask),
            0x10044A => self.cop.precmd_w(data, mask),

            0x100450 => self.cop.sort_ram_addr_hi_w(data),
            0x100452 => self.cop.sort_ram_addr_lo_w(data),
            0x100454 => self.cop.sort_lookup_hi_w(data),
            0x100456 => self.cop.sort_lookup_lo_w(data),
            0x100458 => self.cop.sort_param_w(data),
            0x10045A => self.cop.pal_brightness_val_w(data, mask),
            0x10045C => self.cop.pal_brightness_mode_w(data, mask),

            // Tile bank select
            0x100470 => match variant {
                LegionnaVariant::Heatbrl | LegionnaVariant::Godzilla => {
                    self.core.video.back_gfx_bank = u32::from((data & 0x4000) >> 2);
                }
                LegionnaVariant::Denjinmk => {
                    self.core.video.back_gfx_bank = u32::from((data & 0x2000) >> 1);
                    self.core.video.mid_gfx_bank = u32::from((data & 0x4000) >> 2);
                    self.core.video.fore_gfx_bank = u32::from((data & 0x8000) >> 3);
                }
                _ => {}
            },

            0x100476 => self.cop.dma_adr_rel_w(data, mask),
            0x100478 => self.cop.dma_src_w(data, mask),
            0x10047A => self.cop.dma_size_w(data, mask),
            0x10047C => self.cop.dma_dst_w(data, mask),
            0x10047E => self.cop.dma_mode_w(data, mask),

            0x100480..=0x100486 if variant == LegionnaVariant::Grainbow => {
                let idx = ((addr - 0x100480) >> 1) as usize;
                self.core.video.layer_config[idx] =
                    (self.core.video.layer_config[idx] & !mask) | (data & mask);
            }
            0x10048C => self.cop.sprite_dma_abs_y_w(data),
            0x10048E => self.cop.sprite_dma_abs_x_w(data),

            0x1004A0..=0x1004AC => {
                self.cop.reg_high_w(((addr - 0x1004A0) >> 1) as usize, data, mask);
            }
            0x1004C0..=0x1004CC => {
                self.cop.reg_low_w(((addr - 0x1004C0) >> 1) as usize, data, mask);
            }
            0x100500..=0x100504 => {
                self.cop.legacy_cmd_w(self.core, (addr - 0x100500) >> 1, data);
            }

            0x1006FC => self.cop.dma_trigger_w(self.core, data),
            0x1006FE => self.cop.sort_dma_trig_w(self.core, data),

            // CRTC
            0x100600..=0x10064E
                if !matches!(variant, LegionnaVariant::Heatbrl | LegionnaVariant::Cupsocs) =>
            {
                self.core.write_crtc_word(((addr - 0x100600) >> 1) as usize, data, mask);
            }
            0x100640..=0x10068E if variant == LegionnaVariant::Heatbrl => {
                self.core.write_crtc_word(((addr - 0x100640) >> 1) as usize, data, mask);
            }
            0x100600..=0x10067E if variant == LegionnaVariant::Cupsocs => {
                self.core.write_crtc_word(((addr - 0x100600) >> 1) as usize, data, mask);
            }

            // Sound latch writes (umask16(0x00ff) -> low byte of 16-bit word, odd 68k byte addr)
            0x100700..=0x10071E
                if !matches!(variant, LegionnaVariant::Heatbrl | LegionnaVariant::Cupsocs) =>
            {
                if (mask & 0x00FF) != 0 {
                    self.core.write_sound_reg(addr - 0x100700, data as u8);
                }
            }
            0x100740..=0x10075E if variant == LegionnaVariant::Cupsocs => {
                if (mask & 0x00FF) != 0 {
                    self.core.write_sound_reg(addr - 0x100740, data as u8);
                }
            }
            0x1007C0..=0x1007DE if variant == LegionnaVariant::Heatbrl && (mask & 0x00FF) != 0 => {
                self.core.write_sound_reg(addr - 0x1007C0, data as u8);
            }
            _ => {}
        }
    }
}

impl M68kBus for LegionnaBus<'_> {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        self.core.cpu_cycles = at;
        let a = addr & 0xFF_FFFF;
        if (0x100400..=0x1007FF).contains(&a) {
            let w = self.read_io_word(a & !1);
            if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
        } else {
            self.core.read_mem_u8(a)
        }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        self.core.cpu_cycles = at;
        let a = addr & 0xFF_FFFE;
        if (0x100400..=0x1007FE).contains(&a) {
            self.read_io_word(a)
        } else {
            self.core.read_mem_u16(a)
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        self.core.cpu_cycles = at;
        let a = addr & 0xFF_FFFF;
        if (0x100400..=0x1007FF).contains(&a) {
            let word_addr = a & !1;
            if (a & 1) == 0 {
                self.write_io_word(word_addr, u16::from(val) << 8, 0xFF00);
            } else {
                self.write_io_word(word_addr, u16::from(val), 0x00FF);
            }
        } else {
            self.core.write_mem_u8(a, val);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        self.core.cpu_cycles = at;
        let a = addr & 0xFF_FFFE;
        if (0x100400..=0x1007FE).contains(&a) {
            self.write_io_word(a, val, 0xFFFF);
        } else {
            self.core.write_mem_u16(a, val);
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.core.irq4_asserted { 4 } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.core.irq4_asserted { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.core.irq4_asserted = false;
        None
    }
}

/// Seibu 68000 + COP arcade driver (`legionna`, `heatbrl`, `godzilla`, `grainbow`, `denjinmk`, `cupsoc`).
pub struct LegionnaDriver {
    desc: &'static RomSetDesc,
    cpu: M68kCpu,
    cop: SeibuCop,
    core: LegionnaCore,
    framebuffer: Framebuffer,
    audio_mixer: AudioMixer,
    audio_frac: u64,
    config: DriverConfig,
}

impl LegionnaDriver {
    /// Constructs a new Legionnaire-family board instance from a loaded ROM set and configuration.
    pub fn new(loaded: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = loaded.desc;
        let variant = LegionnaVariant::from_shortname(desc.shortname);

        let mut main_rom = loaded.region("maincpu").ok_or("missing maincpu region")?.to_vec();
        let audio_rom = loaded.region("audiocpu").ok_or("missing audiocpu region")?;
        let oki_rom = loaded.region("oki").ok_or("missing oki region")?;
        let back_raw = loaded.region("back").ok_or("missing back region")?;
        let sprite_raw = loaded.region("sprite").ok_or("missing sprite region")?;

        // Game-specific ROM patches matching MAME init_* routines.
        let write_be_u16 = |rom: &mut [u8], byte_off: usize, val: u16| {
            if byte_off + 1 < rom.len() {
                let [hi, lo] = val.to_be_bytes();
                rom[byte_off] = hi;
                rom[byte_off + 1] = lo;
            }
        };
        match desc.shortname {
            "godzilla" => {
                write_be_u16(&mut main_rom, 0xBE0E + 0x0A, 0xB000);
                write_be_u16(&mut main_rom, 0xBE0E + 0x1A, 0xB800);
                write_be_u16(&mut main_rom, 0xBB0A + 0x0A, 0xB000);
                write_be_u16(&mut main_rom, 0xBB0A + 0x1A, 0xB800);
                write_be_u16(&mut main_rom, 0x3FFFE, 0x61BA);
            }
            "cupsocb" | "cupsocs" | "cupsocs2" => {
                write_be_u16(&mut main_rom, 0xFFFFA, 0x00FF);
            }
            "olysoc92" | "olysoc92a" | "olysoc92b" if 0xFFFFF < main_rom.len() => {
                let cur = u16::from_be_bytes([main_rom[0xFFFFE], main_rom[0xFFFFF]]);
                write_be_u16(&mut main_rom, 0xFFFFE, cur ^ 0x0003);
            }
            _ => {}
        }

        // Decode graphics sheets.
        let (char_gfx, fore_gfx) = if variant == LegionnaVariant::Legionna {
            let user1 = loaded.region("user1").ok_or("missing user1 region")?;
            let mut fore_buf = user1[..user1.len().min(0x10000)].to_vec();
            fore_buf.resize(0x10000, 0);
            descramble_legionnaire_fore(&mut fore_buf);
            let char_slice = if user1.len() >= 0x20000 { &user1[0x10000..0x20000] } else { &[] };
            (decode_legionna_chars(char_slice), decode_legionna_tiles(&fore_buf))
        } else {
            let char_raw = loaded.region("char").ok_or("missing char region")?;
            let fore_raw = loaded.region("fore").ok_or("missing fore region")?;
            (decode_legionna_chars(char_raw), decode_legionna_tiles(fore_raw))
        };

        let back_gfx = decode_legionna_tiles(back_raw);
        let mid_gfx = if variant.has_split_mid() {
            let mid_raw = loaded.region("mid").ok_or("missing mid region")?;
            Some(decode_legionna_tiles(mid_raw))
        } else {
            None
        };
        let sprite_gfx = decode_legionna_tiles(sprite_raw);

        let sound_cfg = SeibuSoundConfig {
            fm_kind: variant.fm_kind(),
            z80_clock_hz: Z80_CLOCK_HZ,
            fm_clock_hz: Z80_CLOCK_HZ,
            oki_clock_hz: OKI_CLOCK_HZ,
            has_oki2: false,
            encrypted_z80: false,
            bank_at_401a: false,
            invert_coins: false,
            coin_impulse_frames: if variant == LegionnaVariant::Denjinmk { 2 } else { 4 },
            godzilla_oki_bank_io: variant == LegionnaVariant::Godzilla,
            fm_route: if variant.fm_kind() == SeibuFmKind::Ym2151 { 0.50 } else { 1.0 },
            oki_route: 0.40,
        };
        let sound = SeibuSound::new(sound_cfg, audio_rom, oki_rom.to_vec(), Vec::new());

        let width = desc.screen.width as usize;
        let height = desc.screen.height as usize;
        let video = LegionnaVideo::new(
            variant, width, height, char_gfx, back_gfx, mid_gfx, fore_gfx, sprite_gfx,
        );

        let mut core = LegionnaCore {
            variant,
            main_rom,
            ram: vec![0; 0x20000],
            sound,
            video,
            dsw1: 0xFFFF,
            dsw2: 0xFFFF,
            players12: 0xFFFF,
            players34: 0xFFFF,
            system_port: 0xFFFF,
            irq4_asserted: false,
            cpu_cycles: 0,
        };
        let mut cop = SeibuCop::new();
        let mut cpu = M68kCpu::new();
        {
            let mut bus = LegionnaBus { core: &mut core, cop: &mut cop };
            cpu.reset(&mut bus);
        }

        let mut driver = Self {
            desc,
            cpu,
            cop,
            core,
            framebuffer: Framebuffer::new(desc.screen.width, desc.screen.height),
            audio_mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_frac: 0,
            config: *config,
        };
        driver.apply_config(config);
        Ok(driver)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let pack_player = |pad: ArcadePad, has_btn3: bool| -> u16 {
            let mut b = 0xFFu16;
            if pad.has(ArcadePad::UP) {
                b &= !0x01;
            }
            if pad.has(ArcadePad::DOWN) {
                b &= !0x02;
            }
            if pad.has(ArcadePad::LEFT) {
                b &= !0x04;
            }
            if pad.has(ArcadePad::RIGHT) {
                b &= !0x08;
            }
            if pad.has(ArcadePad::BTN1) {
                b &= !0x10;
            }
            if pad.has(ArcadePad::BTN2) {
                b &= !0x20;
            }
            if has_btn3 && pad.has(ArcadePad::BTN3) {
                b &= !0x40;
            }
            b
        };

        let has_btn3 = matches!(
            self.core.variant,
            LegionnaVariant::Godzilla
                | LegionnaVariant::Grainbow
                | LegionnaVariant::Denjinmk
                | LegionnaVariant::Cupsoc
                | LegionnaVariant::Cupsocs
        );
        let p1 = pack_player(input.pads[0], has_btn3);
        let p2 = pack_player(input.pads[1], has_btn3);
        self.core.players12 = p1 | (p2 << 8);

        let mut p3 =
            pack_player(input.pads[2], has_btn3 && self.core.variant != LegionnaVariant::Denjinmk);
        let mut p4 =
            pack_player(input.pads[3], has_btn3 && self.core.variant != LegionnaVariant::Denjinmk);
        if matches!(self.core.variant, LegionnaVariant::Cupsoc | LegionnaVariant::Cupsocs) {
            if input.pads[2].has(ArcadePad::COIN) {
                p3 &= !0x80;
            }
            if input.pads[3].has(ArcadePad::COIN) {
                p4 &= !0x80;
            }
        }
        self.core.players34 =
            if matches!(self.core.variant, LegionnaVariant::Legionna | LegionnaVariant::Godzilla) {
                0xFFFF
            } else {
                p3 | (p4 << 8)
            };

        let mut sys = 0xFFFFu16;
        if input.pads[0].has(ArcadePad::START) {
            sys &= !0x0001;
        }
        if input.pads[1].has(ArcadePad::START) {
            sys &= !0x0002;
        }
        let test = input.service_active || input.pads[0].has(ArcadePad::TEST);
        match self.core.variant {
            LegionnaVariant::Legionna => {}
            LegionnaVariant::Denjinmk => {
                if test {
                    self.core.dsw1 &= !0x0040;
                } else {
                    self.core.dsw1 |= 0x0040;
                }
            }
            LegionnaVariant::Heatbrl => {
                if input.pads[2].has(ArcadePad::COIN) {
                    sys &= !0x0008;
                }
                if input.pads[2].has(ArcadePad::START) {
                    sys &= !0x0010;
                }
                if input.pads[3].has(ArcadePad::START) {
                    sys &= !0x0020;
                }
                if input.pads[3].has(ArcadePad::COIN) {
                    sys &= !0x0080;
                }
            }
            LegionnaVariant::Godzilla => {
                if test {
                    sys &= !0x0004;
                }
                if input.pads[0].has(ArcadePad::SERVICE) {
                    sys &= !0x0008;
                }
            }
            LegionnaVariant::Grainbow | LegionnaVariant::Cupsoc | LegionnaVariant::Cupsocs => {
                if test {
                    sys &= !0x0004;
                }
                if input.pads[0].has(ArcadePad::SERVICE) {
                    sys &= !0x0008;
                }
                if input.pads[2].has(ArcadePad::START) {
                    sys &= !0x0100;
                }
                if input.pads[3].has(ArcadePad::START) {
                    sys &= !0x0200;
                }
            }
        }
        self.core.system_port = sys;

        let mut coins = 0u8;
        if input.pads[0].has(ArcadePad::COIN) {
            coins |= 0x01;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            coins |= 0x02;
        }
        self.core.sound.update_coins(coins);
    }

    fn compute_dsws(&self, config: &DriverConfig) -> (u16, u16) {
        let mut dsw1 = 0xFFFFu16;
        let mut dsw2 = 0xFFFFu16;

        match self.core.variant {
            LegionnaVariant::Legionna | LegionnaVariant::Heatbrl => {
                if config.free_play {
                    dsw1 &= !0x001E;
                }
                dsw1 &= !0x3000;
                dsw1 |= match config.difficulty {
                    Difficulty::Easiest | Difficulty::Easy => 0x2000,
                    Difficulty::Normal | Difficulty::Default => 0x3000,
                    Difficulty::Hard => 0x1000,
                    Difficulty::Hardest => 0x0000,
                };
            }
            LegionnaVariant::Godzilla => {
                if config.free_play {
                    dsw1 &= !0x8000;
                }
            }
            LegionnaVariant::Grainbow => {
                if config.free_play {
                    dsw1 &= !0x00F0;
                }
            }
            LegionnaVariant::Denjinmk => {
                if config.free_play {
                    dsw1 &= !0x0F00;
                }
            }
            LegionnaVariant::Cupsoc | LegionnaVariant::Cupsocs => {
                dsw2 &= !0x0003;
                dsw2 |= match config.difficulty {
                    Difficulty::Easiest | Difficulty::Easy => 0x0002,
                    Difficulty::Normal | Difficulty::Default => 0x0003,
                    Difficulty::Hard => 0x0001,
                    Difficulty::Hardest => 0x0000,
                };
            }
        }
        (dsw1, dsw2)
    }
}

impl ArcadeDriver for LegionnaDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let fm = match self.core.variant.fm_kind() {
            SeibuFmKind::Ym3812 => "YM3812",
            SeibuFmKind::Ym2151 => "YM2151",
        };
        format!("Seibu 68k + COP: M68000 10MHz + COP + Z80 3.58MHz + {fm} + OKI6295 1MHz")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.core.sound.begin_frame();

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let refresh = self.desc.screen.refresh_hz;
        // Frames start at VBLANK with the held IRQ4 (`irq4_line_hold`), none at power on: 60 Hz,
        // 56 Hz (`denjinmk`) or 455x258 pixels at 7.15909 MHz (`godzilla` `set_raw`).
        let (num, den) = match self.core.variant {
            LegionnaVariant::Godzilla => (7_159_090, 455 * 258),
            LegionnaVariant::Denjinmk => (56, 1),
            _ => (60, 1),
        };
        let (m68k_start, m68k_end) = crate::frame::bounds_rate(
            self.cpu.cycles(),
            u64::from(M68K_CLOCK_HZ) * speed_pct / 100,
            num,
            den,
        );
        let m68k_span = m68k_end as i64 - m68k_start;
        let z80_frame_cycles = (f64::from(Z80_CLOCK_HZ) / refresh).round() as u64;

        let mut z80_done = 0u64;

        for slice in 0..SLICES_PER_FRAME {
            if slice == 0 && m68k_start >= 0 {
                self.core.irq4_asserted = true;
                self.cpu.invalidate_irq_cache();
            }

            let m68k_target =
                (m68k_start + m68k_span * (slice as i64 + 1) / SLICES_PER_FRAME as i64) as u64;
            {
                let mut bus = LegionnaBus { core: &mut self.core, cop: &mut self.cop };
                self.cpu.run(&mut bus, m68k_target);
            }
            self.core.cpu_cycles = self.cpu.cycles();

            let z80_target = z80_frame_cycles * (slice as u64 + 1) / SLICES_PER_FRAME as u64;
            let z80_budget = z80_target.saturating_sub(z80_done);
            if z80_budget > 0 {
                self.core.sound.step_cycles(z80_budget, render_audio);
                z80_done += z80_budget;
            }
        }

        if render_video {
            let (spr_off, spr_len) = self.core.variant.spriteram_range();
            let spr_slice = &self.core.ram[spr_off..spr_off + spr_len];
            self.core.video.render(self.framebuffer.rgba_mut(), spr_slice);
        }

        let rate = u64::from(DEFAULT_SAMPLE_RATE);
        let num = rate * 100 + self.audio_frac;
        let denom = (refresh * 100.0).round() as u64;
        let samples_this_frame = (num / denom) as usize;
        self.audio_frac = num % denom;

        self.audio_mixer.begin_frame(samples_this_frame);
        if render_audio {
            self.core.sound.mix_into(&mut self.audio_mixer);
        }
        self.audio_mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.core.ram.fill(0);
        self.core.irq4_asserted = false;
        self.core.cpu_cycles = 0;
        self.core.sound.reset();
        self.core.video.reset();
        self.cop.reset();
        self.audio_mixer.reset();
        self.audio_frac = 0;
        {
            let mut bus = LegionnaBus { core: &mut self.core, cop: &mut self.cop };
            self.cpu.reset(&mut bus);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            rgba: self.framebuffer.rgba(),
            width: self.framebuffer.width(),
            height: self.framebuffer.height(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio_mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        let (dsw1, dsw2) = self.compute_dsws(config);
        self.core.dsw1 = dsw1;
        self.core.dsw2 = dsw2;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"LGNA", 1, |io, _| {
            self.cpu.state(io);
            self.cop.state(io);
            self.core.ram.state(io);
            self.core.sound.state(io);
            self.core.video.state(io);
            self.core.irq4_asserted.state(io);
            self.core.cpu_cycles.state(io);
            self.audio_mixer.state(io);
            self.audio_frac.state(io);
        });
        if io.loading() {
            self.cpu.invalidate_irq_cache();
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.core.ram)
    }
}

/// Creates a boxed [`LegionnaDriver`] instance for the driver registry.
pub fn create_driver(
    loaded: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(LegionnaDriver::new(loaded, config)?))
}

/// Returns all static ROM set descriptors for `legionna` boards.
#[must_use]
pub fn rom_sets() -> &'static [RomSetDesc] {
    ROM_SETS
}
