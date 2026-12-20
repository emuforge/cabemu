//! Seibu Kaihatsu *Dynamite Duke* and *The Double Dynamites* arcade board driver.
//!
//! Hardware: Dual NEC V30 (`8 MHz`) Master + Slave CPUs sharing 4 KiB RAM,
//! Seibu Sound System (Z80 @ `3.579545 MHz` with full-range `SEI80BU` decryption,
//! YM3812, and OKI MSM6295 @ `1 MHz`), 6bpp BG tilemap with per-pixel sprite
//! priority, 4bpp FG tilemap, 4bpp TX overlay, and 512 buffered hardware sprites.
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/seibu/dynduke.cpp` [BSD-3-Clause]).

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_v30::{Bus as V30Bus, Model as V30Model, V30};

use super::common::{decode_gfx_layout, state_u16_slice, xbgr444_to_rgba};
use super::seibu_sound::{SeibuFm, SeibuSample, SeibuSound};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for *Dynamite Duke* / *The Double Dynamites*.
pub const DRIVER_ID: &str = "seibu_dynduke";

/// Driver factory entry for *Dynamite Duke* hardware.
pub const DRIVER_FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Seibu Dynamite Duke / The Double Dynamites",
    create: create_driver,
};

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const TOTAL_SCANLINES: usize = 256;
const VIS_Y_START: usize = 16;
const REFRESH_HZ: f64 = 60.0;
const V30_CLOCK_HZ: u32 = 8_000_000;
const Z80_CLOCK_HZ: u32 = 3_579_545;
const OKI_CLOCK_HZ: u32 = 1_000_000;

/// Shared mutable state accessed by Master and Slave V30 buses.
struct DynDukeState {
    alt_master_map: bool,
    master_rom: Vec<u8>,
    slave_rom: Vec<u8>,
    master_ram: Vec<u8>,
    slave_ram: Vec<u8>,
    shared_ram: [u8; 0x1000],
    spriteram: [u16; 0x800],
    buffered_spriteram: [u16; 0x800],
    scroll_ram: [u16; 0x80],
    tx_vram: [u16; 0x400],
    bg_vram: [u16; 0x400],
    fg_vram: [u16; 0x400],
    pal_ram: [u16; 0x800],
    palette: [[u8; 4]; 0x800],
    back_bankbase: usize,
    fore_bankbase: usize,
    back_enable: bool,
    fore_enable: bool,
    txt_enable: bool,
    sprite_enable: bool,
    flip_screen: bool,
    sound: SeibuSound,
    master_irq_pending: bool,
    slave_irq_pending: bool,
    dsw: u16,
    p1_p2: u16,
}

impl DynDukeState {
    fn write_control(&mut self, data: u8) {
        self.back_enable = (data & 0x01) == 0;
        self.fore_enable = (data & 0x02) == 0;
        self.txt_enable = (data & 0x04) == 0;
        self.sprite_enable = (data & 0x08) == 0;
        self.flip_screen = (data & 0x40) != 0;
    }

    fn write_gfxbank(&mut self, data: u8) {
        self.back_bankbase = if (data & 0x01) != 0 { 0x1000 } else { 0 };
        self.fore_bankbase = if (data & 0x10) != 0 { 0x1000 } else { 0 };
    }

    fn rebuild_palette(&mut self) {
        for (dst, &raw) in self.palette.iter_mut().zip(self.pal_ram.iter()) {
            *dst = xbgr444_to_rgba(raw);
        }
    }
}

struct MasterBus<'a>(&'a mut DynDukeState);

impl MasterBus<'_> {
    #[inline]
    fn read_u16_slice(slice: &[u16], byte_off: usize) -> u8 {
        let w = slice[byte_off >> 1];
        if (byte_off & 1) == 0 { w as u8 } else { (w >> 8) as u8 }
    }

    #[inline]
    fn write_u16_slice(slice: &mut [u16], byte_off: usize, val: u8) {
        let idx = byte_off >> 1;
        if (byte_off & 1) == 0 {
            slice[idx] = (slice[idx] & 0xFF00) | u16::from(val);
        } else {
            slice[idx] = (slice[idx] & 0x00FF) | (u16::from(val) << 8);
        }
    }
}

impl V30Bus for MasterBus<'_> {
    fn read_u8(&mut self, addr: u32) -> u8 {
        let a = (addr & 0xF_FFFF) as usize;
        let s = &mut *self.0;
        if a >= 0xA0000 {
            return s.master_rom.get(a).copied().unwrap_or(0xFF);
        }
        if a < 0x07000 {
            return s.master_ram[a];
        }
        if a < 0x08000 {
            return Self::read_u16_slice(&s.spriteram, a - 0x07000);
        }
        if !s.alt_master_map {
            match a {
                0x08000..=0x080FF => Self::read_u16_slice(&s.scroll_ram, a - 0x08000),
                0x0A000..=0x0AFFF => s.shared_ram[a - 0x0A000],
                0x0B000 => s.p1_p2 as u8,
                0x0B001 => (s.p1_p2 >> 8) as u8,
                0x0B002 => s.dsw as u8,
                0x0B003 => (s.dsw >> 8) as u8,
                0x0C000..=0x0C7FF => Self::read_u16_slice(&s.tx_vram, a - 0x0C000),
                0x0D000..=0x0D00D if (a & 1) == 0 => s.sound.main_r(((a - 0x0D000) >> 1) as u8),
                _ => 0xFF,
            }
        } else {
            // dbldynj masterj_map
            match a {
                0x08000..=0x087FF => Self::read_u16_slice(&s.tx_vram, a - 0x08000),
                0x09000..=0x0900D if (a & 1) == 0 => s.sound.main_r(((a - 0x09000) >> 1) as u8),
                0x0C000..=0x0C0FF => Self::read_u16_slice(&s.scroll_ram, a - 0x0C000),
                0x0E000..=0x0EFFF => s.shared_ram[a - 0x0E000],
                0x0F000 => s.p1_p2 as u8,
                0x0F001 => (s.p1_p2 >> 8) as u8,
                0x0F002 => s.dsw as u8,
                0x0F003 => (s.dsw >> 8) as u8,
                _ => 0xFF,
            }
        }
    }

    fn write_u8(&mut self, addr: u32, val: u8) {
        let a = (addr & 0xF_FFFF) as usize;
        let s = &mut *self.0;
        if a < 0x07000 {
            s.master_ram[a] = val;
            return;
        }
        if a < 0x08000 {
            Self::write_u16_slice(&mut s.spriteram, a - 0x07000, val);
            return;
        }
        if !s.alt_master_map {
            match a {
                0x08000..=0x080FF => Self::write_u16_slice(&mut s.scroll_ram, a - 0x08000, val),
                0x0A000..=0x0AFFF => s.shared_ram[a - 0x0A000] = val,
                0x0B006 => s.write_control(val),
                0x0C000..=0x0C7FF => Self::write_u16_slice(&mut s.tx_vram, a - 0x0C000, val),
                0x0D000..=0x0D00D if (a & 1) == 0 => {
                    s.sound.main_w(((a - 0x0D000) >> 1) as u8, val);
                }
                _ => {}
            }
        } else {
            match a {
                0x08000..=0x087FF => Self::write_u16_slice(&mut s.tx_vram, a - 0x08000, val),
                0x09000..=0x0900D if (a & 1) == 0 => {
                    s.sound.main_w(((a - 0x09000) >> 1) as u8, val);
                }
                0x0C000..=0x0C0FF => Self::write_u16_slice(&mut s.scroll_ram, a - 0x0C000, val),
                0x0E000..=0x0EFFF => s.shared_ram[a - 0x0E000] = val,
                0x0F006 => s.write_control(val),
                _ => {}
            }
        }
    }

    fn poll_irq(&mut self) -> Option<u8> {
        if self.0.master_irq_pending { Some(0xC8 / 4) } else { None }
    }

    fn ack_irq(&mut self, _vec: u8) {
        self.0.master_irq_pending = false;
    }
}

struct SlaveBus<'a>(&'a mut DynDukeState);

impl V30Bus for SlaveBus<'_> {
    fn read_u8(&mut self, addr: u32) -> u8 {
        let a = (addr & 0xF_FFFF) as usize;
        let s = &mut *self.0;
        match a {
            0x00000..=0x05FFF => s.slave_ram[a],
            0x06000..=0x067FF => MasterBus::read_u16_slice(&s.bg_vram, a - 0x06000),
            0x06800..=0x06FFF => MasterBus::read_u16_slice(&s.fg_vram, a - 0x06800),
            0x07000..=0x07FFF => MasterBus::read_u16_slice(&s.pal_ram, a - 0x07000),
            0x08000..=0x08FFF => s.shared_ram[a - 0x08000],
            0xC0000..=0xFFFFF => s.slave_rom.get(a).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write_u8(&mut self, addr: u32, val: u8) {
        let a = (addr & 0xF_FFFF) as usize;
        let s = &mut *self.0;
        match a {
            0x00000..=0x05FFF => s.slave_ram[a] = val,
            0x06000..=0x067FF => MasterBus::write_u16_slice(&mut s.bg_vram, a - 0x06000, val),
            0x06800..=0x06FFF => MasterBus::write_u16_slice(&mut s.fg_vram, a - 0x06800, val),
            0x07000..=0x07FFF => {
                MasterBus::write_u16_slice(&mut s.pal_ram, a - 0x07000, val);
                let idx = (a - 0x07000) >> 1;
                s.palette[idx] = xbgr444_to_rgba(s.pal_ram[idx]);
            }
            0x08000..=0x08FFF => s.shared_ram[a - 0x08000] = val,
            0x0A000 => s.write_gfxbank(val),
            _ => {}
        }
    }

    fn poll_irq(&mut self) -> Option<u8> {
        if self.0.slave_irq_pending { Some(0xC8 / 4) } else { None }
    }

    fn ack_irq(&mut self, _vec: u8) {
        self.0.slave_irq_pending = false;
    }
}

/// Complete *Dynamite Duke* / *The Double Dynamites* arcade board driver.
pub struct DynDukeDriver {
    desc: &'static RomSetDesc,
    master: V30,
    slave: V30,
    st: DynDukeState,
    chars: Vec<u8>,
    bgtiles: Vec<u8>,
    fgtiles: Vec<u8>,
    sprites: Vec<u8>,
    prio_buf: Vec<u8>,
    config: DriverConfig,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_out: Vec<i16>,
    audio_frac: f64,
}

impl DynDukeDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let alt_master_map = rom_set.desc.shortname == "dbldynj";
        let master_rom = rom_set.region("maincpu").ok_or("missing maincpu region")?.to_vec();
        let slave_rom = rom_set.region("slave").ok_or("missing slave region")?.to_vec();
        let chars_raw = rom_set.region("chars").ok_or("missing chars region")?;
        let bg_raw = rom_set.region("bgtiles").ok_or("missing bgtiles region")?;
        let fg_raw = rom_set.region("fgtiles").ok_or("missing fgtiles region")?;
        let spr_raw = rom_set.region("sprites").ok_or("missing sprites region")?;

        let chars = decode_gfx_layout(
            chars_raw,
            8,
            8,
            1024,
            &[4, 0, 0x10000 * 8 + 4, 0x10000 * 8],
            &[0, 1, 2, 3, 8, 9, 10, 11],
            &[0, 16, 32, 48, 64, 80, 96, 112],
            128,
        );

        let bg_third = (bg_raw.len() / 3) * 8;
        let bg_x = [0, 1, 2, 3, 8, 9, 10, 11, 256, 257, 258, 259, 264, 265, 266, 267];
        let bg_y = [0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240];
        let bgtiles = decode_gfx_layout(
            bg_raw,
            16,
            16,
            (bg_raw.len() / 3) / 64,
            &[bg_third * 2 + 4, bg_third * 2, bg_third + 4, bg_third, 4, 0],
            &bg_x,
            &bg_y,
            512,
        );

        let fgtiles = decode_gfx_layout(
            fg_raw,
            16,
            16,
            0x2000,
            &[0x80000 * 8 + 4, 0x80000 * 8, 4, 0],
            &bg_x,
            &bg_y,
            512,
        );

        let sprites = decode_gfx_layout(
            spr_raw,
            16,
            16,
            0x4000,
            &[12, 8, 4, 0],
            &[0, 1, 2, 3, 16, 17, 18, 19, 512, 513, 514, 515, 528, 529, 530, 531],
            &[0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480],
            1024,
        );

        // Rearrange 64 KiB audio ROM according to ROM_LOAD / ROM_CONTINUE / ROM_COPY
        let audio_raw = rom_set.region("audiocpu").ok_or("missing audiocpu region")?;
        let mut audio_rom = vec![0xFFu8; 0x20000];
        if audio_raw.len() >= 0x10000 {
            audio_rom[0x00000..0x08000].copy_from_slice(&audio_raw[0x00000..0x08000]);
            audio_rom[0x10000..0x18000].copy_from_slice(&audio_raw[0x08000..0x10000]);
            audio_rom[0x18000..0x20000].copy_from_slice(&audio_raw[0x00000..0x08000]);
        }

        // Descramble OKI ROM address lines (swap bits 13 and 15)
        let mut oki_rom = rom_set.region("oki").unwrap_or(&[]).to_vec();
        if !oki_rom.is_empty() {
            let orig = oki_rom.clone();
            for (i, dst) in oki_rom.iter_mut().enumerate() {
                let b12 = (i >> 12) & 1;
                let b13 = (i >> 13) & 1;
                let b14 = (i >> 14) & 1;
                let b15 = (i >> 15) & 1;
                let hi = (b13 << 3) | (b14 << 2) | (b15 << 1) | b12;
                let src = (i & 0x0FFF) | (hi << 12);
                *dst = orig[src % orig.len()];
            }
        }

        let mut sound = SeibuSound::new(
            Z80_CLOCK_HZ,
            audio_rom,
            true,
            false,
            SeibuFm::ym3812(Z80_CLOCK_HZ),
            SeibuSample::oki6295(oki_rom, OKI_CLOCK_HZ, true),
        );
        sound.set_full_sei80bu(true);

        let st = DynDukeState {
            alt_master_map,
            master_rom,
            slave_rom,
            master_ram: vec![0; 0x7000],
            slave_ram: vec![0; 0x6000],
            shared_ram: [0; 0x1000],
            spriteram: [0; 0x800],
            buffered_spriteram: [0; 0x800],
            scroll_ram: [0; 0x80],
            tx_vram: [0; 0x400],
            bg_vram: [0; 0x400],
            fg_vram: [0; 0x400],
            pal_ram: [0; 0x800],
            palette: [[0, 0, 0, 0xFF]; 0x800],
            back_bankbase: 0,
            fore_bankbase: 0,
            back_enable: true,
            fore_enable: true,
            txt_enable: true,
            sprite_enable: true,
            flip_screen: false,
            sound,
            master_irq_pending: false,
            slave_irq_pending: false,
            dsw: 0xF7FF,
            p1_p2: 0xFFFF,
        };

        let mut master = V30::new();
        master.set_model(V30Model::V30);
        let mut slave = V30::new();
        slave.set_model(V30Model::V30);

        let mut drv = Self {
            desc: rom_set.desc,
            master,
            slave,
            st,
            chars,
            bgtiles,
            fgtiles,
            sprites,
            prio_buf: vec![0; (SCREEN_W * SCREEN_H) as usize],
            config: *config,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_out: Vec::new(),
            audio_frac: 0.0,
        };
        drv.apply_config(config);
        drv.reset();
        Ok(drv)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut val = 0xFFFFu16;
        if p1.has(ArcadePad::UP) {
            val &= !0x0001;
        }
        if p1.has(ArcadePad::DOWN) {
            val &= !0x0002;
        }
        if p1.has(ArcadePad::LEFT) {
            val &= !0x0004;
        }
        if p1.has(ArcadePad::RIGHT) {
            val &= !0x0008;
        }
        if p1.has(ArcadePad::BTN1) {
            val &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) {
            val &= !0x0020;
        }
        if p1.has(ArcadePad::BTN3) {
            val &= !0x0040;
        }
        if p1.has(ArcadePad::START) {
            val &= !0x0080;
        }
        if p2.has(ArcadePad::UP) {
            val &= !0x0100;
        }
        if p2.has(ArcadePad::DOWN) {
            val &= !0x0200;
        }
        if p2.has(ArcadePad::LEFT) {
            val &= !0x0400;
        }
        if p2.has(ArcadePad::RIGHT) {
            val &= !0x0800;
        }
        if p2.has(ArcadePad::BTN1) {
            val &= !0x1000;
        }
        if p2.has(ArcadePad::BTN2) {
            val &= !0x2000;
        }
        if p2.has(ArcadePad::BTN3) {
            val &= !0x4000;
        }
        if p2.has(ArcadePad::START) {
            val &= !0x8000;
        }
        self.st.p1_p2 = val;
        self.st.sound.set_coins(p1.has(ArcadePad::COIN), p2.has(ArcadePad::COIN));
    }

    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);
        self.prio_buf.fill(0);

        let stride = self.fb.width() as usize;
        let flip = self.st.flip_screen;
        let sc = &self.st.scroll_ram;
        let bg_num = (self.bgtiles.len() / 256).max(1);
        let fg_num = (self.fgtiles.len() / 256).max(1);
        let tx_num = (self.chars.len() / 64).max(1);
        let spr_num = (self.sprites.len() / 256).max(1);

        let rgba = self.fb.rgba_mut();

        // 1. Background layer (6bpp, TILEMAP_SCAN_COLS 32x32 of 16x16)
        if self.st.back_enable {
            let mut bg_sy = (((sc[0x01] & 0x30) << 4)
                + ((sc[0x02] & 0x7F) << 1)
                + ((sc[0x02] & 0x80) >> 7)) as i32;
            let mut bg_sx = (((sc[0x09] & 0x30) << 4)
                + ((sc[0x0A] & 0x7F) << 1)
                + ((sc[0x0A] & 0x80) >> 7)) as i32;
            if flip {
                bg_sy = 256 - bg_sy;
                bg_sx = 256 - bg_sx;
            }
            for sy in 0..(SCREEN_H as usize) {
                let my = ((sy + VIS_Y_START) as i32 + bg_sy) & 0x1FF;
                let ty = (my >> 4) as usize;
                let py = (my & 15) as usize;
                let row = sy * stride;
                for sx in 0..(SCREEN_W as usize) {
                    let mx = (sx as i32 + bg_sx) & 0x1FF;
                    let tx = (mx >> 4) as usize;
                    let px = (mx & 15) as usize;
                    // TILEMAP_SCAN_COLS: index = col * rows + row = tx * 32 + ty
                    let word = self.st.bg_vram[(tx << 5) | ty];
                    let code = (usize::from(word & 0xFFF) + self.st.back_bankbase) % bg_num;
                    let color = usize::from(word >> 12);
                    let pen6 = usize::from(self.bgtiles[code * 256 + py * 16 + px]);
                    // MAME draw_background: srcdat = color * 64 + pen6
                    let mut srcdat = (color << 6) | pen6;
                    let pri_bit = if (srcdat & 0x20) != 0 { 2u8 } else { 1u8 };
                    if (srcdat & 0x10) != 0 {
                        srcdat += 0x400;
                    }
                    let pal_idx = (srcdat & 0x000F) | ((srcdat & 0xFFC0) >> 2);
                    let idx = row + sx;
                    self.prio_buf[idx] |= pri_bit;
                    let off = idx * 4;
                    rgba[off..off + 4].copy_from_slice(&self.st.palette[pal_idx & 0x7FF]);
                }
            }
        }

        // 2. Foreground layer (4bpp, TILEMAP_SCAN_COLS 32x32 of 16x16, pal base 0x200, trans pen 15)
        if self.st.fore_enable {
            let fg_sy = (((sc[0x11] & 0x30) << 4)
                + ((sc[0x12] & 0x7F) << 1)
                + ((sc[0x12] & 0x80) >> 7)) as i32;
            let fg_sx = (((sc[0x19] & 0x30) << 4)
                + ((sc[0x1A] & 0x7F) << 1)
                + ((sc[0x1A] & 0x80) >> 7)) as i32;
            for sy in 0..(SCREEN_H as usize) {
                let screen_y = if flip {
                    (255 - (sy + VIS_Y_START)) as i32
                } else {
                    (sy + VIS_Y_START) as i32
                };
                let my = (screen_y + fg_sy) & 0x1FF;
                let ty = (my >> 4) as usize;
                let py = (my & 15) as usize;
                let row = sy * stride;
                for sx in 0..(SCREEN_W as usize) {
                    let screen_x = if flip { (255 - sx) as i32 } else { sx as i32 };
                    let mx = (screen_x + fg_sx) & 0x1FF;
                    let tx = (mx >> 4) as usize;
                    let px = (mx & 15) as usize;
                    let word = self.st.fg_vram[(tx << 5) | ty];
                    let code = (usize::from(word & 0xFFF) + self.st.fore_bankbase) % fg_num;
                    let color = usize::from(word >> 12);
                    let pen = self.fgtiles[code * 256 + py * 16 + px];
                    if pen != 15 {
                        let idx = row + sx;
                        self.prio_buf[idx] |= 4;
                        let pal_idx = 0x200 + color * 16 + usize::from(pen);
                        let off = idx * 4;
                        rgba[off..off + 4].copy_from_slice(&self.st.palette[pal_idx & 0x7FF]);
                    }
                }
            }
        }

        // 3. Text layer (4bpp, TILEMAP_SCAN_ROWS 32x32 of 8x8, pal base 0x500, trans pen 15)
        if self.st.txt_enable {
            for ty in 0..32usize {
                for tx in 0..32usize {
                    let word = self.st.tx_vram[ty * 32 + tx];
                    let code =
                        (usize::from(word & 0xFF) | usize::from((word & 0xC000) >> 6)) % tx_num;
                    let color = usize::from((word >> 8) & 0x0F);
                    let base_x = if flip { 248 - (tx as i32) * 8 } else { (tx as i32) * 8 };
                    let base_y = if flip {
                        248 - (ty as i32) * 8 - VIS_Y_START as i32
                    } else {
                        (ty as i32) * 8 - VIS_Y_START as i32
                    };
                    for py in 0..8usize {
                        let dy = base_y + py as i32;
                        if dy < 0 || dy >= SCREEN_H as i32 {
                            continue;
                        }
                        let sy_t = if flip { 7 - py } else { py };
                        let dst_row = (dy as usize) * stride;
                        for px in 0..8usize {
                            let dx = base_x + px as i32;
                            if dx < 0 || dx >= SCREEN_W as i32 {
                                continue;
                            }
                            let sx_t = if flip { 7 - px } else { px };
                            let pen = self.chars[code * 64 + sy_t * 8 + sx_t];
                            if pen != 15 {
                                let idx = dst_row + dx as usize;
                                self.prio_buf[idx] |= 8;
                                let pal_idx = 0x500 + color * 16 + usize::from(pen);
                                let off = idx * 4;
                                rgba[off..off + 4]
                                    .copy_from_slice(&self.st.palette[pal_idx & 0x7FF]);
                            }
                        }
                    }
                }
            }
        }

        // 4. Sprites (buffered_spriteram, pal base 0x300, trans pen 15, priority mask)
        if self.st.sprite_enable {
            // pri_mask in MAME: bits correspond to prio_buf flags (2, 4, 8)
            const BLOCK_MASK: [u8; 4] = [0x0E, 0x0E, 0x0C, 0x08];
            for offs in (0..0x800).step_by(4) {
                let w3 = self.st.buffered_spriteram[offs + 3];
                if (w3 >> 8) != 0x0F {
                    continue;
                }
                let w0 = self.st.buffered_spriteram[offs];
                let w1 = self.st.buffered_spriteram[offs + 1];
                let w2 = self.st.buffered_spriteram[offs + 2];
                let block = BLOCK_MASK[usize::from((w2 >> 13) & 3)];
                let mut fx = (w0 & 0x2000) != 0;
                let mut fy = (w0 & 0x4000) != 0;
                let mut y = i32::from(w0 & 0xFF);
                let mut x = i32::from(w2 & 0x1FF);
                if x >= 0x100 {
                    x -= 0x200;
                }
                let color = usize::from((w0 >> 8) & 0x1F);
                let code = usize::from(w1 & 0x3FFF) % spr_num;
                if flip {
                    x = 240 - x;
                    y = 240 - y;
                    fx = !fx;
                    fy = !fy;
                }
                y -= VIS_Y_START as i32;
                let tile_base = code * 256;
                for py in 0..16usize {
                    let dy = y + py as i32;
                    if dy < 0 || dy >= SCREEN_H as i32 {
                        continue;
                    }
                    let sy_t = if fy { 15 - py } else { py };
                    let dst_row = (dy as usize) * stride;
                    let src_row = tile_base + sy_t * 16;
                    for px in 0..16usize {
                        let dx = x + px as i32;
                        if dx < 0 || dx >= SCREEN_W as i32 {
                            continue;
                        }
                        let sx_t = if fx { 15 - px } else { px };
                        let pen = self.sprites[src_row + sx_t];
                        if pen == 15 {
                            continue;
                        }
                        let idx = dst_row + dx as usize;
                        // The first sprite to cover a pixel keeps it, hidden or not (MAME
                        // `prio_transpen` marks the pixel 31): bit 7 here.
                        let pri = self.prio_buf[idx];
                        if pri & 0x80 != 0 {
                            continue;
                        }
                        self.prio_buf[idx] = pri | 0x80;
                        if (pri & block) != 0 {
                            continue;
                        }
                        let pal_idx = 0x300 + color * 16 + usize::from(pen);
                        let off = idx * 4;
                        rgba[off..off + 4].copy_from_slice(&self.st.palette[pal_idx & 0x7FF]);
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for DynDukeDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Dual NEC V30 @ 8 MHz | Z80 (SEI80BU) + YM3812 + OKI6295 | 256x224".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.st.sound.begin_frame();

        let speed_pct = self.config.cpu_speed_percent.clamp(50, 200);
        // 60 Hz frames start at VBLANK (`dynduke.cpp`), whose rising edge latches the sprites and
        // raises both V30s' held `INT`; neither at power on. Both V30s run on the frame grid.
        let v30_hz = u64::from(V30_CLOCK_HZ) * u64::from(speed_pct) / 100;
        let (m_start, m_end) = crate::frame::bounds_rate(self.master.cycles(), v30_hz, 60, 1);
        let (s_start, s_end) = crate::frame::bounds_rate(self.slave.cycles(), v30_hz, 60, 1);
        let (m_span, s_span) = (m_end as i64 - m_start, s_end as i64 - s_start);
        let lines = TOTAL_SCANLINES as i64;
        if m_start >= 0 {
            self.st.buffered_spriteram.copy_from_slice(&self.st.spriteram);
            self.st.master_irq_pending = true;
            self.st.slave_irq_pending = true;
        }
        let z80_per_frame = (f64::from(Z80_CLOCK_HZ) / REFRESH_HZ) as u64;

        let mut z80_done = 0u64;

        for line in 0..TOTAL_SCANLINES {
            // Two halves a line, so the V30s meet often over their shared RAM.
            for half in 1..=2 {
                let at = |start: i64, span: i64| {
                    (start + span * (2 * line as i64 + half) / (2 * lines)).max(0) as u64
                };
                let target = at(m_start, m_span);
                let mut bus = MasterBus(&mut self.st);
                self.master.run(&mut bus, target.saturating_sub(self.master.cycles()) as u32);
                let target = at(s_start, s_span);
                let mut bus = SlaveBus(&mut self.st);
                self.slave.run(&mut bus, target.saturating_sub(self.slave.cycles()) as u32);
            }

            let z80_target = (z80_per_frame * (line as u64 + 1)) / (TOTAL_SCANLINES as u64);
            let z80_step = z80_target.saturating_sub(z80_done) as u32;
            z80_done = z80_target;
            self.st.sound.step_cycles(z80_step, render_audio);
        }

        if render_video {
            self.render_frame();
        }

        self.audio_frac += f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ;
        let out_frames = self.audio_frac as usize;
        self.audio_frac -= out_frames as f64;

        self.audio_out.clear();
        if render_audio && out_frames > 0 {
            self.mixer.begin_frame(out_frames);
            self.st.sound.mix_into(&mut self.mixer, 1.0, 0.40);
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        }
    }

    fn reset(&mut self) {
        self.st.master_ram.fill(0);
        self.st.slave_ram.fill(0);
        self.st.shared_ram.fill(0);
        self.st.spriteram.fill(0);
        self.st.buffered_spriteram.fill(0);
        self.st.scroll_ram.fill(0);
        self.st.tx_vram.fill(0);
        self.st.bg_vram.fill(0);
        self.st.fg_vram.fill(0);
        self.st.pal_ram.fill(0);
        self.st.palette.fill([0, 0, 0, 0xFF]);
        self.st.back_bankbase = 0;
        self.st.fore_bankbase = 0;
        self.st.back_enable = true;
        self.st.fore_enable = true;
        self.st.txt_enable = true;
        self.st.sprite_enable = true;
        self.st.flip_screen = false;
        self.st.master_irq_pending = false;
        self.st.slave_irq_pending = false;
        self.master.reset();
        self.slave.reset();
        self.st.sound.reset();
        self.mixer.reset();
        self.audio_out.clear();
        self.audio_frac = 0.0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio_out
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        let mut dsw: u16 = 0xF7FF;
        if config.free_play {
            dsw = (dsw & !0x001F) | 0x0001;
        }
        match config.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => dsw = (dsw & !0x3000) | 0x2000,
            Difficulty::Normal => dsw = (dsw & !0x3000) | 0x3000,
            Difficulty::Hard => dsw = (dsw & !0x3000) | 0x1000,
            Difficulty::Hardest => dsw &= !0x3000,
        }
        self.st.dsw = dsw;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.master.state(io);
        self.slave.state(io);
        self.st.master_ram.state(io);
        self.st.slave_ram.state(io);
        self.st.shared_ram.state(io);
        state_u16_slice(&mut self.st.spriteram, io);
        state_u16_slice(&mut self.st.buffered_spriteram, io);
        state_u16_slice(&mut self.st.scroll_ram, io);
        state_u16_slice(&mut self.st.tx_vram, io);
        state_u16_slice(&mut self.st.bg_vram, io);
        state_u16_slice(&mut self.st.fg_vram, io);
        state_u16_slice(&mut self.st.pal_ram, io);
        let mut bb = self.st.back_bankbase as u32;
        let mut fb_bank = self.st.fore_bankbase as u32;
        bb.state(io);
        fb_bank.state(io);
        self.st.back_bankbase = bb as usize;
        self.st.fore_bankbase = fb_bank as usize;
        self.st.back_enable.state(io);
        self.st.fore_enable.state(io);
        self.st.txt_enable.state(io);
        self.st.sprite_enable.state(io);
        self.st.flip_screen.state(io);
        self.st.master_irq_pending.state(io);
        self.st.slave_irq_pending.state(io);
        self.st.sound.state(io);
        self.mixer.state(io);
        self.audio_frac.state(io);
        if io.loading() {
            self.st.rebuild_palette();
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.st.master_ram)
    }
}

fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(DynDukeDriver::new(rom_set, config)?))
}

// ---------------------------------------------------------------------------
// ROM manifests (from MAME mame0289 src/mame/seibu/dynduke.cpp)
// ---------------------------------------------------------------------------

const DYNDUKE_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const DD_SLAVE_REGION: RomRegionDesc = RomRegionDesc {
    name: "slave",
    total_size: 0x100000,
    fill_byte: 0xFF,
    entries: &[
        RomEntry {
            name: "5.p8",
            size: 0x10000,
            crc32: 0x883D_319C,
            offset: 0x0E0000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "6.p7",
            size: 0x10000,
            crc32: 0xD94C_B4FF,
            offset: 0x0E0001,
            flags: RomFlags::SKIP_1,
        },
    ],
};

const DBL_SLAVE_REGION: RomRegionDesc = RomRegionDesc {
    name: "slave",
    total_size: 0x100000,
    fill_byte: 0xFF,
    entries: &[
        RomEntry {
            name: "5x.p8",
            size: 0x10000,
            crc32: 0xEA56_D719,
            offset: 0x0E0000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "6x.p7",
            size: 0x10000,
            crc32: 0x9FFA_0ECD,
            offset: 0x0E0001,
            flags: RomFlags::SKIP_1,
        },
    ],
};

const DD_AUDIO_REGION: RomRegionDesc = RomRegionDesc {
    name: "audiocpu",
    total_size: 0x10000,
    fill_byte: 0xFF,
    entries: &[RomEntry {
        name: "8.w8",
        size: 0x10000,
        crc32: 0x3C29_480B,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const DBL_AUDIO_REGION: RomRegionDesc = RomRegionDesc {
    name: "audiocpu",
    total_size: 0x10000,
    fill_byte: 0xFF,
    entries: &[RomEntry {
        name: "8x.w8",
        size: 0x10000,
        crc32: 0xF406_6081,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const DD_CHARS_REGION: RomRegionDesc = RomRegionDesc {
    name: "chars",
    total_size: 0x20000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "9.5k",
            size: 0x04000,
            crc32: 0xF2BC_9AF4,
            offset: 0x00000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "10.34k",
            size: 0x04000,
            crc32: 0xC2A9_F19B,
            offset: 0x10000,
            flags: RomFlags::NONE,
        },
    ],
};

const DBL_CHARS_REGION: RomRegionDesc = RomRegionDesc {
    name: "chars",
    total_size: 0x20000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "9x.5k",
            size: 0x04000,
            crc32: 0x9137_09E3,
            offset: 0x00000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "10x.34k",
            size: 0x04000,
            crc32: 0x405D_AACB,
            offset: 0x10000,
            flags: RomFlags::NONE,
        },
    ],
};

const DD_BG_REGION: RomRegionDesc = RomRegionDesc {
    name: "bgtiles",
    total_size: 0x180000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "dd.a2",
            size: 0x40000,
            crc32: 0x598F_343F,
            offset: 0x000000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "dd.b2",
            size: 0x40000,
            crc32: 0x41A9_088D,
            offset: 0x040000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "dd.c2",
            size: 0x40000,
            crc32: 0xCC34_1B42,
            offset: 0x080000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "dd.d2",
            size: 0x40000,
            crc32: 0x4752_B4D7,
            offset: 0x0C0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "dd.de3",
            size: 0x40000,
            crc32: 0x44A4_CB62,
            offset: 0x100000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "dd.ef3",
            size: 0x40000,
            crc32: 0xAA8A_EE1A,
            offset: 0x140000,
            flags: RomFlags::NONE,
        },
    ],
};

const DD_FG_REGION: RomRegionDesc = RomRegionDesc {
    name: "fgtiles",
    total_size: 0x100000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "dd.mn3",
            size: 0x40000,
            crc32: 0x2EE0_CA98,
            offset: 0x000000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "dd.mn4",
            size: 0x40000,
            crc32: 0x6C71_E2DF,
            offset: 0x040000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "dd.n45",
            size: 0x40000,
            crc32: 0x85D9_18E1,
            offset: 0x080000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "dd.mn5",
            size: 0x40000,
            crc32: 0xE71E_34DF,
            offset: 0x0C0000,
            flags: RomFlags::NONE,
        },
    ],
};

const DD_SPR_REGION: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x200000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "dd.n1",
            size: 0x40000,
            crc32: 0xCF1D_B927,
            offset: 0x000000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "dd.n2",
            size: 0x40000,
            crc32: 0x5328_150F,
            offset: 0x000001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "dd.m1",
            size: 0x40000,
            crc32: 0x8077_6452,
            offset: 0x080000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "dd.m2",
            size: 0x40000,
            crc32: 0xFF61_A573,
            offset: 0x080001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "dd.e1",
            size: 0x40000,
            crc32: 0x84A0_B87C,
            offset: 0x100000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "dd.e2",
            size: 0x40000,
            crc32: 0xA958_5DF2,
            offset: 0x100001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "dd.f1",
            size: 0x40000,
            crc32: 0x9AED_24BA,
            offset: 0x180000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "dd.f2",
            size: 0x40000,
            crc32: 0x3EB5_783F,
            offset: 0x180001,
            flags: RomFlags::SKIP_1,
        },
    ],
};

const DD_OKI_REGION: RomRegionDesc = RomRegionDesc {
    name: "oki",
    total_size: 0x40000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "7.x10",
        size: 0x10000,
        crc32: 0x9CBC_7B41,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

static DYNDUKE_REGIONS: [RomRegionDesc; 8] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "1.cd8",
                size: 0x10000,
                crc32: 0xA5E2_A95A,
                offset: 0x0A0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "2.cd7",
                size: 0x10000,
                crc32: 0x7E51_AF22,
                offset: 0x0A0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "dde3.e8",
                size: 0x20000,
                crc32: 0x9533_6279,
                offset: 0x0C0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "dde4.e7",
                size: 0x20000,
                crc32: 0xEB2D_8FEA,
                offset: 0x0C0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    DD_SLAVE_REGION,
    DD_AUDIO_REGION,
    DD_CHARS_REGION,
    DD_BG_REGION,
    DD_FG_REGION,
    DD_SPR_REGION,
    DD_OKI_REGION,
];

static DYNDUKEA_REGIONS: [RomRegionDesc; 8] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "1.cd8",
                size: 0x10000,
                crc32: 0xA5E2_A95A,
                offset: 0x0A0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "2.cd7",
                size: 0x10000,
                crc32: 0x7E51_AF22,
                offset: 0x0A0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "3.e8",
                size: 0x20000,
                crc32: 0xA56F_8692,
                offset: 0x0C0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "4e.e7",
                size: 0x20000,
                crc32: 0x384C_0635,
                offset: 0x0C0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    DD_SLAVE_REGION,
    DD_AUDIO_REGION,
    DD_CHARS_REGION,
    DD_BG_REGION,
    DD_FG_REGION,
    DD_SPR_REGION,
    DD_OKI_REGION,
];

static DYNDUKEJ_REGIONS: [RomRegionDesc; 8] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "1.cd8",
                size: 0x10000,
                crc32: 0xA5E2_A95A,
                offset: 0x0A0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "2.cd7",
                size: 0x10000,
                crc32: 0x7E51_AF22,
                offset: 0x0A0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "3.e8",
                size: 0x20000,
                crc32: 0x98B9_D243,
                offset: 0x0C0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "4.e7",
                size: 0x20000,
                crc32: 0x4F57_5177,
                offset: 0x0C0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    DD_SLAVE_REGION,
    DD_AUDIO_REGION,
    DD_CHARS_REGION,
    DD_BG_REGION,
    DD_FG_REGION,
    DD_SPR_REGION,
    DD_OKI_REGION,
];

static DYNDUKEJA_REGIONS: [RomRegionDesc; 8] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "1.cd8",
                size: 0x10000,
                crc32: 0xA5E2_A95A,
                offset: 0x0A0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "2.cd7",
                size: 0x10000,
                crc32: 0x7E51_AF22,
                offset: 0x0A0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "3.e8",
                size: 0x20000,
                crc32: 0x2F06_DDCE,
                offset: 0x0C0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "4j.e7",
                size: 0x20000,
                crc32: 0x6309_2078,
                offset: 0x0C0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    DD_SLAVE_REGION,
    DD_AUDIO_REGION,
    DD_CHARS_REGION,
    DD_BG_REGION,
    DD_FG_REGION,
    DD_SPR_REGION,
    DD_OKI_REGION,
];

static DYNDUKEU_REGIONS: [RomRegionDesc; 8] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "1.cd8",
                size: 0x10000,
                crc32: 0xA5E2_A95A,
                offset: 0x0A0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "2.cd7",
                size: 0x10000,
                crc32: 0x7E51_AF22,
                offset: 0x0A0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "dd3.ef8",
                size: 0x20000,
                crc32: 0xA56F_8692,
                offset: 0x0C0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "dd4.ef7",
                size: 0x20000,
                crc32: 0xEE4B_87B3,
                offset: 0x0C0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    DD_SLAVE_REGION,
    DD_AUDIO_REGION,
    DD_CHARS_REGION,
    DD_BG_REGION,
    DD_FG_REGION,
    DD_SPR_REGION,
    DD_OKI_REGION,
];

static DBLDYNJ_REGIONS: [RomRegionDesc; 8] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "1.cd8",
                size: 0x10000,
                crc32: 0xA5E2_A95A,
                offset: 0x0A0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "2.cd7",
                size: 0x10000,
                crc32: 0x7E51_AF22,
                offset: 0x0A0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "3x.e8",
                size: 0x20000,
                crc32: 0x633D_B1FE,
                offset: 0x0C0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "4x.e7",
                size: 0x20000,
                crc32: 0xDC9E_E263,
                offset: 0x0C0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    DBL_SLAVE_REGION,
    DBL_AUDIO_REGION,
    DBL_CHARS_REGION,
    DD_BG_REGION,
    DD_FG_REGION,
    DD_SPR_REGION,
    DD_OKI_REGION,
];

static DBLDYNU_REGIONS: [RomRegionDesc; 8] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "1.cd8",
                size: 0x10000,
                crc32: 0xA5E2_A95A,
                offset: 0x0A0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "2.cd7",
                size: 0x10000,
                crc32: 0x7E51_AF22,
                offset: 0x0A0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "dd3x.8e",
                size: 0x20000,
                crc32: 0x9B78_5028,
                offset: 0x0C0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "dd4x.7e",
                size: 0x20000,
                crc32: 0x0D0F_6350,
                offset: 0x0C0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    DBL_SLAVE_REGION,
    DBL_AUDIO_REGION,
    DBL_CHARS_REGION,
    DD_BG_REGION,
    DD_FG_REGION,
    DD_SPR_REGION,
    DD_OKI_REGION,
];

static ROM_DYNDUKE: RomSetDesc = RomSetDesc {
    shortname: "dynduke",
    parent: None,
    bios: None,
    description: "Dynamite Duke (Europe, 03SEP89)",
    year: "1989",
    manufacturer: "Seibu Kaihatsu",
    driver_id: DRIVER_ID,
    screen: DYNDUKE_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &DYNDUKE_REGIONS,
};

static ROM_DYNDUKEA: RomSetDesc = RomSetDesc {
    shortname: "dyndukea",
    parent: Some("dynduke"),
    bios: None,
    description: "Dynamite Duke (Europe, 25JUL89)",
    year: "1989",
    manufacturer: "Seibu Kaihatsu",
    driver_id: DRIVER_ID,
    screen: DYNDUKE_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &DYNDUKEA_REGIONS,
};

static ROM_DYNDUKEJ: RomSetDesc = RomSetDesc {
    shortname: "dyndukej",
    parent: Some("dynduke"),
    bios: None,
    description: "Dynamite Duke (Japan, 03SEP89)",
    year: "1989",
    manufacturer: "Seibu Kaihatsu",
    driver_id: DRIVER_ID,
    screen: DYNDUKE_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &DYNDUKEJ_REGIONS,
};

static ROM_DYNDUKEJA: RomSetDesc = RomSetDesc {
    shortname: "dyndukeja",
    parent: Some("dynduke"),
    bios: None,
    description: "Dynamite Duke (Japan, 25JUL89)",
    year: "1989",
    manufacturer: "Seibu Kaihatsu",
    driver_id: DRIVER_ID,
    screen: DYNDUKE_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &DYNDUKEJA_REGIONS,
};

static ROM_DYNDUKEU: RomSetDesc = RomSetDesc {
    shortname: "dyndukeu",
    parent: Some("dynduke"),
    bios: None,
    description: "Dynamite Duke (US, 25JUL89)",
    year: "1989",
    manufacturer: "Seibu Kaihatsu (Fabtek license)",
    driver_id: DRIVER_ID,
    screen: DYNDUKE_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &DYNDUKEU_REGIONS,
};

static ROM_DBLDYNJ: RomSetDesc = RomSetDesc {
    shortname: "dbldynj",
    parent: None,
    bios: None,
    description: "The Double Dynamites (Japan, 13NOV89)",
    year: "1989",
    manufacturer: "Seibu Kaihatsu",
    driver_id: DRIVER_ID,
    screen: DYNDUKE_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &DBLDYNJ_REGIONS,
};

static ROM_DBLDYNU: RomSetDesc = RomSetDesc {
    shortname: "dbldynu",
    parent: Some("dbldynj"),
    bios: None,
    description: "The Double Dynamites (US, 13NOV89)",
    year: "1989",
    manufacturer: "Seibu Kaihatsu (Fabtek license)",
    driver_id: DRIVER_ID,
    screen: DYNDUKE_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &DBLDYNU_REGIONS,
};

/// All static ROM set descriptors for *Dynamite Duke* and *The Double Dynamites*.
pub const ROM_SETS: &[&RomSetDesc] = &[
    &ROM_DYNDUKE,
    &ROM_DYNDUKEA,
    &ROM_DYNDUKEJ,
    &ROM_DYNDUKEJA,
    &ROM_DYNDUKEU,
    &ROM_DBLDYNJ,
    &ROM_DBLDYNU,
];
