//! Seibu Kaihatsu *D-Con* and *SD Gundam Psycho Salamander no Kyoui* arcade board driver.
//!
//! Hardware: Motorola 68000 (`10 MHz`) + Seibu Sound System (Z80 + YM3812 for `dcon`,
//! YM2151 for `sdgndmps` + OKI MSM6295 pin 7 low), Seibu CRTC (`SEI0160`), `SEI0211`
//! multi-tile sprite generator, 4 tilemap layers (`BG`, `MG`, `FG`, `TX`), and
//! 2048-entry `xBGR_555` palette (`320x224`).
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/seibu/dcon.cpp`, `src/mame/seibu/sei021x_sei0220_spr.cpp`
//! [BSD-3-Clause]).

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};

use super::common::{
    decode_gfx_layout, read_be_u16, state_u16_slice, write_be_u16, xbgr555_to_rgba,
};
use super::seibu_sound::{SeibuFm, SeibuSample, SeibuSound};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for *D-Con* / *SD Gundam Psycho Salamander no Kyoui*.
pub const DRIVER_ID: &str = "seibu_dcon";

/// Driver factory entry for *D-Con* hardware.
pub const DRIVER_FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Seibu D-Con / SD Gundam Psycho Salamander",
    create: create_driver,
};

const SCREEN_W: u32 = 320;
const SCREEN_H: u32 = 224;
const TOTAL_SCANLINES: usize = 262;
const REFRESH_HZ: f64 = 60.0;
const M68K_CLOCK_HZ: u32 = 10_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DconVariant {
    Dcon,
    Sdgndmps,
}

/// Complete *D-Con* / *SD Gundam Psycho Salamander* arcade board driver.
pub struct DconDriver {
    desc: &'static RomSetDesc,
    variant: DconVariant,
    cpu: M68kCpu,
    rom: Vec<u8>,
    work_ram: Vec<u8>,
    bg_vram: [u16; 0x400],
    fg_vram: [u16; 0x400],
    mg_vram: [u16; 0x400],
    tx_vram: [u16; 0x800],
    pal_ram: [u16; 0x800],
    palette: [[u8; 4]; 0x800],
    spriteram: [u16; 0x400],
    crtc_regs: [u16; 0x28],
    scrollram: [u16; 6],
    layer_en: u16,
    gfx_bank_select: usize,
    txtiles: Vec<u8>,
    bgtiles: Vec<u8>,
    fgtiles: Vec<u8>,
    mgtiles: Vec<u8>,
    sprites: Vec<u8>,
    prio_buf: Vec<u8>,
    vbl_irq: bool,
    sound: SeibuSound,
    dsw: u16,
    p1_p2: u16,
    system: u16,
    config: DriverConfig,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_out: Vec<i16>,
    audio_frac: f64,
}

impl DconDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = if rom_set.desc.shortname == "sdgndmps" {
            DconVariant::Sdgndmps
        } else {
            DconVariant::Dcon
        };

        let rom = rom_set.region("maincpu").ok_or("missing maincpu region")?.to_vec();
        let tx_raw = rom_set.region("txtiles").ok_or("missing txtiles region")?;
        let bg_raw = rom_set.region("bgtiles").ok_or("missing bgtiles region")?;
        let fg_raw = rom_set.region("fgtiles").ok_or("missing fgtiles region")?;
        let mg_raw = rom_set.region("mgtiles").ok_or("missing mgtiles region")?;
        let spr_raw = rom_set.region("sprites").ok_or("missing sprites region")?;

        let tx_half = 0x10000 * 8;
        let txtiles = decode_gfx_layout(
            tx_raw,
            8,
            8,
            tx_raw.len() / 32,
            &[0, 4, tx_half, tx_half + 4],
            &[3, 2, 1, 0, 11, 10, 9, 8],
            &[0, 16, 32, 48, 64, 80, 96, 112],
            128,
        );

        let tx_off = [3, 2, 1, 0, 19, 18, 17, 16, 515, 514, 513, 512, 531, 530, 529, 528];
        let ty_off = [0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480];
        let bgtiles = decode_gfx_layout(
            bg_raw,
            16,
            16,
            bg_raw.len() / 128,
            &[8, 12, 0, 4],
            &tx_off,
            &ty_off,
            1024,
        );
        let fgtiles = decode_gfx_layout(
            fg_raw,
            16,
            16,
            fg_raw.len() / 128,
            &[8, 12, 0, 4],
            &tx_off,
            &ty_off,
            1024,
        );
        let mgtiles = decode_gfx_layout(
            mg_raw,
            16,
            16,
            mg_raw.len() / 128,
            &[8, 12, 0, 4],
            &tx_off,
            &ty_off,
            1024,
        );
        let sprites = decode_gfx_layout(
            spr_raw,
            16,
            16,
            spr_raw.len() / 128,
            &[8, 12, 0, 4],
            &tx_off,
            &ty_off,
            1024,
        );

        // Rearrange 64 KiB audio EPROM (ROM_LOAD / ROM_CONTINUE / ROM_COPY)
        let audio_raw = rom_set.region("audiocpu").ok_or("missing audiocpu region")?;
        let mut audio_rom = vec![0xFFu8; 0x20000];
        if audio_raw.len() >= 0x10000 {
            audio_rom[0x00000..0x08000].copy_from_slice(&audio_raw[0x00000..0x08000]);
            audio_rom[0x10000..0x18000].copy_from_slice(&audio_raw[0x08000..0x10000]);
            audio_rom[0x18000..0x20000].copy_from_slice(&audio_raw[0x00000..0x08000]);
        }
        let oki_rom = rom_set.region("oki").unwrap_or(&[]).to_vec();

        let sound = match variant {
            DconVariant::Dcon => SeibuSound::new(
                4_000_000,
                audio_rom,
                false,
                false,
                SeibuFm::ym3812(4_000_000),
                SeibuSample::oki6295(oki_rom, 1_320_000, false),
            ),
            DconVariant::Sdgndmps => SeibuSound::new(
                3_579_545,
                audio_rom,
                false,
                false,
                SeibuFm::ym2151(3_579_545),
                SeibuSample::oki6295(oki_rom, 1_250_000, false),
            ),
        };

        let mut drv = Self {
            desc: rom_set.desc,
            variant,
            cpu: M68kCpu::new(),
            rom,
            work_ram: vec![0; 0xC000],
            bg_vram: [0; 0x400],
            fg_vram: [0; 0x400],
            mg_vram: [0; 0x400],
            tx_vram: [0; 0x800],
            pal_ram: [0; 0x800],
            palette: [[0, 0, 0, 0xFF]; 0x800],
            spriteram: [0; 0x400],
            crtc_regs: [0; 0x28],
            scrollram: [0; 6],
            layer_en: 0,
            gfx_bank_select: 0,
            txtiles,
            bgtiles,
            fgtiles,
            mgtiles,
            sprites,
            prio_buf: vec![0; (SCREEN_W * SCREEN_H) as usize],
            vbl_irq: false,
            sound,
            dsw: match variant {
                DconVariant::Dcon => 0xFFFF,
                DconVariant::Sdgndmps => 0xCFFF,
            },
            p1_p2: 0xFFFF,
            system: 0xFFFF,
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
        let mut p12 = 0xFFFFu16;
        if p1.has(ArcadePad::UP) {
            p12 &= !0x0001;
        }
        if p1.has(ArcadePad::DOWN) {
            p12 &= !0x0002;
        }
        if p1.has(ArcadePad::LEFT) {
            p12 &= !0x0004;
        }
        if p1.has(ArcadePad::RIGHT) {
            p12 &= !0x0008;
        }
        if p1.has(ArcadePad::BTN1) {
            p12 &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) {
            p12 &= !0x0020;
        }
        if p2.has(ArcadePad::UP) {
            p12 &= !0x0100;
        }
        if p2.has(ArcadePad::DOWN) {
            p12 &= !0x0200;
        }
        if p2.has(ArcadePad::LEFT) {
            p12 &= !0x0400;
        }
        if p2.has(ArcadePad::RIGHT) {
            p12 &= !0x0800;
        }
        if p2.has(ArcadePad::BTN1) {
            p12 &= !0x1000;
        }
        if p2.has(ArcadePad::BTN2) {
            p12 &= !0x2000;
        }
        self.p1_p2 = p12;

        let mut sys = 0xFFFFu16;
        if p1.has(ArcadePad::START) {
            sys &= !0x0001;
        }
        if p2.has(ArcadePad::START) {
            sys &= !0x0010;
        }
        if p1.has(ArcadePad::SERVICE) || input.service_active {
            sys &= !0x1000;
        }
        if self.variant == DconVariant::Sdgndmps && p1.has(ArcadePad::TEST) {
            sys &= !0x0100;
        }
        self.system = sys;

        self.sound.set_coins(p1.has(ArcadePad::COIN), p2.has(ArcadePad::COIN));
    }

    fn crtc_write(&mut self, word_off: usize, val: u16) {
        if word_off < self.crtc_regs.len() {
            self.crtc_regs[word_off] = val;
        }
        match word_off {
            0x0E => self.layer_en = val,
            0x10..=0x15 => self.scrollram[word_off - 0x10] = val,
            _ => {}
        }
    }

    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);
        self.prio_buf.fill(0);

        let stride = self.fb.width() as usize;
        let vis_y0 = match self.variant {
            DconVariant::Dcon => 0i32,
            DconVariant::Sdgndmps => 16i32,
        };
        let x_add = match self.variant {
            DconVariant::Dcon => 0i32,
            DconVariant::Sdgndmps => 128i32,
        };

        let bg_num = (self.bgtiles.len() / 256).max(1);
        let mg_num = (self.mgtiles.len() / 256).max(1);
        let fg_num = (self.fgtiles.len() / 256).max(1);
        let tx_num = (self.txtiles.len() / 64).max(1);
        let spr_num = (self.sprites.len() / 256).max(1);

        let rgba = self.fb.rgba_mut();

        // Background (32x32 of 16x16, opaque, pal base 1024 + 0)
        if (self.layer_en & 0x01) == 0 {
            let sx0 = i32::from(self.scrollram[0]) + x_add;
            let sy0 = i32::from(self.scrollram[1]);
            for sy in 0..(SCREEN_H as usize) {
                let my = (sy as i32 + vis_y0 + sy0) & 0x1FF;
                let ty = (my >> 4) as usize;
                let py = (my & 15) as usize;
                let row = sy * stride;
                for sx in 0..(SCREEN_W as usize) {
                    let mx = (sx as i32 + sx0) & 0x1FF;
                    let tx = (mx >> 4) as usize;
                    let px = (mx & 15) as usize;
                    let word = self.bg_vram[(ty << 5) | tx];
                    let code = usize::from(word & 0xFFF) % bg_num;
                    let color = usize::from(word >> 12);
                    let pen = self.bgtiles[code * 256 + py * 16 + px];
                    let pal_idx = 1024 + color * 16 + usize::from(pen);
                    let off = (row + sx) * 4;
                    rgba[off..off + 4].copy_from_slice(&self.palette[pal_idx & 0x7FF]);
                }
            }
        }

        // Midground (32x32 of 16x16, prio 1, pal base 1024 + 256, trans pen 15)
        if (self.layer_en & 0x02) == 0 {
            let sx0 = i32::from(self.scrollram[2]) + x_add;
            let sy0 = i32::from(self.scrollram[3]);
            for sy in 0..(SCREEN_H as usize) {
                let my = (sy as i32 + vis_y0 + sy0) & 0x1FF;
                let ty = (my >> 4) as usize;
                let py = (my & 15) as usize;
                let row = sy * stride;
                for sx in 0..(SCREEN_W as usize) {
                    let mx = (sx as i32 + sx0) & 0x1FF;
                    let tx = (mx >> 4) as usize;
                    let px = (mx & 15) as usize;
                    let word = self.mg_vram[(ty << 5) | tx];
                    let code = (usize::from(word & 0xFFF) | self.gfx_bank_select) % mg_num;
                    let color = usize::from(word >> 12);
                    let pen = self.mgtiles[code * 256 + py * 16 + px];
                    if pen != 15 {
                        let idx = row + sx;
                        self.prio_buf[idx] = 1;
                        let pal_idx = 1024 + 256 + color * 16 + usize::from(pen);
                        let off = idx * 4;
                        rgba[off..off + 4].copy_from_slice(&self.palette[pal_idx & 0x7FF]);
                    }
                }
            }
        }

        // Foreground (32x32 of 16x16, prio 2, pal base 1024 + 512, trans pen 15)
        if (self.layer_en & 0x04) == 0 {
            let sx0 = i32::from(self.scrollram[4]) + x_add;
            let sy0 = i32::from(self.scrollram[5]);
            for sy in 0..(SCREEN_H as usize) {
                let my = (sy as i32 + vis_y0 + sy0) & 0x1FF;
                let ty = (my >> 4) as usize;
                let py = (my & 15) as usize;
                let row = sy * stride;
                for sx in 0..(SCREEN_W as usize) {
                    let mx = (sx as i32 + sx0) & 0x1FF;
                    let tx = (mx >> 4) as usize;
                    let px = (mx & 15) as usize;
                    let word = self.fg_vram[(ty << 5) | tx];
                    let code = usize::from(word & 0xFFF) % fg_num;
                    let color = usize::from(word >> 12);
                    let pen = self.fgtiles[code * 256 + py * 16 + px];
                    if pen != 15 {
                        let idx = row + sx;
                        self.prio_buf[idx] = 2;
                        let pal_idx = 1024 + 512 + color * 16 + usize::from(pen);
                        let off = idx * 4;
                        rgba[off..off + 4].copy_from_slice(&self.palette[pal_idx & 0x7FF]);
                    }
                }
            }
        }

        // Text layer (64x32 of 8x8, prio 4, pal base 1024 + 768, trans pen 15)
        if (self.layer_en & 0x08) == 0 {
            for sy in 0..(SCREEN_H as usize) {
                let my = (sy as i32 + vis_y0) & 0xFF;
                let ty = (my >> 3) as usize;
                let py = (my & 7) as usize;
                let row = sy * stride;
                for sx in 0..(SCREEN_W as usize) {
                    let mx = (sx as i32 + x_add) & 0x1FF;
                    let tx = (mx >> 3) as usize;
                    let px = (mx & 7) as usize;
                    let word = self.tx_vram[(ty << 6) | tx];
                    let code = usize::from(word & 0xFFF) % tx_num;
                    let color = usize::from(word >> 12);
                    let pen = self.txtiles[code * 64 + py * 8 + px];
                    if pen != 15 {
                        let idx = row + sx;
                        self.prio_buf[idx] = 4;
                        let pal_idx = 1024 + 768 + color * 16 + usize::from(pen);
                        let off = idx * 4;
                        rgba[off..off + 4].copy_from_slice(&self.palette[pal_idx & 0x7FF]);
                    }
                }
            }
        }

        // SEI0211 sprites (standard format, pal base 0, 64 color banks)
        if (self.layer_en & 0x10) == 0 {
            // MAME pri_cb: 0 -> 0xF0 (prio>=4 blocks), 1 -> 0xFC (prio>=2 blocks), 2 -> 0xFE (prio>=1 blocks), 3 -> 0
            for i in (0..self.spriteram.len()).step_by(4) {
                let attr = self.spriteram[i];
                if (attr & 0x8000) == 0 {
                    continue;
                }
                let flipx = (attr & 0x4000) != 0;
                let flipy = (attr & 0x2000) != 0;
                let sizex = usize::from((attr >> 10) & 7) + 1;
                let sizey = usize::from((attr >> 7) & 7) + 1;
                let color = usize::from(attr & 0x3F);
                let w1 = self.spriteram[i + 1];
                let pri = (w1 >> 14) & 3;
                let mut code = usize::from(w1 & 0x3FFF);
                let mut x = i32::from(self.spriteram[i + 2] & 0x1FF);
                let mut y = i32::from(self.spriteram[i + 3] & 0x1FF);
                if x >= 0x180 {
                    x -= 0x200;
                }
                if y >= 0x180 {
                    y -= 0x200;
                }
                y -= vis_y0;

                let pri_mask: u32 = match pri {
                    0 => 0xF0,
                    1 => 0xFC,
                    2 => 0xFE,
                    _ => 0x00,
                };

                for ax in 0..sizex {
                    for ay in 0..sizey {
                        let tx_pos = if flipx {
                            x + 16 * (sizex - ax - 1) as i32
                        } else {
                            x + 16 * ax as i32
                        };
                        let ty_pos = if flipy {
                            y + 16 * (sizey - ay - 1) as i32
                        } else {
                            y + 16 * ay as i32
                        };
                        let tile_base = (code % spr_num) * 256;
                        code += 1;
                        for py in 0..16usize {
                            let dy = ty_pos + py as i32;
                            if dy < 0 || dy >= SCREEN_H as i32 {
                                continue;
                            }
                            let sy_t = if flipy { 15 - py } else { py };
                            let dst_row = (dy as usize) * stride;
                            let src_row = tile_base + sy_t * 16;
                            for px in 0..16usize {
                                let dx = tx_pos + px as i32;
                                if dx < 0 || dx >= SCREEN_W as i32 {
                                    continue;
                                }
                                let sx_t = if flipx { 15 - px } else { px };
                                let pen = self.sprites[src_row + sx_t];
                                if pen == 15 {
                                    continue;
                                }
                                let idx = dst_row + dx as usize;
                                if ((1u32 << self.prio_buf[idx]) & pri_mask) != 0 {
                                    continue;
                                }
                                let pal_idx = color * 16 + usize::from(pen);
                                let off = idx * 4;
                                rgba[off..off + 4].copy_from_slice(&self.palette[pal_idx & 0x7FF]);
                            }
                        }
                    }
                }
            }
        }
    }

    fn rebuild_palette(&mut self) {
        for (dst, &raw) in self.palette.iter_mut().zip(self.pal_ram.iter()) {
            *dst = xbgr555_to_rgba(raw);
        }
    }
}

impl M68kBus for DconDriver {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x000000..=0x07FFFF => self.rom.get(a as usize).copied().unwrap_or(0xFF),
            0x080000..=0x08FFFF | 0x0C0000..=0x0C004F | 0x0E0000..=0x0E0005 => {
                let w = self.read_word(a & !1, at);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0A0000..=0x0A000F if (a & 1) == 1 => {
                let off = ((a >> 1) & 7) as u8;
                if self.variant == DconVariant::Sdgndmps && off == 5 {
                    1
                } else {
                    self.sound.main_r(off)
                }
            }
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x000000..=0x07FFFE => read_be_u16(&self.rom, a as usize),
            0x080000..=0x08BFFE => read_be_u16(&self.work_ram, (a - 0x080000) as usize),
            0x08C000..=0x08C7FE => self.bg_vram[((a - 0x08C000) >> 1) as usize],
            0x08C800..=0x08CFFE => self.fg_vram[((a - 0x08C800) >> 1) as usize],
            0x08D000..=0x08D7FE => self.mg_vram[((a - 0x08D000) >> 1) as usize],
            0x08D800..=0x08E7FE => self.tx_vram[((a - 0x08D800) >> 1) as usize],
            0x08E800..=0x08F7FE => self.pal_ram[((a - 0x08E800) >> 1) as usize],
            0x08F800..=0x08FFFE => self.spriteram[((a - 0x08F800) >> 1) as usize],
            0x0A0000..=0x0A000E => {
                let off = ((a >> 1) & 7) as u8;
                let lo = if self.variant == DconVariant::Sdgndmps && off == 5 {
                    1
                } else {
                    self.sound.main_r(off)
                };
                0xFF00 | u16::from(lo)
            }
            0x0C0000..=0x0C004E => {
                self.crtc_regs.get(((a - 0x0C0000) >> 1) as usize).copied().unwrap_or(0)
            }
            0x0E0000 => self.dsw,
            0x0E0002 => self.p1_p2,
            0x0E0004 => self.system,
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x080000..=0x08FFFF | 0x0C0000..=0x0C004F => {
                let even = a & !1;
                let old = self.read_word(even, at);
                let new_w = if (a & 1) == 0 {
                    (old & 0x00FF) | (u16::from(val) << 8)
                } else {
                    (old & 0xFF00) | u16::from(val)
                };
                self.write_word(even, new_w, at);
            }
            0x09D000..=0x09D7FF => {
                if (a & 1) == 1 {
                    self.gfx_bank_select = if (val & 1) != 0 { 0x1000 } else { 0 };
                }
            }
            0x0A0000..=0x0A000F if (a & 1) == 1 => {
                self.sound.main_w(((a >> 1) & 7) as u8, val);
            }
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x080000..=0x08BFFE => write_be_u16(&mut self.work_ram, (a - 0x080000) as usize, val),
            0x08C000..=0x08C7FE => self.bg_vram[((a - 0x08C000) >> 1) as usize] = val,
            0x08C800..=0x08CFFE => self.fg_vram[((a - 0x08C800) >> 1) as usize] = val,
            0x08D000..=0x08D7FE => self.mg_vram[((a - 0x08D000) >> 1) as usize] = val,
            0x08D800..=0x08E7FE => self.tx_vram[((a - 0x08D800) >> 1) as usize] = val,
            0x08E800..=0x08F7FE => {
                let idx = ((a - 0x08E800) >> 1) as usize;
                self.pal_ram[idx] = val;
                self.palette[idx] = xbgr555_to_rgba(val);
            }
            0x08F800..=0x08FFFE => self.spriteram[((a - 0x08F800) >> 1) as usize] = val,
            0x09D000..=0x09D7FE => self.gfx_bank_select = if (val & 1) != 0 { 0x1000 } else { 0 },
            0x0A0000..=0x0A000E => self.sound.main_w(((a >> 1) & 7) as u8, val as u8),
            0x0C0000..=0x0C004E => self.crtc_write(((a - 0x0C0000) >> 1) as usize, val),
            _ => {}
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.vbl_irq { 4 } else { 0 }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.vbl_irq = false;
        None
    }
}

impl ArcadeDriver for DconDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.variant {
            DconVariant::Dcon => {
                "M68000 @ 10 MHz | Z80 + YM3812 + OKI6295 | SEI0211 | 320x224".to_owned()
            }
            DconVariant::Sdgndmps => {
                "M68000 @ 10 MHz | Z80 + YM2151 + OKI6295 | SEI0211 | 320x224".to_owned()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.sound.begin_frame();

        let speed_pct = self.config.cpu_speed_percent.clamp(50, 200);
        // Frames start at VBLANK (`dcon.cpp`) with the held vblank IRQ, none at power on; the
        // 68000 runs on the frame grid.
        let (m68k_start, m68k_end) = crate::frame::bounds_rate(
            self.cpu.cycles(),
            u64::from(M68K_CLOCK_HZ) * u64::from(speed_pct) / 100,
            60,
            1,
        );
        let m68k_span = m68k_end as i64 - m68k_start;
        if m68k_start >= 0 {
            self.vbl_irq = true;
            self.cpu.invalidate_irq_cache();
        }
        let z80_per_frame = (f64::from(self.sound.z80_clock_hz) / REFRESH_HZ) as u64;

        let mut z80_done = 0u64;

        for line in 0..TOTAL_SCANLINES {
            let until =
                (m68k_start + m68k_span * (line as i64 + 1) / TOTAL_SCANLINES as i64) as u64;
            let mut cpu = std::mem::take(&mut self.cpu);
            cpu.run(self, until);
            self.cpu = cpu;

            let z80_target = (z80_per_frame * (line as u64 + 1)) / (TOTAL_SCANLINES as u64);
            let z80_step = z80_target.saturating_sub(z80_done) as u32;
            z80_done = z80_target;
            self.sound.step_cycles(z80_step, render_audio);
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
            let fm = if self.variant == DconVariant::Sdgndmps { 0.50 } else { 1.0 };
            self.sound.mix_into(&mut self.mixer, fm, 0.40);
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        }
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.bg_vram.fill(0);
        self.fg_vram.fill(0);
        self.mg_vram.fill(0);
        self.tx_vram.fill(0);
        self.pal_ram.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.spriteram.fill(0);
        self.crtc_regs.fill(0);
        self.scrollram.fill(0);
        self.layer_en = 0;
        self.gfx_bank_select = 0;
        self.vbl_irq = false;
        let mut cpu = std::mem::take(&mut self.cpu);
        cpu.reset(self);
        self.cpu = cpu;
        self.sound.reset();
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
        match self.variant {
            DconVariant::Dcon => {
                self.dsw = 0xFFFF;
            }
            DconVariant::Sdgndmps => {
                let mut dsw: u16 = 0xCFFF; // Demo sounds ON, Continue ON, 3 lives, Normal
                if config.free_play {
                    dsw &= !0x00F0;
                }
                match config.difficulty {
                    Difficulty::Default => {}
                    Difficulty::Easiest | Difficulty::Easy => dsw = (dsw & !0x0C00) | 0x0800,
                    Difficulty::Normal => dsw = (dsw & !0x0C00) | 0x0C00,
                    Difficulty::Hard => dsw = (dsw & !0x0C00) | 0x0400,
                    Difficulty::Hardest => dsw &= !0x0C00,
                }
                self.dsw = dsw;
            }
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.work_ram.state(io);
        state_u16_slice(&mut self.bg_vram, io);
        state_u16_slice(&mut self.fg_vram, io);
        state_u16_slice(&mut self.mg_vram, io);
        state_u16_slice(&mut self.tx_vram, io);
        state_u16_slice(&mut self.pal_ram, io);
        state_u16_slice(&mut self.spriteram, io);
        state_u16_slice(&mut self.crtc_regs, io);
        state_u16_slice(&mut self.scrollram, io);
        self.layer_en.state(io);
        let mut bank = self.gfx_bank_select as u32;
        bank.state(io);
        self.gfx_bank_select = bank as usize;
        self.vbl_irq.state(io);
        self.sound.state(io);
        self.mixer.state(io);
        self.audio_frac.state(io);
        if io.loading() {
            self.rebuild_palette();
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(DconDriver::new(rom_set, config)?))
}

// ---------------------------------------------------------------------------
// ROM manifests (from MAME mame0289 src/mame/seibu/dcon.cpp)
// ---------------------------------------------------------------------------

const DCON_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

static DCON_REGIONS: [RomRegionDesc; 8] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "p0-0",
                size: 0x20000,
                crc32: 0xA767_EC15,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "p0-1",
                size: 0x20000,
                crc32: 0xA7EF_A091,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "p1-0",
                size: 0x20000,
                crc32: 0x3EC1_EF7D,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "p1-1",
                size: 0x20000,
                crc32: 0x4B8D_E320,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: &[RomEntry {
            name: "fmsnd",
            size: 0x10000,
            crc32: 0x5045_0FAA,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "fix0",
                size: 0x10000,
                crc32: 0xAB30_061F,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "fix1",
                size: 0x10000,
                crc32: 0xA058_2115,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "bg1",
            size: 0x80000,
            crc32: 0xEAC4_3283,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "bg3",
            size: 0x80000,
            crc32: 0x1408_A1E0,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "mgtiles",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "bg2",
            size: 0x80000,
            crc32: 0x0186_4EB6,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "obj0",
                size: 0x80000,
                crc32: 0xC3AF_37DB,
                offset: 0x000000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "obj1",
                size: 0x80000,
                crc32: 0xBE1F_53BA,
                offset: 0x080000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "obj2",
                size: 0x80000,
                crc32: 0x24E0_B51C,
                offset: 0x100000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "obj3",
                size: 0x80000,
                crc32: 0x5274_F02D,
                offset: 0x180000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pcm",
            size: 0x20000,
            crc32: 0xD213_3B85,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
];

static SDGNDMPS_REGIONS: [RomRegionDesc; 8] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "911-a01.25",
                size: 0x20000,
                crc32: 0x3362_915D,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "911-a02.29",
                size: 0x20000,
                crc32: 0xFBC7_8285,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "911-a03.27",
                size: 0x20000,
                crc32: 0x6C24_B4F2,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "911-a04.28",
                size: 0x20000,
                crc32: 0x6FF9_D716,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: &[RomEntry {
            name: "911-a05.010",
            size: 0x10000,
            crc32: 0x9045_5406,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "911-a08.66",
                size: 0x10000,
                crc32: 0xE7E0_4823,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "911-a07.73",
                size: 0x10000,
                crc32: 0x6F40_D4A9,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "911-a12.63",
            size: 0x80000,
            crc32: 0x8976_BBB6,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "911-a11.65",
            size: 0x80000,
            crc32: 0x3F3B_7810,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "mgtiles",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "911-a13.64",
            size: 0x100000,
            crc32: 0xF38A_584A,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "911-a10.73",
                size: 0x100000,
                crc32: 0x80E3_41FB,
                offset: 0x000000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "911-a09.74",
                size: 0x100000,
                crc32: 0x98F3_4519,
                offset: 0x100000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "911-a06.97",
            size: 0x40000,
            crc32: 0x12C7_9440,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
];

static ROM_DCON: RomSetDesc = RomSetDesc {
    shortname: "dcon",
    parent: None,
    bios: None,
    description: "D-Con",
    year: "1992",
    manufacturer: "Success",
    driver_id: DRIVER_ID,
    screen: DCON_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &DCON_REGIONS,
};

static ROM_SDGNDMPS: RomSetDesc = RomSetDesc {
    shortname: "sdgndmps",
    parent: None,
    bios: None,
    description: "SD Gundam Psycho Salamander no Kyoui",
    year: "1991",
    manufacturer: "Banpresto / Bandai",
    driver_id: DRIVER_ID,
    screen: DCON_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &SDGNDMPS_REGIONS,
};

/// All static ROM set descriptors for *D-Con* and *SD Gundam Psycho Salamander no Kyoui*.
pub const ROM_SETS: &[&RomSetDesc] = &[&ROM_DCON, &ROM_SDGNDMPS];
