//! Seibu Kaihatsu / TAD Corporation *Blood Bros.* and *Sky Smasher* arcade board driver.
//!
//! Hardware: Motorola 68000 (`10 MHz`) + Seibu Sound System (Z80 @ `3.579545 MHz` +
//! YM3812 + OKI MSM6295 @ `1 MHz`), Seibu CRTC (`SEI0160`), `SEI0210` multi-tile
//! sprite generator with priority masking, and 3 tilemap layers (`BG`, `FG`, `TX`).
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/seibu/bloodbro.cpp`, `src/mame/seibu/sei021x_sei0220_spr.cpp`
//! [BSD-3-Clause]).

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};

use super::common::{
    blit_tile, decode_gfx_layout, read_be_u16, state_u16_slice, write_be_u16, xbgr444_to_rgba,
};
use super::seibu_sound::{SeibuFm, SeibuSample, SeibuSound};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for *Blood Bros.* / *Sky Smasher*.
pub const DRIVER_ID: &str = "seibu_bloodbro";

/// Driver factory entry for *Blood Bros.* / *Sky Smasher* hardware.
pub const DRIVER_FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Seibu / TAD Blood Bros. / Sky Smasher",
    create: create_driver,
};

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const TOTAL_SCANLINES: usize = 262;
const VIS_Y_START: usize = 16;
const REFRESH_HZ: f64 = 59.39;
const M68K_CLOCK_HZ: u32 = 10_000_000;
const Z80_CLOCK_HZ: u32 = 3_579_545;
const OKI_CLOCK_HZ: u32 = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BloodbroVariant {
    Bloodbro,
    Skysmash,
}

/// Complete *Blood Bros.* / *Sky Smasher* arcade board driver.
pub struct BloodbroDriver {
    desc: &'static RomSetDesc,
    variant: BloodbroVariant,
    cpu: M68kCpu,
    rom: Vec<u8>,
    work_ram: Vec<u8>,
    spriteram: [u16; 0x800],
    bg_vram: [u16; 0x200],
    fg_vram: [u16; 0x200],
    tx_vram: [u16; 0x400],
    pal_ram: [u16; 0x800],
    palette: [[u8; 4]; 0x800],
    crtc_regs: [u16; 0x28],
    scrollram: [u16; 6],
    layer_en: u16,
    txtiles: Vec<u8>,
    bgtiles: Vec<u8>,
    sprites: Vec<u8>,
    fg_mask: Vec<u8>,
    vbl_irq: bool,
    sound: SeibuSound,
    dsw: u16,
    in0: u16,
    in1: u16,
    config: DriverConfig,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_out: Vec<i16>,
    audio_frac: f64,
}

impl BloodbroDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = if rom_set.desc.shortname == "skysmash" {
            BloodbroVariant::Skysmash
        } else {
            BloodbroVariant::Bloodbro
        };

        let rom = rom_set.region("maincpu").ok_or("missing maincpu region")?.to_vec();
        let tx_raw = rom_set.region("txtiles").ok_or("missing txtiles region")?;
        let bg_raw = rom_set.region("bgtiles").ok_or("missing bgtiles region")?;
        let spr_raw = rom_set.region("sprites").ok_or("missing sprites region")?;

        let tx_half = (tx_raw.len() / 2) * 8;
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

        let spr_x = [3, 2, 1, 0, 19, 18, 17, 16, 515, 514, 513, 512, 531, 530, 529, 528];
        let spr_y = [0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480];
        let bgtiles = decode_gfx_layout(
            bg_raw,
            16,
            16,
            bg_raw.len() / 128,
            &[8, 12, 0, 4],
            &spr_x,
            &spr_y,
            1024,
        );
        let sprites = decode_gfx_layout(
            spr_raw,
            16,
            16,
            spr_raw.len() / 128,
            &[8, 12, 0, 4],
            &spr_x,
            &spr_y,
            1024,
        );

        // Rearrange 64 KiB audio EPROM according to MAME ROM_LOAD / ROM_CONTINUE / ROM_COPY:
        // [0x00000..0x08000] = raw[0..0x8000]
        // [0x10000..0x18000] = raw[0x8000..0x10000]
        // [0x18000..0x20000] = raw[0..0x8000]
        let audio_raw = rom_set.region("audiocpu").ok_or("missing audiocpu region")?;
        let mut audio_rom = vec![0xFFu8; 0x20000];
        if audio_raw.len() >= 0x10000 {
            audio_rom[0x00000..0x08000].copy_from_slice(&audio_raw[0x00000..0x08000]);
            audio_rom[0x10000..0x18000].copy_from_slice(&audio_raw[0x08000..0x10000]);
            audio_rom[0x18000..0x20000].copy_from_slice(&audio_raw[0x00000..0x08000]);
        } else {
            let n = audio_raw.len().min(audio_rom.len());
            audio_rom[..n].copy_from_slice(&audio_raw[..n]);
        }
        let oki_rom = rom_set.region("oki").unwrap_or(&[]).to_vec();

        let sound = SeibuSound::new(
            Z80_CLOCK_HZ,
            audio_rom,
            false,
            false,
            SeibuFm::ym3812(Z80_CLOCK_HZ),
            SeibuSample::oki6295(oki_rom, OKI_CLOCK_HZ, true),
        );

        let mut drv = Self {
            desc: rom_set.desc,
            variant,
            cpu: M68kCpu::new(),
            rom,
            work_ram: vec![0; 0x10000],
            spriteram: [0; 0x800],
            bg_vram: [0; 0x200],
            fg_vram: [0; 0x200],
            tx_vram: [0; 0x400],
            pal_ram: [0; 0x800],
            palette: [[0, 0, 0, 0xFF]; 0x800],
            crtc_regs: [0; 0x28],
            scrollram: [0; 6],
            layer_en: 0,
            txtiles,
            bgtiles,
            sprites,
            fg_mask: vec![0; (SCREEN_W * SCREEN_H) as usize],
            vbl_irq: false,
            sound,
            dsw: 0xFFFF,
            in0: 0xFFFF,
            in1: 0xFFFF,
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
        let mut in0 = 0xFFFFu16;
        if p1.has(ArcadePad::UP) {
            in0 &= !0x0001;
        }
        if p1.has(ArcadePad::DOWN) {
            in0 &= !0x0002;
        }
        if p1.has(ArcadePad::LEFT) {
            in0 &= !0x0004;
        }
        if p1.has(ArcadePad::RIGHT) {
            in0 &= !0x0008;
        }
        if p1.has(ArcadePad::BTN1) {
            in0 &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) {
            in0 &= !0x0020;
        }
        if self.variant == BloodbroVariant::Bloodbro && p1.has(ArcadePad::BTN3) {
            in0 &= !0x0040;
        }
        if p2.has(ArcadePad::UP) {
            in0 &= !0x0100;
        }
        if p2.has(ArcadePad::DOWN) {
            in0 &= !0x0200;
        }
        if p2.has(ArcadePad::LEFT) {
            in0 &= !0x0400;
        }
        if p2.has(ArcadePad::RIGHT) {
            in0 &= !0x0800;
        }
        if p2.has(ArcadePad::BTN1) {
            in0 &= !0x1000;
        }
        if p2.has(ArcadePad::BTN2) {
            in0 &= !0x2000;
        }
        if self.variant == BloodbroVariant::Bloodbro && p2.has(ArcadePad::BTN3) {
            in0 &= !0x4000;
        }
        self.in0 = in0;

        let mut in1 = 0xFFFFu16;
        if p1.has(ArcadePad::START) {
            in1 &= !0x0001;
        }
        if p2.has(ArcadePad::START) {
            in1 &= !0x0010;
        }
        if p1.has(ArcadePad::SERVICE) || input.service_active {
            in1 &= !0x1000;
        }
        self.in1 = in1;

        self.sound.set_coins(p1.has(ArcadePad::COIN), p2.has(ArcadePad::COIN));
    }

    fn crtc_map_offset(&self, word_off: usize) -> usize {
        if self.variant == BloodbroVariant::Skysmash {
            // Swap bits 3 and 4 of word offset (byte offset bits 4 and 5: 0x10..0x1F <-> 0x20..0x2F)
            let b3 = (word_off >> 3) & 1;
            let b4 = (word_off >> 4) & 1;
            (word_off & !0x18) | (b3 << 4) | (b4 << 3)
        } else {
            word_off
        }
    }

    fn crtc_read(&self, word_off: usize) -> u16 {
        let off = self.crtc_map_offset(word_off);
        self.crtc_regs.get(off).copied().unwrap_or(0)
    }

    fn crtc_write(&mut self, word_off: usize, val: u16) {
        let off = self.crtc_map_offset(word_off);
        if off < self.crtc_regs.len() {
            self.crtc_regs[off] = val;
        }
        match off {
            0x0E => self.layer_en = val,                     // byte offset 0x1C
            0x10..=0x15 => self.scrollram[off - 0x10] = val, // byte offset 0x20..0x2A
            _ => {}
        }
    }

    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);
        self.fg_mask.fill(0);

        let stride = self.fb.width() as usize;
        let bg_num = (self.bgtiles.len() / 256).max(1);

        // Background layer (32x16 of 16x16 tiles = 512x256, opaque, pal base 0x40*16)
        if (self.layer_en & 0x01) == 0 {
            let sx0 = i32::from(self.scrollram[0]);
            let sy0 = i32::from(self.scrollram[1]);
            let rgba = self.fb.rgba_mut();
            for sy in 0..(SCREEN_H as usize) {
                let my = ((sy + VIS_Y_START) as i32 + sy0) & 0xFF;
                let ty = (my >> 4) as usize;
                let py = (my & 15) as usize;
                let row = sy * stride;
                for sx in 0..(SCREEN_W as usize) {
                    let mx = (sx as i32 + sx0) & 0x1FF;
                    let tx = (mx >> 4) as usize;
                    let px = (mx & 15) as usize;
                    let word = self.bg_vram[(ty << 5) | tx];
                    let code = usize::from(word & 0xFFF) % bg_num;
                    let col = usize::from(word >> 12);
                    let pen = self.bgtiles[code * 256 + py * 16 + px];
                    let pal_idx = 0x40 * 16 + col * 16 + usize::from(pen);
                    let off = (row + sx) * 4;
                    rgba[off..off + 4].copy_from_slice(&self.palette[pal_idx & 0x7FF]);
                }
            }
        }

        // Foreground layer (32x16 of 16x16 tiles, code + 0x1000, pal base 0x50*16, pen 15 transparent)
        if (self.layer_en & 0x02) == 0 {
            let sx0 = i32::from(self.scrollram[2]);
            let sy0 = i32::from(self.scrollram[3]);
            let rgba = self.fb.rgba_mut();
            for sy in 0..(SCREEN_H as usize) {
                let my = ((sy + VIS_Y_START) as i32 + sy0) & 0xFF;
                let ty = (my >> 4) as usize;
                let py = (my & 15) as usize;
                let row = sy * stride;
                for sx in 0..(SCREEN_W as usize) {
                    let mx = (sx as i32 + sx0) & 0x1FF;
                    let tx = (mx >> 4) as usize;
                    let px = (mx & 15) as usize;
                    let word = self.fg_vram[(ty << 5) | tx];
                    let code = (usize::from(word & 0xFFF) + 0x1000) % bg_num;
                    let col = usize::from(word >> 12);
                    let pen = self.bgtiles[code * 256 + py * 16 + px];
                    if pen != 15 {
                        let idx = row + sx;
                        self.fg_mask[idx] = 1;
                        let pal_idx = 0x50 * 16 + col * 16 + usize::from(pen);
                        let off = idx * 4;
                        rgba[off..off + 4].copy_from_slice(&self.palette[pal_idx & 0x7FF]);
                    }
                }
            }
        }

        // SEI0210 alt-format sprites (0x1000 bytes = 512 sprites, 4 u16 each)
        if (self.layer_en & 0x10) == 0 {
            let spr_num = (self.sprites.len() / 256).max(1);
            let rgba = self.fb.rgba_mut();
            for i in (0..self.spriteram.len()).step_by(4) {
                let attr = self.spriteram[i];
                if (attr & 0x8000) != 0 {
                    continue;
                }
                let flipy = (attr & 0x4000) != 0;
                let flipx = (attr & 0x2000) != 0;
                let behind_fg = (attr & 0x0800) != 0;
                let sizex = usize::from((attr >> 7) & 7) + 1;
                let sizey = usize::from((attr >> 4) & 7) + 1;
                let color = usize::from(attr & 0x000F);
                let mut code = usize::from(self.spriteram[i + 1] & 0x1FFF);
                let mut x = i32::from(self.spriteram[i + 2] & 0x1FF);
                let mut y = i32::from(self.spriteram[i + 3] & 0x1FF);
                if x >= 0x180 {
                    x -= 0x200;
                }
                if y >= 0x180 {
                    y -= 0x200;
                }
                y -= VIS_Y_START as i32;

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
                                // The first sprite to cover a pixel keeps it, hidden behind the
                                // foreground or not (MAME `prio_transpen` marks the pixel 31).
                                if self.fg_mask[idx] == 2 {
                                    continue;
                                }
                                let hidden = behind_fg && self.fg_mask[idx] != 0;
                                self.fg_mask[idx] = 2;
                                if hidden {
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

        // Text layer (32x32 of 8x8 tiles, pal base 0x70*16, pen 15 transparent)
        if (self.layer_en & 0x08) == 0 {
            for ty in 0..32usize {
                for tx in 0..32usize {
                    let word = self.tx_vram[ty * 32 + tx];
                    let code = usize::from(word & 0xFFF);
                    let color = usize::from(word >> 12);
                    blit_tile(
                        &mut self.fb,
                        &self.txtiles,
                        8,
                        8,
                        code,
                        (tx as i32) * 8,
                        (ty as i32) * 8 - VIS_Y_START as i32,
                        false,
                        false,
                        0x70 * 16 + color * 16,
                        &self.palette,
                        15,
                    );
                }
            }
        }
    }

    fn rebuild_palette(&mut self) {
        for (dst, &raw) in self.palette.iter_mut().zip(self.pal_ram.iter()) {
            *dst = xbgr444_to_rgba(raw);
        }
    }
}

impl M68kBus for BloodbroDriver {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x000000..=0x07FFFF => self.rom.get(a as usize).copied().unwrap_or(0xFF),
            0x080000..=0x08FFFF => {
                let w = self.read_word(a & !1, at);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0A0000..=0x0A000F => {
                if (a & 1) == 1 {
                    self.sound.main_r(((a >> 1) & 7) as u8)
                } else {
                    0xFF
                }
            }
            0x0C0000..=0x0C004F | 0x0E0000..=0x0E0005 => {
                let w = self.read_word(a & !1, at);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x000000..=0x07FFFE => read_be_u16(&self.rom, a as usize),
            0x080000..=0x08AFFE => read_be_u16(&self.work_ram, (a - 0x080000) as usize),
            0x08B000..=0x08BFFE => self.spriteram[((a - 0x08B000) >> 1) as usize],
            0x08C000..=0x08C3FE => self.bg_vram[((a - 0x08C000) >> 1) as usize],
            0x08C400..=0x08CFFE => read_be_u16(&self.work_ram, (a - 0x080000) as usize),
            0x08D000..=0x08D3FE => self.fg_vram[((a - 0x08D000) >> 1) as usize],
            0x08D400..=0x08D7FE => read_be_u16(&self.work_ram, (a - 0x080000) as usize),
            0x08D800..=0x08DFFE => self.tx_vram[((a - 0x08D800) >> 1) as usize],
            0x08E000..=0x08E7FE => read_be_u16(&self.work_ram, (a - 0x080000) as usize),
            0x08E800..=0x08F7FE => self.pal_ram[((a - 0x08E800) >> 1) as usize],
            0x08F800..=0x08FFFE => read_be_u16(&self.work_ram, (a - 0x080000) as usize),
            0x0A0000..=0x0A000E => 0xFF00 | u16::from(self.sound.main_r(((a >> 1) & 7) as u8)),
            0x0C0000..=0x0C004E => self.crtc_read(((a - 0x0C0000) >> 1) as usize),
            0x0E0000 => self.dsw,
            0x0E0002 => self.in0,
            0x0E0004 => self.in1,
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x080000..=0x08FFFF => {
                let even = a & !1;
                let old = self.read_word(even, at);
                let new_w = if (a & 1) == 0 {
                    (old & 0x00FF) | (u16::from(val) << 8)
                } else {
                    (old & 0xFF00) | u16::from(val)
                };
                self.write_word(even, new_w, at);
            }
            0x0A0000..=0x0A000F => {
                if (a & 1) == 1 {
                    self.sound.main_w(((a >> 1) & 7) as u8, val);
                }
            }
            0x0C0000..=0x0C004F => {
                let even = a & !1;
                let old = self.crtc_read(((even - 0x0C0000) >> 1) as usize);
                let new_w = if (a & 1) == 0 {
                    (old & 0x00FF) | (u16::from(val) << 8)
                } else {
                    (old & 0xFF00) | u16::from(val)
                };
                self.crtc_write(((even - 0x0C0000) >> 1) as usize, new_w);
            }
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x080000..=0x08AFFE => write_be_u16(&mut self.work_ram, (a - 0x080000) as usize, val),
            0x08B000..=0x08BFFE => self.spriteram[((a - 0x08B000) >> 1) as usize] = val,
            0x08C000..=0x08C3FE => self.bg_vram[((a - 0x08C000) >> 1) as usize] = val,
            0x08C400..=0x08CFFE => write_be_u16(&mut self.work_ram, (a - 0x080000) as usize, val),
            0x08D000..=0x08D3FE => self.fg_vram[((a - 0x08D000) >> 1) as usize] = val,
            0x08D400..=0x08D7FE => write_be_u16(&mut self.work_ram, (a - 0x080000) as usize, val),
            0x08D800..=0x08DFFE => self.tx_vram[((a - 0x08D800) >> 1) as usize] = val,
            0x08E000..=0x08E7FE => write_be_u16(&mut self.work_ram, (a - 0x080000) as usize, val),
            0x08E800..=0x08F7FE => {
                let idx = ((a - 0x08E800) >> 1) as usize;
                self.pal_ram[idx] = val;
                self.palette[idx] = xbgr444_to_rgba(val);
            }
            0x08F800..=0x08FFFE => write_be_u16(&mut self.work_ram, (a - 0x080000) as usize, val),
            0x0A0000..=0x0A000E => self.sound.main_w(((a >> 1) & 7) as u8, val as u8),
            0x0C0000..=0x0C004E => self.crtc_write(((a - 0x0C0000) >> 1) as usize, val),
            _ => {}
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.vbl_irq {
            match self.variant {
                BloodbroVariant::Bloodbro => 4,
                BloodbroVariant::Skysmash => 2,
            }
        } else {
            0
        }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.vbl_irq = false;
        None
    }
}

impl ArcadeDriver for BloodbroDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "M68000 @ 10 MHz | Z80 + YM3812 + OKI6295 | SEI0210 + SEI0160 | 256x224".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.sound.begin_frame();

        let speed_pct = self.config.cpu_speed_percent.clamp(50, 200);
        // Frames start at VBLANK (`bloodbro.cpp`) with the held vblank IRQ, none at power on; the
        // 68000 runs on the frame grid.
        let (m68k_start, m68k_end) = crate::frame::bounds_rate(
            self.cpu.cycles(),
            u64::from(M68K_CLOCK_HZ) * u64::from(speed_pct) / 100,
            5939,
            100,
        );
        let m68k_span = m68k_end as i64 - m68k_start;
        if m68k_start >= 0 {
            self.vbl_irq = true;
            self.cpu.invalidate_irq_cache();
        }
        let z80_per_frame = (f64::from(Z80_CLOCK_HZ) / REFRESH_HZ) as u64;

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
            self.sound.mix_into(&mut self.mixer, 210, 210);
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        }
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.spriteram.fill(0);
        self.bg_vram.fill(0);
        self.fg_vram.fill(0);
        self.tx_vram.fill(0);
        self.pal_ram.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.crtc_regs.fill(0);
        self.scrollram.fill(0);
        self.layer_en = 0;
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
        let mut dsw: u16 = 0xFFFF;
        if config.free_play {
            // Mode 1 (bit 0 = 1), Coinage = 0x0000 (Free Play)
            dsw = (dsw & !0x001F) | 0x0001;
        }
        match (self.variant, config.difficulty) {
            (_, Difficulty::Default) => {}
            (BloodbroVariant::Bloodbro, Difficulty::Easiest | Difficulty::Easy) => {
                dsw = (dsw & !0x3000) | 0x2000;
            }
            (BloodbroVariant::Bloodbro, Difficulty::Normal) => {
                dsw = (dsw & !0x3000) | 0x3000;
            }
            (BloodbroVariant::Bloodbro, Difficulty::Hard) => {
                dsw = (dsw & !0x3000) | 0x1000;
            }
            (BloodbroVariant::Bloodbro, Difficulty::Hardest) => {
                dsw &= !0x3000;
            }
            (BloodbroVariant::Skysmash, Difficulty::Easiest | Difficulty::Easy) => {
                dsw &= !0x3000;
            }
            (BloodbroVariant::Skysmash, Difficulty::Normal) => {
                dsw = (dsw & !0x3000) | 0x3000;
            }
            (BloodbroVariant::Skysmash, Difficulty::Hard) => {
                dsw = (dsw & !0x3000) | 0x2000;
            }
            (BloodbroVariant::Skysmash, Difficulty::Hardest) => {
                dsw = (dsw & !0x3000) | 0x1000;
            }
        }
        self.dsw = dsw;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.work_ram.state(io);
        state_u16_slice(&mut self.spriteram, io);
        state_u16_slice(&mut self.bg_vram, io);
        state_u16_slice(&mut self.fg_vram, io);
        state_u16_slice(&mut self.tx_vram, io);
        state_u16_slice(&mut self.pal_ram, io);
        state_u16_slice(&mut self.crtc_regs, io);
        state_u16_slice(&mut self.scrollram, io);
        self.layer_en.state(io);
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
    Ok(Box::new(BloodbroDriver::new(rom_set, config)?))
}

// ---------------------------------------------------------------------------
// ROM manifests (from MAME mame0289 src/mame/seibu/bloodbro.cpp)
// ---------------------------------------------------------------------------

const BLOODBRO_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const SKYSMASH_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

const BB_AUDIO_REGION: RomRegionDesc = RomRegionDesc {
    name: "audiocpu",
    total_size: 0x10000,
    fill_byte: 0xFF,
    entries: &[RomEntry {
        name: "bb_07.u1016.6a",
        size: 0x10000,
        crc32: 0x411B_94E8,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const BB_TX_REGION: RomRegionDesc = RomRegionDesc {
    name: "txtiles",
    total_size: 0x20000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "bb_05.u061.6f",
            size: 0x10000,
            crc32: 0x04BA_6D19,
            offset: 0x00000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "bb_06.u063.6d",
            size: 0x10000,
            crc32: 0x7092_E35B,
            offset: 0x10000,
            flags: RomFlags::NONE,
        },
    ],
};

const BB_BG_REGION: RomRegionDesc = RomRegionDesc {
    name: "bgtiles",
    total_size: 0x100000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "blood_bros_bk__=c=1990_tad_corp.u064.4d",
        size: 0x100000,
        crc32: 0x1AA8_7EE6,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const BB_SPR_REGION: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x100000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "blood_bros_obj__=c=1990_tad_corp.u078.2n",
        size: 0x100000,
        crc32: 0xD27C_3952,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const BB_OKI_REGION: RomRegionDesc = RomRegionDesc {
    name: "oki",
    total_size: 0x40000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "bb_08.u095.5a",
        size: 0x20000,
        crc32: 0xDEB1_B975,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

static BLOODBRO_REGIONS: [RomRegionDesc; 6] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "2.u021.7n",
                size: 0x20000,
                crc32: 0x204D_CA6E,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "1.u022.8n",
                size: 0x20000,
                crc32: 0xAC67_19E7,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "4.u023.7l",
                size: 0x20000,
                crc32: 0xFD95_1C2C,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "3.u024.8l",
                size: 0x20000,
                crc32: 0x18D3_C460,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    BB_AUDIO_REGION,
    BB_TX_REGION,
    BB_BG_REGION,
    BB_SPR_REGION,
    BB_OKI_REGION,
];

static BLOODBROJ_REGIONS: [RomRegionDesc; 6] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "2j_a.u021.7n",
                size: 0x20000,
                crc32: 0xE8CA_21B8,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "1j_a.u022.8n",
                size: 0x20000,
                crc32: 0x6B28_CFC7,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "4.u023.7l",
                size: 0x20000,
                crc32: 0xFD95_1C2C,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "3.u024.8l",
                size: 0x20000,
                crc32: 0x18D3_C460,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    BB_AUDIO_REGION,
    BB_TX_REGION,
    BB_BG_REGION,
    BB_SPR_REGION,
    BB_OKI_REGION,
];

static BLOODBROJA_REGIONS: [RomRegionDesc; 6] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "2j.u021.7n",
                size: 0x20000,
                crc32: 0xC0FD_C3E4,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "1j.u022.8n",
                size: 0x20000,
                crc32: 0x2D7E_0FDF,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "4.u023.7l",
                size: 0x20000,
                crc32: 0xFD95_1C2C,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "3.u024.8l",
                size: 0x20000,
                crc32: 0x18D3_C460,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    BB_AUDIO_REGION,
    BB_TX_REGION,
    BB_BG_REGION,
    BB_SPR_REGION,
    BB_OKI_REGION,
];

static BLOODBROU_REGIONS: [RomRegionDesc; 6] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "2u.u021.7n",
                size: 0x20000,
                crc32: 0x4518_6BD3,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "1u.u022.8n",
                size: 0x20000,
                crc32: 0xF2CB_95C1,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "4.u023.7l",
                size: 0x20000,
                crc32: 0xFD95_1C2C,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "3.u024.8l",
                size: 0x20000,
                crc32: 0x18D3_C460,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    BB_AUDIO_REGION,
    BB_TX_REGION,
    BB_BG_REGION,
    BB_SPR_REGION,
    BB_OKI_REGION,
];

static BLOODBROK_REGIONS: [RomRegionDesc; 6] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "2k.u021.7n",
                size: 0x20000,
                crc32: 0xD65F_5E1F,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "1k.u022.8n",
                size: 0x20000,
                crc32: 0x3D4B_48FD,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "4.u023.7l",
                size: 0x20000,
                crc32: 0xFD95_1C2C,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "3.u024.8l",
                size: 0x20000,
                crc32: 0x18D3_C460,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: &[RomEntry {
            name: "u1016.6a",
            size: 0x10000,
            crc32: 0x4F46_2B4F,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    BB_TX_REGION,
    BB_BG_REGION,
    BB_SPR_REGION,
    BB_OKI_REGION,
];

static SKYSMASH_REGIONS: [RomRegionDesc; 6] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "rom5",
                size: 0x20000,
                crc32: 0x867F_9897,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "rom6",
                size: 0x20000,
                crc32: 0xE9C1_D308,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "rom7",
                size: 0x20000,
                crc32: 0xD209_DB4D,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "rom8",
                size: 0x20000,
                crc32: 0xD364_6728,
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
            name: "rom2",
            size: 0x10000,
            crc32: 0x75B1_94CF,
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
                name: "rom3",
                size: 0x10000,
                crc32: 0xFBB2_41BE,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rom4",
                size: 0x10000,
                crc32: 0xAD3C_DE81,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "rom9",
            size: 0x100000,
            crc32: 0xB0A5_EECF,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "rom10",
            size: 0x80000,
            crc32: 0x1BBC_DA5D,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "rom1",
            size: 0x20000,
            crc32: 0xE699_86F6,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
];

static ROM_BLOODBRO: RomSetDesc = RomSetDesc {
    shortname: "bloodbro",
    parent: None,
    bios: None,
    description: "Blood Bros. (World?)",
    year: "1990",
    manufacturer: "TAD Corporation",
    driver_id: DRIVER_ID,
    screen: BLOODBRO_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &BLOODBRO_REGIONS,
};

static ROM_BLOODBROJ: RomSetDesc = RomSetDesc {
    shortname: "bloodbroj",
    parent: Some("bloodbro"),
    bios: None,
    description: "Blood Bros. (Japan, rev A)",
    year: "1990",
    manufacturer: "TAD Corporation",
    driver_id: DRIVER_ID,
    screen: BLOODBRO_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &BLOODBROJ_REGIONS,
};

static ROM_BLOODBROJA: RomSetDesc = RomSetDesc {
    shortname: "bloodbroja",
    parent: Some("bloodbro"),
    bios: None,
    description: "Blood Bros. (Japan)",
    year: "1990",
    manufacturer: "TAD Corporation",
    driver_id: DRIVER_ID,
    screen: BLOODBRO_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &BLOODBROJA_REGIONS,
};

static ROM_BLOODBROU: RomSetDesc = RomSetDesc {
    shortname: "bloodbrou",
    parent: Some("bloodbro"),
    bios: None,
    description: "Blood Bros. (US)",
    year: "1990",
    manufacturer: "TAD Corporation (Fabtek license)",
    driver_id: DRIVER_ID,
    screen: BLOODBRO_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &BLOODBROU_REGIONS,
};

static ROM_BLOODBROK: RomSetDesc = RomSetDesc {
    shortname: "bloodbrok",
    parent: Some("bloodbro"),
    bios: None,
    description: "Blood Bros. (Korea)",
    year: "1990",
    manufacturer: "TAD Corporation",
    driver_id: DRIVER_ID,
    screen: BLOODBRO_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &BLOODBROK_REGIONS,
};

static ROM_SKYSMASH: RomSetDesc = RomSetDesc {
    shortname: "skysmash",
    parent: None,
    bios: None,
    description: "Sky Smasher",
    year: "1990",
    manufacturer: "Nihon System",
    driver_id: DRIVER_ID,
    screen: SKYSMASH_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &SKYSMASH_REGIONS,
};

/// All static ROM set descriptors for *Blood Bros.* and *Sky Smasher*.
pub const ROM_SETS: &[&RomSetDesc] = &[
    &ROM_BLOODBRO,
    &ROM_BLOODBROJ,
    &ROM_BLOODBROJA,
    &ROM_BLOODBROU,
    &ROM_BLOODBROK,
    &ROM_SKYSMASH,
];
