//! Irem M52 arcade board family driver (`mpatrol`, `mpatrolw`, `mranger`, `alpha1v`).
//!
//! Hardware modeled from MAME `mame0289` (`m52.cpp`, `irem.cpp`, `iremipt.h`, BSD-3-Clause):
//! - Z80 main CPU at `18.432 MHz / 6` (`3.072 MHz`) with VBLANK IRQ;
//! - Irem M52 Sound-C audio board (`IremAudioVariant::M52Small`: MC6803 + 2x AY-3-8910 + MSM5205);
//! - 3-layer parallax scrolling backgrounds (distant mountains, hills, cityscape) with solid
//!   lower fills and custom `bgxpos[0]` popcount protection chip;
//! - 2bpp 32x32 foreground tilemap with split-quarter horizontal scrolling and opaque top HUD;
//! - 2bpp/3bpp 16x16 sprites with indirect CLUT transparency and resistor-weighted PROM palettes.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::Framebuffer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::irem_audio::{IremAudio, IremAudioVariant};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "irem_m52";

const CPU_CLOCK_HZ: u64 = 18_432_000 / 6;
const TOTAL_SCANLINES: u32 = 282;
const VIS_MIN_X: i32 = 136;
const VIS_WIDTH: u32 = 240;

/// Computes normalized resistor DAC weights matching MAME's `compute_resistor_weights`.
fn resistor_weights(resistors: &[f64], r_pd: f64, scale: f64) -> (Vec<f64>, f64) {
    let mut g_tot = if r_pd > 0.0 { 1.0 / r_pd } else { 0.0 };
    for &r in resistors {
        g_tot += 1.0 / r;
    }
    let raw: Vec<f64> = resistors.iter().map(|&r| (1.0 / r) / g_tot).collect();
    let max_sum: f64 = raw.iter().sum();
    let effective_scale =
        if scale < 0.0 { if max_sum > 0.0 { 255.0 / max_sum } else { 0.0 } } else { scale };
    let weights = raw.into_iter().map(|w| w * effective_scale).collect();
    (weights, effective_scale)
}

fn combine_weights(weights: &[f64], bits: u8) -> u8 {
    let mut sum = 0.0;
    for (i, &w) in weights.iter().enumerate() {
        if (bits & (1 << i)) != 0 {
            sum += w;
        }
    }
    sum.round().clamp(0.0, 255.0) as u8
}

/// Decodes M52 `tx` characters (`gfx_8x8x2_planar`: MSB plane at `len/2`, LSB plane at `0`).
fn decode_tx_chars(data: &[u8]) -> (usize, Vec<u8>) {
    let half = data.len() / 2;
    let count = half / 8;
    let mut pixels = vec![0u8; count * 64];
    for tile in 0..count {
        for y in 0..8 {
            let b0 = data[tile * 8 + y];
            let b1 = data[half + tile * 8 + y];
            for x in 0..8 {
                let shift = 7 - x;
                let pen = ((b0 >> shift) & 1) | (((b1 >> shift) & 1) << 1);
                pixels[tile * 64 + y * 8 + x] = pen;
            }
        }
    }
    (count, pixels)
}

/// Decodes M52 16x16 3bpp sprites (`{ RGN_FRAC(2,3), RGN_FRAC(0,3), RGN_FRAC(1,3) }`).
fn decode_sprites(data: &[u8]) -> (usize, Vec<u8>) {
    let third = data.len() / 3;
    let count = third / 32;
    let mut pixels = vec![0u8; count * 256];
    for tile in 0..count {
        let base = tile * 32;
        for y in 0..16 {
            for half in 0..2 {
                let off = base + half * 16 + y;
                let b_mid = data[off]; // RGN_FRAC(0,3) -> bit 1
                let b_lsb = data[third + off]; // RGN_FRAC(1,3) -> bit 0
                let b_msb = data[third * 2 + off]; // RGN_FRAC(2,3) -> bit 2
                for bit in 0..8 {
                    let s = 7 - bit;
                    let pen =
                        ((b_lsb >> s) & 1) | (((b_mid >> s) & 1) << 1) | (((b_msb >> s) & 1) << 2);
                    pixels[tile * 256 + y * 16 + half * 8 + bit] = pen;
                }
            }
        }
    }
    (count, pixels)
}

/// Decodes one 256x128 2bpp M52 parallax background image (`bgcharlayout`, planes `{ 4, 0 }`).
fn decode_bg_layer(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; 256 * 128];
    for y in 0..128 {
        for x_byte in 0..64 {
            let b = data.get(y * 64 + x_byte).copied().unwrap_or(0xFF);
            for x4 in 0..4 {
                // plane 0 (MSB, bit 1) at +4 -> bits 3..0; plane 1 (LSB, bit 0) at +0 -> bits 7..4.
                let b0 = (b >> (7 - x4)) & 1;
                let b1 = (b >> (3 - x4)) & 1;
                out[y * 256 + x_byte * 4 + x4] = b0 | (b1 << 1);
            }
        }
    }
    out
}

/// Irem M52 arcade board driver (`mpatrol`, `mpatrolw`, `mranger`, `alpha1v`).
pub struct M52Driver {
    desc: &'static RomSetDesc,
    is_alpha1v: bool,
    cpu: Z80Cpu,
    main_rom: Vec<u8>,
    work_ram: [u8; 0x1000],
    video_ram: [u8; 0x0400],
    color_ram: [u8; 0x0400],
    sprite_ram: [u8; 0x0400],
    tx_palette: [[u8; 4]; 512],
    bg_palette: [[u8; 4]; 12],
    spr_palette: [[u8; 4]; 32],
    spr_clut: [u8; 256],
    tx_count: usize,
    tx_pixels: Vec<u8>,
    sp_count: usize,
    sp_pixels: Vec<u8>,
    bg_layers: [Vec<u8>; 3],
    audio: IremAudio,
    audio_sync_cycle: u64,
    vblank_irq: bool,
    flipscreen: bool,
    scroll_reg: u8,
    bgxpos: [u8; 2],
    bgypos: [u8; 2],
    bgcontrol: u8,
    config: DriverConfig,
    fb: Framebuffer,
}

struct M52Bus<'a> {
    is_alpha1v: bool,
    main_rom: &'a [u8],
    work_ram: &'a mut [u8; 0x1000],
    video_ram: &'a mut [u8; 0x0400],
    color_ram: &'a mut [u8; 0x0400],
    sprite_ram: &'a mut [u8; 0x0400],
    audio: &'a mut IremAudio,
    audio_sync_cycle: &'a mut u64,
    render_audio: bool,
    vblank_irq: &'a mut bool,
    flipscreen: &'a mut bool,
    scroll_reg: &'a mut u8,
    bgxpos: &'a mut [u8; 2],
    bgypos: &'a mut [u8; 2],
    bgcontrol: &'a mut u8,
    ports: [u8; 5],
}

impl M52Bus<'_> {
    fn sync_audio(&mut self, at: u64) {
        if at > *self.audio_sync_cycle {
            let delta = at - *self.audio_sync_cycle;
            *self.audio_sync_cycle = at;
            self.audio.step_for_main_cycles(delta, CPU_CLOCK_HZ, self.render_audio);
        }
    }
}

impl Z80Bus for M52Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let a = usize::from(addr);
        let rom_end = if self.is_alpha1v { 0x6FFF } else { 0x3FFF };
        if addr <= rom_end {
            return self.main_rom.get(a).copied().unwrap_or(0xFF);
        }
        match addr {
            0x8000..=0x83FF => self.video_ram[a - 0x8000],
            0x8400..=0x87FF => self.color_ram[a - 0x8400],
            0x8800..=0x8FFF => {
                // Custom scroll-board protection: popcount(bgxpos[0] & 0x7F) ^ (bgxpos[0] >> 7).
                let v = self.bgxpos[0];
                ((v & 0x7F).count_ones() as u8) ^ (v >> 7)
            }
            0xD000..=0xD7FF => {
                let idx = usize::from(addr & 0x07);
                if idx < 5 { self.ports[idx] } else { 0xFF }
            }
            0xE000..=0xEFFF => {
                if self.is_alpha1v {
                    self.work_ram[a - 0xE000]
                } else {
                    self.work_ram[(a - 0xE000) & 0x7FF]
                }
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, at: u64) {
        let a = usize::from(addr);
        match addr {
            0x8000..=0x83FF => self.video_ram[a - 0x8000] = val,
            0x8400..=0x87FF => self.color_ram[a - 0x8400] = val,
            0xC800..=0xCFFF => {
                let idx = if self.is_alpha1v {
                    if a < 0xCA00 { a - 0xC800 } else { return }
                } else {
                    (a - 0xC800) & 0x3FF
                };
                self.sprite_ram[idx] = val;
            }
            0xD000..=0xD7FF => match addr & 0x03 {
                0 => {
                    self.sync_audio(at);
                    self.audio.write_cmd(val);
                }
                1 => {
                    if self.is_alpha1v {
                        *self.flipscreen = (val & 0x01) != 0;
                    } else {
                        let dsw2_flip = (!self.ports[4]) & 0x01;
                        *self.flipscreen = ((val ^ dsw2_flip) & 0x01) != 0;
                    }
                }
                _ => {}
            },
            0xE000..=0xEFFF => {
                if self.is_alpha1v {
                    self.work_ram[a - 0xE000] = val;
                } else {
                    self.work_ram[(a - 0xE000) & 0x7FF] = val;
                }
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        match (port & 0xFF) as u8 {
            0x00..=0x1F => *self.scroll_reg = val,
            0x40..=0x5F => self.bgxpos[0] = val,
            0x60..=0x7F => self.bgypos[0] = val,
            0x80..=0x9F => self.bgxpos[1] = val,
            0xA0..=0xBF => self.bgypos[1] = val,
            0xC0..=0xDF => *self.bgcontrol = val,
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.vblank_irq
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if *self.vblank_irq { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.vblank_irq = false;
        0xFF
    }
}

impl M52Driver {
    fn vis_min_y(&self) -> i32 {
        if self.is_alpha1v { 16 } else { 22 }
    }

    fn vis_height(&self) -> i32 {
        if self.is_alpha1v { 256 } else { 252 }
    }

    fn build_ports(&self, input: &FrameInput) -> [u8; 5] {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut in0 = 0xFFu8;
        if p1.has(ArcadePad::START) {
            in0 &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            in0 &= !0x02;
        }
        if self.is_alpha1v {
            if p2.has(ArcadePad::COIN) {
                in0 &= !0x04;
            }
        } else if p1.has(ArcadePad::SERVICE) {
            in0 &= !0x04;
        }
        if p1.has(ArcadePad::COIN) {
            in0 &= !0x08;
        }

        let mut in1 = 0xFFu8;
        if p1.has(ArcadePad::RIGHT) {
            in1 &= !0x01;
        }
        if p1.has(ArcadePad::LEFT) {
            in1 &= !0x02;
        }
        if self.is_alpha1v {
            if p1.has(ArcadePad::DOWN) {
                in1 &= !0x04;
            }
            if p1.has(ArcadePad::UP) {
                in1 &= !0x08;
            }
            if p1.has(ArcadePad::BTN2) {
                in1 &= !0x10;
            }
        } else if p1.has(ArcadePad::BTN2) || p1.has(ArcadePad::UP) {
            // Moon Patrol uses BTN2 for Jump (also allow UP as convenient fallback? No, keep pure BTN2; wait: BTN2 is standard Jump).
            if p1.has(ArcadePad::BTN2) {
                in1 &= !0x20;
            }
        }
        if p1.has(ArcadePad::BTN1) {
            in1 &= !0x80;
        }

        let mut in2 = 0xFFu8;
        if p2.has(ArcadePad::RIGHT) {
            in2 &= !0x01;
        }
        if p2.has(ArcadePad::LEFT) {
            in2 &= !0x02;
        }
        if self.is_alpha1v {
            if p2.has(ArcadePad::DOWN) {
                in2 &= !0x04;
            }
            if p2.has(ArcadePad::UP) {
                in2 &= !0x08;
            }
            if p2.has(ArcadePad::BTN2) {
                in2 &= !0x10;
            }
        } else {
            if p2.has(ArcadePad::COIN) {
                in2 &= !0x10;
            }
            if p2.has(ArcadePad::BTN2) {
                in2 &= !0x20;
            }
        }
        if p2.has(ArcadePad::BTN1) {
            in2 &= !0x80;
        }

        let (default_dsw1, default_dsw2) = if self.is_alpha1v {
            (0xEE, 0x00) // 3 lives, upright, allow continue, 1C_1C
        } else {
            (0xFE, 0xFD) // 3 lives (0x02), 10/30/50k bonus, 1C_1C, upright, Mode 1
        };

        let mut dsw1 = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            default_dsw1
        };
        let mut dsw2 = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            default_dsw2
        };

        if self.config.free_play && !self.is_alpha1v {
            dsw1 &= 0x0F;
        }
        if (input.service_active || p1.has(ArcadePad::TEST)) && !self.is_alpha1v {
            dsw2 &= !0x80;
        }

        [in0, in1, in2, dsw1, dsw2]
    }

    fn render_frame(&mut self) {
        let min_y = self.vis_min_y();
        let height = self.vis_height();
        let bg_black = self.spr_palette[usize::from(self.spr_clut[0] & 0x1F)];
        self.fb.clear(bg_black);

        // 1. Parallax background layers (mountains, hills, cityscape).
        if (self.bgcontrol & 0x20) == 0 {
            if (self.bgcontrol & 0x10) == 0 {
                self.draw_background(
                    i32::from(self.bgxpos[1]),
                    i32::from(self.bgypos[1]),
                    0,
                    min_y,
                    height,
                );
            }
            if (self.bgcontrol & 0x02) == 0 {
                self.draw_background(
                    i32::from(self.bgxpos[0]),
                    i32::from(self.bgypos[0]),
                    1,
                    min_y,
                    height,
                );
            } else if (self.bgcontrol & 0x04) == 0 {
                self.draw_background(
                    i32::from(self.bgxpos[0]),
                    i32::from(self.bgypos[0]),
                    2,
                    min_y,
                    height,
                );
            }
        }

        // 2. Foreground 32x32 text/terrain tilemap with split-quarter X scrolling.
        self.draw_tx_tilemap(min_y, height);

        // 3. Sprites (in 0x40-byte reverse-ordered chunks matching hardware).
        let limit = if self.is_alpha1v { 0x1FCusize } else { 0xFCusize };
        let mut init_offs = 0x3Cusize;
        while init_offs <= limit {
            self.draw_sprites(init_offs, min_y, height);
            init_offs += 0x40;
        }
    }

    fn draw_background(
        &mut self,
        mut xpos: i32,
        mut ypos: i32,
        image: usize,
        min_y: i32,
        height: i32,
    ) {
        const BG_H: i32 = 128;
        if self.flipscreen {
            xpos = 264 - xpos;
            ypos = 264 - ypos - BG_H;
        }
        xpos += 124;
        ypos += 16;

        let pal_base = image * 4;
        let bg = &self.bg_layers[image];

        for copy_x in [xpos, xpos - 256] {
            for sy in 0..BG_H {
                let scr_y = ypos + sy;
                let fy = scr_y - min_y;
                if fy < 0 || fy >= height {
                    continue;
                }
                let src_y = if self.flipscreen { (BG_H - 1 - sy) as usize } else { sy as usize };
                for sx in 0..256i32 {
                    let scr_x = copy_x + sx;
                    let fx = scr_x - VIS_MIN_X;
                    if fx < 0 || fx >= VIS_WIDTH as i32 {
                        continue;
                    }
                    let src_x = if self.flipscreen { (255 - sx) as usize } else { sx as usize };
                    let pen = usize::from(bg[src_y * 256 + src_x]);
                    if pen == 0 {
                        continue;
                    }
                    self.fb.put_pixel_prio(fx, fy, self.bg_palette[pal_base + pen], 0);
                }
            }
        }

        // Solid fill below (or above when flipped) the 128-pixel background image.
        if !self.is_alpha1v {
            let fill_color = self.bg_palette[pal_base + 3];
            let (fill_y0, fill_y1) =
                if self.flipscreen { (ypos - BG_H, ypos) } else { (ypos + BG_H, ypos + 2 * BG_H) };
            let y_start = (fill_y0 - min_y).max(0);
            let y_end = (fill_y1 - min_y).min(height);
            for fy in y_start..y_end {
                for fx in 0..VIS_WIDTH {
                    self.fb.put_pixel_prio(fx as i32, fy, fill_color, 0);
                }
            }
        }
    }

    fn draw_tx_tilemap(&mut self, min_y: i32, height: i32) {
        let dyn_scroll = -(i32::from(self.scroll_reg) + 1);
        for fy in 0..height {
            let raw_sy = min_y + fy;
            for fx in 0..(VIS_WIDTH as i32) {
                let raw_sx = VIS_MIN_X + fx;
                let (sx, sy) = if self.flipscreen {
                    (VIS_MIN_X + (VIS_WIDTH as i32 - 1 - fx), min_y + (height - 1 - fy))
                } else {
                    (raw_sx, raw_sy)
                };

                // scrolldy = 16 -> map_y = (sy - 16) & 255.
                let my = (sy - 16).rem_euclid(256);
                let quarter = my >> 6; // 0..3
                let scrollx = if self.is_alpha1v {
                    if quarter == 0 { 255 } else { dyn_scroll }
                } else if quarter < 3 {
                    255
                } else {
                    dyn_scroll
                };
                // scrolldx = 127 -> map_x = (sx + scrollx - 127) & 255.
                let mx = (sx + scrollx - 127).rem_euclid(256);

                let row = (my >> 3) as usize;
                let col = (mx >> 3) as usize;
                let tile_idx = row * 32 + col;
                let video = self.video_ram[tile_idx];
                let color_byte = self.color_ram[tile_idx];
                let code = usize::from(video) | (if (color_byte & 0x80) != 0 { 0x100 } else { 0 });
                let color = usize::from(color_byte & 0x7F);
                let pen = if self.tx_count == 0 {
                    0
                } else {
                    let t = code % self.tx_count;
                    self.tx_pixels[t * 64 + ((my & 7) as usize) * 8 + ((mx & 7) as usize)]
                };

                // Rows 0..=6 are opaque (TILE_FORCE_LAYER0); rows 7..31 treat pen 0 as transparent.
                if pen == 0 && row > 6 {
                    continue;
                }
                let pal_idx = (color * 4 + usize::from(pen)) & 511;
                self.fb.put_pixel_prio(fx, fy, self.tx_palette[pal_idx], 0);
            }
        }
    }

    fn draw_sprites(&mut self, init_offs: usize, min_y: i32, height: i32) {
        let stop = init_offs & 0xC0;
        let mut offs = init_offs;
        loop {
            let mut sy = 257 - i32::from(self.sprite_ram[offs]);
            let attr = self.sprite_ram[offs + 1];
            let color = usize::from(attr & 0x0F);
            let mut flipx = (attr & 0x40) != 0;
            let mut flipy = (attr & 0x80) != 0;
            let code = usize::from(self.sprite_ram[offs + 2]);
            let mut sx = i32::from(self.sprite_ram[offs + 3]);

            if self.flipscreen {
                flipx = !flipx;
                flipy = !flipy;
                sx = 238 - sx;
                sy = 282 - sy;
            }
            sx += 129;

            if self.sp_count > 0 {
                let tile = code % self.sp_count;
                for py in 0..16i32 {
                    let fy = sy + py - min_y;
                    if fy < 0 || fy >= height {
                        continue;
                    }
                    let src_y = if flipy { 15 - py } else { py } as usize;
                    for px in 0..16i32 {
                        let fx = sx + px - VIS_MIN_X;
                        if fx < 0 || fx >= VIS_WIDTH as i32 {
                            continue;
                        }
                        let src_x = if flipx { 15 - px } else { px } as usize;
                        let pen = usize::from(self.sp_pixels[tile * 256 + src_y * 16 + src_x]);
                        let indirect = self.spr_clut[(color * 8 + pen) & 0xFF] & 0x1F;
                        // transpen_mask(..., 0): any pen mapping to indirect color 0 is transparent.
                        if indirect == 0 {
                            continue;
                        }
                        self.fb.put_pixel_prio(fx, fy, self.spr_palette[usize::from(indirect)], 0);
                    }
                }
            }

            if offs <= stop {
                break;
            }
            offs -= 4;
        }
    }
}

impl ArcadeDriver for M52Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Irem M52 ({}): Z80 @ 3.072 MHz + MC6803 + 2x AY-3-8910 + MSM5205",
            if self.is_alpha1v { "Alpha One" } else { "Moon Patrol" }
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let ports = self.build_ports(input);
        let refresh_hz = self.desc.screen.refresh_hz;
        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let frame_cycles =
            ((CPU_CLOCK_HZ as f64 / refresh_hz) * (speed_pct as f64 / 100.0)).round() as u64;
        let vblank_line = if self.is_alpha1v { 272u64 } else { 274u64 };
        let vblank_cycles = frame_cycles * vblank_line / u64::from(TOTAL_SCANLINES);

        let start_cycle = self.cpu.cycles();
        self.audio_sync_cycle = start_cycle;
        self.audio.begin_frame();

        {
            let mut bus = M52Bus {
                is_alpha1v: self.is_alpha1v,
                main_rom: &self.main_rom,
                work_ram: &mut self.work_ram,
                video_ram: &mut self.video_ram,
                color_ram: &mut self.color_ram,
                sprite_ram: &mut self.sprite_ram,
                audio: &mut self.audio,
                audio_sync_cycle: &mut self.audio_sync_cycle,
                render_audio,
                vblank_irq: &mut self.vblank_irq,
                flipscreen: &mut self.flipscreen,
                scroll_reg: &mut self.scroll_reg,
                bgxpos: &mut self.bgxpos,
                bgypos: &mut self.bgypos,
                bgcontrol: &mut self.bgcontrol,
                ports,
            };
            self.cpu.run(&mut bus, start_cycle + vblank_cycles);
        }

        if render_video {
            self.render_frame();
        }

        self.vblank_irq = true;
        {
            let mut bus = M52Bus {
                is_alpha1v: self.is_alpha1v,
                main_rom: &self.main_rom,
                work_ram: &mut self.work_ram,
                video_ram: &mut self.video_ram,
                color_ram: &mut self.color_ram,
                sprite_ram: &mut self.sprite_ram,
                audio: &mut self.audio,
                audio_sync_cycle: &mut self.audio_sync_cycle,
                render_audio,
                vblank_irq: &mut self.vblank_irq,
                flipscreen: &mut self.flipscreen,
                scroll_reg: &mut self.scroll_reg,
                bgxpos: &mut self.bgxpos,
                bgypos: &mut self.bgypos,
                bgcontrol: &mut self.bgcontrol,
                ports,
            };
            self.cpu.run(&mut bus, start_cycle + frame_cycles);
        }

        let end_cycle = self.cpu.cycles();
        if end_cycle > self.audio_sync_cycle {
            let delta = end_cycle - self.audio_sync_cycle;
            self.audio_sync_cycle = end_cycle;
            self.audio.step_for_main_cycles(delta, CPU_CLOCK_HZ, render_audio);
        }
        let _ = self.audio.finish_frame(refresh_hz, render_audio);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.work_ram.fill(0);
        self.video_ram.fill(0);
        self.color_ram.fill(0);
        self.sprite_ram.fill(0);
        self.audio.reset();
        self.audio_sync_cycle = 0;
        self.vblank_irq = false;
        self.flipscreen = false;
        self.scroll_reg = 0;
        self.bgxpos = [0; 2];
        self.bgypos = [0; 2];
        self.bgcontrol = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"IM52", 1, |io, _| {
            self.is_alpha1v.state(io);
            self.cpu.state(io);
            self.work_ram.state(io);
            self.video_ram.state(io);
            self.color_ram.state(io);
            self.sprite_ram.state(io);
            self.audio.state(io);
            self.audio_sync_cycle.state(io);
            self.vblank_irq.state(io);
            self.flipscreen.state(io);
            self.scroll_reg.state(io);
            self.bgxpos.state(io);
            self.bgypos.state(io);
            self.bgcontrol.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram[..0x800])
    }
}

/// Constructs an [`M52Driver`] from a loaded ROM set and board configuration.
///
/// # Errors
/// Returns an error if required ROM regions are missing from `rom_set`.
pub fn create(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let sn = rom_set.desc.shortname;
    let is_alpha1v = sn == "alpha1v";

    let main_rom = rom_set
        .region("maincpu")
        .ok_or_else(|| format!("m52 '{sn}': missing 'maincpu' region"))?
        .to_vec();
    let audio_rom = rom_set
        .region("audiocpu")
        .ok_or_else(|| format!("m52 '{sn}': missing 'audiocpu' region"))?
        .to_vec();
    let tx_raw = rom_set.region("tx").ok_or_else(|| format!("m52 '{sn}': missing 'tx' region"))?;
    let sp_raw = rom_set.region("sp").ok_or_else(|| format!("m52 '{sn}': missing 'sp' region"))?;

    let (tx_count, tx_pixels) = decode_tx_chars(tx_raw);
    let (sp_count, sp_pixels) = decode_sprites(sp_raw);
    let bg_layers = [
        decode_bg_layer(rom_set.region("bg0").unwrap_or(&[])),
        decode_bg_layer(rom_set.region("bg1").unwrap_or(&[])),
        decode_bg_layer(rom_set.region("bg2").unwrap_or(&[])),
    ];

    // Build resistor-weighted PROM palettes matching MAME m52.cpp.
    let res3 = [1000.0, 470.0, 220.0];
    let res2 = [470.0, 220.0];
    let (w_r, scale) = resistor_weights(&res3, 0.0, -1.0);
    let (w_g, _) = resistor_weights(&res3, 0.0, scale);
    let (w_b, _) = resistor_weights(&res2, 0.0, scale);

    let tx_pal_prom = rom_set.region("tx_pal").unwrap_or(&[]);
    let mut tx_palette = [[0, 0, 0, 0xFF]; 512];
    for (i, slot) in tx_palette.iter_mut().enumerate() {
        let p = tx_pal_prom.get(i).copied().unwrap_or(0);
        *slot = [
            combine_weights(&w_r, p & 0x07),
            combine_weights(&w_g, (p >> 3) & 0x07),
            combine_weights(&w_b, (p >> 6) & 0x03),
            0xFF,
        ];
    }

    let bg_pal_prom = rom_set.region("bg_pal").unwrap_or(&[]);
    let mut bg_indirect = [[0, 0, 0, 0xFF]; 32];
    for (i, slot) in bg_indirect.iter_mut().enumerate() {
        let p = bg_pal_prom.get(i).copied().unwrap_or(0);
        *slot = [
            combine_weights(&w_r, p & 0x07),
            combine_weights(&w_g, (p >> 3) & 0x07),
            combine_weights(&w_b, (p >> 6) & 0x03),
            0xFF,
        ];
    }
    let bg_map: [usize; 12] = [0, 4, 8, 12, 0, 1, 2, 3, 0, 17, 18, 19];
    let mut bg_palette = [[0, 0, 0, 0xFF]; 12];
    for (i, &src_idx) in bg_map.iter().enumerate() {
        bg_palette[i] = bg_indirect[src_idx];
    }

    let (sw_r, _) = resistor_weights(&res2, 470.0, scale);
    let (sw_g, _) = resistor_weights(&res3, 470.0, scale);
    let (sw_b, _) = resistor_weights(&res3, 470.0, scale);
    let spr_pal_prom = rom_set.region("spr_pal").unwrap_or(&[]);
    let mut spr_palette = [[0, 0, 0, 0xFF]; 32];
    for (i, slot) in spr_palette.iter_mut().enumerate() {
        let p = spr_pal_prom.get(i).copied().unwrap_or(0);
        *slot = [
            combine_weights(&sw_r, (p >> 6) & 0x03),
            combine_weights(&sw_g, (p >> 3) & 0x07),
            combine_weights(&sw_b, p & 0x07),
            0xFF,
        ];
    }

    let mut spr_clut = [0u8; 256];
    if let Some(clut) = rom_set.region("spr_clut") {
        let len = clut.len().min(256);
        spr_clut[..len].copy_from_slice(&clut[..len]);
    }

    let audio = IremAudio::new(IremAudioVariant::M52Small, audio_rom);
    let fb = Framebuffer::new(VIS_WIDTH, if is_alpha1v { 256 } else { 252 });

    let mut drv = M52Driver {
        desc: rom_set.desc,
        is_alpha1v,
        cpu: crate::z80::power_on(),
        main_rom,
        work_ram: [0; 0x1000],
        video_ram: [0; 0x0400],
        color_ram: [0; 0x0400],
        sprite_ram: [0; 0x0400],
        tx_palette,
        bg_palette,
        spr_palette,
        spr_clut,
        tx_count,
        tx_pixels,
        sp_count,
        sp_pixels,
        bg_layers,
        audio,
        audio_sync_cycle: 0,
        vblank_irq: false,
        flipscreen: false,
        scroll_reg: 0,
        bgxpos: [0; 2],
        bgypos: [0; 2],
        bgcontrol: 0,
        config: *config,
        fb,
    };
    drv.reset();
    Ok(Box::new(drv))
}
